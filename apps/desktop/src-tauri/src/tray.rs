use crate::{App, commands, daemon, popup};
use nevernap_core::{Command, StartOptions, State, format_duration};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Rect};

const ID: &str = "nevernap";
const QUICK: [(&str, &str, Option<u64>); 5] = [
    ("start:1800", "30 Minutes", Some(1800)),
    ("start:3600", "1 Hour", Some(3600)),
    ("start:14400", "4 Hours", Some(14400)),
    ("start:28800", "8 Hours", Some(28800)),
    ("start:0", "Until I Stop It", None),
];

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    TrayIconBuilder::with_id(ID)
        .icon_templated(icon(false, false)?)
        .tooltip("NeverNap")
        .menu(&menu(app, None, None)?)
        .show_menu_on_left_click(cfg!(target_os = "linux"))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, rect, .. } = event {
                popup::toggle(tray.app_handle(), rect);
            }
        })
        .on_menu_event(|app, event| on_menu(app, event.id().as_ref()))
        .build(app)?;
    Ok(())
}

pub fn rect(app: &AppHandle) -> Option<Rect> {
    let rect = app.tray_by_id(ID)?.rect().ok()??;
    (rect.size.to_physical::<f64>(1.0).width > 0.0).then_some(rect)
}

fn icon(active: bool, update: bool) -> tauri::Result<Image<'static>> {
    let bytes: &[u8] = match (cfg!(target_os = "macos"), active) {
        (true, true) => include_bytes!("../icons/tray-active-template.png"),
        (true, false) => include_bytes!("../icons/tray-inactive-template.png"),
        (false, true) => include_bytes!("../icons/tray-active.png"),
        (false, false) => include_bytes!("../icons/tray-inactive.png"),
    };
    let image = Image::from_bytes(bytes)?;
    Ok(if update { badge(&image) } else { image })
}

fn badge(image: &Image) -> Image<'static> {
    const RADIUS: f32 = 7.0;
    const GAP: f32 = 3.0;
    let (width, height) = (image.width(), image.height());
    let mut rgba = image.rgba().to_vec();
    for (index, pixel) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = ((index as u32 % width) as f32, (index as u32 / width) as f32);
        let distance = (x + 0.5 - (width as f32 - RADIUS)).hypot(y + 0.5 - RADIUS);
        if distance < RADIUS + 0.5 {
            pixel.copy_from_slice(&[255, 185, 56, ((RADIUS + 0.5 - distance).min(1.0) * 255.0) as u8]);
        } else if distance < RADIUS + GAP {
            pixel[3] = 0;
        }
    }
    Image::new_owned(rgba, width, height)
}

fn summary(state: Option<&State>) -> String {
    let Some(state) = state else { return "Not available".into() };
    let longest = state.sessions.iter().map(|s| s.session.expires_at).max_by_key(|end| end.map_or(i64::MAX, |e| e.timestamp()));
    match longest {
        None => "Off".into(),
        Some(None) => "Active".into(),
        Some(Some(end)) => {
            let left = (end - nevernap_core::now()).num_seconds().max(0) as u64;
            format!("Active, {} left", format_duration(if left > 60 { left / 60 * 60 } else { left }))
        }
    }
}

fn menu(app: &AppHandle, state: Option<&State>, update: Option<&str>) -> tauri::Result<Menu<tauri::Wry>> {
    let item = |id: &str, text: &str, enabled: bool| MenuItem::with_id(app, id, text, enabled, None::<&str>);
    let active = state.is_some_and(|s| !s.sessions.is_empty());
    let start = Submenu::new(app, "Keep Awake", true)?;
    for (id, label, _) in QUICK {
        start.append(&item(id, label, true)?)?;
    }
    let line = || PredefinedMenuItem::separator(app);
    Menu::with_items(
        app,
        &[
            &item("summary", &summary(state), false)?,
            &line()?,
            &item("open", "Open NeverNap", true)?,
            &start,
            &item("stop", "Stop All Sessions", active)?,
            &line()?,
            &item("settings", "Settings…", true)?,
            &item("update", &update.map_or("Check for Updates…".into(), |version| format!("Update to {version}…")), true)?,
            &line()?,
            &item("quit", "Quit", true)?,
            &item("stop-quit", "Stop All and Quit", active)?,
        ],
    )
}

pub fn update(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let state = handle.state::<App>().state.lock().unwrap().clone();
        let Some(tray) = handle.tray_by_id(ID) else { return };
        let update = commands::available_update(handle.clone());
        let active = state.as_ref().is_some_and(|s| !s.sessions.is_empty());
        let _ = tray.set_visible(state.as_ref().is_none_or(|s| s.settings.show_tray_icon));
        if let Ok(icon) = icon(active, update.is_some()) {
            let _ = tray.set_icon_templated(Some(icon));
        }
        let _ = tray.set_tooltip(Some(format!("NeverNap: {}", summary(state.as_ref()))));
        if let Ok(menu) = menu(&handle, state.as_ref(), update.as_deref()) {
            let _ = tray.set_menu(Some(menu));
        }
    });
}

fn on_menu(app: &AppHandle, id: &str) {
    let app = app.clone();
    match id {
        "open" => popup::show(&app),
        "settings" => commands::open_settings(app, "general".into()),
        "update" => commands::open_settings(app, "update".into()),
        "quit" | "stop-quit" => {
            let stop = id == "stop-quit";
            std::thread::spawn(move || {
                if let Err(error) = commands::quit(app.clone(), stop) {
                    daemon::announce(&app, "Could not stop", &error.message);
                }
            });
        }
        _ => {
            let command = if id == "stop" {
                Command::Stop { id: None, all: true }
            } else if let Some((.., duration)) = QUICK.iter().find(|(key, ..)| *key == id) {
                Command::Start(StartOptions { duration_seconds: *duration, unlimited: duration.is_none(), ..Default::default() })
            } else {
                return;
            };
            std::thread::spawn(move || {
                if let Err(error) = daemon::request(command) {
                    daemon::announce(&app, "Could not keep awake", &error.message);
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_update_adds_a_dot_to_the_corner_only() {
        for active in [false, true] {
            let (plain, marked) = (icon(active, false).unwrap(), icon(active, true).unwrap());
            let width = plain.width() as usize;
            let pixel = |image: &Image, x: usize, y: usize| image.rgba()[(y * width + x) * 4..][..4].to_vec();
            assert_eq!(pixel(&marked, width - 7, 7), [255, 185, 56, 255]);
            assert_eq!(pixel(&marked, width - 18, 7)[3], pixel(&plain, width - 18, 7)[3]);
            assert_eq!(pixel(&marked, 10, 30), pixel(&plain, 10, 30));
        }
    }
}
