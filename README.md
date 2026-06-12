# AI OS Agent: Cross-Platform AI System Service & Observability Platform

[![Rust](https://img.shields.io/badge/Language-Rust-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)

**AI OS Agent** is a production-grade, cross-platform system service acting as a persistent system intelligence layer. Built in **Rust**, it is designed to securely monitor, analyze, and manage operating systems across **Windows, Linux, macOS, and Android**. 

Unlike a standard chatbot, this service operates as a deep background daemon that enables an **AI Orchestrator** (powered by local or cloud LLMs) to execute complex, sandboxed actions via a robust Plugin and Tool System.

## Key Features & Capabilities

- **Deep OS Observability:** Real-time, cross-platform telemetry monitoring (CPU, Memory, Disk, Network, Battery, and Process Management) through native OS adapters.
- **Process Intelligence:** Aggregates raw processes into human-friendly applications with CPU/Memory usage summaries and hierarchical process trees.
- **Sandboxed Tool Runtime:** Secure, permission-based plugin execution. Built-in tools include `system_monitor`, `memory_optimizer`, `process_manager`, `file_system`, and `network_monitor`.
- **gRPC API Architecture:** A blazing-fast IPC layer enabling local or remote interactions with the daemon.
- **Persistent AI Memory:** (Planned) SQLite and Vector DB integration for historical event tracking, user behavior patterns, and semantic memory.

## Architecture Overview

The system is composed of several decoupled crates to ensure security, modularity, and high performance:

- **Core Engine (`core-engine`):** The Rust daemon entry point and gRPC server.
- **Security (`security`):** Strict permission models (`SecurityContext`) enforcing sandboxed tool execution.
- **OS Adapters (`os-adapter`):** Platform-specific telemetry and API integrations.
- **Tool Runtime (`tool-runtime`):** The execution sandbox containing the `ToolRegistry` and built-in capabilities.
- **AI Orchestrator (`ai-orchestrator`):** The intent routing and pluggable LLM integration layer.
- **CLI Client (`cli`):** A developer-friendly command-line interface to interact with the daemon natively.

## Project Status: Phase 3 Completed

We are actively progressing through our phased architecture roadmap. Currently, **Phase 1 (Core Foundation)**, **Phase 2 (OS Adapters & Observability)**, and **Phase 3 (Tool/Plugin Sandboxing)** are complete.

The daemon can currently monitor the host OS completely passively and securely execute sandboxed tools via the CLI. 

See the [TESTING_GUIDE.md](./TESTING_GUIDE.md) for full instructions on how to use the CLI to query system snapshots and trigger tools!

## Getting Started

### Prerequisites
- [Rust](https://www.rust-lang.org/tools/install) (1.75+)
- Cargo

### Building and Running
1. **Start the Core Engine Daemon:**
   ```bash
   cargo run -p core-engine
   ```
2. **Query the Service via CLI (in a new terminal):**
   ```bash
   cargo run -p cli -- status
   cargo run -p cli -- snapshot
   cargo run -p cli -- top
   ```

---
*Built for the future of system automation, security, and ambient computing.*
