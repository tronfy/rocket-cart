use mysql::prelude::*;
use mysql::*;

pub fn cria_se_nao_existir_ou_atualiza_quantidade(
    conn: &mut PooledConn,
    pedido_id: u32,
    produto_id: u32,
) -> Result<()> {
    let quantidade: Option<u32> = conn.exec_first(
        "SELECT quantidade FROM pedido_produtos WHERE pedido_id = ? AND produto_id = ?",
        (pedido_id, produto_id),
    )?;

    if let Some(qtd) = quantidade {
        let nova_quantidade = qtd + 1;
        conn.exec_drop(
            "UPDATE pedido_produtos SET quantidade = ? WHERE pedido_id = ? AND produto_id = ?",
            (nova_quantidade, pedido_id, produto_id),
        )?;
    } else {
        conn.exec_drop(
            "INSERT INTO pedido_produtos (pedido_id, produto_id, quantidade) VALUES (?, ?, 1)",
            (pedido_id, produto_id),
        )?;
    }

    let total: Option<String> = conn.exec_first(
        "SELECT COALESCE(CAST(SUM(p.preco * pp.quantidade) AS CHAR), '0.00') FROM produtos p INNER JOIN pedido_produtos pp ON p.id = pp.produto_id WHERE pp.pedido_id = ?",
        (pedido_id,)
    )?;

    if let Some(total_str) = total {
        let total_value = total_str.parse::<f64>().unwrap_or(0.0);
        conn.exec_drop(
            "UPDATE pedidos SET valor_total = ? WHERE id = ?",
            (total_value, pedido_id),
        )?;
    }

    Ok(())
}

pub fn remove_quantidade_por_id(
    conn: &mut PooledConn,
    pedido_id: u32,
    produto_id: u32,
) -> Result<()> {
    let quantidade: Option<u32> = conn.exec_first(
        "SELECT quantidade FROM pedido_produtos WHERE pedido_id = ? AND produto_id = ?",
        (pedido_id, produto_id),
    )?;

    if let Some(qtd) = quantidade {
        if qtd > 1 {
            let nova_quantidade = qtd - 1;
            conn.exec_drop(
                "UPDATE pedido_produtos SET quantidade = ? WHERE pedido_id = ? AND produto_id = ?",
                (nova_quantidade, pedido_id, produto_id),
            )?;
        } else {
            conn.exec_drop(
                "DELETE FROM pedido_produtos WHERE pedido_id = ? AND produto_id = ?",
                (pedido_id, produto_id),
            )?;
        }

        let total: Option<String> = conn.exec_first(
            "SELECT COALESCE(CAST(SUM(p.preco * pp.quantidade) AS CHAR), '0.00') FROM produtos p INNER JOIN pedido_produtos pp ON p.id = pp.produto_id WHERE pp.pedido_id = ?",
            (pedido_id,)
        )?;

        if let Some(total_str) = total {
            let total_value = total_str.parse::<f64>().unwrap_or(0.0);
            conn.exec_drop(
                "UPDATE pedidos SET valor_total = ? WHERE id = ?",
                (total_value, pedido_id),
            )?;
        }
    }

    Ok(())
}
