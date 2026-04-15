use crate::models::proxy_source::ProxySource;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Process status for a proxy source
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessStatus {
    /// Source ID
    pub source_id: String,
    /// Process name
    pub process_name: String,
    /// Whether the process is running
    pub is_running: bool,
}

/// Check if a specific process is running
pub fn is_process_running(process_name: &str) -> bool {
    use sysinfo::System;

    let mut sys = System::new_all();
    sys.refresh_processes();

    // Normalize process name for comparison (case-insensitive on Windows)
    let target_name = process_name.to_lowercase();

    sys.processes()
        .iter()
        .any(|(_, process)| {
            let process_name_lower = process.name().to_lowercase();
            // Check exact match or if the process name contains the target
            process_name_lower == target_name ||
            process_name_lower.contains(&target_name) ||
            target_name.contains(&process_name_lower)
        })
}

/// Check process status for all proxy sources
pub fn check_all_sources(sources: &[ProxySource]) -> Vec<ProcessStatus> {
    sources
        .iter()
        .filter_map(|source| {
            // Only check sources that have a process_name defined
            if let Some(process_name) = &source.process_name {
                Some(ProcessStatus {
                    source_id: source.id.clone(),
                    process_name: process_name.clone(),
                    is_running: is_process_running(process_name),
                })
            } else {
                None
            }
        })
        .collect()
}

/// Get list of all currently running processes
pub fn get_running_processes() -> HashSet<String> {
    use sysinfo::System;

    let mut sys = System::new_all();
    sys.refresh_processes();

    sys.processes()
        .iter()
        .map(|(_, process)| process.name().to_lowercase())
        .collect()
}