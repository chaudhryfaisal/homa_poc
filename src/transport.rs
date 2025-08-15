//! Transport implementation for Homa

use crate::error::{HomaError, Result};
use crate::driver::Driver;
use crate::message::{InMessage, OutMessage};
use crate::ffi::{
    HomaTransport, homa_transport_create, homa_transport_destroy,
    homa_transport_poll, homa_transport_alloc, homa_transport_receive,
};
use std::ptr::NonNull;
use std::time::{Duration, Instant};

/// Homa transport for sending and receiving messages
pub struct Transport {
    inner: NonNull<HomaTransport>,
}

impl Transport {
    /// Create a new transport with the given driver and transport ID
    pub fn new<D: Driver>(driver: D, transport_id: u64) -> Result<Self> {
        let ptr = unsafe { homa_transport_create(driver.as_raw(), transport_id) };
        let inner = NonNull::new(ptr)
            .ok_or_else(|| HomaError::transport_init("Failed to create transport"))?;
        
        Ok(Self { inner })
    }

    /// Allocate a new outbound message
    pub fn alloc(&self, source_port: u16) -> Result<OutMessage> {
        let ptr = unsafe { homa_transport_alloc(self.inner.as_ptr(), source_port) };
        OutMessage::from_raw(ptr)
    }

    /// Receive an inbound message if available
    pub fn receive(&self) -> Result<Option<InMessage>> {
        let ptr = unsafe { homa_transport_receive(self.inner.as_ptr()) };
        if ptr.is_null() {
            Ok(None)
        } else {
            Ok(Some(InMessage::from_raw(ptr)?))
        }
    }

    /// Poll the transport to make progress
    pub fn poll(&self) {
        unsafe {
            homa_transport_poll(self.inner.as_ptr());
        }
    }

    /// Wait for an incoming message with a timeout
    pub fn receive_timeout(&self, timeout: Duration) -> Result<Option<InMessage>> {
        let start = Instant::now();
        
        loop {
            if let Some(message) = self.receive()? {
                return Ok(Some(message));
            }
            
            if start.elapsed() >= timeout {
                return Ok(None);
            }
            
            self.poll();
            std::thread::sleep(Duration::from_micros(100));
        }
    }

    /// Send a message and wait for completion
    pub fn send_and_wait(&self, mut message: OutMessage, timeout: Duration) -> Result<()> {
        let start = Instant::now();
        
        loop {
            match message.get_status() {
                crate::ffi::MessageStatus::Completed => return Ok(()),
                crate::ffi::MessageStatus::Failed => {
                    return Err(HomaError::message_send("Message failed"));
                }
                _ => {
                    if start.elapsed() >= timeout {
                        return Err(HomaError::Timeout);
                    }
                    self.poll();
                    std::thread::sleep(Duration::from_micros(100));
                }
            }
        }
    }

    /// Create a simple echo server that responds to all incoming messages
    pub fn run_echo_server(&self) -> Result<()> {
        log::info!("Starting echo server...");
        
        loop {
            if let Some(message) = self.receive()? {
                log::debug!("Received message of {} bytes", message.length());
                
                // Echo the message back (this is a simplified echo)
                // In a real implementation, we'd need to extract the sender's address
                // and send a response back to them
                message.acknowledge()?;
                log::debug!("Acknowledged message");
            }
            
            self.poll();
            std::thread::sleep(Duration::from_micros(100));
        }
    }

    /// Run the transport event loop
    pub fn run(&self) {
        loop {
            self.poll();
            std::thread::sleep(Duration::from_micros(100));
        }
    }
}

impl Drop for Transport {
    fn drop(&mut self) {
        unsafe {
            homa_transport_destroy(self.inner.as_ptr());
        }
    }
}

// Transport is safe to send between threads
unsafe impl Send for Transport {}
// Transport is safe to share between threads (Homa transports are thread-safe)
unsafe impl Sync for Transport {}

/// Builder for creating transports with custom configuration
pub struct TransportBuilder {
    transport_id: u64,
}

impl TransportBuilder {
    /// Create a new transport builder
    pub fn new(transport_id: u64) -> Self {
        Self { transport_id }
    }

    /// Build the transport with the given driver
    pub fn build<D: Driver>(self, driver: D) -> Result<Transport> {
        Transport::new(driver, self.transport_id)
    }
}

impl Default for TransportBuilder {
    fn default() -> Self {
        Self::new(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::FakeDriver;

    #[test]
    fn test_transport_creation() {
        let driver = FakeDriver::new().unwrap();
        let transport = Transport::new(driver, 1).unwrap();
        
        // Basic smoke test
        transport.poll();
    }

    #[test]
    fn test_transport_builder() {
        let driver = FakeDriver::new().unwrap();
        let transport = TransportBuilder::new(42)
            .build(driver)
            .unwrap();
        
        transport.poll();
    }

    #[test]
    fn test_message_allocation() {
        let driver = FakeDriver::new().unwrap();
        let transport = Transport::new(driver, 1).unwrap();
        
        let message = transport.alloc(8080).unwrap();
        assert_eq!(message.length(), 0);
    }

    #[test]
    fn test_receive_no_messages() {
        let driver = FakeDriver::new().unwrap();
        let transport = Transport::new(driver, 1).unwrap();
        
        let message = transport.receive().unwrap();
        assert!(message.is_none());
    }
}