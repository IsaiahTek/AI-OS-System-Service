use shared_types::{ApplicationSummary, ProcessCategory, ProcessInfo};
use std::collections::HashMap;

pub fn resolve_display_name(raw_name: &str) -> String {
    let lower = raw_name.to_lowercase();
    if lower.contains("chrome") {
        "Google Chrome".to_string()
    } else if lower.contains("firefox") {
        "Firefox".to_string()
    } else if lower.contains("code") || lower.contains("vscode") {
        "VS Code".to_string()
    } else if lower.contains("mongod") {
        "MongoDB".to_string()
    } else if lower.contains("postgres") {
        "PostgreSQL".to_string()
    } else if lower.contains("systemd") {
        "Systemd".to_string()
    } else if lower.contains("cargo") {
        "Cargo".to_string()
    } else if lower.contains("bash") || lower.contains("zsh") {
        "Terminal Shell".to_string()
    } else if lower.contains("node") {
        "Node.js".to_string()
    } else if lower.contains("docker") {
        "Docker".to_string()
    } else {
        raw_name.to_string()
    }
}

pub fn categorize_process(display_name: &str) -> ProcessCategory {
    match display_name {
        "Google Chrome" | "Firefox" | "Safari" | "Edge" => ProcessCategory::Browser,
        "VS Code" | "IntelliJ" | "Vim" | "Emacs" | "Sublime" => ProcessCategory::Editor,
        "MongoDB" | "PostgreSQL" | "MySQL" | "Redis" => ProcessCategory::Database,
        "Node.js" | "Cargo" | "Python" | "Go" | "Java" | "Docker" => ProcessCategory::Development,
        "Terminal Shell" | "Alacritty" | "Kitty" | "iTerm2" => ProcessCategory::Terminal,
        "Systemd" | "launchd" | "init" => ProcessCategory::System,
        _ => ProcessCategory::Unknown,
    }
}

pub fn enrich_process(mut proc: ProcessInfo) -> ProcessInfo {
    proc.display_name = resolve_display_name(&proc.process_name);
    proc.category = categorize_process(&proc.display_name);
    proc
}

pub fn build_application_summaries(procs: &[ProcessInfo]) -> Vec<ApplicationSummary> {
    let mut map: HashMap<String, ApplicationSummary> = HashMap::new();
    
    for p in procs {
        let entry = map.entry(p.display_name.clone()).or_insert(ApplicationSummary {
            name: p.display_name.clone(),
            process_count: 0,
            total_cpu_usage: 0.0,
            total_memory_usage: 0,
        });
        entry.process_count += 1;
        entry.total_cpu_usage += p.cpu_usage_percent;
        entry.total_memory_usage += p.memory_usage_bytes;
    }
    
    let mut vec: Vec<ApplicationSummary> = map.into_values().collect();
    vec.sort_by(|a, b| b.total_memory_usage.cmp(&a.total_memory_usage));
    vec
}

pub fn top_processes_by_memory(procs: &mut [ProcessInfo]) {
    procs.sort_by(|a, b| b.memory_usage_bytes.cmp(&a.memory_usage_bytes));
}

pub fn top_processes_by_cpu(procs: &mut [ProcessInfo]) {
    procs.sort_by(|a, b| b.cpu_usage_percent.partial_cmp(&a.cpu_usage_percent).unwrap_or(std::cmp::Ordering::Equal));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_display_name() {
        assert_eq!(resolve_display_name("Chrome_ChildIOT"), "Google Chrome");
        assert_eq!(resolve_display_name("chrome"), "Google Chrome");
        assert_eq!(resolve_display_name("firefox-bin"), "Firefox");
        assert_eq!(resolve_display_name("code"), "VS Code");
        assert_eq!(resolve_display_name("mongod"), "MongoDB");
        assert_eq!(resolve_display_name("systemd"), "Systemd");
        assert_eq!(resolve_display_name("bash"), "Terminal Shell");
        assert_eq!(resolve_display_name("node"), "Node.js");
        assert_eq!(resolve_display_name("unknown_app"), "unknown_app");
    }

    #[test]
    fn test_categorize_process() {
        assert_eq!(categorize_process("Google Chrome"), ProcessCategory::Browser);
        assert_eq!(categorize_process("VS Code"), ProcessCategory::Editor);
        assert_eq!(categorize_process("MongoDB"), ProcessCategory::Database);
        assert_eq!(categorize_process("Node.js"), ProcessCategory::Development);
        assert_eq!(categorize_process("Systemd"), ProcessCategory::System);
        assert_eq!(categorize_process("unknown_app"), ProcessCategory::Unknown);
    }
}
