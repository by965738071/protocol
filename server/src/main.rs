use crate::server::start_server;


pub mod codec;
pub mod ffi_cs;
pub mod ffi_java;
pub mod handle;
pub mod http;
pub mod log4rs;
pub mod server;
pub mod trace;


fn main() {
    tracing::debug!("hello");
    start_server();
}
