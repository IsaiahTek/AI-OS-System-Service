CORE ENGINE:
- Rust

AI ORCHESTRATION:
- Python (thin layer only)

LLM RUNTIME:
- llama.cpp (local)
- ONNX Runtime

IPC:
- gRPC (tonic in Rust)

MEMORY:
- SQLite (rusqlite)
- Vector DB (Qdrant / embedded)

PLUGINS:
- WASM (preferred)
- or Rust dynamic libs

OS ADAPTERS:
- Rust per platform

ANDROID BRIDGE:
- Kotlin + Rust (JNI)

DEPLOYMENT:
- systemd / launchd / Windows Service