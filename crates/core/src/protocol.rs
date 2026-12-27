//! Types shared by the daemon and every client. The wire format is one JSON object per line.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u32 = 1;
pub const MAX_DURATION_SECONDS: u64 = 168 * 3600;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Desktop,
    Cli,
    Agent,
}

/// Who is asking. Agents carry an owner token and only ever see and control their own sessions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Client {
    pub source: Source,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionType {
    Timed,
    Unlimited,
    Process,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    Pending,
    Acquiring,
    Active,
    Releasing,
    Completed,
    Cancelled,
    Failed,
    RecoveryRequired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndReason {
    Expired,
    StoppedByUser,
    ProcessExited,
    OwnerExited,
    PowerDisconnected,
    BatteryThreshold,
    ThermalPressure,
    LoggedOut,
    ProtectionLost,
    DaemonStopped,
}

/// A process is identified by PID *and* start time, so a reused PID is never mistaken for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessRef {
    pub pid: u32,
    pub started: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub name: String,
    pub source: Source,
    pub session_type: SessionType,
    pub status: SessionStatus,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub duration_seconds: Option<u64>,
    pub process_id: Option<u32>,
    pub allow_battery: bool,
    pub battery_threshold: u8,
    pub require_closed_lid: bool,
    pub keep_display_awake: bool,
    pub ended_at: Option<DateTime<Utc>>,
    pub end_reason: Option<EndReason>,
    pub exit_code: Option<i32>,
}

/// A session together with the live facts a client needs to describe it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionView {
    #[serde(flatten)]
    pub session: Session,
    pub remaining_seconds: Option<u64>,
    pub power_source: PowerSource,
    pub battery_percentage: Option<u8>,
    pub idle_protection: bool,
    pub closed_lid_protection: bool,
    pub watchdog: Watchdog,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PowerSource {
    Ac,
    Battery,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Thermal {
    Normal,
    Elevated,
    Serious,
    Critical,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Power {
    pub source: PowerSource,
    pub battery_present: bool,
    pub percentage: Option<u8>,
    pub charging: Option<bool>,
    pub thermal: Thermal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Watchdog {
    /// No session is active, so there is nothing to guard.
    Idle,
    Healthy,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capability {
    pub supported: bool,
    /// True only after the real behaviour was observed on this computer, never because an API call succeeded.
    pub verified: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl Capability {
    pub fn supported(reason: &str) -> Self {
        Self { supported: true, verified: false, reason: (!reason.is_empty()).then(|| reason.into()) }
    }
    pub fn unsupported(reason: &str) -> Self {
        Self { supported: false, verified: false, reason: Some(reason.into()) }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilitySet {
    pub prevent_idle_sleep: Capability,
    pub keep_display_awake: Capability,
    pub closed_lid: Capability,
    pub battery_monitoring: Capability,
    pub thermal_monitoring: Capability,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capabilities {
    pub platform: String,
    pub architecture: String,
    pub os_version: String,
    pub capabilities: CapabilitySet,
}

macro_rules! settings {
    ($($(#[$meta:meta])* $name:ident: $ty:ty = $default:expr,)*) => {
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(default, deny_unknown_fields)]
        pub struct Settings { $($(#[$meta])* pub $name: $ty,)* }
        impl Default for Settings {
            fn default() -> Self { Self { $($name: $default,)* } }
        }
    };
}

settings! {
    /// 0 means unlimited.
    default_duration_seconds: u64 = 3600,
    allow_battery: bool = false,
    battery_threshold: u8 = 20,
    closed_lid: bool = false,
    keep_display_awake: bool = false,
    thermal_protection: bool = true,
    notify_started: bool = false,
    notify_ending_soon: bool = true,
    notify_ended: bool = true,
    notify_battery: bool = true,
    notify_power_disconnected: bool = true,
    agents_enabled: bool = true,
    agent_default_seconds: u64 = 3600,
    agent_max_seconds: u64 = 8 * 3600,
    theme: String = "system".into(),
    show_tray_icon: bool = true,
    start_minimized: bool = true,
    check_updates: bool = false,
    onboarded: bool = false,
}

impl Settings {
    pub fn validate(&self) -> Result<(), Error> {
        check_duration_or_unlimited(self.default_duration_seconds)?;
        check_threshold(self.battery_threshold)?;
        check_duration(self.agent_max_seconds)?;
        check_duration(self.agent_default_seconds)?;
        if self.agent_default_seconds > self.agent_max_seconds {
            return Err(Error::invalid("The default agent duration cannot exceed the maximum agent duration."));
        }
        if !["system", "light", "dark"].contains(&self.theme.as_str()) {
            return Err(Error::invalid("Theme must be system, light or dark."));
        }
        Ok(())
    }
}

fn check_duration_or_unlimited(seconds: u64) -> Result<(), Error> {
    if seconds == 0 { Ok(()) } else { check_duration(seconds) }
}

pub fn check_duration(seconds: u64) -> Result<(), Error> {
    if (1..=MAX_DURATION_SECONDS).contains(&seconds) { Ok(()) } else { Err(Error::invalid("Duration must be between 1 second and 168 hours.")) }
}

pub fn check_threshold(percent: u8) -> Result<(), Error> {
    if (10..=90).contains(&percent) { Ok(()) } else { Err(Error::invalid("Battery cutoff must be between 10 and 90 percent.")) }
}

/// Unset options fall back to the user's settings.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StartOptions {
    pub name: Option<String>,
    pub duration_seconds: Option<u64>,
    pub unlimited: bool,
    /// Keep awake until this process exits.
    pub process_id: Option<u32>,
    /// Release the session if this process disappears, for example an agent's MCP server.
    pub owner_process_id: Option<u32>,
    pub allow_battery: Option<bool>,
    pub battery_threshold: Option<u8>,
    pub require_closed_lid: Option<bool>,
    pub keep_display_awake: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Command {
    Ping,
    Start(StartOptions),
    Stop {
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        all: bool,
    },
    Status {
        #[serde(default)]
        id: Option<String>,
    },
    List,
    Extend {
        #[serde(default)]
        id: Option<String>,
        seconds: u64,
    },
    /// Moves a process session from the launcher to the command it launched.
    Attach {
        id: String,
        process_id: u32,
    },
    /// Ends a process session and records how the command finished.
    Finish {
        id: String,
        exit_code: Option<i32>,
    },
    Power,
    Capabilities,
    State,
    Settings,
    Configure {
        values: serde_json::Map<String, serde_json::Value>,
    },
    Doctor,
    /// Restores every power setting NeverSnap still owns. Refused while sessions are active.
    Restore,
    /// Streams an [`Event`] per line after the first response.
    Subscribe,
    /// Ends all sessions, restores settings and exits.
    Shutdown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    pub version: u32,
    pub client: Client,
    #[serde(flatten)]
    pub command: Command,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reply {
    Pong {
        daemon_version: String,
        active_sessions: usize,
    },
    /// `null` when nothing is active.
    Session(Option<Box<SessionView>>),
    Sessions(Vec<SessionView>),
    Power(Power),
    Capabilities(Box<Capabilities>),
    State(Box<State>),
    Settings(Box<Settings>),
    Doctor(Vec<Check>),
    Restored {
        operations: usize,
    },
    Done {},
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct State {
    pub daemon_version: String,
    pub sessions: Vec<SessionView>,
    pub power: Power,
    pub capabilities: Capabilities,
    pub settings: Settings,
    pub watchdog: Watchdog,
    pub recovery_required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Check {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    SessionStarted,
    SessionEndingSoon,
    SessionEnded,
    BatteryWarning,
    LidVerified,
    LidFailed,
    RecoveryCompleted,
    RecoveryFailed,
    /// Sessions, settings or power changed.
    Changed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub kind: EventKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<SessionView>,
    /// The last session ended, so normal sleep is back.
    #[serde(default)]
    pub sleep_restored: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    Internal,
    InvalidArgument,
    UnsupportedCapability,
    AcPowerRequired,
    BatteryTooLow,
    ThermalPressure,
    AgentsDisabled,
    AgentLimitExceeded,
    PermissionDenied,
    SessionNotFound,
    SessionConflict,
    NotOwner,
    ProcessNotFound,
    DaemonUnavailable,
    RecoveryRequired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Error {
    pub code: ErrorCode,
    pub message: String,
    pub retryable: bool,
}

impl Error {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        use ErrorCode::*;
        let retryable = matches!(code, AcPowerRequired | BatteryTooLow | ThermalPressure | DaemonUnavailable);
        Self { code, message: message.into(), retryable }
    }
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::InvalidArgument, message)
    }
    pub fn internal(error: impl std::fmt::Display) -> Self {
        Self::new(ErrorCode::Internal, error.to_string())
    }
    pub fn exit_code(&self) -> u8 {
        use ErrorCode::*;
        match self.code {
            Internal => 1,
            InvalidArgument => 2,
            UnsupportedCapability => 3,
            AcPowerRequired | BatteryTooLow | ThermalPressure | AgentsDisabled | AgentLimitExceeded | PermissionDenied => 4,
            SessionNotFound | SessionConflict | NotOwner | ProcessNotFound => 5,
            DaemonUnavailable => 6,
            RecoveryRequired => 7,
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for Error {}

/// `{"version":1,"success":true,"session":{…}}` or `{"version":1,"success":false,"error":{…}}`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response {
    pub version: u32,
    pub success: bool,
    #[serde(flatten, default, skip_serializing_if = "Option::is_none")]
    pub reply: Option<Reply>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<Error>,
}

impl From<Result<Reply, Error>> for Response {
    fn from(result: Result<Reply, Error>) -> Self {
        let (reply, error) = match result {
            Ok(reply) => (Some(reply), None),
            Err(error) => (None, Some(error)),
        };
        Self { version: PROTOCOL_VERSION, success: error.is_none(), reply, error }
    }
}

/// Parses `90s`, `30m`, `8h`, `2d` and combinations such as `1h30m`.
pub fn parse_duration(text: &str) -> Result<u64, String> {
    let error = || format!("'{text}' is not a duration. Use a value such as 30m, 8h or 1h30m.");
    let (mut total, mut digits) = (0u64, String::new());
    for c in text.chars() {
        if c.is_ascii_digit() {
            digits.push(c);
            continue;
        }
        let unit = match c {
            's' => 1,
            'm' => 60,
            'h' => 3600,
            'd' => 86400,
            _ => return Err(error()),
        };
        let value: u64 = digits.parse().map_err(|_| error())?;
        total = value.checked_mul(unit).and_then(|v| total.checked_add(v)).ok_or_else(error)?;
        digits.clear();
    }
    if !digits.is_empty() {
        return Err(error());
    }
    check_duration(total).map_err(|e| e.message)?;
    Ok(total)
}

/// `7h 42m`, `42m 10s`, `9s`.
pub fn format_duration(seconds: u64) -> String {
    let parts = [(seconds / 86400, "d"), (seconds % 86400 / 3600, "h"), (seconds % 3600 / 60, "m"), (seconds % 60, "s")];
    let text: Vec<_> = parts.iter().filter(|(n, _)| *n > 0).take(2).map(|(n, unit)| format!("{n}{unit}")).collect();
    if text.is_empty() { "0s".into() } else { text.join(" ") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations() {
        assert_eq!(parse_duration("30m"), Ok(1800));
        assert_eq!(parse_duration("1h30m"), Ok(5400));
        assert_eq!(parse_duration("7d"), Ok(MAX_DURATION_SECONDS));
        for bad in ["", "0s", "8", "h", "-1h", "169h", "1.5h", "99999999999999999999h", "18446744073709551615d", "1h 2m"] {
            assert!(parse_duration(bad).is_err(), "{bad} should be rejected");
        }
        assert_eq!(format_duration(27738), "7h 42m");
        assert_eq!(format_duration(0), "0s");
    }

    #[test]
    fn response_shape_matches_the_documented_json() {
        let error: Response = Err(Error::new(ErrorCode::AcPowerRequired, "x")).into();
        assert_eq!(
            serde_json::to_string(&error).unwrap(),
            r#"{"version":1,"success":false,"error":{"code":"AC_POWER_REQUIRED","message":"x","retryable":true}}"#
        );
        let ok: Response = Ok(Reply::Restored { operations: 2 }).into();
        let json = serde_json::to_string(&ok).unwrap();
        assert_eq!(json, r#"{"version":1,"success":true,"restored":{"operations":2}}"#);
        assert!(serde_json::from_str::<Response>(&json).unwrap().reply.is_some());
        let json = serde_json::to_string(&Response::from(Ok(Reply::Done {}))).unwrap();
        assert!(serde_json::from_str::<Response>(&json).unwrap().reply.is_some());
    }

    #[test]
    fn settings_are_validated() {
        assert!(Settings::default().validate().is_ok());
        assert!(Settings { battery_threshold: 95, ..Default::default() }.validate().is_err());
        assert!(Settings { agent_default_seconds: 9 * 3600, ..Default::default() }.validate().is_err());
        assert!(Settings { theme: "pink".into(), ..Default::default() }.validate().is_err());
    }
}
