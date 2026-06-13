# AI OS Agent - Testing & Usage Guide

Right now, the system service acts as a powerful, platform-independent **System Observability and Action Platform**. It exposes a suite of commands through the `cli` crate that communicate with the `core-engine` daemon over gRPC.

To test all the features, you'll need two terminal windows:

## Terminal 1: Start the Background Daemon
This starts the `core-engine` gRPC server and initializes the OS adapters and the Tool Registry sandbox.
```bash
cargo run -p core-engine
```

## Terminal 2: Run the CLI
With the daemon running, use the CLI client to interact with the service.

### 1. Test OS Observability (Phase 2 & 2.5 Features)
These commands pull rich, normalized metrics from your operating system without making any modifications:
- `cargo run -p cli -- status` (Check uptime and basic health)
- `cargo run -p cli -- system` (Host and Kernel info)
- `cargo run -p cli -- cpu` (CPU specs and current usage)
- `cargo run -p cli -- memory` (RAM and Swap stats)
- `cargo run -p cli -- disks` (Mounted drives and usage)
- `cargo run -p cli -- network` (Interfaces, MAC addresses, Rx/Tx bytes)
- `cargo run -p cli -- battery` (Battery percentage and charging status)
- `cargo run -p cli -- processes` (Aggregated list of processes with human-friendly display names)
- `cargo run -p cli -- top` (Top memory consumers)
- `cargo run -p cli -- applications` (Processes logically grouped into applications)
- `cargo run -p cli -- snapshot` (Dumps the entire raw JSON `HealthSnapshot` payload)

### 2. Test the Tool/Plugin System (Phase 3 Features)
These commands test the newly added sandboxed tool environment. We pass a JSON payload as the second argument to define the tool's parameters.

- **System Monitor Tool**
  ```bash
  cargo run -p cli -- tool execute system_monitor '{}'
  ```
- **Network Monitor Tool**
  ```bash
  cargo run -p cli -- tool execute network_monitor '{}'
  ```
- **Memory Optimizer Tool**
  *(Returns recommendations on what to terminate based on heuristics)*
  ```bash
  cargo run -p cli -- tool execute memory_optimizer '{}'
  ```
- **File System Tool (Read Directory)**
  ```bash
  cargo run -p cli -- tool execute file_system '{"action": "read_dir", "path": "."}'
  ```
- **File System Tool (Read File)**
  ```bash
  cargo run -p cli -- tool execute file_system '{"action": "read_file", "path": "./Cargo.toml"}'
  ```
- **Process Manager Tool (Kill Process)**
  *(WARNING: This executes a real OS action. If you want to test it safely, open a dummy process like a calculator, find its PID via `cargo run -p cli -- processes`, and pass it here!)*
  ```bash
  cargo run -p cli -- tool execute process_manager '{"action": "kill", "pid": 1234}'
  ```

> **Note:** If you try to run an unsupported tool or action, the `SecurityContext` sandbox and parser will intercept it and return an explicit execution failure!

### 3. Test the AI Orchestration Layer (Phase 4 Features)
These commands interact with the new `ai-orchestrator` crate, allowing you to control the daemon via natural language intents. Ensure you have an instance of [Ollama](https://ollama.com/) running locally with the `llama3.1:latest` model pulled (`ollama run llama3.1:latest`).

- **Natural Language Intent Parsing & Execution**
  The daemon will use the `IntentEngine` to parse your text, and the `DecisionEngine` to invoke the correct tool automatically.
  ```bash
  cargo run -p cli -- intent "Analyze the system memory and optimize it."
  cargo run -p cli -- intent "Show me the files in the current directory."
  ```
