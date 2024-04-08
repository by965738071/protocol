use crate::server::start_server;

pub mod codec;
pub mod ffi_cs;
pub mod ffi_java;
pub mod handle;
pub mod http;
pub mod log4rs;
pub mod server;


fn main() -> anyhow::Result<()> {
    start_server();

    Ok(())
}
