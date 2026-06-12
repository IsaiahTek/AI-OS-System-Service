use async_trait::async_trait;
use shared_types::*;
use sysinfo::{System, Users};
use std::sync::Mutex;
use futures::stream::{self, BoxStream};
use futures::StreamExt;

pub struct LinuxAdapter {
    system: Mutex<System>,
}

impl LinuxAdapter {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        Self {
            system: Mutex::new(sys),
        }
    }
}

fn map_status(s: sysinfo::ProcessStatus) -> ProcessStatus {
    match s {
        sysinfo::ProcessStatus::Run => ProcessStatus::Run,
        sysinfo::ProcessStatus::Sleep => ProcessStatus::Sleep,
        sysinfo::ProcessStatus::Idle => ProcessStatus::Idle,
        sysinfo::ProcessStatus::Zombie => ProcessStatus::Zombie,
        sysinfo::ProcessStatus::Tracing => ProcessStatus::Tracing,
        sysinfo::ProcessStatus::Dead => ProcessStatus::Dead,
        sysinfo::ProcessStatus::Wakekill => ProcessStatus::Wakekill,
        sysinfo::ProcessStatus::Waking => ProcessStatus::Waking,
        sysinfo::ProcessStatus::Parked => ProcessStatus::Parked,
        sysinfo::ProcessStatus::LockBlocked => ProcessStatus::LockBlocked,
        sysinfo::ProcessStatus::UninterruptibleDiskSleep => ProcessStatus::UninterruptibleDiskSleep,
        sysinfo::ProcessStatus::Stop => ProcessStatus::Stop,
        sysinfo::ProcessStatus::Unknown(x) => ProcessStatus::Unknown(x),
    }
}

#[async_trait]
impl OsAdapter for LinuxAdapter {
    fn os_name(&self) -> &'static str {
        "Linux"
    }

    async fn system_info(&self) -> Result<SystemInfo> {
        let sys = self.system.lock().unwrap();
        Ok(SystemInfo {
            hostname: System::host_name().unwrap_or_default(),
            os_name: System::name().unwrap_or_default(),
            os_version: System::os_version().unwrap_or_default(),
            kernel_version: System::kernel_version().unwrap_or_default(),
            architecture: std::env::consts::ARCH.to_string(),
            cpu_count: sys.cpus().len() as u32,
            total_memory: sys.total_memory(),
            available_memory: sys.available_memory(),
            uptime: System::uptime(),
            boot_time: System::boot_time(),
        })
    }

    async fn cpu_info(&self) -> Result<CpuInfo> {
        let mut sys = self.system.lock().unwrap();
        sys.refresh_cpu();
        let cpus = sys.cpus();
        let global_cpu = sys.global_cpu_info();
        Ok(CpuInfo {
            model_name: global_cpu.brand().to_string(),
            vendor: global_cpu.vendor_id().to_string(),
            frequency: global_cpu.frequency(),
            core_count: sys.physical_core_count().unwrap_or(cpus.len()) as u32,
            thread_count: cpus.len() as u32,
            current_usage_percent: global_cpu.cpu_usage(),
        })
    }

    async fn memory_info(&self) -> Result<MemoryInfo> {
        let mut sys = self.system.lock().unwrap();
        sys.refresh_memory();
        Ok(MemoryInfo {
            total: sys.total_memory(),
            available: sys.available_memory(),
            used: sys.used_memory(),
            swap_total: sys.total_swap(),
            swap_used: sys.used_swap(),
        })
    }

    async fn disk_info(&self) -> Result<Vec<DiskInfo>> {
        let disks = sysinfo::Disks::new_with_refreshed_list();
        
        let mut out = Vec::new();
        for disk in disks.list() {
            let total = disk.total_space();
            let available = disk.available_space();
            let usage_percent = if total > 0 {
                ((total - available) as f32 / total as f32) * 100.0
            } else {
                0.0
            };
            
            out.push(DiskInfo {
                mount_point: disk.mount_point().to_string_lossy().into_owned(),
                filesystem: disk.file_system().to_string_lossy().into_owned(),
                total_space: total,
                available_space: available,
                usage_percent,
            });
        }
        Ok(out)
    }

    async fn network_interfaces(&self) -> Result<Vec<NetworkInterfaceInfo>> {
        let networks = sysinfo::Networks::new_with_refreshed_list();
        
        let mut nets = Vec::new();
        for (name, data) in networks.list() {
            nets.push(NetworkInterfaceInfo {
                interface_name: name.to_string(),
                ipv4_addresses: vec![], 
                ipv6_addresses: vec![],
                mac_address: data.mac_address().to_string(),
                bytes_received: data.total_received(),
                bytes_sent: data.total_transmitted(),
            });
        }
        Ok(nets)
    }

    async fn battery_info(&self) -> Result<Option<BatteryInfo>> {
        Ok(None)
    }

    async fn list_processes(&self) -> Result<Vec<ProcessInfo>> {
        let mut sys = self.system.lock().unwrap();
        sys.refresh_processes();
        
        let mut procs = Vec::new();
        let users = Users::new_with_refreshed_list();
        for (pid, process) in sys.processes() {
            let user = process.user_id().and_then(|uid| users.get_user_by_id(uid)).map(|u| u.name().to_string());
            procs.push(ProcessInfo {
                pid: pid.as_u32(),
                parent_pid: process.parent().map(|p| p.as_u32()),
                process_name: process.name().to_string(),
                display_name: process.name().to_string(), // Overridden by intelligence
                executable_path: process.exe().map(|p| p.to_string_lossy().into_owned()),
                command_line: process.cmd().join(" "),
                cpu_usage_percent: process.cpu_usage(),
                memory_usage_bytes: process.memory(),
                start_time: process.start_time(),
                status: map_status(process.status()),
                user,
                category: ProcessCategory::Unknown, // Overridden by intelligence
            });
        }
        Ok(procs)
    }

    async fn subscribe_events(&self) -> Result<BoxStream<'static, SystemEvent>> {
        Ok(stream::empty().boxed())
    }
}
