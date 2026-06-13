pub mod provider;
pub mod intent_engine;
pub mod decision_engine;

use std::sync::Arc;
pub use provider::{LlmProvider, OllamaProvider};
use intent_engine::IntentEngine;
use decision_engine::DecisionEngine;
use tool_runtime::ToolRegistry;
use security::SecurityContext;
use shared_types::Result;
use serde_json::Value;

pub struct Orchestrator {
    intent_engine: IntentEngine,
    decision_engine: DecisionEngine,
}

impl Orchestrator {
    pub fn new(provider: Arc<dyn LlmProvider>, registry: Arc<ToolRegistry>) -> Self {
        Self {
            intent_engine: IntentEngine::new(provider.clone()),
            decision_engine: DecisionEngine::new(provider, registry),
        }
    }

    pub async fn process_signal(&self, raw_text: &str, context: &SecurityContext) -> Result<(String, String, Value)> {
        let intent = self.intent_engine.parse_intent(raw_text).await?;
        let (tool_name, result) = self.decision_engine.execute_intent(&intent, context).await?;
        Ok((intent.name, tool_name, result))
    }
}
