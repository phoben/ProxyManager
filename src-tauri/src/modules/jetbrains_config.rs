use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::fs;

/// Represents the current JetBrains proxy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JetBrainsProxyStatus {
    /// Proxy host
    pub proxy_host: Option<String>,
    /// Proxy port
    pub proxy_port: Option<u16>,
    /// List of configured IDEs
    pub configured_ides: Vec<String>,
    /// JetBrains config directory
    pub jetbrains_dir: String,
    /// Whether JetBrains directory exists
    pub dir_exists: bool,
}

/// Gets the path to JetBrains config directory
fn get_jetbrains_dir() -> PathBuf {
    dirs::data_dir()  // Returns APPDATA on Windows
        .map(|d| d.join("JetBrains"))
        .unwrap_or_else(|| PathBuf::from("JetBrains"))
}

/// Finds all JetBrains IDE directories
fn find_jetbrains_ides() -> Result<Vec<String>, String> {
    let jetbrains_dir = get_jetbrains_dir();

    if !jetbrains_dir.exists() {
        return Ok(Vec::new());
    }

    let entries = fs::read_dir(&jetbrains_dir)
        .map_err(|e| format!("Failed to read JetBrains directory: {}", e))?;

    let ides: Vec<String> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            // JetBrains IDE directories typically look like: IntelliJIdea2024.1, PyCharm2024.1, etc.
            if name.contains("Idea") || name.contains("PyCharm") ||
               name.contains("WebStorm") || name.contains("GoLand") ||
               name.contains("CLion") || name.contains("Rider") ||
               name.contains("DataGrip") {
                Some(name)
            } else {
                None
            }
        })
        .collect();

    Ok(ides)
}

/// Reads the current JetBrains proxy configuration
pub fn get_jetbrains_proxy_status() -> Result<JetBrainsProxyStatus, String> {
    let jetbrains_dir = get_jetbrains_dir();
    let dir_exists = jetbrains_dir.exists();

    if !dir_exists {
        return Ok(JetBrainsProxyStatus {
            proxy_host: None,
            proxy_port: None,
            configured_ides: Vec::new(),
            jetbrains_dir: jetbrains_dir.to_string_lossy().to_string(),
            dir_exists: false,
        });
    }

    let ides = find_jetbrains_ides()?;

    // Read proxy config from first IDE if available
    let (proxy_host, proxy_port) = if let Some(first_ide) = ides.first() {
        let props_path = jetbrains_dir.join(first_ide).join("idea.properties");
        if props_path.exists() {
            let content = fs::read_to_string(&props_path)
                .map_err(|e| format!("Failed to read idea.properties: {}", e))?;

            let host = parse_properties_value(&content, "idea.http.proxy.host");
            let port = parse_properties_value(&content, "idea.http.proxy.port")
                .and_then(|p| p.parse::<u16>().ok());

            (host, port)
        } else {
            (None, None)
        }
    } else {
        (None, None)
    };

    Ok(JetBrainsProxyStatus {
        proxy_host,
        proxy_port,
        configured_ides: ides,
        jetbrains_dir: jetbrains_dir.to_string_lossy().to_string(),
        dir_exists: true,
    })
}

/// Parses a value from Java properties format
fn parse_properties_value(content: &str, key: &str) -> Option<String> {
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

/// Sets JetBrains proxy configuration for all detected IDEs
pub fn set_jetbrains_proxy(proxy_host: &str, proxy_port: u16) -> Result<(), String> {
    let jetbrains_dir = get_jetbrains_dir();

    let ides = find_jetbrains_ides()?;

    if ides.is_empty() {
        // No IDEs found, nothing to configure
        return Ok(());
    }

    for ide in ides {
        let ide_dir = jetbrains_dir.join(&ide);

        // Ensure IDE directory exists
        if !ide_dir.exists() {
            fs::create_dir_all(&ide_dir)
                .map_err(|e| format!("Failed to create IDE directory: {}", e))?;
        }

        let props_path = ide_dir.join("idea.properties");

        // Read existing content or start empty
        let content = if props_path.exists() {
            fs::read_to_string(&props_path)
                .map_err(|e| format!("Failed to read idea.properties: {}", e))?
        } else {
            String::new()
        };

        // Update proxy settings
        let new_content = update_properties_proxy(&content, proxy_host, proxy_port);

        fs::write(&props_path, new_content)
            .map_err(|e| format!("Failed to write idea.properties: {}", e))?;
    }

    Ok(())
}

/// Clears JetBrains proxy configuration for all detected IDEs
pub fn clear_jetbrains_proxy() -> Result<(), String> {
    let jetbrains_dir = get_jetbrains_dir();

    let ides = find_jetbrains_ides()?;

    for ide in ides {
        let props_path = jetbrains_dir.join(&ide).join("idea.properties");

        if !props_path.exists() {
            continue;
        }

        let content = fs::read_to_string(&props_path)
            .map_err(|e| format!("Failed to read idea.properties: {}", e))?;

        // Remove proxy settings
        let new_content = remove_properties_proxy(&content);

        fs::write(&props_path, new_content)
            .map_err(|e| format!("Failed to write idea.properties: {}", e))?;
    }

    Ok(())
}

/// Updates properties content with new proxy values
fn update_properties_proxy(content: &str, host: &str, port: u16) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let mut result: Vec<String> = Vec::new();
    let mut host_set = false;
    let mut port_set = false;

    for line in lines.iter() {
        let trimmed = line.trim();

        if trimmed.starts_with("idea.http.proxy.host") && trimmed.contains('=') {
            result.push(format!("idea.http.proxy.host={}", host));
            host_set = true;
            continue;
        }

        if trimmed.starts_with("idea.http.proxy.port") && trimmed.contains('=') {
            result.push(format!("idea.http.proxy.port={}", port));
            port_set = true;
            continue;
        }

        result.push(line.to_string());
    }

    // Add missing settings
    if !host_set {
        result.push(format!("idea.http.proxy.host={}", host));
    }
    if !port_set {
        result.push(format!("idea.http.proxy.port={}", port));
    }

    result.join("\n")
}

/// Removes proxy settings from properties content
fn remove_properties_proxy(content: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let mut result: Vec<String> = Vec::new();

    for line in lines.iter() {
        let trimmed = line.trim();

        // Skip proxy-related lines
        if trimmed.starts_with("idea.http.proxy.host") ||
           trimmed.starts_with("idea.http.proxy.port") ||
           trimmed.starts_with("idea.http.proxy.nonProxyHosts") {
            continue;
        }

        result.push(line.to_string());
    }

    result.join("\n")
}