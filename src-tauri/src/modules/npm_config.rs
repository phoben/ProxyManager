use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::fs;

/// Represents the current npm proxy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NpmProxyStatus {
    /// HTTP proxy URL (e.g., "http://127.0.0.1:7890")
    pub proxy: Option<String>,
    /// HTTPS proxy URL
    pub https_proxy: Option<String>,
    /// Path to .npmrc file
    pub config_path: String,
    /// Whether the config file exists
    pub exists: bool,
}

/// Gets the path to the user's .npmrc file
fn get_npmrc_path() -> PathBuf {
    dirs::home_dir()
        .map(|h| h.join(".npmrc"))
        .unwrap_or_else(|| PathBuf::from(".npmrc"))
}

/// Reads the current npm proxy configuration from .npmrc
pub fn get_npm_proxy_status() -> Result<NpmProxyStatus, String> {
    let config_path = get_npmrc_path();
    let exists = config_path.exists();

    if !exists {
        return Ok(NpmProxyStatus {
            proxy: None,
            https_proxy: None,
            config_path: config_path.to_string_lossy().to_string(),
            exists: false,
        });
    }

    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read .npmrc: {}", e))?;

    let proxy = parse_npmrc_value(&content, "proxy");
    let https_proxy = parse_npmrc_value(&content, "https-proxy");

    Ok(NpmProxyStatus {
        proxy,
        https_proxy,
        config_path: config_path.to_string_lossy().to_string(),
        exists: true,
    })
}

/// Parses a value from npmrc key=value format
fn parse_npmrc_value(content: &str, key: &str) -> Option<String> {
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with(key) && trimmed.contains('=') {
            let parts: Vec<&str> = trimmed.splitn(2, '=').collect();
            if parts.len() == 2 {
                return Some(parts[1].trim().to_string());
            }
        }
    }
    None
}

/// Sets npm proxy configuration in .npmrc
///
/// # Arguments
/// * `http_url` - HTTP proxy URL (e.g., "http://127.0.0.1:7890")
/// * `https_url` - HTTPS proxy URL
pub fn set_npm_proxy(http_url: &str, https_url: &str) -> Result<(), String> {
    let config_path = get_npmrc_path();

    // Read existing content or start empty
    let content = if config_path.exists() {
        fs::read_to_string(&config_path)
            .map_err(|e| format!("Failed to read .npmrc: {}", e))?
    } else {
        String::new()
    };

    // Update or add proxy settings
    let new_content = update_npmrc_proxy(&content, http_url, https_url);

    fs::write(&config_path, new_content)
        .map_err(|e| format!("Failed to write .npmrc: {}", e))?;

    Ok(())
}

/// Clears npm proxy configuration from .npmrc
pub fn clear_npm_proxy() -> Result<(), String> {
    let config_path = get_npmrc_path();

    if !config_path.exists() {
        return Ok(()); // No file to clear
    }

    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read .npmrc: {}", e))?;

    // Remove proxy settings
    let new_content = remove_npmrc_proxy(&content);

    fs::write(&config_path, new_content)
        .map_err(|e| format!("Failed to write .npmrc: {}", e))?;

    Ok(())
}

/// Updates npmrc content with new proxy values
fn update_npmrc_proxy(content: &str, http_url: &str, https_url: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let mut result: Vec<String> = Vec::new();
    let mut proxy_set = false;
    let mut https_proxy_set = false;

    for line in lines.iter() {
        let trimmed = line.trim();

        // Replace existing proxy values
        if trimmed.starts_with("proxy=") {
            result.push(format!("proxy={}", http_url));
            proxy_set = true;
            continue;
        }
        if trimmed.starts_with("https-proxy=") {
            result.push(format!("https-proxy={}", https_url));
            https_proxy_set = true;
            continue;
        }

        result.push(line.to_string());
    }

    // Add missing proxy values at the end
    if !proxy_set {
        result.push(format!("proxy={}", http_url));
    }
    if !https_proxy_set {
        result.push(format!("https-proxy={}", https_url));
    }

    result.join("\n")
}

/// Removes proxy settings from npmrc content
fn remove_npmrc_proxy(content: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let mut result: Vec<String> = Vec::new();

    for line in lines.iter() {
        let trimmed = line.trim();

        // Skip proxy lines
        if trimmed.starts_with("proxy=") || trimmed.starts_with("https-proxy=") {
            continue;
        }

        result.push(line.to_string());
    }

    result.join("\n")
}