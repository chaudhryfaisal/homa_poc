//! FFI bindings for Homa C++ library

use crate::error::{HomaError, Result};
use std::ffi::{CStr, CString};
use std::fmt;
use std::net::Ipv4Addr;
use std::str::FromStr;

// Include the generated bindings
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

/// Rust wrapper for HomaIpAddress
#[derive(Debug, Clone, Copy)]
pub struct IpAddress {
    pub(crate) inner: HomaIpAddress,
}

impl IpAddress {
    /// Create a new IP address from a u32 in host byte order
    pub fn new(addr: u32) -> Self {
        Self {
            inner: HomaIpAddress { addr },
        }
    }

    /// Create an IP address from a string representation
    pub fn from_str(addr_str: &str) -> Result<Self> {
        let c_str = CString::new(addr_str)?;
        let addr = unsafe { homa_ip_address_from_string(c_str.as_ptr()) };
        if addr.addr == 0 && addr_str != "0.0.0.0" {
            return Err(HomaError::InvalidIpAddress(addr_str.to_string()));
        }
        Ok(Self { inner: addr })
    }

    /// Convert to string representation
    pub fn to_string(&self) -> Result<String> {
        let c_str_ptr = unsafe { homa_ip_address_to_string(self.inner) };
        if c_str_ptr.is_null() {
            return Err(HomaError::Ffi("Failed to convert IP address to string".to_string()));
        }
        let c_str = unsafe { CStr::from_ptr(c_str_ptr) };
        Ok(c_str.to_str()?.to_string())
    }

    /// Get the raw address value
    pub fn addr(&self) -> u32 {
        self.inner.addr
    }

    /// Create localhost address (127.0.0.1)
    pub fn localhost() -> Self {
        Self::from_str("127.0.0.1").unwrap()
    }

    /// Create any address (0.0.0.0)
    pub fn any() -> Self {
        Self::new(0)
    }
}

impl From<Ipv4Addr> for IpAddress {
    fn from(addr: Ipv4Addr) -> Self {
        Self::new(u32::from(addr))
    }
}

impl From<IpAddress> for Ipv4Addr {
    fn from(addr: IpAddress) -> Self {
        Ipv4Addr::from(addr.addr())
    }
}

impl PartialEq for IpAddress {
    fn eq(&self, other: &Self) -> bool {
        self.inner.addr == other.inner.addr
    }
}

impl Eq for IpAddress {}

impl std::hash::Hash for IpAddress {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.inner.addr.hash(state);
    }
}

impl FromStr for IpAddress {
    type Err = HomaError;

    fn from_str(s: &str) -> Result<Self> {
        Self::from_str(s)
    }
}

impl fmt::Display for IpAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.to_string() {
            Ok(s) => write!(f, "{}", s),
            Err(_) => write!(f, "invalid"),
        }
    }
}

/// Rust wrapper for HomaSocketAddress
#[derive(Debug, Clone, Copy)]
pub struct SocketAddress {
    pub(crate) inner: HomaSocketAddress,
}

impl SocketAddress {
    /// Create a new socket address
    pub fn new(ip: IpAddress, port: u16) -> Self {
        Self {
            inner: HomaSocketAddress {
                ip: ip.inner,
                port,
            },
        }
    }

    /// Get the IP address
    pub fn ip(&self) -> IpAddress {
        IpAddress {
            inner: self.inner.ip,
        }
    }

    /// Get the port
    pub fn port(&self) -> u16 {
        self.inner.port
    }

    /// Create from string in format "ip:port"
    pub fn from_str(addr_str: &str) -> Result<Self> {
        let parts: Vec<&str> = addr_str.split(':').collect();
        if parts.len() != 2 {
            return Err(HomaError::InvalidSocketAddress(format!(
                "Invalid format, expected 'ip:port', got '{}'",
                addr_str
            )));
        }

        let ip = IpAddress::from_str(parts[0])?;
        let port = parts[1].parse::<u16>().map_err(|_| {
            HomaError::InvalidSocketAddress(format!("Invalid port: {}", parts[1]))
        })?;

        Ok(Self::new(ip, port))
    }
}

impl fmt::Display for SocketAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.ip(), self.port())
    }
}

impl PartialEq for SocketAddress {
    fn eq(&self, other: &Self) -> bool {
        self.inner.ip.addr == other.inner.ip.addr && self.inner.port == other.inner.port
    }
}

impl Eq for SocketAddress {}

impl std::hash::Hash for SocketAddress {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.inner.ip.addr.hash(state);
        self.inner.port.hash(state);
    }
}

impl FromStr for SocketAddress {
    type Err = HomaError;

    fn from_str(s: &str) -> Result<Self> {
        Self::from_str(s)
    }
}

/// Rust wrapper for HomaMessageStatus
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageStatus {
    NotStarted,
    InProgress,
    Canceled,
    Sent,
    Completed,
    Failed,
}

impl From<HomaMessageStatus> for MessageStatus {
    fn from(status: HomaMessageStatus) -> Self {
        match status {
            0 => MessageStatus::NotStarted,  // HOMA_STATUS_NOT_STARTED
            1 => MessageStatus::InProgress,  // HOMA_STATUS_IN_PROGRESS
            2 => MessageStatus::Canceled,    // HOMA_STATUS_CANCELED
            3 => MessageStatus::Sent,        // HOMA_STATUS_SENT
            4 => MessageStatus::Completed,   // HOMA_STATUS_COMPLETED
            5 => MessageStatus::Failed,      // HOMA_STATUS_FAILED
            _ => MessageStatus::Failed,
        }
    }
}

impl fmt::Display for MessageStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MessageStatus::NotStarted => write!(f, "NotStarted"),
            MessageStatus::InProgress => write!(f, "InProgress"),
            MessageStatus::Canceled => write!(f, "Canceled"),
            MessageStatus::Sent => write!(f, "Sent"),
            MessageStatus::Completed => write!(f, "Completed"),
            MessageStatus::Failed => write!(f, "Failed"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ip_address_creation() {
        let addr = IpAddress::new(0x7f000001); // 127.0.0.1 in host byte order
        assert_eq!(addr.addr(), 0x7f000001);
    }

    #[test]
    fn test_ip_address_from_string() {
        let addr = IpAddress::from_str("127.0.0.1").unwrap();
        assert_eq!(addr.addr(), 0x7f000001);
    }

    #[test]
    fn test_socket_address_creation() {
        let ip = IpAddress::localhost();
        let addr = SocketAddress::new(ip, 8080);
        assert_eq!(addr.ip(), ip);
        assert_eq!(addr.port(), 8080);
    }

    #[test]
    fn test_socket_address_from_string() {
        let addr = SocketAddress::from_str("127.0.0.1:8080").unwrap();
        assert_eq!(addr.ip().addr(), 0x7f000001);
        assert_eq!(addr.port(), 8080);
    }

    #[test]
    fn test_message_status_conversion() {
        let status = MessageStatus::from(4); // HOMA_STATUS_COMPLETED
        assert_eq!(status, MessageStatus::Completed);
    }
}