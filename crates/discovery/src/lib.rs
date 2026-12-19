//! Network discovery primitives.

use homelab_protocols::Protocol;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub host: String,
    pub protocol: Protocol,
    pub port: u16,
}

impl Endpoint {
    pub fn new(host: impl Into<String>, protocol: Protocol) -> Self {
        Self {
            host: host.into(),
            port: protocol.default_port(),
            protocol,
        }
    }
}
