use async_trait::async_trait;
use shared_types::{Result, Tool};
use std::collections::HashMap;

pub struct NetworkMonitorTool;

#[async_trait]
impl Tool for NetworkMonitorTool {
    fn name(&self) -> &'static str {
        "network_monitor"
    }

    fn description(&self) -> &'static str {
        "Returns active network interfaces and basic connection status."
    }

    async fn execute(&self, _params: &HashMap<String, serde_json::Value>) -> Result<serde_json::Value> {
        Ok(serde_json::json!({
            "status": "active",
            "message": "Network monitoring tool placeholder"
        }))
    }
}
