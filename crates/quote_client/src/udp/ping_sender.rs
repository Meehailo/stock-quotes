use std::net::{SocketAddr, UdpSocket};
use std::sync::mpsc::Receiver;
use std::time::Duration;

use common::error::AppError;
use common::protocol::message::UdpMessage;
use common::serialization::quote_codec::{MessageCodec, TextMessageCodec};

pub struct PingSender;

impl PingSender {
    pub fn run(
        udp_socket: UdpSocket,
        server_address_receiver: Receiver<SocketAddr>,
        interval: Duration,
    ) -> Result<(), AppError> {
        let server_address = Self::wait_for_server_address(&server_address_receiver)?;

        loop {
            Self::send_ping(&udp_socket, server_address)?;
            std::thread::sleep(interval);
        }
    }

    pub fn wait_for_server_address(
        server_address_receiver: &Receiver<SocketAddr>,
    ) -> Result<SocketAddr, AppError> {
        server_address_receiver
            .recv()
            .map_err(|_| AppError::InvalidServerResponse)
    }

    pub fn send_ping(
        udp_socket: &UdpSocket,
        server_address: SocketAddr,
    ) -> Result<(), AppError> {
        let payload = TextMessageCodec::encode(&UdpMessage::Ping)?;
        udp_socket.send_to(&payload, server_address)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::net::UdpSocket;
    use std::sync::mpsc;
    use std::time::Duration;

    use common::protocol::message::UdpMessage;
    use common::serialization::quote_codec::{MessageCodec, TextMessageCodec};

    use super::PingSender;

    #[test]
    fn sends_ping_packet() {
        let receiver_socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        receiver_socket
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let sender_socket = UdpSocket::bind("127.0.0.1:0").unwrap();

        PingSender::send_ping(&sender_socket, receiver_socket.local_addr().unwrap()).unwrap();

        let mut receive_buffer = [0_u8; 1024];
        let (bytes_read, _) = receiver_socket.recv_from(&mut receive_buffer).unwrap();
        let decoded_message = TextMessageCodec::decode(&receive_buffer[..bytes_read]).unwrap();

        assert_eq!(decoded_message, UdpMessage::Ping);
    }

    #[test]
    fn waits_for_server_address() {
        let (server_address_sender, server_address_receiver) = mpsc::channel();
        let receiver_socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let expected_address = receiver_socket.local_addr().unwrap();

        server_address_sender.send(expected_address).unwrap();

        let actual_address = PingSender::wait_for_server_address(&server_address_receiver).unwrap();

        assert_eq!(actual_address, expected_address);
    }
}
