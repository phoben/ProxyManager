pub mod models;
pub mod modules;
pub mod commands;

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
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}