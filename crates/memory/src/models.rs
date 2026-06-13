use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSnapshotRow {
    pub id: i64,
    pub recorded_at: String,
    pub cpu_usage: f64,
    pub mem_used: i64,
    pub mem_total: i64,
    pub swap_used: i64,
    pub top_apps_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventLogRow {
    pub id: i64,
    pub event_id: String,
    pub recorded_at: String,
    pub event_type: String,
    pub source: String,
    pub metadata_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserActionRow {
    pub id: i64,
    pub recorded_at: String,
    pub raw_text: String,
    pub intent_name: String,
    pub tool_used: Option<String>,
    pub result_json: Option<String>,
    pub success: bool,
}
