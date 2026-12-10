You are a Principal Rust Systems Engineer working on a production-grade cross-platform AI OS Agent.

CURRENT STATUS:

Phase 1 (Core Architecture Foundation) is complete:

* Cargo workspace exists
* Core daemon runs
* Configuration system exists
* Logging exists
* IPC exists
* OsAdapter trait exists
* Adapter factory exists

Phase 2 (OS Adapter Layer) is complete at a basic level:

* Linux adapter implemented
* Core daemon can report:

  * OS name
  * uptime
  * memory usage
  * process count

DO NOT START PHASE 3.

DO NOT BUILD:

* Tool Runtime
* Plugin System
* AI Decision Engine
* LLM Integration
* Automation
* Memory Optimization Logic
* Anti-Theft Logic

YOUR TASK:

Extend Phase 2 to provide production-grade OS observability and event monitoring across ALL supported platforms.

The goal is to make the daemon a comprehensive passive observer of the operating system.

============================================================
PHASE 2.5 — ADVANCED OS OBSERVABILITY
=====================================

Create unified cross-platform data structures.

SystemInfo:

* hostname
* os_name
* os_version
* kernel_version
* architecture
* cpu_count
* total_memory
* available_memory
* uptime
* boot_time

CpuInfo:

* model_name
* vendor
* frequency
* core_count
* thread_count
* current_usage_percent

MemoryInfo:

* total
* available
* used
* swap_total
* swap_used

DiskInfo:

* mount_point
* filesystem
* total_space
* available_space
* usage_percent

NetworkInterfaceInfo:

* interface_name
* ipv4_addresses
* ipv6_addresses
* mac_address
* bytes_received
* bytes_sent

BatteryInfo:

* percentage
* charging
* health_status
* estimated_remaining_time

============================================================
PROCESS OBSERVABILITY
=====================

Expand ProcessInfo.

ProcessInfo:

* pid
* parent_pid
* process_name
* executable_path
* command_line
* cpu_usage_percent
* memory_usage_bytes
* start_time
* status
* user

Implement wherever possible:

Linux:

* /proc
* sysinfo
* nix

Windows:

* windows-rs
* WMI
* Win32 APIs

macOS:

* sysctl
* libproc
* IOKit where appropriate

Android:

* ActivityManager APIs
* Process inspection APIs where permitted

============================================================
SYSTEM EVENT MONITORING
=======================

Introduce a unified event model.

SystemEvent:

* id
* timestamp
* event_type
* source
* metadata

EventType:

* ProcessStarted
* ProcessExited
* MemoryPressure
* CpuSpike
* BatteryLow
* BatteryCharging
* NetworkConnected
* NetworkDisconnected
* DiskSpaceLow
* SystemSuspended
* SystemResumed

Build event collectors.

Requirements:

Linux:

* monitor process lifecycle where practical
* monitor memory pressure
* monitor network changes

Windows:

* monitor process lifecycle
* monitor service events where practical

macOS:

* monitor process lifecycle
* monitor power state changes

Android:

* battery events
* connectivity events
* application lifecycle events where possible

IMPORTANT:

If an event is not available on a platform, implement a graceful NotSupported response rather than platform-specific hacks.

============================================================
OS ADAPTER TRAIT EXPANSION
==========================

Extend the OsAdapter trait.

Required methods:

async fn system_info(&self) -> SystemInfo;
async fn cpu_info(&self) -> CpuInfo;
async fn memory_info(&self) -> MemoryInfo;
async fn disk_info(&self) -> Vec<DiskInfo>;
async fn network_interfaces(&self) -> Vec<NetworkInterfaceInfo>;
async fn battery_info(&self) -> Option<BatteryInfo>;

async fn list_processes(&self) -> Vec<ProcessInfo>;

async fn subscribe_events(
&self,
) -> BoxStream<'static, SystemEvent>;

Design trait signatures that work across all supported operating systems.

============================================================
ARCHITECTURAL REQUIREMENTS
==========================

1. No business logic in adapters.

Adapters must only:

* collect data
* normalize data
* emit events

2. No AI logic.

3. No tool execution.

4. No process killing.

5. No filesystem modification.

6. No automation.

7. No privileged actions.

============================================================
TESTING
=======

Create:

* unit tests
* integration tests
* mock adapters

Mock adapters must support:

* fake process creation
* fake memory pressure
* fake battery events
* fake network changes

============================================================
CLI EXTENSION
=============

Extend CLI output.

Commands:

agent status

agent system

agent cpu

agent memory

agent disks

agent network

agent battery

agent processes

agent events

Output must be human-readable.

============================================================
DELIVERABLES
============

Provide:

1. Updated architecture diagrams
2. Updated workspace structure
3. Updated Rust traits
4. Data models
5. Platform-specific implementation plan
6. Event system architecture
7. Complete code implementation
8. Tests
9. Example CLI outputs

Maintain strict separation of concerns.

This is still Phase 2.

The daemon must remain a passive observer only.
