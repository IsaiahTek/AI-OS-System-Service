use async_trait::async_trait;
use shared_types::{Result, Tool};
use std::collections::HashMap;
use sysinfo::System;

pub struct MemoryOptimizerTool;

#[async_trait]
impl Tool for MemoryOptimizerTool {
    fn name(&self) -> &'static str {
        "memory_optimizer"
    }

    fn description(&self) -> &'static str {
        "Analyzes system memory and recommends processes to terminate."
    }

    async fn execute(&self, _params: &HashMap<String, serde_json::Value>) -> Result<serde_json::Value> {
        let mut sys = System::new_all();
        sys.refresh_all();

        let mut top_process: Option<(&sysinfo::Pid, &sysinfo::Process)> = None;
        let mut max_memory = 0;

        for (pid, process) in sys.processes() {
            // Very basic safety: ignore our own process and very low PIDs
            if pid.as_u32() < 1000 || process.name().contains("core-engine") || process.name().contains("cli") {
                continue;
            }

            let mem = process.memory();
            if mem > max_memory {
                max_memory = mem;
                top_process = Some((pid, process));
            }
        }

        if let Some((pid, process)) = top_process {
            let memory_mb = max_memory / 1024 / 1024;
            Ok(serde_json::json!({
                "recommendation": {
                    "action": "kill",
                    "pid": pid.as_u32(),
                    "display_name": process.name(),
                    "reason": format!("Consuming {} MB of memory in background.", memory_mb)
                }
            }))
        } else {
            Ok(serde_json::json!({
                "recommendation": null,
                "message": "No obvious memory hogs found."
            }))
        }
    }
}
