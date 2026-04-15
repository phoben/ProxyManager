pub mod models;
pub mod modules;
pub mod commands;
pub mod tray;

use std::sync::Mutex;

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
            commands::get_git_proxy_status,
            commands::get_npm_proxy_status,
            commands::get_docker_proxy_status,
            commands::get_pip_proxy_status,
            commands::get_vscode_proxy_status,
            commands::get_cursor_proxy_status,
            commands::get_jetbrains_proxy_status,
            commands::get_process_status,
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
        .on_window_event(|window, event| {
            // Hide window instead of closing when user clicks close button
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                window.hide().unwrap();
                api.prevent_close();
            }
        })
        .setup(|app| {
            // Create system tray
            tray::create_tray(app.handle())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}