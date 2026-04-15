use winreg::RegKey;
use winreg::enums::*;
use serde::{Deserialize, Serialize};

const ENV_KEY: &str = "Environment";

/// Represents the current environment proxy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvProxyStatus {
    /// HTTP_PROXY environment variable value
    pub http_proxy: Option<String>,
    /// HTTPS_PROXY environment variable value
    pub https_proxy: Option<String>,
    /// ALL_PROXY environment variable value
    pub all_proxy: Option<String>,
}

/// Opens the Environment registry key with specified permissions
fn open_environment_key(permissions: u32) -> Result<RegKey, String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    hkcu
        .open_subkey_with_flags(ENV_KEY, permissions)
        .map_err(|e| format!("Failed to open Environment key: {}", e))
}

/// Validates a proxy URL format
/// Returns Ok(()) if valid, Err with message if invalid
fn validate_proxy_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("Proxy URL cannot be empty".to_string());
    }

    // Basic validation: should contain at least host:port
    if !trimmed.contains(':') {
        return Err(format!("Invalid proxy URL format: '{}'. Expected 'host:port' or 'protocol://host:port'", trimmed));
    }

    Ok(())
}

/// Reads the current environment proxy variables from registry
///
/// Returns the current values of HTTP_PROXY, HTTPS_PROXY, and ALL_PROXY
/// environment variables from the user's registry hive.
pub fn get_user_env_proxy_status() -> Result<EnvProxyStatus, String> {
    let env_key = open_environment_key(KEY_READ)?;

    // Environment variables may not exist; None is valid
    let http_proxy: Option<String> = env_key.get_value("HTTP_PROXY").ok();
    let https_proxy: Option<String> = env_key.get_value("HTTPS_PROXY").ok();
    let all_proxy: Option<String> = env_key.get_value("ALL_PROXY").ok();

    Ok(EnvProxyStatus {
        http_proxy,
        https_proxy,
        all_proxy,
    })
}

/// Sets user environment proxy variables in registry
///
/// # Arguments
/// * `http_url` - The HTTP proxy URL (e.g., "http://127.0.0.1:7890")
/// * `https_url` - The HTTPS proxy URL (e.g., "http://127.0.0.1:7890")
///
/// # Errors
/// Returns error if URLs are invalid or registry write fails
///
/// # Note
/// ALL_PROXY is set to the http_url value for compatibility with tools
/// that recognize this variable
pub fn set_user_env_proxy(http_url: &str, https_url: &str) -> Result<(), String> {
    // Validate input URLs
    validate_proxy_url(http_url)?;
    validate_proxy_url(https_url)?;

    let env_key = open_environment_key(KEY_WRITE)?;

    env_key
        .set_value("HTTP_PROXY", &http_url)
        .map_err(|e| format!("Failed to set HTTP_PROXY: {}", e))?;

    env_key
        .set_value("HTTPS_PROXY", &https_url)
        .map_err(|e| format!("Failed to set HTTPS_PROXY: {}", e))?;

    env_key
        .set_value("ALL_PROXY", &http_url)
        .map_err(|e| format!("Failed to set ALL_PROXY: {}", e))?;

    // Broadcast environment change to Windows
    broadcast_env_change()?;

    Ok(())
}

/// Clears user environment proxy variables in registry
///
/// Sets HTTP_PROXY, HTTPS_PROXY, and ALL_PROXY to empty strings.
/// New processes will not have proxy environment variables set.
pub fn clear_user_env_proxy() -> Result<(), String> {
    let env_key = open_environment_key(KEY_WRITE)?;

    // Set to empty strings (cleaner than deleting keys)
    env_key
        .set_value("HTTP_PROXY", &"")
        .map_err(|e| format!("Failed to clear HTTP_PROXY: {}", e))?;

    env_key
        .set_value("HTTPS_PROXY", &"")
        .map_err(|e| format!("Failed to clear HTTPS_PROXY: {}", e))?;

    env_key
        .set_value("ALL_PROXY", &"")
        .map_err(|e| format!("Failed to clear ALL_PROXY: {}", e))?;

    // Broadcast environment change to Windows
    broadcast_env_change()?;

    Ok(())
}

/// Broadcasts WM_SETTINGCHANGE to notify Windows of environment variable changes
///
/// This causes applications that listen for environment changes to reload
/// their environment blocks, making the changes take effect immediately
/// without requiring a logout/login.
fn broadcast_env_change() -> Result<(), String> {
    use winapi::um::winuser::{SendMessageTimeoutW, HWND_BROADCAST, WM_SETTINGCHANGE, SMTO_ABORTIFHUNG};
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    let env_str = OsStr::new("Environment");
    let env_wide: Vec<u16> = env_str.encode_wide().chain(std::iter::once(0)).collect();

    let mut result: usize = 0;

    unsafe {
        // SendMessageTimeoutW returns 0 on failure
        let ret = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            env_wide.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            5000,  // 5 second timeout
            &mut result as *mut usize,
        );

        if ret == 0 {
            return Err("Failed to broadcast environment change notification".to_string());
        }
    }

    Ok(())
}