//! In-memory representation of the homelab topology.

use homelab_common::HealthStatus;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub name: String,
    pub address: String,
    pub status: HealthStatus,
}

impl Node {
    pub fn new(name: impl Into<String>, address: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            address: address.into(),
            status: HealthStatus::Healthy,
        }
    }
}
