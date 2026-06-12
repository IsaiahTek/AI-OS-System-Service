use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Permission {
    ReadSystem,
    KillProcess,
    ReadFile,
    OptimizeMemory,
    ReadNetwork,
}

#[derive(Debug, Clone)]
pub struct SecurityContext {
    pub granted_permissions: HashSet<Permission>,
}

impl SecurityContext {
    pub fn new() -> Self {
        Self {
            granted_permissions: HashSet::new(),
        }
    }

    pub fn with_permissions(permissions: Vec<Permission>) -> Self {
        let mut set = HashSet::new();
        for p in permissions {
            set.insert(p);
        }
        Self {
            granted_permissions: set,
        }
    }

    pub fn admin() -> Self {
        Self::with_permissions(vec![
            Permission::ReadSystem,
            Permission::KillProcess,
            Permission::ReadFile,
            Permission::OptimizeMemory,
            Permission::ReadNetwork,
        ])
    }

    pub fn ai_default() -> Self {
        Self::with_permissions(vec![
            Permission::ReadSystem,
            Permission::ReadNetwork,
        ])
    }

    pub fn has_permission(&self, permission: &Permission) -> bool {
        self.granted_permissions.contains(permission)
    }
}
