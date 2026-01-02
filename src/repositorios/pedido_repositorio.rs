use crate::models::cliente::Cliente;
use crate::models::pedido::Pedido;
use crate::modelviews::{pedido_view::PedidoView, produto_view::ProdutoView};
use chrono::NaiveDateTime;
use mysql::prelude::*;
use mysql::*;

pub fn criar(
    conn: &mut PooledConn,
    cliente_id: u32,
    valor_total: f64,
    data: NaiveDateTime,
    pago: bool,
) -> Result<()> {
    let data_string = data.format("%Y-%m-%d %H:%M:%S").to_string();
    conn.exec_drop(
        "INSERT INTO pedidos (valor_total, cliente_id, data, pago) VALUES (?, ?, ?, ?)",
        (valor_total, cliente_id, data_string, pago as u8),
    )?;
    Ok(())
}

pub fn ativo(conn: &mut PooledConn, cliente_id: u32) -> Result<Option<Pedido>> {
    let rows: Vec<(u32, u32, String, String, i32)> = conn.exec(
        "SELECT id, cliente_id,
                CAST(valor_total AS CHAR) as valor_total,
                DATE_FORMAT(data, '%Y-%m-%d %H:%i:%s') as data,
                pago
         FROM pedidos
         WHERE cliente_id = ? AND pago = 0",
        (cliente_id,),
    )?;

    Ok(rows
        .into_iter()
        .next()
        .map(|(id, cliente_id, valor_total_str, data_str, pago)| {
            let valor_total = valor_total_str.parse::<f64>().unwrap_or(0.0);
            let data = NaiveDateTime::parse_from_str(&data_str, "%Y-%m-%d %H:%M:%S")
                .unwrap_or_else(|_| chrono::DateTime::from_timestamp(0, 0).unwrap().naive_utc());
            Pedido {
                id,
                cliente_id,
                valor_total,
                data,
                pago: pago != 0,
            }
        }))
}

pub fn ativo_completo(conn: &mut PooledConn, cliente_id: u32) -> Result<Option<PedidoView>> {
    // Split the query to get manageable tuple sizes
    let rows: Vec<(u32, String, String, i32, u32, String, String)> = conn.exec(
        "SELECT
            p.id,
            CAST(p.valor_total AS CHAR) as valor_total,
            DATE_FORMAT(p.data, '%Y-%m-%d %H:%i:%s') as data,
            p.pago,
            c.id, c.nome, c.telefone
        FROM pedidos p
        INNER JOIN clientes c ON p.cliente_id = c.id
        WHERE p.cliente_id = ? AND p.pago = 0",
        (cliente_id,),
    )?;

    if rows.is_empty() {
        return Ok(None);
    }

    let first_row = &rows[0];
    let valor_total = first_row.1.parse::<f64>().unwrap_or(0.0);
    let pedido_data = NaiveDateTime::parse_from_str(&first_row.2, "%Y-%m-%d %H:%M:%S")
        .unwrap_or_else(|_| chrono::DateTime::from_timestamp(0, 0).unwrap().naive_utc());

    let mut pedido_view = PedidoView {
        id: first_row.0,
        valor_total,
        cliente_id,
        data: pedido_data,
        pago: first_row.3 != 0,
        cliente: Cliente {
            id: first_row.4,
            nome: first_row.5.clone(),
            telefone: first_row.6.clone(),
        },
        produtos: Vec::new(),
    };

    // Now get the products for this pedido
    let produto_rows: Vec<(u32, String, String, String, String, u32)> = conn.exec(
        "SELECT
            pr.id, pr.nome, pr.descricao, pr.imagem,
            CAST(pr.preco AS CHAR) as preco,
            pp.quantidade
        FROM pedido_produtos pp
        INNER JOIN produtos pr ON pp.produto_id = pr.id
        WHERE pp.pedido_id = ?",
        (pedido_view.id,),
    )?;

    for row in produto_rows {
        let preco = row.4.parse::<f64>().unwrap_or(0.0);
        pedido_view.produtos.push(ProdutoView {
            id: row.0,
            nome: row.1,
            descricao: row.2,
            imagem: row.3,
            preco,
            quantidade: row.5,
        });
    }

    Ok(Some(pedido_view))
}
