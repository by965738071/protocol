use futures::{SinkExt, TryStreamExt};
use lazy_static::lazy_static;
use serde::{Deserialize, Serialize};

use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{Arc, Mutex},
};
use tokio::{
    net::TcpStream,
    sync::mpsc::{self},
};
use tokio_util::codec::{FramedRead, FramedWrite, LinesCodec};

use crate::ffi_java::call_java_callback;

lazy_static! {
    pub static ref CLIENTS: Arc<Mutex<HashMap<String, Client>>> =
        Arc::new(Mutex::new(HashMap::new()));
    pub static ref CHANNEL_MSG: Arc<Mutex<HashMap<String, mpsc::Receiver<String>>>> =
        Arc::new(Mutex::new(HashMap::new()));
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Transform {
    msg: String,
}

#[derive(Debug, Clone)]
pub struct Client {
    write_tx: mpsc::Sender<String>,
}

#[derive(Default, Debug, Clone)]
pub struct Server {}

impl Server {
    pub fn new() -> Server {
        Default::default()
    }

    pub async fn handler_client(
        &mut self,
        stream: TcpStream,
        addr: SocketAddr,
    ) -> anyhow::Result<()> {
        tokio::spawn(async move {
            log::info!("ip -> {} connected to server", addr);

            let (stream_reader, stream_writer) = stream.into_split();
            let mut framed_reader = FramedRead::new(stream_reader, LinesCodec::new());
            let mut framed_writer = FramedWrite::new(stream_writer, LinesCodec::new());

            let (http_tx, mut http_rx) = mpsc::channel::<String>(10);

            {
                let mut write_client = CLIENTS.lock().unwrap();
                let new_client = Client { write_tx: http_tx };
                write_client
                    .entry(addr.to_string())
                    .or_insert(new_client.clone());
            }

            let mut paused = false;

            loop {
                tokio::select! {
                    read_result = framed_reader.try_next() => {
                        if !paused {
                            match read_result {
                                Ok(data) => {
                                    match data {
                                        Some(data) =>{
                                            log::info!("ip -> {} received message: ->{}", addr,&data);
                                            handler_revice_msg(addr,data).await;

                                        },
                                        None => {
                                            log::info!("ip -> {} disconnected server ", addr);
                                            let mut write_clients = CLIENTS.lock().unwrap();
                                            write_clients.remove(&addr.to_string());
                                            log::info!("ip -> {} by removed", addr);
                                            break;
                                        }
                                    }
                                },
                                Err(err) => {
                                    log::info!("ip -> {} error {}", addr, err);
                                    break;
                                }
                            }
                        }
                    },
                    result1 = http_rx.recv() => {
                        match result1 {
                            Some(data) => {
                                log::info!("ip -> {} received message -> {}", addr,data);
                                // paused = true;
                                if let Err(e) = framed_writer.send(&data).await {
                                    log::info!("ip-> {} send message ->{} error -> {}", addr, (data), e);
                                }
                            },
                            None => {
                                log::info!("No data received, waiting...");
                            }
                        }
                    }
                }
            }
        });

        Ok(())
    }
}

pub async fn send_message_to_client(
    addr: Option<SocketAddr>,
    r#type: String,
    message: String,
) -> anyhow::Result<()> {
    let lock = CLIENTS.lock().unwrap();

    let clients = lock.clone();

    if let Some(addr) = addr {
        let client = clients.get(&addr.to_string());
        if let Some(cli) = client {
            match cli.write_tx.try_send(serde_json::to_string(&message)?) {
                Ok(_) => {
                    log::info!("ip -> {} send  addr msg success ", addr);
                }
                Err(e) => {
                    log::info!("ip -> {} send msg  addr error  {}", addr, e);
                }
            }
        } else {
            log::info!("ip -> {} get client not found from cache pool", addr);
        }
    } else {
        for (key, client) in clients {
            let send_result = client.write_tx.try_send(serde_json::to_string(&message)?);

            match send_result {
                Ok(_) => {
                    log::info!("ip -> {} send msg success ", key);
                }
                Err(e) => {
                    log::info!("ip -> {} send msg error  {}", key, e);
                }
            }
        }
    }

    Ok(())
}

/**
 * 处理客户端消息
 */
pub async fn handler_revice_msg(_addr: SocketAddr, data: String) {
    call_java_callback(data.clone());
}
