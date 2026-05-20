use std::net::UdpSocket;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use common::error::AppError;
use common::net::udp_endpoint::UdpEndpoint;
use common::protocol::command::StreamCommand;

use crate::config::client_config::ClientConfig;
use crate::output::quote_printer::QuotePrinter;
use crate::tcp::command_sender::CommandSender;
use crate::udp::ping_sender::PingSender;
use crate::udp::quote_listener::QuoteListener;

pub fn run() -> Result<(), AppError> {
    let client_config = ClientConfig::from_args()?;
    let udp_socket = UdpSocket::bind(client_config.udp_bind_address())?;
    let listener_socket = udp_socket.try_clone()?;
    let ping_socket = udp_socket.try_clone()?;
    let (server_address_sender, server_address_receiver) = mpsc::channel();

    let ping_interval = Duration::from_secs(client_config.ping_interval_secs);
    thread::spawn(move || {
        let _ = PingSender::run(ping_socket, server_address_receiver, ping_interval);
    });

    let stream_command = StreamCommand::new(
        UdpEndpoint::new(
            client_config.udp_bind_host.clone(),
            client_config.udp_bind_port,
        ),
        client_config.tickers.clone(),
    );
    let server_address = CommandSender::build_server_address(
        &client_config.server_host,
        client_config.server_port,
    );
    let response = CommandSender::send_stream_command(&stream_command, &server_address)?;
    QuotePrinter::print_info(&response);

    QuoteListener::run(listener_socket, server_address_sender)
}
