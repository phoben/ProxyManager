use std::fs;
use std::path::PathBuf;
use serde::de::DeserializeOwned;
use serde::Serialize;
use dirs::data_local_dir;

pub fn get_app_data_dir() -> Result<PathBuf, String> {
    let base = data_local_dir()
        .ok_or_else(|| "Failed to get system data directory".to_string())?;
    Ok(base.join("ProxyManager"))
}

pub fn ensure_app_data_dir() -> Result<PathBuf, String> {
    let dir = get_app_data_dir()?;
    if !dir.exists() {
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Failed to create app data directory: {}", e))?;
    }
    Ok(dir)
}

pub fn read_json_file<T: DeserializeOwned>(filename: &str) -> Result<T, String> {
    let dir = get_app_data_dir()?;
    let path = dir.join(filename);

    if !path.exists() {
        return Err(format!("Config file {} does not exist", filename));
    }

    let content = fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read {}: {}", filename, e))?;

    serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse {}: {}", filename, e))
}

pub fn write_json_file<T: Serialize>(filename: &str, data: &T) -> Result<(), String> {
    let dir = ensure_app_data_dir()?;
    let path = dir.join(filename);

    let content = serde_json::to_string_pretty(data)
        .map_err(|e| format!("Failed to serialize {}: {}", filename, e))?;

    fs::write(&path, content)
        .map_err(|e| format!("Failed to write {}: {}", filename, e))
}

pub fn ensure_config_with_default<T: DeserializeOwned + Default + Serialize>(
    filename: &str,
) -> Result<T, String> {
    ensure_app_data_dir()?;

    match read_json_file::<T>(filename) {
        Ok(config) => Ok(config),
        Err(e) => {
            // Only create default if file doesn't exist
            if e.contains("does not exist") {
                let default = T::default();
                write_json_file(filename, &default)?;
                Ok(default)
            } else {
                // Propagate other errors (permission, parse errors, etc.)
                Err(e)
            }
        }
    }
}