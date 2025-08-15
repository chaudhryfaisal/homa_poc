//! RPC implementation on top of Homa transport

pub mod protocol;
pub mod client;
pub mod server;

pub use protocol::{RpcRequest, RpcResponse, RpcError, RpcHeader, RpcMethod};
pub use client::RpcClient;
pub use server::RpcServer;

use crate::error::{HomaError, Result};
use serde::{Deserialize, Serialize};

/// Trait for RPC service implementations
pub trait RpcService: Send + Sync {
    /// Handle an RPC request and return a response
    fn handle_request(&self, method: &str, params: &[u8]) -> Result<Vec<u8>>;
    
    /// Get the list of supported methods
    fn supported_methods(&self) -> Vec<String>;
}

/// Simple echo service for testing
#[derive(Default)]
pub struct EchoService;

impl RpcService for EchoService {
    fn handle_request(&self, method: &str, params: &[u8]) -> Result<Vec<u8>> {
        match method {
            "echo" => Ok(params.to_vec()),
            "ping" => Ok(b"pong".to_vec()),
            "uppercase" => {
                let input = String::from_utf8(params.to_vec())
                    .map_err(|e| HomaError::rpc(format!("Invalid UTF-8: {}", e)))?;
                Ok(input.to_uppercase().into_bytes())
            }
            _ => Err(HomaError::rpc(format!("Unknown method: {}", method))),
        }
    }
    
    fn supported_methods(&self) -> Vec<String> {
        vec!["echo".to_string(), "ping".to_string(), "uppercase".to_string()]
    }
}

/// Calculator service for testing arithmetic operations
#[derive(Default)]
pub struct CalculatorService;

#[derive(Serialize, Deserialize)]
struct ArithmeticRequest {
    a: f64,
    b: f64,
}

#[derive(Serialize, Deserialize)]
struct ArithmeticResponse {
    result: f64,
}

impl RpcService for CalculatorService {
    fn handle_request(&self, method: &str, params: &[u8]) -> Result<Vec<u8>> {
        let request: ArithmeticRequest = serde_json::from_slice(params)?;
        
        let result = match method {
            "add" => request.a + request.b,
            "subtract" => request.a - request.b,
            "multiply" => request.a * request.b,
            "divide" => {
                if request.b == 0.0 {
                    return Err(HomaError::rpc("Division by zero".to_string()));
                }
                request.a / request.b
            }
            _ => return Err(HomaError::rpc(format!("Unknown method: {}", method))),
        };
        
        let response = ArithmeticResponse { result };
        let response_bytes = serde_json::to_vec(&response)?;
        Ok(response_bytes)
    }
    
    fn supported_methods(&self) -> Vec<String> {
        vec![
            "add".to_string(),
            "subtract".to_string(),
            "multiply".to_string(),
            "divide".to_string(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_echo_service() {
        let service = EchoService::default();
        let result = service.handle_request("echo", b"hello").unwrap();
        assert_eq!(result, b"hello");
        
        let result = service.handle_request("ping", b"").unwrap();
        assert_eq!(result, b"pong");
        
        let result = service.handle_request("uppercase", b"hello").unwrap();
        assert_eq!(result, b"HELLO");
    }

    #[test]
    fn test_calculator_service() {
        let service = CalculatorService::default();
        
        let request = ArithmeticRequest { a: 10.0, b: 5.0 };
        let request_bytes = serde_json::to_vec(&request).unwrap();
        
        let result = service.handle_request("add", &request_bytes).unwrap();
        let response: ArithmeticResponse = serde_json::from_slice(&result).unwrap();
        assert_eq!(response.result, 15.0);
        
        let result = service.handle_request("divide", &request_bytes).unwrap();
        let response: ArithmeticResponse = serde_json::from_slice(&result).unwrap();
        assert_eq!(response.result, 2.0);
    }

    #[test]
    fn test_calculator_division_by_zero() {
        let service = CalculatorService::default();
        
        let request = ArithmeticRequest { a: 10.0, b: 0.0 };
        let request_bytes = serde_json::to_vec(&request).unwrap();
        
        let result = service.handle_request("divide", &request_bytes);
        assert!(result.is_err());
    }
}