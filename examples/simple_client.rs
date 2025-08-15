//! Simple Homa RPC client example

use homa_rpc::{Client, RpcRequest, Result};
use std::net::SocketAddr;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    homa_rpc::init();
    
    // Connect to server
    let addr: SocketAddr = "127.0.0.1:4000".parse().unwrap();
    let mut client = Client::connect(addr).await?;
    
    // Set a shorter timeout for this example
    client.set_default_timeout(Duration::from_secs(5));
    
    // Start receiving responses
    tokio::spawn(async move {
        if let Err(e) = client.start_receiving().await {
            eprintln!("Error in receive loop: {}", e);
        }
    });
    
    // Create a new client for sending (since we moved the other one)
    let client = Client::connect(addr).await?;
    
    println!("Connected to Homa RPC server at {}", addr);
    
    // Test echo method
    println!("\n=== Testing echo method ===");
    let echo_request = RpcRequest::new("echo", b"Hello, Homa!");
    match client.call(echo_request).await {
        Ok(response) => {
            if response.is_success() {
                let result = String::from_utf8_lossy(&response.payload);
                println!("Echo response: {}", result);
            } else {
                println!("Echo failed: {:?}", response.status);
            }
        }
        Err(e) => println!("Echo error: {}", e),
    }
    
    // Test uppercase method
    println!("\n=== Testing uppercase method ===");
    let uppercase_request = RpcRequest::new("uppercase", b"hello world");
    match client.call(uppercase_request).await {
        Ok(response) => {
            if response.is_success() {
                let result = String::from_utf8_lossy(&response.payload);
                println!("Uppercase response: {}", result);
            } else {
                println!("Uppercase failed: {:?}", response.status);
            }
        }
        Err(e) => println!("Uppercase error: {}", e),
    }
    
    // Test add method
    println!("\n=== Testing add method ===");
    let a: i32 = 42;
    let b: i32 = 58;
    let mut payload = Vec::new();
    payload.extend_from_slice(&a.to_le_bytes());
    payload.extend_from_slice(&b.to_le_bytes());
    
    let add_request = RpcRequest::new("add", &payload);
    match client.call(add_request).await {
        Ok(response) => {
            if response.is_success() {
                if response.payload.len() == 4 {
                    let result = i32::from_le_bytes([
                        response.payload[0],
                        response.payload[1], 
                        response.payload[2],
                        response.payload[3],
                    ]);
                    println!("Add response: {} + {} = {}", a, b, result);
                } else {
                    println!("Invalid add response length");
                }
            } else {
                println!("Add failed: {:?}", response.status);
            }
        }
        Err(e) => println!("Add error: {}", e),
    }
    
    // Test non-existent method
    println!("\n=== Testing non-existent method ===");
    let invalid_request = RpcRequest::new("nonexistent", b"test");
    match client.call(invalid_request).await {
        Ok(response) => {
            println!("Response status: {:?}", response.status);
            if let Some(error_msg) = response.error_message() {
                println!("Error message: {}", error_msg);
            }
        }
        Err(e) => println!("Request error: {}", e),
    }
    
    // Test fire-and-forget
    println!("\n=== Testing fire-and-forget ===");
    let fire_forget_request = RpcRequest::new("echo", b"fire and forget");
    match client.send(fire_forget_request).await {
        Ok(()) => println!("Fire-and-forget message sent successfully"),
        Err(e) => println!("Fire-and-forget error: {}", e),
    }
    
    println!("\nClient example completed!");
    
    Ok(())
}