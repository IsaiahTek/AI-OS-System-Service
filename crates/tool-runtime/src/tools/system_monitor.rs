use async_trait::async_trait;
use shared_types::{Result, Tool};
use std::collections::HashMap;

pub struct SystemMonitorTool;

#[async_trait]
impl Tool for SystemMonitorTool {
    fn name(&self) -> &'static str {
        "system_monitor"
    }

    fn description(&self) -> &'static str {
        "Retrieves high-level system information."
    }

    async fn execute(&self, _params: &HashMap<String, serde_json::Value>) -> Result<serde_json::Value> {
        Ok(serde_json::json!({
            "status": "active",
            "message": "System monitoring is active."
        }))
    }
}
