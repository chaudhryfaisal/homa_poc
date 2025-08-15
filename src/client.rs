//! Homa RPC client implementation

use crate::{bindings, protocol::{RpcRequest, RpcResponse}, Error, Result};
use libc::{c_int, c_void, sockaddr_in, AF_INET};
use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::oneshot;

/// Default timeout for RPC calls
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// Default buffer size for receive operations
const DEFAULT_BUFFER_SIZE: usize = 1024 * 1024; // 1MB

/// Homa RPC client
pub struct Client {
    /// Socket file descriptor
    socket_fd: c_int,
    /// Receive buffer
    buffer: *mut c_void,
    /// Buffer size
    buffer_size: usize,
    /// Pending requests
    pending_requests: Arc<Mutex<HashMap<u64, oneshot::Sender<RpcResponse>>>>,
    /// Default timeout for requests
    default_timeout: Duration,
    /// Server address
    server_addr: SocketAddr,
}

impl Client {
    /// Connect to a Homa server
    pub async fn connect<A: Into<SocketAddr>>(addr: A) -> Result<Self> {
        let server_addr = addr.into();
        
        // Create Homa socket
        let socket_fd = bindings::create_homa_socket()?;
        
        // Allocate receive buffer
        let buffer_size = DEFAULT_BUFFER_SIZE;
        let buffer = bindings::allocate_buffer(buffer_size)?;
        
        // Setup receive buffer
        bindings::setup_receive_buffer(socket_fd, buffer, buffer_size)?;
        
        log::info!("Connected to Homa server at {}", server_addr);
        
        Ok(Client {
            socket_fd,
            buffer,
            buffer_size,
            pending_requests: Arc::new(Mutex::new(HashMap::new())),
            default_timeout: DEFAULT_TIMEOUT,
            server_addr,
        })
    }

    /// Make an RPC call
    pub async fn call(&self, request: RpcRequest) -> Result<RpcResponse> {
        self.call_with_timeout(request, self.default_timeout).await
    }

    /// Make an RPC call with custom timeout
    pub async fn call_with_timeout(&self, request: RpcRequest, timeout: Duration) -> Result<RpcResponse> {
        // Validate request
        request.validate()?;
        
        // Create response channel
        let (tx, rx) = oneshot::channel();
        
        // Register pending request
        {
            let mut pending = self.pending_requests.lock().unwrap();
            pending.insert(request.id, tx);
        }
        
        // Send request
        self.send_request(&request).await?;
        
        // Wait for response with timeout
        let response = tokio::time::timeout(timeout, rx)
            .await
            .map_err(|_| Error::Timeout)?
            .map_err(|_| Error::client_error("Response channel closed"))?;
        
        // Remove from pending requests
        {
            let mut pending = self.pending_requests.lock().unwrap();
            pending.remove(&request.id);
        }
        
        Ok(response)
    }

    /// Send a request without waiting for response (fire-and-forget)
    pub async fn send(&self, request: RpcRequest) -> Result<()> {
        request.validate()?;
        self.send_request(&request).await
    }

    /// Set default timeout for requests
    pub fn set_default_timeout(&mut self, timeout: Duration) {
        self.default_timeout = timeout;
    }

    /// Get current default timeout
    pub fn default_timeout(&self) -> Duration {
        self.default_timeout
    }

    /// Send a request message
    async fn send_request(&self, request: &RpcRequest) -> Result<()> {
        let data = request.serialize()?;
        
        // Prepare message headers
        let mut send_args = bindings::homa_sendmsg_args {
            id: 0, // New request
            completion_cookie: request.id,
            flags: 0,
            reserved: 0,
        };
        
        let iovec = libc::iovec {
            iov_base: data.as_ptr() as *mut c_void,
            iov_len: data.len(),
        };
        
        let server_sockaddr = socket_addr_to_sockaddr_in(&self.server_addr);
        
        let msghdr = libc::msghdr {
            msg_name: &server_sockaddr as *const _ as *mut c_void,
            msg_namelen: std::mem::size_of::<sockaddr_in>() as u32,
            msg_iov: &iovec as *const _ as *mut libc::iovec,
            msg_iovlen: 1,
            msg_control: &mut send_args as *mut _ as *mut c_void,
            msg_controllen: std::mem::size_of::<bindings::homa_sendmsg_args>(),
            msg_flags: 0,
        };
        
        // Send message directly (it's a blocking syscall but should be fast)
        bindings::send_message(self.socket_fd, &msghdr, 0)?;
        
        log::debug!("Sent request {} to {}", request.id, self.server_addr);
        Ok(())
    }

    /// Start receiving responses (should be called once)
    pub async fn start_receiving(&self) -> Result<()> {
        let socket_fd = self.socket_fd;
        let buffer_ptr = self.buffer as usize; // Convert to usize for Send
        let buffer_size = self.buffer_size;
        let pending_requests = Arc::clone(&self.pending_requests);
        
        tokio::task::spawn_blocking(move || {
            let buffer = buffer_ptr as *mut c_void; // Convert back to pointer
            Self::receive_loop(socket_fd, buffer, buffer_size, pending_requests)
        })
        .await
        .map_err(|e| Error::async_error(format!("Receive task failed: {}", e)))?
    }

    /// Main receive loop (runs in blocking task)
    fn receive_loop(
        socket_fd: c_int,
        buffer: *mut c_void,
        _buffer_size: usize,
        pending_requests: Arc<Mutex<HashMap<u64, oneshot::Sender<RpcResponse>>>>,
    ) -> Result<()> {
        let mut recv_args = bindings::homa_recvmsg_args {
            id: 0, // Receive any message
            completion_cookie: 0,
            num_bpages: 0,
            reserved: 0,
            bpage_offsets: [0; bindings::HOMA_MAX_BPAGES as usize],
        };
        
        let mut source_addr: sockaddr_in = unsafe { std::mem::zeroed() };
        
        loop {
            let msghdr = libc::msghdr {
                msg_name: &mut source_addr as *mut _ as *mut c_void,
                msg_namelen: std::mem::size_of::<sockaddr_in>() as u32,
                msg_iov: std::ptr::null_mut(),
                msg_iovlen: 0,
                msg_control: &mut recv_args as *mut _ as *mut c_void,
                msg_controllen: std::mem::size_of::<bindings::homa_recvmsg_args>(),
                msg_flags: 0,
            };
            
            // Receive message
            let length = match bindings::receive_message(socket_fd, &msghdr as *const _ as *mut _, 0) {
                Ok(len) => len as usize,
                Err(e) => {
                    log::error!("Failed to receive message: {}", e);
                    continue;
                }
            };
            
            // Extract response data from buffer
            let response_data = unsafe {
                std::slice::from_raw_parts(
                    (buffer as *const u8).add(recv_args.bpage_offsets[0] as usize),
                    length,
                )
            };
            
            // Deserialize response
            let response = match RpcResponse::deserialize(response_data) {
                Ok(resp) => resp,
                Err(e) => {
                    log::error!("Failed to deserialize response: {}", e);
                    continue;
                }
            };
            
            // Find and notify pending request
            let sender = {
                let mut pending = pending_requests.lock().unwrap();
                pending.remove(&response.request_id)
            };
            
            if let Some(sender) = sender {
                if sender.send(response).is_err() {
                    log::warn!("Failed to send response to waiting caller");
                }
            } else {
                log::warn!("Received response for unknown request ID: {}", response.request_id);
            }
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // Clean up resources
        if !self.buffer.is_null() {
            let _ = bindings::deallocate_buffer(self.buffer, self.buffer_size);
        }
        
        if self.socket_fd >= 0 {
            let _ = bindings::close_socket(self.socket_fd);
        }
        
        log::debug!("Client dropped and resources cleaned up");
    }
}

// Safety: Client can be sent between threads as long as it's not used concurrently
unsafe impl Send for Client {}
// Safety: Client can be shared between threads as long as access is synchronized
unsafe impl Sync for Client {}

/// Convert SocketAddr to sockaddr_in
fn socket_addr_to_sockaddr_in(addr: &SocketAddr) -> sockaddr_in {
    match addr {
        SocketAddr::V4(v4) => {
            let mut sockaddr: sockaddr_in = unsafe { std::mem::zeroed() };
            sockaddr.sin_family = AF_INET as u16;
            sockaddr.sin_port = v4.port().to_be();
            sockaddr.sin_addr.s_addr = u32::from(*v4.ip()).to_be();
            sockaddr
        }
        SocketAddr::V6(_) => {
            // For now, we only support IPv4
            panic!("IPv6 not supported yet");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::RpcRequest;

    #[test]
    fn test_socket_addr_conversion() {
        use std::net::{IpAddr, Ipv4Addr};
        let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 8080);
        let sockaddr = socket_addr_to_sockaddr_in(&addr);
        
        assert_eq!(sockaddr.sin_family, AF_INET as u16);
        assert_eq!(sockaddr.sin_port, 8080u16.to_be());
    }

    #[tokio::test]
    async fn test_request_validation() {
        // This test doesn't actually connect, just tests validation
        let request = RpcRequest::new("test_method", b"test_payload");
        assert!(request.validate().is_ok());
        
        let empty_method = RpcRequest::with_id(1, "", b"payload");
        assert!(empty_method.validate().is_err());
    }
}