//! Error types for Homa Rust bindings

use std::fmt;
use thiserror::Error;

/// Result type alias for Homa operations
pub type Result<T> = std::result::Result<T, HomaError>;

/// Error types that can occur when using Homa
#[derive(Error, Debug)]
pub enum HomaError {
    /// Driver initialization failed
    #[error("Driver initialization failed: {0}")]
    DriverInit(String),

    /// Transport creation failed
    #[error("Transport creation failed: {0}")]
    TransportInit(String),

    /// Message allocation failed
    #[error("Message allocation failed")]
    MessageAlloc,

    /// Message send failed
    #[error("Message send failed: {0}")]
    MessageSend(String),

    /// Message receive failed
    #[error("Message receive failed: {0}")]
    MessageReceive(String),

    /// Invalid IP address
    #[error("Invalid IP address: {0}")]
    InvalidIpAddress(String),

    /// Invalid socket address
    #[error("Invalid socket address: {0}")]
    InvalidSocketAddress(String),

    /// RPC error
    #[error("RPC error: {0}")]
    Rpc(String),

    /// Serialization error
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// Timeout error
    #[error("Operation timed out")]
    Timeout,

    /// Null pointer error
    #[error("Null pointer encountered")]
    NullPointer,

    /// Invalid operation
    #[error("Invalid operation: {0}")]
    InvalidOperation(String),

    /// FFI error
    #[error("FFI error: {0}")]
    Ffi(String),
}

impl HomaError {
    /// Create a new driver initialization error
    pub fn driver_init<S: Into<String>>(msg: S) -> Self {
        HomaError::DriverInit(msg.into())
    }

    /// Create a new transport initialization error
    pub fn transport_init<S: Into<String>>(msg: S) -> Self {
        HomaError::TransportInit(msg.into())
    }

    /// Create a new message send error
    pub fn message_send<S: Into<String>>(msg: S) -> Self {
        HomaError::MessageSend(msg.into())
    }

    /// Create a new message receive error
    pub fn message_receive<S: Into<String>>(msg: S) -> Self {
        HomaError::MessageReceive(msg.into())
    }

    /// Create a new RPC error
    pub fn rpc<S: Into<String>>(msg: S) -> Self {
        HomaError::Rpc(msg.into())
    }

    /// Create a new serialization error
    pub fn serialization<S: Into<String>>(msg: S) -> Self {
        HomaError::Serialization(msg.into())
    }

    /// Create a new invalid operation error
    pub fn invalid_operation<S: Into<String>>(msg: S) -> Self {
        HomaError::InvalidOperation(msg.into())
    }

    /// Create a new FFI error
    pub fn ffi<S: Into<String>>(msg: S) -> Self {
        HomaError::Ffi(msg.into())
    }
}

/// Convert from serde_json::Error
impl From<serde_json::Error> for HomaError {
    fn from(err: serde_json::Error) -> Self {
        HomaError::Serialization(err.to_string())
    }
}

/// Convert from std::ffi::NulError
impl From<std::ffi::NulError> for HomaError {
    fn from(err: std::ffi::NulError) -> Self {
        HomaError::Ffi(format!("Null byte in string: {}", err))
    }
}

/// Convert from std::str::Utf8Error
impl From<std::str::Utf8Error> for HomaError {
    fn from(err: std::str::Utf8Error) -> Self {
        HomaError::Ffi(format!("UTF-8 conversion error: {}", err))
    }
}