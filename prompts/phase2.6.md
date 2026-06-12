# AI OS Agent — Phase 2.5 Advanced Observability & Process Intelligence

You are a Principal Rust Systems Engineer working on a production-grade cross-platform AI OS Agent.

## Current Project State

Completed:

### Phase 1

* Core daemon
* Cargo workspace
* Configuration system
* Logging system
* IPC layer
* OsAdapter abstraction
* Adapter factory

### Phase 2

* Linux adapter
* Windows adapter (where implemented)
* macOS adapter (where implemented)
* Android adapter stubs
* Basic system monitoring
* Basic process enumeration

The daemon is currently a passive observer.

---

# IMPORTANT

This is still Phase 2.

DO NOT IMPLEMENT:

* Tool Runtime
* Plugin System
* AI Decision Engine
* LLM Integration
* Memory Optimization
* Process Killing
* File Modification
* Automation
* Anti-Theft Logic
* Self-Healing Logic

The daemon must remain READ-ONLY.

---

# Goal

Transform the daemon from a raw OS monitor into a production-grade observability platform.

The daemon should expose:

1. Rich system telemetry
2. Rich process intelligence
3. Process classification
4. Process aggregation
5. Event monitoring
6. Health snapshots

without performing any actions.

---

# PART 1 — Process Intelligence Layer

Current process output contains many low-level process names such as:

* Chrome_ChildIOT
* PerfettoTrace
* DeadlineMonitor
* gmain

These are useful for debugging but not useful for users or future AI reasoning.

Build a Process Intelligence Layer.

---

## ProcessCategory

Create:

```rust
pub enum ProcessCategory {
    Browser,
    Editor,
    Database,
    Development,
    Terminal,
    Service,
    System,
    Multimedia,
    Networking,
    Security,
    Virtualization,
    Office,
    Unknown,
}
```

---

## ProcessInfo Expansion

Add:

```rust
pub struct ProcessInfo {
    pub pid: u32,
    pub parent_pid: Option<u32>,

    pub process_name: String,

    pub display_name: String,

    pub executable_path: Option<String>,

    pub command_line: String,

    pub cpu_usage_percent: f32,

    pub memory_usage_bytes: u64,

    pub start_time: u64,

    pub status: ProcessStatus,

    pub user: Option<String>,

    pub category: ProcessCategory,
}
```

---

## Display Name Resolution

Implement heuristics to convert internal process names into human-friendly names.

Examples:

Chrome_ChildIOT
→ Google Chrome

chrome
→ Google Chrome

firefox
→ Firefox

code
→ VS Code

mongod
→ MongoDB

postgres
→ PostgreSQL

systemd
→ Systemd

cargo
→ Cargo

bash
→ Bash

node
→ Node.js

The original process name must still be preserved.

---

## User Resolution

Fix process ownership.

Populate:

```rust
user: Option<String>
```

using platform-specific APIs.

Expected examples:

root

isaiah

mongodb

postgres

Do not leave empty strings.

---

# PART 2 — Process Tree Aggregation

Build process relationship support.

Create:

```rust
pub struct ProcessTree {
    pub root_pid: u32,
    pub display_name: String,
    pub child_processes: Vec<u32>,
    pub total_cpu_usage: f32,
    pub total_memory_usage: u64,
}
```

Group:

Chrome

VS Code

MongoDB

Firefox

Electron apps

into logical process trees.

---

## Aggregated Applications

Create:

```rust
pub struct ApplicationSummary {
    pub name: String,

    pub process_count: usize,

    pub total_cpu_usage: f32,

    pub total_memory_usage: u64,
}
```

Examples:

Google Chrome
Processes: 23
Memory: 2.1 GB

VS Code
Processes: 11
Memory: 800 MB

MongoDB
Processes: 4
Memory: 500 MB

---

# PART 3 — Top Consumers

Build aggregation helpers.

Support:

Top Memory Consumers

Top CPU Consumers

Top Applications

Create APIs for:

```rust
top_processes_by_memory()

top_processes_by_cpu()

top_applications()
```

---

# PART 4 — System Observability Expansion

Create:

SystemInfo

CpuInfo

MemoryInfo

DiskInfo

NetworkInterfaceInfo

BatteryInfo

with rich platform-specific implementations wherever possible.

Populate:

hostname

kernel version

architecture

CPU model

CPU frequency

disk usage

network statistics

battery statistics

system uptime

boot time

---

# PART 5 — Event Monitoring

Create:

```rust
pub enum EventType {
    ProcessStarted,
    ProcessExited,
    CpuSpike,
    MemoryPressure,
    DiskSpaceLow,
    BatteryLow,
    BatteryCharging,
    NetworkConnected,
    NetworkDisconnected,
    SystemSuspended,
    SystemResumed,
}
```

Create:

```rust
pub struct SystemEvent {
    pub id: String,

    pub timestamp: u64,

    pub event_type: EventType,

    pub source: String,

    pub metadata: HashMap<String, String>,
}
```

Implement passive event collection.

Where platform support is unavailable, return NotSupported.

Never fake events.

---

# PART 6 — Health Snapshot API

Create:

```rust
pub struct HealthSnapshot {
    pub system_info: SystemInfo,

    pub cpu_info: CpuInfo,

    pub memory_info: MemoryInfo,

    pub disks: Vec<DiskInfo>,

    pub network_interfaces: Vec<NetworkInterfaceInfo>,

    pub battery_info: Option<BatteryInfo>,

    pub top_processes: Vec<ProcessInfo>,

    pub top_applications: Vec<ApplicationSummary>,

    pub recent_events: Vec<SystemEvent>,
}
```

This will become the primary system state object for future phases.

---

# PART 7 — CLI Improvements

Add commands:

agent status

agent system

agent cpu

agent memory

agent disks

agent network

agent battery

agent processes

agent processes --raw

agent top

agent applications

agent events

agent snapshot

Provide human-friendly output.

Raw JSON output should still be available.

---

# PART 8 — Testing

Add:

Unit Tests

Integration Tests

Mock Adapters

Mock support must simulate:

CPU spikes

Memory pressure

Process creation

Process termination

Battery changes

Network changes

---

# Architectural Requirements

1. Read-only system.
2. No actions.
3. No tool execution.
4. No AI reasoning.
5. No automation.
6. No permissions system yet.
7. No plugin system yet.
8. No business logic inside adapters.
9. Adapters only collect and normalize OS data.

---

# Success Criteria

The daemon should evolve from:

"Passive OS Monitor"

to

"Cross-platform System Observability and Process Intelligence Platform"

while remaining completely read-only.

Provide complete Rust implementation, updated workspace structure, tests, and example CLI outputs.
