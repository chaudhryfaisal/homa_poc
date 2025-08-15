//! RPC client implementation

use crate::error::{HomaError, Result};
use crate::transport::Transport;
use crate::ffi::SocketAddress;
use crate::rpc::{RpcRequest, RpcResponse, RpcError};
use crate::rpc::protocol::RpcHeader;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use std::collections::HashMap;
use serde::{Serialize, de::DeserializeOwned};

/// RPC client for making remote procedure calls
pub struct RpcClient {
    transport: Arc<Transport>,
    server_address: SocketAddress,
    next_id: AtomicU64,
    timeout: Duration,
}

impl RpcClient {
    /// Create a new RPC client
    pub fn new(transport: Transport, server_address: SocketAddress) -> Self {
        Self {
            transport: Arc::new(transport),
            server_address,
            next_id: AtomicU64::new(1),
            timeout: Duration::from_secs(30),
        }
    }

    /// Set the request timeout
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Make an RPC call
    pub fn call<P, R>(&self, method: &str, params: P) -> Result<R>
    where
        P: Serialize,
        R: DeserializeOwned,
    {
        let request_id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let request = RpcRequest::new(request_id, method, params)?;
        
        log::debug!("Making RPC call: method={}, id={}", method, request_id);
        
        // Serialize request
        let request_bytes = request.to_bytes()?;
        
        // Create header
        let header = RpcHeader::new_request(request_id, method, request_bytes.len() as u32);
        let header_bytes = header.to_bytes();
        
        // Create message
        let mut message = self.transport.alloc(0)?;
        message.append(&header_bytes)?;
        message.append(&request_bytes)?;
        
        // Send message
        message.send(self.server_address)?;
        
        // Wait for response (simplified - in a real implementation we'd need to handle responses properly)
        let start = Instant::now();
        while start.elapsed() < self.timeout {
            match message.get_status() {
                crate::ffi::MessageStatus::Completed => {
                    log::debug!("RPC call completed: id={}", request_id);
                    // In a real implementation, we'd receive and parse the response here
                    // For now, we'll return a dummy response
                    return Err(HomaError::rpc("Response handling not implemented in this demo".to_string()));
                }
                crate::ffi::MessageStatus::Failed => {
                    return Err(HomaError::rpc(format!("RPC call failed: id={}", request_id)));
                }
                _ => {
                    self.transport.poll();
                    std::thread::sleep(Duration::from_micros(100));
                }
            }
        }
        
        Err(HomaError::Timeout)
    }

    /// Make an RPC call with raw bytes
    pub fn call_raw(&self, method: &str, params: &[u8]) -> Result<Vec<u8>> {
        let request_id = self.next_id.fetch_add(1, Ordering::SeqCst);
        
        // Create request with raw params
        let request = RpcRequest {
            id: request_id,
            method: method.to_string(),
            params: serde_json::from_slice(params).unwrap_or(serde_json::Value::Null),
        };
        
        let request_bytes = request.to_bytes()?;
        let header = RpcHeader::new_request(request_id, method, request_bytes.len() as u32);
        let header_bytes = header.to_bytes();
        
        let mut message = self.transport.alloc(0)?;
        message.append(&header_bytes)?;
        message.append(&request_bytes)?;
        message.send(self.server_address)?;
        
        // Wait for completion
        self.transport.send_and_wait(message, self.timeout)?;
        
        // Return dummy response for now
        Ok(b"response".to_vec())
    }

    /// Ping the server
    pub fn ping(&self) -> Result<String> {
        self.call("ping", serde_json::Value::Null)
    }

    /// Echo a message
    pub fn echo(&self, message: &str) -> Result<String> {
        self.call("echo", message)
    }

    /// Get server information
    pub fn get_server_info(&self) -> Result<ServerInfo> {
        self.call("get_info", serde_json::Value::Null)
    }
}

/// Server information structure
#[derive(Debug, serde::Deserialize)]
pub struct ServerInfo {
    pub name: String,
    pub version: String,
    pub services: Vec<String>,
}

/// Async RPC client (requires async feature)
#[cfg(feature = "async")]
pub struct AsyncRpcClient {
    client: Arc<RpcClient>,
}

#[cfg(feature = "async")]
impl AsyncRpcClient {
    /// Create a new async RPC client
    pub fn new(transport: Transport, server_address: SocketAddress) -> Self {
        Self {
            client: Arc::new(RpcClient::new(transport, server_address)),
        }
    }

    /// Make an async RPC call
    pub async fn call<P, R>(&self, method: &str, params: P) -> Result<R>
    where
        P: Serialize + Send + 'static,
        R: DeserializeOwned + Send + 'static,
    {
        let client = self.client.clone();
        let method = method.to_string();
        
        tokio::task::spawn_blocking(move || {
            client.call(&method, params)
        }).await.map_err(|e| HomaError::rpc(format!("Async call failed: {}", e)))?
    }

    /// Async ping
    pub async fn ping(&self) -> Result<String> {
        self.call("ping", serde_json::Value::Null).await
    }

    /// Async echo
    pub async fn echo(&self, message: &str) -> Result<String> {
        self.call("echo", message).await
    }
}

/// Builder for creating RPC clients
pub struct RpcClientBuilder {
    server_address: Option<SocketAddress>,
    timeout: Duration,
}

impl RpcClientBuilder {
    /// Create a new client builder
    pub fn new() -> Self {
        Self {
            server_address: None,
            timeout: Duration::from_secs(30),
        }
    }

    /// Set the server address
    pub fn server_address(mut self, address: SocketAddress) -> Self {
        self.server_address = Some(address);
        self
    }

    /// Set the timeout
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Build the client
    pub fn build(self, transport: Transport) -> Result<RpcClient> {
        let server_address = self.server_address
            .ok_or_else(|| HomaError::rpc("Server address not set".to_string()))?;
        
        Ok(RpcClient::new(transport, server_address).with_timeout(self.timeout))
    }
}

impl Default for RpcClientBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Batch RPC client for making multiple calls efficiently
pub struct BatchRpcClient {
    client: RpcClient,
    requests: Vec<(String, Vec<u8>)>,
}

impl BatchRpcClient {
    /// Create a new batch client
    pub fn new(client: RpcClient) -> Self {
        Self {
            client,
            requests: Vec::new(),
        }
    }

    /// Add a request to the batch
    pub fn add_request<P: Serialize>(&mut self, method: &str, params: P) -> Result<()> {
        let request_bytes = serde_json::to_vec(&params)?;
        self.requests.push((method.to_string(), request_bytes));
        Ok(())
    }

    /// Execute all requests in the batch
    pub fn execute(self) -> Result<Vec<Vec<u8>>> {
        let mut results = Vec::new();
        
        for (method, params) in self.requests {
            let result = self.client.call_raw(&method, &params)?;
            results.push(result);
        }
        
        Ok(results)
    }

    /// Get the number of requests in the batch
    pub fn len(&self) -> usize {
        self.requests.len()
    }

    /// Check if the batch is empty
    pub fn is_empty(&self) -> bool {
        self.requests.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::FakeDriver;
    use crate::ffi::{IpAddress, SocketAddress};

    #[test]
    fn test_client_creation() {
        let driver = FakeDriver::new().unwrap();
        let transport = Transport::new(driver, 1).unwrap();
        let server_addr = SocketAddress::new(IpAddress::localhost(), 8080);
        
        let client = RpcClient::new(transport, server_addr);
        assert_eq!(client.timeout, Duration::from_secs(30));
    }

    #[test]
    fn test_client_builder() {
        let driver = FakeDriver::new().unwrap();
        let transport = Transport::new(driver, 1).unwrap();
        let server_addr = SocketAddress::new(IpAddress::localhost(), 8080);
        
        let client = RpcClientBuilder::new()
            .server_address(server_addr)
            .timeout(Duration::from_secs(10))
            .build(transport)
            .unwrap();
        
        assert_eq!(client.timeout, Duration::from_secs(10));
    }

    #[test]
    fn test_batch_client() {
        let driver = FakeDriver::new().unwrap();
        let transport = Transport::new(driver, 1).unwrap();
        let server_addr = SocketAddress::new(IpAddress::localhost(), 8080);
        let client = RpcClient::new(transport, server_addr);
        
        let mut batch = BatchRpcClient::new(client);
        batch.add_request("test", "param1").unwrap();
        batch.add_request("test2", "param2").unwrap();
        
        assert_eq!(batch.len(), 2);
        assert!(!batch.is_empty());
    }

    #[cfg(feature = "async")]
    #[tokio::test]
    async fn test_async_client() {
        let driver = FakeDriver::new().unwrap();
        let transport = Transport::new(driver, 1).unwrap();
        let server_addr = SocketAddress::new(IpAddress::localhost(), 8080);
        
        let client = AsyncRpcClient::new(transport, server_addr);
        // Note: This would fail in practice since we don't have a real server
        // but it tests the compilation and basic structure
    }
}