use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::fs;

/// Represents the current Git proxy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitProxyStatus {
    /// HTTP proxy URL (e.g., "http://127.0.0.1:7890")
    pub http_proxy: Option<String>,
    /// HTTPS proxy URL
    pub https_proxy: Option<String>,
    /// Path to .gitconfig file
    pub config_path: String,
    /// Whether the config file exists
    pub exists: bool,
}

/// Gets the path to the user's .gitconfig file
fn get_gitconfig_path() -> PathBuf {
    dirs::home_dir()
        .map(|h| h.join(".gitconfig"))
        .unwrap_or_else(|| PathBuf::from(".gitconfig"))
}

/// Reads the current Git proxy configuration from .gitconfig
pub fn get_git_proxy_status() -> Result<GitProxyStatus, String> {
    let config_path = get_gitconfig_path();
    let exists = config_path.exists();

    if !exists {
        return Ok(GitProxyStatus {
            http_proxy: None,
            https_proxy: None,
            config_path: config_path.to_string_lossy().to_string(),
            exists: false,
        });
    }

    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read .gitconfig: {}", e))?;

    let http_proxy = parse_gitconfig_value(&content, "http", "proxy");
    let https_proxy = parse_gitconfig_value(&content, "https", "proxy");

    Ok(GitProxyStatus {
        http_proxy,
        https_proxy,
        config_path: config_path.to_string_lossy().to_string(),
        exists: true,
    })
}

/// Parses a value from gitconfig INI-style format
fn parse_gitconfig_value(content: &str, section: &str, key: &str) -> Option<String> {
    let lines: Vec<&str> = content.lines().collect();
    let mut in_section = false;

    for line in lines {
        let trimmed = line.trim();

        // Check for section header
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let section_name = trimmed[1..trimmed.len()-1].trim();
            in_section = section_name == section || section_name.starts_with(&format!("{}\"", section));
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

/// Sets Git proxy configuration in .gitconfig
///
/// # Arguments
/// * `http_url` - HTTP proxy URL (e.g., "http://127.0.0.1:7890")
/// * `https_url` - HTTPS proxy URL
pub fn set_git_proxy(http_url: &str, https_url: &str) -> Result<(), String> {
    let config_path = get_gitconfig_path();

    // Read existing content or start empty
    let content = if config_path.exists() {
        fs::read_to_string(&config_path)
            .map_err(|e| format!("Failed to read .gitconfig: {}", e))?
    } else {
        String::new()
    };

    // Update or add proxy settings
    let new_content = update_gitconfig_proxy(&content, http_url, https_url);

    fs::write(&config_path, new_content)
        .map_err(|e| format!("Failed to write .gitconfig: {}", e))?;

    Ok(())
}

/// Clears Git proxy configuration from .gitconfig
pub fn clear_git_proxy() -> Result<(), String> {
    let config_path = get_gitconfig_path();

    if !config_path.exists() {
        return Ok(()); // No file to clear
    }

    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read .gitconfig: {}", e))?;

    // Remove proxy settings
    let new_content = remove_gitconfig_proxy(&content);

    fs::write(&config_path, new_content)
        .map_err(|e| format!("Failed to write .gitconfig: {}", e))?;

    Ok(())
}

/// Updates gitconfig content with new proxy values
fn update_gitconfig_proxy(content: &str, http_url: &str, https_url: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let mut result: Vec<String> = Vec::new();
    let mut http_section_found = false;
    let mut https_section_found = false;
    let mut http_proxy_set = false;
    let mut https_proxy_set = false;
    let mut current_section: Option<String> = None;

    for line in lines.iter() {
        let trimmed = line.trim();

        // Track current section
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let section_name = trimmed[1..trimmed.len()-1].trim();
            current_section = Some(section_name.to_string());

            if section_name == "http" {
                http_section_found = true;
            } else if section_name == "https" {
                https_section_found = true;
            }
        }

        // Replace existing proxy values
        if let Some(section) = &current_section {
            if section == "http" && trimmed.starts_with("proxy") && trimmed.contains('=') {
                result.push(format!("\tproxy = {}", http_url));
                http_proxy_set = true;
                continue;
            }
            if section == "https" && trimmed.starts_with("proxy") && trimmed.contains('=') {
                result.push(format!("\tproxy = {}", https_url));
                https_proxy_set = true;
                continue;
            }
        }

        result.push(line.to_string());
    }

    // Add missing sections and proxy values
    if !http_section_found {
        result.push("[http]".to_string());
        result.push(format!("\tproxy = {}", http_url));
        http_proxy_set = true;
    } else if !http_proxy_set && http_section_found {
        // Find http section and insert proxy after it
        insert_proxy_after_section(&mut result, "http", http_url);
    }

    if !https_section_found {
        result.push("[https]".to_string());
        result.push(format!("\tproxy = {}", https_url));
        https_proxy_set = true;
    } else if !https_proxy_set && https_section_found {
        insert_proxy_after_section(&mut result, "https", https_url);
    }

    result.join("\n")
}

/// Inserts a proxy line after the specified section header
fn insert_proxy_after_section(lines: &mut Vec<String>, section: &str, proxy_url: &str) {
    for i in 0..lines.len() {
        let trimmed = lines[i].trim();
        if trimmed == format!("[{}]", section) {
            // Insert proxy line right after section header
            lines.insert(i + 1, format!("\tproxy = {}", proxy_url));
            break;
        }
    }
}

/// Removes proxy settings from gitconfig content
fn remove_gitconfig_proxy(content: &str) -> String {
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

        // Skip proxy lines in http/https sections
        if let Some(section) = &current_section {
            if (section == "http" || section == "https") && trimmed.starts_with("proxy") {
                continue; // Skip this line
            }
        }

        result.push(line.to_string());
    }

    result.join("\n")
}