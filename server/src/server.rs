use crate::{http, websocket};
use axum::{
    routing::{get, post},
    Router,
};

use std::process;
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;

pub async fn tcp_server(tcp_addr: &str) -> anyhow::Result<()> {
    let listener = TcpListener::bind(tcp_addr)
        .await
        .map_err(|e| tracing::error!("{}", e))
        .unwrap();
    tracing::info!(
        "TCP server running on port:{},pid:{}",
        tcp_addr,
        process::id()
    );

    loop {
        match listener.accept().await {
            Ok((stream, addr)) => {
                let result = crate::tcp::Server::new()
                    .handler_client(stream, addr)
                    .await;
                if let Err(e) = result {
                    tracing::info!("ip -> {}  handler error -> {}", addr, e);
                }
            }
            Err(err) => {
                tracing::info!("connection error {}", err);
            }
        }
    }
}

pub async fn http_server(http_addr: &str) -> anyhow::Result<()> {
    let cors = CorsLayer::permissive();
    let app_router = Router::new()
        .route("/", get(http::hello))
        /* .route("/info", get(http::info))
        .route("/msg", post(http::msg)) 
        .route("/ws", get(http::handler_web_socket))*/
        .layer(cors);

    let listener = TcpListener::bind(http_addr).await?;
    tracing::info!("HTTP server running on port: {}", http_addr);
    axum::serve(listener, app_router).await?;
    Ok(())
}


pub async fn websocket_server(ws_addr:&str) ->anyhow::Result<()> {
     let server = TcpListener::bind(ws_addr).await.unwrap();

        while let Ok((stream, addr)) = server.accept().await {
            tokio::spawn(websocket::Websocket::accept_connection(stream,addr));
        }

        Ok(())
}