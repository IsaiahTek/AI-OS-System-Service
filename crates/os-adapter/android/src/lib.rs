use async_trait::async_trait;
use shared_types::*;
use futures::stream::{self, BoxStream};
use futures::StreamExt;

pub struct AndroidAdapter;

impl AndroidAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl OsAdapter for AndroidAdapter {
    fn os_name(&self) -> &'static str {
        "Android"
    }

    async fn system_info(&self) -> Result<SystemInfo> {
        anyhow::bail!("Not implemented on Android yet")
    }

    async fn cpu_info(&self) -> Result<CpuInfo> {
        anyhow::bail!("Not implemented on Android yet")
    }

    async fn memory_info(&self) -> Result<MemoryInfo> {
        anyhow::bail!("Not implemented on Android yet")
    }

    async fn disk_info(&self) -> Result<Vec<DiskInfo>> {
        anyhow::bail!("Not implemented on Android yet")
    }

    async fn network_interfaces(&self) -> Result<Vec<NetworkInterfaceInfo>> {
        anyhow::bail!("Not implemented on Android yet")
    }

    async fn battery_info(&self) -> Result<Option<BatteryInfo>> {
        anyhow::bail!("Not implemented on Android yet")
    }

    async fn list_processes(&self) -> Result<Vec<ProcessInfo>> {
        anyhow::bail!("Not implemented on Android yet")
    }

    async fn subscribe_events(&self) -> Result<BoxStream<'static, SystemEvent>> {
        Ok(stream::empty().boxed())
    }
}
