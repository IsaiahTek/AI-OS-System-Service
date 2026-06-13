use async_trait::async_trait;
use shared_types::Result;
use serde_json::Value;

#[async_trait]
pub trait LlmProvider: Send + Sync {
    async fn generate(&self, prompt: &str) -> Result<String>;
}

pub struct OllamaProvider {
    pub endpoint: String,
    pub model: String,
}

impl OllamaProvider {
    pub fn new(endpoint: &str, model: &str) -> Self {
        Self {
            endpoint: endpoint.to_string(),
            model: model.to_string(),
        }
    }
}

#[async_trait]
impl LlmProvider for OllamaProvider {
    async fn generate(&self, prompt: &str) -> Result<String> {
        let client = reqwest::Client::new();
        
        let body = serde_json::json!({
            "model": self.model,
            "prompt": prompt,
            "stream": false
        });

        let url = format!("{}/api/generate", self.endpoint);
        let res = client.post(&url)
            .json(&body)
            .send()
            .await?;

        if !res.status().is_success() {
            let status = res.status();
            let error_text = res.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!("Ollama API Error ({}): {}", status, error_text));
        }

        let json: Value = res.json().await?;
        let response_text = json["response"].as_str().unwrap_or("").to_string();
        Ok(response_text)
    }
}
