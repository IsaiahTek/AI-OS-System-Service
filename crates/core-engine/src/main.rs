pub mod intelligence;

use ipc::agent::agent_service_server::{AgentService, AgentServiceServer};
use ipc::agent::{
    IntentRequest, IntentResponse, StatusRequest, StatusResponse,
    HealthSnapshotRequest, HealthSnapshotResponse, ExecuteToolRequest, ExecuteToolResponse,
    QueryMemoryRequest, QueryMemoryResponse, MemorySummaryRequest, MemorySummaryResponse,
    MemoryResult,
};
use tonic::{transport::Server, Request, Response, Status};
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;
use std::time::SystemTime;
use shared_types::{OsAdapter, HealthSnapshot};
use std::sync::Arc;

use security::{Permission, SecurityContext};
use security::anomaly::AnomalyDetector;
use tool_runtime::ToolRegistry;
use tool_runtime::tools::{
    system_monitor::SystemMonitorTool,
    process_manager::ProcessManagerTool,
    file_system::FileSystemTool,
    network_monitor::NetworkMonitorTool,
    memory_optimizer::MemoryOptimizerTool,
    anti_theft::{LockDeviceTool, AlertTool, TrackLocationTool},
};
use ai_orchestrator::{Orchestrator, OllamaProvider};
use memory::MemoryStore;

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
    context: SecurityContext,
    orchestrator: Arc<Orchestrator>,
    memory: Arc<MemoryStore>,
}

impl DaemonAgent {
    pub fn new() -> Self {
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(SystemMonitorTool), vec![Permission::ReadSystem], false);
        registry.register(Box::new(ProcessManagerTool), vec![Permission::KillProcess], true); // process manager is sensitive
        registry.register(Box::new(FileSystemTool), vec![Permission::ReadFile], false);
        registry.register(Box::new(NetworkMonitorTool), vec![Permission::ReadNetwork], false);
        registry.register(Box::new(MemoryOptimizerTool), vec![Permission::OptimizeMemory], false);
        
        registry.register(Box::new(LockDeviceTool), vec![Permission::LockDevice], true); // requires approval
        registry.register(Box::new(AlertTool), vec![Permission::IssueAlert], false); // alert does not require approval
        registry.register(Box::new(TrackLocationTool), vec![Permission::TrackDevice], true); // requires approval

        let registry_arc = Arc::new(registry);

        let provider = Arc::new(OllamaProvider::new("http://localhost:11434", "llama3.1:latest"));
        let orchestrator = Arc::new(Orchestrator::new(provider, registry_arc.clone()));

        let home = std::env::var("HOME")
            .unwrap_or_else(|_| std::env::var("USERPROFILE").unwrap_or_else(|_| ".".to_string()));
        let memory_path = std::path::PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("ai-os-agent");
        std::fs::create_dir_all(&memory_path).ok();
        let memory = MemoryStore::open(&memory_path.join("memory.db"))
            .unwrap_or_else(|e| {
                tracing::warn!("Failed to open memory DB, falling back to in-memory: {}", e);
                MemoryStore::open_in_memory().unwrap()
            });

        let adapter_arc: Arc<dyn OsAdapter> = Arc::new(CurrentAdapter::new());
        let memory_arc = Arc::new(memory);

        let adapter_clone = adapter_arc.clone();
        let memory_clone = memory_arc.clone();
        let detector = Arc::new(AnomalyDetector::new());

        tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(10));
            loop {
                interval.tick().await;
                if let Ok(system_info) = adapter_clone.system_info().await {
                    if let Ok(cpu_info) = adapter_clone.cpu_info().await {
                        if let Ok(memory_info) = adapter_clone.memory_info().await {
                            let snapshot = HealthSnapshot {
                                system_info,
                                cpu_info,
                                memory_info,
                                disks: vec![],
                                network_interfaces: vec![],
                                battery_info: None,
                                top_processes: vec![],
                                top_applications: vec![],
                                recent_events: vec![],
                            };
                            if let Some(new_state) = detector.evaluate_snapshot(&snapshot) {
                                memory_clone.log_audit_event(
                                    "AnomalyDetected", 
                                    &format!("State escalated to {:?}", new_state), 
                                    "High"
                                ).ok();
                            }
                        }
                    }
                }
            }
        });

        Self {
            start_time: Some(SystemTime::now()),
            adapter: adapter_arc,
            tool_registry: registry_arc,
            context: SecurityContext::admin(),
            orchestrator,
            memory: memory_arc,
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
            Ok((intent_name, tool_used, result)) => {
                let result_str = result.to_string();
                // Record successful user action in memory
                self.memory.record_action(
                    &req.intent_name,
                    &intent_name,
                    Some(&tool_used),
                    Some(&result_str),
                    true,
                ).ok();
                Ok(Response::new(IntentResponse {
                    success: true,
                    result_json: result_str,
                }))
            }
            Err(e) => {
                self.memory.record_action(&req.intent_name, "unknown", None, None, false).ok();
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

        // Record snapshot into persistent memory
        self.memory.record_snapshot(&snapshot.cpu_info, &snapshot.memory_info, &snapshot.top_applications).ok();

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

    async fn query_memory(
        &self,
        request: Request<QueryMemoryRequest>,
    ) -> Result<Response<QueryMemoryResponse>, Status> {
        let req = request.into_inner();
        let limit = if req.limit <= 0 { 10 } else { req.limit as usize };
        match self.memory.search(&req.query, limit) {
            Ok(results) => {
                let proto_results = results.into_iter().map(|(doc_id, doc_type, content)| MemoryResult {
                    doc_id,
                    doc_type,
                    content,
                }).collect();
                Ok(Response::new(QueryMemoryResponse { results: proto_results }))
            }
            Err(e) => Err(Status::internal(e.to_string())),
        }
    }

    async fn get_memory_summary(
        &self,
        _request: Request<MemorySummaryRequest>,
    ) -> Result<Response<MemorySummaryResponse>, Status> {
        match self.memory.summarise() {
            Ok(summary) => Ok(Response::new(MemorySummaryResponse { summary })),
            Err(e) => Err(Status::internal(e.to_string())),
        }
    }

    async fn approve_action(
        &self,
        request: Request<ipc::agent::ApproveActionRequest>,
    ) -> Result<Response<ipc::agent::ApproveActionResponse>, Status> {
        // Simple stub for approval system.
        // In reality, this would transition a pending intent in the memory store and execute it.
        let req = request.into_inner();
        info!("Approved action ID: {}", req.action_id);
        
        self.memory.log_audit_event("Approval", &format!("Action {} approved", req.action_id), "High").ok();

        Ok(Response::new(ipc::agent::ApproveActionResponse {
            success: true,
            message: format!("Action {} approved.", req.action_id),
        }))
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
