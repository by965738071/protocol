use tokio::net::TcpListener;

pub mod config;
pub mod ffi;
pub mod keyboard;
pub mod tcp;
pub mod websocket;

/**
 * TCP server
 */

pub async fn tcp_server(tcp_addr: &str) -> anyhow::Result<()> {
    let listener = TcpListener::bind(tcp_addr).await?;
    log::debug!("TCP server running on port:{}", tcp_addr);

    while let Ok((stream, addr)) = listener.accept().await {
        let result = tcp::tcp::Server::new().handler_client(stream, addr).await;
        if let Err(e) = result {
            log::debug!("ip -> {}  handler error -> {}", addr, e);
        }
    }
    Ok(())
}

/// WEBSOCKET server
pub async fn websocket_server(ws_addr: &str) -> anyhow::Result<()> {
    let server = TcpListener::bind(ws_addr).await?;
    log::debug!("WEBSOCKET server running on port:{}", ws_addr);

    while let Ok((stream, addr)) = server.accept().await {
        tokio::spawn(websocket::websocket::Websocket::accept_connection(
            stream, addr,
        ));
    }
    Ok(())
}
