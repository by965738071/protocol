use common::{appconfig::CONFIG, dbconfig::build_pool_orm};
use salvo::{conn::TcpListener, Listener, Router, Server};

#[tokio::main]
pub async fn main() -> anyhow::Result<()> {
    //init database;
    build_pool_orm().await?;

    //TODO
    // init cache;

    let http_addr = &CONFIG.server.http;
    let router = Router::new();
    let acceptor = TcpListener::new(http_addr).bind().await;
    Server::new(acceptor).try_serve(router).await?;

    Ok(())
}
