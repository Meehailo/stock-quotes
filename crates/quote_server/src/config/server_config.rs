use common::error::AppError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub tcp_bind_host: String,
    pub tcp_bind_port: u16,
    pub quote_interval_millis: u64,
    pub heartbeat_timeout_secs: u64,
    pub tickers_file_path: String,
}

impl ServerConfig {
    pub fn from_args() -> Result<Self, AppError> {
        Ok(Self::default())
    }

    pub fn bind_address(&self) -> String {
        format!("{}:{}", self.tcp_bind_host, self.tcp_bind_port)
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            tcp_bind_host: "127.0.0.1".to_string(),
            tcp_bind_port: 7878,
            quote_interval_millis: 1_000,
            heartbeat_timeout_secs: 5,
            tickers_file_path: "resources/tickers.txt".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ServerConfig;

    #[test]
    fn builds_bind_address() {
        let config = ServerConfig::default();

        assert_eq!(config.bind_address(), "127.0.0.1:7878");
    }
}
