use mysql::prelude::*;
use mysql::*;

use crate::models::cliente::Cliente;

pub fn criar(conn: &mut PooledConn, nome_str: &str, telefone_str: &str) -> Result<()> {
    conn.exec_drop(
        "INSERT INTO clientes (nome, telefone) VALUES (?, ?)",
        (nome_str, telefone_str),
    )?;
    Ok(())
}

pub fn listar(conn: &mut PooledConn) -> Result<Vec<Cliente>> {
    let clientes = conn.query_map(
        "SELECT id, nome, telefone FROM clientes",
        |(id, nome, telefone)| Cliente { id, nome, telefone },
    )?;
    Ok(clientes)
}

pub fn buscar_por_id(conn: &mut PooledConn, id: u32) -> Result<Cliente> {
    let result = conn.exec_first(
        "SELECT id, nome, telefone FROM clientes WHERE id = ?",
        (id,),
    )?;

    result
        .map(|(id, nome, telefone)| Cliente { id, nome, telefone })
        .ok_or_else(|| mysql::Error::from(mysql::DriverError::CouldNotConnect(None)))
}

pub fn atualizar(
    conn: &mut PooledConn,
    id_cliente: u32,
    novo_nome: &str,
    novo_telefone: &str,
) -> Result<()> {
    conn.exec_drop(
        "UPDATE clientes SET nome = ?, telefone = ? WHERE id = ?",
        (novo_nome, novo_telefone, id_cliente),
    )?;
    Ok(())
}

pub fn excluir(conn: &mut PooledConn, id_cliente: u32) -> Result<()> {
    conn.exec_drop("DELETE FROM clientes WHERE id = ?", (id_cliente,))?;
    Ok(())
}
