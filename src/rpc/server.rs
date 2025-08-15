//! RPC server implementation

use crate::error::{HomaError, Result};
use crate::transport::Transport;
use crate::rpc::{RpcService, RpcRequest, RpcResponse, RpcError};
use crate::rpc::protocol::RpcHeader;
use std::sync::Arc;
use std::time::Duration;
use std::collections::HashMap;

/// RPC server that handles incoming requests
pub struct RpcServer {
    transport: Arc<Transport>,
    services: HashMap<String, Arc<dyn RpcService>>,
    running: std::sync::atomic::AtomicBool,
}

impl RpcServer {
    /// Create a new RPC server
    pub fn new(transport: Transport) -> Self {
        Self {
            transport: Arc::new(transport),
            services: HashMap::new(),
            running: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// Register a service with the server
    pub fn register_service<S: RpcService + 'static>(&mut self, name: &str, service: S) {
        self.services.insert(name.to_string(), Arc::new(service));
        log::info!("Registered service: {}", name);
    }

    /// Start the server and begin processing requests
    pub fn start(&self) -> Result<()> {
        self.running.store(true, std::sync::atomic::Ordering::SeqCst);
        log::info!("Starting RPC server...");

        while self.running.load(std::sync::atomic::Ordering::SeqCst) {
            if let Some(message) = self.transport.receive()? {
                if let Err(e) = self.handle_message(message) {
                    log::error!("Error handling message: {}", e);
                }
            }

            self.transport.poll();
            std::thread::sleep(Duration::from_micros(100));
        }

        log::info!("RPC server stopped");
        Ok(())
    }

    /// Stop the server
    pub fn stop(&self) {
        self.running.store(false, std::sync::atomic::Ordering::SeqCst);
    }

    /// Handle an incoming message
    fn handle_message(&self, message: crate::message::InMessage) -> Result<()> {
        let data = message.get_all()?;
        
        if data.len() < RpcHeader::SIZE {
            message.fail()?;
            return Err(HomaError::rpc("Message too short for RPC header".to_string()));
        }

        let header = RpcHeader::from_bytes(&data)?;
        
        if !header.is_request() {
            message.fail()?;
            return Err(HomaError::rpc("Expected request message".to_string()));
        }

        let payload = &data[RpcHeader::SIZE..];
        if payload.len() != header.payload_size as usize {
            message.fail()?;
            return Err(HomaError::rpc("Payload size mismatch".to_string()));
        }

        // Parse the request
        let request = match RpcRequest::from_bytes(payload) {
            Ok(req) => req,
            Err(e) => {
                message.fail()?;
                return Err(HomaError::rpc(format!("Failed to parse request: {}", e)));
            }
        };

        log::debug!("Received RPC request: method={}, id={}", request.method, request.id);

        // Process the request
        let response_result = self.process_request(&request);
        
        // Send response (in a real implementation, we'd need the client's address)
        // For now, we'll just acknowledge the message
        match response_result {
            Ok(_) => {
                message.acknowledge()?;
                log::debug!("Successfully processed request {}", request.id);
            }
            Err(e) => {
                message.fail()?;
                log::error!("Failed to process request {}: {}", request.id, e);
            }
        }

        Ok(())
    }

    /// Process an RPC request
    fn process_request(&self, request: &RpcRequest) -> Result<Vec<u8>> {
        // Extract service name from method (format: "service.method")
        let parts: Vec<&str> = request.method.split('.').collect();
        let (service_name, method_name) = if parts.len() == 2 {
            (parts[0], parts[1])
        } else {
            // Default service if no service specified
            ("default", request.method.as_str())
        };

        // Find the service
        let service = self.services.get(service_name)
            .ok_or_else(|| HomaError::rpc(format!("Service not found: {}", service_name)))?;

        // Convert request params to bytes
        let params_bytes = serde_json::to_vec(&request.params)?;

        // Call the service
        let result = service.handle_request(method_name, &params_bytes)?;

        // Create response
        let response = RpcResponse::new(request.id, serde_json::from_slice::<serde_json::Value>(&result)?)?;
        response.to_bytes()
    }

    /// Get the list of registered services
    pub fn list_services(&self) -> Vec<String> {
        self.services.keys().cloned().collect()
    }

    /// Get the methods supported by a service
    pub fn list_methods(&self, service_name: &str) -> Result<Vec<String>> {
        let service = self.services.get(service_name)
            .ok_or_else(|| HomaError::rpc(format!("Service not found: {}", service_name)))?;
        Ok(service.supported_methods())
    }

    /// Run the server with a simple echo service for testing
    pub fn run_with_echo_service(&mut self) -> Result<()> {
        use crate::rpc::EchoService;
        
        self.register_service("echo", EchoService::default());
        self.register_service("default", EchoService::default());
        self.start()
    }

    /// Run the server with a calculator service for testing
    pub fn run_with_calculator_service(&mut self) -> Result<()> {
        use crate::rpc::CalculatorService;
        
        self.register_service("calc", CalculatorService::default());
        self.register_service("default", CalculatorService::default());
        self.start()
    }
}

/// Builder for creating RPC servers
pub struct RpcServerBuilder {
    transport: Option<Transport>,
    services: HashMap<String, Arc<dyn RpcService>>,
}

impl RpcServerBuilder {
    /// Create a new server builder
    pub fn new() -> Self {
        Self {
            transport: None,
            services: HashMap::new(),
        }
    }

    /// Set the transport for the server
    pub fn transport(mut self, transport: Transport) -> Self {
        self.transport = Some(transport);
        self
    }

    /// Add a service to the server
    pub fn service<S: RpcService + 'static>(mut self, name: &str, service: S) -> Self {
        self.services.insert(name.to_string(), Arc::new(service));
        self
    }

    /// Build the RPC server
    pub fn build(self) -> Result<RpcServer> {
        let transport = self.transport
            .ok_or_else(|| HomaError::rpc("Transport not set".to_string()))?;
        
        let mut server = RpcServer::new(transport);
        for (name, service) in self.services {
            server.services.insert(name, service);
        }
        
        Ok(server)
    }
}

impl Default for RpcServerBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::FakeDriver;
    use crate::rpc::EchoService;

    #[test]
    fn test_server_creation() {
        let driver = FakeDriver::new().unwrap();
        let transport = Transport::new(driver, 1).unwrap();
        let mut server = RpcServer::new(transport);
        
        server.register_service("test", EchoService::default());
        assert_eq!(server.list_services().len(), 1);
    }

    #[test]
    fn test_server_builder() {
        let driver = FakeDriver::new().unwrap();
        let transport = Transport::new(driver, 1).unwrap();
        
        let server = RpcServerBuilder::new()
            .transport(transport)
            .service("echo", EchoService::default())
            .build()
            .unwrap();
        
        assert_eq!(server.list_services().len(), 1);
    }

    #[test]
    fn test_service_methods() {
        let driver = FakeDriver::new().unwrap();
        let transport = Transport::new(driver, 1).unwrap();
        let mut server = RpcServer::new(transport);
        
        server.register_service("echo", EchoService::default());
        let methods = server.list_methods("echo").unwrap();
        assert!(methods.contains(&"echo".to_string()));
        assert!(methods.contains(&"ping".to_string()));
    }
}