use crate::http::{self, handler_web_socket};
use axum::{
    routing::{get, post},
    Router,
};

use common::{appconfig::CONFIG, logconfig::config_tracing_log};
use std::process;
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;

pub fn start_server() -> anyhow::Result<()> {
    let _workd_guard = config_tracing_log()?;
    let server_config = &CONFIG.server;
    let tcp_addr = &server_config.tcp;
    let http_addr = &server_config.http;

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();

    runtime.spawn(async move {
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
                    let result = crate::handle::Server::new()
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
    });

    runtime.block_on(async move {
        start_http_server(http_addr)
            .await
            .map_err(|e| tracing::error!("{}", e))
            .unwrap();
    });
    Ok(())
}

pub async fn start_http_server(addr: &str) -> anyhow::Result<()> {
    let cors = CorsLayer::permissive();
    let app_router = Router::new()
        .route("/", get(http::hello))
        .route("/info", get(http::info))
        .route("/msg", post(http::msg))
        .route("/ws", get(handler_web_socket))
        .layer(cors);

    let listener = TcpListener::bind(addr).await?;
    tracing::info!("HTTP server running on port: {}", addr);

    axum::serve(listener, app_router).await?;

    Ok(())
}
