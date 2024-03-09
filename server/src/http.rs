use std::{convert::Infallible, net::SocketAddr, time::Duration, vec};

use axum::{
    extract,
    response::{sse::Event, Sse},
    Json,
};

use futures::{stream, Stream};
use serde::{Deserialize, Serialize};
use tokio_stream::StreamExt;

use crate::handle::{self, CLIENTS};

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

async fn _sse_handler() -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    // A `Stream` that repeats an event every second
    //
    // You can also create streams from tokio channels using the wrappers in
    // https://docs.rs/tokio-stream
    let stream = stream::repeat_with(|| Event::default().data("hi!"))
        .map(Ok)
        .throttle(Duration::from_secs(1));

    Sse::new(stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(Duration::from_secs(1))
            .text("keep-alive-text"),
    )
}

pub async fn info() -> Json<Vec<Client>> {
    let clients = CLIENTS.lock().unwrap();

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
