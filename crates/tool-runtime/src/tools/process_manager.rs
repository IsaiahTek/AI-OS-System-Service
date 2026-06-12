use async_trait::async_trait;
use shared_types::{Result, Tool};
use std::collections::HashMap;
use sysinfo::System;

pub struct ProcessManagerTool;

#[async_trait]
impl Tool for ProcessManagerTool {
    fn name(&self) -> &'static str {
        "process_manager"
    }

    fn description(&self) -> &'static str {
        "Manages OS processes. Supports 'kill' action."
    }

    async fn execute(&self, params: &HashMap<String, serde_json::Value>) -> Result<serde_json::Value> {
        let action = params.get("action").and_then(|v| v.as_str()).unwrap_or("");
        
        if action == "kill" {
            let pid = params.get("pid").and_then(|v| v.as_u64());
            if let Some(pid_u64) = pid {
                let mut sys = System::new();
                sys.refresh_processes();
                
                let pid_sys = sysinfo::Pid::from_u32(pid_u64 as u32);
                if let Some(process) = sys.process(pid_sys) {
                    process.kill();
                    return Ok(serde_json::json!({"success": true, "message": format!("Killed process {}", pid_u64)}));
                } else {
                    return Ok(serde_json::json!({"success": false, "message": "Process not found"}));
                }
            } else {
                return Err(anyhow::anyhow!("Missing 'pid' parameter"));
            }
        }
        
        Err(anyhow::anyhow!("Unsupported action: {}", action))
    }
}
