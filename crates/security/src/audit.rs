use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub timestamp: String,
    pub event_type: String,
    pub details: String,
    pub severity: String,
}

pub trait AuditLogger: Send + Sync {
    fn log_security_event(&self, event_type: &str, details: &str, severity: &str) -> anyhow::Result<()>;
}
