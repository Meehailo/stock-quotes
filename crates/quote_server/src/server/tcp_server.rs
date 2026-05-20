use std::net::TcpListener;

use common::error::AppError;

use crate::config::server_config::ServerConfig;
use crate::server::command_dispatcher::CommandDispatcher;
use crate::server::connection_handler::ConnectionHandler;

pub struct TcpCommandServer {
    config: ServerConfig,
    command_dispatcher: CommandDispatcher,
}

impl TcpCommandServer {
    pub fn new(config: ServerConfig, command_dispatcher: CommandDispatcher) -> Self {
        Self {
            config,
            command_dispatcher,
        }
    }

    pub fn run(&self) -> Result<(), AppError> {
        let listener =
            TcpListener::bind(self.config.bind_address()).map_err(|_| AppError::TcpError)?;

        for incoming_stream in listener.incoming() {
            let mut tcp_stream = match incoming_stream {
                Ok(stream) => stream,
                Err(_) => continue,
            };

            if let Err(error) = ConnectionHandler::handle_client_connection(
                &mut tcp_stream,
                &self.command_dispatcher,
            ) {
                eprintln!("connection failed: {:?}", error);
            }
        }

        Ok(())
    }
}
