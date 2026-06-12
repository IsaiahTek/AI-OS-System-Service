use async_trait::async_trait;
use shared_types::{Result, Tool};
use std::collections::HashMap;
use std::path::Path;
use tokio::fs;

pub struct FileSystemTool;

#[async_trait]
impl Tool for FileSystemTool {
    fn name(&self) -> &'static str {
        "file_system"
    }

    fn description(&self) -> &'static str {
        "Read-only file system operations. Actions: 'read_dir', 'read_file'"
    }

    async fn execute(&self, params: &HashMap<String, serde_json::Value>) -> Result<serde_json::Value> {
        let action = params.get("action").and_then(|v| v.as_str()).unwrap_or("");
        let path_str = params.get("path").and_then(|v| v.as_str()).unwrap_or(".");
        let path = Path::new(path_str);

        if action == "read_dir" {
            let mut entries = Vec::new();
            let mut dir = fs::read_dir(path).await?;
            while let Some(entry) = dir.next_entry().await? {
                entries.push(entry.file_name().to_string_lossy().into_owned());
            }
            return Ok(serde_json::json!({"files": entries}));
        } else if action == "read_file" {
            let content = fs::read_to_string(path).await?;
            return Ok(serde_json::json!({"content": content}));
        }

        Err(anyhow::anyhow!("Unsupported action: {}", action))
    }
}
