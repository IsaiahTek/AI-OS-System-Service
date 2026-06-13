pub mod tools;

use async_trait::async_trait;
use security::{Permission, SecurityContext};
use shared_types::{Result, Tool};
use std::collections::HashMap;

pub struct SecureToolWrapper {
    inner: Box<dyn Tool>,
    required_permissions: Vec<Permission>,
    requires_approval: bool,
}

#[async_trait]
impl Tool for SecureToolWrapper {
    fn name(&self) -> &'static str {
        self.inner.name()
    }

    fn description(&self) -> &'static str {
        self.inner.description()
    }

    async fn execute(&self, params: &HashMap<String, serde_json::Value>) -> Result<serde_json::Value> {
        self.inner.execute(params).await
    }
}

pub struct ToolRegistry {
    tools: HashMap<String, SecureToolWrapper>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self {
            tools: HashMap::new(),
        }
    }

    pub fn register(&mut self, tool: Box<dyn Tool>, required_permissions: Vec<Permission>, requires_approval: bool) {
        let name = tool.name().to_string();
        self.tools.insert(
            name,
            SecureToolWrapper {
                inner: tool,
                required_permissions,
                requires_approval,
            },
        );
    }

    pub async fn execute_tool(
        &self,
        name: &str,
        params: &HashMap<String, serde_json::Value>,
        context: &SecurityContext,
    ) -> Result<serde_json::Value> {
        if let Some(wrapper) = self.tools.get(name) {
            for perm in &wrapper.required_permissions {
                if !context.has_permission(perm) {
                    return Err(anyhow::anyhow!(
                        "Security Exception: Missing required permission {:?}",
                        perm
                    ));
                }
            }
            if wrapper.requires_approval && !context.has_permission(&Permission::ApproveActions) {
                return Err(anyhow::anyhow!("ApprovalRequired: Tool {} requires explicit user approval.", name));
            }
            wrapper.inner.execute(params).await
        } else {
            Err(anyhow::anyhow!("Tool not found: {}", name))
        }
    }
}
