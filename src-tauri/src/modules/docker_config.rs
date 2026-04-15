use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::fs;

/// Represents the current Docker proxy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerProxyStatus {
    /// HTTP proxy URL
    pub http_proxy: Option<String>,
    /// HTTPS proxy URL
    pub https_proxy: Option<String>,
    /// Path to Docker config.json
    pub config_path: String,
    /// Whether the config file exists
    pub exists: bool,
}

/// Gets the path to Docker config.json
fn get_docker_config_path() -> PathBuf {
    dirs::home_dir()
        .map(|h| h.join(".docker").join("config.json"))
        .unwrap_or_else(|| PathBuf::from(".docker/config.json"))
}

/// Reads the current Docker proxy configuration from config.json
pub fn get_docker_proxy_status() -> Result<DockerProxyStatus, String> {
    let config_path = get_docker_config_path();
    let exists = config_path.exists();

    if !exists {
        return Ok(DockerProxyStatus {
            http_proxy: None,
            https_proxy: None,
            config_path: config_path.to_string_lossy().to_string(),
            exists: false,
        });
    }

    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read Docker config.json: {}", e))?;

    // Parse JSON to extract proxy settings
    let json: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse Docker config.json: {}", e))?;

    let proxies = json.get("proxies").and_then(|p| p.get("default"));

    let http_proxy = proxies
        .and_then(|p| p.get("httpProxy"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let https_proxy = proxies
        .and_then(|p| p.get("httpsProxy"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    Ok(DockerProxyStatus {
        http_proxy,
        https_proxy,
        config_path: config_path.to_string_lossy().to_string(),
        exists: true,
    })
}

/// Sets Docker proxy configuration in config.json
pub fn set_docker_proxy(http_url: &str, https_url: &str) -> Result<(), String> {
    let config_path = get_docker_config_path();

    // Ensure .docker directory exists
    if let Some(parent) = config_path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create .docker directory: {}", e))?;
        }
    }

    // Read existing content or start with empty object
    let mut json: serde_json::Value = if config_path.exists() {
        let content = fs::read_to_string(&config_path)
            .map_err(|e| format!("Failed to read Docker config.json: {}", e))?;
        serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse Docker config.json: {}", e))?
    } else {
        serde_json::json!({})
    };

    // Update proxies section
    if let Some(obj) = json.as_object_mut() {
        let default_proxies = serde_json::json!({
            "httpProxy": http_url,
            "httpsProxy": https_url
        });

        // Check if proxies exists and is an object
        if let Some(proxies_value) = obj.get("proxies") {
            if let Some(proxies_obj) = proxies_value.as_object() {
                let mut new_proxies = proxies_obj.clone();
                new_proxies.insert("default".to_string(), default_proxies);
                obj.insert("proxies".to_string(), serde_json::Value::Object(new_proxies));
            } else {
                obj.insert("proxies".to_string(), serde_json::json!({"default": default_proxies}));
            }
        } else {
            obj.insert("proxies".to_string(), serde_json::json!({"default": default_proxies}));
        }
    }

    // Write back to file
    let content = serde_json::to_string_pretty(&json)
        .map_err(|e| format!("Failed to serialize Docker config: {}", e))?;

    fs::write(&config_path, content)
        .map_err(|e| format!("Failed to write Docker config.json: {}", e))?;

    Ok(())
}

/// Clears Docker proxy configuration from config.json
pub fn clear_docker_proxy() -> Result<(), String> {
    let config_path = get_docker_config_path();

    if !config_path.exists() {
        return Ok(()); // No file to clear
    }

    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read Docker config.json: {}", e))?;

    let mut json: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse Docker config.json: {}", e))?;

    // Remove proxy settings from proxies.default
    if let Some(obj) = json.as_object_mut() {
        if let Some(proxies) = obj.get_mut("proxies") {
            if let Some(proxies_obj) = proxies.as_object_mut() {
                if let Some(default) = proxies_obj.get_mut("default") {
                    if let Some(default_obj) = default.as_object_mut() {
                        default_obj.remove("httpProxy");
                        default_obj.remove("httpsProxy");
                    }
                }
            }
        }
    }

    // Write back to file
    let content = serde_json::to_string_pretty(&json)
        .map_err(|e| format!("Failed to serialize Docker config: {}", e))?;

    fs::write(&config_path, content)
        .map_err(|e| format!("Failed to write Docker config.json: {}", e))?;

    Ok(())
}