use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::fs;

/// Represents the current pip proxy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipProxyStatus {
    /// Proxy URL (e.g., "http://127.0.0.1:7890")
    pub proxy: Option<String>,
    /// Path to pip.ini file
    pub config_path: String,
    /// Whether the config file exists
    pub exists: bool,
}

/// Gets the path to pip.ini on Windows
fn get_pip_config_path() -> PathBuf {
    // On Windows, pip config is at %APPDATA%\pip\pip.ini
    dirs::data_dir()  // Returns APPDATA on Windows
        .map(|d| d.join("pip").join("pip.ini"))
        .unwrap_or_else(|| PathBuf::from("pip.ini"))
}

/// Reads the current pip proxy configuration from pip.ini
pub fn get_pip_proxy_status() -> Result<PipProxyStatus, String> {
    let config_path = get_pip_config_path();
    let exists = config_path.exists();

    if !exists {
        return Ok(PipProxyStatus {
            proxy: None,
            config_path: config_path.to_string_lossy().to_string(),
            exists: false,
        });
    }

    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read pip.ini: {}", e))?;

    let proxy = parse_pip_config_value(&content, "global", "proxy");

    Ok(PipProxyStatus {
        proxy,
        config_path: config_path.to_string_lossy().to_string(),
        exists: true,
    })
}

/// Parses a value from pip.ini INI-style format
fn parse_pip_config_value(content: &str, section: &str, key: &str) -> Option<String> {
    let lines: Vec<&str> = content.lines().collect();
    let mut in_section = false;

    for line in lines {
        let trimmed = line.trim();

        // Check for section header
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let section_name = trimmed[1..trimmed.len()-1].trim();
            in_section = section_name == section;
            continue;
        }

        // Parse key=value if in target section
        if in_section && trimmed.contains('=') {
            let parts: Vec<&str> = trimmed.splitn(2, '=').collect();
            if parts.len() == 2 {
                let key_part = parts[0].trim();
                if key_part == key {
                    return Some(parts[1].trim().to_string());
                }
            }
        }
    }

    None
}

/// Sets pip proxy configuration in pip.ini
pub fn set_pip_proxy(proxy_url: &str) -> Result<(), String> {
    let config_path = get_pip_config_path();

    // Ensure pip directory exists
    if let Some(parent) = config_path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create pip directory: {}", e))?;
        }
    }

    // Read existing content or start empty
    let content = if config_path.exists() {
        fs::read_to_string(&config_path)
            .map_err(|e| format!("Failed to read pip.ini: {}", e))?
    } else {
        String::new()
    };

    // Update or add proxy settings
    let new_content = update_pip_config_proxy(&content, proxy_url);

    fs::write(&config_path, new_content)
        .map_err(|e| format!("Failed to write pip.ini: {}", e))?;

    Ok(())
}

/// Clears pip proxy configuration from pip.ini
pub fn clear_pip_proxy() -> Result<(), String> {
    let config_path = get_pip_config_path();

    if !config_path.exists() {
        return Ok(()); // No file to clear
    }

    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read pip.ini: {}", e))?;

    // Remove proxy settings
    let new_content = remove_pip_config_proxy(&content);

    fs::write(&config_path, new_content)
        .map_err(|e| format!("Failed to write pip.ini: {}", e))?;

    Ok(())
}

/// Updates pip.ini content with new proxy value
fn update_pip_config_proxy(content: &str, proxy_url: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let mut result: Vec<String> = Vec::new();
    let mut global_section_found = false;
    let mut proxy_set = false;
    let mut current_section: Option<String> = None;

    for line in lines.iter() {
        let trimmed = line.trim();

        // Track current section
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let section_name = trimmed[1..trimmed.len()-1].trim();
            current_section = Some(section_name.to_string());

            if section_name == "global" {
                global_section_found = true;
            }
        }

        // Replace existing proxy value
        if let Some(section) = &current_section {
            if section == "global" && trimmed.starts_with("proxy") && trimmed.contains('=') {
                result.push(format!("proxy = {}", proxy_url));
                proxy_set = true;
                continue;
            }
        }

        result.push(line.to_string());
    }

    // Add missing section and proxy value
    if !global_section_found {
        result.push("[global]".to_string());
        result.push(format!("proxy = {}", proxy_url));
        proxy_set = true;
    } else if !proxy_set {
        // Find global section and insert proxy after it
        for i in 0..result.len() {
            if result[i].trim() == "[global]" {
                result.insert(i + 1, format!("proxy = {}", proxy_url));
                break;
            }
        }
    }

    result.join("\n")
}

/// Removes proxy settings from pip.ini content
fn remove_pip_config_proxy(content: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let mut result: Vec<String> = Vec::new();
    let mut current_section: Option<String> = None;

    for line in lines.iter() {
        let trimmed = line.trim();

        // Track current section
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let section_name = trimmed[1..trimmed.len()-1].trim();
            current_section = Some(section_name.to_string());
            result.push(line.to_string());
            continue;
        }

        // Skip proxy lines in global section
        if let Some(section) = &current_section {
            if section == "global" && trimmed.starts_with("proxy") {
                continue; // Skip this line
            }
        }

        result.push(line.to_string());
    }

    result.join("\n")
}