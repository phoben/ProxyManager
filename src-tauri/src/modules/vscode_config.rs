use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::fs;

/// Represents the current VS Code proxy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VsCodeProxyStatus {
    /// HTTP proxy URL
    pub http_proxy: Option<String>,
    /// Path to settings.json
    pub config_path: String,
    /// Whether the config file exists
    pub exists: bool,
    /// Whether this is Cursor instead of VS Code
    pub is_cursor: bool,
}

/// Gets the path to VS Code or Cursor settings.json
fn get_vscode_config_path(is_cursor: bool) -> PathBuf {
    let app_name = if is_cursor { "Cursor" } else { "Code" };

    dirs::data_dir()  // Returns APPDATA on Windows
        .map(|d| d.join(app_name).join("User").join("settings.json"))
        .unwrap_or_else(|| PathBuf::from("settings.json"))
}

/// Reads the current VS Code proxy configuration
pub fn get_vscode_proxy_status() -> Result<VsCodeProxyStatus, String> {
    let config_path = get_vscode_config_path(false);
    let exists = config_path.exists();

    if !exists {
        return Ok(VsCodeProxyStatus {
            http_proxy: None,
            config_path: config_path.to_string_lossy().to_string(),
            exists: false,
            is_cursor: false,
        });
    }

    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read VS Code settings.json: {}", e))?;

    let json: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse VS Code settings.json: {}", e))?;

    let http_proxy = json.get("http.proxy")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    Ok(VsCodeProxyStatus {
        http_proxy,
        config_path: config_path.to_string_lossy().to_string(),
        exists: true,
        is_cursor: false,
    })
}

/// Reads the current Cursor proxy configuration
pub fn get_cursor_proxy_status() -> Result<VsCodeProxyStatus, String> {
    let config_path = get_vscode_config_path(true);
    let exists = config_path.exists();

    if !exists {
        return Ok(VsCodeProxyStatus {
            http_proxy: None,
            config_path: config_path.to_string_lossy().to_string(),
            exists: false,
            is_cursor: true,
        });
    }

    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read Cursor settings.json: {}", e))?;

    let json: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse Cursor settings.json: {}", e))?;

    let http_proxy = json.get("http.proxy")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    Ok(VsCodeProxyStatus {
        http_proxy,
        config_path: config_path.to_string_lossy().to_string(),
        exists: true,
        is_cursor: true,
    })
}

/// Sets VS Code proxy configuration
pub fn set_vscode_proxy(proxy_url: &str) -> Result<(), String> {
    set_editor_proxy(false, proxy_url)
}

/// Sets Cursor proxy configuration
pub fn set_cursor_proxy(proxy_url: &str) -> Result<(), String> {
    set_editor_proxy(true, proxy_url)
}

/// Generic function to set proxy for VS Code or Cursor
fn set_editor_proxy(is_cursor: bool, proxy_url: &str) -> Result<(), String> {
    let config_path = get_vscode_config_path(is_cursor);

    // Ensure User directory exists
    if let Some(parent) = config_path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create User directory: {}", e))?;
        }
    }

    // Read existing content or start with empty object
    let mut json: serde_json::Value = if config_path.exists() {
        let content = fs::read_to_string(&config_path)
            .map_err(|e| format!("Failed to read settings.json: {}", e))?;
        serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse settings.json: {}", e))?
    } else {
        serde_json::json!({})
    };

    // Update http.proxy
    if let Some(obj) = json.as_object_mut() {
        obj.insert("http.proxy".to_string(), serde_json::json!(proxy_url));
    }

    // Write back to file
    let content = serde_json::to_string_pretty(&json)
        .map_err(|e| format!("Failed to serialize settings.json: {}", e))?;

    fs::write(&config_path, content)
        .map_err(|e| format!("Failed to write settings.json: {}", e))?;

    Ok(())
}

/// Clears VS Code proxy configuration
pub fn clear_vscode_proxy() -> Result<(), String> {
    clear_editor_proxy(false)
}

/// Clears Cursor proxy configuration
pub fn clear_cursor_proxy() -> Result<(), String> {
    clear_editor_proxy(true)
}

/// Generic function to clear proxy for VS Code or Cursor
fn clear_editor_proxy(is_cursor: bool) -> Result<(), String> {
    let config_path = get_vscode_config_path(is_cursor);

    if !config_path.exists() {
        return Ok(()); // No file to clear
    }

    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read settings.json: {}", e))?;

    let mut json: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse settings.json: {}", e))?;

    // Remove http.proxy
    if let Some(obj) = json.as_object_mut() {
        obj.remove("http.proxy");
    }

    // Write back to file
    let content = serde_json::to_string_pretty(&json)
        .map_err(|e| format!("Failed to serialize settings.json: {}", e))?;

    fs::write(&config_path, content)
        .map_err(|e| format!("Failed to write settings.json: {}", e))?;

    Ok(())
}