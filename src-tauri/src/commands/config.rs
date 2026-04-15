use std::sync::Mutex;
use tauri::State;
use crate::models::*;
use crate::modules::*;
use super::proxy::AppData;

/// Returns current app configuration
#[tauri::command]
pub fn get_app_config(state: State<'_, Mutex<AppData>>) -> Result<AppConfig, String> {
    let data = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    Ok(data.config.clone())
}

/// Updates and persists app config
#[tauri::command]
pub fn update_app_config(
    config: AppConfig,
    state: State<'_, Mutex<AppData>>,
) -> Result<(), String> {
    let mut data = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    data.config = config;
    data.save_config()?;
    Ok(())
}

/// Toggles a config target on/off
#[tauri::command]
pub fn toggle_target(
    target_id: String,
    state: State<'_, Mutex<AppData>>,
) -> Result<bool, String> {
    let mut data = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;

    let enabled_targets = &mut data.config.enabled_targets;
    let position = enabled_targets.iter().position(|t| t == &target_id);

    let is_now_enabled = if let Some(pos) = position {
        enabled_targets.remove(pos);
        false
    } else {
        enabled_targets.push(target_id);
        true
    };

    data.save_config()?;
    Ok(is_now_enabled)
}

/// Adds a custom proxy source
#[tauri::command]
pub fn add_custom_proxy_source(
    source: ProxySource,
    state: State<'_, Mutex<AppData>>,
) -> Result<(), String> {
    let mut data = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;

    // Ensure the source is marked as custom (not builtin)
    let mut new_source = source;
    new_source.is_builtin = false;

    // Check if ID already exists
    let id_exists = data.sources.presets.iter()
        .chain(data.sources.customs.iter())
        .any(|s| s.id == new_source.id);

    if id_exists {
        return Err(format!("Proxy source with id '{}' already exists", new_source.id));
    }

    data.sources.customs.push(new_source);
    data.save_sources()?;
    Ok(())
}

/// Removes a custom proxy source
#[tauri::command]
pub fn remove_custom_proxy_source(
    source_id: String,
    state: State<'_, Mutex<AppData>>,
) -> Result<(), String> {
    let mut data = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;

    // Find and remove from customs only (cannot remove presets)
    let position = data.sources.customs.iter()
        .position(|s| s.id == source_id)
        .ok_or_else(|| format!("Custom proxy source '{}' not found", source_id))?;

    data.sources.customs.remove(position);
    data.save_sources()?;
    Ok(())
}

/// Comprehensive status response for frontend
#[derive(Debug, Clone, serde::Serialize)]
pub struct AllStatus {
    pub system_proxy: SystemProxyStatus,
    pub env_proxy: EnvProxyStatus,
    pub active_source_id: Option<String>,
    pub proxy_enabled: bool,
}

/// Returns comprehensive status (system proxy, env proxy, active source)
#[tauri::command]
pub fn get_all_status(state: State<'_, Mutex<AppData>>) -> Result<AllStatus, String> {
    let data = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;

    let system_proxy = get_system_proxy_status()?;
    let env_proxy = get_user_env_proxy_status()?;

    Ok(AllStatus {
        system_proxy,
        env_proxy,
        active_source_id: data.state.active_source_id.clone(),
        proxy_enabled: data.state.proxy_enabled,
    })
}