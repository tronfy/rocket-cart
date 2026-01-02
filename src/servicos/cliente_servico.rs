use crate::config::cnn::with_connection;
use crate::models::cliente::Cliente;
use crate::repositorios::cliente_repositorio;

pub fn listar() -> Result<Vec<Cliente>, String> {
    with_connection(cliente_repositorio::listar)
}

pub fn criar(nome: String, telefone: String) -> Result<(), String> {
    with_connection(|conn| cliente_repositorio::criar(conn, &nome, &telefone).map(|_| ()))
}

pub fn alterar(id: u32, nome: String, telefone: String) -> Result<(), String> {
    with_connection(|conn| cliente_repositorio::atualizar(conn, id, &nome, &telefone).map(|_| ()))
}

pub fn excluir_por_id(id: u32) -> Result<(), String> {
    with_connection(|conn| cliente_repositorio::excluir(conn, id).map(|_| ()))
}

pub fn buscar_por_id(id: u32) -> Result<Cliente, String> {
    with_connection(|conn| cliente_repositorio::buscar_por_id(conn, id))
}
