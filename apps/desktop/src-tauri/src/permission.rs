use nevernap_core::Error;
use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub enum Permission {
    Granted,
    Denied,
    Undecided,
}

#[cfg(target_os = "macos")]
mod native {
    use super::Permission;
    use block2::RcBlock;
    use nevernap_core::Error;
    use objc2::runtime::Bool;
    use objc2_foundation::NSError;
    use objc2_user_notifications::{UNAuthorizationOptions, UNAuthorizationStatus, UNNotificationSettings, UNUserNotificationCenter};
    use std::ptr::NonNull;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    fn center() -> Option<objc2::rc::Retained<UNUserNotificationCenter>> {
        let exe = std::env::current_exe().ok()?;
        let bundled = exe.ancestors().any(|p| p.extension().is_some_and(|e| e == "app"));
        bundled.then(UNUserNotificationCenter::currentNotificationCenter)
    }

    pub fn current() -> Permission {
        let Some(center) = center() else { return Permission::Granted };
        let (sender, receiver) = channel();
        let block = RcBlock::new(move |settings: NonNull<UNNotificationSettings>| {
            let status = unsafe { settings.as_ref() }.authorizationStatus();
            let _ = sender.send(match status {
                UNAuthorizationStatus::Denied => Permission::Denied,
                UNAuthorizationStatus::NotDetermined => Permission::Undecided,
                _ => Permission::Granted,
            });
        });
        center.getNotificationSettingsWithCompletionHandler(&block);
        receiver.recv_timeout(Duration::from_secs(3)).unwrap_or(Permission::Granted)
    }

    pub fn request() -> Result<Permission, Error> {
        let Some(center) = center() else { return Ok(Permission::Granted) };
        let (sender, receiver) = channel();
        let block = RcBlock::new(move |_: Bool, error: *mut NSError| {
            let _ = sender.send(unsafe { error.as_ref() }.map(|e| e.localizedDescription().to_string()));
        });
        center.requestAuthorizationWithOptions_completionHandler(UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound, &block);
        let answer = receiver.recv_timeout(Duration::from_secs(120));
        match (current(), answer) {
            (Permission::Undecided, Ok(Some(reason))) => Err(Error::internal(reason)),
            (Permission::Undecided, _) => Err(Error::internal("macOS did not answer. Allow NeverNap in System Settings, Notifications.")),
            (permission, _) => Ok(permission),
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod native {
    use super::Permission;

    pub fn current() -> Permission {
        Permission::Granted
    }

    pub fn request() -> Result<Permission, nevernap_core::Error> {
        Ok(Permission::Granted)
    }
}

#[tauri::command(async)]
pub fn notification_permission() -> Permission {
    native::current()
}

#[tauri::command(async)]
pub fn request_notifications() -> Result<Permission, Error> {
    native::request()
}

#[tauri::command]
pub fn open_notification_settings(app: AppHandle) -> Result<(), Error> {
    let url = "x-apple.systempreferences:com.apple.Notifications-Settings.extension?id=app.nevernap.desktop";
    app.opener().open_url(url, None::<&str>).map_err(Error::internal)
}
