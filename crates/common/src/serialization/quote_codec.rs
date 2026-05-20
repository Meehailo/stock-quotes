use crate::error::AppError;
use crate::protocol::message::UdpMessage;
use crate::protocol::parser::ProtocolParser;

pub trait MessageCodec {
    fn encode(message: &UdpMessage) -> Result<Vec<u8>, AppError>;
    fn decode(payload: &[u8]) -> Result<UdpMessage, AppError>;
}

pub struct TextMessageCodec;

impl MessageCodec for TextMessageCodec {
    fn encode(message: &UdpMessage) -> Result<Vec<u8>, AppError> {
        let encoded_message = match message {
            UdpMessage::Quote(quote) => {
                quote.validate()?;
                format!(
                    "QUOTE|{}|{}|{}|{}",
                    quote.ticker, quote.price, quote.volume, quote.timestamp
                )
            }
            UdpMessage::Ping => "PING".to_string(),
            UdpMessage::Pong => "PONG".to_string(),
            UdpMessage::Error(message) => format!("ERROR|{message}"),
            UdpMessage::Info(message) => format!("INFO|{message}"),
        };

        Ok(encoded_message.into_bytes())
    }

    fn decode(payload: &[u8]) -> Result<UdpMessage, AppError> {
        let raw_message = String::from_utf8(payload.to_vec())?;
        ProtocolParser::parse_udp_message(&raw_message)
    }
}

#[cfg(test)]
mod tests {
    use super::{MessageCodec, TextMessageCodec};
    use crate::model::stock_quote::StockQuote;
    use crate::protocol::message::UdpMessage;

    #[test]
    fn round_trips_quote_message() {
        let source_message = UdpMessage::Quote(StockQuote::new(
            "AAPL".to_string(),
            101.25,
            1_000,
            123,
        ));

        let encoded_message = TextMessageCodec::encode(&source_message).unwrap();
        let decoded_message = TextMessageCodec::decode(&encoded_message).unwrap();

        assert_eq!(decoded_message, source_message);
    }

    #[test]
    fn round_trips_ping_message() {
        let source_message = UdpMessage::Ping;

        let encoded_message = TextMessageCodec::encode(&source_message).unwrap();
        let decoded_message = TextMessageCodec::decode(&encoded_message).unwrap();

        assert_eq!(decoded_message, source_message);
    }
}
