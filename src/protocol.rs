//! RPC protocol definitions and message serialization

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Maximum size for RPC message payload
pub const MAX_PAYLOAD_SIZE: usize = 1_000_000; // 1MB, matching HOMA_MAX_MESSAGE_LENGTH

/// RPC request message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcRequest {
    /// Unique request identifier
    pub id: u64,
    /// Method name to call
    pub method: String,
    /// Request payload
    pub payload: Vec<u8>,
    /// Optional metadata
    pub metadata: HashMap<String, String>,
    /// Request timestamp (nanoseconds since epoch)
    pub timestamp: u64,
}

/// RPC response message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcResponse {
    /// Request ID this response corresponds to
    pub request_id: u64,
    /// Response status
    pub status: ResponseStatus,
    /// Response payload (empty if error)
    pub payload: Vec<u8>,
    /// Optional metadata
    pub metadata: HashMap<String, String>,
    /// Response timestamp (nanoseconds since epoch)
    pub timestamp: u64,
}

/// Response status codes
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ResponseStatus {
    /// Request completed successfully
    Success,
    /// Method not found
    MethodNotFound,
    /// Invalid request format
    InvalidRequest,
    /// Server internal error
    InternalError,
    /// Request timeout
    Timeout,
    /// Custom error with message
    Error(String),
}

impl RpcRequest {
    /// Create a new RPC request
    pub fn new<S: Into<String>>(method: S, payload: &[u8]) -> Self {
        Self {
            id: generate_request_id(),
            method: method.into(),
            payload: payload.to_vec(),
            metadata: HashMap::new(),
            timestamp: current_timestamp_nanos(),
        }
    }

    /// Create a new RPC request with custom ID
    pub fn with_id<S: Into<String>>(id: u64, method: S, payload: &[u8]) -> Self {
        Self {
            id,
            method: method.into(),
            payload: payload.to_vec(),
            metadata: HashMap::new(),
            timestamp: current_timestamp_nanos(),
        }
    }

    /// Add metadata to the request
    pub fn with_metadata<K: Into<String>, V: Into<String>>(mut self, key: K, value: V) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// Serialize the request to bytes
    pub fn serialize(&self) -> Result<Vec<u8>, crate::Error> {
        bincode::serialize(self).map_err(crate::Error::from)
    }

    /// Deserialize a request from bytes
    pub fn deserialize(data: &[u8]) -> Result<Self, crate::Error> {
        bincode::deserialize(data).map_err(crate::Error::from)
    }

    /// Get the total size of the serialized request
    pub fn size(&self) -> Result<usize, crate::Error> {
        Ok(self.serialize()?.len())
    }

    /// Validate the request
    pub fn validate(&self) -> Result<(), crate::Error> {
        if self.method.is_empty() {
            return Err(crate::Error::invalid_message("Method name cannot be empty"));
        }
        
        if self.payload.len() > MAX_PAYLOAD_SIZE {
            return Err(crate::Error::invalid_message(
                format!("Payload size {} exceeds maximum {}", self.payload.len(), MAX_PAYLOAD_SIZE)
            ));
        }
        
        Ok(())
    }
}

impl RpcResponse {
    /// Create a successful response
    pub fn success(request_id: u64, payload: &[u8]) -> Self {
        Self {
            request_id,
            status: ResponseStatus::Success,
            payload: payload.to_vec(),
            metadata: HashMap::new(),
            timestamp: current_timestamp_nanos(),
        }
    }

    /// Create an error response
    pub fn error<S: Into<String>>(request_id: u64, status: ResponseStatus, message: S) -> Self {
        let mut response = Self {
            request_id,
            status,
            payload: Vec::new(),
            metadata: HashMap::new(),
            timestamp: current_timestamp_nanos(),
        };
        response.metadata.insert("error_message".to_string(), message.into());
        response
    }

    /// Create a method not found response
    pub fn method_not_found(request_id: u64, method: &str) -> Self {
        Self::error(
            request_id,
            ResponseStatus::MethodNotFound,
            format!("Method '{}' not found", method),
        )
    }

    /// Create an internal error response
    pub fn internal_error<S: Into<String>>(request_id: u64, message: S) -> Self {
        Self::error(request_id, ResponseStatus::InternalError, message)
    }

    /// Add metadata to the response
    pub fn with_metadata<K: Into<String>, V: Into<String>>(mut self, key: K, value: V) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// Serialize the response to bytes
    pub fn serialize(&self) -> Result<Vec<u8>, crate::Error> {
        bincode::serialize(self).map_err(crate::Error::from)
    }

    /// Deserialize a response from bytes
    pub fn deserialize(data: &[u8]) -> Result<Self, crate::Error> {
        bincode::deserialize(data).map_err(crate::Error::from)
    }

    /// Get the total size of the serialized response
    pub fn size(&self) -> Result<usize, crate::Error> {
        Ok(self.serialize()?.len())
    }

    /// Check if the response indicates success
    pub fn is_success(&self) -> bool {
        self.status == ResponseStatus::Success
    }

    /// Get error message if this is an error response
    pub fn error_message(&self) -> Option<&String> {
        self.metadata.get("error_message")
    }
}

impl ResponseStatus {
    /// Check if this status indicates an error
    pub fn is_error(&self) -> bool {
        !matches!(self, ResponseStatus::Success)
    }

    /// Get a human-readable description of the status
    pub fn description(&self) -> &str {
        match self {
            ResponseStatus::Success => "Success",
            ResponseStatus::MethodNotFound => "Method not found",
            ResponseStatus::InvalidRequest => "Invalid request",
            ResponseStatus::InternalError => "Internal error",
            ResponseStatus::Timeout => "Timeout",
            ResponseStatus::Error(_) => "Error",
        }
    }
}

/// Generate a unique request ID
fn generate_request_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    
    let timestamp = current_timestamp_nanos();
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    
    // Combine timestamp and counter to create unique ID
    (timestamp & 0xFFFFFFFFFFFF0000) | (counter & 0xFFFF)
}

/// Get current timestamp in nanoseconds
fn current_timestamp_nanos() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_request_creation() {
        let request = RpcRequest::new("echo", b"hello world");
        assert_eq!(request.method, "echo");
        assert_eq!(request.payload, b"hello world");
        assert!(request.id > 0);
        assert!(request.timestamp > 0);
    }

    #[test]
    fn test_request_serialization() {
        let request = RpcRequest::new("test", b"data");
        let serialized = request.serialize().unwrap();
        let deserialized = RpcRequest::deserialize(&serialized).unwrap();
        
        assert_eq!(request.id, deserialized.id);
        assert_eq!(request.method, deserialized.method);
        assert_eq!(request.payload, deserialized.payload);
    }

    #[test]
    fn test_response_creation() {
        let response = RpcResponse::success(123, b"result");
        assert_eq!(response.request_id, 123);
        assert_eq!(response.status, ResponseStatus::Success);
        assert_eq!(response.payload, b"result");
        assert!(response.is_success());
    }

    #[test]
    fn test_error_response() {
        let response = RpcResponse::method_not_found(456, "unknown_method");
        assert_eq!(response.request_id, 456);
        assert_eq!(response.status, ResponseStatus::MethodNotFound);
        assert!(!response.is_success());
        assert!(response.error_message().is_some());
    }

    #[test]
    fn test_request_validation() {
        let valid_request = RpcRequest::new("test", b"data");
        assert!(valid_request.validate().is_ok());

        let empty_method = RpcRequest::with_id(1, "", b"data");
        assert!(empty_method.validate().is_err());

        let large_payload = RpcRequest::new("test", &vec![0u8; MAX_PAYLOAD_SIZE + 1]);
        assert!(large_payload.validate().is_err());
    }

    #[test]
    fn test_unique_request_ids() {
        let id1 = generate_request_id();
        let id2 = generate_request_id();
        assert_ne!(id1, id2);
    }
}