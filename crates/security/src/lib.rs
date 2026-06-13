pub mod anomaly;
pub mod audit;

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Permission {
    ReadSystem,
    KillProcess,
    ReadFile,
    OptimizeMemory,
    ReadNetwork,
    LockDevice,
    TrackDevice,
    IssueAlert,
    ApproveActions,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceState {
    Normal,
    Suspicious,
    Stolen,
    Locked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EscalationLevel {
    SafeMode,
    User,
    Admin,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityContext {
    pub granted_permissions: HashSet<Permission>,
    pub device_state: DeviceState,
    pub escalation_level: EscalationLevel,
}

impl SecurityContext {
    pub fn new() -> Self {
        Self {
            granted_permissions: HashSet::new(),
            device_state: DeviceState::Normal,
            escalation_level: EscalationLevel::User,
        }
    }

    pub fn with_permissions(permissions: Vec<Permission>, level: EscalationLevel) -> Self {
        let mut set = HashSet::new();
        for p in permissions {
            set.insert(p);
        }
        Self {
            granted_permissions: set,
            device_state: DeviceState::Normal,
            escalation_level: level,
        }
    }

    pub fn admin() -> Self {
        Self::with_permissions(vec![
            Permission::ReadSystem,
            Permission::KillProcess,
            Permission::ReadFile,
            Permission::OptimizeMemory,
            Permission::ReadNetwork,
            Permission::LockDevice,
            Permission::TrackDevice,
            Permission::IssueAlert,
            Permission::ApproveActions,
        ], EscalationLevel::Admin)
    }

    pub fn ai_default() -> Self {
        Self::with_permissions(vec![
            Permission::ReadSystem,
            Permission::ReadNetwork,
        ], EscalationLevel::SafeMode)
    }

    pub fn has_permission(&self, permission: &Permission) -> bool {
        self.granted_permissions.contains(permission)
    }

    pub fn escalate(&mut self, new_level: EscalationLevel) {
        self.escalation_level = new_level;
    }

    pub fn set_device_state(&mut self, new_state: DeviceState) {
        self.device_state = new_state;
    }
}
