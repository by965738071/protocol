use common::{appconfig::CONFIG, logconfig::config_tracing_log};
use server::{http_server, tcp_server};

// pub mod codec;
pub mod ffi_cs;
pub mod ffi_java;
pub mod handle;
pub mod http;
pub mod log4rs;
pub mod server;
pub mod tcpcodec;

#[tokio::main]
pub async fn main() -> anyhow::Result<()> {
    let _workd_guard = config_tracing_log()?;
    let server_config = &CONFIG.server;
    let tcp_addr = &server_config.tcp;
    let http_addr = &server_config.http;

    tokio::spawn(async {
        http_server(http_addr)
            .await
            .expect("start http server error");
    });

    tcp_server(tcp_addr).await?;

    Ok(())
}
