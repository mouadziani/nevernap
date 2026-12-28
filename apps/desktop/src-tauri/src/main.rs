#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod daemon;
mod permission;
mod popup;
mod tray;

use nevernap_core::{Command, Reply, State};
use std::sync::Mutex;
use tauri::{Manager, RunEvent, WindowEvent};

#[derive(Default)]
pub struct App {
    pub state: Mutex<Option<State>>,
    pub popup: Mutex<popup::Placement>,
    pub update: Mutex<Option<String>>,
}

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| popup::show(app)))
        .plugin(tauri_plugin_autostart::Builder::new().arg("--login").build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(App::default())
        .invoke_handler(tauri::generate_handler![
            commands::request,
            commands::system_info,
            commands::install_cli,
            commands::uninstall,
            commands::open_link,
            commands::open_settings,
            commands::opens_at_login,
            commands::set_open_at_login,
            commands::available_update,
            commands::check_for_update,
            commands::install_update,
            commands::quit,
            permission::notification_permission,
            permission::request_notifications,
            permission::open_notification_settings,
            popup::resize_popup,
            popup::hide_popup,
        ])
        .on_window_event(|window, event| {
            if window.label() != "popup" {
                return;
            }
            match event {
                WindowEvent::Focused(false) => popup::focus_lost(window.app_handle()),
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    popup::hide(window.app_handle());
                }
                _ => {}
            }
        })
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let handle = app.handle();
            tray::create(handle)?;
            let settings = match daemon::request(Command::State) {
                Ok(Reply::State(state)) => Some(state.settings),
                _ => None,
            };
            let quiet = settings.is_some_and(|s| s.onboarded && s.start_minimized);
            if !quiet {
                popup::show(handle);
            }
            daemon::follow(handle.clone());
            commands::check_for_updates_regularly(handle.clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("NeverNap could not start");
    app.run(|_app, event| match event {
        RunEvent::ExitRequested { api, code: None, .. } => api.prevent_exit(),
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => popup::show(_app),
        _ => {}
    });
}
