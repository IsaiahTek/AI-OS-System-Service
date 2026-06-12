# Phase 3 Implementation Plan: Tool & Plugin System

This plan outlines the architecture and implementation strategy for the Phase 3 Tool/Plugin System in the AI OS System Service. The goal is to build a robust, sandboxed plugin system where the AI engine can execute controlled actions via registered tools.

## User Review Required
> [!IMPORTANT]
> - **Permission Model:** We will implement explicit permission flags (e.g., `READ_ONLY`, `PROCESS_KILL_ALLOWED`, `FILE_WRITE`).
> - **Tool Sandboxing:** Currently, tools are compiled into the binary. True WASM-based sandboxing would introduce significant complexity. Do we want to start with a Rust-based trait system (logical sandboxing) and move to WASM later, or implement WASM/sandbox boundaries immediately?

## Open Questions
> [!WARNING]
> - **Filesystem Restrictions:** Should the `FileSystemTool` initially be restricted to a specific safe directory, or can it read arbitrary paths provided the `READ_ONLY` permission is granted?
> - **Permission Flow:** How are permissions granted? Should we use a configuration file (`permissions.toml`) or hardcode safety checks for this phase?

## Proposed Changes

### `shared-types`
Extend the existing `Tool` trait to include robust permission checks and metadata.

#### [MODIFY] [shared-types/src/lib.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/shared-types/src/lib.rs)
- Define `PermissionFlag` enum (e.g., `ReadSystemInfo`, `ModifyProcesses`, `ReadFileSystem`).
- Add a `required_permissions() -> Vec<PermissionFlag>` method to the `Tool` trait.
- Update `execute()` signature to accept an `ExecutionContext` that carries the granted permissions.

### `tool-runtime`
Implement the core registry, execution environment, and the actual tools.

#### [MODIFY] [crates/tool-runtime/Cargo.toml](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/tool-runtime/Cargo.toml)
- Add dependencies for filesystem access and process management (or link to os-adapter traits).

#### [NEW] [crates/tool-runtime/src/registry.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/tool-runtime/src/registry.rs)
- Build a `ToolRegistry` that holds active tools.
- Implement methods to register tools and query available tools based on granted permissions.

#### [NEW] [crates/tool-runtime/src/sandbox.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/tool-runtime/src/sandbox.rs)
- Implement `ExecutionContext` which verifies tool permissions before execution.

#### [NEW] [crates/tool-runtime/src/tools/system_monitor.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/tool-runtime/src/tools/system_monitor.rs)
- `SystemMonitorTool`: Leverages `OsAdapter` to return system metrics.

#### [NEW] [crates/tool-runtime/src/tools/memory_optimizer.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/tool-runtime/src/tools/memory_optimizer.rs)
- `MemoryOptimizerTool`: Conceptual stub for memory management (read-only for now, suggests optimizations).

#### [NEW] [crates/tool-runtime/src/tools/process_manager.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/tool-runtime/src/tools/process_manager.rs)
- `ProcessManagerTool`: Lists processes. Killing processes will be stubbed and protected by a high-level permission flag.

#### [NEW] [crates/tool-runtime/src/tools/filesystem.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/tool-runtime/src/tools/filesystem.rs)
- `FileSystemTool`: Reads file metadata and safe content. Will explicitly deny any write requests.

#### [MODIFY] [crates/tool-runtime/src/tools/network_monitor.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/tool-runtime/src/tools/network_monitor.rs)
- Enhance the current placeholder to integrate with the permission system and OS adapter if needed.

### `core-engine`
Integrate the `tool-runtime` registry and provide configuration bindings.

#### [MODIFY] [crates/core-engine/src/main.rs](file:///home/isaiah/devspace/Systems/AI%20OS%20System%20Service/crates/core-engine/src/main.rs)
- Initialize `ToolRegistry` on startup.
- Load permissions from config and seed the `ExecutionContext`.

## Verification Plan

### Automated Tests
- Run `cargo test -p tool-runtime` to verify the `ToolRegistry` correctly restricts execution for tools without the proper `PermissionFlag`.
- Ensure all new tools implement the updated `Tool` trait cleanly.

### Manual Verification
- We will execute dummy requests through the `ToolRegistry` simulating an AI call to ensure permissions are checked before the tool logic fires.
- Ensure that `FileSystemTool` correctly rejects writes and `ProcessManagerTool` handles termination requests safely.
