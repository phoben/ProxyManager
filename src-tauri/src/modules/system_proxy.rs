use winreg::RegKey;
use winreg::enums::*;
use serde::{Deserialize, Serialize};

const INTERNET_SETTINGS_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings";

/// Represents the current Windows system proxy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemProxyStatus {
    /// Whether proxy is enabled
    pub proxy_enable: bool,
    /// The proxy server address (e.g., "127.0.0.1:7890")
    pub proxy_server: Option<String>,
}

/// Opens the Internet Settings registry key with specified permissions
fn open_internet_settings_key(permissions: u32) -> Result<RegKey, String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    hkcu
        .open_subkey_with_flags(INTERNET_SETTINGS_KEY, permissions)
        .map_err(|e| format!("Failed to open Internet Settings key: {}", e))
}

/// Reads the current Windows system proxy configuration from registry
pub fn get_system_proxy_status() -> Result<SystemProxyStatus, String> {
    let internet_settings = open_internet_settings_key(KEY_READ)?;

    // ProxyEnable may not exist if proxy was never configured; default to false
    let proxy_enable: u32 = internet_settings
        .get_value("ProxyEnable")
        .unwrap_or(0);

    let proxy_server: Option<String> = internet_settings
        .get_value("ProxyServer")
        .ok();

    Ok(SystemProxyStatus {
        proxy_enable: proxy_enable != 0,
        proxy_server,
    })
}

/// Enables Windows system proxy with the specified proxy URL
///
/// # Arguments
/// * `proxy_url` - The proxy address (e.g., "127.0.0.1:7890")
///
/// # Errors
/// Returns error if proxy_url is empty or registry write fails
pub fn set_system_proxy(proxy_url: &str) -> Result<(), String> {
    // Validate proxy_url
    if proxy_url.trim().is_empty() {
        return Err("Proxy URL cannot be empty".to_string());
    }

    let internet_settings = open_internet_settings_key(KEY_WRITE)?;

    internet_settings
        .set_value("ProxyEnable", &1u32)
        .map_err(|e| format!("Failed to set ProxyEnable: {}", e))?;

    internet_settings
        .set_value("ProxyServer", &proxy_url)
        .map_err(|e| format!("Failed to set ProxyServer: {}", e))?;

    // Notify Windows of the change
    notify_system_proxy_changed()?;

    Ok(())
}

/// Disables Windows system proxy
pub fn disable_system_proxy() -> Result<(), String> {
    let internet_settings = open_internet_settings_key(KEY_WRITE)?;

    internet_settings
        .set_value("ProxyEnable", &0u32)
        .map_err(|e| format!("Failed to set ProxyEnable: {}", e))?;

    // Notify Windows of the change
    notify_system_proxy_changed()?;

    Ok(())
}

/// Notifies Windows that proxy settings have changed
/// Uses WinINet API to trigger immediate refresh
fn notify_system_proxy_changed() -> Result<(), String> {
    use winapi::um::wininet::{InternetSetOptionA, INTERNET_OPTION_SETTINGS_CHANGED, INTERNET_OPTION_REFRESH};

    unsafe {
        // INTERNET_OPTION_SETTINGS_CHANGED: Informs system that settings changed
        if InternetSetOptionA(std::ptr::null_mut(), INTERNET_OPTION_SETTINGS_CHANGED, std::ptr::null_mut(), 0) == 0 {
            return Err("Failed to notify Windows of settings change".to_string());
        }

        // INTERNET_OPTION_REFRESH: Forces immediate refresh of proxy settings
        if InternetSetOptionA(std::ptr::null_mut(), INTERNET_OPTION_REFRESH, std::ptr::null_mut(), 0) == 0 {
            return Err("Failed to refresh Windows proxy settings".to_string());
        }
    }

    Ok(())
}