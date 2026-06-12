use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use futures::stream::BoxStream;

pub type Result<T> = anyhow::Result<T>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub hostname: String,
    pub os_name: String,
    pub os_version: String,
    pub kernel_version: String,
    pub architecture: String,
    pub cpu_count: u32,
    pub total_memory: u64,
    pub available_memory: u64,
    pub uptime: u64,
    pub boot_time: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub model_name: String,
    pub vendor: String,
    pub frequency: u64,
    pub core_count: u32,
    pub thread_count: u32,
    pub current_usage_percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total: u64,
    pub available: u64,
    pub used: u64,
    pub swap_total: u64,
    pub swap_used: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskInfo {
    pub mount_point: String,
    pub filesystem: String,
    pub total_space: u64,
    pub available_space: u64,
    pub usage_percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInterfaceInfo {
    pub interface_name: String,
    pub ipv4_addresses: Vec<String>,
    pub ipv6_addresses: Vec<String>,
    pub mac_address: String,
    pub bytes_received: u64,
    pub bytes_sent: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatteryInfo {
    pub percentage: f32,
    pub charging: bool,
    pub health_status: String,
    pub estimated_remaining_time: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ProcessCategory {
    Browser,
    Editor,
    Database,
    Development,
    Terminal,
    Service,
    System,
    Multimedia,
    Networking,
    Security,
    Virtualization,
    Office,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ProcessStatus {
    Run,
    Sleep,
    Idle,
    Zombie,
    Tracing,
    Dead,
    Wakekill,
    Waking,
    Parked,
    LockBlocked,
    UninterruptibleDiskSleep,
    Stop,
    Unknown(u32),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub parent_pid: Option<u32>,
    pub process_name: String,
    pub display_name: String,
    pub executable_path: Option<String>,
    pub command_line: String,
    pub cpu_usage_percent: f32,
    pub memory_usage_bytes: u64,
    pub start_time: u64,
    pub status: ProcessStatus,
    pub user: Option<String>,
    pub category: ProcessCategory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessTree {
    pub root_pid: u32,
    pub display_name: String,
    pub child_processes: Vec<u32>,
    pub total_cpu_usage: f32,
    pub total_memory_usage: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationSummary {
    pub name: String,
    pub process_count: usize,
    pub total_cpu_usage: f32,
    pub total_memory_usage: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventType {
    ProcessStarted,
    ProcessExited,
    MemoryPressure,
    CpuSpike,
    BatteryLow,
    BatteryCharging,
    NetworkConnected,
    NetworkDisconnected,
    DiskSpaceLow,
    SystemSuspended,
    SystemResumed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemEvent {
    pub id: String,
    pub timestamp: u64,
    pub event_type: EventType,
    pub source: String,
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthSnapshot {
    pub system_info: SystemInfo,
    pub cpu_info: CpuInfo,
    pub memory_info: MemoryInfo,
    pub disks: Vec<DiskInfo>,
    pub network_interfaces: Vec<NetworkInterfaceInfo>,
    pub battery_info: Option<BatteryInfo>,
    pub top_processes: Vec<ProcessInfo>,
    pub top_applications: Vec<ApplicationSummary>,
    pub recent_events: Vec<SystemEvent>,
}

#[async_trait]
pub trait OsAdapter: Send + Sync {
    fn os_name(&self) -> &'static str;
    
    async fn system_info(&self) -> Result<SystemInfo>;
    async fn cpu_info(&self) -> Result<CpuInfo>;
    async fn memory_info(&self) -> Result<MemoryInfo>;
    async fn disk_info(&self) -> Result<Vec<DiskInfo>>;
    async fn network_interfaces(&self) -> Result<Vec<NetworkInterfaceInfo>>;
    async fn battery_info(&self) -> Result<Option<BatteryInfo>>;
    async fn list_processes(&self) -> Result<Vec<ProcessInfo>>;
    async fn subscribe_events(&self) -> Result<BoxStream<'static, SystemEvent>>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Intent {
    pub name: String,
    pub parameters: HashMap<String, serde_json::Value>,
}

#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    async fn execute(&self, params: &HashMap<String, serde_json::Value>) -> Result<serde_json::Value>;
}

pub trait Plugin: Send + Sync {
    fn name(&self) -> &'static str;
    fn version(&self) -> &'static str;
    fn register_tools(&self) -> Vec<Box<dyn Tool>>;
}

#[async_trait]
pub trait MemoryInterface: Send + Sync {
    async fn store_event(&self, event_type: &str, payload: &serde_json::Value) -> Result<()>;
    async fn retrieve_recent_events(&self, limit: usize) -> Result<Vec<serde_json::Value>>;
}
