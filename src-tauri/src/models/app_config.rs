use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartupSettings {
    pub auto_start: bool,
    pub check_connectivity_on_switch: bool,
    pub refresh_interval_seconds: u32,
}

impl Default for StartupSettings {
    fn default() -> Self {
        Self {
            auto_start: true,
            check_connectivity_on_switch: true,
            refresh_interval_seconds: 30,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledSoftware {
    pub jetbrains: Vec<String>,
    pub visual_studio: Vec<String>,
    pub vscode: bool,
    pub cursor: bool,
}

impl Default for InstalledSoftware {
    fn default() -> Self {
        Self {
            jetbrains: vec!["IntelliJIdea2024.1".to_string()],
            visual_studio: vec![],
            vscode: true,
            cursor: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub enabled_targets: Vec<String>,
    pub startup_settings: StartupSettings,
    pub installed_software: InstalledSoftware,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            enabled_targets: vec![
                "windows_system_proxy".to_string(),
                "user_env_vars".to_string(),
                "git".to_string(),
                "npm".to_string(),
            ],
            startup_settings: StartupSettings::default(),
            installed_software: InstalledSoftware::default(),
        }
    }
}