//! Integration tests for Homa Rust RPC implementation

use homa_rust::{
    FakeDriver, Transport, RpcServer, RpcClient, EchoService, CalculatorService,
    SocketAddress, IpAddress, Result, Driver
};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use serde_json::json;

#[test]
fn test_basic_transport_functionality() -> Result<()> {
    // Test basic transport creation and message allocation
    let driver = FakeDriver::new()?;
    let transport = Transport::new(driver, 1)?;
    
    // Test message allocation
    let message = transport.alloc(8080)?;
    assert_eq!(message.length(), 0);
    
    // Test polling (should not crash)
    transport.poll();
    
    Ok(())
}

#[test]
fn test_multiple_transports() -> Result<()> {
    // Test creating multiple transports with different IDs
    let driver1 = FakeDriver::new()?;
    let driver2 = FakeDriver::new()?;
    
    let transport1 = Transport::new(driver1, 1)?;
    let transport2 = Transport::new(driver2, 2)?;
    
    // Both should work independently
    transport1.poll();
    transport2.poll();
    
    let msg1 = transport1.alloc(8080)?;
    let msg2 = transport2.alloc(8081)?;
    
    assert_eq!(msg1.length(), 0);
    assert_eq!(msg2.length(), 0);
    
    Ok(())
}

#[test]
fn test_message_operations() -> Result<()> {
    let driver = FakeDriver::new()?;
    let transport = Transport::new(driver, 1)?;
    
    // Test message creation and data appending
    let mut message = transport.alloc(8080)?;
    assert_eq!(message.length(), 0);
    
    // Append some data
    let test_data = b"Hello, Homa!";
    message.append(test_data)?;
    assert_eq!(message.length(), test_data.len());
    
    // Test status checking
    assert!(message.is_in_progress() || message.get_status() == homa_rust::MessageStatus::NotStarted);
    
    Ok(())
}

#[test]
fn test_rpc_server_creation() -> Result<()> {
    let driver = FakeDriver::new()?;
    let transport = Transport::new(driver, 100)?;
    
    let mut server = RpcServer::new(transport);
    
    // Register services
    server.register_service("echo", EchoService::default());
    server.register_service("calc", CalculatorService::default());
    
    // Test service listing
    let services = server.list_services();
    assert!(services.contains(&"echo".to_string()));
    assert!(services.contains(&"calc".to_string()));
    
    // Test method listing
    let echo_methods = server.list_methods("echo")?;
    assert!(echo_methods.contains(&"echo".to_string()));
    assert!(echo_methods.contains(&"ping".to_string()));
    
    let calc_methods = server.list_methods("calc")?;
    assert!(calc_methods.contains(&"add".to_string()));
    assert!(calc_methods.contains(&"multiply".to_string()));
    
    Ok(())
}

#[test]
fn test_rpc_client_creation() -> Result<()> {
    let driver = FakeDriver::new()?;
    let transport = Transport::new(driver, 200)?;
    
    let server_addr = SocketAddress::new(IpAddress::localhost(), 8080);
    let client = RpcClient::new(transport, server_addr)
        .with_timeout(Duration::from_secs(5));
    
    // Client should be created successfully
    // Note: Actual RPC calls would fail without a real server
    
    Ok(())
}

#[test]
fn test_echo_service() -> Result<()> {
    use homa_rust::rpc::RpcService;
    
    let service = EchoService::default();
    
    // Test echo method
    let result = service.handle_request("echo", b"test message")?;
    assert_eq!(result, b"test message");
    
    // Test ping method
    let result = service.handle_request("ping", b"")?;
    assert_eq!(result, b"pong");
    
    // Test uppercase method
    let result = service.handle_request("uppercase", b"hello")?;
    assert_eq!(result, b"HELLO");
    
    // Test unknown method
    let result = service.handle_request("unknown", b"");
    assert!(result.is_err());
    
    Ok(())
}

#[test]
fn test_calculator_service() -> Result<()> {
    use homa_rust::rpc::RpcService;
    
    let service = CalculatorService::default();
    
    // Test addition
    let request = json!({"a": 10.0, "b": 5.0});
    let request_bytes = serde_json::to_vec(&request)?;
    let result = service.handle_request("add", &request_bytes)?;
    
    let response: serde_json::Value = serde_json::from_slice(&result)?;
    assert_eq!(response["result"], 15.0);
    
    // Test multiplication
    let result = service.handle_request("multiply", &request_bytes)?;
    let response: serde_json::Value = serde_json::from_slice(&result)?;
    assert_eq!(response["result"], 50.0);
    
    // Test division
    let result = service.handle_request("divide", &request_bytes)?;
    let response: serde_json::Value = serde_json::from_slice(&result)?;
    assert_eq!(response["result"], 2.0);
    
    // Test division by zero
    let zero_request = json!({"a": 10.0, "b": 0.0});
    let zero_bytes = serde_json::to_vec(&zero_request)?;
    let result = service.handle_request("divide", &zero_bytes);
    assert!(result.is_err());
    
    Ok(())
}

#[test]
fn test_rpc_protocol() -> Result<()> {
    use homa_rust::rpc::protocol::{RpcHeader, RpcRequest, RpcResponse, RpcError};
    
    // Test header serialization
    let header = RpcHeader::new_request(123, "test_method", 456);
    let bytes = header.to_bytes();
    let deserialized = RpcHeader::from_bytes(&bytes)?;
    assert_eq!(header.message_id, deserialized.message_id);
    assert_eq!(header.payload_size, deserialized.payload_size);
    assert!(deserialized.is_request());
    
    // Test request serialization
    let request = RpcRequest::new(123, "test", "hello")?;
    let bytes = request.to_bytes()?;
    let deserialized = RpcRequest::from_bytes(&bytes)?;
    assert_eq!(request.id, deserialized.id);
    assert_eq!(request.method, deserialized.method);
    
    // Test response serialization
    let response = RpcResponse::new(123, "world")?;
    let bytes = response.to_bytes()?;
    let deserialized = RpcResponse::from_bytes(&bytes)?;
    assert_eq!(response.id, deserialized.id);
    
    // Test error serialization
    let error = RpcError::new(123, RpcError::METHOD_NOT_FOUND, "Method not found");
    let bytes = error.to_bytes()?;
    let deserialized = RpcError::from_bytes(&bytes)?;
    assert_eq!(error.id, deserialized.id);
    assert_eq!(error.code, deserialized.code);
    
    Ok(())
}

#[test]
fn test_ip_address_operations() -> Result<()> {
    // Test IP address creation and conversion
    let addr1 = IpAddress::localhost();
    let addr2 = IpAddress::from_str("127.0.0.1")?;
    assert_eq!(addr1.addr(), addr2.addr());
    
    // Test string conversion
    let addr_str = addr1.to_string()?;
    assert_eq!(addr_str, "127.0.0.1");
    
    // Test socket address
    let socket_addr = SocketAddress::new(addr1, 8080);
    assert_eq!(socket_addr.ip().addr(), addr1.addr());
    assert_eq!(socket_addr.port(), 8080);
    
    // Test socket address from string
    let socket_addr2 = SocketAddress::from_str("127.0.0.1:8080")?;
    assert_eq!(socket_addr.ip().addr(), socket_addr2.ip().addr());
    assert_eq!(socket_addr.port(), socket_addr2.port());
    
    Ok(())
}

#[test]
fn test_error_handling() {
    // Test various error conditions
    
    // Invalid IP address
    let result = IpAddress::from_str("invalid.ip.address");
    assert!(result.is_err());
    
    // Invalid socket address
    let result = SocketAddress::from_str("invalid:format:address");
    assert!(result.is_err());
    
    // Invalid port
    let result = SocketAddress::from_str("127.0.0.1:99999");
    assert!(result.is_err());
}

// Note: Full end-to-end tests would require more complex setup
// with actual message passing between client and server.
// These tests focus on individual component functionality.

#[cfg(feature = "async")]
mod async_tests {
    use super::*;
    use homa_rust::rpc::AsyncRpcClient;
    
    #[tokio::test]
    async fn test_async_client_creation() -> Result<()> {
        let driver = FakeDriver::new()?;
        let transport = Transport::new(driver, 200)?;
        let server_addr = SocketAddress::new(IpAddress::localhost(), 8080);
        
        let _client = AsyncRpcClient::new(transport, server_addr);
        // Client creation should succeed
        
        Ok(())
    }
}