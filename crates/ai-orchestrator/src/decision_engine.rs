use std::sync::Arc;
use shared_types::{Result, Intent};
use crate::provider::LlmProvider;
use tool_runtime::ToolRegistry;
use security::SecurityContext;
use serde_json::Value;

pub struct DecisionEngine {
    provider: Arc<dyn LlmProvider>,
    registry: Arc<ToolRegistry>,
}

impl DecisionEngine {
    pub fn new(provider: Arc<dyn LlmProvider>, registry: Arc<ToolRegistry>) -> Self {
        Self { provider, registry }
    }

    pub async fn execute_intent(&self, intent: &Intent, context: &SecurityContext) -> Result<(String, Value)> {
        let mut conversation_history = format!("Intent: \"{}\"\n", intent.name);
        let mut last_tool_name = String::new();
        let mut last_result = Value::Null;

        for step in 1..=3 { // Max 3 steps for the ReAct loop
            let prompt = format!(
                "You are an autonomous system decision engine. Based on the intent and previous tool outputs, decide which tool to execute next.\n\
                If the intent is fully resolved and no more actions are needed, output exactly: {{\"status\": \"done\"}}.\n\
                \n\
                Available tools and their required parameters:\n\
                - system_monitor: no parameters needed. parameters: {{}}\n\
                - network_monitor: no parameters needed. parameters: {{}}\n\
                - memory_optimizer: no parameters needed. parameters: {{}}. Returns a recommendation of what to do.\n\
                - process_manager: requires 'action' (\"kill\") and 'pid' (integer). Example: {{\"action\": \"kill\", \"pid\": 1234}}\n\
                - file_system: requires 'action' (\"read_dir\" or \"read_file\") and 'path' (string).\n\
                - lock_device: no parameters needed. parameters: {{}}\n\
                - alert_user: requires 'message' (string).\n\
                - track_location: no parameters needed.\n\
                \n\
                Rules:\n\
                - Output ONLY a raw JSON object, no markdown, no explanation.\n\
                - Always populate the 'parameters' field with the correct values based on the tool schema above.\n\
                \n\
                Output format if you want to run a tool:\n\
                {{\"tool_name\": \"<tool>\", \"parameters\": {{<key>: <value>}}}}\n\
                \n\
                Output format if you are finished:\n\
                {{\"status\": \"done\"}}\n\
                \n\
                Conversation History:\n\
                {}\n",
                conversation_history
            );

            let response = self.provider.generate(&prompt).await?;
            tracing::debug!("DecisionEngine raw LLM response (step {}): {}", step, response);

            let start = response.find('{').unwrap_or(0);
            let end = response.rfind('}').unwrap_or(response.len().saturating_sub(1)) + 1;
            if start >= end {
                return Err(anyhow::anyhow!("LLM returned no valid JSON. Raw response: {}", response));
            }
            let json_str = &response[start..end];

            let parsed: Value = serde_json::from_str(json_str)
                .map_err(|e| anyhow::anyhow!("Failed to parse decision JSON '{}': {}", json_str, e))?;

            if let Some(status) = parsed.get("status") {
                if status == "done" {
                    tracing::info!("DecisionEngine: Finished intent execution.");
                    break;
                }
            }

            let tool_name = parsed["tool_name"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("LLM did not return a tool_name or status done. Parsed: {}", parsed))?
                .to_string();

            let tool_params_obj = parsed["parameters"].as_object().cloned().unwrap_or_default();

            // Validate action is present for tools that require it
            if (tool_name == "file_system" || tool_name == "process_manager")
                && !tool_params_obj.contains_key("action")
            {
                return Err(anyhow::anyhow!(
                    "Tool '{}' requires an 'action' parameter but LLM returned: {}",
                    tool_name, parsed["parameters"]
                ));
            }

            let mut params_map = std::collections::HashMap::new();
            for (k, v) in tool_params_obj {
                params_map.insert(k, v.clone());
            }

            tracing::info!("DecisionEngine: executing tool '{}' with params {:?}", tool_name, params_map);

            let result = match self.registry.execute_tool(&tool_name, &params_map, context).await {
                Ok(res) => res,
                Err(e) => serde_json::json!({"error": e.to_string()}),
            };

            conversation_history.push_str(&format!(
                "Executed tool '{}' with params {:?}. Result: {}\n",
                tool_name, params_map, result
            ));

            last_tool_name = tool_name;
            last_result = result;
        }

        if last_tool_name.is_empty() {
            Ok(("none".to_string(), serde_json::json!({"status": "no actions taken"})))
        } else {
            Ok((last_tool_name, last_result))
        }
    }
}
