fn main() {
    let service = homelab_common::ServiceInfo::new("homelab-server", env!("CARGO_PKG_VERSION"));
    println!("{} {} is ready", service.name, service.version);
}
