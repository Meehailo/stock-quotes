use std::sync::Arc;
use std::thread;
use std::time::Duration;

use common::error::AppError;
use common::model::stock_quote::StockQuote;

use crate::config::server_config::ServerConfig;
use crate::generator::quote_generator::QuoteGenerator;
use crate::generator::ticker_catalog::TickerCatalog;
use crate::server::command_dispatcher::CommandDispatcher;
use crate::server::tcp_server::TcpCommandServer;
use crate::streaming::heartbeat_monitor::HeartbeatMonitor;
use crate::streaming::stream_manager::StreamManager;

pub fn run() -> Result<(), AppError> {
    let server_config = ServerConfig::from_args()?;
    let ticker_catalog = TickerCatalog::load_from_file(&server_config.tickers_file_path)?;
    let stream_manager = Arc::new(StreamManager::new(
        ticker_catalog.clone(),
        Duration::from_secs(server_config.heartbeat_timeout_secs),
    ));

    spawn_quote_generator(
        stream_manager.clone(),
        ticker_catalog,
        server_config.quote_interval_millis,
    );
    spawn_heartbeat_monitor(stream_manager.clone());

    let command_dispatcher = CommandDispatcher::new(stream_manager);
    let tcp_command_server = TcpCommandServer::new(server_config, command_dispatcher);

    tcp_command_server.run()
}

fn spawn_quote_generator(
    stream_manager: Arc<StreamManager>,
    ticker_catalog: TickerCatalog,
    quote_interval_millis: u64,
) {
    thread::spawn(move || {
        let mut quote_generator = QuoteGenerator::new(ticker_catalog);
        quote_generator.seed_initial_prices();

        loop {
            let quote_batch = quote_generator.generate_batch();
            broadcast_batch(&stream_manager, quote_batch);
            thread::sleep(Duration::from_millis(quote_interval_millis));
        }
    });
}

fn broadcast_batch(stream_manager: &Arc<StreamManager>, quote_batch: Vec<StockQuote>) {
    for quote in quote_batch {
        let _ = stream_manager.broadcast_quote(quote);
    }
}

fn spawn_heartbeat_monitor(stream_manager: Arc<StreamManager>) {
    thread::spawn(move || {
        let heartbeat_monitor = HeartbeatMonitor::new(stream_manager, Duration::from_millis(250));
        let _ = heartbeat_monitor.run();
    });
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use common::model::stock_quote::StockQuote;

    use crate::generator::ticker_catalog::TickerCatalog;
    use crate::streaming::stream_manager::StreamManager;

    use super::broadcast_batch;

    #[test]
    fn broadcast_batch_does_not_fail_without_sessions() {
        let stream_manager = Arc::new(StreamManager::new(
            TickerCatalog::from_list(vec!["AAPL".to_string()]),
            Duration::from_secs(1),
        ));

        broadcast_batch(
            &stream_manager,
            vec![StockQuote::new("AAPL".to_string(), 100.0, 10, 1)],
        );

        assert_eq!(stream_manager.active_session_count(), 0);
    }
}
