use std::net::SocketAddrV4;

use anyhow::Result;
use common::appconfig::CONFIG;
use futures::TryStreamExt;
use tokio::net::TcpStream;
use tokio_util::codec::{FramedRead, FramedWrite, LinesCodec};

#[tokio::main]
pub async fn main() -> Result<()> {
    let tcp_config = &CONFIG.server.tcp;

    let socket_addr: SocketAddrV4 = tcp_config.parse::<SocketAddrV4>()?;

    loop {
        match TcpStream::connect(socket_addr).await {
            Ok(mut stream) => {
                let (stream_reader, stream_writer) = stream.into_split();
                let mut framed_reader = FramedRead::new(stream_reader, LinesCodec::new());
                let mut framed_writer = FramedWrite::new(stream_writer, LinesCodec::new());

                'reader_loop: loop {
                    match framed_reader.try_next().await {
                        Ok(n) => match n {
                            Some(data) => {}
                            None => {
                                break 'reader_loop;
                            }
                        },

                        Err(e) => {
                            break 'reader_loop;
                        }
                    }
                }
            }

            Err(err) => {
                continue;
            }
        }
    }
}
