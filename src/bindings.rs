//! Raw C bindings for HomaModule
//!
//! This module contains the raw, unsafe bindings to the HomaModule C API.
//! These bindings are generated automatically by bindgen from the C headers.
//!
//! Most users should use the safe wrappers in other modules instead of
//! calling these functions directly.

#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]

// Include the generated bindings
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

use libc::{c_int, c_void, size_t, sockaddr, socklen_t};
use std::mem;

// Define constants that might be missing from generated bindings
#[allow(dead_code)]
pub const HOMA_MAX_BPAGES: u32 = 16; // From homa.h: ((HOMA_MAX_MESSAGE_LENGTH + HOMA_BPAGE_SIZE - 1) >> HOMA_BPAGE_SHIFT)

/// Safe wrapper for creating a Homa socket
pub fn create_homa_socket() -> Result<c_int, crate::Error> {
    let fd = unsafe {
        libc::socket(
            libc::AF_INET,
            libc::SOCK_DGRAM,
            IPPROTO_HOMA as c_int,
        )
    };
    
    if fd < 0 {
        Err(crate::Error::SocketCreation(std::io::Error::last_os_error()))
    } else {
        Ok(fd)
    }
}

/// Safe wrapper for binding a Homa socket
pub fn bind_homa_socket(fd: c_int, addr: &sockaddr, addr_len: socklen_t) -> Result<(), crate::Error> {
    let result = unsafe {
        libc::bind(fd, addr, addr_len)
    };
    
    if result < 0 {
        Err(crate::Error::SocketBind(std::io::Error::last_os_error()))
    } else {
        Ok(())
    }
}

/// Safe wrapper for setting up receive buffer
pub fn setup_receive_buffer(fd: c_int, buffer: *mut c_void, size: size_t) -> Result<(), crate::Error> {
    let args = homa_rcvbuf_args {
        start: buffer as u64,
        length: size,
    };
    
    let result = unsafe {
        libc::setsockopt(
            fd,
            IPPROTO_HOMA as c_int,
            SO_HOMA_RCVBUF as c_int,
            &args as *const _ as *const c_void,
            mem::size_of::<homa_rcvbuf_args>() as socklen_t,
        )
    };
    
    if result < 0 {
        Err(crate::Error::BufferSetup(std::io::Error::last_os_error()))
    } else {
        Ok(())
    }
}

/// Safe wrapper for closing a socket
pub fn close_socket(fd: c_int) -> Result<(), crate::Error> {
    let result = unsafe {
        libc::close(fd)
    };
    
    if result < 0 {
        Err(crate::Error::SocketClose(std::io::Error::last_os_error()))
    } else {
        Ok(())
    }
}

/// Safe wrapper for sendmsg
pub fn send_message(
    fd: c_int,
    msg: *const libc::msghdr,
    flags: c_int,
) -> Result<isize, crate::Error> {
    let result = unsafe {
        libc::sendmsg(fd, msg, flags)
    };
    
    if result < 0 {
        Err(crate::Error::SendMessage(std::io::Error::last_os_error()))
    } else {
        Ok(result)
    }
}

/// Safe wrapper for recvmsg
pub fn receive_message(
    fd: c_int,
    msg: *mut libc::msghdr,
    flags: c_int,
) -> Result<isize, crate::Error> {
    let result = unsafe {
        libc::recvmsg(fd, msg, flags)
    };
    
    if result < 0 {
        Err(crate::Error::ReceiveMessage(std::io::Error::last_os_error()))
    } else {
        Ok(result)
    }
}

/// Safe wrapper for mmap
pub fn allocate_buffer(size: size_t) -> Result<*mut c_void, crate::Error> {
    let ptr = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            size,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
            -1,
            0,
        )
    };
    
    if ptr == libc::MAP_FAILED {
        Err(crate::Error::BufferAllocation(
            "Failed to allocate buffer with mmap".to_string()
        ))
    } else {
        Ok(ptr)
    }
}

/// Safe wrapper for munmap
pub fn deallocate_buffer(ptr: *mut c_void, size: size_t) -> Result<(), crate::Error> {
    let result = unsafe {
        libc::munmap(ptr, size)
    };
    
    if result < 0 {
        Err(crate::Error::BufferAllocation(
            "Failed to deallocate buffer with munmap".to_string()
        ))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constants() {
        // Verify that important constants are defined
        assert!(IPPROTO_HOMA > 0);
        assert!(SO_HOMA_RCVBUF > 0);
        assert!(HOMA_MAX_MESSAGE_LENGTH > 0);
    }

    #[test]
    fn test_buffer_allocation() {
        let size = 4096;
        let buffer = allocate_buffer(size);
        assert!(buffer.is_ok());
        
        if let Ok(ptr) = buffer {
            let result = deallocate_buffer(ptr, size);
            assert!(result.is_ok());
        }
    }
}