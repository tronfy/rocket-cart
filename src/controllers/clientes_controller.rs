use crate::servicos::cliente_servico;
use rocket_dyn_templates::{Template, context};

use crate::dtos::cliente_dto::ClienteDto;
use rocket::form::Form;
use rocket::request::FlashMessage;
use rocket::response::{Flash, Redirect};

#[get("/clientes")]
pub fn index() -> Template {
    let clientes = cliente_servico::listar().unwrap_or_default();
    Template::render("clientes/index", context! { clientes: &clientes })
}

#[get("/clientes/novo")]
pub fn novo(flash: Option<FlashMessage<'_>>) -> Template {
    Template::render("clientes/novo", context! { erro: erro_flash(flash) })
}

#[post("/clientes/criar", data = "<cliente_dto_form>")]
pub fn criar(cliente_dto_form: Form<ClienteDto>) -> Flash<Redirect> {
    let cliente_dto = cliente_dto_form.into_inner();

    match cliente_servico::criar(cliente_dto.nome, cliente_dto.telefone) {
        Ok(_) => Flash::success(Redirect::to("/clientes"), "Cliente cadastrado com sucesso"),
        Err(e) => Flash::error(Redirect::to("/clientes/novo"), e),
    }
}

#[get("/clientes/<id>/editar")]
pub fn editar(id: u32, flash: Option<FlashMessage<'_>>) -> Template {
    let cliente =
        cliente_servico::buscar_por_id(id).unwrap_or_else(|_| crate::models::cliente::Cliente {
            id,
            nome: "Cliente não encontrado".to_string(),
            telefone: String::new(),
        });
    Template::render(
        "clientes/editar",
        context! {
            cliente: &cliente,
            erro: erro_flash(flash)
        },
    )
}

#[post("/clientes/<id>/alterar", data = "<cliente_dto_form>")]
pub fn alterar(id: u32, cliente_dto_form: Form<ClienteDto>) -> Flash<Redirect> {
    let cliente_dto = cliente_dto_form.into_inner();

    match cliente_servico::alterar(id, cliente_dto.nome, cliente_dto.telefone) {
        Ok(_) => Flash::success(Redirect::to("/clientes"), "Cliente alterado com sucesso"),
        Err(e) => Flash::error(Redirect::to(format!("/clientes/{}/editar", id)), e),
    }
}

#[get("/clientes/<id>/excluir")]
pub fn excluir(id: u32) -> Flash<Redirect> {
    match cliente_servico::excluir_por_id(id) {
        Ok(_) => Flash::success(Redirect::to("/clientes"), "Cliente excluído com sucesso"),
        Err(e) => Flash::error(Redirect::to("/clientes"), e),
    }
}

fn erro_flash(flash: Option<FlashMessage<'_>>) -> String {
    flash
        .filter(|msg| msg.kind() == "error")
        .map(|msg| msg.message().to_string())
        .unwrap_or_default()
}
