//! Example RPC server using Homa transport

use homa_rust::{FakeDriver, Transport, RpcServer, EchoService, CalculatorService, Driver};
use homa_rust::error::Result;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

fn main() -> Result<()> {
    // Initialize logging
    env_logger::init();
    
    println!("Starting Homa RPC Server Example");
    
    // Create a fake driver for testing
    let driver = FakeDriver::new()?;
    let local_addr = driver.get_local_address()?;
    println!("Server listening on: {}", local_addr);
    
    // Create transport
    let transport = Transport::new(driver, 100)?; // Server ID: 100
    
    // Create and configure the RPC server
    let mut server = RpcServer::new(transport);
    
    // Register services
    server.register_service("echo", EchoService::default());
    server.register_service("calc", CalculatorService::default());
    server.register_service("default", EchoService::default());
    
    println!("Registered services:");
    for service in server.list_services() {
        println!("  - {}", service);
        if let Ok(methods) = server.list_methods(&service) {
            for method in methods {
                println!("    - {}", method);
            }
        }
    }
    
    // Set up graceful shutdown
    let server_arc = Arc::new(server);
    let server_clone = server_arc.clone();
    
    ctrlc::set_handler(move || {
        println!("\nReceived Ctrl+C, shutting down server...");
        server_clone.stop();
    }).expect("Error setting Ctrl+C handler");
    
    println!("Server started. Press Ctrl+C to stop.");
    
    // Start the server
    server_arc.start()?;
    
    println!("Server stopped.");
    Ok(())
}