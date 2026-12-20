# Rust Homelab — Master Engineering Guide

**Planning baseline:** December 19, 2026 · Revision 0.1  
**Owner:** Johnathan McAllister  
**Time commitment:** 5–10 hours/week; approximately 8 hours/week as a planning target.  
**Program:** Ongoing homelab; first 48 teaching weeks plus four weeks of contingency.

## 1. Charter

Build an original, public, open-source network intelligence platform that automatically discovers authorized networks, models their topology, and exposes reliable inventory and telemetry through a web interface and documented API. The homelab is its development environment, test network, CI/CD target, and first monitored customer.

The goal is not to replicate a proprietary interface. Study existing network-management products as references and design an original interface and implementation.

### Outcomes

- Prepare for CCNA by configuring, inspecting, troubleshooting and implementing networking fundamentals, rather than memorizing protocols alone.
- Progress from intermediate software engineering skills to idiomatic, production-quality Rust and distributed application design.
- Operate a converged virtualization cluster with a cloud-native application layer and an experimental hyperconverged storage path.
- Deploy Plex as a real consumer workload, and Prowler as a scoped compliance workload.
- Run local AI inference and read-only advisory agents to explain monitoring signals and produce evidence-backed recommendations.
- Publish reproducible software, tests, architectural decisions, installation instructions, and a demonstration environment.
- Support external organizations eventually, but do not enroll any real organization until explicit authorization, security review, privacy controls, and operational requirements are satisfied.

### Program rules

1. Existing hardware first; upgrades must solve a measured bottleneck.
2. Keep household networking independent of intentionally disruptive exercises.
3. Learn in vertical slices: configure a network behavior, observe it, implement a feature, test it, deploy it, document it.
4. Prefer simple, verifiable implementations; introduce additional distributed components only when their purpose is clear.
5. Treat backup/restore and authorization as fundamental requirements even though advanced security study comes later.
6. Do not publish real network captures, identifiers, credentials, configuration dumps, client names, IP inventories, or work-owned source code. Use synthetic fixtures.
7. A phase is finished when its acceptance tests pass, not merely when its calendar allocation ends.

## 2. Hardware baseline

| Asset | Known specification | Proposed responsibility | Validation needed |
|---|---|---|---|
| opti-01, opti-02, opti-03 | Dell OptiPlex 5070; 9th-gen Core i7 | Three independent Proxmox failure domains; K3s VMs; experiment with workload migration and distributed storage | Exact CPU, form factor, RAM slots/type, installed RAM, disk endurance/capacity, NIC speed, firmware |
| storage-01 | Dell PowerEdge T430; dual Xeon | File/media storage and separately scheduled backups, if suitable | CPU models; supported RDIMMs installed; disks/controller/HBA; current data; power draw |
| lab-01 | Supermicro 4U; unknown CPU | Cold spare, isolated routing/security labs, or independent backup target if viable | Motherboard, CPU, RAM type, drive bays, controller, NIC, power |
| ai-01 | Windows 11 Pro; Intel processor exact model unverified; 192 GB RAM; RTX 4070 Ti Super 16 GB VRAM | Rust and TypeScript IDE, WSL2, virtual network simulation, optional local inference; retained Windows host | GPU driver, WSL availability, disk free space, host sleep and network configuration |
| edge-01 | Firewalla Gold Pro | Main firewall, Internet edge, lab VLAN gateways and policies | Current settings, physical ports, available isolated LAN port, backup plan |
| sw-lab-01 | Cisco SG300-52 | Dedicated lab switching; managed port/VLAN and topology experiments | Firmware, config mode, console access, port state and supported management features |
| Access switches / Eero | Models not specified | Secondary lab switches; household wireless | VLAN and LLDP capabilities; keep Wi-Fi on its existing household segment |

### Spare memory reconciliation

| Brand | Modules | Capacity |
|---|---:|---:|
| Crucial | 2 × 8 GB | 16 GB |
| Kingston | 2 × 8 GB, 4 × 16 GB | 80 GB |
| SK Hynix | 2 × 16 GB | 32 GB |
| Samsung | 4 × 8 GB | 32 GB |
| Nemix | 2 × 8 GB | 16 GB |
| **Total** | **16** | **176 GB** |

The Windows workstation's installed 192 GB is separate. Combined listed capacity is 368 GB, not verified deployable capacity.

Default allocation **only if all six 16 GB modules are compatible desktop UDIMMs**: 2 × Kingston 16 GB in opti-01; 2 × Kingston 16 GB in opti-02; 2 × SK Hynix 16 GB in opti-03. This gives the cluster 96 GB and leaves 80 GB in 8 GB modules. Verify each pair's part numbers, form factor, rank, speed, voltage, and Dell-supported slot order. Different brands do not automatically mean incompatibility, but stability matters more than capacity. Dell lists up to 64 GB for Tower/SFF with four UDIMM slots and 32 GB for the Micro with two SO-DIMM slots. [Dell 5070 memory specifications][dell5070].

If the OptiPlex units are Micros or the modules do not match, use their existing compatible RAM; do not purchase anything until the starting capacity is measured. The T430's published specification lists DDR4 **registered DIMMs**; ordinary desktop non-ECC UDIMMs are not a substitute. Use only configurations supported by the exact server manual and the Supermicro motherboard manual. [T430 owner's manual][t430].

### Phase-zero inventory procedure

Record model and CPU, serial/service tag privately, part numbers for each module, working RAM and DIMM layout, disks and SMART results, NICs, firmware versions, IPMI/iDRAC capabilities, available cables, power supply and measured idle watts.

Boot a Linux live environment before installing a hypervisor; these examples are read-only inventory commands. Run elevated commands on your own hardware. Record only sanitized outputs in the public repository.

```bash
lscpu
sudo dmidecode -t system -t baseboard -t memory
lsblk -o NAME,SIZE,TYPE,MODEL,TRAN
lspci -nn
ip -br link
sudo ethtool <interface>
sudo smartctl -a /dev/<verified-device>
```

Run a bootable memory diagnostic across each final RAM configuration; run a drive-health check and verify no valuable existing data remains before any disk is erased. Do not assume a passing SMART status guarantees a healthy drive. Inspect the T430 controller: use a supported HBA/passthrough path for ZFS if available; if hardware RAID is used, choose a compatible filesystem and monitor the RAID controller rather than blindly layering ZFS on top.

**Immediate hardware gate:** at least one stable OptiPlex with a usable SSD and networking; compatible RAM; console access; a backup destination for important data. If no spare storage exists, develop in existing WSL/VMs while sourcing or repurposing drives.

## 3. Target physical architecture

```mermaid
flowchart TD
    WAN[Internet] --> FW[Firewalla Gold Pro]
    FW --> HOME[Existing household network / Eero APs]
    FW -->|Dedicated lab link / tagged lab VLANs| SW[Cisco SG300-52]
    ADMIN[Windows 11 admin and dev workstation] -->|Authorized lab access| FW
    SW --> O1[OptiPlex 01 / Proxmox]
    SW --> O2[OptiPlex 02 / Proxmox]
    SW --> O3[OptiPlex 03 / Proxmox]
    SW --> ST[Dell T430 / storage and media]
    SW --> EXP[Supermicro / isolated experiments]
    SW --> LS[Secondary managed lab switch]
    subgraph APP[Cloud-native services]
      K1[K3s VM 01] --- K2[K3s VM 02] --- K3[K3s VM 03]
      APP1[Rust API and web UI]
      DB[PostgreSQL]
      OBS[Prometheus / Grafana / logs]
      K1 --> APP1
      APP1 --> DB
      K2 --> OBS
    end
    O1 --> K1
    O2 --> K2
    O3 --> K3
    ADMIN --> GPU[Local model inference]
    APP1 -. Read-only advisory tools .-> GPU
    ST -->|NFS/media as appropriate| K3
```

Physical and logical links are illustrative, not prescribed port numbers. Keep your existing household path unchanged and connect the lab to an isolated Firewalla segment. Use Firewalla as the gateway and sole DHCP server for each regular lab VLAN unless a separate, isolated routing exercise intentionally changes this.

Cisco retired the 300 Series in 2023. The SG300 is good for physical lab work but is not a current Catalyst IOS/IOS XE device; its syntax and features differ. Place it behind the firewall, restrict its management to a dedicated admin segment, and do not expose its UI to the Internet or rely on it for protecting household access. Use Cisco Packet Tracer (per its license) or a properly licensed virtual IOS environment for exam syntax, OSPF, PVST+, AAA and WLC features unavailable on the SG300.

### Example VLAN and addressing plan

These are illustrative private addresses; first compare against Firewalla, VPN, WSL, VM and prospective client ranges. Choose unused ranges and record the actual configuration. Reserve a static portion outside DHCP pools.

| VLAN | Name | Subnet | Gateway | Purpose |
|---:|---|---|---|---|
| 10 | LAB-MGMT | 10.77.10.0/24 | .1 | Switch, hypervisors, management clients and management APIs |
| 20 | LAB-SERVICES | 10.77.20.0/24 | .1 | K3s VMs, app ingress, observability |
| 30 | LAB-STORAGE | 10.77.30.0/24 | .1 if required | Storage, backup endpoints; no default egress by default |
| 40 | LAB-DISCOVERY | 10.77.40.0/24 | .1 | Authorized test endpoints and collector |
| 50 | LAB-TEST | 10.77.50.0/24 | .1 | Disposable client and fault-injection exercises |
| 60 | LAB-MEDIA | 10.77.60.0/24 | .1 | Plex endpoint; tightly scoped household access |
| 90 | LAB-ISOLATED | 10.77.90.0/24 | None initially | Separate exercises without production connectivity |

Start with VLAN 10 plus 40 and 50; add the others when a service needs them. A VLAN is a logical broadcast domain, not a firewall on its own. Restrict inter-VLAN flows on Firewalla. A single 1GbE trunk still shares physical bandwidth despite multiple VLANs. For isolated L3 exercises use virtual routers (e.g. FRRouting) and dedicated virtual segments; avoid adding a second default gateway to regular lab workloads.

### Initial policy matrix

| Source → destination | Intent |
|---|---|
| Admin workstation → lab management | Only approved management protocols and source identity/IP |
| Collector → defined discovery VLANs | Explicit CIDR allowlist; approved ICMP/DNS/SNMP/read-only SSH as needed; no external discovery |
| Service workloads → database/storage | Only service-specific ports, with authentication |
| Lab service → model endpoint | Only authenticated inference/tool gateway; restrict host firewall |
| Household → media | Allow Plex access as needed; deny other lab management |
| Lab → household | Deny by default |
| Lab isolated → household, management, WAN | Deny; temporary exceptions must be deliberate |
| Internet → lab management, API, database | Deny initially; remote admin via authorized VPN, not direct port forwarding |
| Lab → Internet | Updates/DNS/NTP and required application paths; review per workload |

On Firewalla inspect IPv4 and IPv6 behavior; test both if enabled. Avoid permanent broad allow rules. Use the Cisco console or a known-safe management port during switching changes. Save and export switch configuration before changes and confirm persistence after reboot. Maintain a physical port map (port, mode, untagged/PVID, allowed VLANs, plugged device, notes).

## 4. Converged and cloud-native design

### Decision: Proxmox VE + K3s, with progressive storage

The three desktops consolidate virtual computing on common hardware and become a clustered management/failure-domain layer. This is converged infrastructure at first, not full hyperconvergence. Introduce storage replication experimentally before deciding whether to rely on it.

| Stage | Storage design | Learning / decision |
|---|---|---|
| A | Local SSD-backed Proxmox VM disks and separate backups | Simplest zero-cost baseline; understand quorum without confusing it with storage availability |
| B | T430 NFS share for media and selected shared files/PVs (if supported) | Shared storage and live migration prerequisites; central NAS is a single failure domain |
| C | Optional Longhorn test volume across the three K3s physical failure domains, backed by separate local virtual disks | Cloud-native replicated block storage; measure rebuild/load on 1GbE and verify application recovery |
| D | Optional dedicated Ceph experiment if three suitable hosts/drives are available, preferably with a dedicated 10GbE storage network | True hyperconverged storage; learn MON/MGR/OSD, replica policy, recovery and capacity |

Do not run Longhorn replication on top of Ceph replication in this baseline. Start C and D with disposable data and no promise of production availability. Ceph documentation recommends dedicated 10Gbps or faster networking, because recovery can interfere with other cluster traffic. [Proxmox guide][pve]. A single switch, central storage server, firewall, and utility power remain shared dependencies. The project is a learning HA environment, not an enterprise SLA.

### Provisional VM allocation at 32 GB/node

| Host | Reserved for host/overhead | Initial K3s VM | Other capacity |
|---|---:|---|---:|
| opti-01 | 6 GB | k3s-01: 4 vCPU, 12 GB, SSD-backed OS disk | ~14 GB nominal |
| opti-02 | 6 GB | k3s-02: 4 vCPU, 12 GB, SSD-backed OS disk | ~14 GB nominal |
| opti-03 | 6 GB | k3s-03: 4 vCPU, 12 GB, SSD-backed OS disk | ~14 GB nominal |

Reserve extra space/RAM if using ZFS or replicated storage. Actual disk size depends on current storage inventory; initially target 40–80 GB per Linux VM when sufficient capacity exists. Add a small Docker dev/test VM and a Linux collector on spare capacity. If memory is constrained, start one VM and add peers later. Install K3s on three Linux VMs, one per physical host, with embedded etcd, fixed registration/API endpoint and the same critical network settings. Three server nodes tolerate loss of one voting member, not two. Initially schedule workloads on all three VMs; watch CPU/memory/disk pressure. [K3s HA guide][k3s].

Use a compatible baseline Linux distribution (e.g., Debian or Ubuntu LTS). Pick supported releases at installation, pin versions, and log changes. Begin with default K3s networking/ingress (Flannel and packaged services); later test Cilium in a separate cluster. Use the load balancer supplied by K3s at first, then evaluate MetalLB in a controlled lab with a reserved IP range and ServiceLB disabled if replacing it. Never change multiple CNI/load-balancing components in one step.

Choose pod/service ranges that do not overlap any current site or VPN; document them distinctly from physical VLAN addresses. Allow only documented cluster traffic between members; use an internal registration endpoint. Add DNS entries for the app and observability instead of exposing NodePorts indiscriminately.

### Service placement at the target

| Service | First deployment | Target / notes |
|---|---|---|
| Rust collector | Linux VM or native binary | Per site; needs access to scoped physical network; container only with explicit privileges when necessary |
| Rust backend / React UI | Local Docker Compose | K3s Deployment and Service, internal HTTPS ingress |
| PostgreSQL | Docker Compose, persistent volume | Dedicated persistent VM or managed-by-you StatefulSet/operator later; SQL backup and restore; start single primary |
| Message broker | None initially | RabbitMQ only when burst ingestion/retry pressure justifies it; existing experience is useful |
| Prometheus/Grafana | Compose or K3s | K3s with retention/resource limits; scrape metrics/exporters; Loki optional for log aggregation |
| Plex | Single Docker Compose workload on a suitable OptiPlex-hosted VM or T430 | Move to K3s only after persistence and device scheduling are understood; keep media on T430 read-only where feasible, config backed up |
| Prowler | Explicit CLI/container scan on lab cluster | Scoped scheduled Kubernetes Job/CronJob later; output reports; avoid broad default credentials |
| Local LLM | Windows / WSL2, using Ollama or llama.cpp | Authenticated private endpoint with CPU/GPU profiling; optional availability, not infrastructure dependency |
| Advisor | Local process then separate K3s service | Read-only tools, auditable recommendations; no shell or mutation authority |
| Backup | External/separate storage | Proxmox Backup Server or equivalent; PostgreSQL logical backups and etcd snapshots; restore verification |

Plex hardware transcoding requires Plex Pass and suitable hardware access; do not plan a purchase. Begin with local direct play or software transcoding. Test Intel iGPU support before considering passthrough; using your gaming GPU for Plex competes with AI/gaming. [Plex hardware acceleration][plex]. If media and backups are on the T430, they share one failure domain; keep essential backups on an independent device if already available. A backup of a VM is not a substitute for tested application consistency.

### Install order

1. Proxmox on one verified OptiPlex; create an isolated Linux VM. Confirm reserved memory/disk, VLAN/trunk behavior, rollback and backups.
2. Add the remaining empty Proxmox nodes with unique names/static addresses and synchronized time. Join the cluster only after handling any existing guest data. Confirm all three votes; no unsafe quorum overrides.
3. Create the three K3s VMs on distinct hosts. Initialize HA embedded etcd per K3s instructions, then deploy a disposable web app and test logs, probes, DNS, networking and etcd backups. If starting from a single-server SQLite lab, follow the supported conversion procedure or recreate the disposable lab.
4. Deploy application containers with persistent data and resource requests/limits. Add GitOps only after manual manifest deployment can be described and debugged.
5. Add monitoring and Plex independently. Establish service health and a failure baseline.
6. Test optional Longhorn or Ceph using disposable volumes. Compare measured throughput, latency, service behavior during recovery, capacity and resource cost.
7. Add Prowler and the advisory agent after read-only authorization and output controls are established.

## 5. Rust application specification

**Working label:** Network Atlas (placeholder; verify naming availability before public release).  
**Product intent:** original open-source, agent-based network discovery, topology, inventory, monitoring and API platform with MSP-ready tenancy boundaries. Not a promise of feature parity with Auvik.

```mermaid
flowchart LR
  subgraph S1[Authorized site A]
    NET1[Network devices] --> A1[Collector]
    A1 --> Q1[Local bounded durable spool]
  end
  subgraph S2[Authorized site B]
    NET2[Network devices] --> A2[Collector]
    A2 --> Q2[Local bounded durable spool]
  end
  Q1 -->|Outbound HTTPS; scoped agent identity| ING[Ingestion API]
  Q2 -->|Outbound HTTPS; scoped agent identity| ING
  ING --> DB[(PostgreSQL)]
  ING --> NORMAL[Normalize / correlate]
  NORMAL --> DB
  DB --> READ[Inventory / Topology API]
  READ --> UI[Original React UI]
  READ --> BI[BI / documentation integrations]
  READ --> TOOL[Read-only advisor tools]
```

### Design principles and non-goals

- Linux-first collector. Do not run collection on the central server merely because a remote agent is offline.
- Users explicitly configure authorized CIDRs, sites, credentials, timeouts and collection rates. Default: no scanning until approved.
- Local discovery must understand the difference between an observed neighbor, a routed target and an inferred relationship. One collector cannot directly see broadcasts/LLDP frames on every remote VLAN. Poll reachable managed switches for neighbor, bridge forwarding and routing tables; deploy additional collectors where authorized and necessary.
- Begin with read-only collection: no configuration push, persistence bypass, credential guessing, general-purpose remote code execution or unrestricted shell.
- Keep a modular monolith server and separate collector. Add workers/broker after measuring ingestion volume, not as an initial dependency.
- Agent communications use outbound HTTPS, authenticated identities, bounded retry/backoff and disk spool. Later evaluate mutual TLS and a broker when needed.
- Never treat IP address alone as globally unique. Overlapping RFC1918 space is normal in different organizations.
- Prefer deterministic topology rules and typed errors. AI should explain existing facts, not invent devices/links.

### Stack and rationale

| Layer | Choice | Why |
|---|---|---|
| CLI / configuration | clap, serde; TOML | Typed user interface, config validation and fixtures |
| Execution | Tokio | Concurrent polling, bounded tasks, deadlines, graceful shutdown |
| Error/logging | thiserror, anyhow at app boundaries, tracing | Clear error propagation; structured events |
| Protocol collection | std::net, platform neighbor API, vetted SNMP/packet libraries | Learn wire layouts and use robust libraries; validate maintenance/license/dependency security |
| Graph | petgraph + relational model | Graph reasoning without premature graph database |
| API | Axum, tower middleware, OpenAPI integration | Modular routing, typed DTOs and documented contracts |
| Persistence | PostgreSQL + SQLx | Relational constraints, transactions, migrations, BI |
| Frontend | React, TypeScript, Cytoscape.js | Build on existing skills; original topology UI |
| API transport | reqwest/rustls or compatible TLS library | Authenticated HTTPS, retry controls; consider mTLS for external collectors |
| Local spool | SQLite or append-only bounded store | Offline reporting, idempotent replay |
| Build | Cargo workspace, Docker/OCI images, GitHub Actions | Separate packages, testable reproducible builds |
| Deployment | Compose, Helm/Kustomize, Argo CD optional | Progress from single-host to GitOps |
| AI integration | Typed read-only REST tools, MCP adapter only after maturity | Keep operational trust boundary separate from language model |

Pin compatible crate versions after checking documentation, use Cargo.lock for executables, and avoid unreviewed unsafe code. Do not implement bespoke crypto or build a full SNMP protocol stack for production. Study sampled packets and build small parsing exercises against fixtures, then adopt maintained libraries where possible.

### Minimum data model

| Entity | Fields / purpose |
|---|---|
| organizations | id, name, lifecycle state |
| sites | id, organization_id, label, timezone or location metadata if needed |
| collectors | id, organization_id, site_id, identity/status, last_seen, version |
| scan_scopes | site, authorized CIDR, enabled, rate/policy limits |
| scan_runs | site, collector, started_at, finished_at, status, error summary |
| observations | observation_id, tenant/site/collector, observed_at, received_at, source, type, schema_version, data, confidence |
| devices | id, organization_id, site_id, type, display name, manufacturer/model if known, first/last seen, confidence |
| device_identifiers | scoped device ID, MAC, serial, hostname/IP, source, timestamps |
| interfaces | device_id, index/name, MAC, link status, speed, VLANs as observed |
| networks | organization/site, subnet, VLAN ID, source |
| links | source/target interface, relationship type, evidence references, confidence, state, observed_at |
| metrics | device/interface, name, timestamp, value/unit or external telemetry reference |

Illustrative record envelope:

```json
{
  "schema_version": 1,
  "observation_id": "synthetic-observation-001",
  "observed_at": "2026-12-19T20:00:00Z",
  "type": "lldp_neighbor",
  "data": {
    "local_chassis": "lab-switch-a",
    "local_port": "gi1",
    "remote_chassis": "lab-switch-b",
    "remote_port": "gi2"
  }
}
```

The server derives the collector, tenant and site from a validated credential; never trust these claims from an unverified body. Use a unique observation key scoped to authenticated collector, database constraints on organization/site references, idempotent upsert in a transaction, and tenant-scoped queries. Track changes to device identity over time; randomized MACs, DHCP reassignment, trunks and router addresses make identity matching uncertain. Merge conservatively and allow unresolved identities.

### API design (proposed)

| Endpoint | Intended role |
|---|---|
| POST /api/v1/agent/heartbeat | Collector liveness and version |
| POST /api/v1/agent/observations/batch | Authorized, validated, idempotent ingestion |
| GET /api/v1/sites | List permitted sites |
| GET /api/v1/sites/{site_id}/devices | Filterable, paginated inventory |
| GET /api/v1/sites/{site_id}/devices/{device_id}/interfaces | Interface data |
| GET /api/v1/sites/{site_id}/topology | Nodes/edges with evidence and age |
| GET /api/v1/sites/{site_id}/changes | Time-bounded historical changes |
| GET /api/v1/sites/{site_id}/exports/inventory | CSV/JSON for BI and docs |
| GET /healthz and /readyz | Process and dependency health without secrets |

Start with GET and one ingestion POST. Version contracts, document filters, timestamps, pagination and stable identifiers. Use opaque enrollment tokens (short-lived, single use); store revocable agent credentials securely; rotate them. Use scoped user/service accounts; OIDC later. Test cross-tenant reads/writes and invalid credentials. Rate-limit batch size and retry attempts. Never expose raw SNMP keys in telemetry. For external deployments model privacy, retention/deletion, storage residency and operational authorization explicitly.

### Topology discovery and accuracy

| Evidence | Strength and caveat |
|---|---|
| Manually declared map | Known test truth; not automatically current |
| LLDP/CDP neighbor table | Direct device/port adjacency if supported; may be unavailable or stale |
| Switch forwarding database (FDB/MAC table) | Where MAC traffic was learned; not necessarily a direct physical attachment |
| ARP/NDP table | IP-to-link-layer address observed on a local segment; caches may be stale |
| Routing table | Layer 3 reachability/next-hop relationship, not physical cable |
| ICMP/TCP reachability | A reachable endpoint at a given time; blocked replies do not prove absence |
| DNS/SNMP metadata | Useful identity clues; use source and evidence timestamps |

Build edges with evidence labels and confidence, show inferred relationships differently from confirmed links, preserve unknowns, deduplicate LLDP links observed from each end, and mark stale topology rather than deleting things after one missed poll. Include a fixed synthetic topology and documented physical ground truth as automated tests. Use graph traversal to explain routes or paths represented in your data, not to claim packet-level path guarantees. Later compare results against LibreNMS/Netdisco on the lab.

## 6. CCNA curriculum mapped to engineering work

Cisco's published CCNA v1.1 test ends February 2, 2027 and v2.0 begins February 3. Since this is a year-long project, **v2.0 is the primary target**; check the exam blueprint again when scheduling. [Cisco certification blueprint][ccna-current], [v2.0 objective document][ccna2].

| CCNA v2.0 domain | Weight | Project implementation | Dedicated supplemental exercise |
|---|---:|---|---|
| Infrastructure and connectivity | 25% | Addressing/VLSM, IPv6, LAN connectivity, cable/duplex, VM/container networks, DHCP and packet inspection | Wi-Fi RF/channel and controller labs, DHCP relay, mixed OS troubleshooting |
| Switching and network access | 25% | Trunks, access ports, SVI, LACP, STP, LLDP/CDP, map verification | IOS syntax, Rapid PVST+, guard behavior; PoE, VoIP/AP and edge-host configurations |
| IP routing | 20% | Static/IPv6/floating routes, route evidence, next-hop logic | Single-area OSPFv2/v3, DR/BDR, router ID, HSRP/VRRP interpretation |
| Network services and security | 20% | DNS, NAT/PAT, ACL policy, SSH, device read-only access, safe file transfer | IOS XE NAT/PAT; RADIUS/TACACS+, VPN concepts, port security, RA guard, DHCP snooping/DAI and storm controls |
| AI, network operations and management | 10% | SNMP, syslog, IaC, configuration management, local read-only AI | Prompt/evidence review, Ansible device workflows, compare device/cloud/controller approaches |

Use the physical SG300 and the actual Firewalla for realistic behavior, but verify Cisco exam-specific commands in Packet Tracer or authorized IOS images. FRRouting and Linux bridges/namespaces are free complements for routing and packet experiments. Do not put unfamiliar routing, redundant links or DHCP configuration on the household network. Missing LLDP/CDP records do not establish that a link or device is absent; record coverage, capability, freshness and collection errors.

## 7. Execution roadmap — 48 teaching weeks + 4 buffer

At eight hours/week, this represents approximately 384 focused hours; five to ten hours/week gives roughly 240–480 hours. Release milestones are flexible, not promises of enterprise completeness. The first year targets a useful alpha/beta and an operational learning lab.

**Weekly cadence at eight hours:** 1.5 h targeted reading; 2.5 h networking/infrastructure; 3 h Rust/application development; 1 h integration, tests, documentation and retrospective. When a milestone is blocked, use simulator/fixture labs and continue the application track. Review objectives monthly.

| Phase | Weeks | Milestone | Networking practice | Development/operations |
|---|---:|---|---|---|
| P0 | 1–2 | Inventory and safe lab | Address plan, physical port map, wired baseline | Workstation, repo, Rust build, verify hardware |
| P1 | 3–6 | Subnet/discovery CLI v0.1 | IPv4/IPv6, Ethernet, ARP/NDP, ICMP, TCP/UDP | Ownership, types, tests, structured CLI |
| P2 | 7–10 | Managed switch collector v0.2 | Trunks, LLDP/CDP, SNMP, interfaces, FDB | Async Rust, adapters, polling and fixtures |
| P3 | 11–14 | Central app MVP v0.3 | Inter-VLAN routing, static routes, DNS, DHCP | Axum, PostgreSQL, API, TypeScript topology |
| P4 | 15–18 | Proxmox converged cluster | Trunked VM connectivity, redundancy, latency | Three-node cluster, VM backups/restore, IaC |
| P5 | 19–22 | Kubernetes app deployment | CNI, overlay vs physical routing, DNS, load balancing | Compose → K3s, HA API, manifest workflows |
| P6 | 23–26 | Persistent workloads | Storage paths, throughput, failure domains | Plex, shared storage, backup, optional Longhorn lab |
| P7 | 27–30 | Distributed collectors v0.4 | Routed discovery, WAN/NAT/TLS, overlapping subnets | Enrollment, scoped ingestion, durable queue, tenancy |
| P8 | 31–34 | Observability v0.5 | SNMP counters, syslog, interface errors, NTP | Metrics, dashboards, alerting, structured logs |
| P9 | 35–38 | Advising agent v0.6 | Evidence-based incident analysis | GPU inference, read-only tool API, evaluated recommendations |
| P10 | 39–42 | Compliance and hardening | ACL, AAA, access security and isolation | Prowler, dependency/image scans, secret management |
| P11 | 43–48 | Resilience and public beta | OSPF, redundancy, troubleshooting, exam practice | Failure drills, CI/CD/GitOps, recovery, release docs |
| Buffer | 49–52 | Review / extend | Target weak exam objectives | Fix bugs, publish demo, plan phase 2 |

### First twelve weeks — practical tasks

Each week produces a tangible artifact and at least one verified result. Use local Linux VMs or namespaces with synthetic addresses until the physical lab is ready.

| Week | Infrastructure / CCNA exercise | Rust/app exercise | Completion evidence |
|---:|---|---|---|
| 1 | Inspect hardware, RAM, storage; diagram existing and isolated lab links; basic IP connectivity | Install Rust, rustfmt, clippy, Git; create Cargo workspace | Inventory and compatibility table; clean build and test |
| 2 | Allocate unused subnets; configure lab network only; test DHCP, gateway/DNS, blocked home reachability | CLI args, typed configuration, first IP prefix functions | Network test matrix; config file validated; Git commits |
| 3 | Practice binary subnetting; IPv4 /24, /31, /32 and IPv6 /64 scenarios | Implement subnet calculator; handle invalid input and edge cases; avoid enumerating giant prefixes | Tests for valid and invalid inputs; compare with manual answers |
| 4 | Capture ARP and ICMP in a lab; inspect neighbor cache and Ethernet frame fields | Parse sanitized fixtures; model observations in Rust structs/enums | Annotated packet capture and parser tests |
| 5 | Compare ICMP, TCP connect, UDP/DNS and unreachable paths | Read-only discovery CLI with explicit target ranges, deadlines and limits | Synthetic endpoint list and error categorization |
| 6 | Observe what happens across routers and multiple VLANs; NDP/IPv6 basics | Tokio tasks, bounded concurrency, cancellation, JSON output | Repeat scan of authorized /28, capped time and memory, no out-of-scope packets |
| 7 | Use switch admin guide for access/trunk ports and isolated VLANs; save switch config | Implement collector abstraction and mock data source | Correct access/trunk tests; fixture-based unit tests |
| 8 | Configure read-only SNMP where available; inspect interfaces and counters | SNMP polling adapter; normalize interface identifiers/types | Verified interface inventory against switch display |
| 9 | Compare CDP/LLDP neighbor records from two lab switches if supported | Parse neighbor records; build graph, dedupe bidirectional edges | Known link appears once; missing data reported as unknown |
| 10 | Examine MAC table, VLAN membership and STP states; LACP with supported equipment | Add FDB evidence and confidence, mark stale observations | Annotated topology evidence and regression fixtures |
| 11 | Configure static routes on isolated simulated routers; inspect next-hop decisions | Create Axum API and SQLx schema/migration; persist observations | GET inventory + topology JSON tested; DB survives restart |
| 12 | Verify observed route and link against diagram; DNS and TLS basics | React/TS topology page and API client; link confidence legend | A demo map of lab devices and edges, plus errors/empty states |

For weeks 1–2, a working repository can start with:
```bash
mkdir rust-homelab
cd rust-homelab
git init
cargo new --bin crates/cli
cargo new --lib crates/core
```
Then create a root Cargo.toml workspace listing the two crates with the resolver appropriate to the selected Rust edition, and verify:
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
Choose an edition and pinned minimum supported Rust version; the above is a starting sequence, not a generated, tested codebase.

### Later-phase implementation gates

**P3: Central MVP (weeks 11–14).** Define JSON/DB types and migrations; write ingestion with duplicate replay protection; API/React map with inventory and evidence details. Deploy Compose with persistent PostgreSQL and health checks. Gate: collector fixture or authorized scan → one persisted observation → topology edge in UI → export; no duplicates after replay.

**P4: Converged cluster (weeks 15–18).** Inventory drives; install one host, one guest; export configs; cluster empty verified nodes; experiment with migration and local-disk recovery. Document votes, host resource use, storage and network paths. Gate: three nodes visible, controlled one-node loss retains quorum and management, restore a test guest from backup. Note that local disk storage does not make all guests fail over automatically.

**P5: Kubernetes (weeks 19–22).** Create Linux VMs; build HA datastore/API with three members (or practice with a disposable single-node cluster first); deploy a test web app with Service/DNS/readiness and scale it; deploy app and database connection; introduce Helm/Kustomize, resource budgets, and a minimal GitOps pipeline. Gate: request survives one stateless replica or physical node loss where capacity and load-balancing allow; measure database and control-plane recovery separately.

**P6: Persistent workloads (weeks 23–26).** Set up suitable T430 filesystem/share, test permissions, deploy Plex and persistent configuration, measure direct play and file transfer. Test a disposable cloud-native PVC replication experiment only if sufficient disks and headroom exist. Gate: media is accessible locally and metadata restoration works; test a storage/node outage on expendable data; record RPO/RTO and bottlenecks.

**P7: Distributed collector (weeks 27–30).** Implement local spool, retry/backoff and a documented enrollment/rotation process; bootstrap two fictional organizations with overlapping address ranges to test tenant isolation. Develop Linux systemd install/uninstall, OCI image as optional package, no arbitrary commands accepted. Gate: outage/reconnect replays safely, scope cannot be overridden by untrusted requests, cross-tenant reads/writes denied, lost or revoked agent cannot ingest. Keep first pilots homelab-only.

**P8: Observability (weeks 31–34).** Add application metrics (collection duration, queue depth, rejected records, API latency/errors); node metrics; Kubernetes metrics; sanitized structured logs; time sync. Use interface counter rates accounting for reset/wrap. Add alerts for agent heartbeat, API failures, disk space and storage/switch health where visible. Gate: purposely disrupt one lab component and identify event from dashboard and raw evidence; avoid high-cardinality labels containing private identifiers.

**P9: AI advisory (weeks 35–38).** Benchmark small models and context settings; choose an inference endpoint; implement typed read-only tool gateway and prompt/evidence policy; create test scenarios plus known correct diagnoses. Gate: advisor distinguishes facts and hypotheses, cites timestamps and tool records, can say evidence is insufficient, declines mutation requests, and is clearly unavailable when workstation sleeps.

**P10: Compliance (weeks 39–42).** Run Prowler Kubernetes and IaC checks with reviewed permissions on the lab, triage findings, compare repeat scans after fixes; add image/dependency scans, Kubernetes RBAC, network policies, secret storage, backup protection and auth review. Gate: repeatable scan artifacts, tracked exceptions and no unintended broader access. Advanced pen testing is separate later, only within deliberately isolated authorized targets.

**P11: Resilience/public beta (weeks 43–48).** Test restore of PostgreSQL and etcd, loss of single hypervisor/worker, temporary NAS/LLM outage, agent disconnection, broker/spool issues if used. Run CCNA simulator and packet-troubleshooting drills, practice route selection, improve tests and release a reproducible synthetic demo. Gate: documentation from a fresh deployment, versioned artifacts, known limitations, verified restores, privacy review, CI and tenant-isolation tests.

## 8. Structured learning exercises

Repeat the following pattern: predict behavior → configure lab → observe via CLI and packet capture → implement or consume data in Rust → intentionally introduce one controlled fault → diagnose and restore → record evidence.

| Lab | Configuration / failure | What the tool should reveal |
|---|---|---|
| L01 Addressing | Two test clients with correct vs incorrect subnet masks | Reachability difference; source IP and subnet evidence |
| L02 Discovery | ICMP filtered on test endpoint | Reachability unknown via ICMP; additional approved signals or clear limitation |
| L03 Trunk | In isolated lab remove intended VLAN from one trunk after config backup | Loss of connectivity; VLAN/port evidence; recovery after restoring |
| L04 LACP/STP | Two switches; verified STP before adding a redundant link; disconnect one approved link | Link or member state change; no household traffic |
| L05 Layer 3 | Virtual routing network with static/floating routes and OSPFv2/v3 | Next hop, prefix and route changes; no implied physical link |
| L06 DNS/DHCP | Incorrect test DNS record or DHCP reservation | Distinguish name resolution from reachability; assess leases |
| L07 Cloud networking | Broken service selector or network policy in disposable namespace | Service endpoints/readiness and network observations clarify different layers |
| L08 Storage | Controlled disposable replica or mount outage | Persistent workload degraded; measure latency/restore and avoided data claims |
| L09 Agent outage | Disconnect collector and restart application server | Buffered data, retries, no duplicate observations |
| L10 Security | Two fictional organizations and mismatched credentials | Cross-tenant request prevented and logged without leaked data |
| L11 AI | Feed correct, stale and conflicting facts about a lab outage | Evidence-backed uncertainty, targeted verification, no unsupervised action |

Supplement with official Cisco labs for wireless channel/RF considerations, AAA clients, NAT/PAT, Layer 2 guard controls, OSPF adjacencies, SFTP/SCP and IPv6. In public docs, include expected and observed outputs with sensitive fields replaced.

## 9. AI operations — Level 3 Advisor

Keep the deterministic monitoring and alert pipeline functioning when the gaming workstation is down. Treat AI inference as optional. Start with a compact quantized model (e.g. suitable 7–8B class) and benchmark real prompts, token throughput, VRAM usage, context length and concurrent requests. 16 GB VRAM can support many smaller quantized models, but context/KV-cache size, drivers, model architecture and other GPU use change the fit; 192 GB RAM can support CPU offload experiments at slower speeds. Do not assume a particular model will fit based on file size alone.

Do not start with multiple autonomous agents. Implement one advisor role and a shared, constrained tool gateway. Add distinct specialist roles following successful evaluation.

| Role | Read-only tools / output |
|---|---|
| Network advisor | Inventory, topology, port/link evidence, reachability and historical changes |
| Platform advisor | Kubernetes events, metrics, service health, backup status |
| Storage/media advisor | Disk/storage alerts, Plex service availability, capacity |
| Security advisor (later) | Prowler report data, policy violations, dependency findings |
| Documentation advisor | Sanitized inventory, approved templates, proposed docs for review |

Example workflow: alert triggers queue → load approved incident data → retrieve only that site's authorized observations, metrics and logs → local model proposes hypotheses, supporting evidence, missing facts and safe verification steps → operator reviews recommendation and executes any changes manually outside the advisor.

**Trust controls:** read-only API identity, scope per site/user/role, no arbitrary shell, no credentials in model context, no network-device configuration tools, size limits, redact and classify logs, treat device names/log strings and even report text as untrusted input, and never follow embedded instructions. Require evidence citations (IDs/timestamps), verification plans, explicit uncertainty, and audit trail. Evaluate malicious prompt-like text in logs and cross-tenant access. Keep external organization data out of this development lab until formal authorization and appropriate safeguards.

### Prowler implementation

Prowler supports Kubernetes and IaC scanning; it does not replace infrastructure health monitoring or certify the whole on-prem environment. [Prowler OSS][prowler]. First run the CLI or container from a dedicated, reviewed lab environment, and explicitly verify the kubeconfig context, provider version and exact minimum required read permissions for selected checks. Typical CLI entry point is `prowler kubernetes`; confirm current flags using help. Export findings with check, severity, resource and evidence timestamps. Schedule a least-privilege Job/CronJob only after manual review, and keep scan reports private. If a check lacks required access, treat the result as incomplete, not compliant. Introduce IaC checks and other scanners as security milestones mature.

## 10. Open-source repository layout and engineering standards

```text
rust-homelab/
├── README.md
├── ROADMAP.md
├── LICENSE
├── CONTRIBUTING.md
├── SECURITY.md
├── Cargo.toml
├── Cargo.lock
├── crates/
│   ├── core/          # domain models/config
│   ├── cli/
│   ├── protocols/     # read-only device adapters
│   ├── discovery/
│   ├── topology/
│   ├── collector/
│   └── server/
├── frontend/
├── migrations/
├── tests/fixtures/    # synthetic capture/response samples
├── deploy/
│   ├── compose/
│   ├── kubernetes/
│   └── systemd/
├── infrastructure/
│   ├── ansible/
│   └── opentofu/
├── docs/
│   ├── architecture/
│   ├── adr/
│   ├── lab-exercises/
│   ├── ccna/
│   ├── install/
│   └── runbooks/
└── .github/workflows/
```

Create a small number of crates initially; extract modules as interfaces stabilize rather than creating every directory now. Repo contains synthetic examples and scrubbed docs; private environment configs and secrets stay in a separate private repository/storage. Proposed project license: Apache-2.0 (subject to your decision); review dependencies, attribution and licensing of any reference code/images. Do not publish work-owned software or material without permission. For outside contributors, publish contribution guide, code of conduct if appropriate, security disclosure process, support policy and supported platform list.

### Test strategy

- Unit tests: subnet calculations, fixture parsing, time handling, confidence rules, device IDs, retry behavior.
- Integration tests: database migrations, auth, API contracts, duplicate batches, heartbeat, tenant/site isolation and export escaping.
- Topology golden tests: a known synthetic map plus stale/missing/conflicting evidence.
- E2E tests: mock agent enrollment → discovery fixture → ingest → browser map → export.
- Nonfunctional tests: bounded scan concurrency/memory, offline spool capacity, database contention, stress tests on synthetic data, dependency and image security.
- Operational drills: rollback, clean install, backup restore, node failure, endpoint unavailability and model failure.

### Reference architecture decision records (ADRs)

- ADR-001: Proxmox + K3s, three distinct failure domains.
- ADR-002: Local disk first; no production Ceph on one shared 1GbE path.
- ADR-003: Rust collector + modular Axum server; React TypeScript UI.
- ADR-004: PostgreSQL, observation-driven topology, tenant-scoped identities.
- ADR-005: Outbound HTTPS with restricted authorization, retry and revocation.
- ADR-006: Advisory-only model and deterministic alerting.
- ADR-007: Public code, private environment state and synthetic datasets.

For each, capture status, context, alternatives, decision, consequences, acceptance criteria, and conditions to revisit.

## 11. Success scorecard and upgrade triggers

| Measure | Initial target (learning target, not an SLA) |
|---|---|
| Network knowledge | Complete every v2 blueprint domain and verify practical labs; identify and remediate weak areas before exam |
| Discovery | Repeatable inventory of a fixed, explicitly authorized lab network; document unknowns |
| Topology | Confirm links against known topology; show inferred/stale edges honestly; no duplicate links from symmetrical reports |
| API | Versioned documentation, pagination, validated ingestion, JSON/CSV export |
| Distributed collection | Controlled outage, bounded buffering and replay without duplicate records |
| Tenancy | Automated negative tests for cross-organization reads/writes; revoked collector denied |
| Infrastructure | 3 Proxmox nodes with quorum demonstrated; 3 K3s members on distinct physical hosts; service continuity and storage measured separately |
| Recovery | Restore one test VM, database and etcd snapshot; record actual RPO/RTO |
| AI | Correct evidence on curated incident scenarios; no write capabilities; graceful model outage |
| Public release | Fresh install walkthrough, reproducible synthetic demo, clear limitations, release artifacts, CI tests |

Collect idle/loaded wattage if a meter is already available. Power cost/month ≈ watts ÷ 1000 × 24 × 30 × electricity rate per kWh, adjusted to actual powered-on hours. Keep large servers cold as needed; the Windows AI host can sleep independently.

Upgrade only after a measured need:
- Need durable disks or backup destination? Prioritize healthy storage and independent backups over compute.
- Noncompatible RAM? Repurpose only if verified; first run fewer VMs.
- Sustained memory pressure? Resize workloads and retention before purchasing RAM.
- Storage traffic saturates 1GbE or disrupts cluster quorum? Separate traffic physically and consider 10GbE NICs/switch or a suitable dedicated mesh after equipment review.
- Need realistic Catalyst CLI? Packet Tracer first, then consider licensed virtual labs or supported used Cisco gear.
- Need higher GPU throughput? Benchmark inference; optimize model/context and concurrency before new hardware.

### First weekend checklist

- [ ] Identify each OptiPlex as Tower, SFF, or Micro; record existing memory and all spare DIMM labels.
- [ ] Identify T430 CPU, existing RDIMM capacity, storage controller, disks and data; identify Supermicro board.
- [ ] Inventory network ports and save current configurations; secure an independent console path.
- [ ] Choose a Firewalla lab segment that does not overlap existing home/VM/VPN networks.
- [ ] Reserve one OptiPlex for the first Proxmox installation only after verifying the selected disk can be erased.
- [ ] Create a local Rust workspace and implement the first subnet/addressing tests.
- [ ] Start a private inventory and public-safe architecture notes.
- [ ] Set the first active milestone: **safe lab + working subnet calculator**.

## 12. Reference projects and learning resources

Use these as references for architectural ideas and comparison, not as source-code copying targets. Check license obligations before incorporating any code.

| Resource | Use |
|---|---|
| [The Rust Programming Language](https://doc.rust-lang.org/book/) + [Rustlings](https://github.com/rust-lang/rustlings) | Ownership, borrowing, enums, Result, traits, iterators, safe concurrency; work through selected chapters alongside tasks |
| [Rust by Example](https://doc.rust-lang.org/rust-by-example/) | Small syntax and language examples |
| [Tokio tutorial](https://tokio.rs/tokio/tutorial) | Async tasks, channels, shared state, cancellation |
| [Axum](https://github.com/tokio-rs/axum), [SQLx](https://github.com/launchbadge/sqlx) | Backend and relational integration |
| [Netdisco](https://github.com/netdisco/netdisco) | Layer 2 discovery, topology and MAC location |
| [LibreNMS](https://github.com/librenms/librenms) | SNMP-based discovery, interface monitoring |
| [NetBox](https://github.com/netbox-community/netbox) | DCIM/IPAM and source-of-truth models |
| [Zabbix](https://github.com/zabbix/zabbix) | Distributed collectors/proxies and monitoring operations |
| [Cytoscape.js](https://js.cytoscape.org/) | Interactive, original topology visualizations |
| [Cisco exam topics][ccna-current] | Current certification objectives; recheck before exam |
| [Cisco SG300 administration guide][sg300] | Hardware-specific features; verify firmware and command syntax |
| [Cisco Packet Tracer](https://www.netacad.com/cisco-packet-tracer) | Cisco-style network labs |
| [FRRouting](https://docs.frrouting.org/) | Virtual routing and OSPF learning |
| [Wireshark](https://www.wireshark.org/docs/) | Packet and protocol inspection |
| [Proxmox VE documentation][pve] | Cluster, storage, backup and migration |
| [K3s HA and requirements][k3s] | Kubernetes cluster design |
| [Longhorn](https://longhorn.io/docs/) | Optional cloud-native volume replication |
| [Kubernetes documentation](https://kubernetes.io/docs/) | Deployments, StatefulSets, Services, DNS, volumes, RBAC |
| [OpenTelemetry](https://opentelemetry.io/docs/), [Prometheus](https://prometheus.io/docs/) | Observability |
| [Plex][plex], [Prowler][prowler] | Real-world service and compliance workload |
| [Ollama](https://ollama.com/), [llama.cpp](https://github.com/ggml-org/llama.cpp) | Flexible local model inference |
| [MCP specification](https://modelcontextprotocol.io/) | Read-only tools integration later |

### Hardware, software and curriculum references consulted

[dell5070]: https://www.dell.com/support/manuals/pl-pl/optiplex-5070-desktop/opti_5070_mt_setupspecs/Pami%C4%99%C4%87?guid=guid-855fa707-df43-4819-901c-939445262279&lang=po-pl
[t430]: https://dl.dell.com/topicspdf/poweredge-t430_owners-manual_en-us.pdf
[sg300]: https://www.cisco.com/c/dam/en/us/td/docs/switches/lan/csbms/sf30x_sg30x/administration_guide/Cisco_300Sx_v1_4_AG.pdf
[sg300-retired]: https://www.cisco.com/c/en_in/obsolete/switches/cisco-small-business-300-series-managed-switches.html
[ccna-current]: https://learningnetwork.cisco.com/s/ccna-exam-topics
[ccna2]: https://learningcontent.cisco.com/documents/marketing/exam-topics/200-301_CCNA_v2.0_Exam_Topics_PDF.pdf
[pve]: https://pve.proxmox.com/pve-docs/pve-admin-guide.pdf
[k3s]: https://docs.k3s.io/datastore/ha-embedded
[plex]: https://support.plex.tv/articles/115002178853-using-hardware-accelerated-streaming/
[prowler]: https://prowler.com/open-source

The SG300 retirement notice is [here][sg300-retired]. Hardware compatibility, installed disk inventory, firmware and model inference benchmarks are not yet verified on your actual equipment. Screens and exact version-specific installation commands must be checked against the supported releases selected at each phase. This guide is a proposed engineering roadmap, not a claim that any component has already been deployed, benchmarked, or tested.
