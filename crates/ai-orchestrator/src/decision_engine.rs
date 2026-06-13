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
        let prompt = format!(
            "You are a system decision engine. Based on the intent, decide which tool to execute.\n\
            \n\
            Available tools and their required parameters:\n\
            - system_monitor: no parameters needed. parameters: {{}}\n\
            - network_monitor: no parameters needed. parameters: {{}}\n\
            - memory_optimizer: no parameters needed. parameters: {{}}\n\
            - process_manager: requires 'action' (\"kill\") and 'pid' (integer). Example: {{\"action\": \"kill\", \"pid\": 1234}}\n\
            - file_system: requires 'action' (\"read_dir\" or \"read_file\") and 'path' (string). Example: {{\"action\": \"read_dir\", \"path\": \".\"}}\n\
            \n\
            Rules:\n\
            - Output ONLY a raw JSON object, no markdown, no explanation.\n\
            - Always populate the 'parameters' field with the correct values based on the tool schema above.\n\
            - For file_system, always include both 'action' and 'path'.\n\
            - For process_manager, always include both 'action' and 'pid'.\n\
            \n\
            Output format:\n\
            {{\"tool_name\": \"<tool>\", \"parameters\": {{<key>: <value>}}}}\n\
            \n\
            Intent: \"{}\"\n",
            intent.name
        );

        let response = self.provider.generate(&prompt).await?;
        tracing::debug!("DecisionEngine raw LLM response: {}", response);

        let start = response.find('{').unwrap_or(0);
        let end = response.rfind('}').unwrap_or(response.len().saturating_sub(1)) + 1;
        if start >= end {
            return Err(anyhow::anyhow!("LLM returned no valid JSON. Raw response: {}", response));
        }
        let json_str = &response[start..end];

        let parsed: Value = serde_json::from_str(json_str)
            .map_err(|e| anyhow::anyhow!("Failed to parse decision JSON '{}': {}", json_str, e))?;

        let tool_name = parsed["tool_name"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("LLM did not return a tool_name. Parsed: {}", parsed))?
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
            params_map.insert(k, v);
        }

        tracing::info!("DecisionEngine: executing tool '{}' with params {:?}", tool_name, params_map);

        let result = self.registry.execute_tool(&tool_name, &params_map, context).await?;
        Ok((tool_name, result))
    }
}
