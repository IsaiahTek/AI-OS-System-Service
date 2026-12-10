# AI OS System Service

**An open-source, Rust-based system intelligence layer for cross-platform computing.**

AI OS System Service is an experimental cross-platform system service designed to provide a persistent intelligence and observability layer for operating systems.

The project explores how AI systems can interact with operating systems through structured, permission-controlled tools rather than unrestricted system access.

Built with Rust, the service combines system telemetry, process intelligence, a tool execution runtime, and an extensible AI orchestration architecture.

The long-term vision is to enable users and developers to build intelligent, transparent, and user-controlled interactions with their computing environments.

## Vision

AI is increasingly integrated into applications and cloud services, but operating systems remain largely disconnected from intelligent, context-aware automation.

This project explores an alternative: an extensible system-level AI service that can observe system state, interpret context, and interact with the operating system through controlled interfaces.

The goal is to establish reusable infrastructure for intelligent computing while prioritizing:

- User control over system-level AI interactions.
- Permission-controlled tool execution.
- Transparency and observability.
- Cross-platform interoperability.
- Extensibility through modular tools and APIs.

## Current Capabilities

The project is under active development.

### System Observability

- CPU, memory, disk, and network telemetry.
- System snapshots.
- Process information and resource usage.
- Application-oriented process aggregation.
- Hierarchical process inspection.

### Tool Execution

- Modular tool registry.
- Permission-aware tool execution architecture.
- Built-in system monitoring tools.
- Process management capabilities.
- File system and network monitoring tools.

### System Architecture

- Rust-based modular workspace.
- Core system service.
- CLI client.
- gRPC-based communication architecture.
- OS-specific adapter abstractions.
- Extensible tool runtime.

> Capability availability and behavior may vary by operating system. Refer to [TESTING_GUIDE.md](./TESTING_GUIDE.md) for verified functionality.

### Platform Support

| Platform | Adapter Crate | Status | Notes |
|---|---|---|---|
| **Linux** | `os-adapter-linux` | Active / Tested | `sysinfo`-based telemetry |
| **Windows** | `os-adapter-windows` | Experimental (Unverified) | `sysinfo`-based wrapper; no native Windows APIs or CI verification yet |
| **macOS** | `os-adapter-macos` | Experimental (Unverified) | `sysinfo`-based wrapper; no native macOS APIs or CI verification yet |
| **Android** | `os-adapter-android` | Stub (Unimplemented) | Telemetry methods return `Not implemented on Android yet` |

Current limitations across adapters and tools:
- Battery telemetry (`battery_info`), network interface IP addresses, and OS event streaming (`subscribe_events`) are not yet implemented.
- `system_monitor`, `network_monitor`, and anti-theft tools (`lock_device`, `alert_user`, `track_location`) are currently placeholder/stub implementations.

## Architecture

The system is organized into modular components:

| Component | Responsibility |
|---|---|
| `core-engine` | Core service and system intelligence runtime |
| `os-adapter` | Operating-system-specific integrations |
| `security` | Permission and security context management |
| `tool-runtime` | Tool registration and execution |
| `ai-orchestrator` | AI integration and intent routing |
| `cli` | Command-line interface |
| `api` | Service communication interfaces |

The architecture is designed to separate system observation, AI orchestration, and tool execution.

## Project Status

**Current milestone: Phase 3 — Tool and Plugin Sandboxing**

The project has progressed through the following milestones:

- Phase 1: Core Foundation
- Phase 2: OS Adapters and Observability
- Phase 3: Tool and Plugin Sandboxing

The current implementation supports passive host-system observation and CLI-driven tool interactions.

The project remains under active development. Cross-platform compatibility, security validation, and additional AI capabilities are ongoing areas of work.

## Getting Started

### Prerequisites

- Rust toolchain
- Cargo

Install Rust from [rust-lang.org](https://www.rust-lang.org/tools/install).

### Build

```bash
cargo build --workspace
```

### Start the Core Engine

```bash
cargo run -p core-engine
```

### Interact with the Service

In a separate terminal:

```bash
cargo run -p cli -- status
cargo run -p cli -- snapshot
cargo run -p cli -- top
```

Refer to [TESTING_GUIDE.md](./TESTING_GUIDE.md) for additional commands and testing instructions.

## Roadmap

The broader development direction includes:

- Expanded cross-platform system integration.
- More comprehensive permission and security controls.
- AI-assisted system analysis.
- Extensible tool and plugin interfaces.
- Persistent system intelligence and historical context.
- Improved developer APIs.
- Privacy-conscious local AI integration.

Roadmap items are exploratory and may change as the project evolves.

## Contributing

Contributions, discussions, and technical feedback are welcome.

The project aims to develop reusable infrastructure for intelligent computing environments.

## License

This project is licensed under the MIT License. See [LICENSE](./LICENSE) for details.
