use std::net::{SocketAddr, UdpSocket};
use std::sync::mpsc::Sender;

use common::error::AppError;
use common::protocol::message::UdpMessage;
use common::serialization::quote_codec::{MessageCodec, TextMessageCodec};

use crate::output::quote_printer::QuotePrinter;

pub struct QuoteListener;

impl QuoteListener {
    pub fn run(
        udp_socket: UdpSocket,
        server_address_sender: Sender<SocketAddr>,
    ) -> Result<(), AppError> {
        let mut announced_server_address = false;

        loop {
            let (udp_message, source_address) = Self::receive_once(&udp_socket)?;

            if !announced_server_address {
                let _ = server_address_sender.send(source_address);
                announced_server_address = true;
            }

            Self::handle_message(udp_message);
        }
    }

    pub fn receive_once(udp_socket: &UdpSocket) -> Result<(UdpMessage, SocketAddr), AppError> {
        let mut receive_buffer = [0_u8; 1024];
        let (bytes_read, source_address) = udp_socket.recv_from(&mut receive_buffer)?;
        let udp_message = TextMessageCodec::decode(&receive_buffer[..bytes_read])?;

        Ok((udp_message, source_address))
    }

    pub fn handle_message(udp_message: UdpMessage) {
        match udp_message {
            UdpMessage::Quote(stock_quote) => QuotePrinter::print_quote(&stock_quote),
            UdpMessage::Pong => QuotePrinter::print_info("PONG"),
            UdpMessage::Ping => QuotePrinter::print_info("PING"),
            UdpMessage::Info(message) => QuotePrinter::print_info(&message),
            UdpMessage::Error(message) => QuotePrinter::print_error(&message),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::UdpSocket;
    use std::time::Duration;

    use common::model::stock_quote::StockQuote;
    use common::protocol::message::UdpMessage;
    use common::serialization::quote_codec::{MessageCodec, TextMessageCodec};

    use super::QuoteListener;

    #[test]
    fn receives_one_udp_message() {
        let receiver_socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        receiver_socket
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let sender_socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let payload = TextMessageCodec::encode(&UdpMessage::Quote(StockQuote::new(
            "AAPL".to_string(),
            101.5,
            100,
            42,
        )))
        .unwrap();

        sender_socket
            .send_to(&payload, receiver_socket.local_addr().unwrap())
            .unwrap();

        let (udp_message, source_address) = QuoteListener::receive_once(&receiver_socket).unwrap();

        assert_eq!(source_address, sender_socket.local_addr().unwrap());
        match udp_message {
            UdpMessage::Quote(stock_quote) => {
                assert_eq!(stock_quote.ticker, "AAPL");
                assert_eq!(stock_quote.price, 101.5);
            }
            other_message => panic!("unexpected message: {other_message:?}"),
        }
    }
}
