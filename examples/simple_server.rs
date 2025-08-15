//! Simple Homa RPC server example

use homa_rpc::{Server, Result};
use std::net::SocketAddr;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    homa_rpc::init();
    
    // Create server
    let addr: SocketAddr = "127.0.0.1:4000".parse().unwrap();
    let server = Server::bind(addr).await?;
    
    // Register echo method
    server.register_method("echo", |payload| {
        println!("Echo request: {} bytes", payload.len());
        Ok(payload.to_vec())
    });
    
    // Register uppercase method
    server.register_method("uppercase", |payload| {
        let input = String::from_utf8(payload.to_vec())
            .map_err(|e| homa_rpc::Error::invalid_message(format!("Invalid UTF-8: {}", e)))?;
        
        let output = input.to_uppercase();
        Ok(output.into_bytes())
    });
    
    // Register add method (expects two i32 numbers)
    server.register_method("add", |payload| {
        if payload.len() != 8 {
            return Err(homa_rpc::Error::invalid_message("Expected 8 bytes (two i32 values)"));
        }
        
        let a = i32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]);
        let b = i32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]);
        let result = a + b;
        
        Ok(result.to_le_bytes().to_vec())
    });
    
    println!("Homa RPC server listening on {}", addr);
    println!("Available methods: echo, uppercase, add");
    println!("Press Ctrl+C to stop");
    
    // Start serving
    server.serve().await?;
    
    Ok(())
}