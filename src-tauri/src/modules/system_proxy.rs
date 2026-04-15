use winreg::RegKey;
use winreg::enums::*;
use serde::{Deserialize, Serialize};

const INTERNET_SETTINGS_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemProxyStatus {
    pub proxy_enable: bool,
    pub proxy_server: Option<String>,
}

pub fn get_system_proxy_status() -> Result<SystemProxyStatus, String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let internet_settings = hkcu
        .open_subkey(INTERNET_SETTINGS_KEY)
        .map_err(|e| format!("Failed to open Internet Settings key: {}", e))?;

    let proxy_enable: u32 = internet_settings
        .get_value("ProxyEnable")
        .map_err(|e| format!("Failed to read ProxyEnable: {}", e))?;

    let proxy_server: Option<String> = internet_settings
        .get_value("ProxyServer")
        .ok();

    Ok(SystemProxyStatus {
        proxy_enable: proxy_enable != 0,
        proxy_server,
    })
}

pub fn set_system_proxy(proxy_url: &str) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let internet_settings = hkcu
        .open_subkey_with_flags(INTERNET_SETTINGS_KEY, KEY_WRITE)
        .map_err(|e| format!("Failed to open Internet Settings key for writing: {}", e))?;

    internet_settings
        .set_value("ProxyEnable", &1u32)
        .map_err(|e| format!("Failed to set ProxyEnable: {}", e))?;

    internet_settings
        .set_value("ProxyServer", &proxy_url)
        .map_err(|e| format!("Failed to set ProxyServer: {}", e))?;

    // Notify Windows of the change
    notify_system_proxy_changed();

    Ok(())
}

pub fn disable_system_proxy() -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let internet_settings = hkcu
        .open_subkey_with_flags(INTERNET_SETTINGS_KEY, KEY_WRITE)
        .map_err(|e| format!("Failed to open Internet Settings key for writing: {}", e))?;

    internet_settings
        .set_value("ProxyEnable", &0u32)
        .map_err(|e| format!("Failed to set ProxyEnable: {}", e))?;

    // Notify Windows of the change
    notify_system_proxy_changed();

    Ok(())
}

fn notify_system_proxy_changed() {
    // Use winapi to notify the system that proxy settings changed
    // This triggers INTERNET_OPTION_SETTINGS_CHANGED and INTERNET_OPTION_REFRESH
    use winapi::um::wininet::{InternetSetOption, INTERNET_OPTION_SETTINGS_CHANGED, INTERNET_OPTION_REFRESH};

    unsafe {
        InternetSetOption(std::ptr::null_mut(), INTERNET_OPTION_SETTINGS_CHANGED, std::ptr::null_mut(), 0);
        InternetSetOption(std::ptr::null_mut(), INTERNET_OPTION_REFRESH, std::ptr::null_mut(), 0);
    }
}