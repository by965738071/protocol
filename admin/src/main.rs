use common::{appconfig::CONFIG, dbconfig::build_pool_orm};
use config::claims::Claims;

use salvo::cors::Cors;
use salvo::handler;
use salvo::jwt_auth::{ConstDecoder, HeaderFinder, JwtAuth};
use salvo::{conn::TcpListener, Listener, Router, Server};
mod config;
mod control;
mod entity;
mod vo;
mod service;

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
            .force_passed(true);

    let http_addr = &CONFIG.server.http;
    let acceptor = TcpListener::new(http_addr).bind().await;
    let router = Router::with_hoop(cors_handler)
        .push(Router::new().post(control::login_control::login))
        .push(Router::new())
        .push(Router::new())
        .push(Router::new())
        .push(Router::new())
        .push(Router::new())
        .push(Router::new())
        .push(Router::new())
        .push(Router::new())
        .push(Router::new())
        .push(Router::new())
        .push(Router::new())
        .push(Router::new())
        .options(handler::empty());

    let server = Server::new(acceptor);

    // 优雅地关闭服务器
    // tokio::spawn(async move {
    //     tokio::time::sleep(std::time::Duration::from_secs(60)).await;
    //     handle.stop_graceful(None);
    // });
    let handle = server.handle();
    server.serve(router).await;

    Ok(())
}
