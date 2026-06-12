ai-os-agent/
│
├── crates/
│   ├── core-engine/          # main daemon (ENTRY POINT)
│   ├── ai-orchestrator/      # LLM + intent routing
│   ├── tool-runtime/         # plugin system + execution
│   ├── memory/               # SQLite + vector memory
│   ├── security/             # permissions + audit logs
│   ├── os-adapter/
│   │     ├── windows/
│   │     ├── linux/
│   │     ├── macos/
│   │     └── android/
│   ├── ipc/                  # gRPC / internal messaging
│   └── shared-types/         # global structs/enums
│
├── plugins/                 # WASM plugins (optional)
│
├── configs/
│
├── runtime/
│   ├── service-manager/     # systemd / launchd / windows service logic
│   └── bootstrap/
│
├── cli/                     # developer/debug CLI
├── api/                     # optional local API gateway
│
├── Cargo.toml (workspace)
└── README.md