use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppState {
    pub active_source_id: Option<String>,
    pub last_active_source_id: Option<String>,
    pub proxy_enabled: bool,
    pub last_update_time: DateTime<Utc>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            active_source_id: None,
            last_active_source_id: None,
            proxy_enabled: false,
            last_update_time: Utc::now(),
        }
    }
}