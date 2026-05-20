use std::sync::Arc;
use std::thread;
use std::time::Duration;

use common::error::AppError;

use crate::streaming::stream_manager::StreamManager;

pub struct HeartbeatMonitor {
    stream_manager: Arc<StreamManager>,
    sweep_interval: Duration,
}

impl HeartbeatMonitor {
    pub fn new(stream_manager: Arc<StreamManager>, sweep_interval: Duration) -> Self {
        Self {
            stream_manager,
            sweep_interval,
        }
    }

    pub fn run(&self) -> Result<(), AppError> {
        loop {
            self.sweep_once()?;
            thread::sleep(self.sweep_interval);
        }
    }

    pub fn sweep_once(&self) -> Result<(), AppError> {
        self.stream_manager.stop_expired_streams()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use crate::generator::ticker_catalog::TickerCatalog;
    use crate::streaming::stream_manager::StreamManager;

    use super::HeartbeatMonitor;

    #[test]
    fn sweep_once_succeeds_without_sessions() {
        let stream_manager = Arc::new(StreamManager::new(
            TickerCatalog::from_list(vec!["AAPL".to_string()]),
            Duration::from_secs(1),
        ));
        let heartbeat_monitor = HeartbeatMonitor::new(stream_manager, Duration::from_millis(10));

        assert_eq!(heartbeat_monitor.sweep_once(), Ok(()));
    }
}
