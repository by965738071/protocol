// pub mod codec;
pub mod ffi;
pub mod http;

pub mod model;

pub mod tcp;
pub mod websocket;
 
use axum::{
    routing::{get, post},
    Router,
};

use crate::model::hello;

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
                let result = crate::tcp::tcp::Server::new().handler_client(stream, addr).await;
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
    let cors = CorsLayer::permissive();
    let app_router = Router::new().route("/", get(hello)).layer(cors).layer(
        TraceLayer::new_for_http()
            .make_span_with(tower_http::trace::DefaultMakeSpan::new().level(tracing::Level::INFO))
            .on_response(tower_http::trace::DefaultOnResponse::new().level(tracing::Level::INFO)),
    );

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
        tokio::spawn(websocket::websocket::Websocket::accept_connection(stream, addr));
    }

    Ok(())
}
