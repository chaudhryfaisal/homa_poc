//! Integration tests for Homa RPC

use homa_rpc::{Client, Server, RpcRequest, Result};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::time::timeout;

/// Test basic echo functionality
#[tokio::test]
async fn test_echo_rpc() -> Result<()> {
    // This test is designed to work when the Homa kernel module is loaded
    // For CI/CD, you might want to skip this test if the module isn't available
    
    if !is_homa_available() {
        println!("Skipping test: Homa kernel module not available");
        return Ok(());
    }
    
    let addr: SocketAddr = "127.0.0.1:14000".parse().unwrap();
    
    // Start server
    let server = Server::bind(addr).await?;
    server.register_method("echo", |payload| {
        Ok(payload.to_vec())
    });
    
    // Start server in background
    let server_handle = tokio::spawn(async move {
        server.serve().await
    });
    
    // Give server time to start
    tokio::time::sleep(Duration::from_millis(100)).await;
    
    // Connect client
    let client = Client::connect(addr).await?;
    
    // Start receiving responses
    let client_clone = Client::connect(addr).await?;
    let receive_handle = tokio::spawn(async move {
        client_clone.start_receiving().await
    });
    
    // Test echo
    let request = RpcRequest::new("echo", b"Hello, integration test!");
    let response = timeout(Duration::from_secs(5), client.call(request))
        .await
        .map_err(|_| homa_rpc::Error::Timeout)?
        ?;
    
    assert!(response.is_success());
    assert_eq!(response.payload, b"Hello, integration test!");
    
    // Clean up
    server_handle.abort();
    receive_handle.abort();
    
    Ok(())
}

/// Test method not found error
#[tokio::test]
async fn test_method_not_found() -> Result<()> {
    if !is_homa_available() {
        println!("Skipping test: Homa kernel module not available");
        return Ok(());
    }
    
    let addr: SocketAddr = "127.0.0.1:14001".parse().unwrap();
    
    // Start server with no methods
    let server = Server::bind(addr).await?;
    let server_handle = tokio::spawn(async move {
        server.serve().await
    });
    
    tokio::time::sleep(Duration::from_millis(100)).await;
    
    // Connect client
    let client = Client::connect(addr).await?;
    let client_clone = Client::connect(addr).await?;
    let receive_handle = tokio::spawn(async move {
        client_clone.start_receiving().await
    });
    
    // Test non-existent method
    let request = RpcRequest::new("nonexistent", b"test");
    let response = timeout(Duration::from_secs(5), client.call(request))
        .await
        .map_err(|_| homa_rpc::Error::Timeout)?
        ?;
    
    assert!(!response.is_success());
    assert_eq!(response.status, homa_rpc::protocol::ResponseStatus::MethodNotFound);
    
    // Clean up
    server_handle.abort();
    receive_handle.abort();
    
    Ok(())
}

/// Test multiple concurrent requests
#[tokio::test]
async fn test_concurrent_requests() -> Result<()> {
    if !is_homa_available() {
        println!("Skipping test: Homa kernel module not available");
        return Ok(());
    }
    
    let addr: SocketAddr = "127.0.0.1:14002".parse().unwrap();
    
    // Start server
    let server = Server::bind(addr).await?;
    server.register_method("add", |payload| {
        if payload.len() != 8 {
            return Err(homa_rpc::Error::invalid_message("Expected 8 bytes"));
        }
        
        let a = i32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]);
        let b = i32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]);
        let result = a + b;
        
        Ok(result.to_le_bytes().to_vec())
    });
    
    let server_handle = tokio::spawn(async move {
        server.serve().await
    });
    
    tokio::time::sleep(Duration::from_millis(100)).await;
    
    // Connect client
    let _client = Client::connect(addr).await?;
    let client_clone = Client::connect(addr).await?;
    let receive_handle = tokio::spawn(async move {
        client_clone.start_receiving().await
    });
    
    // Send multiple concurrent requests
    let mut handles = Vec::new();
    
    for i in 0..10 {
        let client = Client::connect(addr).await?;
        let handle = tokio::spawn(async move {
            let a: i32 = i;
            let b: i32 = i * 2;
            let mut payload = Vec::new();
            payload.extend_from_slice(&a.to_le_bytes());
            payload.extend_from_slice(&b.to_le_bytes());
            
            let request = RpcRequest::new("add", &payload);
            let response = client.call(request).await?;
            
            assert!(response.is_success());
            let result = i32::from_le_bytes([
                response.payload[0],
                response.payload[1],
                response.payload[2],
                response.payload[3],
            ]);
            assert_eq!(result, a + b);
            
            Ok::<(), homa_rpc::Error>(())
        });
        handles.push(handle);
    }
    
    // Wait for all requests to complete
    for handle in handles {
        timeout(Duration::from_secs(10), handle)
            .await
            .map_err(|_| homa_rpc::Error::Timeout)?
            .map_err(|e| homa_rpc::Error::async_error(format!("Join error: {}", e)))?
            ?;
    }
    
    // Clean up
    server_handle.abort();
    receive_handle.abort();
    
    Ok(())
}

/// Test fire-and-forget messaging
#[tokio::test]
async fn test_fire_and_forget() -> Result<()> {
    if !is_homa_available() {
        println!("Skipping test: Homa kernel module not available");
        return Ok(());
    }
    
    let addr: SocketAddr = "127.0.0.1:14003".parse().unwrap();
    
    // Start server
    let server = Server::bind(addr).await?;
    server.register_method("log", |payload| {
        let message = String::from_utf8_lossy(payload);
        println!("Server logged: {}", message);
        Ok(Vec::new()) // Empty response
    });
    
    let server_handle = tokio::spawn(async move {
        server.serve().await
    });
    
    tokio::time::sleep(Duration::from_millis(100)).await;
    
    // Connect client
    let client = Client::connect(addr).await?;
    
    // Send fire-and-forget message
    let request = RpcRequest::new("log", b"This is a fire-and-forget message");
    client.send(request).await?;
    
    // Give server time to process
    tokio::time::sleep(Duration::from_millis(100)).await;
    
    // Clean up
    server_handle.abort();
    
    Ok(())
}

/// Check if Homa kernel module is available
fn is_homa_available() -> bool {
    // Try to create a Homa socket to check if the module is loaded
    match homa_rpc::bindings::create_homa_socket() {
        Ok(fd) => {
            let _ = homa_rpc::bindings::close_socket(fd);
            true
        }
        Err(_) => false,
    }
}

/// Test protocol message serialization
#[test]
fn test_protocol_serialization() {
    let request = RpcRequest::new("test_method", b"test_payload");
    
    // Test serialization round-trip
    let serialized = request.serialize().unwrap();
    let deserialized = RpcRequest::deserialize(&serialized).unwrap();
    
    assert_eq!(request.method, deserialized.method);
    assert_eq!(request.payload, deserialized.payload);
    assert_eq!(request.id, deserialized.id);
}

/// Test error handling
#[test]
fn test_error_handling() {
    use homa_rpc::{Error, protocol::ResponseStatus};
    
    // Test error creation
    let err = Error::invalid_message("test error");
    assert!(!err.is_recoverable());
    
    // Test response status
    let status = ResponseStatus::MethodNotFound;
    assert!(status.is_error());
    assert_eq!(status.description(), "Method not found");
}

/// Benchmark basic RPC performance
#[tokio::test]
async fn benchmark_rpc_performance() -> Result<()> {
    if !is_homa_available() {
        println!("Skipping benchmark: Homa kernel module not available");
        return Ok(());
    }
    
    let addr: SocketAddr = "127.0.0.1:14004".parse().unwrap();
    
    // Start server
    let server = Server::bind(addr).await?;
    server.register_method("ping", |_| Ok(b"pong".to_vec()));
    
    let server_handle = tokio::spawn(async move {
        server.serve().await
    });
    
    tokio::time::sleep(Duration::from_millis(100)).await;
    
    // Connect client
    let client = Client::connect(addr).await?;
    let client_clone = Client::connect(addr).await?;
    let receive_handle = tokio::spawn(async move {
        client_clone.start_receiving().await
    });
    
    // Warm up
    for _ in 0..10 {
        let request = RpcRequest::new("ping", b"");
        let _ = client.call(request).await?;
    }
    
    // Benchmark
    let start = std::time::Instant::now();
    let num_requests = 100;
    
    for _ in 0..num_requests {
        let request = RpcRequest::new("ping", b"");
        let response = client.call(request).await?;
        assert!(response.is_success());
    }
    
    let elapsed = start.elapsed();
    let rps = num_requests as f64 / elapsed.as_secs_f64();
    let latency_us = elapsed.as_micros() as f64 / num_requests as f64;
    
    println!("Benchmark results:");
    println!("  Requests per second: {:.2}", rps);
    println!("  Average latency: {:.2} μs", latency_us);
    
    // Clean up
    server_handle.abort();
    receive_handle.abort();
    
    Ok(())
}