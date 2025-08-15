# Homa RPC - Rust Implementation

A high-performance RPC client and server implementation in Rust using the [HomaModule](https://github.com/PlatformLab/HomaModule) transport protocol.

## Overview

HomaModule is a Linux kernel module that implements the Homa transport protocol, designed for ultra-low latency datacenter communication. This project provides Rust bindings and a high-level RPC framework built on top of HomaModule.

## Features

- **Ultra-low latency**: Built on the Homa transport protocol optimized for datacenter networks
- **Type-safe**: Rust's type system ensures memory safety and prevents common networking bugs
- **Async/await support**: Full integration with Tokio for async programming
- **Automatic serialization**: Uses bincode for efficient message serialization
- **Connection management**: Automatic buffer management and resource cleanup
- **Error handling**: Comprehensive error types with recovery information

## System Requirements

- Linux kernel with development headers
- Rust 1.70+ with Cargo
- Git, Make, GCC
- Root access for kernel module installation

## Quick Start

### 1. Check Requirements

```bash
make check-requirements
```

### 2. Build Everything

```bash
make all
```

This will:
- Clone and build HomaModule
- Generate Rust bindings
- Build the RPC library and examples

### 3. Install Kernel Module

```bash
make install-kernel-module
```

**Note**: This requires sudo access and will load the Homa kernel module.

### 4. Run Examples

In one terminal, start the server:
```bash
make run-server
```

In another terminal, run the client:
```bash
make run-client
```

## Usage

### Server Example

```rust
use homa_rpc::{Server, Result};

#[tokio::main]
async fn main() -> Result<()> {
    homa_rpc::init();
    
    let server = Server::bind("127.0.0.1:4000").await?;
    
    // Register an echo method
    server.register_method("echo", |payload| {
        Ok(payload.to_vec())
    });
    
    // Register a method that processes strings
    server.register_method("uppercase", |payload| {
        let input = String::from_utf8(payload.to_vec())?;
        Ok(input.to_uppercase().into_bytes())
    });
    
    server.serve().await
}
```

### Client Example

```rust
use homa_rpc::{Client, RpcRequest, Result};

#[tokio::main]
async fn main() -> Result<()> {
    homa_rpc::init();
    
    let client = Client::connect("127.0.0.1:4000").await?;
    
    // Make an RPC call
    let request = RpcRequest::new("echo", b"Hello, Homa!");
    let response = client.call(request).await?;
    
    if response.is_success() {
        println!("Response: {:?}", response.payload);
    }
    
    Ok(())
}
```

## API Documentation

### Core Types

- **`Client`**: RPC client for making requests
- **`Server`**: RPC server for handling requests  
- **`RpcRequest`**: Request message with method name and payload
- **`RpcResponse`**: Response message with status and payload
- **`Error`**: Comprehensive error type with categorization

### Client Methods

- `Client::connect(addr)` - Connect to a server
- `client.call(request)` - Make an RPC call and wait for response
- `client.send(request)` - Send request without waiting (fire-and-forget)
- `client.set_default_timeout(duration)` - Set default request timeout

### Server Methods

- `Server::bind(addr)` - Create server bound to address
- `server.register_method(name, handler)` - Register synchronous method
- `server.register_async_method(name, handler)` - Register async method
- `server.serve()` - Start serving requests

## Performance

Homa is designed for ultra-low latency:

- **99th percentile latency**: Often better than TCP's mean latency
- **SRPT scheduling**: Shortest Remaining Processing Time for optimal performance
- **Zero-copy**: Efficient buffer management with minimal copying
- **Kernel bypass**: Direct kernel module integration

## Architecture

```
┌─────────────────┐    ┌─────────────────┐
│   Rust Client   │    │   Rust Server   │
├─────────────────┤    ├─────────────────┤
│   RPC Protocol  │    │   RPC Protocol  │
├─────────────────┤    ├─────────────────┤
│  Homa Bindings  │    │  Homa Bindings  │
├─────────────────┤    ├─────────────────┤
│  HomaModule     │◄──►│  HomaModule     │
│ (Kernel Space)  │    │ (Kernel Space)  │
└─────────────────┘    └─────────────────┘
```

## Building from Source

### Prerequisites

```bash
# Ubuntu/Debian
sudo apt-get install build-essential linux-headers-$(uname -r) git

# RHEL/CentOS
sudo yum groupinstall "Development Tools"
sudo yum install kernel-devel git
```

### Build Steps

```bash
# Clone this repository
git clone <repository-url>
cd homa-rpc

# Check system requirements
make check-requirements

# Build everything
make all

# Run tests
make test
```

## Troubleshooting

### Kernel Module Issues

If the kernel module fails to load:

```bash
# Check kernel logs
dmesg | tail

# Verify kernel headers
ls /lib/modules/$(uname -r)/build

# Try manual module loading
cd HomaModule
sudo insmod homa.ko
```

### Build Issues

If bindgen fails:

```bash
# Install required packages
sudo apt-get install libclang-dev

# Or on RHEL/CentOS
sudo yum install clang-devel
```

### Permission Issues

Homa requires raw socket access:

```bash
# Run with sudo, or
sudo setcap cap_net_raw+ep target/release/examples/simple_client
```

## Development

### Project Structure

```
├── src/
│   ├── lib.rs          # Main library
│   ├── bindings.rs     # C bindings
│   ├── client.rs       # RPC client
│   ├── server.rs       # RPC server
│   ├── protocol.rs     # Message protocol
│   └── error.rs        # Error handling
├── examples/
│   ├── simple_client.rs
│   └── simple_server.rs
├── tests/
│   └── integration_test.rs
├── Cargo.toml
├── build.rs            # Build script
├── wrapper.h           # C header wrapper
└── Makefile
```

### Running Tests

```bash
# Unit tests
cargo test

# Integration tests
cargo test --test integration_test

# All tests
make test
```

### Debugging

Enable debug logging:

```bash
RUST_LOG=debug cargo run --example simple_server
```

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## License

This project is licensed under the MIT OR Apache-2.0 license.

## References

- [HomaModule Repository](https://github.com/PlatformLab/HomaModule)
- [Homa Transport Protocol Paper](https://www.usenix.org/system/files/atc21-ousterhout.pdf)
- [Homa Wiki](https://homa-transport.atlassian.net/wiki/spaces/HOMA)

## Acknowledgments

- Stanford Platform Lab for the HomaModule implementation
- The Rust community for excellent async networking libraries