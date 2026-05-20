use std::net::SocketAddr;

use crate::error::AppError;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UdpEndpoint {
    pub host: String,
    pub port: u16,
}

impl UdpEndpoint {
    pub fn new(host: String, port: u16) -> Self {
        Self { host, port }
    }

    pub fn as_socket_address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    pub fn to_socket_addr(&self) -> Result<SocketAddr, AppError> {
        self.as_socket_address()
            .parse::<SocketAddr>()
            .map_err(|_| AppError::InvalidUdpEndpoint)
    }
}

#[cfg(test)]
mod tests {
    use super::UdpEndpoint;

    #[test]
    fn formats_socket_address() {
        let endpoint = UdpEndpoint::new("127.0.0.1".to_string(), 5555);

        assert_eq!(endpoint.as_socket_address(), "127.0.0.1:5555");
    }
}
