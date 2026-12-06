mod db;
mod models;
mod routes;

use db::{init_db, DbConn};
use rocket::fairing::{Fairing, Info, Kind};
use rocket::http::Header;
use rocket::{options, routes, Request, Response};
use std::sync::Mutex;

pub struct Cors;

#[rocket::async_trait]
impl Fairing for Cors {
    fn info(&self) -> Info {
        Info {
            name: "Liberando CORS na API",
            kind: Kind::Response,
        }
    }

    async fn on_response<'r>(&self, _request: &'r Request<'_>, response: &mut Response<'r>) {
        response.set_header(Header::new("Access-Control-Allow-Origin", "*"));
        response.set_header(Header::new(
            "Access-Control-Allow-Methods",
            "POST, GET, PUT, DELETE, OPTIONS",
        ));
        response.set_header(Header::new("Access-Control-Allow-Headers", "*"));
        response.set_header(Header::new("Access-Control-Allow-Credentials", "true"));
    }
}

#[options("/<_..>")]
fn all_options() -> &'static str {
    ""
}

#[rocket::launch]
fn rocket() -> _ {
    let conn = init_db("carrinho.db").expect("Falha ao conectar com SQLite");

    rocket::build()
        .manage(DbConn(Mutex::new(conn)))
        .attach(Cors)
        .mount(
            "/api",
            routes![
                all_options,
                routes::criar_cliente,
                routes::login_cliente,
                routes::listar_clientes,
                routes::buscar_cliente_por_id,
                routes::atualizar_cliente,
                routes::deletar_cliente,
                routes::listar_produtos,
                routes::adicionar_dados_pedido,
                routes::ver_carrinho,
                routes::remover_item_carrinho,
                routes::finalizar_carrinho,
            ],
        )
}