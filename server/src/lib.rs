// pub mod codec;
pub mod ffi;
pub mod http;

pub mod model;

pub mod tcp;
pub mod websocket;

use axum::{routing::get, Router};

use crate::{http::http::build_router, model::hello};

use common::dbconfig::build_pool_orm;
use tokio::net::TcpListener;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

/**
 * TCP server
 */
pub async fn tcp_server(tcp_addr: &str) -> anyhow::Result<()> {
    let listener = TcpListener::bind(tcp_addr)
        .await
        .map_err(|e| tracing::error!("{}", e))
        .unwrap();
    tracing::info!("TCP server running on port:{}", tcp_addr);

    loop {
        match listener.accept().await {
            Ok((stream, addr)) => {
                let result = crate::tcp::tcp::Server::new()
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

/**
 * HTTP server
 */
pub async fn http_server(http_addr: &str) -> anyhow::Result<()> {
    build_pool_orm().await?;
    let app_router = build_router().await;

    let listener = TcpListener::bind(http_addr).await?;
    tracing::info!("HTTP server running on port:{}", http_addr);
    axum::serve(listener, app_router).await?;
    Ok(())
}

/**
 * WEBSOCKET server
 */
pub async fn websocket_server(ws_addr: &str) -> anyhow::Result<()> {
    let server = TcpListener::bind(ws_addr).await.unwrap();
    tracing::info!("WEBSOCKET server running on port:{}", ws_addr);

    while let Ok((stream, addr)) = server.accept().await {
        tokio::spawn(websocket::websocket::Websocket::accept_connection(
            stream, addr,
        ));
    }

    Ok(())
}
