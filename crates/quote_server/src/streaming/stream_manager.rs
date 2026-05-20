use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use common::error::AppError;
use common::model::stock_quote::StockQuote;
use common::protocol::command::StreamCommand;

use crate::generator::ticker_catalog::TickerCatalog;
use crate::state::client_registry::ClientRegistry;
use crate::streaming::stream_session::StreamSession;
use crate::streaming::stream_worker::{StreamWorker, WorkerCommand};

pub struct StreamManager {
    ticker_catalog: TickerCatalog,
    heartbeat_timeout: Duration,
    session_sequence: AtomicU64,
    client_registry: Mutex<ClientRegistry>,
}

impl StreamManager {
    pub fn new(ticker_catalog: TickerCatalog, heartbeat_timeout: Duration) -> Self {
        Self {
            ticker_catalog,
            heartbeat_timeout,
            session_sequence: AtomicU64::new(1),
            client_registry: Mutex::new(ClientRegistry::new()),
        }
    }

    pub fn start_stream(self: &Arc<Self>, command: StreamCommand) -> Result<String, AppError> {
        self.validate_tickers(&command.tickers)?;

        let session_id = self.next_session_id();
        let stream_session = StreamSession::new(
            session_id.clone(),
            command.destination.clone(),
            command.tickers.clone(),
        );
        let (command_sender, command_receiver) = mpsc::channel::<WorkerCommand>();

        {
            let mut client_registry = self.lock_registry()?;
            client_registry.add_session(stream_session, command_sender);
        }

        let worker = StreamWorker::new(
            session_id.clone(),
            command.destination,
            command.tickers,
            command_receiver,
            self.clone(),
        );

        thread::spawn(move || {
            let _ = worker.run();
        });

        Ok(session_id)
    }

    pub fn stop_stream(&self, session_id: &str) -> Result<(), AppError> {
        let removed_entry = {
            let mut client_registry = self.lock_registry()?;
            client_registry.remove_session(session_id)
        };

        if let Some(session_entry) = removed_entry {
            let _ = session_entry.command_sender.send(WorkerCommand::Shutdown);
        }

        Ok(())
    }

    pub fn stop_expired_streams(&self) -> Result<(), AppError> {
        let expired_session_ids = {
            let client_registry = self.lock_registry()?;
            client_registry.expired_session_ids(self.heartbeat_timeout)
        };

        for session_id in expired_session_ids {
            self.stop_stream(&session_id)?;
        }

        Ok(())
    }

    pub fn update_heartbeat(&self, session_id: &str) -> Result<(), AppError> {
        let mut client_registry = self.lock_registry()?;

        if let Some(stream_session) = client_registry.get_session_mut(session_id) {
            stream_session.touch_heartbeat();
        }

        Ok(())
    }

    pub fn broadcast_quote(&self, stock_quote: StockQuote) -> Result<(), AppError> {
        let sender_clones = {
            let client_registry = self.lock_registry()?;
            client_registry.sender_clones()
        };
        let mut disconnected_session_ids = Vec::new();

        for (session_id, command_sender) in sender_clones {
            if command_sender
                .send(WorkerCommand::Quote(stock_quote.clone()))
                .is_err()
            {
                disconnected_session_ids.push(session_id);
            }
        }

        for session_id in disconnected_session_ids {
            self.stop_stream(&session_id)?;
        }

        Ok(())
    }

    pub fn available_tickers(&self) -> Vec<String> {
        self.ticker_catalog.all().to_vec()
    }

    pub fn active_session_count(&self) -> usize {
        match self.lock_registry() {
            Ok(client_registry) => client_registry.session_count(),
            Err(_) => 0,
        }
    }

    pub fn has_session(&self, session_id: &str) -> bool {
        match self.lock_registry() {
            Ok(client_registry) => client_registry.get_session(session_id).is_some(),
            Err(_) => false,
        }
    }

    pub fn validate_tickers(&self, tickers: &[String]) -> Result<(), AppError> {
        if tickers.is_empty() {
            return Err(AppError::EmptyTickerList);
        }

        if tickers
            .iter()
            .any(|ticker| !self.ticker_catalog.contains(ticker))
        {
            return Err(AppError::InvalidTicker);
        }

        Ok(())
    }

    fn next_session_id(&self) -> String {
        let current_value = self.session_sequence.fetch_add(1, Ordering::Relaxed);
        format!("session-{current_value}")
    }

    fn lock_registry(&self) -> Result<std::sync::MutexGuard<'_, ClientRegistry>, AppError> {
        self.client_registry
            .lock()
            .map_err(|_| AppError::LockPoisoned)
    }
}

#[cfg(test)]
mod tests {
    use std::net::UdpSocket;
    use std::sync::Arc;

    use common::error::AppError;
    use std::thread;
    use std::time::Duration;

    use common::model::stock_quote::StockQuote;
    use common::net::udp_endpoint::UdpEndpoint;
    use common::protocol::command::StreamCommand;
    use common::protocol::message::UdpMessage;
    use common::serialization::quote_codec::{MessageCodec, TextMessageCodec};

    use crate::generator::ticker_catalog::TickerCatalog;
    use crate::streaming::heartbeat_monitor::HeartbeatMonitor;

    use super::StreamManager;

    fn stream_manager(timeout: Duration) -> Arc<StreamManager> {
        Arc::new(StreamManager::new(
            TickerCatalog::from_list(vec!["AAPL".to_string(), "TSLA".to_string()]),
            timeout,
        ))
    }

    #[test]
    fn starts_stream_and_registers_session() {
        let stream_manager = stream_manager(Duration::from_secs(1));
        let command = StreamCommand::new(
            UdpEndpoint::new("127.0.0.1".to_string(), 4000),
            vec!["AAPL".to_string()],
        );

        let session_id = stream_manager.start_stream(command).unwrap();

        assert!(session_id.starts_with("session-"));
        assert!(stream_manager.has_session(&session_id));
        assert_eq!(stream_manager.active_session_count(), 1);
    }

    #[test]
    fn rejects_unknown_ticker() {
        let stream_manager = stream_manager(Duration::from_secs(1));
        let command = StreamCommand::new(
            UdpEndpoint::new("127.0.0.1".to_string(), 4000),
            vec!["UNKNOWN".to_string()],
        );

        let result = stream_manager.start_stream(command);

        assert_eq!(result, Err(AppError::InvalidTicker));
    }

    #[test]
    fn broadcasts_quote_to_udp_client() {
        let stream_manager = stream_manager(Duration::from_secs(1));
        let client_socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        client_socket
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let client_address = client_socket.local_addr().unwrap();
        let command = StreamCommand::new(
            UdpEndpoint::new(client_address.ip().to_string(), client_address.port()),
            vec!["AAPL".to_string()],
        );
        let session_id = stream_manager.start_stream(command).unwrap();

        thread::sleep(Duration::from_millis(150));
        stream_manager
            .broadcast_quote(StockQuote::new("AAPL".to_string(), 101.25, 100, 1))
            .unwrap();

        let mut receive_buffer = [0_u8; 1024];
        let (bytes_read, _) = client_socket.recv_from(&mut receive_buffer).unwrap();
        let decoded_message = TextMessageCodec::decode(&receive_buffer[..bytes_read]).unwrap();

        match decoded_message {
            UdpMessage::Quote(stock_quote) => {
                assert_eq!(stock_quote.ticker, "AAPL");
                assert_eq!(stock_quote.price, 101.25);
            }
            _ => panic!("expected quote message"),
        }

        stream_manager.stop_stream(&session_id).unwrap();
    }

    #[test]
    fn replies_with_pong_and_refreshes_heartbeat() {
        let stream_manager = stream_manager(Duration::from_millis(400));
        let client_socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        client_socket
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let client_address = client_socket.local_addr().unwrap();
        let command = StreamCommand::new(
            UdpEndpoint::new(client_address.ip().to_string(), client_address.port()),
            vec!["AAPL".to_string()],
        );
        let session_id = stream_manager.start_stream(command).unwrap();

        thread::sleep(Duration::from_millis(150));
        stream_manager
            .broadcast_quote(StockQuote::new("AAPL".to_string(), 101.25, 100, 1))
            .unwrap();

        let mut receive_buffer = [0_u8; 1024];
        let (_, source_address) = client_socket.recv_from(&mut receive_buffer).unwrap();
        let ping_payload = TextMessageCodec::encode(&UdpMessage::Ping).unwrap();
        client_socket
            .send_to(&ping_payload, source_address)
            .unwrap();

        let (bytes_read, _) = client_socket.recv_from(&mut receive_buffer).unwrap();
        let decoded_message = TextMessageCodec::decode(&receive_buffer[..bytes_read]).unwrap();

        assert_eq!(decoded_message, UdpMessage::Pong);
        assert!(stream_manager.has_session(&session_id));
    }

    #[test]
    fn heartbeat_monitor_stops_expired_sessions() {
        let stream_manager = stream_manager(Duration::from_millis(50));
        let command = StreamCommand::new(
            UdpEndpoint::new("127.0.0.1".to_string(), 4000),
            vec!["AAPL".to_string()],
        );
        let session_id = stream_manager.start_stream(command).unwrap();
        let heartbeat_monitor =
            HeartbeatMonitor::new(stream_manager.clone(), Duration::from_millis(10));

        thread::sleep(Duration::from_millis(70));
        heartbeat_monitor.sweep_once().unwrap();

        assert!(!stream_manager.has_session(&session_id));
    }
}
