//! Message types for Homa transport

use crate::error::{HomaError, Result};
use crate::ffi::{
    SocketAddress, MessageStatus, HomaOutMessage, HomaInMessage,
    homa_out_message_append, homa_out_message_send, homa_out_message_get_status,
    homa_out_message_length, homa_out_message_release,
    homa_in_message_get, homa_in_message_length, homa_in_message_acknowledge,
    homa_in_message_dropped, homa_in_message_fail, homa_in_message_strip,
    homa_in_message_release,
};
use std::ptr::NonNull;

/// Outbound message that can be sent over the network
pub struct OutMessage {
    inner: NonNull<HomaOutMessage>,
}

impl OutMessage {
    /// Create a new OutMessage from a raw pointer
    pub(crate) fn from_raw(ptr: *mut HomaOutMessage) -> Result<Self> {
        let inner = NonNull::new(ptr)
            .ok_or_else(|| HomaError::MessageAlloc)?;
        Ok(Self { inner })
    }

    /// Append data to the message
    pub fn append(&mut self, data: &[u8]) -> Result<()> {
        unsafe {
            homa_out_message_append(
                self.inner.as_ptr(),
                data.as_ptr() as *const libc::c_void,
                data.len(),
            );
        }
        Ok(())
    }

    /// Send the message to the specified destination
    pub fn send(&mut self, destination: SocketAddress) -> Result<()> {
        unsafe {
            homa_out_message_send(self.inner.as_ptr(), destination.inner);
        }
        Ok(())
    }

    /// Get the current status of the message
    pub fn get_status(&self) -> MessageStatus {
        let status = unsafe { homa_out_message_get_status(self.inner.as_ptr()) };
        MessageStatus::from(status)
    }

    /// Get the length of the message in bytes
    pub fn length(&self) -> usize {
        unsafe { homa_out_message_length(self.inner.as_ptr()) }
    }

    /// Check if the message has completed successfully
    pub fn is_completed(&self) -> bool {
        matches!(self.get_status(), MessageStatus::Completed)
    }

    /// Check if the message has failed
    pub fn is_failed(&self) -> bool {
        matches!(self.get_status(), MessageStatus::Failed)
    }

    /// Check if the message is still in progress
    pub fn is_in_progress(&self) -> bool {
        matches!(self.get_status(), MessageStatus::InProgress)
    }

    /// Wait for the message to complete or fail
    pub fn wait_for_completion(&self) -> Result<()> {
        loop {
            match self.get_status() {
                MessageStatus::Completed => return Ok(()),
                MessageStatus::Failed => return Err(HomaError::message_send("Message failed")),
                _ => {
                    // In a real implementation, we might want to call transport.poll() here
                    // For now, we'll just continue the loop
                    std::thread::yield_now();
                }
            }
        }
    }
}

impl Drop for OutMessage {
    fn drop(&mut self) {
        unsafe {
            homa_out_message_release(self.inner.as_ptr());
        }
    }
}

// OutMessage is safe to send between threads
unsafe impl Send for OutMessage {}

/// Inbound message received from the network
pub struct InMessage {
    inner: NonNull<HomaInMessage>,
}

impl InMessage {
    /// Create a new InMessage from a raw pointer
    pub(crate) fn from_raw(ptr: *mut HomaInMessage) -> Result<Self> {
        let inner = NonNull::new(ptr)
            .ok_or_else(|| HomaError::message_receive("Null message pointer"))?;
        Ok(Self { inner })
    }

    /// Get a portion of the message data
    pub fn get(&self, offset: usize, buffer: &mut [u8]) -> Result<usize> {
        let bytes_read = unsafe {
            homa_in_message_get(
                self.inner.as_ptr(),
                offset,
                buffer.as_mut_ptr() as *mut libc::c_void,
                buffer.len(),
            )
        };
        Ok(bytes_read)
    }

    /// Get all message data
    pub fn get_all(&self) -> Result<Vec<u8>> {
        let length = self.length();
        let mut buffer = vec![0u8; length];
        let bytes_read = self.get(0, &mut buffer)?;
        buffer.truncate(bytes_read);
        Ok(buffer)
    }

    /// Get the length of the message in bytes
    pub fn length(&self) -> usize {
        unsafe { homa_in_message_length(self.inner.as_ptr()) }
    }

    /// Acknowledge successful processing of the message
    pub fn acknowledge(&self) -> Result<()> {
        unsafe {
            homa_in_message_acknowledge(self.inner.as_ptr());
        }
        Ok(())
    }

    /// Check if the sender has dropped this message
    pub fn is_dropped(&self) -> bool {
        unsafe { homa_in_message_dropped(self.inner.as_ptr()) != 0 }
    }

    /// Indicate that processing of this message failed
    pub fn fail(&self) -> Result<()> {
        unsafe {
            homa_in_message_fail(self.inner.as_ptr());
        }
        Ok(())
    }

    /// Remove bytes from the beginning of the message
    pub fn strip(&mut self, count: usize) -> Result<()> {
        unsafe {
            homa_in_message_strip(self.inner.as_ptr(), count);
        }
        Ok(())
    }

    /// Get the message data as a string (assuming UTF-8)
    pub fn as_string(&self) -> Result<String> {
        let data = self.get_all()?;
        String::from_utf8(data).map_err(|e| {
            HomaError::message_receive(format!("Invalid UTF-8: {}", e))
        })
    }
}

impl Drop for InMessage {
    fn drop(&mut self) {
        unsafe {
            homa_in_message_release(self.inner.as_ptr());
        }
    }
}

// InMessage is safe to send between threads
unsafe impl Send for InMessage {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_status_checks() {
        // These are unit tests for the status checking methods
        // We can't easily test with real messages without a full transport setup
        assert!(true); // Placeholder test
    }
}