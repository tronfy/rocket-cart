#[macro_use]
extern crate rocket;

mod config;
mod dtos;
mod models;
mod modelviews;
mod repositorios;
mod servicos;

mod controllers {
    pub mod clientes_controller;
    pub mod compras_controller;
    pub mod home_controller;
}

use controllers::{clientes_controller, compras_controller, home_controller};
use rocket::fs::{FileServer, relative};
use rocket_dyn_templates::Template;

#[launch]
fn rocket() -> _ {
    rocket::build()
        .mount(
            "/",
            routes![
                home_controller::index,
                compras_controller::index,
                compras_controller::adicionar,
                compras_controller::carrinho,
                compras_controller::excluir_item,
                clientes_controller::index,
                clientes_controller::novo,
                clientes_controller::criar,
                clientes_controller::editar,
                clientes_controller::alterar,
                clientes_controller::excluir,
            ],
        )
        .mount("/static", FileServer::from(relative!("static")))
        .attach(Template::fairing())
}
