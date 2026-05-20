#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    InvalidCommandFormat,
    InvalidUdpEndpoint,
    InvalidTicker,
    EmptyTickerList,
    InvalidMessageFormat,
    InvalidQuote,
    InvalidServerResponse,
    TcpError,
    IoError,
    Utf8Error,
    LockPoisoned,
}

impl From<std::io::Error> for AppError {
    fn from(_: std::io::Error) -> Self {
        Self::IoError
    }
}

impl From<std::string::FromUtf8Error> for AppError {
    fn from(_: std::string::FromUtf8Error) -> Self {
        Self::Utf8Error
    }
}
