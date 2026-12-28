use crate::{App, daemon, popup, tray};
use nevernap_core::*;
use serde::Serialize;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::{Update, UpdaterExt};

const UPDATE_KEY: Option<&str> = option_env!("NEVERNAP_UPDATE_PUBKEY");
const UPDATE_URL: Option<&str> = option_env!("NEVERNAP_UPDATE_URL");

#[tauri::command(async)]
pub fn request(command: Command) -> Result<Reply, Error> {
    match command {
        Command::State | Command::Start(_) | Command::Stop { .. } | Command::Extend { .. } => {}
        Command::Configure { .. } | Command::Reset | Command::Doctor | Command::Restore => {}
        _ => return Err(Error::invalid("This request is not available to the interface.")),
    }
    daemon::request(command)
}

#[derive(Serialize)]
pub struct SystemInfo {
    cli_path: String,
    cli_link: Option<String>,
    cli_linked: bool,
    updates_available_in_build: bool,
}

fn cli_link() -> Option<PathBuf> {
    let installed_by_package = cfg!(target_os = "linux") && daemon::program().is_ok_and(|p| p.starts_with("/usr/bin"));
    if cfg!(windows) || installed_by_package {
        return None;
    }
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/bin/nevernap"))
}

fn is_ours(link: &std::path::Path) -> bool {
    match (std::fs::read_link(link), daemon::program()) {
        (Ok(target), Ok(exe)) => target == exe,
        _ => false,
    }
}

#[tauri::command(async)]
pub fn system_info() -> Result<SystemInfo, Error> {
    let path = daemon::program()?;
    let link = cli_link();
    Ok(SystemInfo {
        cli_path: path.display().to_string(),
        cli_linked: link.as_deref().is_none_or(is_ours) && !cfg!(windows),
        cli_link: link.map(|l| l.display().to_string()),
        updates_available_in_build: UPDATE_KEY.is_some() && UPDATE_URL.is_some(),
    })
}

#[tauri::command(async)]
pub fn install_cli() -> Result<(), Error> {
    let link = cli_link().ok_or_else(|| Error::invalid("The command line tool is already installed."))?;
    #[cfg(unix)]
    {
        if let Some(dir) = link.parent() {
            std::fs::create_dir_all(dir).map_err(Error::internal)?;
        }
        if std::fs::symlink_metadata(&link).is_ok() {
            let stale = std::fs::read_link(&link).is_ok_and(|t| t.file_name().is_some_and(|n| n == "nevernap"));
            if !stale {
                return Err(Error::invalid(format!("{} already exists and was not created by NeverNap.", link.display())));
            }
            std::fs::remove_file(&link).map_err(Error::internal)?;
        }
        std::os::unix::fs::symlink(daemon::program()?, &link).map_err(Error::internal)
    }
    #[cfg(windows)]
    Err(Error::invalid(format!("Add {} to your PATH.", link.display())))
}

#[tauri::command(async)]
pub fn uninstall(app: AppHandle) -> Result<(), Error> {
    daemon::leave()?;
    let _ = app.autolaunch().disable();
    if let Some(link) = cli_link().filter(|l| is_ours(l)) {
        std::fs::remove_file(link).inspect_err(|_| daemon::stay()).map_err(Error::internal)?;
    }
    std::fs::remove_dir_all(paths::data_dir()).inspect_err(|_| daemon::stay()).map_err(Error::internal)?;
    let exe = std::env::current_exe().map_err(Error::internal)?;
    if cfg!(target_os = "macos") {
        let bundle = exe.ancestors().find(|p| p.extension().is_some_and(|e| e == "app")).unwrap_or(&exe);
        let _ = app.opener().reveal_item_in_dir(bundle);
    } else if cfg!(windows) {
        let _ = app.opener().open_path(exe.with_file_name("uninstall.exe").to_string_lossy(), None::<&str>);
    }
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub fn open_link(app: AppHandle, page: &str) -> Result<(), Error> {
    let url = match page {
        "home" => "https://nevernap.app",
        "docs" => "https://nevernap.app/docs",
        "donate" => "https://paypal.me/mouadziani",
        _ => return Err(Error::invalid("Unknown page.")),
    };
    app.opener().open_url(url, None::<&str>).map_err(Error::internal)
}

#[tauri::command(async)]
pub fn open_settings(app: AppHandle, section: String) {
    popup::hide(&app);
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.emit("section", section);
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let section: String = section.chars().filter(char::is_ascii_alphabetic).collect();
    let builder = WebviewWindowBuilder::new(&app, "settings", WebviewUrl::App(format!("index.html?settings={section}").into()))
        .title("NeverNap Settings")
        .inner_size(700.0, 540.0)
        .min_inner_size(560.0, 400.0)
        .center();
    #[cfg(target_os = "macos")]
    let builder = builder.title_bar_style(tauri::TitleBarStyle::Overlay).hidden_title(true).traffic_light_position(tauri::LogicalPosition::new(20.0, 24.0));
    let window = builder.build();
    if let Ok(window) = window {
        let _ = window.set_focus();
    }
}

#[tauri::command]
pub fn opens_at_login(app: AppHandle) -> Result<bool, Error> {
    app.autolaunch().is_enabled().map_err(Error::internal)
}

#[tauri::command]
pub fn set_open_at_login(app: AppHandle, enabled: bool) -> Result<(), Error> {
    let login = app.autolaunch();
    if login.is_enabled().unwrap_or(false) == enabled {
        return Ok(());
    }
    if enabled { login.enable() } else { login.disable() }.map_err(Error::internal)
}

#[tauri::command(async)]
pub fn quit(app: AppHandle, stop_sessions: bool) -> Result<(), Error> {
    if stop_sessions {
        daemon::leave()?;
    }
    app.exit(0);
    Ok(())
}

#[derive(Serialize)]
pub struct Available {
    version: String,
}

async fn find_update(app: &AppHandle) -> Result<Option<Update>, Error> {
    let (Some(key), Some(url)) = (UPDATE_KEY, UPDATE_URL) else { return Err(Error::invalid("This build does not include updates.")) };
    let url = url.parse().map_err(Error::internal)?;
    let updater = app.updater_builder().pubkey(key).endpoints(vec![url]).and_then(|b| b.timeout(Duration::from_secs(30)).build()).map_err(Error::internal)?;
    let update = updater.check().await.map_err(Error::internal)?;
    let version = update.as_ref().map(|u| u.version.clone());
    if std::mem::replace(&mut *app.state::<App>().update.lock().unwrap(), version.clone()) != version {
        tray::update(app);
        let _ = app.emit("changed", ());
    }
    Ok(update)
}

#[tauri::command]
pub fn available_update(app: AppHandle) -> Option<String> {
    app.state::<App>().update.lock().unwrap().clone()
}

#[tauri::command]
pub async fn check_for_update(app: AppHandle) -> Result<Option<Available>, Error> {
    Ok(find_update(&app).await?.map(|u| Available { version: u.version }))
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), Error> {
    let idle = || match daemon::request(Command::Ping)? {
        Reply::Pong { active_sessions: 0, .. } => Ok(()),
        _ => Err(Error::new(ErrorCode::SessionConflict, "The update waits until your sessions have ended.")),
    };
    idle()?;
    let update = find_update(&app).await?.ok_or_else(|| Error::invalid("There is no update."))?;
    let package = update.download(|_, _| {}, || {}).await.map_err(Error::internal)?;
    idle()?;
    daemon::leave()?;
    update.install(package).inspect_err(|_| daemon::stay()).map_err(Error::internal)?;
    app.restart()
}

pub fn check_for_updates_regularly(app: AppHandle) {
    if UPDATE_KEY.is_none() || UPDATE_URL.is_none() {
        return;
    }
    std::thread::spawn(move || {
        let mut next = SystemTime::now();
        loop {
            std::thread::sleep(Duration::from_secs(60));
            let wanted = app.state::<App>().state.lock().unwrap().as_ref().is_some_and(|s| s.settings.check_updates);
            if !wanted || SystemTime::now() < next {
                continue;
            }
            let known = available_update(app.clone());
            let found = tauri::async_runtime::block_on(find_update(&app));
            next = SystemTime::now() + Duration::from_secs(if found.is_ok() { 24 * 3600 } else { 3600 });
            if let Ok(Some(update)) = found
                && known.as_ref() != Some(&update.version)
            {
                daemon::announce(&app, "Update available", &format!("NeverNap {} is ready to install in Settings.", update.version));
            }
        }
    });
}
