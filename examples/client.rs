//! Example RPC client using Homa transport

use homa_rust::{FakeDriver, Transport, RpcClient, SocketAddress, IpAddress, Driver};
use homa_rust::error::Result;
use serde_json::json;
use std::time::Duration;

fn main() -> Result<()> {
    // Initialize logging
    env_logger::init();
    
    println!("Starting Homa RPC Client Example");
    
    // Create a fake driver for testing
    let driver = FakeDriver::new()?;
    let local_addr = driver.get_local_address()?;
    println!("Client address: {}", local_addr);
    
    // Create transport
    let transport = Transport::new(driver, 200)?; // Client ID: 200
    
    // Server address (in a real scenario, this would be the actual server address)
    let server_addr = SocketAddress::new(IpAddress::localhost(), 8080);
    println!("Connecting to server: {}", server_addr);
    
    // Create RPC client
    let client = RpcClient::new(transport, server_addr)
        .with_timeout(Duration::from_secs(10));
    
    println!("RPC Client created successfully");
    
    // Demonstrate various RPC calls
    demonstrate_rpc_calls(&client)?;
    
    println!("Client example completed.");
    Ok(())
}

fn demonstrate_rpc_calls(client: &RpcClient) -> Result<()> {
    println!("\n=== RPC Call Demonstrations ===");
    
    // Test 1: Ping
    println!("\n1. Testing ping...");
    match client.ping() {
        Ok(response) => println!("   Ping response: {}", response),
        Err(e) => println!("   Ping failed: {}", e),
    }
    
    // Test 2: Echo
    println!("\n2. Testing echo...");
    match client.echo("Hello, Homa!") {
        Ok(response) => println!("   Echo response: {}", response),
        Err(e) => println!("   Echo failed: {}", e),
    }
    
    // Test 3: Raw call with echo
    println!("\n3. Testing raw echo call...");
    let echo_params = json!("Raw message test");
    let echo_bytes = serde_json::to_vec(&echo_params)?;
    match client.call_raw("echo", &echo_bytes) {
        Ok(response) => {
            let response_str = String::from_utf8_lossy(&response);
            println!("   Raw echo response: {}", response_str);
        }
        Err(e) => println!("   Raw echo failed: {}", e),
    }
    
    // Test 4: Calculator operations
    println!("\n4. Testing calculator operations...");
    
    let calc_request = json!({
        "a": 10.0,
        "b": 5.0
    });
    
    // Addition
    match client.call_raw("calc.add", &serde_json::to_vec(&calc_request)?) {
        Ok(response) => {
            let response_str = String::from_utf8_lossy(&response);
            println!("   10 + 5 = {}", response_str);
        }
        Err(e) => println!("   Addition failed: {}", e),
    }
    
    // Multiplication
    match client.call_raw("calc.multiply", &serde_json::to_vec(&calc_request)?) {
        Ok(response) => {
            let response_str = String::from_utf8_lossy(&response);
            println!("   10 * 5 = {}", response_str);
        }
        Err(e) => println!("   Multiplication failed: {}", e),
    }
    
    // Division
    match client.call_raw("calc.divide", &serde_json::to_vec(&calc_request)?) {
        Ok(response) => {
            let response_str = String::from_utf8_lossy(&response);
            println!("   10 / 5 = {}", response_str);
        }
        Err(e) => println!("   Division failed: {}", e),
    }
    
    // Test 5: Error case - division by zero
    println!("\n5. Testing error case (division by zero)...");
    let zero_div_request = json!({
        "a": 10.0,
        "b": 0.0
    });
    
    match client.call_raw("calc.divide", &serde_json::to_vec(&zero_div_request)?) {
        Ok(response) => {
            let response_str = String::from_utf8_lossy(&response);
            println!("   Unexpected success: {}", response_str);
        }
        Err(e) => println!("   Expected error: {}", e),
    }
    
    // Test 6: Unknown method
    println!("\n6. Testing unknown method...");
    match client.call_raw("unknown_method", b"{}") {
        Ok(response) => {
            let response_str = String::from_utf8_lossy(&response);
            println!("   Unexpected success: {}", response_str);
        }
        Err(e) => println!("   Expected error: {}", e),
    }
    
    println!("\n=== All tests completed ===");
    Ok(())
}