mod app;
mod config;
mod output;
mod tcp;
mod udp;

fn main() {
    if let Err(error) = app::run() {
        eprintln!("client failed: {:?}", error);
    }
}
