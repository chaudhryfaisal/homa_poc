//! # Homa RPC
//!
//! A Rust implementation of RPC client and server using the HomaModule transport protocol.
//!
//! HomaModule is a Linux kernel module that implements the Homa transport protocol,
//! designed for ultra-low latency datacenter communication.
//!
//! ## Features
//!
//! - High-performance RPC communication using Homa transport
//! - Async/await support with Tokio integration
//! - Type-safe message serialization with Serde
//! - Automatic buffer management
//! - Connection pooling and load balancing
//!
//! ## Example
//!
//! ```rust,no_run
//! use homa_rpc::{Client, Server, RpcRequest, RpcResponse};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Start server
//!     let server = Server::bind("127.0.0.1:4000").await?;
//!     
//!     // Create client
//!     let client = Client::connect("127.0.0.1:4000").await?;
//!     
//!     // Send request
//!     let request = RpcRequest::new("echo", b"Hello, Homa!");
//!     let response = client.call(request).await?;
//!     
//!     println!("Response: {:?}", response);
//!     Ok(())
//! }
//! ```

pub mod bindings;
pub mod client;
pub mod error;
pub mod protocol;
pub mod server;

// Re-export main types for convenience
pub use client::Client;
pub use error::{Error, Result};
pub use protocol::{RpcRequest, RpcResponse};
pub use server::Server;

/// Initialize the Homa RPC library
///
/// This function should be called once at the start of your application.
/// It sets up logging and performs any necessary initialization.
pub fn init() {
    env_logger::init();
    log::info!("Homa RPC library initialized");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init() {
        init();
        // Test passes if no panic occurs
    }
}