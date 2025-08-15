//! Driver implementations for Homa transport

use crate::error::{HomaError, Result};
use crate::ffi::{IpAddress, homa_fake_driver_create, homa_driver_destroy, homa_driver_get_local_address, HomaDriver};
use std::ptr::NonNull;

/// Trait for Homa drivers
pub trait Driver {
    /// Get the local IP address of this driver
    fn get_local_address(&self) -> Result<IpAddress>;
    
    /// Get a raw pointer to the underlying driver (for FFI)
    fn as_raw(&self) -> *mut HomaDriver;
}

/// Fake driver implementation for testing
pub struct FakeDriver {
    inner: NonNull<HomaDriver>,
}

impl FakeDriver {
    /// Create a new fake driver
    pub fn new() -> Result<Self> {
        let ptr = unsafe { homa_fake_driver_create() };
        let inner = NonNull::new(ptr)
            .ok_or_else(|| HomaError::driver_init("Failed to create fake driver"))?;
        
        Ok(Self { inner })
    }
}

impl Driver for FakeDriver {
    fn get_local_address(&self) -> Result<IpAddress> {
        let addr = unsafe { homa_driver_get_local_address(self.inner.as_ptr()) };
        Ok(IpAddress { inner: addr })
    }
    
    fn as_raw(&self) -> *mut HomaDriver {
        self.inner.as_ptr()
    }
}

impl Drop for FakeDriver {
    fn drop(&mut self) {
        unsafe {
            homa_driver_destroy(self.inner.as_ptr());
        }
    }
}

// FakeDriver is safe to send between threads
unsafe impl Send for FakeDriver {}
// FakeDriver is safe to share between threads (Homa drivers are thread-safe)
unsafe impl Sync for FakeDriver {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fake_driver_creation() {
        let driver = FakeDriver::new().unwrap();
        let addr = driver.get_local_address().unwrap();
        // Fake driver should return a valid address
        assert_ne!(addr.addr(), 0);
    }

    #[test]
    fn test_fake_driver_multiple_instances() {
        let driver1 = FakeDriver::new().unwrap();
        let driver2 = FakeDriver::new().unwrap();
        
        let addr1 = driver1.get_local_address().unwrap();
        let addr2 = driver2.get_local_address().unwrap();
        
        // Each driver should have a different address
        assert_ne!(addr1.addr(), addr2.addr());
    }
}