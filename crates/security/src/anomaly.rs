use shared_types::HealthSnapshot;
use crate::DeviceState;

pub struct AnomalyDetector;

impl AnomalyDetector {
    pub fn new() -> Self {
        Self
    }

    /// Evaluates a HealthSnapshot and returns a potential new DeviceState if anomalies are detected.
    pub fn evaluate_snapshot(&self, snapshot: &HealthSnapshot) -> Option<DeviceState> {
        // Rule 1: Extreme CPU usage could indicate a rogue process
        if snapshot.cpu_info.current_usage_percent > 95.0 {
            return Some(DeviceState::Suspicious);
        }

        // Rule 2: If memory usage is critically high (e.g. over 95%), flag as suspicious
        if snapshot.memory_info.total > 0 {
            let mem_usage_percent = (snapshot.memory_info.used as f64 / snapshot.memory_info.total as f64) * 100.0;
            if mem_usage_percent > 95.0 {
                return Some(DeviceState::Suspicious);
            }
        }

        // Return None if no rules triggered an escalation
        None
    }
}
