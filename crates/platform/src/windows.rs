//! Windows: power requests, the lid-close action of the active power scheme, and power status.

use neversnap_core::engine::{Clocks, Platform};
use neversnap_core::*;
use serde::{Deserialize, Serialize};
use std::ffi::c_void;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DISABLED_BY_POLICY, HANDLE, INVALID_HANDLE_VALUE, LocalFree};
use windows_sys::Win32::System::Power::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::System::WindowsProgramming::QueryUnbiasedInterruptTime;
use windows_sys::core::GUID;

const BUTTONS: GUID = GUID::from_u128(0x4f971e89_eebd_4455_a8de_9e59040e7347);
const LID_ACTION: GUID = GUID::from_u128(0x5ca83367_6e45_459f_a27b_476b1d01c936);
const LID_STATE: GUID = GUID::from_u128(0xba3e0f4d_b817_4094_a2d1_d56379e6a0f3);
const DO_NOTHING: u32 = 0;
const DEVICE_NOTIFY_CALLBACK: u32 = 2;
const RUN_ONCE: &str = r"Software\Microsoft\Windows\CurrentVersion\RunOnce";
const LID_UNKNOWN: u8 = 2;

static LID: AtomicU8 = AtomicU8::new(LID_UNKNOWN);

/// The lid actions of one power scheme before NeverSnap touched them.
#[derive(Serialize, Deserialize, PartialEq)]
struct LidAction {
    scheme: String,
    ac: u32,
    dc: u32,
}

pub struct Native {
    request: HANDLE,
    idle: bool,
    display: bool,
    /// Scheme that currently carries our lid action.
    scheme: Option<u128>,
}

// SAFETY: a power request handle may be used from any thread.
unsafe impl Send for Native {}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn check(status: u32, what: &str) -> Result<(), Error> {
    if status == 0 { Ok(()) } else { Err(Error::internal(format!("{what}: {}", std::io::Error::from_raw_os_error(status as i32)))) }
}

fn last_error(what: &str) -> Error {
    Error::internal(format!("{what}: {}", std::io::Error::last_os_error()))
}

fn number(guid: &GUID) -> u128 {
    let [a, b, c, d, e, f, g, h] = guid.data4;
    (u128::from(guid.data1) << 96) | (u128::from(guid.data2) << 80) | (u128::from(guid.data3) << 64) | u128::from(u64::from_be_bytes([a, b, c, d, e, f, g, h]))
}

fn active_scheme() -> Result<u128, Error> {
    let mut scheme: *mut GUID = std::ptr::null_mut();
    // SAFETY: on success Windows hands over one GUID that must be freed with LocalFree.
    unsafe {
        check(PowerGetActiveScheme(std::ptr::null_mut(), &mut scheme), "Reading the active power plan")?;
        let value = number(&*scheme);
        LocalFree(scheme.cast());
        Ok(value)
    }
}

fn lid_action(scheme: u128) -> Result<(u32, u32), Error> {
    let scheme = GUID::from_u128(scheme);
    let (mut ac, mut dc) = (0, 0);
    // SAFETY: all pointers are valid for the duration of the calls.
    unsafe {
        check(PowerReadACValueIndex(std::ptr::null_mut(), &scheme, &BUTTONS, &LID_ACTION, &mut ac), "Reading the lid action")?;
        check(PowerReadDCValueIndex(std::ptr::null_mut(), &scheme, &BUTTONS, &LID_ACTION, &mut dc), "Reading the lid action")?;
    }
    Ok((ac, dc))
}

fn set_lid_action(scheme: u128, ac: Option<u32>, dc: Option<u32>) -> Result<(), Error> {
    let guid = GUID::from_u128(scheme);
    // SAFETY: all pointers are valid for the duration of the calls.
    unsafe {
        if let Some(value) = ac {
            check(PowerWriteACValueIndex(std::ptr::null_mut(), &guid, &BUTTONS, &LID_ACTION, value), "Changing the lid action")?;
        }
        if let Some(value) = dc {
            check(PowerWriteDCValueIndex(std::ptr::null_mut(), &guid, &BUTTONS, &LID_ACTION, value), "Changing the lid action")?;
        }
        // Edits take effect when the scheme is activated. Never activate one the user is not using.
        if active_scheme()? == scheme {
            check(PowerSetActiveScheme(std::ptr::null_mut(), &guid), "Applying the lid action")?;
        }
    }
    Ok(())
}

/// The change survives a reboot, so Windows is asked to run the recovery at the next sign-in.
fn set_recovery_at_login(on: bool) -> Result<(), Error> {
    let (key, name) = (wide(RUN_ONCE), wide("NeverSnapRecover"));
    // SAFETY: strings are null-terminated and the size matches the data.
    unsafe {
        if on {
            let exe = neversnap_core::client::executable().map_err(Error::internal)?;
            let command = wide(&format!("\"{}\" recover", exe.display()));
            let size = (command.len() * 2) as u32;
            check(RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), REG_SZ, command.as_ptr().cast(), size), "Registering recovery")
        } else {
            // Already gone is fine: Windows removes the entry when it runs it.
            RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr());
            Ok(())
        }
    }
}

fn registry_value(path: &str, name: &str, text: bool) -> Option<String> {
    let (path, name, mut buffer) = (wide(path), wide(name), [0u16; 128]);
    let mut size = size_of_val(&buffer) as u32;
    let flags = if text { RRF_RT_REG_SZ } else { RRF_RT_REG_DWORD };
    // SAFETY: `size` describes `buffer`.
    let status = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, path.as_ptr(), name.as_ptr(), flags, std::ptr::null_mut(), buffer.as_mut_ptr().cast(), &mut size) };
    if status != 0 {
        return None;
    }
    if !text {
        return Some((u32::from(buffer[0]) | (u32::from(buffer[1]) << 16)).to_string());
    }
    Some(String::from_utf16_lossy(&buffer[..size as usize / 2]).trim_end_matches('\0').to_string())
}

unsafe extern "system" fn on_lid_change(_context: *const c_void, _kind: u32, setting: *const c_void) -> u32 {
    // SAFETY: Windows passes a valid POWERBROADCAST_SETTING; the lid setting carries one DWORD, 0 = closed.
    let setting = unsafe { &*setting.cast::<POWERBROADCAST_SETTING>() };
    LID.store(setting.Data[0], Ordering::Relaxed);
    0
}

impl Native {
    pub fn new() -> Self {
        static WATCH_LID: std::sync::Once = std::sync::Once::new();
        WATCH_LID.call_once(|| {
            let mut parameters = DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS { Callback: Some(on_lid_change), Context: std::ptr::null_mut() };
            let mut handle = std::ptr::null_mut();
            // SAFETY: Windows copies the parameters; the callback is static. Without it the lid state stays unknown.
            unsafe { PowerSettingRegisterNotification(&LID_STATE, DEVICE_NOTIFY_CALLBACK, (&raw mut parameters).cast(), &mut handle) };
        });
        Self { request: INVALID_HANDLE_VALUE, idle: false, display: false, scheme: None }
    }

    fn hold(&mut self, kind: POWER_REQUEST_TYPE, on: bool) -> Result<(), Error> {
        // SAFETY: the reason string outlives the create call, which copies it.
        unsafe {
            if self.request == INVALID_HANDLE_VALUE {
                let mut reason = wide("A NeverSnap session is active");
                let mut context: REASON_CONTEXT = std::mem::zeroed();
                context.Flags = POWER_REQUEST_CONTEXT_SIMPLE_STRING;
                context.Reason.SimpleReasonString = reason.as_mut_ptr();
                self.request = PowerCreateRequest(&context);
                if self.request == INVALID_HANDLE_VALUE {
                    return Err(last_error("Creating the power request"));
                }
            }
            let done = if on { PowerSetRequest(self.request, kind) } else { PowerClearRequest(self.request, kind) };
            if done == 0 { Err(last_error("Changing the power request")) } else { Ok(()) }
        }
    }
}

impl Default for Native {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Native {
    fn drop(&mut self) {
        if self.request != INVALID_HANDLE_VALUE {
            // SAFETY: owned handle, closed once.
            unsafe { CloseHandle(self.request) };
        }
    }
}

impl Platform for Native {
    fn set_idle_hold(&mut self, on: bool) -> Result<(), Error> {
        if on != self.idle {
            self.hold(PowerRequestSystemRequired, on)?;
            self.idle = on;
        }
        Ok(())
    }

    fn set_display_hold(&mut self, on: bool) -> Result<(), Error> {
        if on != self.display {
            self.hold(PowerRequestDisplayRequired, on)?;
            self.display = on;
        }
        Ok(())
    }

    fn lid_snapshot(&self) -> Result<Option<(String, String)>, Error> {
        let scheme = active_scheme()?;
        let (ac, dc) = lid_action(scheme)?;
        let json = |ac, dc| serde_json::to_string(&LidAction { scheme: format!("{scheme:032x}"), ac, dc }).map_err(Error::internal);
        Ok(Some((json(ac, dc)?, json(DO_NOTHING, DO_NOTHING)?)))
    }

    fn lid_apply(&mut self) -> Result<(), Error> {
        let scheme = active_scheme()?;
        self.scheme = Some(scheme);
        set_recovery_at_login(true)?;
        set_lid_action(scheme, Some(DO_NOTHING), Some(DO_NOTHING))
    }

    fn lid_refresh(&mut self) -> Result<bool, Error> {
        Ok(self.scheme == Some(active_scheme()?))
    }

    fn lid_restore(&mut self, original: Option<&str>) -> Result<(), Error> {
        let Some(original) = original else { return Ok(()) };
        let original: LidAction = serde_json::from_str(original).map_err(Error::internal)?;
        let scheme = u128::from_str_radix(&original.scheme, 16).map_err(Error::internal)?;
        // A deleted power plan has nothing left to restore.
        if let Ok((ac, dc)) = lid_action(scheme) {
            // Anything other than our value was chosen by the user during the session and stays.
            set_lid_action(scheme, (ac == DO_NOTHING).then_some(original.ac), (dc == DO_NOTHING).then_some(original.dc))?;
        }
        self.scheme = None;
        set_recovery_at_login(false)
    }

    fn lid_closed(&self) -> Option<bool> {
        match LID.load(Ordering::Relaxed) {
            0 => Some(true),
            1 => Some(false),
            _ => None,
        }
    }

    fn idle_hold_effective(&self) -> Result<bool, Error> {
        let mut state = 0u32;
        // SAFETY: SystemExecutionState writes one ULONG.
        let status = unsafe { CallNtPowerInformation(SystemExecutionState, std::ptr::null(), 0, (&raw mut state).cast(), size_of::<u32>() as u32) };
        if status != 0 {
            return Err(Error::internal(format!("Reading the execution state failed (0x{status:08x})")));
        }
        Ok(self.idle && state & ES_SYSTEM_REQUIRED != 0)
    }

    fn power(&self) -> Power {
        // SAFETY: plain out structure.
        let status = unsafe {
            let mut status: SYSTEM_POWER_STATUS = std::mem::zeroed();
            if GetSystemPowerStatus(&mut status) == 0 {
                status.ACLineStatus = 255;
                status.BatteryFlag = 128;
            }
            status
        };
        const NO_BATTERY: u8 = 128;
        const CHARGING: u8 = 8;
        let present = status.BatteryFlag & NO_BATTERY == 0 && status.BatteryLifePercent <= 100;
        Power {
            source: match status.ACLineStatus {
                0 => PowerSource::Battery,
                1 => PowerSource::Ac,
                _ => PowerSource::Unknown,
            },
            battery_present: present,
            percentage: present.then_some(status.BatteryLifePercent),
            charging: present.then_some(status.BatteryFlag & CHARGING != 0),
            thermal: Thermal::Unknown,
        }
    }

    fn process_start(&self, pid: u32) -> Option<u64> {
        // SAFETY: the handle is checked and closed; out pointers are valid.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return None;
            }
            let (mut created, mut exited, mut kernel, mut user) = std::mem::zeroed();
            let known = GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user) != 0;
            CloseHandle(process);
            // A handle elsewhere keeps finished processes around; those have an exit time.
            let running = exited.dwLowDateTime == 0 && exited.dwHighDateTime == 0;
            (known && running).then_some((u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime))
        }
    }

    fn logged_in(&self) -> bool {
        // Windows ends every process of the user at sign-out, this one included.
        true
    }

    fn clocks(&self) -> Clocks {
        let mut awake = 0;
        // SAFETY: valid out pointer.
        let elapsed = Duration::from_millis(unsafe {
            QueryUnbiasedInterruptTime(&mut awake);
            GetTickCount64()
        });
        Clocks { elapsed, asleep: elapsed.saturating_sub(Duration::from_nanos(awake * 100)) }
    }

    fn boot_id(&self) -> String {
        registry_value(r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters", "BootId", false).unwrap_or_default()
    }

    fn capabilities(&self) -> Capabilities {
        let version = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
        let build = registry_value(version, "CurrentBuildNumber", true).unwrap_or_default();
        // The registry still calls Windows 11 "Windows 10"; the build number is what distinguishes them.
        let name = if build.parse::<u32>().is_ok_and(|b| b >= 22000) { "Windows 11" } else { "Windows 10" };
        // SAFETY: plain out structure and static GUIDs.
        let (lid_present, by_policy) = unsafe {
            let mut system: SYSTEM_POWER_CAPABILITIES = std::mem::zeroed();
            let present = GetPwrCapabilities(&mut system) && system.LidPresent;
            let blocked = |access| PowerSettingAccessCheck(access, &LID_ACTION) == ERROR_ACCESS_DISABLED_BY_POLICY;
            (present, blocked(ACCESS_AC_POWER_SETTING_INDEX) || blocked(ACCESS_DC_POWER_SETTING_INDEX))
        };
        let lid = match (lid_present, by_policy) {
            (false, _) => Capability::unsupported("This computer has no lid."),
            (true, true) => Capability::unsupported("Your organization manages the lid setting."),
            (true, false) => Capability::supported(super::LID_UNVERIFIED),
        };
        let battery = if self.power().battery_present { Capability::supported("") } else { Capability::unsupported("This computer has no battery.") };
        Capabilities {
            platform: "windows".into(),
            architecture: std::env::consts::ARCH.into(),
            os_version: format!("{name} (build {build})"),
            capabilities: CapabilitySet {
                prevent_idle_sleep: Capability::supported(""),
                keep_display_awake: Capability::supported(""),
                closed_lid: lid,
                battery_monitoring: battery,
                thermal_monitoring: Capability::unsupported("Windows offers apps no reliable thermal state."),
            },
        }
    }
}
