use crate::config::cnn::establish_connection;
use crate::modelviews::pedido_view::PedidoView;
use crate::repositorios::{pedido_produto_repositorio, pedido_repositorio, produto_repositorio};

pub fn adicionar(cliente_id: u32, produto_id: u32) -> Result<(), String> {
    let mut conn = establish_connection();

    let pedido = match pedido_repositorio::ativo(&mut conn, cliente_id) {
        Ok(Some(pedido)) => pedido,
        Ok(None) => {
            pedido_repositorio::criar(
                &mut conn,
                cliente_id,
                0.0,
                chrono::Local::now().naive_local(),
                false,
            )
            .map_err(|e| format!("Erro ao criar pedido: {}", e))?;

            return adicionar(cliente_id, produto_id);
        }
        Err(e) => return Err(format!("Erro ao buscar pedido ativo: {}", e)),
    };

    let produto = produto_repositorio::buscar_por_id(&mut conn, produto_id)
        .map_err(|e| format!("Erro ao buscar produto: {}", e))?;

    pedido_produto_repositorio::cria_se_nao_existir_ou_atualiza_quantidade(
        &mut conn, pedido.id, produto.id,
    )
    .map_err(|e| format!("Erro ao adicionar produto ao pedido: {}", e))?;

    Ok(())
}

pub fn ativo(cliente_id: u32) -> PedidoView {
    let mut conn = establish_connection();
    match pedido_repositorio::ativo_completo(&mut conn, cliente_id) {
        Ok(Some(pedido)) => pedido,
        Ok(None) | Err(_) => PedidoView::default(),
    }
}

pub fn remover_produto(pedido_id: u32, produto_id: u32) -> Result<(), String> {
    let mut conn = establish_connection();
    pedido_produto_repositorio::remove_quantidade_por_id(&mut conn, pedido_id, produto_id)
        .map(|_| ())
        .map_err(|e| format!("Erro ao remover produto: {}", e))
}
