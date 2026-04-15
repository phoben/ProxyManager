pub mod models;
pub mod modules;
pub mod commands;

use std::sync::Mutex;
use tauri::Manager;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;

use commands::proxy::AppData;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_data = AppData::load().expect("Failed to load app data");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(Mutex::new(app_data))
        .invoke_handler(tauri::generate_handler![
            commands::get_proxy_sources,
            commands::get_current_proxy_status,
            commands::get_env_proxy_status,
            commands::switch_proxy_source,
            commands::disable_proxy,
            commands::restore_proxy,
            commands::get_app_config,
            commands::update_app_config,
            commands::toggle_target,
            commands::add_custom_proxy_source,
            commands::remove_custom_proxy_source,
            commands::get_all_status,
        ])
        .setup(|app| {
            setup_tray_menu(app)?;
            Ok(())
        })
        .on_menu_event(|app, event| {
            handle_menu_event(app, event);
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Creates and attaches the system tray menu
fn setup_tray_menu(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    // Create menu items
    let show_window = MenuItem::with_id(app, "show_window", "打开主窗口", true, None::<&str>)?;
    let disable_proxy = MenuItem::with_id(app, "disable_proxy", "禁用代理", true, None::<&str>)?;
    let restore_proxy = MenuItem::with_id(app, "restore_proxy", "恢复代理", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;

    // Build the menu
    let menu = Menu::with_items(app, &[&show_window, &disable_proxy, &restore_proxy, &quit])?;

    // Create and set the tray icon
    let _tray = TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .menu_on_left_click(true)
        .build(app)?;

    Ok(())
}

/// Handles tray menu events
fn handle_menu_event(app: &tauri::AppHandle, event: tauri::menu::MenuEvent) {
    match event.id().as_ref() {
        "show_window" => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
        "disable_proxy" => {
            if let Some(state) = app.try_state::<Mutex<AppData>>() {
                // State<'_, Mutex<AppData>> provides access to the inner Mutex
                if let Ok(mut data) = state.lock() {
                    // Apply to enabled targets
                    for target in &data.config.enabled_targets.clone() {
                        match target.as_str() {
                            "windows_system_proxy" => {
                                let _ = modules::system_proxy::disable_system_proxy();
                            }
                            "user_env_vars" => {
                                let _ = modules::env_vars::clear_user_env_proxy();
                            }
                            _ => {}
                        }
                    }
                    // Update state
                    data.state.last_active_source_id = data.state.active_source_id.clone();
                    data.state.active_source_id = None;
                    data.state.proxy_enabled = false;
                    data.state.last_update_time = chrono::Utc::now();
                    let _ = data.save_state();
                }
            }
        }
        "restore_proxy" => {
            if let Some(state) = app.try_state::<Mutex<AppData>>() {
                if let Ok(data) = state.lock() {
                    if let Some(last_source_id) = data.state.last_active_source_id.clone() {
                        // Store the source info before dropping the lock
                        let source_to_restore = data.sources.presets
                            .iter()
                            .chain(data.sources.customs.iter())
                            .find(|s| s.id == last_source_id)
                            .map(|s| (s.http_proxy_url(), s.https_proxy_url(), s.http_port));

                        let enabled_targets = data.config.enabled_targets.clone();
                        drop(data);

                        // Apply the proxy source
                        if let Some((http_url, https_url, http_port)) = source_to_restore {
                            let proxy_addr = format!("127.0.0.1:{}", http_port);

                            for target in &enabled_targets {
                                match target.as_str() {
                                    "windows_system_proxy" => {
                                        let _ = modules::system_proxy::set_system_proxy(&proxy_addr);
                                    }
                                    "user_env_vars" => {
                                        let _ = modules::env_vars::set_user_env_proxy(&http_url, &https_url);
                                    }
                                    _ => {}
                                }
                            }

                            // Update state
                            if let Ok(mut data) = state.lock() {
                                data.state.active_source_id = Some(last_source_id);
                                data.state.proxy_enabled = true;
                                data.state.last_update_time = chrono::Utc::now();
                                let _ = data.save_state();
                            }
                        }
                    }
                }
            }
        }
        "quit" => {
            app.exit(0);
        }
        _ => {}
    }
}