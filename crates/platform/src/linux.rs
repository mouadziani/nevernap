//! Linux: logind inhibitor locks plus the session inhibitors of GNOME and KDE, and sysfs for battery and heat.
//! Every hold here is tied to a file descriptor or a D-Bus connection, so the system drops it when the daemon dies.

use neversnap_core::engine::{Clocks, Platform};
use neversnap_core::*;
use std::fs;
use std::path::{Path, PathBuf};
use zbus::blocking::Connection;
use zbus::zvariant::OwnedFd;

const APP: &str = "NeverSnap";
const WHY: &str = "A NeverSnap session is active";
/// GNOME session manager inhibitor flags.
const GNOME_SUSPEND: u32 = 4;
const GNOME_IDLE: u32 = 8;

#[derive(Default)]
pub struct Native {
    idle: Option<OwnedFd>,
    lid: Option<OwnedFd>,
    /// Closing a connection releases the desktop inhibitors taken through it.
    desktop_idle: Option<Connection>,
    desktop_display: Option<Connection>,
}

fn login1(method: &str, body: &(impl serde::Serialize + zbus::zvariant::DynamicType)) -> zbus::Result<zbus::Message> {
    let bus = Connection::system()?;
    bus.call_method(Some("org.freedesktop.login1"), "/org/freedesktop/login1", Some("org.freedesktop.login1.Manager"), method, body)
}

fn inhibit(what: &str) -> Result<OwnedFd, Error> {
    let reply = login1("Inhibit", &(what, APP, WHY, "block")).and_then(|r| r.body().deserialize::<OwnedFd>());
    reply.map_err(|e| Error::new(ErrorCode::PermissionDenied, format!("systemd-logind refused the {what} lock: {e}")))
}

/// Desktops run their own idle timers. Unsupported ones are skipped: the logind lock is the baseline.
fn desktop_inhibit(display: bool) -> Option<Connection> {
    let bus = Connection::session().ok()?;
    let flags = if display { GNOME_SUSPEND | GNOME_IDLE } else { GNOME_SUSPEND };
    let gnome =
        bus.call_method(Some("org.gnome.SessionManager"), "/org/gnome/SessionManager", Some("org.gnome.SessionManager"), "Inhibit", &(APP, 0u32, WHY, flags));
    let (name, path) = if display {
        ("org.freedesktop.ScreenSaver", "/org/freedesktop/ScreenSaver")
    } else {
        ("org.freedesktop.PowerManagement.Inhibit", "/org/freedesktop/PowerManagement/Inhibit")
    };
    let freedesktop = bus.call_method(Some(name), path, Some(name), "Inhibit", &(APP, WHY));
    (gnome.is_ok() || freedesktop.is_ok()).then_some(bus)
}

fn read(path: impl AsRef<Path>) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

fn entries(dir: &str) -> Vec<PathBuf> {
    fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect()
}

fn lid_state() -> Option<bool> {
    entries("/proc/acpi/button/lid").iter().find_map(|lid| read(lid.join("state"))).map(|s| s.ends_with("closed"))
}

fn external_display() -> bool {
    entries("/sys/class/drm").iter().any(|connector| {
        let name = connector.file_name().unwrap_or_default().to_string_lossy().into_owned();
        !["eDP", "LVDS", "DSI"].iter().any(|internal| name.contains(internal)) && read(connector.join("status")).as_deref() == Some("connected")
    })
}

fn thermal(root: &str) -> Thermal {
    let mut worst = Thermal::Unknown;
    for zone in entries(root).iter().filter(|p| p.join("trip_point_0_type").exists()) {
        let number = |file: String| read(zone.join(file)).and_then(|v| v.parse::<i64>().ok());
        let Some(now) = number("temp".into()) else { continue };
        if worst == Thermal::Unknown {
            worst = Thermal::Normal;
        }
        for trip in 0.. {
            let Some(kind) = read(zone.join(format!("trip_point_{trip}_type"))) else { break };
            let reached = number(format!("trip_point_{trip}_temp")).is_some_and(|limit| limit > 0 && now >= limit);
            let level = match kind.as_str() {
                "critical" => Thermal::Critical,
                "hot" => Thermal::Serious,
                "passive" => Thermal::Elevated,
                _ => continue,
            };
            if reached && severity(level) > severity(worst) {
                worst = level;
            }
        }
    }
    worst
}

fn severity(level: Thermal) -> u8 {
    match level {
        Thermal::Unknown => 0,
        Thermal::Normal => 1,
        Thermal::Elevated => 2,
        Thermal::Serious => 3,
        Thermal::Critical => 4,
    }
}

fn power(root: &str, thermal: Thermal) -> Power {
    let (mut levels, mut charging, mut discharging, mut mains) = (vec![], false, false, None);
    for supply in entries(root) {
        let get = |file: &str| read(supply.join(file));
        // Batteries of mice and headsets say "Device".
        if get("scope").as_deref() == Some("Device") {
            continue;
        }
        match get("type").as_deref() {
            Some("Battery") => {
                levels.extend(get("capacity").and_then(|c| c.parse::<u32>().ok()));
                charging |= get("status").as_deref() == Some("Charging");
                discharging |= get("status").as_deref() == Some("Discharging");
            }
            Some("Mains" | "USB") => *mains.get_or_insert(false) |= get("online").is_some_and(|v| v != "0"),
            _ => {}
        }
    }
    let source = match (mains, levels.is_empty()) {
        (Some(true), _) | (None, true) => PowerSource::Ac,
        (Some(false), false) => PowerSource::Battery,
        (Some(false), true) => PowerSource::Unknown,
        (None, false) => {
            if discharging {
                PowerSource::Battery
            } else {
                PowerSource::Ac
            }
        }
    };
    Power {
        source,
        battery_present: !levels.is_empty(),
        percentage: (!levels.is_empty()).then(|| (levels.iter().sum::<u32>() / levels.len() as u32).min(100) as u8),
        charging: (!levels.is_empty()).then_some(charging),
        thermal,
    }
}

/// Start time from `/proc/<pid>/stat`. The command name may contain spaces and parentheses.
fn start_time(stat: &str) -> Option<u64> {
    let fields: Vec<_> = stat.rsplit_once(')')?.1.split_whitespace().collect();
    if matches!(*fields.first()?, "Z" | "X") { None } else { fields.get(19)?.parse().ok() }
}

impl Native {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Platform for Native {
    fn set_idle_hold(&mut self, on: bool) -> Result<(), Error> {
        if on && self.idle.is_none() {
            self.idle = Some(inhibit("idle")?);
            self.desktop_idle = desktop_inhibit(false);
        } else if !on {
            self.idle = None;
            self.desktop_idle = None;
        }
        Ok(())
    }

    fn set_display_hold(&mut self, on: bool) -> Result<(), Error> {
        self.desktop_display = if on {
            Some(desktop_inhibit(true).ok_or_else(|| Error::new(ErrorCode::UnsupportedCapability, "This desktop offers no way to keep the display on."))?)
        } else {
            None
        };
        Ok(())
    }

    fn lid_snapshot(&self) -> Result<Option<(String, String)>, Error> {
        Ok(None)
    }

    fn lid_apply(&mut self) -> Result<(), Error> {
        self.lid = Some(inhibit("handle-lid-switch")?);
        Ok(())
    }

    fn lid_refresh(&mut self) -> Result<bool, Error> {
        Ok(true)
    }

    fn lid_restore(&mut self, _original: Option<&str>) -> Result<(), Error> {
        self.lid = None;
        Ok(())
    }

    fn lid_closed(&self) -> Option<bool> {
        let closed = lid_state()?;
        if closed && external_display() { None } else { Some(closed) }
    }

    fn idle_hold_effective(&self) -> Result<bool, Error> {
        type Inhibitor = (String, String, String, String, u32, u32);
        let list: Vec<Inhibitor> = login1("ListInhibitors", &()).and_then(|r| r.body().deserialize()).map_err(Error::internal)?;
        Ok(list.iter().any(|(what, .., pid)| what == "idle" && *pid == std::process::id()))
    }

    fn power(&self) -> Power {
        power("/sys/class/power_supply", thermal("/sys/class/thermal"))
    }

    fn process_start(&self, pid: u32) -> Option<u64> {
        start_time(&read(format!("/proc/{pid}/stat"))?)
    }

    fn logged_in(&self) -> bool {
        let Some(id) = std::env::var("XDG_SESSION_ID").ok().filter(|id| id.chars().all(|c| c.is_ascii_alphanumeric())) else { return true };
        // logind removes the file, or marks the session as closing while our process keeps it alive.
        read(format!("/run/systemd/sessions/{id}")).is_some_and(|state| !state.lines().any(|l| l == "STATE=closing"))
    }

    fn clocks(&self) -> Clocks {
        let elapsed = super::clock(libc::CLOCK_BOOTTIME);
        Clocks { elapsed, asleep: elapsed.saturating_sub(super::clock(libc::CLOCK_MONOTONIC)) }
    }

    fn boot_id(&self) -> String {
        read("/proc/sys/kernel/random/boot_id").unwrap_or_default()
    }

    fn capabilities(&self) -> Capabilities {
        let logind = Path::new("/run/systemd/seats").exists();
        let idle = if logind { Capability::supported("") } else { Capability::unsupported("NeverSnap needs systemd-logind.") };
        let lid = match (lid_state(), logind) {
            (Some(_), true) => Capability::supported(super::LID_UNVERIFIED),
            (Some(_), false) => Capability::unsupported("NeverSnap needs systemd-logind."),
            (None, _) => Capability::unsupported("This computer has no lid."),
        };
        let power = self.power();
        let either = |supported, reason| if supported { Capability::supported("") } else { Capability::unsupported(reason) };
        let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_uppercase();
        let display = ["GNOME", "KDE", "CINNAMON", "XFCE", "MATE", "UNITY", "BUDGIE"].iter().any(|d| desktop.contains(d));
        let os = read("/etc/os-release").unwrap_or_default();
        let os = os.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")).map_or("Linux", |v| v.trim_matches('"'));
        Capabilities {
            platform: "linux".into(),
            architecture: std::env::consts::ARCH.into(),
            os_version: os.into(),
            capabilities: CapabilitySet {
                prevent_idle_sleep: idle,
                keep_display_awake: either(display, "This desktop offers no known way to keep the display on."),
                closed_lid: lid,
                battery_monitoring: either(power.battery_present, "This computer has no battery."),
                thermal_monitoring: either(power.thermal != Thermal::Unknown, "This computer reports no thermal limits."),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(files: &[(&str, &str)]) -> String {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("ns-sysfs-{}-{n}", std::process::id()));
        for (path, content) in files {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
        root.to_string_lossy().into_owned()
    }

    #[test]
    fn stat_with_a_hostile_command_name() {
        let tail = "S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 98765 0";
        assert_eq!(start_time(&format!("12 (a) S (b) {tail}")), Some(98765));
        assert_eq!(start_time("12 (x) Z 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 98765 0"), None);
    }

    #[test]
    fn power_supplies() {
        let laptop = tree(&[
            ("BAT0/type", "Battery"),
            ("BAT0/capacity", "41"),
            ("BAT0/status", "Discharging"),
            ("AC/type", "Mains"),
            ("AC/online", "0"),
            ("mouse/type", "Battery"),
            ("mouse/scope", "Device"),
            ("mouse/capacity", "3"),
        ]);
        let state = power(&laptop, Thermal::Normal);
        assert_eq!((state.source, state.percentage), (PowerSource::Battery, Some(41)));
        assert_eq!(power("/nonexistent", Thermal::Normal).source, PowerSource::Ac);
    }

    #[test]
    fn thermal_trip_points() {
        let zone = |temp| {
            tree(&[
                ("z/temp", temp),
                ("z/trip_point_0_type", "passive"),
                ("z/trip_point_0_temp", "80000"),
                ("z/trip_point_1_type", "critical"),
                ("z/trip_point_1_temp", "100000"),
            ])
        };
        assert_eq!(thermal(&zone("50000")), Thermal::Normal);
        assert_eq!(thermal(&zone("81000")), Thermal::Elevated);
        assert_eq!(thermal(&zone("100000")), Thermal::Critical);
        assert_eq!(thermal("/nonexistent"), Thermal::Unknown);
    }
}
