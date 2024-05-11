use common::{appconfig::CONFIG, logconfig::config_tracing_log};
use server::{http_server, tcp_server, websocket_server};

// pub mod codec;
pub mod ffi_cs;
pub mod ffi_java;
pub mod http;
pub mod log4rs;
pub mod server;
pub mod tcp;
pub mod tcpcodec;
pub mod websocket;
pub mod udp;

pub fn main() -> anyhow::Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();

    let _workd_guard = config_tracing_log()?;
    let server_config = &CONFIG.server;
    let tcp_addr = &server_config.tcp;

    let http_addr = &server_config.http;

    let ws_addr = &server_config.ws;

    tracing::info!("program running on pid ={}", std::process::id());

    runtime.spawn(http_server(http_addr));

    runtime.spawn(websocket_server(ws_addr));

    runtime
        .block_on(tcp_server(tcp_addr))
        .expect("start tcp server error");

    Ok(())
}
