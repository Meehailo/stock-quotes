use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

use common::error::AppError;
use common::protocol::parser::ProtocolParser;

use crate::server::command_dispatcher::CommandDispatcher;

pub struct ConnectionHandler;

impl ConnectionHandler {
    pub fn handle_client_connection(
        stream: &mut TcpStream,
        command_dispatcher: &CommandDispatcher,
    ) -> Result<(), AppError> {
        let raw_command = Self::read_command_from_stream(stream)?;
        let parsed_command = ProtocolParser::parse_client_command(&raw_command)?;
        let response = command_dispatcher.dispatch(parsed_command)?;

        Self::write_response_to_stream(stream, &response)
    }

    pub fn read_command_from_stream(stream: &mut TcpStream) -> Result<String, AppError> {
        let mut reader = BufReader::new(stream.try_clone()?);
        let mut raw_command = String::new();

        reader.read_line(&mut raw_command)?;

        let trimmed_command = raw_command.trim().to_string();
        if trimmed_command.is_empty() {
            return Err(AppError::InvalidCommandFormat);
        }

        Ok(trimmed_command)
    }

    pub fn write_response_to_stream(
        stream: &mut TcpStream,
        response: &str,
    ) -> Result<(), AppError> {
        stream.write_all(response.as_bytes())?;
        stream.write_all(b"\n")?;
        stream.flush()?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    use crate::generator::ticker_catalog::TickerCatalog;
    use crate::server::command_dispatcher::CommandDispatcher;
    use crate::streaming::stream_manager::StreamManager;

    use super::ConnectionHandler;

    fn connected_pair() -> (TcpStream, TcpStream) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();

        let client_handle = thread::spawn(move || TcpStream::connect(address).unwrap());
        let (server_stream, _) = listener.accept().unwrap();
        let client_stream = client_handle.join().unwrap();

        (client_stream, server_stream)
    }

    fn dispatcher() -> CommandDispatcher {
        let stream_manager = Arc::new(StreamManager::new(
            TickerCatalog::from_list(vec!["AAPL".to_string()]),
            Duration::from_secs(1),
        ));

        CommandDispatcher::new(stream_manager)
    }

    #[test]
    fn reads_command_from_stream() {
        let (mut client_stream, mut server_stream) = connected_pair();
        client_stream.write_all(b"HELP\n").unwrap();

        let command = ConnectionHandler::read_command_from_stream(&mut server_stream).unwrap();

        assert_eq!(command, "HELP");
    }

    #[test]
    fn writes_response_to_stream() {
        let (client_stream, mut server_stream) = connected_pair();

        ConnectionHandler::write_response_to_stream(&mut server_stream, "OK HELP").unwrap();

        let mut reader = BufReader::new(client_stream);
        let mut response = String::new();
        reader.read_line(&mut response).unwrap();

        assert_eq!(response.trim(), "OK HELP");
    }

    #[test]
    fn handles_client_connection() {
        let (mut client_stream, mut server_stream) = connected_pair();
        client_stream.write_all(b"LIST\n").unwrap();

        ConnectionHandler::handle_client_connection(&mut server_stream, &dispatcher()).unwrap();

        let mut reader = BufReader::new(client_stream);
        let mut response = String::new();
        reader.read_line(&mut response).unwrap();

        assert_eq!(response.trim(), "OK LIST AAPL");
    }
}
