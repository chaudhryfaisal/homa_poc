//! Error types for Homa RPC

use std::fmt;
use thiserror::Error;

/// Result type alias for Homa RPC operations
pub type Result<T> = std::result::Result<T, Error>;

/// Main error type for Homa RPC operations
#[derive(Error, Debug)]
pub enum Error {
    /// Error creating a socket
    #[error("Failed to create socket: {0}")]
    SocketCreation(#[from] std::io::Error),

    /// Error binding socket to address
    #[error("Failed to bind socket: {0}")]
    SocketBind(std::io::Error),

    /// Error setting up receive buffer
    #[error("Failed to setup receive buffer: {0}")]
    BufferSetup(std::io::Error),

    /// Error closing socket
    #[error("Failed to close socket: {0}")]
    SocketClose(std::io::Error),

    /// Error sending message
    #[error("Failed to send message: {0}")]
    SendMessage(std::io::Error),

    /// Error receiving message
    #[error("Failed to receive message: {0}")]
    ReceiveMessage(std::io::Error),

    /// Error serializing message
    #[error("Failed to serialize message: {0}")]
    Serialization(#[from] bincode::Error),

    /// Invalid message format
    #[error("Invalid message format: {0}")]
    InvalidMessage(String),

    /// Connection timeout
    #[error("Connection timeout")]
    Timeout,

    /// Connection refused
    #[error("Connection refused")]
    ConnectionRefused,

    /// Invalid address format
    #[error("Invalid address format: {0}")]
    InvalidAddress(String),

    /// Buffer allocation error
    #[error("Buffer allocation failed: {0}")]
    BufferAllocation(String),

    /// RPC call failed
    #[error("RPC call failed: {0}")]
    RpcFailed(String),

    /// Server error
    #[error("Server error: {0}")]
    ServerError(String),

    /// Client error
    #[error("Client error: {0}")]
    ClientError(String),

    /// Protocol error
    #[error("Protocol error: {0}")]
    ProtocolError(String),

    /// Async runtime error
    #[error("Async runtime error: {0}")]
    AsyncError(String),
}

impl Error {
    /// Create a new InvalidMessage error
    pub fn invalid_message<S: Into<String>>(msg: S) -> Self {
        Error::InvalidMessage(msg.into())
    }

    /// Create a new RpcFailed error
    pub fn rpc_failed<S: Into<String>>(msg: S) -> Self {
        Error::RpcFailed(msg.into())
    }

    /// Create a new ServerError
    pub fn server_error<S: Into<String>>(msg: S) -> Self {
        Error::ServerError(msg.into())
    }

    /// Create a new ClientError
    pub fn client_error<S: Into<String>>(msg: S) -> Self {
        Error::ClientError(msg.into())
    }

    /// Create a new ProtocolError
    pub fn protocol_error<S: Into<String>>(msg: S) -> Self {
        Error::ProtocolError(msg.into())
    }

    /// Create a new AsyncError
    pub fn async_error<S: Into<String>>(msg: S) -> Self {
        Error::AsyncError(msg.into())
    }

    /// Check if this error is recoverable
    pub fn is_recoverable(&self) -> bool {
        match self {
            Error::Timeout | Error::ConnectionRefused => true,
            Error::SocketCreation(_) | Error::SocketBind(_) => false,
            Error::SendMessage(_) | Error::ReceiveMessage(_) => true,
            Error::Serialization(_) | Error::InvalidMessage(_) => false,
            Error::BufferSetup(_) | Error::BufferAllocation(_) => false,
            Error::RpcFailed(_) => true,
            Error::ServerError(_) | Error::ClientError(_) => true,
            Error::ProtocolError(_) => false,
            Error::AsyncError(_) => true,
            Error::InvalidAddress(_) => false,
            Error::SocketClose(_) => false,
        }
    }

    /// Get the error category
    pub fn category(&self) -> ErrorCategory {
        match self {
            Error::SocketCreation(_) | Error::SocketBind(_) | Error::SocketClose(_) => {
                ErrorCategory::Socket
            }
            Error::BufferSetup(_) | Error::BufferAllocation(_) => ErrorCategory::Buffer,
            Error::SendMessage(_) | Error::ReceiveMessage(_) => ErrorCategory::Network,
            Error::Serialization(_) | Error::InvalidMessage(_) => ErrorCategory::Serialization,
            Error::Timeout | Error::ConnectionRefused => ErrorCategory::Connection,
            Error::InvalidAddress(_) => ErrorCategory::Address,
            Error::RpcFailed(_) | Error::ServerError(_) | Error::ClientError(_) => {
                ErrorCategory::Application
            }
            Error::ProtocolError(_) => ErrorCategory::Protocol,
            Error::AsyncError(_) => ErrorCategory::Async,
        }
    }
}

/// Error categories for easier error handling
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCategory {
    Socket,
    Buffer,
    Network,
    Serialization,
    Connection,
    Address,
    Application,
    Protocol,
    Async,
}

impl fmt::Display for ErrorCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorCategory::Socket => write!(f, "Socket"),
            ErrorCategory::Buffer => write!(f, "Buffer"),
            ErrorCategory::Network => write!(f, "Network"),
            ErrorCategory::Serialization => write!(f, "Serialization"),
            ErrorCategory::Connection => write!(f, "Connection"),
            ErrorCategory::Address => write!(f, "Address"),
            ErrorCategory::Application => write!(f, "Application"),
            ErrorCategory::Protocol => write!(f, "Protocol"),
            ErrorCategory::Async => write!(f, "Async"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_creation() {
        let err = Error::invalid_message("test message");
        assert!(matches!(err, Error::InvalidMessage(_)));
        assert!(!err.is_recoverable());
        assert_eq!(err.category(), ErrorCategory::Serialization);
    }

    #[test]
    fn test_error_categories() {
        let timeout_err = Error::Timeout;
        assert!(timeout_err.is_recoverable());
        assert_eq!(timeout_err.category(), ErrorCategory::Connection);

        let protocol_err = Error::protocol_error("bad protocol");
        assert!(!protocol_err.is_recoverable());
        assert_eq!(protocol_err.category(), ErrorCategory::Protocol);
    }
}