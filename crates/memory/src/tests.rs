#[cfg(test)]
mod tests {
    use shared_types::{CpuInfo, MemoryInfo, ApplicationSummary};
    use crate::store::MemoryStore;

    fn mock_cpu() -> CpuInfo {
        CpuInfo {
            model_name: "Test CPU".into(),
            vendor: "Test".into(),
            frequency: 3000,
            core_count: 4,
            thread_count: 8,
            current_usage_percent: 42.5,
        }
    }

    fn mock_mem() -> MemoryInfo {
        MemoryInfo {
            total: 16 * 1024 * 1024 * 1024,
            available: 8 * 1024 * 1024 * 1024,
            used: 8 * 1024 * 1024 * 1024,
            swap_total: 4 * 1024 * 1024 * 1024,
            swap_used: 512 * 1024 * 1024,
        }
    }

    #[test]
    fn test_record_and_retrieve_snapshot() {
        let store = MemoryStore::open_in_memory().unwrap();
        let apps = vec![ApplicationSummary {
            name: "Firefox".into(),
            process_count: 5,
            total_cpu_usage: 3.2,
            total_memory_usage: 500 * 1024 * 1024,
        }];
        store.record_snapshot(&mock_cpu(), &mock_mem(), &apps).unwrap();
        let rows = store.recent_snapshots(10).unwrap();
        assert_eq!(rows.len(), 1);
        assert!((rows[0].cpu_usage - 42.5).abs() < 0.01);
    }

    #[test]
    fn test_record_and_retrieve_user_action() {
        let store = MemoryStore::open_in_memory().unwrap();
        store.record_action(
            "Analyze memory",
            "optimize_memory",
            Some("memory_optimizer"),
            Some("{\"recommendations\":[]}"),
            true,
        ).unwrap();
        let actions = store.recent_actions(10).unwrap();
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].intent_name, "optimize_memory");
        assert!(actions[0].success);
    }

    #[test]
    fn test_semantic_search() {
        let store = MemoryStore::open_in_memory().unwrap();
        store.record_action("Optimize memory", "optimize_memory", Some("memory_optimizer"), None, true).unwrap();
        store.record_action("List files", "list_files", Some("file_system"), None, true).unwrap();

        let results = store.search("memory", 10).unwrap();
        assert!(!results.is_empty());
        assert!(results.iter().any(|(_, _, content)| content.contains("memory")));
    }

    #[test]
    fn test_summarise() {
        let store = MemoryStore::open_in_memory().unwrap();
        store.record_snapshot(&mock_cpu(), &mock_mem(), &[]).unwrap();
        store.record_action("Analyze memory", "optimize_memory", None, None, true).unwrap();
        let summary = store.summarise().unwrap();
        assert!(summary.contains("CPU"));
        assert!(summary.contains("Memory"));
    }
}
