use std::collections::HashSet;
use std::io::ErrorKind;
use std::net::UdpSocket;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use common::error::AppError;
use common::model::stock_quote::StockQuote;
use common::net::udp_endpoint::UdpEndpoint;
use common::protocol::message::UdpMessage;
use common::serialization::quote_codec::{MessageCodec, TextMessageCodec};

use crate::streaming::stream_manager::StreamManager;

#[derive(Debug, Clone)]
pub enum WorkerCommand {
    Quote(StockQuote),
    Shutdown,
}

pub struct StreamWorker {
    session_id: String,
    destination: UdpEndpoint,
    subscribed_tickers: HashSet<String>,
    command_receiver: Receiver<WorkerCommand>,
    stream_manager: Arc<StreamManager>,
}

impl StreamWorker {
    pub fn new(
        session_id: String,
        destination: UdpEndpoint,
        subscribed_tickers: Vec<String>,
        command_receiver: Receiver<WorkerCommand>,
        stream_manager: Arc<StreamManager>,
    ) -> Self {
        Self {
            session_id,
            destination,
            subscribed_tickers: subscribed_tickers
                .into_iter()
                .map(|ticker| ticker.to_uppercase())
                .collect(),
            command_receiver,
            stream_manager,
        }
    }

    pub fn run(self) -> Result<(), AppError> {
        let udp_socket = UdpSocket::bind("127.0.0.1:0")?;
        udp_socket.set_nonblocking(true)?;

        loop {
            self.handle_incoming_ping_messages(&udp_socket)?;

            match self
                .command_receiver
                .recv_timeout(Duration::from_millis(100))
            {
                Ok(WorkerCommand::Quote(stock_quote)) => {
                    if self.should_send_ticker(&stock_quote.ticker) {
                        self.send_quote(&udp_socket, &stock_quote)?;
                    }
                }
                Ok(WorkerCommand::Shutdown) => break,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }

        Ok(())
    }

    fn handle_incoming_ping_messages(&self, udp_socket: &UdpSocket) -> Result<(), AppError> {
        let mut receive_buffer = [0_u8; 1024];

        loop {
            match udp_socket.recv_from(&mut receive_buffer) {
                Ok((bytes_read, source_address)) => {
                    let decoded_message = TextMessageCodec::decode(&receive_buffer[..bytes_read]);

                    if let Ok(UdpMessage::Ping) = decoded_message {
                        self.stream_manager.update_heartbeat(&self.session_id)?;
                        let pong_payload = TextMessageCodec::encode(&UdpMessage::Pong)?;
                        udp_socket.send_to(&pong_payload, source_address)?;
                    }
                }
                Err(error) if error.kind() == ErrorKind::WouldBlock => break,
                Err(error) => return Err(AppError::from(error)),
            }
        }

        Ok(())
    }

    fn send_quote(&self, udp_socket: &UdpSocket, stock_quote: &StockQuote) -> Result<(), AppError> {
        let destination_address = self.destination.to_socket_addr()?;
        let encoded_message = TextMessageCodec::encode(&UdpMessage::Quote(stock_quote.clone()))?;

        udp_socket.send_to(&encoded_message, destination_address)?;

        Ok(())
    }

    pub fn should_send_ticker(&self, ticker: &str) -> bool {
        self.subscribed_tickers
            .contains(&ticker.trim().to_uppercase())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::mpsc;
    use std::time::Duration;

    use common::net::udp_endpoint::UdpEndpoint;

    use crate::generator::ticker_catalog::TickerCatalog;
    use crate::streaming::stream_manager::StreamManager;

    use super::StreamWorker;

    #[test]
    fn filters_tickers_case_insensitively() {
        let (_, command_receiver) = mpsc::channel();
        let stream_manager = Arc::new(StreamManager::new(
            TickerCatalog::from_list(vec!["AAPL".to_string()]),
            Duration::from_secs(1),
        ));
        let worker = StreamWorker::new(
            "session-1".to_string(),
            UdpEndpoint::new("127.0.0.1".to_string(), 4000),
            vec!["AAPL".to_string()],
            command_receiver,
            stream_manager,
        );

        assert!(worker.should_send_ticker("aapl"));
        assert!(!worker.should_send_ticker("tsla"));
    }
}
