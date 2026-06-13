pub mod intelligence;

use ipc::agent::agent_service_server::{AgentService, AgentServiceServer};
use ipc::agent::{
    IntentRequest, IntentResponse, StatusRequest, StatusResponse, 
    HealthSnapshotRequest, HealthSnapshotResponse, ExecuteToolRequest, ExecuteToolResponse
};
use tonic::{transport::Server, Request, Response, Status};
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;
use std::time::SystemTime;
use shared_types::{OsAdapter, HealthSnapshot};
use std::sync::Arc;

use security::{Permission, SecurityContext};
use tool_runtime::ToolRegistry;
use tool_runtime::tools::{
    system_monitor::SystemMonitorTool,
    process_manager::ProcessManagerTool,
    file_system::FileSystemTool,
    network_monitor::NetworkMonitorTool,
    memory_optimizer::MemoryOptimizerTool,
};
use ai_orchestrator::{Orchestrator, OllamaProvider};

#[cfg(target_os = "linux")]
use os_adapter_linux::LinuxAdapter as CurrentAdapter;

#[cfg(target_os = "windows")]
use os_adapter_windows::WindowsAdapter as CurrentAdapter;

#[cfg(target_os = "macos")]
use os_adapter_macos::MacosAdapter as CurrentAdapter;

#[cfg(target_os = "android")]
use os_adapter_android::AndroidAdapter as CurrentAdapter;

pub struct DaemonAgent {
    start_time: Option<SystemTime>,
    adapter: Arc<dyn OsAdapter>,
    tool_registry: Arc<ToolRegistry>,
    context: SecurityContext, // Temporarily hold admin context for testing
    orchestrator: Arc<Orchestrator>,
}

impl DaemonAgent {
    pub fn new() -> Self {
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(SystemMonitorTool), vec![Permission::ReadSystem]);
        registry.register(Box::new(ProcessManagerTool), vec![Permission::KillProcess]);
        registry.register(Box::new(FileSystemTool), vec![Permission::ReadFile]);
        registry.register(Box::new(NetworkMonitorTool), vec![Permission::ReadNetwork]);
        registry.register(Box::new(MemoryOptimizerTool), vec![Permission::OptimizeMemory]);

        let registry_arc = Arc::new(registry);
        
        let provider = Arc::new(OllamaProvider::new("http://localhost:11434", "llama3.1:latest"));
        let orchestrator = Arc::new(Orchestrator::new(provider, registry_arc.clone()));

        Self {
            start_time: Some(SystemTime::now()),
            adapter: Arc::new(CurrentAdapter::new()),
            tool_registry: registry_arc,
            context: SecurityContext::admin(),
            orchestrator,
        }
    }
}

#[tonic::async_trait]
impl AgentService for DaemonAgent {
    async fn get_status(
        &self,
        _request: Request<StatusRequest>,
    ) -> Result<Response<StatusResponse>, Status> {
        let uptime = if let Some(start) = self.start_time {
            start.elapsed().unwrap_or_default().as_secs().to_string()
        } else {
            "unknown".to_string()
        };

        let mem = self.adapter.memory_info().await.map(|m| m.used).unwrap_or(0);
        let procs = self.adapter.list_processes().await.map(|p| p.len()).unwrap_or(0);

        let status_str = format!("running (Mem: {} KB, Procs: {})", mem / 1024, procs);

        Ok(Response::new(StatusResponse {
            status: status_str,
            uptime,
            os_name: self.adapter.os_name().to_string(),
        }))
    }

    async fn send_intent(
        &self,
        request: Request<IntentRequest>,
    ) -> Result<Response<IntentResponse>, Status> {
        let req = request.into_inner();
        info!("Received intent text: {}", req.intent_name);
        
        match self.orchestrator.process_signal(&req.intent_name, &self.context).await {
            Ok(result) => {
                Ok(Response::new(IntentResponse {
                    success: true,
                    result_json: result.to_string(),
                }))
            }
            Err(e) => {
                Ok(Response::new(IntentResponse {
                    success: false,
                    result_json: format!("{{\"error\": \"{}\"}}", e),
                }))
            }
        }
    }

    async fn get_health_snapshot(
        &self,
        _request: Request<HealthSnapshotRequest>,
    ) -> Result<Response<HealthSnapshotResponse>, Status> {
        let system_info = self.adapter.system_info().await.map_err(|e| Status::internal(e.to_string()))?;
        let cpu_info = self.adapter.cpu_info().await.map_err(|e| Status::internal(e.to_string()))?;
        let memory_info = self.adapter.memory_info().await.map_err(|e| Status::internal(e.to_string()))?;
        let disks = self.adapter.disk_info().await.map_err(|e| Status::internal(e.to_string()))?;
        let network = self.adapter.network_interfaces().await.map_err(|e| Status::internal(e.to_string()))?;
        let battery = self.adapter.battery_info().await.unwrap_or(None);
        let mut raw_processes = self.adapter.list_processes().await.map_err(|e| Status::internal(e.to_string()))?;

        for p in raw_processes.iter_mut() {
            let enriched = intelligence::enrich_process(p.clone());
            *p = enriched;
        }

        let top_applications = intelligence::build_application_summaries(&raw_processes);
        intelligence::top_processes_by_memory(&mut raw_processes);
        raw_processes.truncate(50); 

        let snapshot = HealthSnapshot {
            system_info,
            cpu_info,
            memory_info,
            disks,
            network_interfaces: network,
            battery_info: battery,
            top_processes: raw_processes,
            top_applications,
            recent_events: vec![],
        };

        let snapshot_json = serde_json::to_string(&snapshot).map_err(|e| Status::internal(e.to_string()))?;

        Ok(Response::new(HealthSnapshotResponse {
            snapshot_json,
        }))
    }

    async fn execute_tool(
        &self,
        request: Request<ExecuteToolRequest>,
    ) -> Result<Response<ExecuteToolResponse>, Status> {
        let req = request.into_inner();
        info!("Executing tool: {}", req.tool_name);

        let params: std::collections::HashMap<String, serde_json::Value> = 
            serde_json::from_str(&req.parameters_json).unwrap_or_default();

        match self.tool_registry.execute_tool(&req.tool_name, &params, &self.context).await {
            Ok(result) => {
                Ok(Response::new(ExecuteToolResponse {
                    success: true,
                    result_json: result.to_string(),
                    error_message: "".to_string(),
                }))
            }
            Err(e) => {
                Ok(Response::new(ExecuteToolResponse {
                    success: false,
                    result_json: "".to_string(),
                    error_message: e.to_string(),
                }))
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)
        .expect("setting default subscriber failed");

    info!("Starting AI OS Agent core engine daemon...");

    let addr = "[::1]:50051".parse()?;
    let agent = DaemonAgent::new();

    info!("Agent listening on gRPC at {}", addr);

    Server::builder()
        .add_service(AgentServiceServer::new(agent))
        .serve(addr)
        .await?;

    Ok(())
}
