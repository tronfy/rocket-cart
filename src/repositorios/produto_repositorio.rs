use mysql::prelude::*;
use mysql::*;

use crate::models::produto::Produto;

pub fn listar(conn: &mut PooledConn) -> Result<Vec<Produto>> {
    let produtos = conn.query_map(
        "SELECT id, nome, descricao, imagem, CAST(preco AS CHAR) as preco FROM produtos",
        |(id, nome, descricao, imagem, preco_str): (u32, String, String, String, String)| {
            let preco = preco_str.parse::<f64>().unwrap_or(0.0);
            Produto {
                id,
                nome,
                descricao,
                imagem,
                preco,
            }
        },
    )?;
    Ok(produtos)
}

pub fn buscar_por_id(conn: &mut PooledConn, id: u32) -> Result<Produto> {
    let result = conn.exec_first(
        "SELECT id, nome, descricao, imagem, CAST(preco AS CHAR) as preco FROM produtos WHERE id = ?",
        (id,),
    )?;

    result
        .map(
            |(id, nome, descricao, imagem, preco_str): (u32, String, String, String, String)| {
                let preco = preco_str.parse::<f64>().unwrap_or(0.0);
                Produto {
                    id,
                    nome,
                    descricao,
                    imagem,
                    preco,
                }
            },
        )
        .ok_or_else(|| mysql::Error::from(mysql::DriverError::CouldNotConnect(None)))
}
