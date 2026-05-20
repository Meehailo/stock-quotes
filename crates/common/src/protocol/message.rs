use crate::model::stock_quote::StockQuote;

#[derive(Debug, Clone, PartialEq)]
pub enum UdpMessage {
    Quote(StockQuote),
    Ping,
    Pong,
    Error(String),
    Info(String),
}
