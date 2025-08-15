//! Homa RPC server implementation

use crate::{bindings, protocol::{RpcRequest, RpcResponse}, Error, Result};
use libc::{c_int, c_void, sockaddr_in, AF_INET};
use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{Arc, RwLock},
};
use tokio::sync::mpsc;

/// Default buffer size for receive operations
const DEFAULT_BUFFER_SIZE: usize = 1024 * 1024; // 1MB

/// Maximum number of concurrent requests
const DEFAULT_MAX_CONCURRENT_REQUESTS: usize = 1000;

/// RPC method handler function type
pub type MethodHandler = Arc<dyn Fn(&[u8]) -> Result<Vec<u8>> + Send + Sync>;

/// Homa RPC server
pub struct Server {
    /// Socket file descriptor
    socket_fd: c_int,
    /// Receive buffer
    buffer: *mut c_void,
    /// Buffer size
    buffer_size: usize,
    /// Registered method handlers
    methods: Arc<RwLock<HashMap<String, MethodHandler>>>,
    /// Server address
    bind_addr: SocketAddr,
    /// Maximum concurrent requests
    max_concurrent_requests: usize,
}

impl Server {
    /// Create a new server bound to the specified address
    pub async fn bind<A: Into<SocketAddr>>(addr: A) -> Result<Self> {
        let bind_addr = addr.into();
        
        // Create Homa socket
        let socket_fd = bindings::create_homa_socket()?;
        
        // Bind to address
        let sockaddr = socket_addr_to_sockaddr_in(&bind_addr);
        bindings::bind_homa_socket(
            socket_fd,
            unsafe { &*(&sockaddr as *const sockaddr_in as *const libc::sockaddr) },
            std::mem::size_of::<sockaddr_in>() as u32,
        )?;
        
        // Allocate receive buffer
        let buffer_size = DEFAULT_BUFFER_SIZE;
        let buffer = bindings::allocate_buffer(buffer_size)?;
        
        // Setup receive buffer
        bindings::setup_receive_buffer(socket_fd, buffer, buffer_size)?;
        
        log::info!("Homa server bound to {}", bind_addr);
        
        Ok(Server {
            socket_fd,
            buffer,
            buffer_size,
            methods: Arc::new(RwLock::new(HashMap::new())),
            bind_addr,
            max_concurrent_requests: DEFAULT_MAX_CONCURRENT_REQUESTS,
        })
    }

    /// Register a method handler
    pub fn register_method<F>(&self, method: &str, handler: F)
    where
        F: Fn(&[u8]) -> Result<Vec<u8>> + Send + Sync + 'static,
    {
        let mut methods = self.methods.write().unwrap();
        methods.insert(method.to_string(), Arc::new(handler));
        log::info!("Registered method: {}", method);
    }

    /// Register an async method handler
    pub fn register_async_method<F, Fut>(&self, method: &str, handler: F)
    where
        F: Fn(Vec<u8>) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<Vec<u8>>> + Send + 'static,
    {
        let handler = Arc::new(move |payload: &[u8]| -> Result<Vec<u8>> {
            // For now, we'll use a simple blocking approach
            // In a real implementation, you'd want to use async properly
            let payload = payload.to_vec();
            let future = handler(payload);
            
            // This is a simplified approach - in practice you'd want to use
            // a proper async runtime integration
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(future)
            })
        });
        
        let mut methods = self.methods.write().unwrap();
        methods.insert(method.to_string(), handler);
        log::info!("Registered async method: {}", method);
    }

    /// Start serving requests
    pub async fn serve(&self) -> Result<()> {
        log::info!("Starting Homa RPC server on {}", self.bind_addr);
        
        let socket_fd = self.socket_fd;
        let buffer = self.buffer;
        let buffer_size = self.buffer_size;
        let methods = Arc::clone(&self.methods);
        
        // Create channel for request processing
        let (tx, mut rx) = mpsc::channel::<(RpcRequest, sockaddr_in)>(self.max_concurrent_requests);
        
        // Spawn request processor
        let methods_clone = Arc::clone(&methods);
        let socket_fd_clone = socket_fd;
        tokio::spawn(async move {
            while let Some((request, client_addr)) = rx.recv().await {
                let methods = Arc::clone(&methods_clone);
                let socket_fd = socket_fd_clone;
                
                tokio::task::spawn_blocking(move || {
                    Self::handle_request(socket_fd, request, client_addr, methods)
                });
            }
        });
        
        // Main receive loop
        let buffer_ptr = buffer as usize; // Convert to usize for Send
        tokio::task::spawn_blocking(move || {
            let buffer = buffer_ptr as *mut c_void; // Convert back to pointer
            Self::receive_loop(socket_fd, buffer, buffer_size, tx)
        })
        .await
        .map_err(|e| Error::async_error(format!("Server task failed: {}", e)))?
    }

    /// Main receive loop (runs in blocking task)
    fn receive_loop(
        socket_fd: c_int,
        buffer: *mut c_void,
        _buffer_size: usize,
        request_sender: mpsc::Sender<(RpcRequest, sockaddr_in)>,
    ) -> Result<()> {
        let mut recv_args = bindings::homa_recvmsg_args {
            id: 0, // Receive any message
            completion_cookie: 0,
            num_bpages: 0,
            reserved: 0,
            bpage_offsets: [0; 16], // Use fixed size instead of HOMA_MAX_BPAGES
        };
        
        let mut client_addr: sockaddr_in = unsafe { std::mem::zeroed() };
        
        loop {
            let msghdr = libc::msghdr {
                msg_name: &mut client_addr as *mut _ as *mut c_void,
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
            
            // Extract request data from buffer
            let request_data = unsafe {
                std::slice::from_raw_parts(
                    (buffer as *const u8).add(recv_args.bpage_offsets[0] as usize),
                    length,
                )
            };
            
            // Deserialize request
            let request = match RpcRequest::deserialize(request_data) {
                Ok(req) => req,
                Err(e) => {
                    log::error!("Failed to deserialize request: {}", e);
                    continue;
                }
            };
            
            // Send to request processor
            if let Err(e) = request_sender.try_send((request, client_addr)) {
                log::error!("Failed to queue request for processing: {}", e);
            }
        }
    }

    /// Handle a single request
    fn handle_request(
        socket_fd: c_int,
        request: RpcRequest,
        client_addr: sockaddr_in,
        methods: Arc<RwLock<HashMap<String, MethodHandler>>>,
    ) {
        let response = {
            let methods = methods.read().unwrap();
            
            match methods.get(&request.method) {
                Some(handler) => {
                    match handler(&request.payload) {
                        Ok(result) => RpcResponse::success(request.id, &result),
                        Err(e) => RpcResponse::internal_error(request.id, e.to_string()),
                    }
                }
                None => RpcResponse::method_not_found(request.id, &request.method),
            }
        };
        
        // Send response
        if let Err(e) = Self::send_response(socket_fd, &response, &client_addr) {
            log::error!("Failed to send response: {}", e);
        }
    }

    /// Send a response back to the client
    fn send_response(
        socket_fd: c_int,
        response: &RpcResponse,
        client_addr: &sockaddr_in,
    ) -> Result<()> {
        let data = response.serialize()?;
        
        // Prepare message headers
        let mut send_args = bindings::homa_sendmsg_args {
            id: response.request_id, // Reply to specific request
            completion_cookie: 0,
            flags: 0,
            reserved: 0,
        };
        
        let iovec = libc::iovec {
            iov_base: data.as_ptr() as *mut c_void,
            iov_len: data.len(),
        };
        
        let msghdr = libc::msghdr {
            msg_name: client_addr as *const _ as *mut c_void,
            msg_namelen: std::mem::size_of::<sockaddr_in>() as u32,
            msg_iov: &iovec as *const _ as *mut libc::iovec,
            msg_iovlen: 1,
            msg_control: &mut send_args as *mut _ as *mut c_void,
            msg_controllen: std::mem::size_of::<bindings::homa_sendmsg_args>(),
            msg_flags: 0,
        };
        
        bindings::send_message(socket_fd, &msghdr, 0)?;
        
        log::debug!("Sent response for request {}", response.request_id);
        Ok(())
    }

    /// Get the server's bind address
    pub fn bind_addr(&self) -> SocketAddr {
        self.bind_addr
    }

    /// Set maximum concurrent requests
    pub fn set_max_concurrent_requests(&mut self, max: usize) {
        self.max_concurrent_requests = max;
    }

    /// Get current method count
    pub fn method_count(&self) -> usize {
        self.methods.read().unwrap().len()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // Clean up resources
        if !self.buffer.is_null() {
            let _ = bindings::deallocate_buffer(self.buffer, self.buffer_size);
        }
        
        if self.socket_fd >= 0 {
            let _ = bindings::close_socket(self.socket_fd);
        }
        
        log::debug!("Server dropped and resources cleaned up");
    }
}

// Safety: Server can be sent between threads as long as it's not used concurrently
unsafe impl Send for Server {}
// Safety: Server can be shared between threads as long as access is synchronized
unsafe impl Sync for Server {}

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

    #[test]
    fn test_method_registration() {
        let server = Server {
            socket_fd: -1,
            buffer: std::ptr::null_mut(),
            buffer_size: 0,
            methods: Arc::new(RwLock::new(HashMap::new())),
            bind_addr: SocketAddr::new(
                std::net::IpAddr::V4(std::net::Ipv4Addr::new(127, 0, 0, 1)),
                8080
            ),
            max_concurrent_requests: 100,
        };
        
        server.register_method("echo", |payload| {
            Ok(payload.to_vec())
        });
        
        assert_eq!(server.method_count(), 1);
    }

    #[test]
    fn test_socket_addr_conversion() {
        use std::net::{IpAddr, Ipv4Addr};
        let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 8080);
        let sockaddr = socket_addr_to_sockaddr_in(&addr);
        
        assert_eq!(sockaddr.sin_family, AF_INET as u16);
        assert_eq!(sockaddr.sin_port, 8080u16.to_be());
    }
}