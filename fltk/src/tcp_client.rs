use std::net::SocketAddrV4;

use anyhow::Result;
use common::appconfig::CONFIG;
use futures::{SinkExt, TryStreamExt};
use tokio::net::TcpStream;
use tokio_util::codec::{FramedRead, FramedWrite, LinesCodec};

#[tokio::main]
pub async fn main() -> Result<()> {
    let tcp_config = &CONFIG.client.tcp;

    let socket_addr: SocketAddrV4 = tcp_config.parse::<SocketAddrV4>()?;

    loop {
        match TcpStream::connect(socket_addr).await {
            Ok(mut stream) => {
                let (stream_reader, stream_writer) = stream.into_split();
                let mut framed_reader = FramedRead::new(stream_reader, LinesCodec::new());
                let mut framed_writer = FramedWrite::new(stream_writer, LinesCodec::new());

                loop {
                    match framed_reader.try_next().await {
                        Ok(n) => match n {
                            Some(data) => {
                                framed_writer.send(&data).await;
                            }
                            None => {
                                println!("duan kai ");
                            },
                        },

                        Err(e) => {
                            println!(" 为啥 端口 {:?}",e);
                            break;
                        },
                    }
                }
            }

            Err(err) => {
                 println!("{err}");
            }
        }
    }
}
