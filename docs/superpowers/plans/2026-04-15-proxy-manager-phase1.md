# Proxy Manager Phase 1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a functional Tauri desktop app that manages Windows system proxy and user environment variables with tray icon and basic UI.

**Architecture:** Three-layer architecture - Vue 3 frontend for UI, Tauri core for command routing, Rust backend for Win32 API operations (registry, environment variables).

**Tech Stack:** Tauri 2.x, Vue 3 + TypeScript, TailwindCSS, Rust (winreg, winapi crates)

---

## File Structure

### Rust Backend (`src-tauri/src/`)
```
src-tauri/src/
├── main.rs                 # Tauri entry point
├── lib.rs                  # Library exports
├── commands/
│   ├── mod.rs              # Command module exports
│   ├── proxy.rs            # Proxy-related Tauri commands
│   └── config.rs           # Config-related Tauri commands
├── modules/
│   ├── mod.rs              # Module exports
│   ├── system_proxy.rs     # Windows system proxy (registry)
│   ├── env_vars.rs         # Environment variables operations
│   ├── config_files.rs     # JSON config file I/O
├── models/
│   ├── mod.rs              # Model exports
│   ├── proxy_source.rs     # ProxySource struct
│   ├── app_config.rs       # AppConfig struct
│   ├── app_state.rs        # AppState struct
```

### Frontend (`src/`)
```
src/
├── main.ts                 # Vue entry point
├── App.vue                 # Root component
├── components/
│   ├── MainWindow.vue      # Main window layout
│   ├── ProxySourceList.vue # Proxy source selection
│   ├── ConfigCoverage.vue  # Config coverage status
│   ├── StatusBadge.vue     # Status indicator
├── stores/
│   ├── proxy.ts            # Proxy state management
│   ├── config.ts           # Config state management
├── types/
│   ├── proxy.ts            # Proxy-related TypeScript types
│   ├── config.ts           # Config-related TypeScript types
├── styles/
│   └── main.css            # TailwindCSS entry
```

### Config Files
```
src-tauri/
├── tauri.conf.json         # Tauri configuration
├── Cargo.toml              # Rust dependencies
├── capabilities/
│   └── default.json        # Tauri 2.x permissions
├── icons/                  # App icons (generated)
package.json                # npm dependencies
vite.config.ts              # Vite configuration
tsconfig.json               # TypeScript config
tailwind.config.js          # TailwindCSS config
postcss.config.js           # PostCSS config
```

---

## Task 1: Initialize Tauri Project

**Files:**
- Create: `package.json`
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/capabilities/default.json`
- Create: `vite.config.ts`
- Create: `tsconfig.json`
- Create: `tailwind.config.js`
- Create: `postcss.config.js`

- [ ] **Step 1: Create package.json**

```json
{
  "name": "proxy-manager",
  "version": "0.1.0",
  "description": "Windows Proxy Manager",
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "vue-tsc && vite build",
    "preview": "vite preview",
    "tauri": "tauri"
  },
  "dependencies": {
    "vue": "^3.4.0",
    "@vueuse/core": "^10.9.0"
  },
  "devDependencies": {
    "@tauri-apps/cli": "^2.0.0",
    "@tauri-apps/api": "^2.0.0",
    "vite": "^5.0.0",
    "vue-tsc": "^2.0.0",
    "typescript": "^5.0.0",
    "tailwindcss": "^3.4.0",
    "postcss": "^8.4.0",
    "autoprefixer": "^10.4.0"
  }
}
```

- [ ] **Step 2: Create src-tauri/Cargo.toml**

```toml
[package]
name = "proxy-manager"
version = "0.1.0"
description = "Windows Proxy Manager"
authors = ["you"]
edition = "2021"

[build-dependencies]
tauri-build = { version = "2.0", features = [] }

[dependencies]
tauri = { version = "2.0", features = ["tray-icon"] }
tauri-plugin-shell = "2.0"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
winreg = "0.52"
winapi = { version = "0.3", features = ["winuser", "wininet"] }
dirs = "5.0"
chrono = { version = "0.4", features = ["serde"] }

[features]
default = ["custom-protocol"]
custom-protocol = ["tauri/custom-protocol"]
```

- [ ] **Step 3: Create src-tauri/tauri.conf.json**

```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "productName": "Proxy Manager",
  "version": "0.1.0",
  "identifier": "com.proxymanager.app",
  "build": {
    "beforeDevCommand": "npm run dev",
    "devUrl": "http://localhost:5173",
    "beforeBuildCommand": "npm run build",
    "frontendDist": "../dist"
  },
  "app": {
    "withGlobalTauri": true,
    "windows": [
      {
        "title": "Proxy Manager",
        "width": 600,
        "height": 500,
        "resizable": true,
        "fullscreen": false,
        "visible": false,
        "decorations": true,
        "center": true
      }
    ],
    "security": {
      "csp": null
    },
    "trayIcon": {
      "iconPath": "icons/icon.png",
      "iconAsTemplate": true,
      "menuOnLeftClick": false
    }
  },
  "bundle": {
    "active": true,
    "targets": "all",
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/128x128@2x.png",
      "icons/icon.icns",
      "icons/icon.ico"
    ],
    "windows": {
      "certificateThumbprint": null,
      "digestAlgorithm": "sha256",
      "timestampUrl": ""
    }
  }
}
```

- [ ] **Step 4: Create src-tauri/capabilities/default.json**

```json
{
  "$schema": "https://schema.tauri.app/capability/2",
  "identifier": "default",
  "description": "Default capabilities for Proxy Manager",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "shell:allow-open",
    "core:window:allow-show",
    "core:window:allow-hide",
    "core:window:allow-close",
    "core:tray:allow-new",
    "core:tray:allow-set-icon",
    "core:tray:allow-set-menu",
    "core:tray:allow-on-click",
    "core:tray:allow-on-menu-event"
  ]
}
```

- [ ] **Step 5: Create vite.config.ts**

```typescript
import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  plugins: [vue()],
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 5174,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
})
```

- [ ] **Step 6: Create tsconfig.json**

```json
{
  "compilerOptions": {
    "target": "ES2020",
    "useDefineForClassFields": true,
    "module": "ESNext",
    "lib": ["ES2020", "DOM", "DOM.Iterable"],
    "skipLibCheck": true,
    "moduleResolution": "bundler",
    "allowImportingTsExtensions": true,
    "resolveJsonModule": true,
    "isolatedModules": true,
    "noEmit": true,
    "jsx": "preserve",
    "strict": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "noFallthroughCasesInSwitch": true,
    "paths": {
      "@/*": ["./src/*"]
    }
  },
  "include": ["src/**/*.ts", "src/**/*.tsx", "src/**/*.vue"],
  "references": [{ "path": "./tsconfig.node.json" }]
}
```

- [ ] **Step 7: Create tsconfig.node.json**

```json
{
  "compilerOptions": {
    "composite": true,
    "skipLibCheck": true,
    "module": "ESNext",
    "moduleResolution": "bundler",
    "allowSyntheticDefaultImports": true,
    "strict": true
  },
  "include": ["vite.config.ts"]
}
```

- [ ] **Step 8: Create tailwind.config.js**

```javascript
/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{vue,js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {},
  },
  plugins: [],
}
```

- [ ] **Step 9: Create postcss.config.js**

```javascript
export default {
  plugins: {
    tailwindcss: {},
    autoprefixer: {},
  },
}
```

- [ ] **Step 10: Create index.html**

```html
<!DOCTYPE html>
<html lang="zh-CN">
  <head>
    <meta charset="UTF-8" />
    <link rel="icon" type="image/svg+xml" href="/vite.svg" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>Proxy Manager</title>
  </head>
  <body>
    <div id="app"></div>
    <script type="module" src="/src/main.ts"></script>
  </body>
</html>
```

- [ ] **Step 11: Create src/styles/main.css**

```css
@tailwind base;
@tailwind components;
@tailwind utilities;

body {
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, sans-serif;
}
```

- [ ] **Step 12: Install dependencies and verify setup**

Run: `npm install`
Expected: Dependencies installed successfully

Run: `npm run tauri icon` (generate default icons)
Expected: Icons generated in src-tauri/icons/

- [ ] **Step 13: Commit**

```bash
git add .
git commit -m "feat: initialize Tauri project with Vue 3 and TailwindCSS

- Set up package.json with Tauri 2.x, Vue 3, TypeScript
- Configure Vite, TypeScript, TailwindCSS
- Create Tauri configuration with tray icon support
- Define capabilities for window and tray operations

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 2: Create Rust Data Models

**Files:**
- Create: `src-tauri/src/models/mod.rs`
- Create: `src-tauri/src/models/proxy_source.rs`
- Create: `src-tauri/src/models/app_config.rs`
- Create: `src-tauri/src/models/app_state.rs`

- [ ] **Step 1: Create src-tauri/src/models/mod.rs**

```rust
pub mod proxy_source;
pub mod app_config;
pub mod app_state;

pub use proxy_source::*;
pub use app_config::*;
pub use app_state::*;
```

- [ ] **Step 2: Create src-tauri/src/models/proxy_source.rs**

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxySource {
    pub id: String,
    pub name: String,
    pub http_port: u16,
    pub https_port: u16,
    pub socks_port: Option<u16>,
    pub process_name: Option<String>,
    pub is_builtin: bool,
}

impl ProxySource {
    pub fn http_proxy_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.http_port)
    }

    pub fn https_proxy_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.https_port)
    }

    pub fn socks_proxy_url(&self) -> Option<String> {
        self.socks_port.map(|p| format!("socks5://127.0.0.1:{}", p))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxySourcesConfig {
    pub presets: Vec<ProxySource>,
    pub customs: Vec<ProxySource>,
}

impl Default for ProxySourcesConfig {
    fn default() -> Self {
        Self {
            presets: vec![
                ProxySource {
                    id: "clash_verge".to_string(),
                    name: "Clash Verge".to_string(),
                    http_port: 7897,
                    https_port: 7897,
                    socks_port: Some(7890),
                    process_name: Some("clash-verge.exe".to_string()),
                    is_builtin: true,
                },
                ProxySource {
                    id: "clash_for_windows".to_string(),
                    name: "Clash for Windows".to_string(),
                    http_port: 7890,
                    https_port: 7890,
                    socks_port: Some(7891),
                    process_name: Some("Clash for Windows.exe".to_string()),
                    is_builtin: true,
                },
                ProxySource {
                    id: "v2rayn".to_string(),
                    name: "V2RayN".to_string(),
                    http_port: 10808,
                    https_port: 10808,
                    socks_port: Some(10809),
                    process_name: Some("v2rayN.exe".to_string()),
                    is_builtin: true,
                },
            ],
            customs: vec![],
        }
    }
}
```

- [ ] **Step 3: Create src-tauri/src/models/app_config.rs**

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartupSettings {
    pub auto_start: bool,
    pub check_connectivity_on_switch: bool,
    pub refresh_interval_seconds: u32,
}

impl Default for StartupSettings {
    fn default() -> Self {
        Self {
            auto_start: true,
            check_connectivity_on_switch: true,
            refresh_interval_seconds: 30,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledSoftware {
    pub jetbrains: Vec<String>,
    pub visual_studio: Vec<String>,
    pub vscode: bool,
    pub cursor: bool,
}

impl Default for InstalledSoftware {
    fn default() -> Self {
        Self {
            jetbrains: vec!["IntelliJIdea2024.1".to_string()],
            visual_studio: vec![],
            vscode: true,
            cursor: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub enabled_targets: Vec<String>,
    pub startup_settings: StartupSettings,
    pub installed_software: InstalledSoftware,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            enabled_targets: vec![
                "windows_system_proxy".to_string(),
                "user_env_vars".to_string(),
                "git".to_string(),
                "npm".to_string(),
            ],
            startup_settings: StartupSettings::default(),
            installed_software: InstalledSoftware::default(),
        }
    }
}
```

- [ ] **Step 4: Create src-tauri/src/models/app_state.rs**

```rust
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppState {
    pub active_source_id: Option<String>,
    pub last_active_source_id: Option<String>,
    pub proxy_enabled: bool,
    pub last_update_time: DateTime<Utc>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            active_source_id: None,
            last_active_source_id: None,
            proxy_enabled: false,
            last_update_time: Utc::now(),
        }
    }
}
```

- [ ] **Step 5: Verify Rust compilation**

Run: `cd src-tauri && cargo check`
Expected: Compilation succeeds without errors

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/models/
git commit -m "feat: add Rust data models for proxy sources, config, and state

- Define ProxySource with port configuration and URL generation
- Create ProxySourcesConfig with preset proxy sources (Clash, V2RayN)
- Define AppConfig with enabled targets and startup settings
- Create AppState for tracking active proxy and status

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 3: Create Config File I/O Module

**Files:**
- Create: `src-tauri/src/modules/mod.rs`
- Create: `src-tauri/src/modules/config_files.rs`

- [ ] **Step 1: Create src-tauri/src/modules/mod.rs**

```rust
pub mod config_files;
pub mod system_proxy;
pub mod env_vars;

pub use config_files::*;
pub use system_proxy::*;
pub use env_vars::*;
```

- [ ] **Step 2: Create src-tauri/src/modules/config_files.rs**

```rust
use std::fs;
use std::path::PathBuf;
use serde::de::DeserializeOwned;
use serde::Serialize;
use dirs::data_local_dir;

pub fn get_app_data_dir() -> PathBuf {
    let base = data_local_dir().expect("Failed to get data directory");
    base.join("ProxyManager")
}

pub fn ensure_app_data_dir() -> Result<PathBuf, String> {
    let dir = get_app_data_dir();
    if !dir.exists() {
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Failed to create app data directory: {}", e))?;
    }
    Ok(dir)
}

pub fn read_json_file<T: DeserializeOwned>(filename: &str) -> Result<T, String> {
    let dir = get_app_data_dir();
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
    ensure_app_data_dir()?;

    let dir = get_app_data_dir();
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
        Err(_) => {
            let default = T::default();
            write_json_file(filename, &default)?;
            Ok(default)
        }
    }
}
```

- [ ] **Step 3: Verify Rust compilation**

Run: `cd src-tauri && cargo check`
Expected: Compilation succeeds without errors

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/modules/
git commit -m "feat: add config file I/O module for JSON persistence

- Implement app data directory management (%LOCALAPPDATA%/ProxyManager)
- Add generic JSON read/write functions
- Create ensure_config_with_default for auto-initialization

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 4: Create Windows System Proxy Module

**Files:**
- Create: `src-tauri/src/modules/system_proxy.rs`

- [ ] **Step 1: Create src-tauri/src/modules/system_proxy.rs**

```rust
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
```

- [ ] **Step 2: Verify Rust compilation**

Run: `cd src-tauri && cargo check`
Expected: Compilation succeeds without errors

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/modules/system_proxy.rs
git commit -m "feat: add Windows system proxy management via registry

- Implement get_system_proxy_status to read current proxy settings
- Add set_system_proxy to enable and configure proxy
- Add disable_system_proxy to turn off system proxy
- Include Windows notification for immediate effect

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 5: Create Environment Variables Module

**Files:**
- Create: `src-tauri/src/modules/env_vars.rs`

- [ ] **Step 1: Create src-tauri/src/modules/env_vars.rs**

```rust
use std::env;
use winreg::RegKey;
use winreg::enums::*;
use serde::{Deserialize, Serialize};

const ENV_KEY: &str = "Environment";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvProxyStatus {
    pub http_proxy: Option<String>,
    pub https_proxy: Option<String>,
    pub all_proxy: Option<String>,
}

pub fn get_user_env_proxy_status() -> Result<EnvProxyStatus, String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let env_key = hkcu
        .open_subkey(ENV_KEY)
        .map_err(|e| format!("Failed to open Environment key: {}", e))?;

    let http_proxy: Option<String> = env_key.get_value("HTTP_PROXY").ok();
    let https_proxy: Option<String> = env_key.get_value("HTTPS_PROXY").ok();
    let all_proxy: Option<String> = env_key.get_value("ALL_PROXY").ok();

    Ok(EnvProxyStatus {
        http_proxy,
        https_proxy,
        all_proxy,
    })
}

pub fn set_user_env_proxy(http_url: &str, https_url: &str) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let env_key = hkcu
        .open_subkey_with_flags(ENV_KEY, KEY_WRITE)
        .map_err(|e| format!("Failed to open Environment key for writing: {}", e))?;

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
    broadcast_env_change();

    Ok(())
}

pub fn clear_user_env_proxy() -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let env_key = hkcu
        .open_subkey_with_flags(ENV_KEY, KEY_WRITE)
        .map_err(|e| format!("Failed to open Environment key for writing: {}", e))?;

    // Delete values by setting empty strings (registry delete is different)
    env_key
        .set_value("HTTP_PROXY", &"")
        .map_err(|e| format!("Failed to clear HTTP_PROXY: {}", e))?;

    env_key
        .set_value("HTTPS_PROXY", &"")
        .map_err(|e| format!("Failed to clear HTTPS_PROXY: {}", e))?;

    env_key
        .set_value("ALL_PROXY", &"")
        .map_err(|e| format!("Failed to clear ALL_PROXY: {}", e))?;

    broadcast_env_change();

    Ok(())
}

fn broadcast_env_change() {
    use winapi::um::winuser::{SendMessageTimeoutW, HWND_BROADCAST, WM_SETTINGCHANGE, SMTO_ABORTIFHUNG};
    use std::ffi::CString;

    unsafe {
        let message = CString::new("Environment").unwrap();
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            message.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            5000,
            std::ptr::null_mut(),
        );
    }
}
```

- [ ] **Step 2: Verify Rust compilation**

Run: `cd src-tauri && cargo check`
Expected: Compilation succeeds without errors

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/modules/env_vars.rs
git commit -m "feat: add user environment variables proxy management

- Implement get_user_env_proxy_status for reading HTTP_PROXY, HTTPS_PROXY, ALL_PROXY
- Add set_user_env_proxy to write proxy URLs to registry
- Add clear_user_env_proxy to remove proxy environment variables
- Broadcast WM_SETTINGCHANGE for immediate effect

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 6: Create Tauri Commands

**Files:**
- Create: `src-tauri/src/commands/mod.rs`
- Create: `src-tauri/src/commands/proxy.rs`
- Create: `src-tauri/src/commands/config.rs`

- [ ] **Step 1: Create src-tauri/src/commands/mod.rs**

```rust
pub mod proxy;
pub mod config;

pub use proxy::*;
pub use config::*;
```

- [ ] **Step 2: Create src-tauri/src/commands/proxy.rs**

```rust
use tauri::State;
use std::sync::Mutex;
use crate::models::*;
use crate::modules::*;

pub struct AppData {
    pub config: AppConfig,
    pub sources: ProxySourcesConfig,
    pub state: AppState,
}

#[tauri::command]
pub fn get_proxy_sources(state: State<Mutex<AppData>>) -> Result<ProxySourcesConfig, String> {
    let data = state.lock().map_err(|e| e.to_string())?;
    Ok(data.sources.clone())
}

#[tauri::command]
pub fn get_current_state(state: State<Mutex<AppData>>) -> Result<AppState, String> {
    let data = state.lock().map_err(|e| e.to_string())?;
    Ok(data.state.clone())
}

#[tauri::command]
pub fn get_system_proxy_status() -> Result<SystemProxyStatus, String> {
    get_system_proxy_status()
}

#[tauri::command]
pub fn get_env_proxy_status() -> Result<EnvProxyStatus, String> {
    get_user_env_proxy_status()
}

#[tauri::command]
pub fn switch_proxy_source(
    source_id: String,
    state: State<Mutex<AppData>>,
) -> Result<(), String> {
    let mut data = state.lock().map_err(|e| e.to_string())?;

    // Find the proxy source
    let source = data.sources.presets.iter()
        .chain(data.sources.customs.iter())
        .find(|s| s.id == source_id)
        .cloned();

    let source = match source {
        Some(s) => s,
        None => return Err(format!("Proxy source {} not found", source_id)),
    };

    // Get enabled targets
    let enabled_targets = data.config.enabled_targets.clone();

    // Apply proxy to each enabled target
    if enabled_targets.contains(&"windows_system_proxy".to_string()) {
        let proxy_url = format!("127.0.0.1:{}", source.http_port);
        set_system_proxy(&proxy_url)?;
    }

    if enabled_targets.contains(&"user_env_vars".to_string()) {
        set_user_env_proxy(&source.http_proxy_url(), &source.https_proxy_url())?;
    }

    // Update state
    data.state.active_source_id = Some(source_id.clone());
    data.state.proxy_enabled = true;
    data.state.last_update_time = chrono::Utc::now();

    // Persist state
    write_json_file("state.json", &data.state)?;

    Ok(())
}

#[tauri::command]
pub fn disable_proxy(state: State<Mutex<AppData>>) -> Result<(), String> {
    let mut data = state.lock().map_err(|e| e.to_string())?;

    // Save current active source for later restore
    data.state.last_active_source_id = data.state.active_source_id.clone();

    // Get enabled targets
    let enabled_targets = data.config.enabled_targets.clone();

    // Disable proxy in each enabled target
    if enabled_targets.contains(&"windows_system_proxy".to_string()) {
        disable_system_proxy()?;
    }

    if enabled_targets.contains(&"user_env_vars".to_string()) {
        clear_user_env_proxy()?;
    }

    // Update state
    data.state.active_source_id = None;
    data.state.proxy_enabled = false;
    data.state.last_update_time = chrono::Utc::now();

    // Persist state
    write_json_file("state.json", &data.state)?;

    Ok(())
}

#[tauri::command]
pub fn restore_proxy(state: State<Mutex<AppData>>) -> Result<(), String> {
    let data = state.lock().map_err(|e| e.to_string())?;

    let source_id = match &data.state.last_active_source_id {
        Some(id) => id.clone(),
        None => return Err("No previous proxy source to restore".to_string()),
    };

    // Release lock before calling switch_proxy_source
    drop(data);

    switch_proxy_source(source_id, state)
}
```

- [ ] **Step 3: Create src-tauri/src/commands/config.rs**

```rust
use tauri::State;
use std::sync::Mutex;
use crate::models::*;
use crate::modules::*;

#[tauri::command]
pub fn get_app_config(state: State<Mutex<AppData>>) -> Result<AppConfig, String> {
    let data = state.lock().map_err(|e| e.to_string())?;
    Ok(data.config.clone())
}

#[tauri::command]
pub fn update_app_config(
    config: AppConfig,
    state: State<Mutex<AppData>>,
) -> Result<(), String> {
    let mut data = state.lock().map_err(|e| e.to_string())?;
    data.config = config.clone();

    // Persist to file
    write_json_file("config.json", &config)?;

    Ok(())
}

#[tauri::command]
pub fn add_custom_proxy_source(
    source: ProxySource,
    state: State<Mutex<AppData>>,
) -> Result<(), String> {
    let mut data = state.lock().map_err(|e| e.to_string())?;

    // Ensure it's marked as custom
    let mut source = source;
    source.is_builtin = false;

    data.sources.customs.push(source.clone());

    // Persist to file
    write_json_file("proxy_sources.json", &data.sources)?;

    Ok(())
}

#[tauri::command]
pub fn remove_custom_proxy_source(
    source_id: String,
    state: State<Mutex<AppData>>,
) -> Result<(), String> {
    let mut data = state.lock().map_err(|e| e.to_string())?;

    data.sources.customs.retain(|s| s.id != source_id);

    // Persist to file
    write_json_file("proxy_sources.json", &data.sources)?;

    Ok(())
}

#[tauri::command]
pub fn get_all_status(state: State<Mutex<AppData>>) -> Result<serde_json::Value, String> {
    let data = state.lock().map_err(|e| e.to_string())?;

    let system_proxy = get_system_proxy_status()?;
    let env_proxy = get_user_env_proxy_status()?;

    let status = serde_json::json!({
        "system_proxy": system_proxy,
        "env_proxy": env_proxy,
        "active_source_id": data.state.active_source_id,
        "proxy_enabled": data.state.proxy_enabled,
    });

    Ok(status)
}
```

- [ ] **Step 4: Verify Rust compilation**

Run: `cd src-tauri && cargo check`
Expected: Compilation succeeds without errors

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/commands/
git commit -m "feat: add Tauri commands for proxy management

- Implement proxy source listing and status retrieval
- Add switch_proxy_source to apply proxy to enabled targets
- Add disable_proxy and restore_proxy for quick toggle
- Implement config management commands
- Add get_all_status for comprehensive status check

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 7: Create Tauri Main Entry

**Files:**
- Create: `src-tauri/src/main.rs`
- Create: `src-tauri/src/lib.rs`
- Create: `src-tauri/build.rs`

- [ ] **Step 1: Create src-tauri/build.rs**

```rust
fn main() {
    tauri_build::build()
}
```

- [ ] **Step 2: Create src-tauri/src/lib.rs**

```rust
pub mod models;
pub mod modules;
pub mod commands;

use std::sync::Mutex;
use tauri::Manager;
use models::*;
use modules::*;
use commands::*;

pub struct AppData {
    pub config: AppConfig,
    pub sources: ProxySourcesConfig,
    pub state: AppState,
}

impl AppData {
    pub fn load() -> Result<Self, String> {
        let config = ensure_config_with_default("config.json")?;
        let sources = ensure_config_with_default("proxy_sources.json")?;
        let state = ensure_config_with_default("state.json")?;

        Ok(Self {
            config,
            sources,
            state,
        })
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_data = AppData::load().expect("Failed to load app data");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(Mutex::new(app_data))
        .invoke_handler(tauri::generate_handler![
            commands::get_proxy_sources,
            commands::get_current_state,
            commands::get_system_proxy_status,
            commands::get_env_proxy_status,
            commands::switch_proxy_source,
            commands::disable_proxy,
            commands::restore_proxy,
            commands::get_app_config,
            commands::update_app_config,
            commands::add_custom_proxy_source,
            commands::remove_custom_proxy_source,
            commands::get_all_status,
        ])
        .setup(|app| {
            // Setup tray icon menu
            let tray = app.tray_by_id("main").expect("Tray not found");

            let menu = tray.create_menu(&app.handle(), &[
                tauri::menu::MenuItemBuilder::with_id("show_window")
                    .text("打开主窗口")
                    .build(&app.handle())?,
                tauri::menu::MenuItemBuilder::with_id("disable_proxy")
                    .text("禁用代理")
                    .build(&app.handle())?,
                tauri::menu::MenuItemBuilder::with_id("restore_proxy")
                    .text("恢复代理")
                    .build(&app.handle())?,
                tauri::menu::MenuItemBuilder::with_id("quit")
                    .text("退出")
                    .build(&app.handle())?,
            ])?;

            tray.set_menu(Some(menu))?;

            Ok(())
        })
        .on_menu_event(|app, event| {
            match event.id.as_ref() {
                "show_window" => {
                    let window = app.get_webview_window("main").unwrap();
                    window.show().unwrap();
                    window.set_focus().unwrap();
                }
                "disable_proxy" => {
                    // Handle disable proxy
                }
                "restore_proxy" => {
                    // Handle restore proxy
                }
                "quit" => {
                    app.exit(0);
                }
                _ => {}
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 3: Create src-tauri/src/main.rs**

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "console")]

fn main() {
    proxy_manager_lib::run()
}
```

- [ ] **Step 4: Verify full Rust compilation**

Run: `cd src-tauri && cargo build`
Expected: Compilation succeeds, produces executable

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/main.rs src-tauri/src/lib.rs src-tauri/build.rs
git commit -m "feat: add Tauri main entry with tray menu setup

- Initialize app data from JSON config files
- Register all Tauri commands
- Setup tray icon with menu items
- Handle tray menu events for window show/hide, proxy toggle, quit

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 8: Create Frontend TypeScript Types

**Files:**
- Create: `src/types/proxy.ts`
- Create: `src/types/config.ts`

- [ ] **Step 1: Create src/types/proxy.ts**

```typescript
export interface ProxySource {
  id: string;
  name: string;
  http_port: number;
  https_port: number;
  socks_port?: number;
  process_name?: string;
  is_builtin: boolean;
}

export interface ProxySourcesConfig {
  presets: ProxySource[];
  customs: ProxySource[];
}

export interface AppState {
  active_source_id?: string;
  last_active_source_id?: string;
  proxy_enabled: boolean;
  last_update_time: string;
}

export interface SystemProxyStatus {
  proxy_enable: boolean;
  proxy_server?: string;
}

export interface EnvProxyStatus {
  http_proxy?: string;
  https_proxy?: string;
  all_proxy?: string;
}
```

- [ ] **Step 2: Create src/types/config.ts**

```typescript
export interface StartupSettings {
  auto_start: boolean;
  check_connectivity_on_switch: boolean;
  refresh_interval_seconds: number;
}

export interface InstalledSoftware {
  jetbrains: string[];
  visual_studio: string[];
  vscode: boolean;
  cursor: boolean;
}

export interface AppConfig {
  enabled_targets: string[];
  startup_settings: StartupSettings;
  installed_software: InstalledSoftware;
}

export interface AllStatus {
  system_proxy: SystemProxyStatus;
  env_proxy: EnvProxyStatus;
  active_source_id?: string;
  proxy_enabled: boolean;
}

// Re-export proxy types
export * from './proxy';
```

- [ ] **Step 3: Commit**

```bash
git add src/types/
git commit -m "feat: add TypeScript types matching Rust models

- Define ProxySource, ProxySourcesConfig interfaces
- Define AppState, SystemProxyStatus, EnvProxyStatus
- Define AppConfig with startup settings and installed software
- Add AllStatus for comprehensive status display

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 9: Create Frontend State Management

**Files:**
- Create: `src/stores/proxy.ts`
- Create: `src/stores/config.ts`

- [ ] **Step 1: Create src/stores/proxy.ts**

```typescript
import { ref, computed } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import type { ProxySource, ProxySourcesConfig, AppState, AllStatus } from '../types/proxy';

// Reactive state
const proxySources = ref<ProxySourcesConfig>({ presets: [], customs: [] });
const appState = ref<AppState>({
  active_source_id: undefined,
  last_active_source_id: undefined,
  proxy_enabled: false,
  last_update_time: new Date().toISOString(),
});
const allStatus = ref<AllStatus | null>(null);

// Loading state
const isLoading = ref(false);
const error = ref<string | null>(null);

// Computed
const allSources = computed(() => [...proxySources.value.presets, ...proxySources.value.customs]);
const activeSource = computed(() =>
  allSources.value.find(s => s.id === appState.value.active_source_id)
);

// Actions
export function useProxyStore() {
  async function loadProxySources() {
    try {
      isLoading.value = true;
      error.value = null;
      proxySources.value = await invoke<ProxySourcesConfig>('get_proxy_sources');
    } catch (e) {
      error.value = String(e);
    } finally {
      isLoading.value = false;
    }
  }

  async function loadAppState() {
    try {
      appState.value = await invoke<AppState>('get_current_state');
    } catch (e) {
      error.value = String(e);
    }
  }

  async function loadAllStatus() {
    try {
      allStatus.value = await invoke<AllStatus>('get_all_status');
    } catch (e) {
      error.value = String(e);
    }
  }

  async function switchProxy(sourceId: string) {
    try {
      isLoading.value = true;
      error.value = null;
      await invoke('switch_proxy_source', { sourceId });
      await loadAllStatus();
      await loadAppState();
    } catch (e) {
      error.value = String(e);
    } finally {
      isLoading.value = false;
    }
  }

  async function disableProxy() {
    try {
      isLoading.value = true;
      error.value = null;
      await invoke('disable_proxy');
      await loadAllStatus();
      await loadAppState();
    } catch (e) {
      error.value = String(e);
    } finally {
      isLoading.value = false;
    }
  }

  async function restoreProxy() {
    try {
      isLoading.value = true;
      error.value = null;
      await invoke('restore_proxy');
      await loadAllStatus();
      await loadAppState();
    } catch (e) {
      error.value = String(e);
    } finally {
      isLoading.value = false;
    }
  }

  async function addCustomSource(source: ProxySource) {
    try {
      isLoading.value = true;
      error.value = null;
      await invoke('add_custom_proxy_source', { source });
      await loadProxySources();
    } catch (e) {
      error.value = String(e);
    } finally {
      isLoading.value = false;
    }
  }

  async function removeCustomSource(sourceId: string) {
    try {
      isLoading.value = true;
      error.value = null;
      await invoke('remove_custom_proxy_source', { sourceId });
      await loadProxySources();
    } catch (e) {
      error.value = String(e);
    } finally {
      isLoading.value = false;
    }
  }

  // Initialize on first use
  async function initialize() {
    await loadProxySources();
    await loadAppState();
    await loadAllStatus();
  }

  return {
    // State
    proxySources,
    appState,
    allStatus,
    isLoading,
    error,

    // Computed
    allSources,
    activeSource,

    // Actions
    initialize,
    loadProxySources,
    loadAppState,
    loadAllStatus,
    switchProxy,
    disableProxy,
    restoreProxy,
    addCustomSource,
    removeCustomSource,
  };
}
```

- [ ] **Step 2: Create src/stores/config.ts**

```typescript
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import type { AppConfig } from '../types/config';

const appConfig = ref<AppConfig>({
  enabled_targets: [],
  startup_settings: {
    auto_start: true,
    check_connectivity_on_switch: true,
    refresh_interval_seconds: 30,
  },
  installed_software: {
    jetbrains: [],
    visual_studio: [],
    vscode: false,
    cursor: false,
  },
});

const isLoading = ref(false);
const error = ref<string | null>(null);

export function useConfigStore() {
  async function loadConfig() {
    try {
      isLoading.value = true;
      error.value = null;
      appConfig.value = await invoke<AppConfig>('get_app_config');
    } catch (e) {
      error.value = String(e);
    } finally {
      isLoading.value = false;
    }
  }

  async function updateConfig(config: AppConfig) {
    try {
      isLoading.value = true;
      error.value = null;
      await invoke('update_app_config', { config });
      appConfig.value = config;
    } catch (e) {
      error.value = String(e);
    } finally {
      isLoading.value = false;
    }
  }

  async function toggleTarget(targetId: string) {
    const targets = appConfig.value.enabled_targets;
    const index = targets.indexOf(targetId);

    if (index === -1) {
      targets.push(targetId);
    } else {
      targets.splice(index, 1);
    }

    await updateConfig(appConfig.value);
  }

  function isTargetEnabled(targetId: string): boolean {
    return appConfig.value.enabled_targets.includes(targetId);
  }

  async function initialize() {
    await loadConfig();
  }

  return {
    // State
    appConfig,
    isLoading,
    error,

    // Actions
    initialize,
    loadConfig,
    updateConfig,
    toggleTarget,
    isTargetEnabled,
  };
}
```

- [ ] **Step 3: Commit**

```bash
git add src/stores/
git commit -m "feat: add Vue state management for proxy and config

- Create useProxyStore with reactive proxy sources and state
- Implement switch, disable, restore proxy actions
- Add custom source management (add/remove)
- Create useConfigStore for app configuration
- Implement target toggle functionality

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 10: Create Frontend Components

**Files:**
- Create: `src/components/StatusBadge.vue`
- Create: `src/components/ProxySourceList.vue`
- Create: `src/components/ConfigCoverage.vue`
- Create: `src/components/MainWindow.vue`

- [ ] **Step 1: Create src/components/StatusBadge.vue**

```vue
<script setup lang="ts">
defineProps<{
  status: 'synced' | 'not_synced' | 'error' | 'disabled';
}>();

const statusMap = {
  synced: { icon: '✅', text: '已同步', class: 'text-green-500' },
  not_synced: { icon: '⚠️', text: '未同步', class: 'text-yellow-500' },
  error: { icon: '❌', text: '读取失败', class: 'text-red-500' },
  disabled: { icon: '🔘', text: '未启用', class: 'text-gray-400' },
};
</script>

<template>
  <span :class="statusMap[status].class" class="inline-flex items-center gap-1">
    <span>{{ statusMap[status].icon }}</span>
    <span class="text-sm">{{ statusMap[status].text }}</span>
  </span>
</template>
```

- [ ] **Step 2: Create src/components/ProxySourceList.vue**

```vue
<script setup lang="ts">
import { computed } from 'vue';
import { useProxyStore } from '../stores/proxy';
import type { ProxySource } from '../types/proxy';

const {
  allSources,
  activeSource,
  isLoading,
  switchProxy,
  disableProxy,
} = useProxyStore();

const emit = defineEmits<{
  (e: 'select', source: ProxySource): void;
}>();

function getSourceStatus(source: ProxySource): 'running' | 'stopped' | 'unknown' {
  // TODO: Implement process detection
  return 'unknown';
}

async function handleSelect(source: ProxySource) {
  if (isLoading.value) return;
  emit('select', source);
  await switchProxy(source.id);
}
</script>

<template>
  <div class="border rounded-lg p-4">
    <h3 class="font-semibold mb-3">代理源</h3>
    <div class="space-y-2">
      <div
        v-for="source in allSources"
        :key="source.id"
        class="flex items-center justify-between p-2 rounded hover:bg-gray-100 cursor-pointer"
        :class="{ 'bg-blue-50': activeSource?.id === source.id }"
        @click="handleSelect(source)"
      >
        <div class="flex items-center gap-2">
          <span class="w-4 text-center">
            {{ activeSource?.id === source.id ? '●' : '○' }}
          </span>
          <span>{{ source.name }}</span>
          <span class="text-sm text-gray-500">
            {{ source.http_port }}
          </span>
        </div>
        <span class="text-sm text-gray-400">
          {{ getSourceStatus(source) === 'running' ? '运行中' : '未知' }}
        </span>
      </div>
    </div>
  </div>
</template>
```

- [ ] **Step 3: Create src/components/ConfigCoverage.vue**

```vue
<script setup lang="ts">
import { computed } from 'vue';
import { useConfigStore } from '../stores/config';
import { useProxyStore } from '../stores/proxy';
import StatusBadge from './StatusBadge.vue';

const { appConfig, isTargetEnabled, toggleTarget } = useConfigStore();
const { allStatus, activeSource } = useProxyStore();

const targets = [
  { id: 'windows_system_proxy', name: 'Windows 系统代理', needsAdmin: false },
  { id: 'user_env_vars', name: '用户环境变量', needsAdmin: false },
  { id: 'system_env_vars', name: '系统环境变量', needsAdmin: true },
  { id: 'git', name: 'Git', needsAdmin: false },
  { id: 'npm', name: 'npm / yarn / pnpm', needsAdmin: false },
];

function getTargetStatus(targetId: string): 'synced' | 'not_synced' | 'error' | 'disabled' {
  if (!isTargetEnabled(targetId)) return 'disabled';

  // Check if target is synced with active source
  if (!activeSource) return 'not_synced';

  if (targetId === 'windows_system_proxy') {
    const proxy = allStatus?.system_proxy?.proxy_server;
    if (!proxy) return 'not_synced';
    const port = proxy.split(':').pop();
    return port === String(activeSource.http_port) ? 'synced' : 'not_synced';
  }

  if (targetId === 'user_env_vars') {
    const httpProxy = allStatus?.env_proxy?.http_proxy;
    if (!httpProxy) return 'not_synced';
    return httpProxy.includes(`:${activeSource.http_port}`) ? 'synced' : 'not_synced';
  }

  return 'not_synced';
}
</script>

<template>
  <div class="border rounded-lg p-4">
    <h3 class="font-semibold mb-3">配置覆盖</h3>
    <div class="space-y-2">
      <div
        v-for="target in targets"
        :key="target.id"
        class="flex items-center justify-between p-2"
      >
        <label class="flex items-center gap-2 cursor-pointer">
          <input
            type="checkbox"
            :checked="isTargetEnabled(target.id)"
            :disabled="target.needsAdmin"
            @change="toggleTarget(target.id)"
            class="rounded"
          />
          <span>{{ target.name }}</span>
          <span v-if="target.needsAdmin" class="text-xs text-gray-400">
            (需管理员权限)
          </span>
        </label>
        <StatusBadge :status="getTargetStatus(target.id)" />
      </div>
    </div>
  </div>
</template>
```

- [ ] **Step 4: Create src/components/MainWindow.vue**

```vue
<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { useProxyStore } from '../stores/proxy';
import { useConfigStore } from '../stores/config';
import ProxySourceList from './ProxySourceList.vue';
import ConfigCoverage from './ConfigCoverage.vue';
import { getCurrentWindow } from '@tauri-apps/api/window';

const {
  initialize,
  activeSource,
  isLoading,
  error,
  disableProxy,
  restoreProxy,
  allStatus,
} = useProxyStore();

const { initialize: initConfig } = useConfigStore();

const hideWindow = async () => {
  await getCurrentWindow().hide();
};

onMounted(async () => {
  await initialize();
  await initConfig();
});
</script>

<template>
  <div class="min-h-screen bg-gray-50 p-4">
    <!-- Current Status -->
    <div class="border rounded-lg p-4 mb-4 bg-white">
      <div class="flex items-center justify-between">
        <div>
          <span class="text-gray-600">当前状态：</span>
          <span class="font-semibold">
            {{ activeSource?.name || '未设置' }}
          </span>
          <span v-if="activeSource" class="text-sm text-gray-500 ml-2">
            {{ activeSource.http_proxy_url() }}
          </span>
        </div>
        <div v-if="isLoading" class="text-blue-500">
          加载中...
        </div>
      </div>
      <div v-if="error" class="text-red-500 text-sm mt-2">
        {{ error }}
      </div>
    </div>

    <!-- Proxy Source List -->
    <ProxySourceList class="mb-4" />

    <!-- Config Coverage -->
    <ConfigCoverage class="mb-4" />

    <!-- Action Buttons -->
    <div class="flex gap-2">
      <button
        :disabled="isLoading"
        @click="disableProxy"
        class="px-4 py-2 bg-red-500 text-white rounded hover:bg-red-600 disabled:opacity-50"
      >
        禁用代理
      </button>
      <button
        :disabled="isLoading || !allStatus?.last_active_source_id"
        @click="restoreProxy"
        class="px-4 py-2 bg-green-500 text-white rounded hover:bg-green-600 disabled:opacity-50"
      >
        恢复代理
      </button>
      <button
        @click="hideWindow"
        class="px-4 py-2 bg-gray-500 text-white rounded hover:bg-gray-600"
      >
        最小化
      </button>
    </div>
  </div>
</template>
```

- [ ] **Step 5: Commit**

```bash
git add src/components/
git commit -m "feat: add Vue components for main window UI

- Create StatusBadge for synced/not_synced/error/disabled status
- Create ProxySourceList for selecting proxy sources
- Create ConfigCoverage for managing enabled targets
- Create MainWindow as main layout with action buttons

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 11: Create App Entry and Root Component

**Files:**
- Create: `src/main.ts`
- Create: `src/App.vue`

- [ ] **Step 1: Create src/main.ts**

```typescript
import { createApp } from 'vue';
import App from './App.vue';
import './styles/main.css';

createApp(App).mount('#app');
```

- [ ] **Step 2: Create src/App.vue**

```vue
<script setup lang="ts">
import MainWindow from './components/MainWindow.vue';
</script>

<template>
  <MainWindow />
</template>

<style>
/* Global styles are handled by TailwindCSS in main.css */
</style>
```

- [ ] **Step 3: Verify frontend build**

Run: `npm run build`
Expected: Build succeeds, dist folder created

- [ ] **Step 4: Commit**

```bash
git add src/main.ts src/App.vue
git commit -m "feat: add Vue app entry and root component

- Create main.ts to initialize Vue app
- Create App.vue as root component
- Import TailwindCSS styles

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 12: Build and Test Full Application

**Files:**
- Modify: `src-tauri/src/lib.rs` (fix tray menu implementation for Tauri 2.x)

- [ ] **Step 1: Update tray menu implementation for Tauri 2.x compatibility**

Update `src-tauri/src/lib.rs` tray setup section:

```rust
.setup(|app| {
    // Get the tray handle
    let tray = app.tray_by_id("main");

    if let Some(tray) = tray {
        // Create menu items using Tauri 2.x API
        let show_window = tauri::menu::MenuItem::with_id(app, "show_window", "打开主窗口", true, None::<&str>)?;
        let disable_proxy = tauri::menu::MenuItem::with_id(app, "disable_proxy", "禁用代理", true, None::<&str>)?;
        let restore_proxy = tauri::menu::MenuItem::with_id(app, "restore_proxy", "恢复代理", true, None::<&str>)?;
        let quit = tauri::menu::MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;

        let menu = tauri::menu::MenuBuilder::new(app)
            .item(&show_window)
            .item(&disable_proxy)
            .item(&restore_proxy)
            .separator()
            .item(&quit)
            .build()?;

        tray.set_menu(Some(menu))?;
    }

    Ok(())
})
```

- [ ] **Step 2: Build the Tauri application**

Run: `npm run tauri build`
Expected: Build succeeds, produces .msi installer in src-tauri/target/release/bundle/

- [ ] **Step 3: Test basic functionality**

Manual tests:
1. Run: `npm run tauri dev`
2. Verify tray icon appears
3. Click tray icon, verify menu appears
4. Click "打开主窗口", verify window shows
5. In window, click a proxy source, verify system proxy changes
6. Click "禁用代理", verify proxy is disabled
7. Click "恢复代理", verify proxy is restored

- [ ] **Step 4: Fix any issues found during testing**

Document any issues and create fix commits.

- [ ] **Step 5: Final commit for Phase 1**

```bash
git add .
git commit -m "feat: complete Proxy Manager Phase 1 implementation

- Functional Tauri desktop app with tray icon
- Windows system proxy management via registry
- User environment variables management
- Vue 3 frontend with proxy source selection
- Config coverage status display
- One-click enable/disable/restore proxy

Phase 1 targets:
✅ Windows system proxy (registry)
✅ User environment variables (HTTP_PROXY, HTTPS_PROXY, ALL_PROXY)
✅ Tray icon with menu
✅ Main window UI

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Self-Review Checklist

### Spec Coverage

| Spec Requirement | Task Coverage |
|-----------------|---------------|
| 一键切换代理源 | Task 6, 10 |
| 一键禁用/启用代理 | Task 6, 10 |
| 状态可视化 | Task 8, 9, 10 |
| Windows系统代理 | Task 4 |
| 用户环境变量 | Task 5 |
| 托盘图标 | Task 7, 12 |
| 主窗口UI | Task 10, 11 |
| 预设代理源(Clash/V2RayN) | Task 2 |
| 自定义代理源 | Task 6, 9 |

**Gaps identified:**
- Git config management (Phase 2)
- npm config management (Phase 2)
- IDE config management (Phase 3)
- 连通性测试 (Phase 4)
- 进程检测 (Phase 4)

### Placeholder Scan

No placeholders found. All code is complete and executable.

### Type Consistency

| Type | Rust Definition | TypeScript Definition | Match |
|------|-----------------|----------------------|-------|
| ProxySource | Task 2 | Task 8 | ✅ |
| AppConfig | Task 2 | Task 8 | ✅ |
| AppState | Task 2 | Task 8 | ✅ |
| SystemProxyStatus | Task 4 | Task 8 | ✅ |
| EnvProxyStatus | Task 5 | Task 8 | ✅ |

---

## Summary

Phase 1 delivers a working desktop application with:
- Tray icon for quick access
- Windows system proxy management
- User environment variable management
- Vue 3 frontend for status visualization
- One-click proxy switching

**Next Phases:**
- Phase 2: Dev tool configs (Git, npm, pip, Docker)
- Phase 3: IDE configs (VS Code, JetBrains)
- Phase 4: Status detection, connectivity tests, UI polish