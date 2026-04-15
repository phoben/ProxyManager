use tauri::{
    AppHandle,
    Manager,
    tray::TrayIconBuilder,
    menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem},
    Runtime,
};
use crate::commands::proxy::AppData;
use std::sync::Mutex;

/// Create the system tray icon with menu
pub fn create_tray<R: Runtime>(app: &AppHandle<R>) -> Result<(), Box<dyn std::error::Error>> {
    // Build menu items
    let show_window = MenuItemBuilder::with_id("show_window", "打开主窗口")
        .build(app)?;

    let hide_window = MenuItemBuilder::with_id("hide_window", "隐藏窗口")
        .build(app)?;

    let separator1 = PredefinedMenuItem::separator(app)?;

    let disable_proxy = MenuItemBuilder::with_id("disable_proxy", "禁用代理")
        .build(app)?;

    let restore_proxy = MenuItemBuilder::with_id("restore_proxy", "恢复代理")
        .build(app)?;

    let separator2 = PredefinedMenuItem::separator(app)?;

    let quit = MenuItemBuilder::with_id("quit", "退出")
        .build(app)?;

    // Build the menu
    let menu = MenuBuilder::new(app)
        .item(&show_window)
        .item(&hide_window)
        .item(&separator1)
        .item(&disable_proxy)
        .item(&restore_proxy)
        .item(&separator2)
        .item(&quit)
        .build()?;

    // Build the tray icon
    let _tray = TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| {
            handle_menu_event(app, event.id.as_ref());
        })
        .build(app)?;

    Ok(())
}

/// Handle tray menu events
fn handle_menu_event<R: Runtime>(app: &AppHandle<R>, menu_id: &str) {
    match menu_id {
        "show_window" => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
        "hide_window" => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.hide();
            }
        }
        "disable_proxy" => {
            if let Some(state) = app.try_state::<Mutex<AppData>>() {
                if let Ok(mut data) = state.lock() {
                    // Call disable proxy logic
                    if let Err(e) = crate::modules::system_proxy::disable_system_proxy() {
                        eprintln!("Failed to disable system proxy: {}", e);
                    }
                    if let Err(e) = crate::modules::env_vars::clear_user_env_proxy() {
                        eprintln!("Failed to clear env proxy: {}", e);
                    }
                    data.state.proxy_enabled = false;
                    data.state.last_active_source_id = data.state.active_source_id.clone();
                    data.state.active_source_id = None;
                    if let Err(e) = data.save_state() {
                        eprintln!("Failed to save state: {}", e);
                    }
                }
            }
        }
        "restore_proxy" => {
            if let Some(state) = app.try_state::<Mutex<AppData>>() {
                if let Ok(mut data) = state.lock() {
                    if let Some(last_id) = data.state.last_active_source_id.clone() {
                        // Find the source and restore
                        let source = data.sources.presets
                            .iter()
                            .chain(data.sources.customs.iter())
                            .find(|s| s.id == last_id);

                        if let Some(source) = source {
                            let proxy_url = format!("127.0.0.1:{}", source.http_port);
                            if let Err(e) = crate::modules::system_proxy::set_system_proxy(&proxy_url) {
                                eprintln!("Failed to set system proxy: {}", e);
                            }
                            let http_url = format!("http://127.0.0.1:{}", source.http_port);
                            if let Err(e) = crate::modules::env_vars::set_user_env_proxy(&http_url, &http_url) {
                                eprintln!("Failed to set env proxy: {}", e);
                            }
                            data.state.active_source_id = Some(last_id);
                            data.state.proxy_enabled = true;
                            if let Err(e) = data.save_state() {
                                eprintln!("Failed to save state: {}", e);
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