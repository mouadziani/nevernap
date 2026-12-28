use crate::{App, tray};
use std::time::{Duration, Instant};
use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, Rect, WebviewWindow};

const WIDTH: f64 = 320.0;

#[derive(Default)]
pub struct Placement {
    anchor: Option<Rect>,
    hidden_at: Option<Instant>,
    shown_at: Option<Instant>,
}

pub fn show(app: &AppHandle) {
    let Some(window) = app.get_webview_window("popup") else { return };
    place(&window);
    app.state::<App>().popup.lock().unwrap().shown_at = Some(Instant::now());
    let _ = window.show();
    let _ = window.set_focus();
}

pub fn hide(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("popup")
        && window.is_visible().unwrap_or(false)
    {
        let _ = window.hide();
        app.state::<App>().popup.lock().unwrap().hidden_at = Some(Instant::now());
    }
}

pub fn focus_lost(app: &AppHandle) {
    let shown = app.state::<App>().popup.lock().unwrap().shown_at;
    let still_opening = cfg!(not(target_os = "macos")) && shown.is_some_and(|at| at.elapsed() < Duration::from_millis(700));
    if !still_opening {
        hide(app);
    }
}

pub fn toggle(app: &AppHandle, icon: Rect) {
    let mut placement = app.state::<App>().popup.lock().unwrap().hidden_at;
    let just_closed_by_this_click = placement.take().is_some_and(|at| at.elapsed() < Duration::from_millis(250));
    app.state::<App>().popup.lock().unwrap().anchor = Some(icon);
    let visible = app.get_webview_window("popup").is_some_and(|w| w.is_visible().unwrap_or(false));
    if visible {
        hide(app);
    } else if !just_closed_by_this_click {
        show(app);
    }
}

fn place(window: &WebviewWindow) {
    let known = window.state::<App>().popup.lock().unwrap().anchor;
    let anchor = known.or_else(|| tray::rect(window.app_handle()));
    let Ok(size) = window.outer_size() else { return };
    let Some(icon) = anchor else {
        let _ = window.center();
        return;
    };
    let (at, icon_size) = (icon.position.to_physical::<f64>(1.0), icon.size.to_physical::<f64>(1.0));
    let monitor = window.monitor_from_point(at.x, at.y).ok().flatten().or(window.primary_monitor().ok().flatten());
    let Some(monitor) = monitor else { return };
    let area = monitor.work_area();
    let (left, top) = (f64::from(area.position.x), f64::from(area.position.y));
    let (right, bottom) = (left + f64::from(area.size.width), top + f64::from(area.size.height));
    let (width, height, gap) = (f64::from(size.width), f64::from(size.height), 6.0 * monitor.scale_factor());
    let x = (at.x + icon_size.width / 2.0 - width / 2.0).clamp(left + gap, (right - width - gap).max(left + gap));
    let below = at.y < (top + bottom) / 2.0;
    let y = if below { (at.y + icon_size.height).max(top) + gap } else { at.y.min(bottom) - height - gap };
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

#[tauri::command]
pub fn resize_popup(window: WebviewWindow, height: f64) {
    if window.label() == "popup" {
        let _ = window.set_size(LogicalSize::new(WIDTH, height.clamp(80.0, 900.0)));
        place(&window);
    }
}

#[tauri::command]
pub fn hide_popup(app: AppHandle) {
    hide(&app);
}
