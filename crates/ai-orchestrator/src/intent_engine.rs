use std::sync::Arc;
use shared_types::{Result, Intent};
use crate::provider::LlmProvider;
use serde_json::Value;

pub struct IntentEngine {
    provider: Arc<dyn LlmProvider>,
}

impl IntentEngine {
    pub fn new(provider: Arc<dyn LlmProvider>) -> Self {
        Self { provider }
    }

    pub async fn parse_intent(&self, raw_text: &str) -> Result<Intent> {
        let prompt = format!(
            "You are a system AI parser. Extract the user's intent into a strict JSON object. \
            Do not output any markdown or explanatory text, ONLY the JSON.\n\
            Format:\n\
            {{\n\
              \"name\": \"<intent_name>\",\n\
              \"parameters\": {{}}\n\
            }}\n\
            User Request: \"{}\"\n",
            raw_text
        );

        let response = self.provider.generate(&prompt).await?;
        
        // Very basic JSON extraction
        let start = response.find('{').unwrap_or(0);
        let end = response.rfind('}').unwrap_or(response.len() - 1) + 1;
        let json_str = &response[start..end];

        let parsed: Value = serde_json::from_str(json_str)
            .map_err(|e| anyhow::anyhow!("Failed to parse JSON from LLM: {}", e))?;

        let name = parsed["name"].as_str().unwrap_or("unknown").to_string();
        let parameters = parsed["parameters"].as_object()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .collect();

        Ok(Intent {
            name,
            parameters,
        })
    }
}
