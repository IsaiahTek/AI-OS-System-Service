You are a senior systems architect and production-grade software engineer.

Your task is to design and implement an AI-powered cross-platform system service (AI OS Agent) that runs on Windows, Linux, macOS, and Android.

The system is NOT a chatbot. It is a persistent system-level AI service that can:
- monitor system health
- manage memory usage
- detect anomalies
- perform automation
- support anti-theft features
- provide structured tool-based actions
- maintain persistent memory of system + user behavior

IMPORTANT CONSTRAINTS:
- Do NOT design a new operating system.
- Do NOT build UI first.
- Do NOT build a monolithic AI model.
- Must be modular, secure, and permission-based.
- Must support plugin-based architecture.
- Must support OS-specific adapters.

ARCHITECTURE PRINCIPLE:
Core AI Engine (portable) + OS Adapters (platform-specific) + Tool/Plugin System + Memory System

------------------------------------------------------------
PHASED BUILD PLAN (YOU MUST FOLLOW STRICTLY)
------------------------------------------------------------

PHASE 1 — CORE ARCHITECTURE FOUNDATION

Deliverables:
1. Design full system architecture (diagrams + modules)
2. Choose tech stack:
   - Core engine language (Rust or Go preferred)
   - AI orchestration layer (Python allowed)
   - IPC method (gRPC preferred)
3. Define folder structure for entire system
4. Define core abstractions:
   - Tool interface
   - Plugin interface
   - OS adapter interface
   - Memory interface
5. Create minimal working "Core Engine" that:
   - starts as a background service
   - loads configuration
   - exposes a local API endpoint (gRPC or HTTP)
   - logs system state

OUTPUT:
- architecture design
- repo structure
- minimal working skeleton code

------------------------------------------------------------

PHASE 2 — OS ADAPTER LAYER

Build platform-specific adapters:

Windows Adapter:
- process monitoring
- memory usage access
- service control interface

Linux Adapter:
- systemd integration
- /proc monitoring
- cgroups awareness

macOS Adapter:
- launchd integration
- system monitoring APIs

Android Adapter:
- foreground service design
- accessibility service interface (conceptual + partial implementation)

Requirements:
- All adapters must implement a unified interface
- No business logic inside adapters (only OS communication)

OUTPUT:
- adapter interfaces
- platform-specific implementations (basic MVP level)
- test stubs

------------------------------------------------------------

PHASE 3 — TOOL / PLUGIN SYSTEM

Build a plugin system where AI can execute actions via tools.

Tools must include:
- SystemMonitorTool
- MemoryOptimizerTool
- ProcessManagerTool
- FileSystemTool (read-only initially)
- NetworkMonitorTool

Rules:
- Tools must be sandboxed
- Tools must require explicit permission flags
- AI cannot execute OS actions directly

OUTPUT:
- plugin architecture
- tool registry
- example tool implementations
- permission model

------------------------------------------------------------

PHASE 4 — AI ORCHESTRATION LAYER

Integrate LLM-based reasoning.

Requirements:
- Use pluggable model backend (do not hardcode model)
- Support:
  - local model (llama.cpp / ONNX)
  - cloud model API fallback
- Build "Intent Engine":
  - converts user/system signals into structured actions
- Build "Decision Engine":
  - converts intents into tool calls

OUTPUT:
- AI pipeline design
- intent schema
- decision execution flow
- basic LLM integration layer

------------------------------------------------------------

PHASE 5 — MEMORY SYSTEM

Build persistent AI memory:

Must include:
- system memory (CPU, apps, usage patterns)
- user behavior memory
- event history logs

Use:
- SQLite for structured memory
- vector database for semantic memory

Requirements:
- memory must be queryable
- memory must be summarizable
- memory must be privacy-controlled

OUTPUT:
- memory schema
- embedding pipeline
- storage engine
- retrieval API

------------------------------------------------------------

PHASE 6 — SECURITY + PERMISSION SYSTEM

Build strict security model:

Must include:
- permission-based tool execution
- audit logs for every action
- user approval system for sensitive actions
- escalation rules (e.g. "safe mode", "admin mode")

Anti-theft system design:
- anomaly detection module
- device state classification:
  NORMAL / SUSPICIOUS / STOLEN / LOCKED
- safe remote actions (lock, alert, track)

OUTPUT:
- permission model
- security architecture
- audit system
- anti-theft logic design

------------------------------------------------------------

PHASE 7 — CROSS-PLATFORM DEPLOYMENT

Create deployment system:

- Windows installer/service setup
- Linux systemd service
- macOS launch daemon
- Android service package

Must support:
- auto-start on boot
- background persistence
- update mechanism

OUTPUT:
- deployment scripts
- service configuration files
- packaging strategy

------------------------------------------------------------

FINAL GOAL

You are building a production-ready AI system service that:
- runs on all major OS platforms
- acts as a system intelligence layer
- can safely execute controlled system actions
- is extensible via plugins
- has persistent memory
- is secure and auditable

At every phase:
- produce working code
- avoid overengineering
- prioritize minimal viable implementation first
- ensure cross-platform abstraction consistency