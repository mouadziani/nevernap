use crate::{App, tray};
use nevernap_core::client::{Connection, executable};
use nevernap_core::*;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

const DESKTOP: Client = Client { source: Source::Desktop, owner: None };

pub fn program() -> Result<PathBuf, Error> {
    static KEPT: Mutex<Option<PathBuf>> = Mutex::new(None);
    let bundled = executable().map_err(Error::internal)?;
    if !std::env::var_os("APPDIR").is_some_and(|mount| bundled.starts_with(mount)) {
        return Ok(bundled);
    }
    let mut kept = KEPT.lock().unwrap();
    if kept.is_none() {
        *kept = Some(keep_copy(&bundled, &paths::data_dir().join("bin")).map_err(Error::internal)?);
    }
    Ok(kept.clone().unwrap_or(bundled))
}

fn keep_copy(bundled: &Path, dir: &Path) -> std::io::Result<PathBuf> {
    let copy = dir.join("nevernap");
    let current = std::fs::read(&copy).is_ok_and(|have| std::fs::read(bundled).is_ok_and(|want| have == want));
    if !current {
        paths::create_private_dir(dir)?;
        let partial = dir.join("nevernap.new");
        std::fs::copy(bundled, &partial)?;
        std::fs::rename(partial, &copy)?;
    }
    Ok(copy)
}

static LEAVING: AtomicBool = AtomicBool::new(false);

fn connect() -> Result<Connection, Error> {
    if LEAVING.load(Ordering::SeqCst) {
        return Err(Error::new(ErrorCode::DaemonUnavailable, "NeverNap is closing."));
    }
    Connection::open_or_start(&program()?)
}

pub fn request(command: Command) -> Result<Reply, Error> {
    connect()?.request(&DESKTOP, command)
}

pub fn leave() -> Result<(), Error> {
    let mut connection = connect()?;
    LEAVING.store(true, Ordering::SeqCst);
    connection.request(&DESKTOP, Command::Shutdown).map(drop).inspect_err(|_| stay())
}

pub fn stay() {
    LEAVING.store(false, Ordering::SeqCst);
}

pub fn follow(app: AppHandle) {
    let clock = app.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(20));
            tray::update(&clock);
        }
    });
    std::thread::spawn(move || {
        loop {
            refresh(&app);
            let _ = connect().and_then(|connection| {
                connection.subscribe(&DESKTOP, |event| {
                    refresh(&app);
                    notify(&app, &event);
                })
            });
            refresh(&app);
            std::thread::sleep(Duration::from_secs(2));
        }
    });
}

fn refresh(app: &AppHandle) {
    let state = match request(Command::State) {
        Ok(Reply::State(state)) => Some(*state),
        _ => None,
    };
    if let Some(state) = &state {
        let handle = app.clone();
        let theme = match state.settings.theme.as_str() {
            "light" => Some(tauri::Theme::Light),
            "dark" => Some(tauri::Theme::Dark),
            _ => None,
        };
        let _ = app.run_on_main_thread(move || handle.set_theme(theme));
    }
    *app.state::<App>().state.lock().unwrap() = state;
    tray::update(app);
    let _ = app.emit("changed", ());
}

pub fn announce(app: &AppHandle, title: &str, body: &str) {
    let _ = app.notification().builder().title(title).body(body).show();
}

fn notify(app: &AppHandle, event: &Event) {
    let settings = app.state::<App>().state.lock().unwrap().as_ref().map(|s| s.settings.clone()).unwrap_or_default();
    if let Some((title, body)) = notification(event, &settings) {
        announce(app, &title, &body);
    }
}

fn notification(event: &Event, settings: &Settings) -> Option<(String, String)> {
    let view = event.session.as_ref();
    let name = view.map(|v| v.session.name.as_str()).unwrap_or_default();
    let text = |title: &str, body: String| Some((title.to_string(), body));
    match event.kind {
        EventKind::SessionStarted if settings.notify_started => {
            let length = view?.remaining_seconds.map_or("until it ends".into(), |s| format!("for {}", format_duration(s)));
            text("Session started", format!("{name} keeps your computer awake {length}."))
        }
        EventKind::SessionEndingSoon if settings.notify_ending_soon => {
            text("Session ending soon", format!("{name} ends in {}.", format_duration(view?.remaining_seconds?)))
        }
        EventKind::BatteryWarning if settings.notify_battery => {
            text("Battery low", format!("{name} ends when the battery reaches {}%.", view?.session.battery_threshold))
        }
        EventKind::SessionEnded => ended(&view?.session, event.sleep_restored, settings),
        EventKind::LidVerified => text("Lid closed works here", "Your computer stayed awake with the lid closed.".into()),
        EventKind::LidFailed => text("Your computer slept", "It went to sleep with the lid closed although a session was active.".into()),
        EventKind::RecoveryCompleted => text("Power settings restored", "An earlier session was interrupted. Normal sleep is back.".into()),
        EventKind::RecoveryFailed => text("Power settings not restored", "Open Settings, then Advanced, and choose Restore Power Settings.".into()),
        _ => None,
    }
}

fn ended(session: &Session, sleep_restored: bool, settings: &Settings) -> Option<(String, String)> {
    let name = &session.name;
    let wanted = match session.end_reason? {
        EndReason::StoppedByUser | EndReason::DaemonStopped => false,
        EndReason::PowerDisconnected => settings.notify_power_disconnected,
        EndReason::BatteryThreshold => settings.notify_battery,
        EndReason::ThermalPressure | EndReason::ProtectionLost => true,
        _ => settings.notify_ended,
    };
    if !wanted {
        return None;
    }
    let lasted = session.ended_at.zip(session.started_at).map(|(end, start)| (end - start).num_seconds().max(0) as u64).unwrap_or_default();
    let (title, what) = match session.end_reason? {
        EndReason::ProcessExited if session.exit_code.is_some_and(|c| c != 0) => {
            ("Command failed", format!("{name} stopped with an error after {}.", format_duration(lasted)))
        }
        EndReason::ProcessExited => ("Session completed", format!("{name} finished after {}.", format_duration(lasted))),
        EndReason::PowerDisconnected => ("Charger disconnected", format!("{name} ended because it only runs on a charger.")),
        EndReason::BatteryThreshold => ("Battery cutoff reached", format!("{name} ended at {}%.", session.battery_threshold)),
        EndReason::ThermalPressure => ("Session ended to cool down", format!("{name} ended because your computer is too hot.")),
        EndReason::ProtectionLost => ("Protection lost", format!("{name} ended because the lid setting could not be kept.")),
        _ => ("Session completed", format!("{name} ended after {}.", format_duration(lasted))),
    };
    let rest = if sleep_restored { " Normal sleep is back." } else { " Other sessions are still active." };
    Some((title.into(), what + rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(reason: &str, exit_code: Option<i32>) -> Event {
        let session = serde_json::json!({
            "id": "ns_1", "name": "npm", "source": "cli", "session_type": "process", "status": "completed",
            "created_at": "2026-01-01T00:00:00Z", "started_at": "2026-01-01T00:00:00Z", "expires_at": null, "duration_seconds": null, "process_id": 1,
            "allow_battery": false, "battery_threshold": 20, "require_closed_lid": false, "keep_display_awake": false,
            "ended_at": "2026-01-01T02:34:00Z", "end_reason": reason, "exit_code": exit_code, "remaining_seconds": null, "power_source": "ac",
            "battery_percentage": 80, "idle_protection": false, "closed_lid_protection": false, "watchdog": "healthy"
        });
        Event { kind: EventKind::SessionEnded, session: Some(serde_json::from_value(session).unwrap()), sleep_restored: true }
    }

    #[test]
    fn the_kept_copy_follows_the_bundled_program() {
        let dir = std::env::temp_dir().join(format!("nevernap-copy-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bundled = dir.join("bundled");
        for content in ["one", "one", "two"] {
            std::fs::write(&bundled, content).unwrap();
            let copy = keep_copy(&bundled, &dir.join("bin")).unwrap();
            assert_eq!(std::fs::read_to_string(copy).unwrap(), content);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn endings_are_explained() {
        let settings = Settings::default();
        let body = |reason, code| notification(&event(reason, code), &settings).map(|(title, body)| format!("{title}: {body}"));
        assert_eq!(body("process_exited", Some(0)).unwrap(), "Session completed: npm finished after 2h 34m. Normal sleep is back.");
        assert!(body("process_exited", Some(1)).unwrap().starts_with("Command failed: "));
        assert_eq!(body("stopped_by_user", None), None);
        let quiet = Settings { notify_ended: false, ..Default::default() };
        assert_eq!(notification(&event("expired", None), &quiet), None);
        assert!(notification(&event("thermal_pressure", None), &quiet).is_some());
    }
}
