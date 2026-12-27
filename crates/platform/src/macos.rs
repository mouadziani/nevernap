//! macOS: IOKit power assertions, the clamshell switch of the power root domain, and IOPowerSources.

use core_foundation::array::{CFArray, CFArrayRef};
use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::number::CFNumber;
use core_foundation::string::{CFString, CFStringRef};
use neversnap_core::engine::{Clocks, Platform};
use neversnap_core::*;
use std::ffi::{CStr, c_char, c_void};

type AssertionId = u32;
type Port = u32;

const ASSERTION_LEVEL_ON: u32 = 255;
/// `kPMSetClamshellSleepState` from IOKit/pwr_mgt/IOPMLibDefs.h. Its neighbours shut the computer down: do not guess.
const SET_CLAMSHELL_SLEEP_STATE: u32 = 12;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOPMAssertionCreateWithName(kind: CFStringRef, level: u32, name: CFStringRef, id: *mut AssertionId) -> i32;
    fn IOPMAssertionRelease(id: AssertionId) -> i32;
    fn IOPMCopyAssertionsByProcess(out: *mut CFDictionaryRef) -> i32;
    fn IOPMFindPowerManagement(main_port: Port) -> Port;
    fn IOServiceClose(connection: Port) -> i32;
    fn IOConnectCallScalarMethod(connection: Port, selector: u32, input: *const u64, inputs: u32, output: *mut u64, outputs: *mut u32) -> i32;
    fn IOServiceMatching(name: *const c_char) -> CFTypeRef;
    fn IOServiceGetMatchingService(main_port: Port, matching: CFTypeRef) -> Port;
    fn IORegistryEntryCreateCFProperty(entry: Port, key: CFStringRef, allocator: *const c_void, options: u32) -> CFTypeRef;
    fn IOObjectRelease(object: Port) -> i32;
    fn IOPSCopyPowerSourcesInfo() -> CFTypeRef;
    fn IOPSCopyPowerSourcesList(info: CFTypeRef) -> CFArrayRef;
    fn IOPSGetPowerSourceDescription(info: CFTypeRef, source: CFTypeRef) -> CFDictionaryRef;
    fn IOPSGetProvidingPowerSourceType(info: CFTypeRef) -> CFStringRef;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGSessionCopyCurrentDictionary() -> CFDictionaryRef;
    fn CGGetOnlineDisplayList(max: u32, displays: *mut u32, count: *mut u32) -> i32;
    fn CGDisplayIsBuiltin(display: u32) -> u32;
}

#[derive(Default)]
pub struct Native {
    idle: Option<AssertionId>,
    display: Option<AssertionId>,
    lid: bool,
}

fn check(status: i32, what: &str) -> Result<(), Error> {
    if status == 0 { Ok(()) } else { Err(Error::internal(format!("{what} failed (IOKit error 0x{status:08x})"))) }
}

fn set_assertion(slot: &mut Option<AssertionId>, on: bool, kind: &'static str) -> Result<(), Error> {
    match (on, *slot) {
        (true, None) => {
            let (kind, name) = (CFString::from_static_string(kind), CFString::from_static_string("NeverSnap session"));
            let mut id = 0;
            // SAFETY: both strings outlive the call and `id` is a valid out pointer.
            check(
                unsafe { IOPMAssertionCreateWithName(kind.as_concrete_TypeRef(), ASSERTION_LEVEL_ON, name.as_concrete_TypeRef(), &mut id) },
                "Creating the power assertion",
            )?;
            *slot = Some(id);
        }
        (false, Some(id)) => {
            *slot = None;
            // SAFETY: `id` came from a successful create and is released once.
            check(unsafe { IOPMAssertionRelease(id) }, "Releasing the power assertion")?;
        }
        _ => {}
    }
    Ok(())
}

/// The kernel accepts this without privileges, but offers no way to read the result back: the
/// registry only refreshes on a real lid event. That is why the engine verifies by observation.
fn set_clamshell_sleep_disabled(disabled: bool) -> Result<(), Error> {
    // SAFETY: plain IOKit calls; the connection is closed before returning.
    unsafe {
        let connection = IOPMFindPowerManagement(0);
        if connection == 0 {
            return Err(Error::internal("Could not reach the macOS power management service."));
        }
        let input = u64::from(disabled);
        let status = IOConnectCallScalarMethod(connection, SET_CLAMSHELL_SLEEP_STATE, &input, 1, std::ptr::null_mut(), std::ptr::null_mut());
        IOServiceClose(connection);
        check(status, "Changing the lid behaviour")
    }
}

/// `Some(true)` when closed, `None` on Macs without a lid.
fn clamshell_closed() -> Option<bool> {
    let key = CFString::from_static_string("AppleClamshellState");
    // SAFETY: `IOServiceMatching` returns a dictionary consumed by the lookup; the property follows the create rule.
    unsafe {
        let service = IOServiceGetMatchingService(0, IOServiceMatching(c"IOPMrootDomain".as_ptr()));
        if service == 0 {
            return None;
        }
        let value = IORegistryEntryCreateCFProperty(service, key.as_concrete_TypeRef(), std::ptr::null(), 0);
        IOObjectRelease(service);
        if value.is_null() {
            return None;
        }
        CFType::wrap_under_create_rule(value).downcast::<CFBoolean>().map(bool::from)
    }
}

fn external_display() -> bool {
    let (mut displays, mut count) = ([0; 16], 0);
    // SAFETY: the buffer length matches `max`.
    unsafe { CGGetOnlineDisplayList(16, displays.as_mut_ptr(), &mut count) == 0 && displays.iter().take(count as usize).any(|d| CGDisplayIsBuiltin(*d) == 0) }
}

fn sysctl(name: &CStr) -> String {
    let mut buffer = [0u8; 256];
    let mut size = buffer.len();
    // SAFETY: `size` describes `buffer`.
    let status = unsafe { libc::sysctlbyname(name.as_ptr(), buffer.as_mut_ptr().cast(), &mut size, std::ptr::null_mut(), 0) };
    if status != 0 {
        return String::new();
    }
    String::from_utf8_lossy(&buffer[..size]).trim_end_matches('\0').to_string()
}

impl Native {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Platform for Native {
    fn set_idle_hold(&mut self, on: bool) -> Result<(), Error> {
        set_assertion(&mut self.idle, on, "PreventUserIdleSystemSleep")
    }

    fn set_display_hold(&mut self, on: bool) -> Result<(), Error> {
        set_assertion(&mut self.display, on, "PreventUserIdleDisplaySleep")
    }

    fn lid_snapshot(&self) -> Result<Option<(String, String)>, Error> {
        // The switch lives in the kernel and outlives the daemon, so it must be journaled.
        Ok(Some(("0".into(), "1".into())))
    }

    fn lid_apply(&mut self) -> Result<(), Error> {
        set_clamshell_sleep_disabled(true)?;
        self.lid = true;
        Ok(())
    }

    fn lid_refresh(&mut self) -> Result<bool, Error> {
        // powerd shares this switch and clears it, for example when a display is unplugged.
        set_clamshell_sleep_disabled(true).map(|()| true)
    }

    fn lid_restore(&mut self, original: Option<&str>) -> Result<(), Error> {
        if self.lid || original.is_some() {
            set_clamshell_sleep_disabled(false)?;
            self.lid = false;
        }
        Ok(())
    }

    fn lid_closed(&self) -> Option<bool> {
        let closed = clamshell_closed()?;
        if closed && external_display() { None } else { Some(closed) }
    }

    fn idle_hold_effective(&self) -> Result<bool, Error> {
        let mut processes = std::ptr::null();
        // SAFETY: valid out pointer; the returned dictionary follows the create rule.
        check(unsafe { IOPMCopyAssertionsByProcess(&mut processes) }, "Reading power assertions")?;
        if processes.is_null() {
            return Ok(false);
        }
        // SAFETY: documented as pid -> array of assertion dictionaries.
        let processes: CFDictionary<CFNumber, CFArray<CFDictionary<CFString, CFType>>> = unsafe { TCFType::wrap_under_create_rule(processes) };
        let Some(assertions) = processes.find(CFNumber::from(std::process::id() as i32)) else { return Ok(false) };
        let (kind, wanted) = (CFString::from_static_string("AssertType"), CFString::from_static_string("PreventUserIdleSystemSleep"));
        Ok(assertions.iter().any(|a| a.find(&kind).and_then(|v| v.downcast::<CFString>()).is_some_and(|v| v == wanted)))
    }

    fn power(&self) -> Power {
        let mut power = Power { source: PowerSource::Unknown, battery_present: false, percentage: None, charging: None, thermal: thermal() };
        // SAFETY: `info` and `list` follow the create rule; descriptions are borrowed from `info`.
        unsafe {
            let info = IOPSCopyPowerSourcesInfo();
            if info.is_null() {
                return power;
            }
            let info = CFType::wrap_under_create_rule(info);
            let source = IOPSGetProvidingPowerSourceType(info.as_CFTypeRef());
            if !source.is_null() {
                power.source = match CFString::wrap_under_get_rule(source).to_string().as_str() {
                    "AC Power" => PowerSource::Ac,
                    // A UPS is a battery too: it runs out.
                    "Battery Power" | "UPS Power" => PowerSource::Battery,
                    _ => PowerSource::Unknown,
                };
            }
            let list = IOPSCopyPowerSourcesList(info.as_CFTypeRef());
            if list.is_null() {
                return power;
            }
            for item in CFArray::<CFType>::wrap_under_create_rule(list).iter() {
                let description = IOPSGetPowerSourceDescription(info.as_CFTypeRef(), item.as_CFTypeRef());
                if description.is_null() {
                    continue;
                }
                let description: CFDictionary<CFString, CFType> = TCFType::wrap_under_get_rule(description);
                let get = |key: &'static str| description.find(CFString::from_static_string(key));
                if get("Type").and_then(|v| v.downcast::<CFString>()).is_none_or(|t| t != "InternalBattery") {
                    continue;
                }
                let number = |key| get(key).and_then(|v| v.downcast::<CFNumber>()).and_then(|n| n.to_i64());
                if let (Some(current), Some(max @ 1..)) = (number("Current Capacity"), number("Max Capacity")) {
                    power.battery_present = true;
                    power.percentage = Some((current * 100 / max).clamp(0, 100) as u8);
                    power.charging = get("Is Charging").and_then(|v| v.downcast::<CFBoolean>()).map(bool::from);
                }
            }
        }
        power
    }

    fn process_start(&self, pid: u32) -> Option<u64> {
        // SAFETY: a zeroed proc_bsdinfo is valid and `size` describes it.
        unsafe {
            let mut info: libc::proc_bsdinfo = std::mem::zeroed();
            let size = size_of::<libc::proc_bsdinfo>() as i32;
            let read = libc::proc_pidinfo(i32::try_from(pid).ok()?, libc::PROC_PIDTBSDINFO, 0, (&raw mut info).cast(), size);
            (read == size && info.pbi_status != libc::SZOMB).then_some(info.pbi_start_tvsec * 1_000_000 + info.pbi_start_tvusec)
        }
    }

    fn logged_in(&self) -> bool {
        // SAFETY: follows the create rule; null means there is no graphical session.
        unsafe {
            let session = CGSessionCopyCurrentDictionary();
            if session.is_null() {
                return false;
            }
            drop(CFDictionary::<CFString, CFType>::wrap_under_create_rule(session));
            true
        }
    }

    fn clocks(&self) -> Clocks {
        let elapsed = super::clock(libc::CLOCK_MONOTONIC_RAW);
        Clocks { elapsed, asleep: elapsed.saturating_sub(super::clock(libc::CLOCK_UPTIME_RAW)) }
    }

    fn boot_id(&self) -> String {
        sysctl(c"kern.bootsessionuuid")
    }

    fn capabilities(&self) -> Capabilities {
        let lid = if clamshell_closed().is_some() { Capability::supported(super::LID_UNVERIFIED) } else { Capability::unsupported("This Mac has no lid.") };
        let battery = if self.power().battery_present { Capability::supported("") } else { Capability::unsupported("This Mac has no battery.") };
        Capabilities {
            platform: "macos".into(),
            architecture: std::env::consts::ARCH.into(),
            os_version: format!("macOS {}", sysctl(c"kern.osproductversion")),
            capabilities: CapabilitySet {
                prevent_idle_sleep: Capability::supported(""),
                keep_display_awake: Capability::supported(""),
                closed_lid: lid,
                battery_monitoring: battery,
                thermal_monitoring: Capability::supported(""),
            },
        }
    }
}

fn thermal() -> Thermal {
    use objc2_foundation::{NSProcessInfo, NSProcessInfoThermalState as State};
    match NSProcessInfo::processInfo().thermalState() {
        State::Nominal => Thermal::Normal,
        State::Fair => Thermal::Elevated,
        State::Serious => Thermal::Serious,
        State::Critical => Thermal::Critical,
        _ => Thermal::Unknown,
    }
}
