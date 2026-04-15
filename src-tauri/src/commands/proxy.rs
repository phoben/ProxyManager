use std::sync::Mutex;
use tauri::State;
use crate::models::*;
use crate::modules::*;

/// Shared application state for Tauri commands
pub struct AppData {
    pub config: AppConfig,
    pub sources: ProxySourcesConfig,
    pub state: AppState,
}

impl AppData {
    /// Creates a new AppData instance by loading from config files
    pub fn load() -> Result<Self, String> {
        let config = ensure_config_with_default::<AppConfig>("config.json")?;
        let sources = ensure_config_with_default::<ProxySourcesConfig>("sources.json")?;
        let state = ensure_config_with_default::<AppState>("state.json")?;

        Ok(Self {
            config,
            sources,
            state,
        })
    }

    /// Persists the config to disk
    pub fn save_config(&self) -> Result<(), String> {
        write_json_file("config.json", &self.config)
    }

    /// Persists the sources to disk
    pub fn save_sources(&self) -> Result<(), String> {
        write_json_file("sources.json", &self.sources)
    }

    /// Persists the state to disk
    pub fn save_state(&self) -> Result<(), String> {
        write_json_file("state.json", &self.state)
    }
}

/// Returns all available proxy sources (presets + customs)
#[tauri::command]
pub fn get_proxy_sources(state: State<'_, Mutex<AppData>>) -> Result<ProxySourcesConfig, String> {
    let data = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    Ok(data.sources.clone())
}

/// Returns current system proxy status
#[tauri::command]
pub fn get_current_proxy_status() -> Result<SystemProxyStatus, String> {
    get_system_proxy_status()
}

/// Returns current environment proxy status
#[tauri::command]
pub fn get_env_proxy_status() -> Result<EnvProxyStatus, String> {
    get_user_env_proxy_status()
}

/// Returns Git proxy status
#[tauri::command]
pub fn get_git_proxy_status() -> Result<GitProxyStatus, String> {
    crate::modules::git_config::get_git_proxy_status()
}

/// Returns npm proxy status
#[tauri::command]
pub fn get_npm_proxy_status() -> Result<NpmProxyStatus, String> {
    crate::modules::npm_config::get_npm_proxy_status()
}

/// Returns Docker proxy status
#[tauri::command]
pub fn get_docker_proxy_status() -> Result<DockerProxyStatus, String> {
    crate::modules::docker_config::get_docker_proxy_status()
}

/// Returns pip proxy status
#[tauri::command]
pub fn get_pip_proxy_status() -> Result<PipProxyStatus, String> {
    crate::modules::pip_config::get_pip_proxy_status()
}

/// Returns VS Code proxy status
#[tauri::command]
pub fn get_vscode_proxy_status() -> Result<VsCodeProxyStatus, String> {
    crate::modules::vscode_config::get_vscode_proxy_status()
}

/// Returns Cursor proxy status
#[tauri::command]
pub fn get_cursor_proxy_status() -> Result<VsCodeProxyStatus, String> {
    crate::modules::vscode_config::get_cursor_proxy_status()
}

/// Returns JetBrains proxy status
#[tauri::command]
pub fn get_jetbrains_proxy_status() -> Result<JetBrainsProxyStatus, String> {
    crate::modules::jetbrains_config::get_jetbrains_proxy_status()
}

/// Check process status for all sources
#[tauri::command]
pub fn get_process_status(state: State<'_, Mutex<AppData>>) -> Result<Vec<ProcessStatus>, String> {
    let data = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    let all_sources: Vec<ProxySource> = data.sources.presets
        .iter()
        .chain(data.sources.customs.iter())
        .cloned()
        .collect();
    Ok(check_all_sources(&all_sources))
}

/// Applies the selected proxy source to system and environment
#[tauri::command]
pub fn switch_proxy_source(
    source_id: String,
    state: State<'_, Mutex<AppData>>,
) -> Result<(), String> {
    let mut data = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;

    // Find the proxy source
    let source = data.sources.presets
        .iter()
        .chain(data.sources.customs.iter())
        .find(|s| s.id == source_id)
        .ok_or_else(|| format!("Proxy source '{}' not found", source_id))?;

    let http_url = source.http_proxy_url();
    let https_url = source.https_proxy_url();
    let proxy_addr = format!("127.0.0.1:{}", source.http_port);

    // Apply to enabled targets
    for target in &data.config.enabled_targets {
        match target.as_str() {
            "windows_system_proxy" => {
                set_system_proxy(&proxy_addr)?;
            }
            "user_env_vars" => {
                set_user_env_proxy(&http_url, &https_url)?;
            }
            "git" => {
                set_git_proxy(&http_url, &https_url)?;
            }
            "npm" => {
                set_npm_proxy(&http_url, &https_url)?;
            }
            "docker" => {
                set_docker_proxy(&http_url, &https_url)?;
            }
            "pip" => {
                set_pip_proxy(&http_url)?;
            }
            "vscode" => {
                set_vscode_proxy(&http_url)?;
            }
            "cursor" => {
                set_cursor_proxy(&http_url)?;
            }
            "jetbrains" => {
                // Extract host and port from URL
                let host = "127.0.0.1";
                let port = source.http_port;
                set_jetbrains_proxy(host, port)?;
            }
            _ => {}
        }
    }

    // Update state
    data.state.last_active_source_id = data.state.active_source_id.clone();
    data.state.active_source_id = Some(source_id);
    data.state.proxy_enabled = true;
    data.state.last_update_time = chrono::Utc::now();
    data.save_state()?;

    Ok(())
}

/// Disables all proxy settings
#[tauri::command]
pub fn disable_proxy(state: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;

    // Apply to enabled targets
    for target in &data.config.enabled_targets {
        match target.as_str() {
            "windows_system_proxy" => {
                disable_system_proxy()?;
            }
            "user_env_vars" => {
                clear_user_env_proxy()?;
            }
            "git" => {
                clear_git_proxy()?;
            }
            "npm" => {
                clear_npm_proxy()?;
            }
            "docker" => {
                clear_docker_proxy()?;
            }
            "pip" => {
                clear_pip_proxy()?;
            }
            "vscode" => {
                clear_vscode_proxy()?;
            }
            "cursor" => {
                clear_cursor_proxy()?;
            }
            "jetbrains" => {
                clear_jetbrains_proxy()?;
            }
            _ => {}
        }
    }

    // Update state
    data.state.last_active_source_id = data.state.active_source_id.clone();
    data.state.active_source_id = None;
    data.state.proxy_enabled = false;
    data.state.last_update_time = chrono::Utc::now();
    data.save_state()?;

    Ok(())
}

/// Restores the last used proxy
#[tauri::command]
pub fn restore_proxy(state: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let data = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;

    let last_source_id = data.state.last_active_source_id.clone()
        .ok_or("No previous proxy to restore")?;

    // Drop the lock before calling switch_proxy_source which needs its own lock
    drop(data);

    switch_proxy_source(last_source_id, state)
}