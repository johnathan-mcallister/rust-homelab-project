fn main() {
    let service = homelab_agent::service_info();
    println!("{} {}", service.name, service.version);
}
