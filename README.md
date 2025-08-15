# Homa Rust - Rust RPC Client and Server using Homa Transport

A Rust implementation of RPC client and server using the [Homa transport protocol](https://github.com/PlatformLab/Homa), a high-performance transport protocol designed for datacenter networks.

## Features

- **High Performance**: Built on top of Homa's low-latency transport protocol
- **Userspace Implementation**: Bypasses kernel for maximum performance
- **Type-Safe RPC**: Rust's type system ensures safe and reliable RPC communication
- **Multiple Drivers**: Support for both DPDK (production) and Fake (testing) drivers
- **Async Support**: Optional async/await support with Tokio
- **Extensible Services**: Easy to implement custom RPC services
- **Built-in Services**: Echo and Calculator services for testing and examples

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Rust Application Layer                   │
├─────────────────────┬───────────────────────────────────────┤
│     RPC Client      │            RPC Server                 │
├─────────────────────┴───────────────────────────────────────┤
│                  Rust Homa Wrapper                         │
├─────────────────────────────────────────────────────────────┤
│                    FFI Bindings                             │
├─────────────────────────────────────────────────────────────┤
│                  Homa C++ Library                           │
├─────────────────────┬───────────────────────────────────────┤
│    DPDK Driver      │           Fake Driver                 │
├─────────────────────┴───────────────────────────────────────┤
│              Physical Network / Simulation                  │
└─────────────────────────────────────────────────────────────┘
```

## Quick Start

### Prerequisites

- Rust 1.70+ with Cargo
- CMake 3.11+
- C++11 compatible compiler
- Git

For DPDK support (optional):
- DPDK 18.11+
- Compatible network interface

### Installation

1. **Clone and build the project:**

```bash
git clone <repository-url>
cd homa-rust

# Download and build Homa C++ library
make homa

# Install Homa library locally
make install

# Build Rust project
cargo build
```

2. **Run tests:**

```bash
# Run unit tests
cargo test

# Run integration tests
cargo test --test integration_test
```

### Basic Usage

#### Server Example

```rust
use homa_rust::{FakeDriver, Transport, RpcServer, EchoService};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create driver and transport
    let driver = FakeDriver::new()?;
    let transport = Transport::new(driver, 100)?; // Server ID: 100
    
    // Create and configure server
    let mut server = RpcServer::new(transport);
    server.register_service("echo", EchoService::default());
    
    // Start server
    println!("Starting server...");
    server.start()?;
    
    Ok(())
}
```

#### Client Example

```rust
use homa_rust::{FakeDriver, Transport, RpcClient, SocketAddress, IpAddress};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create driver and transport
    let driver = FakeDriver::new()?;
    let transport = Transport::new(driver, 200)?; // Client ID: 200
    
    // Create client
    let server_addr = SocketAddress::new(IpAddress::localhost(), 8080);
    let client = RpcClient::new(transport, server_addr);
    
    // Make RPC calls
    let response = client.echo("Hello, Homa!")?;
    println!("Server response: {}", response);
    
    Ok(())
}
```

## Running Examples

### Start the Server

```bash
# Terminal 1: Start the RPC server
cargo run --example server

# Output:
# Starting Homa RPC Server Example
# Server listening on: 192.168.1.100
# Registered services:
#   - echo
#     - echo
#     - ping
#     - uppercase
#   - calc
#     - add
#     - subtract
#     - multiply
#     - divide
# Server started. Press Ctrl+C to stop.
```

### Run the Client

```bash
# Terminal 2: Run the RPC client
cargo run --example client

# Output:
# Starting Homa RPC Client Example
# Client address: 192.168.1.101
# Connecting to server: 127.0.0.1:8080
# 
# === RPC Call Demonstrations ===
# 
# 1. Testing ping...
#    Ping response: pong
# 
# 2. Testing echo...
#    Echo response: Hello, Homa!
# 
# 3. Testing calculator operations...
#    10 + 5 = 15.0
#    10 * 5 = 50.0
#    10 / 5 = 2.0
```

## API Reference

### Core Types

#### Transport
```rust
pub struct Transport { /* ... */ }

impl Transport {
    pub fn new<D: Driver>(driver: D, transport_id: u64) -> Result<Self>;
    pub fn alloc(&self, source_port: u16) -> Result<OutMessage>;
    pub fn receive(&self) -> Result<Option<InMessage>>;
    pub fn poll(&self);
}
```

#### RpcServer
```rust
pub struct RpcServer { /* ... */ }

impl RpcServer {
    pub fn new(transport: Transport) -> Self;
    pub fn register_service<S: RpcService + 'static>(&mut self, name: &str, service: S);
    pub fn start(&self) -> Result<()>;
    pub fn stop(&self);
}
```

#### RpcClient
```rust
pub struct RpcClient { /* ... */ }

impl RpcClient {
    pub fn new(transport: Transport, server_address: SocketAddress) -> Self;
    pub fn call<P, R>(&self, method: &str, params: P) -> Result<R>
    where P: Serialize, R: DeserializeOwned;
    pub fn ping(&self) -> Result<String>;
    pub fn echo(&self, message: &str) -> Result<String>;
}
```

### Custom Services

Implement the `RpcService` trait to create custom services:

```rust
use homa_rust::rpc::RpcService;
use serde::{Serialize, Deserialize};

#[derive(Default)]
pub struct MyService;

impl RpcService for MyService {
    fn handle_request(&self, method: &str, params: &[u8]) -> Result<Vec<u8>> {
        match method {
            "my_method" => {
                // Parse params, process request, return response
                Ok(b"response".to_vec())
            }
            _ => Err(HomaError::rpc(format!("Unknown method: {}", method))),
        }
    }
    
    fn supported_methods(&self) -> Vec<String> {
        vec!["my_method".to_string()]
    }
}
```

## Build System

The project uses a Makefile to manage the complex build process:

### Available Targets

```bash
make help              # Show available targets
make homa              # Download and build Homa C++ library
make install           # Install Homa library locally
make rust              # Build Rust project
make test              # Run tests
make clean             # Clean all build artifacts
make deps-ubuntu       # Install dependencies on Ubuntu
make deps-fedora       # Install dependencies on Fedora
```

### Build Process

1. **Download Homa**: Clones the Homa repository from GitHub
2. **Build C++ Library**: Compiles Homa using CMake
3. **Generate FFI Wrapper**: Creates C wrapper for Rust FFI
4. **Generate Bindings**: Uses bindgen to create Rust bindings
5. **Compile Rust**: Links everything together

## Testing

### Unit Tests
```bash
cargo test
```

### Integration Tests
```bash
cargo test --test integration_test
```

### Example Tests
```bash
# Test server (run in background)
cargo run --example server &

# Test client
cargo run --example client

# Stop server
pkill -f "cargo run --example server"
```

## Performance Considerations

- **Fake Driver**: Use for testing and development. Simulates network in memory.
- **DPDK Driver**: Use for production. Requires DPDK setup and compatible hardware.
- **Polling**: Homa requires regular polling for progress. Consider this in your application design.
- **Message Lifecycle**: Properly manage message allocation and release to avoid memory leaks.

## Troubleshooting

### Build Issues

1. **Homa not found**: Run `make install` to build and install Homa library
2. **DPDK errors**: Ensure DPDK is properly installed or use fake driver for testing
3. **Linking errors**: Check that all dependencies are installed

### Runtime Issues

1. **Transport creation fails**: Verify driver initialization
2. **RPC calls timeout**: Check network connectivity and server status
3. **Message allocation fails**: Ensure transport is properly initialized

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests for new functionality
5. Run the test suite
6. Submit a pull request

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Acknowledgments

- [Stanford PlatformLab](https://platformlab.stanford.edu) for the Homa transport protocol
- [DPDK](https://www.dpdk.org) for high-performance packet processing
- The Rust community for excellent FFI and async support

## Related Projects

- [Homa C++ Library](https://github.com/PlatformLab/Homa) - Original Homa implementation
- [Homa Linux Kernel Module](https://github.com/PlatformLab/HomaModule) - Production kernel implementation
- [Homa Paper](https://arxiv.org/abs/1803.09615) - Research paper describing Homa