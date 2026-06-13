use ipc::agent::agent_service_client::AgentServiceClient;
use ipc::agent::{
    StatusRequest, HealthSnapshotRequest, ExecuteToolRequest,
    QueryMemoryRequest, MemorySummaryRequest
};
use clap::{Parser, Subcommand};
use shared_types::HealthSnapshot;

#[derive(Parser)]
#[command(name = "agent")]
#[command(about = "AI OS Agent CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Status,
    System,
    Cpu,
    Memory,
    Disks,
    Network,
    Battery,
    Processes {
        #[arg(long)]
        raw: bool,
    },
    Top,
    Applications,
    Events,
    Snapshot,
    Tool {
        #[command(subcommand)]
        action: ToolCommands,
    },
    Intent {
        text: String,
    },
    MemorySearch {
        query: String,
        #[arg(long, default_value = "10")]
        limit: i32,
    },
    MemorySummary,
    Approve {
        action_id: String,
    },
}

#[derive(Subcommand)]
enum ToolCommands {
    Execute {
        name: String,
        params_json: String,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let mut client = AgentServiceClient::connect("http://[::1]:50051").await?;

    if let Commands::Status = &cli.command {
        let request = tonic::Request::new(StatusRequest {});
        let response = client.get_status(request).await?;
        let status = response.into_inner();
        println!("--- AI OS Agent Status ---");
        println!("OS Adapter : {}", status.os_name);
        println!("Uptime     : {} seconds", status.uptime);
        println!("Status     : {}", status.status);
        return Ok(());
    }

    if let Commands::Tool { action } = &cli.command {
        match action {
            ToolCommands::Execute { name, params_json } => {
                let request = tonic::Request::new(ExecuteToolRequest {
                    tool_name: name.clone(),
                    parameters_json: params_json.clone(),
                });
                let response = client.execute_tool(request).await?;
                let inner = response.into_inner();
                if inner.success {
                    println!("Execution Successful:\n{}", inner.result_json);
                } else {
                    eprintln!("Execution Failed:\n{}", inner.error_message);
                }
            }
        }
        return Ok(());
    }

    if let Commands::Intent { text } = &cli.command {
        let request = tonic::Request::new(ipc::agent::IntentRequest {
            intent_name: text.clone(),
            parameters_json: "{}".to_string(),
        });
        let response = client.send_intent(request).await?;
        let inner = response.into_inner();
        if inner.success {
            println!("Intent Processed Successfully:\n{}", inner.result_json);
        } else {
            eprintln!("Intent Processing Failed:\n{}", inner.result_json);
        }
        return Ok(());
    }

    if let Commands::MemorySearch { query, limit } = &cli.command {
        let request = tonic::Request::new(QueryMemoryRequest {
            query: query.clone(),
            limit: *limit,
        });
        let response = client.query_memory(request).await?;
        let inner = response.into_inner();
        println!("--- Memory Search Results ---");
        for r in inner.results {
            println!("[{}] (ID: {}): {}", r.doc_type, r.doc_id, r.content);
        }
        return Ok(());
    }

    if let Commands::MemorySummary = &cli.command {
        let request = tonic::Request::new(MemorySummaryRequest {});
        let response = client.get_memory_summary(request).await?;
        let inner = response.into_inner();
        println!("{}", inner.summary);
        return Ok(());
    }

    if let Commands::Approve { action_id } = &cli.command {
        let request = tonic::Request::new(ipc::agent::ApproveActionRequest {
            action_id: action_id.clone(),
        });
        let response = client.approve_action(request).await?;
        let inner = response.into_inner();
        if inner.success {
            println!("Approval Successful: {}", inner.message);
        } else {
            eprintln!("Approval Failed: {}", inner.message);
        }
        return Ok(());
    }

    let request = tonic::Request::new(HealthSnapshotRequest {});
    let response = client.get_health_snapshot(request).await?;
    let snapshot_json = response.into_inner().snapshot_json;
    
    let snapshot: HealthSnapshot = serde_json::from_str(&snapshot_json)?;

    match &cli.command {
        Commands::Status => {}
        Commands::Tool { .. } => {}
        Commands::Intent { .. } => {}
        Commands::MemorySearch { .. } => {}
        Commands::MemorySummary => {}
        Commands::Approve { .. } => {}
        Commands::System => {
            let sys = snapshot.system_info;
            println!("Hostname       : {}", sys.hostname);
            println!("OS Name        : {}", sys.os_name);
            println!("OS Version     : {}", sys.os_version);
            println!("Kernel         : {}", sys.kernel_version);
            println!("Architecture   : {}", sys.architecture);
            println!("Uptime         : {} s", sys.uptime);
        }
        Commands::Cpu => {
            let cpu = snapshot.cpu_info;
            println!("Model          : {}", cpu.model_name);
            println!("Vendor         : {}", cpu.vendor);
            println!("Cores/Threads  : {}/{}", cpu.core_count, cpu.thread_count);
            println!("Frequency      : {} MHz", cpu.frequency);
            println!("Current Usage  : {:.2}%", cpu.current_usage_percent);
        }
        Commands::Memory => {
            let mem = snapshot.memory_info;
            println!("Total Memory   : {} MB", mem.total / 1024 / 1024);
            println!("Available      : {} MB", mem.available / 1024 / 1024);
            println!("Used           : {} MB", mem.used / 1024 / 1024);
        }
        Commands::Disks => {
            println!("{:<20} {:<10} {:<15} {:<15} {:<10}", "MOUNT POINT", "FS", "TOTAL (GB)", "AVAIL (GB)", "USAGE");
            for disk in snapshot.disks {
                println!("{:<20} {:<10} {:<15.2} {:<15.2} {:.2}%", 
                    disk.mount_point, 
                    disk.filesystem, 
                    disk.total_space as f64 / 1e9, 
                    disk.available_space as f64 / 1e9, 
                    disk.usage_percent);
            }
        }
        Commands::Network => {
            for net in snapshot.network_interfaces {
                println!("{}: Rx: {} B, Tx: {} B, MAC: {}", 
                    net.interface_name, net.bytes_received, net.bytes_sent, net.mac_address);
            }
        }
        Commands::Battery => {
            if let Some(bat) = snapshot.battery_info {
                println!("Percentage     : {:.2}%", bat.percentage);
                println!("Charging       : {}", bat.charging);
            } else {
                println!("No battery detected.");
            }
        }
        Commands::Processes { raw } => {
            if *raw {
                for p in snapshot.top_processes {
                    println!("PID: {:<6} Name: {:<20} CPU: {:>5.1}% Mem: {:>10} B", p.pid, p.process_name, p.cpu_usage_percent, p.memory_usage_bytes);
                }
            } else {
                println!("{:<8} {:<25} {:<15} {:<15} {:<8}", "PID", "DISPLAY NAME", "CATEGORY", "USER", "CPU%");
                for p in snapshot.top_processes {
                    let user = p.user.unwrap_or_else(|| "unknown".to_string());
                    println!("{:<8} {:<25} {:<15?} {:<15} {:.1}%", p.pid, p.display_name, p.category, user, p.cpu_usage_percent);
                }
            }
        }
        Commands::Top => {
            println!("Top Memory Consumers:");
            for p in snapshot.top_processes.iter().take(10) {
                println!("{:<25} {:>10} MB", p.display_name, p.memory_usage_bytes / 1024 / 1024);
            }
        }
        Commands::Applications => {
            println!("{:<25} {:<10} {:<10} {:<15}", "APPLICATION", "PROCESSES", "CPU %", "MEMORY (MB)");
            for app in snapshot.top_applications {
                println!("{:<25} {:<10} {:<10.1} {:<15}", app.name, app.process_count, app.total_cpu_usage, app.total_memory_usage / 1024 / 1024);
            }
        }
        Commands::Events => {
            if snapshot.recent_events.is_empty() {
                println!("No recent events.");
            } else {
                for event in snapshot.recent_events {
                    println!("[{}] {:?} - {}", event.timestamp, event.event_type, event.source);
                }
            }
        }
        Commands::Snapshot => {
            println!("{}", serde_json::to_string_pretty(&snapshot)?);
        }
    }

    Ok(())
}
