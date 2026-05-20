use crate::server::tcp_server;
mod app;
mod config;
mod generator;
mod server;
mod state;
mod streaming;

fn main() {
    if let Err(error) = app::run() {
        eprintln!("server failed: {:?}", error);
    }
}
