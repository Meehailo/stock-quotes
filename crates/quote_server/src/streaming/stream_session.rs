use std::time::{Duration, Instant};

use common::net::udp_endpoint::UdpEndpoint;

#[derive(Debug, Clone, PartialEq)]
pub struct StreamSession {
    pub session_id: String,
    pub destination: UdpEndpoint,
    pub subscribed_tickers: Vec<String>,
    pub started_at: Instant,
    pub last_ping_at: Instant,
}

impl StreamSession {
    pub fn new(
        session_id: String,
        destination: UdpEndpoint,
        subscribed_tickers: Vec<String>,
    ) -> Self {
        let current_instant = Instant::now();

        Self {
            session_id,
            destination,
            subscribed_tickers,
            started_at: current_instant,
            last_ping_at: current_instant,
        }
    }

    pub fn touch_heartbeat(&mut self) {
        self.last_ping_at = Instant::now();
    }

    pub fn is_expired(&self, heartbeat_timeout: Duration) -> bool {
        self.last_ping_at.elapsed() >= heartbeat_timeout
    }
}

#[cfg(test)]
mod tests {
    use std::thread;
    use std::time::Duration;

    use common::net::udp_endpoint::UdpEndpoint;

    use super::StreamSession;

    #[test]
    fn refreshes_heartbeat_timestamp() {
        let mut session = StreamSession::new(
            "session-1".to_string(),
            UdpEndpoint::new("127.0.0.1".to_string(), 9999),
            vec!["AAPL".to_string()],
        );
        let initial_ping_at = session.last_ping_at;

        thread::sleep(Duration::from_millis(5));
        session.touch_heartbeat();

        assert!(session.last_ping_at > initial_ping_at);
    }

    #[test]
    fn detects_expired_session() {
        let mut session = StreamSession::new(
            "session-1".to_string(),
            UdpEndpoint::new("127.0.0.1".to_string(), 9999),
            vec!["AAPL".to_string()],
        );
        session.last_ping_at = session.last_ping_at - Duration::from_secs(2);

        assert!(session.is_expired(Duration::from_secs(1)));
    }
}
