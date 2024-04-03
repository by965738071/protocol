use std::{collections::HashMap, net::SocketAddr, vec};

use axum::{
    extract::{self, WebSocketUpgrade},
    response::Response,
    Json,
};

use futures::{SinkExt, StreamExt};
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use tokio::sync::{
    mpsc::{self, UnboundedReceiver, UnboundedSender},
    RwLock,
};

use crate::handle::{self, CLIENTS};

pub static WEBSOCKETS: Lazy<RwLock<HashMap<String, UnboundedSender<axum::extract::ws::Message>>>> =
    Lazy::new(|| RwLock::new(HashMap::new()));

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Client {
    ip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub ip: Option<String>,
    pub r#type: String,
    pub msg: String,
}

pub async fn hello() -> &'static str {
    "Hello,World"
}

pub async fn handler_web_socket(
    ws: WebSocketUpgrade,
    req: axum::http::Request<axum::body::Body>,
) -> Response {
    ws.on_failed_upgrade(|error| {
        log::info!("websocket server error: {:?}", error);
    })
    .on_upgrade(|mut socket| async move {
        let header = socket.protocol();
        if header.is_some() {
            let header = header.unwrap();
        }

        let (mut sender, mut revicer) = socket.split();

        let (tx, mut rx): (
            UnboundedSender<axum::extract::ws::Message>,
            UnboundedReceiver<axum::extract::ws::Message>,
        ) = mpsc::unbounded_channel();

        let mut websockets = WEBSOCKETS.write().await;
        websockets.entry("".to_string()).or_insert(tx);

        tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                if sender.send(msg).await.is_err() {
                    // log::info!("websocket ip -> {} disconnected",);
                    sender.close().await.unwrap();
                    return;
                }
            }
        });

        while let Some(msg) = revicer.next().await {
            if let Ok(msg) = msg {
                match msg {
                    extract::ws::Message::Text(text) => {}
                    extract::ws::Message::Binary(binary) => {}
                    extract::ws::Message::Ping(ping) => {}
                    extract::ws::Message::Pong(pong) => {}
                    extract::ws::Message::Close(close) => {}
                }
            } else {
                //  log::info!("websocket ip -> {} disconnected",);
                return;
            };
        }
    })
}

pub async fn info() -> Json<Vec<Client>> {
    let clients = CLIENTS.read().unwrap();

    let clients = clients.clone();

    let keys: Vec<_> = clients.keys().cloned().collect();

    let mut clients_json = vec![];

    for ele in keys {
        clients_json.push(Client { ip: ele });
    }
    Json(clients_json)
}

pub async fn msg(extract::Json(Message { ip, r#type, msg }): extract::Json<Message>) {
    log::info!(
        "send data -> type={:?} data={:?} to addr -> {:?}",
        &r#type,
        &msg,
        &ip
    );

    if ip.is_some() {
        let addr = ip.unwrap();
        let parse_result = addr.parse::<SocketAddr>();
        if let Ok(addr) = parse_result {
            let send = handle::send_message_to_client(Some(addr), r#type, msg).await;
            log::info!("send data result {:?}", send);
        }
    } else {
        let send = handle::send_message_to_client(None, r#type, msg).await;
        log::info!("send data result {:?}", send);
    }
}
