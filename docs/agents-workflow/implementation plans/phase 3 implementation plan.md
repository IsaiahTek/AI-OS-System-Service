# AI OS Agent - Phase 3 Implementation Plan

This plan details the implementation of **Phase 3: Tool / Plugin System**. This phase shifts the daemon from a passive observer to an active, capable agent by giving it a suite of actionable tools wrapped in a secure permission sandbox.

## Goal Description

Build a highly secure `tool-runtime` crate that holds a `ToolRegistry`. Implement the 5 required tools (`SystemMonitorTool`, `MemoryOptimizerTool`, `ProcessManagerTool`, `FileSystemTool`, `NetworkMonitorTool`). To satisfy the sandboxing rule, we will build a `security` crate with a strict `Permission` model, preventing unauthorized executions.

## User Review Required

> [!IMPORTANT]
> 1. **Permission Model**: The prompt requires tools to be sandboxed and permission-controlled. I propose creating a `security` crate with flags like `ReadSystem`, `KillProcess`, `ReadFile`, `OptimizeMemory`. Each tool will explicitly declare its required permissions, and the `ToolRegistry` will reject execution if the active context lacks them. Since we don't have user-auth yet, we will mock an "Admin Context" (all permissions) and "AI Context" (limited permissions) for testing. Is this acceptable?
> 2. **MemoryOptimizerTool**: Since true memory optimization (like dropping page caches) usually requires `root`/sudo on Linux and varies wildly by OS, I propose implementing this tool as a cross-platform heuristic engine that *recommends* processes to kill based on memory pressure, rather than unsafely dropping OS caches.
> 3. **CLI Extension**: I will add `agent tool execute <tool_name> <params_json>` to the CLI so you can manually test driving the tools before the AI Orchestrator takes over in Phase 4.

## Proposed Changes

### 1. Security & Permissions (`crates/security`)
We need a robust permission model to sandbox tool executions.
#### [NEW] [crates/security/Cargo.toml](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/security/Cargo.toml)
#### [NEW] [crates/security/src/lib.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/security/src/lib.rs)
- Define `Permission` enum.
- Define `SecurityContext` struct that holds a `HashSet<Permission>`.

### 2. Tool Runtime (`crates/tool-runtime`)
The sandbox and execution environment for tools.
#### [NEW] [crates/tool-runtime/Cargo.toml](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/tool-runtime/Cargo.toml)
#### [NEW] [crates/tool-runtime/src/lib.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/tool-runtime/src/lib.rs)
- Create `ToolRegistry` to register and look up tools.
- Implement the `Tool` trait wrapper that enforces `SecurityContext` validation before `execute()`.

### 3. Built-in Tools (`crates/tool-runtime/src/tools/`)
#### [NEW] [crates/tool-runtime/src/tools/system_monitor.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/tool-runtime/src/tools/system_monitor.rs)
Returns slices of the `HealthSnapshot`.
#### [NEW] [crates/tool-runtime/src/tools/process_manager.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/tool-runtime/src/tools/process_manager.rs)
Can execute `kill_process` (using `sysinfo::System::kill`) if given `KillProcess` permission.
#### [NEW] [crates/tool-runtime/src/tools/file_system.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/tool-runtime/src/tools/file_system.rs)
Can execute `read_dir` and `read_file`. Read-only per instructions.
#### [NEW] [crates/tool-runtime/src/tools/network_monitor.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/tool-runtime/src/tools/network_monitor.rs)
Returns network interface metrics.
#### [NEW] [crates/tool-runtime/src/tools/memory_optimizer.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/tool-runtime/src/tools/memory_optimizer.rs)
Analyzes `ApplicationSummaries` and returns optimization recommendations.

### 4. IPC & Core Engine Integration (`crates/ipc` & `crates/core-engine`)
#### [MODIFY] [crates/ipc/proto/agent.proto](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/ipc/proto/agent.proto)
- Add `ExecuteTool(ExecuteToolRequest) returns (ExecuteToolResponse)`.
#### [MODIFY] [crates/core-engine/src/main.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/core-engine/src/main.rs)
- Initialize `SecurityContext` and `ToolRegistry`.
- Wire up the new `ExecuteTool` RPC.

### 5. CLI Update (`cli/src/main.rs`)
#### [MODIFY] [cli/src/main.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/cli/src/main.rs)
- Add `agent tool execute <tool_name> <params_json>`.

## Verification Plan

### Automated Tests
- Unit tests in `security` to ensure execution is rejected without permissions.
- Unit tests in `tool-runtime` mocking tool outputs.

### Manual Verification
- We will use the CLI to trigger a `ProcessManagerTool` action (`kill_process`) on a dummy process to verify the sandbox and actual cross-platform execution.
