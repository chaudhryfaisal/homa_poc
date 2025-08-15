//! RPC protocol definitions

use crate::error::{HomaError, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// RPC message header
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RpcHeader {
    /// Unique message identifier
    pub message_id: u64,
    /// Message type (REQUEST = 1, RESPONSE = 2, ERROR = 3)
    pub message_type: u8,
    /// Method identifier hash
    pub method_id: u32,
    /// Size of the payload in bytes
    pub payload_size: u32,
}

impl RpcHeader {
    /// Size of the header in bytes
    pub const SIZE: usize = std::mem::size_of::<RpcHeader>();

    /// Create a new request header
    pub fn new_request(message_id: u64, method: &str, payload_size: u32) -> Self {
        Self {
            message_id,
            message_type: 1, // REQUEST
            method_id: Self::hash_method(method),
            payload_size,
        }
    }

    /// Create a new response header
    pub fn new_response(message_id: u64, payload_size: u32) -> Self {
        Self {
            message_id,
            message_type: 2, // RESPONSE
            method_id: 0,
            payload_size,
        }
    }

    /// Create a new error header
    pub fn new_error(message_id: u64, payload_size: u32) -> Self {
        Self {
            message_id,
            message_type: 3, // ERROR
            method_id: 0,
            payload_size,
        }
    }

    /// Check if this is a request message
    pub fn is_request(&self) -> bool {
        self.message_type == 1
    }

    /// Check if this is a response message
    pub fn is_response(&self) -> bool {
        self.message_type == 2
    }

    /// Check if this is an error message
    pub fn is_error(&self) -> bool {
        self.message_type == 3
    }

    /// Convert header to bytes
    pub fn to_bytes(&self) -> [u8; Self::SIZE] {
        unsafe { std::mem::transmute(*self) }
    }

    /// Create header from bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < Self::SIZE {
            return Err(HomaError::rpc("Header too short".to_string()));
        }
        
        let mut header_bytes = [0u8; Self::SIZE];
        header_bytes.copy_from_slice(&bytes[..Self::SIZE]);
        
        Ok(unsafe { std::mem::transmute(header_bytes) })
    }

    /// Simple hash function for method names
    fn hash_method(method: &str) -> u32 {
        let mut hash = 0u32;
        for byte in method.bytes() {
            hash = hash.wrapping_mul(31).wrapping_add(byte as u32);
        }
        hash
    }
}

/// RPC method registry for mapping method names to IDs
#[derive(Debug, Default)]
pub struct RpcMethod {
    name_to_id: HashMap<String, u32>,
    id_to_name: HashMap<u32, String>,
}

impl RpcMethod {
    /// Create a new method registry
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a method
    pub fn register(&mut self, name: &str) -> u32 {
        let id = RpcHeader::hash_method(name);
        self.name_to_id.insert(name.to_string(), id);
        self.id_to_name.insert(id, name.to_string());
        id
    }

    /// Get method ID by name
    pub fn get_id(&self, name: &str) -> Option<u32> {
        self.name_to_id.get(name).copied()
    }

    /// Get method name by ID
    pub fn get_name(&self, id: u32) -> Option<&str> {
        self.id_to_name.get(&id).map(|s| s.as_str())
    }

    /// Register multiple methods
    pub fn register_methods(&mut self, methods: &[&str]) {
        for method in methods {
            self.register(method);
        }
    }
}

/// RPC request message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcRequest {
    /// Request ID
    pub id: u64,
    /// Method name
    pub method: String,
    /// Request parameters as JSON
    pub params: serde_json::Value,
}

impl RpcRequest {
    /// Create a new RPC request
    pub fn new<T: Serialize>(id: u64, method: &str, params: T) -> Result<Self> {
        let params = serde_json::to_value(params)?;
        Ok(Self {
            id,
            method: method.to_string(),
            params,
        })
    }

    /// Serialize to bytes
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec(self)?)
    }

    /// Deserialize from bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        Ok(serde_json::from_slice(bytes)?)
    }

    /// Get parameters as a specific type
    pub fn get_params<T: for<'de> Deserialize<'de>>(&self) -> Result<T> {
        Ok(serde_json::from_value(self.params.clone())?)
    }
}

/// RPC response message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcResponse {
    /// Response ID (matches request ID)
    pub id: u64,
    /// Response result as JSON
    pub result: serde_json::Value,
}

impl RpcResponse {
    /// Create a new RPC response
    pub fn new<T: Serialize>(id: u64, result: T) -> Result<Self> {
        let result = serde_json::to_value(result)?;
        Ok(Self { id, result })
    }

    /// Serialize to bytes
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec(self)?)
    }

    /// Deserialize from bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        Ok(serde_json::from_slice(bytes)?)
    }

    /// Get result as a specific type
    pub fn get_result<T: for<'de> Deserialize<'de>>(&self) -> Result<T> {
        Ok(serde_json::from_value(self.result.clone())?)
    }
}

/// RPC error message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcError {
    /// Error ID (matches request ID)
    pub id: u64,
    /// Error code
    pub code: i32,
    /// Error message
    pub message: String,
    /// Additional error data
    pub data: Option<serde_json::Value>,
}

impl RpcError {
    /// Create a new RPC error
    pub fn new(id: u64, code: i32, message: &str) -> Self {
        Self {
            id,
            code,
            message: message.to_string(),
            data: None,
        }
    }

    /// Create a new RPC error with data
    pub fn new_with_data<T: Serialize>(id: u64, code: i32, message: &str, data: T) -> Result<Self> {
        let data = Some(serde_json::to_value(data)?);
        Ok(Self {
            id,
            code,
            message: message.to_string(),
            data,
        })
    }

    /// Serialize to bytes
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec(self)?)
    }

    /// Deserialize from bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        Ok(serde_json::from_slice(bytes)?)
    }

    /// Common error codes
    pub const PARSE_ERROR: i32 = -32700;
    pub const INVALID_REQUEST: i32 = -32600;
    pub const METHOD_NOT_FOUND: i32 = -32601;
    pub const INVALID_PARAMS: i32 = -32602;
    pub const INTERNAL_ERROR: i32 = -32603;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_serialization() {
        let header = RpcHeader::new_request(123, "test_method", 456);
        let bytes = header.to_bytes();
        let deserialized = RpcHeader::from_bytes(&bytes).unwrap();
        
        assert_eq!(header, deserialized);
        assert!(header.is_request());
        assert!(!header.is_response());
        assert!(!header.is_error());
    }

    #[test]
    fn test_method_registry() {
        let mut registry = RpcMethod::new();
        
        let id1 = registry.register("test_method");
        let id2 = registry.register("another_method");
        
        assert_ne!(id1, id2);
        assert_eq!(registry.get_id("test_method"), Some(id1));
        assert_eq!(registry.get_name(id1), Some("test_method"));
    }

    #[test]
    fn test_request_serialization() {
        let request = RpcRequest::new(123, "test", "hello").unwrap();
        let bytes = request.to_bytes().unwrap();
        let deserialized = RpcRequest::from_bytes(&bytes).unwrap();
        
        assert_eq!(request.id, deserialized.id);
        assert_eq!(request.method, deserialized.method);
    }

    #[test]
    fn test_response_serialization() {
        let response = RpcResponse::new(123, "world").unwrap();
        let bytes = response.to_bytes().unwrap();
        let deserialized = RpcResponse::from_bytes(&bytes).unwrap();
        
        assert_eq!(response.id, deserialized.id);
        let result: String = deserialized.get_result().unwrap();
        assert_eq!(result, "world");
    }

    #[test]
    fn test_error_serialization() {
        let error = RpcError::new(123, RpcError::METHOD_NOT_FOUND, "Method not found");
        let bytes = error.to_bytes().unwrap();
        let deserialized = RpcError::from_bytes(&bytes).unwrap();
        
        assert_eq!(error.id, deserialized.id);
        assert_eq!(error.code, deserialized.code);
        assert_eq!(error.message, deserialized.message);
    }
}