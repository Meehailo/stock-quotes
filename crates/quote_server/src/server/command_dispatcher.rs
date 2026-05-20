use std::sync::Arc;

use common::error::AppError;
use common::protocol::command::{ClientCommand, StreamCommand};

use crate::streaming::stream_manager::StreamManager;

#[derive(Clone)]
pub struct CommandDispatcher {
    stream_manager: Arc<StreamManager>,
}

impl CommandDispatcher {
    pub fn new(stream_manager: Arc<StreamManager>) -> Self {
        Self { stream_manager }
    }

    pub fn dispatch(&self, command: ClientCommand) -> Result<String, AppError> {
        match command {
            ClientCommand::Stream(stream_command) => self.handle_stream_command(&stream_command),
            ClientCommand::Stop => Ok("OK STOP".to_string()),
            ClientCommand::Help => Ok(
                "OK HELP STREAM udp://host:port TICKER1,TICKER2 | LIST | HELP | STOP".to_string(),
            ),
            ClientCommand::ListTickers => Ok(format!(
                "OK LIST {}",
                self.stream_manager.available_tickers().join(",")
            )),
        }
    }

    pub fn handle_stream_command(&self, command: &StreamCommand) -> Result<String, AppError> {
        let session_id = self.stream_manager.start_stream(command.clone())?;
        Ok(format!("OK STREAM {session_id}"))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use common::net::udp_endpoint::UdpEndpoint;
    use common::protocol::command::{ClientCommand, StreamCommand};

    use crate::generator::ticker_catalog::TickerCatalog;
    use crate::streaming::stream_manager::StreamManager;

    use super::CommandDispatcher;

    fn dispatcher() -> CommandDispatcher {
        let stream_manager = Arc::new(StreamManager::new(
            TickerCatalog::from_list(vec!["AAPL".to_string(), "TSLA".to_string()]),
            Duration::from_secs(1),
        ));

        CommandDispatcher::new(stream_manager)
    }

    #[test]
    fn dispatches_help_command() {
        let response = dispatcher().dispatch(ClientCommand::Help).unwrap();

        assert!(response.starts_with("OK HELP"));
    }

    #[test]
    fn dispatches_list_command() {
        let response = dispatcher().dispatch(ClientCommand::ListTickers).unwrap();

        assert_eq!(response, "OK LIST AAPL,TSLA");
    }

    #[test]
    fn dispatches_stream_command() {
        let command = StreamCommand::new(
            UdpEndpoint::new("127.0.0.1".to_string(), 4000),
            vec!["AAPL".to_string(), "TSLA".to_string()],
        );

        let response = dispatcher()
            .dispatch(ClientCommand::Stream(command))
            .unwrap();

        assert!(response.starts_with("OK STREAM session-"));
    }
}
