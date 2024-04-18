use std::{collections::HashMap, net::SocketAddr, vec};

use axum::{
    extract::WebSocketUpgrade,
    response::{Html, Response},
    Json,
};

use futures::{SinkExt, StreamExt, TryStreamExt};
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

pub async fn hello() -> Html<&'static str> {
    Html(
        r#"
        <!DOCTYPE html>
        <html lang="en">
        <head>
            <meta charset="UTF-8">
            <meta name="viewport" content="width=device-width, initial-scale=1.0">
            <title>Welcome to My Animated SVG Website</title>
            <style>
                body {
                    font-family: Arial, sans-serif;
                    background-color: #f0f0f0;
                    margin: 0;
                    padding: 0;
                }
                .container {
                    width: 80%;
                    margin: 100px auto;
                    text-align: center;
                }
                #svg-container {
                    width: 200px;
                    height: 200px;
                }
                #hello-text {
                    font-size: 24px;
                    fill: #333;
                    animation: moveIn 2s ease-in-out infinite alternate;
                }
                @keyframes moveIn {
                    from {
                        transform: translateX(-50px);
                    }
                    to {
                        transform: translateX(50px);
                    }
                }
            </style>
        </head>
        <body>
            <div class="container">
                <div id="svg-container">
                    <svg width="200" height="100" xmlns="http://www.w3.org/2000/svg">
                        <text id="hello-text" x="10" y="50">Hello, World</text>
                    </svg>
                </div>
            </div>
        </body>
        </html>
    "#,
    )
}

pub async fn handler_web_socket(
    ws: WebSocketUpgrade,
    req: axum::http::Request<axum::body::Body>,
) -> Response {
    let origin: String = req
        .headers()
        .get("origin")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    let log_origin = origin.clone();

    ws.on_failed_upgrade(|error| {
        tracing::info!("websocket server error: {:?}", error);
    })
    .on_upgrade(|socket| async move {
        tracing::info!(" ip -> {} connected websocket", &origin);
        let (mut sender, mut revicer) = socket.split();

        let (tx, mut rx): (
            UnboundedSender<axum::extract::ws::Message>,
            UnboundedReceiver<axum::extract::ws::Message>,
        ) = mpsc::unbounded_channel();

        let mut websockets = WEBSOCKETS.write().await;
        websockets.entry(origin.clone()).or_insert(tx);

        tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                if sender.send(msg).await.is_err() {
                    tracing::info!("websocket ip -> {:?} disconnected", &origin);
                    sender.close().await.unwrap();
                    return;
                }
            }
        });

        while let Ok(Some(msg)) = revicer.try_next().await {
            match msg {
                axum::extract::ws::Message::Text(text) => {
                    tracing::info!(
                        "receiver {} websocket string msg -> {:?}",
                        &log_origin,
                        text
                    );
                }
                axum::extract::ws::Message::Binary(binary) => {
                    tracing::info!(
                        "receiver {} websocket binary msg -> {:?}",
                        &log_origin,
                        binary
                    );
                }
                axum::extract::ws::Message::Ping(ping) => {
                    tracing::info!("receiver {} websocket ping msg -> {:?}", &log_origin, ping);
                }
                axum::extract::ws::Message::Pong(pong) => {
                    tracing::info!("receiver {} websocket pong msg -> {:?}", &log_origin, pong);
                }
                axum::extract::ws::Message::Close(close) => {
                    tracing::info!(
                        "receiver {} websocket close msg -> {:?}",
                        &log_origin,
                        close
                    );
                }
            }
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

pub async fn msg(Json(Message { ip, r#type, msg }): Json<Message>) {
    tracing::info!(
        "send data -> type={:?} data={:?} to addr -> {:?}",
        &r#type,
        &msg,
        &ip
    );

    match ip {
        Some(ip) => {
            let parse_result = ip.parse::<SocketAddr>();
            if let Ok(addr) = parse_result {
                let send = handle::send_message_to_client(Some(addr), r#type, msg).await;
                tracing::info!("send data result {:?}", send);
            }
        }
        None => {
            let send = handle::send_message_to_client(None, r#type, msg).await;
            tracing::info!("send data result {:?}", send);
        }
    }
}
