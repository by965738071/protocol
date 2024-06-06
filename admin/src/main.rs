use salvo::{conn::TcpListener, Listener, Router, Server};
use salvo::cors::Cors;
use salvo::jwt_auth::{ConstDecoder, HeaderFinder, JwtAuth};

use common::{appconfig::CONFIG, dbconfig::build_pool_orm};
use config::claims::Claims;

use crate::config::claims::claims_auth_handler;
use crate::control::menu_control::{add_menu, del_menu};
use crate::control::role_control::{add_role, del_role};
use crate::control::user_control::{add_user, del_user, user_page};

mod config;
mod control;
mod entity;
mod service;
mod vo;

#[tokio::main]
pub async fn main() -> anyhow::Result<()> {
    //init database;
    build_pool_orm().await?;

    //TODO
    // init cache;
    let cors_handler = Cors::permissive().into_handler();
    let secret = &CONFIG.server.token.secret;
    let auth_handler: JwtAuth<Claims, _> =
        JwtAuth::new(ConstDecoder::from_secret(secret.as_bytes()))
            .finders(vec![Box::new(HeaderFinder::new())])
            .force_passed(false);

    let http_addr = &CONFIG.server.http;
    let acceptor = TcpListener::new(http_addr).bind().await;
    let router = Router::with_hoop(cors_handler)
        .push(Router::with_path("/login").post(control::index_control::login))
        .push(Router::with_path("/logout").post(control::index_control::logout))
        .push(
            Router::new().hoop(claims_auth_handler)
                .push(Router::with_path("/add_user").post(add_user))
                .push(Router::with_path("/del_user").get(del_user))
                .push(Router::with_path("/page_user").post(user_page))
                .push(Router::with_path("/add_role").post(add_role))
                .push(Router::with_path("/del_role").get(del_role))
                .push(Router::with_path("/add_menu").post(add_menu))
                .push(Router::with_path("/del_menu").get(del_menu))
        );


    let server = Server::new(acceptor);
    let handle = server.handle();
    server.serve(router).await;

    Ok(())
}
