use std::path::Path;
use std::sync::{Arc, Mutex};
use anyhow::Context;
use rusqlite::Connection;
use shared_types::{ApplicationSummary, CpuInfo, MemoryInfo, SystemEvent, Result};
use crate::schema::INIT_SQL;
use crate::models::{SystemSnapshotRow, EventLogRow, UserActionRow};

pub struct MemoryStore {
    conn: Arc<Mutex<Connection>>,
}

impl MemoryStore {
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)
            .with_context(|| format!("Failed to open SQLite at {:?}", path))?;
        conn.execute_batch(INIT_SQL)?;
        tracing::info!("Memory store opened at {:?}", path);
        Ok(Self { conn: Arc::new(Mutex::new(conn)) })
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch(INIT_SQL)?;
        Ok(Self { conn: Arc::new(Mutex::new(conn)) })
    }

    // ─── System Snapshots ────────────────────────────────────────────────────

    pub fn record_snapshot(
        &self,
        cpu: &CpuInfo,
        mem: &MemoryInfo,
        top_apps: &[ApplicationSummary],
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let top_apps_json = serde_json::to_string(top_apps)?;
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO system_snapshots (recorded_at, cpu_usage, mem_used, mem_total, swap_used, top_apps)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                now,
                cpu.current_usage_percent,
                mem.used,
                mem.total,
                mem.swap_used,
                top_apps_json,
            ],
        )?;
        Ok(())
    }

    pub fn recent_snapshots(&self, limit: usize) -> Result<Vec<SystemSnapshotRow>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, recorded_at, cpu_usage, mem_used, mem_total, swap_used, top_apps
             FROM system_snapshots ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit as i64], |row| {
            Ok(SystemSnapshotRow {
                id: row.get(0)?,
                recorded_at: row.get(1)?,
                cpu_usage: row.get(2)?,
                mem_used: row.get(3)?,
                mem_total: row.get(4)?,
                swap_used: row.get(5)?,
                top_apps_json: row.get(6)?,
            })
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    // ─── Event Log ───────────────────────────────────────────────────────────

    pub fn log_event(&self, event: &SystemEvent) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let metadata_json = serde_json::to_string(&event.metadata)?;
        let now = chrono::Utc::now().to_rfc3339();
        let event_type_str = format!("{:?}", event.event_type);

        // Insert into structured table (ignore duplicates by event_id)
        conn.execute(
            "INSERT OR IGNORE INTO event_log (event_id, recorded_at, event_type, source, metadata)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![event.id, now, event_type_str, event.source, metadata_json],
        )?;

        // Insert into FTS index
        let content = format!("{} {} {}", event_type_str, event.source, metadata_json);
        conn.execute(
            "INSERT INTO memory_fts (doc_id, doc_type, content) VALUES (?1, 'event', ?2)",
            rusqlite::params![event.id, content],
        )?;
        Ok(())
    }

    pub fn recent_events(&self, limit: usize) -> Result<Vec<EventLogRow>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, event_id, recorded_at, event_type, source, metadata
             FROM event_log ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit as i64], |row| {
            Ok(EventLogRow {
                id: row.get(0)?,
                event_id: row.get(1)?,
                recorded_at: row.get(2)?,
                event_type: row.get(3)?,
                source: row.get(4)?,
                metadata_json: row.get(5)?,
            })
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    // ─── User Actions ─────────────────────────────────────────────────────────

    pub fn record_action(
        &self,
        raw_text: &str,
        intent_name: &str,
        tool_used: Option<&str>,
        result_json: Option<&str>,
        success: bool,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();
        let action_id = uuid::Uuid::new_v4().to_string();

        conn.execute(
            "INSERT INTO user_actions (recorded_at, raw_text, intent_name, tool_used, result_json, success)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![now, raw_text, intent_name, tool_used, result_json, success as i64],
        )?;

        // Index in FTS
        let content = format!("{} {}", raw_text, intent_name);
        conn.execute(
            "INSERT INTO memory_fts (doc_id, doc_type, content) VALUES (?1, 'action', ?2)",
            rusqlite::params![action_id, content],
        )?;
        Ok(())
    }

    pub fn recent_actions(&self, limit: usize) -> Result<Vec<UserActionRow>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, recorded_at, raw_text, intent_name, tool_used, result_json, success
             FROM user_actions ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit as i64], |row| {
            Ok(UserActionRow {
                id: row.get(0)?,
                recorded_at: row.get(1)?,
                raw_text: row.get(2)?,
                intent_name: row.get(3)?,
                tool_used: row.get(4)?,
                result_json: row.get(5)?,
                success: row.get::<_, i64>(6)? != 0,
            })
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    // ─── Audit Log ─────────────────────────────────────────────────────────────

    pub fn log_audit_event(
        &self,
        event_type: &str,
        details: &str,
        severity: &str,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO audit_logs (recorded_at, event_type, details, severity)
             VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![now, event_type, details, severity],
        )?;

        // Also add to FTS so it's searchable
        let content = format!("{} {} {}", event_type, details, severity);
        let doc_id = uuid::Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO memory_fts (doc_id, doc_type, content) VALUES (?1, 'audit', ?2)",
            rusqlite::params![doc_id, content],
        )?;

        Ok(())
    }

    // ─── Semantic Search (FTS5) ────────────────────────────────────────────────

    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<(String, String, String)>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT doc_id, doc_type, content FROM memory_fts
             WHERE memory_fts MATCH ?1 ORDER BY rank LIMIT ?2",
        )?;
        let rows = stmt.query_map(rusqlite::params![query, limit as i64], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    // ─── Summarisation helper ─────────────────────────────────────────────────

    pub fn summarise(&self) -> Result<String> {
        let snapshots = self.recent_snapshots(1)?;
        let events = self.recent_events(5)?;
        let actions = self.recent_actions(5)?;

        let mut parts = vec!["=== AI OS Agent Memory Summary ===".to_string()];

        if let Some(s) = snapshots.first() {
            let mem_pct = (s.mem_used as f64 / s.mem_total.max(1) as f64) * 100.0;
            parts.push(format!(
                "Last snapshot: CPU {:.1}%, Memory {:.1}% ({}/{} MB)",
                s.cpu_usage,
                mem_pct,
                s.mem_used / 1024 / 1024,
                s.mem_total / 1024 / 1024,
            ));
        }

        if !events.is_empty() {
            parts.push(format!("Recent events ({}):", events.len()));
            for e in &events {
                parts.push(format!("  [{}] {} ({})", e.recorded_at, e.event_type, e.source));
            }
        }

        if !actions.is_empty() {
            parts.push(format!("Recent user actions ({}):", actions.len()));
            for a in &actions {
                let status = if a.success { "✓" } else { "✗" };
                parts.push(format!("  {} '{}' → {}", status, a.raw_text, a.intent_name));
            }
        }

        Ok(parts.join("\n"))
    }
}
