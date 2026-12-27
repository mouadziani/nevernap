//! Native power management. Each module implements [`neversnap_core::engine::Platform`] as `Native`.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::Native;
#[cfg(target_os = "macos")]
pub use macos::Native;
#[cfg(windows)]
pub use windows::Native;

const LID_UNVERIFIED: &str = "Not yet observed on this computer. NeverSnap checks it the first time you close the lid during a session.";

#[cfg(unix)]
fn clock(id: libc::clockid_t) -> std::time::Duration {
    let mut time = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: valid out pointer; the clock ids used by the adapters always exist on their system.
    unsafe { libc::clock_gettime(id, &mut time) };
    std::time::Duration::new(time.tv_sec as u64, time.tv_nsec as u32)
}

#[cfg(test)]
mod tests {
    use super::Native;
    use neversnap_core::engine::Platform;

    #[test]
    fn facts_about_this_computer_are_plausible() {
        let native = Native::new();
        let clocks = native.clocks();
        assert!(clocks.elapsed > clocks.asleep);
        assert!(!native.boot_id().is_empty());
        let me = std::process::id();
        assert!(native.process_start(me).is_some());
        assert_eq!(native.process_start(me), native.process_start(me));
        assert_eq!(native.process_start(u32::MAX - 1), None);
        let power = native.power();
        assert_eq!(power.battery_present, power.percentage.is_some());
        assert!(power.percentage.is_none_or(|p| p <= 100));
        assert!(!native.capabilities().os_version.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn a_finished_child_counts_as_gone_even_before_it_is_reaped() {
        let native = Native::new();
        let mut child = std::process::Command::new("true").spawn().unwrap();
        let start = std::time::Instant::now();
        while native.process_start(child.id()).is_some() {
            assert!(start.elapsed().as_secs() < 5, "zombie still reported as running");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        child.wait().unwrap();
    }

    /// Needs a real power service, so CI containers skip it: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn the_operating_system_lists_the_hold_only_while_held() {
        let mut native = Native::new();
        native.set_idle_hold(true).unwrap();
        // A headless computer has no display to hold, and must say so instead of pretending.
        let display = native.capabilities().capabilities.keep_display_awake.supported;
        assert_eq!(native.set_display_hold(true).is_ok(), display);
        assert!(native.idle_hold_effective().unwrap());
        native.set_display_hold(false).unwrap();
        native.set_idle_hold(false).unwrap();
        assert!(!native.idle_hold_effective().unwrap());
    }
}
