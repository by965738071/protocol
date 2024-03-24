use crate::{http, log4rs::init_log};
use axum::{
    routing::{get, post},
    Router,
};
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;

pub fn start_server() {
    let init_log = init_log();
    log::info!("init log {:?}", init_log);
    let tcp_address = "0.0.0.0:4000";

    let http_address = "0.0.0.0:3000";

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();

    runtime.spawn(async move {
        let listener = TcpListener::bind(tcp_address).await.unwrap();

        log::info!("TCP server running on {}", tcp_address);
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

    runtime.block_on(async {
        let cors = CorsLayer::permissive();
        let app = Router::new()
            .route("/", get(http::hello))
            .route("/info", get(http::info))
            .route("/msg", post(http::msg))
            .layer(cors);
        let listener_result = TcpListener::bind(http_address).await;
        match listener_result {
            Ok(listener) => {
                let http_server = axum::serve(listener, app).await;
                log::info!("HTTP server running on  {:?}", http_server);
            }
            Err(err) => {
                log::info!("TCP server error {:?}", err);
            }
        }
    });
}
