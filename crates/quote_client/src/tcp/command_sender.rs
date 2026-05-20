use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

use common::error::AppError;
use common::protocol::command::StreamCommand;

pub struct CommandSender;

impl CommandSender {
    pub fn send_stream_command(
        command: &StreamCommand,
        server_address: &str,
    ) -> Result<String, AppError> {
        let mut tcp_stream = TcpStream::connect(server_address).map_err(|_| AppError::TcpError)?;
        let request = Self::build_stream_request(command);

        tcp_stream.write_all(request.as_bytes())?;
        tcp_stream.write_all(b"\n")?;
        tcp_stream.flush()?;

        let mut response_reader = BufReader::new(tcp_stream);
        let mut raw_response = String::new();
        response_reader.read_line(&mut raw_response)?;

        let response = raw_response.trim().to_string();
        if response.is_empty() || !response.starts_with("OK ") {
            return Err(AppError::InvalidServerResponse);
        }

        Ok(response)
    }

    pub fn build_stream_request(command: &StreamCommand) -> String {
        format!(
            "STREAM udp://{} {}",
            command.destination.as_socket_address(),
            command.tickers.join(",")
        )
    }

    pub fn build_server_address(host: &str, port: u16) -> String {
        format!("{}:{}", host, port)
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::thread;

    use common::net::udp_endpoint::UdpEndpoint;
    use common::protocol::command::StreamCommand;

    use super::CommandSender;

    #[test]
    fn builds_stream_request() {
        let command = StreamCommand::new(
            UdpEndpoint::new("127.0.0.1".to_string(), 4001),
            vec!["AAPL".to_string(), "TSLA".to_string()],
        );

        let request = CommandSender::build_stream_request(&command);

        assert_eq!(request, "STREAM udp://127.0.0.1:4001 AAPL,TSLA");
    }

    #[test]
    fn sends_stream_command_to_server() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server_address = listener.local_addr().unwrap();
        let server_handle = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut received_request = String::new();
            reader.read_line(&mut received_request).unwrap();

            let mut writable_stream = stream;
            writable_stream.write_all(b"OK STREAM session-1\n").unwrap();

            received_request.trim().to_string()
        });

        let command = StreamCommand::new(
            UdpEndpoint::new("127.0.0.1".to_string(), 4001),
            vec!["AAPL".to_string()],
        );
        let response =
            CommandSender::send_stream_command(&command, &server_address.to_string()).unwrap();

        assert_eq!(response, "OK STREAM session-1");
        assert_eq!(
            server_handle.join().unwrap(),
            "STREAM udp://127.0.0.1:4001 AAPL"
        );
    }
}
