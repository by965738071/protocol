use crate::server::start_server;

mod codec;
mod ffi_cs;
mod ffi_java;
mod handle;
mod http;
mod log4rs;
mod server;


fn main() {
    start_server();
}