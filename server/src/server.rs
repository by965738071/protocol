use std::process;
use common::config::CONFIG;
use common::log::config_tracing;
use crate::{
    http::{self, handler_web_socket},
    log4rs::init_log,
};
use axum::{
    routing::{get, post},
    Router,
};
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;

pub fn start_server() {
    config_tracing();
    let init_log = init_log();
    //log::info!("init log {:?}", init_log);
    log::info!("adfb");
    let server_config = &CONFIG.server;
    let tcp_addr = server_config.get_tcp();
    let http_addr = server_config.get_http();

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();

    runtime.spawn(async move {
        let listener = TcpListener::bind(tcp_addr).await.unwrap();
        log::info!(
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
                        log::info!("ip -> {} error -> {}", addr, e);
                    }
                }
                Err(err) => {
                    log::info!("connection error {}", err);
                }
            }
        }
    });

    runtime.block_on(async move {
        start_http_server(http_addr)
            .await
            .expect("run http server error");
    });
}

pub async fn start_http_server(addr: &str) -> anyhow::Result<()> {
    let cors = CorsLayer::permissive();
    let app_router = Router::new()
        .route("/", get(http::hello))
        .route("/info", get(http::info))
        .route("/msg", post(http::msg))
        .route("/ws", get(handler_web_socket))
        .layer(cors);

    let listener_result = TcpListener::bind(addr).await;
    log::info!("HTTP server running on port: {}", addr);

    match listener_result {
        Ok(listener) => {
            let http_server = axum::serve(listener, app_router).await;
            log::info!("http server error: {:?}", http_server);
        }
        Err(err) => {
            log::info!("http server error {:?}", err);
        }
    }
    Ok(())
}
