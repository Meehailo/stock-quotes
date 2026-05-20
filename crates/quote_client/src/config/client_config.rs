use common::error::AppError;
use common::protocol::parser::ProtocolParser;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientConfig {
    pub server_host: String,
    pub server_port: u16,
    pub udp_bind_host: String,
    pub udp_bind_port: u16,
    pub tickers: Vec<String>,
    pub ping_interval_secs: u64,
}

impl ClientConfig {
    pub fn from_args() -> Result<Self, AppError> {
        Self::from_args_iter(std::env::args().skip(1))
    }

    pub fn from_args_iter<I>(args: I) -> Result<Self, AppError>
    where
        I: IntoIterator<Item = String>,
    {
        let mut config = Self::default();
        let mut arg_iter = args.into_iter();

        while let Some(argument_name) = arg_iter.next() {
            let argument_value = arg_iter.next().ok_or(AppError::InvalidCommandFormat)?;

            match argument_name.as_str() {
                "--server-host" => config.server_host = argument_value,
                "--server-port" => {
                    config.server_port = argument_value
                        .parse::<u16>()
                        .map_err(|_| AppError::InvalidCommandFormat)?
                }
                "--udp-host" => config.udp_bind_host = argument_value,
                "--udp-port" => {
                    config.udp_bind_port = argument_value
                        .parse::<u16>()
                        .map_err(|_| AppError::InvalidCommandFormat)?
                }
                "--tickers" => config.tickers = ProtocolParser::parse_ticker_list(&argument_value)?,
                "--ping-interval-s" => {
                    config.ping_interval_secs = argument_value
                        .parse::<u64>()
                        .map_err(|_| AppError::InvalidCommandFormat)?
                }
                _ => return Err(AppError::InvalidCommandFormat),
            }
        }

        Ok(config)
    }

    pub fn udp_bind_address(&self) -> String {
        format!("{}:{}", self.udp_bind_host, self.udp_bind_port)
    }
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            server_host: "127.0.0.1".to_string(),
            server_port: 7878,
            udp_bind_host: "127.0.0.1".to_string(),
            udp_bind_port: 4001,
            tickers: vec!["AAPL".to_string(), "TSLA".to_string()],
            ping_interval_secs: 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ClientConfig;

    #[test]
    fn builds_udp_bind_address() {
        let config = ClientConfig::default();

        assert_eq!(config.udp_bind_address(), "127.0.0.1:4001");
    }

    #[test]
    fn parses_args_iter() {
        let config = ClientConfig::from_args_iter(vec![
            "--server-host".to_string(),
            "localhost".to_string(),
            "--server-port".to_string(),
            "9898".to_string(),
            "--udp-host".to_string(),
            "0.0.0.0".to_string(),
            "--udp-port".to_string(),
            "4002".to_string(),
            "--tickers".to_string(),
            "aapl,msft".to_string(),
            "--ping-interval-s".to_string(),
            "3".to_string(),
        ])
        .unwrap();

        assert_eq!(config.server_host, "localhost");
        assert_eq!(config.server_port, 9898);
        assert_eq!(config.udp_bind_host, "0.0.0.0");
        assert_eq!(config.udp_bind_port, 4002);
        assert_eq!(config.tickers, vec!["AAPL".to_string(), "MSFT".to_string()]);
        assert_eq!(config.ping_interval_secs, 3);
    }
}
