use std::collections::HashSet;

use crate::error::AppError;
use crate::model::stock_quote::StockQuote;
use crate::net::udp_endpoint::UdpEndpoint;
use crate::protocol::command::{ClientCommand, StreamCommand};
use crate::protocol::message::UdpMessage;

pub struct ProtocolParser;

impl ProtocolParser {
    pub fn parse_client_command(raw_command: &str) -> Result<ClientCommand, AppError> {
        let trimmed_command = raw_command.trim();

        if trimmed_command.is_empty() {
            return Err(AppError::InvalidCommandFormat);
        }

        if trimmed_command == "HELP" {
            return Ok(ClientCommand::Help);
        }

        if trimmed_command == "STOP" {
            return Ok(ClientCommand::Stop);
        }

        if trimmed_command == "LIST" || trimmed_command == "LIST_TICKERS" {
            return Ok(ClientCommand::ListTickers);
        }

        if let Some(stream_payload) = trimmed_command.strip_prefix("STREAM ") {
            let stream_command = Self::parse_stream_command(stream_payload)?;
            return Ok(ClientCommand::Stream(stream_command));
        }

        Err(AppError::InvalidCommandFormat)
    }

    pub fn parse_stream_command(raw_command: &str) -> Result<StreamCommand, AppError> {
        let mut command_parts = raw_command.splitn(2, ' ');

        let raw_endpoint = command_parts.next().ok_or(AppError::InvalidCommandFormat)?;
        let raw_tickers = command_parts.next().ok_or(AppError::InvalidCommandFormat)?;

        let destination = Self::parse_udp_endpoint(raw_endpoint)?;
        let tickers = Self::parse_ticker_list(raw_tickers)?;

        Ok(StreamCommand::new(destination, tickers))
    }

    pub fn parse_udp_endpoint(raw_endpoint: &str) -> Result<UdpEndpoint, AppError> {
        let endpoint_without_scheme = raw_endpoint
            .trim()
            .strip_prefix("udp://")
            .ok_or(AppError::InvalidUdpEndpoint)?;

        let mut endpoint_parts = endpoint_without_scheme.rsplitn(2, ':');

        let raw_port = endpoint_parts.next().ok_or(AppError::InvalidUdpEndpoint)?;
        let raw_host = endpoint_parts.next().ok_or(AppError::InvalidUdpEndpoint)?;

        if raw_host.trim().is_empty() {
            return Err(AppError::InvalidUdpEndpoint);
        }

        let port = raw_port
            .parse::<u16>()
            .map_err(|_| AppError::InvalidUdpEndpoint)?;

        Ok(UdpEndpoint::new(raw_host.trim().to_string(), port))
    }

    pub fn parse_ticker_list(raw_tickers: &str) -> Result<Vec<String>, AppError> {
        let mut unique_tickers = Vec::new();
        let mut seen_tickers = HashSet::new();

        for raw_ticker in raw_tickers.split(',') {
            let normalized_ticker = raw_ticker.trim().to_uppercase();

            if normalized_ticker.is_empty() {
                continue;
            }

            if seen_tickers.insert(normalized_ticker.clone()) {
                unique_tickers.push(normalized_ticker);
            }
        }

        if unique_tickers.is_empty() {
            return Err(AppError::EmptyTickerList);
        }

        Ok(unique_tickers)
    }

    pub fn parse_udp_message(raw_message: &str) -> Result<UdpMessage, AppError> {
        let trimmed_message = raw_message.trim();

        if trimmed_message == "PING" {
            return Ok(UdpMessage::Ping);
        }

        if trimmed_message == "PONG" {
            return Ok(UdpMessage::Pong);
        }

        if let Some(message) = trimmed_message.strip_prefix("ERROR|") {
            return Ok(UdpMessage::Error(message.to_string()));
        }

        if let Some(message) = trimmed_message.strip_prefix("INFO|") {
            return Ok(UdpMessage::Info(message.to_string()));
        }

        if let Some(quote_payload) = trimmed_message.strip_prefix("QUOTE|") {
            return Ok(UdpMessage::Quote(Self::parse_quote_payload(quote_payload)?));
        }

        Err(AppError::InvalidMessageFormat)
    }

    fn parse_quote_payload(raw_payload: &str) -> Result<StockQuote, AppError> {
        let quote_parts: Vec<&str> = raw_payload.split('|').collect();

        if quote_parts.len() != 4 {
            return Err(AppError::InvalidMessageFormat);
        }

        let ticker = quote_parts[0].trim().to_string();
        let price = quote_parts[1]
            .trim()
            .parse::<f64>()
            .map_err(|_| AppError::InvalidMessageFormat)?;
        let volume = quote_parts[2]
            .trim()
            .parse::<u32>()
            .map_err(|_| AppError::InvalidMessageFormat)?;
        let timestamp = quote_parts[3]
            .trim()
            .parse::<u64>()
            .map_err(|_| AppError::InvalidMessageFormat)?;

        let quote = StockQuote::new(ticker, price, volume, timestamp);
        quote.validate().map_err(|_| AppError::InvalidQuote)?;

        Ok(quote)
    }
}

#[cfg(test)]
mod tests {
    use super::ProtocolParser;
    use crate::error::AppError;
    use crate::net::udp_endpoint::UdpEndpoint;
    use crate::protocol::command::{ClientCommand, StreamCommand};
    use crate::protocol::message::UdpMessage;

    #[test]
    fn parses_stream_command() {
        let parsed_command =
            ProtocolParser::parse_client_command("STREAM udp://127.0.0.1:34254 AAPL,TSLA").unwrap();

        assert_eq!(
            parsed_command,
            ClientCommand::Stream(StreamCommand::new(
                UdpEndpoint::new("127.0.0.1".to_string(), 34254),
                vec!["AAPL".to_string(), "TSLA".to_string()],
            ))
        );
    }

    #[test]
    fn rejects_invalid_endpoint() {
        let parsed_endpoint = ProtocolParser::parse_udp_endpoint("127.0.0.1:34254");

        assert_eq!(parsed_endpoint, Err(AppError::InvalidUdpEndpoint));
    }

    #[test]
    fn normalizes_ticker_list() {
        let tickers = ProtocolParser::parse_ticker_list(" aapl, tsla, AAPL ").unwrap();

        assert_eq!(tickers, vec!["AAPL".to_string(), "TSLA".to_string()]);
    }

    #[test]
    fn rejects_empty_ticker_list() {
        let tickers = ProtocolParser::parse_ticker_list(", ,   ");

        assert_eq!(tickers, Err(AppError::EmptyTickerList));
    }

    #[test]
    fn parses_quote_message() {
        let message = ProtocolParser::parse_udp_message("QUOTE|AAPL|123.45|100|42").unwrap();

        match message {
            UdpMessage::Quote(quote) => {
                assert_eq!(quote.ticker, "AAPL");
                assert_eq!(quote.price, 123.45);
                assert_eq!(quote.volume, 100);
                assert_eq!(quote.timestamp, 42);
            }
            other_message => panic!("unexpected message: {other_message:?}"),
        }
    }

    #[test]
    fn parses_ping_message() {
        let message = ProtocolParser::parse_udp_message("PING").unwrap();

        assert_eq!(message, UdpMessage::Ping);
    }
}
