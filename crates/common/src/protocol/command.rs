use crate::net::udp_endpoint::UdpEndpoint;

#[derive(Debug, Clone, PartialEq)]
pub enum ClientCommand {
    Stream(StreamCommand),
    Stop,
    Help,
    ListTickers,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StreamCommand {
    pub destination: UdpEndpoint,
    pub tickers: Vec<String>,
}

impl StreamCommand {
    pub fn new(destination: UdpEndpoint, tickers: Vec<String>) -> Self {
        Self {
            destination,
            tickers,
        }
    }
}
