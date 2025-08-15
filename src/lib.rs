//! Homa Rust - Rust bindings for the Homa transport protocol
//!
//! This library provides Rust bindings for the Homa transport protocol,
//! a high-performance transport protocol designed for datacenter networks.
//!
//! # Features
//!
//! - Low-latency message transport
//! - High throughput for large messages
//! - Userspace implementation bypassing kernel
//! - Support for both fake (testing) and DPDK drivers
//!
//! # Example
//!
//! ```rust,no_run
//! use homa_rust::{Transport, FakeDriver, SocketAddress, IpAddress};
//!
//! // Create a fake driver for testing
//! let driver = FakeDriver::new()?;
//! let transport = Transport::new(driver, 1)?;
//!
//! // Server side - receive messages
//! if let Some(message) = transport.receive()? {
//!     let data = message.get_all()?;
//!     println!("Received: {:?}", data);
//!     message.acknowledge()?;
//! }
//!
//! // Client side - send messages
//! let mut out_msg = transport.alloc(8080)?;
//! out_msg.append(b"Hello, Homa!")?;
//! out_msg.send(SocketAddress::new(IpAddress::from_str("127.0.0.1")?, 8080))?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

pub mod error;
pub mod ffi;
pub mod transport;
pub mod driver;
pub mod message;
pub mod rpc;

// Re-export main types
pub use error::{HomaError, Result};
pub use transport::Transport;
pub use driver::{Driver, FakeDriver};
pub use message::{InMessage, OutMessage};
pub use ffi::{IpAddress, SocketAddress, MessageStatus};

// Re-export RPC types
pub use rpc::{RpcClient, RpcServer, RpcRequest, RpcResponse, RpcError, EchoService, CalculatorService};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_functionality() {
        // Basic smoke test to ensure the library compiles and links
        assert!(true);
    }
}