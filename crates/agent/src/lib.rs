//! Agent-side orchestration entry points.

use homelab_common::ServiceInfo;

pub fn service_info() -> ServiceInfo {
    ServiceInfo::new("homelab-agent", env!("CARGO_PKG_VERSION"))
}
