use crate::config::cnn::with_connection;
use crate::models::produto::Produto;
use crate::repositorios::produto_repositorio;

pub fn listar() -> Result<Vec<Produto>, String> {
    with_connection(produto_repositorio::listar)
}
