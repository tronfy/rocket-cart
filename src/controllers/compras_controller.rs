use crate::servicos::pedido_servico;
use crate::servicos::produto_servico;
use rocket::request::FlashMessage;
use rocket::response::{Flash, Redirect};
use rocket_dyn_templates::{Template, context};

#[get("/comprar/<cliente_id>")]
pub fn index(cliente_id: u32) -> Template {
    let produtos = produto_servico::listar().unwrap_or_default();
    Template::render(
        "compras/index",
        context! { produtos: &produtos, cliente_id: cliente_id },
    )
}

#[get("/adicionar_ao_pedido/<cliente_id>/<produto_id>")]
pub fn adicionar(cliente_id: u32, produto_id: u32) -> Flash<Redirect> {
    match pedido_servico::adicionar(cliente_id, produto_id) {
        Ok(_) => Flash::success(
            Redirect::to(format!("/carrinho/{}", cliente_id)),
            "Produto adicionado ao carrinho",
        ),
        Err(e) => Flash::error(Redirect::to("/"), e),
    }
}

#[get("/carrinho/<cliente_id>")]
pub fn carrinho(cliente_id: u32, flash: Option<FlashMessage<'_>>) -> Template {
    let pedido = pedido_servico::ativo(cliente_id);
    Template::render(
        "compras/carrinho",
        context! {
            pedido: &pedido,
            cliente_id: cliente_id,
            mensagem: get_flash_message(flash)
        },
    )
}

#[post("/pedidos/excluir-item/<cliente_id>/<pedido_id>/<produto_id>")]
pub fn excluir_item(cliente_id: u32, pedido_id: u32, produto_id: u32) -> Flash<Redirect> {
    match pedido_servico::remover_produto(pedido_id, produto_id) {
        Ok(_) => Flash::success(
            Redirect::to(format!("/carrinho/{}", cliente_id)),
            "Produto removido do carrinho",
        ),
        Err(e) => Flash::error(Redirect::to(format!("/carrinho/{}", cliente_id)), e),
    }
}

pub fn get_flash_message(flash: Option<FlashMessage<'_>>) -> Option<String> {
    flash.map(|msg| format!("{}: {}", msg.kind(), msg.message()))
}
