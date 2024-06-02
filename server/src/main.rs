use common::{appconfig::CONFIG, logconfig::config_tracing_log};

use server::{http_server, tcp_server, websocket_server};

// pub mod ffi;
pub mod http;

pub mod keyboard;
pub mod model;
pub mod tcp;
pub mod websocket;

pub fn main() -> anyhow::Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();

    let _workd_guard = config_tracing_log()?;

    if std::env::var_os("RUST_LOG").is_none() {
        std::env::set_var(
            "RUST_LOG",
            "example_print_request_response=debug,tower_http=debug,sqlx=debug,axum=debug",
        );
    }
    let server_config = &CONFIG.server;
    let tcp_addr = &server_config.tcp;

    let http_addr = &server_config.http;

    let ws_addr = &server_config.ws;

    log::debug!("program running on pid ={}", std::process::id());

    runtime.spawn(http_server(http_addr));

    runtime.spawn(websocket_server(ws_addr));

    runtime
        .block_on(tcp_server(tcp_addr))
        .expect("start tcp server error");

    Ok(())
}
