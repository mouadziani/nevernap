use super::*;
use std::sync::{Arc, Mutex};

struct World {
    elapsed: u64,
    asleep: u64,
    power: Power,
    processes: std::collections::HashMap<u32, u64>,
    logged_in: bool,
    lid_closed: Option<bool>,
    idle: bool,
    display: bool,
    lid_setting: u32,
    lid_supported: bool,
    lid_context_valid: bool,
    fail_idle: bool,
    fail_lid: bool,
    fail_restore: bool,
}

#[derive(Clone)]
struct Fake(Arc<Mutex<World>>);

impl Platform for Fake {
    fn set_idle_hold(&mut self, on: bool) -> Result<(), Error> {
        let mut w = self.0.lock().unwrap();
        if on && w.fail_idle {
            return Err(Error::internal("denied"));
        }
        w.idle = on;
        Ok(())
    }
    fn set_display_hold(&mut self, on: bool) -> Result<(), Error> {
        self.0.lock().unwrap().display = on;
        Ok(())
    }
    fn lid_snapshot(&self) -> Result<Option<(String, String)>, Error> {
        Ok(Some((self.0.lock().unwrap().lid_setting.to_string(), "0".into())))
    }
    fn lid_apply(&mut self) -> Result<(), Error> {
        let mut w = self.0.lock().unwrap();
        w.lid_setting = 0;
        w.lid_context_valid = true;
        if w.fail_lid { Err(Error::internal("half applied")) } else { Ok(()) }
    }
    fn lid_refresh(&mut self) -> Result<bool, Error> {
        Ok(self.0.lock().unwrap().lid_context_valid)
    }
    fn lid_restore(&mut self, original: Option<&str>) -> Result<(), Error> {
        let mut w = self.0.lock().unwrap();
        if w.fail_restore {
            return Err(Error::internal("denied"));
        }
        if let Some(original) = original
            && w.lid_setting == 0
        {
            w.lid_setting = original.parse().unwrap();
        }
        Ok(())
    }
    fn lid_closed(&self) -> Option<bool> {
        self.0.lock().unwrap().lid_closed
    }
    fn idle_hold_effective(&self) -> Result<bool, Error> {
        Ok(self.0.lock().unwrap().idle)
    }
    fn power(&self) -> Power {
        self.0.lock().unwrap().power
    }
    fn process_start(&self, pid: u32) -> Option<u64> {
        self.0.lock().unwrap().processes.get(&pid).copied()
    }
    fn logged_in(&self) -> bool {
        self.0.lock().unwrap().logged_in
    }
    fn clocks(&self) -> Clocks {
        let w = self.0.lock().unwrap();
        Clocks { elapsed: Duration::from_secs(w.elapsed), asleep: Duration::from_secs(w.asleep) }
    }
    fn boot_id(&self) -> String {
        "boot-1".into()
    }
    fn capabilities(&self) -> Capabilities {
        let lid = if self.0.lock().unwrap().lid_supported { Capability::supported("") } else { Capability::unsupported("No lid.") };
        let yes = || Capability::supported("");
        Capabilities {
            platform: "test".into(),
            architecture: "test".into(),
            os_version: "1".into(),
            capabilities: CapabilitySet {
                prevent_idle_sleep: yes(),
                keep_display_awake: yes(),
                closed_lid: lid,
                battery_monitoring: yes(),
                thermal_monitoring: yes(),
            },
        }
    }
}

struct Fixture {
    world: Arc<Mutex<World>>,
    engine: Engine<Fake>,
    path: std::path::PathBuf,
}

const USER: Client = Client { source: Source::Cli, owner: None };

fn agent(owner: &str) -> Client {
    Client { source: Source::Agent, owner: Some(owner.into()) }
}

fn fixture() -> Fixture {
    let world = Arc::new(Mutex::new(World {
        elapsed: 1000,
        asleep: 0,
        power: Power { source: PowerSource::Ac, battery_present: true, percentage: Some(87), charging: Some(true), thermal: Thermal::Normal },
        processes: [(42, 7), (99, 1)].into(),
        logged_in: true,
        lid_closed: Some(false),
        idle: false,
        display: false,
        lid_setting: 1,
        lid_supported: true,
        lid_context_valid: true,
        fail_idle: false,
        fail_lid: false,
        fail_restore: false,
    }));
    let path = std::env::temp_dir().join(format!("ns-{}", uuid::Uuid::new_v4())).join("engine.db");
    let engine = Engine::new(Fake(world.clone()), Store::open(&path).unwrap()).unwrap();
    Fixture { world, engine, path }
}

fn timed(seconds: u64) -> StartOptions {
    StartOptions { duration_seconds: Some(seconds), ..Default::default() }
}

impl Fixture {
    fn start(&mut self, options: StartOptions) -> Result<SessionView, Error> {
        self.start_as(&USER, options)
    }
    fn start_as(&mut self, client: &Client, options: StartOptions) -> Result<SessionView, Error> {
        match self.engine.handle(client, Command::Start(options))? {
            Reply::Session(Some(view)) => Ok(*view),
            other => panic!("{other:?}"),
        }
    }
    fn status(&mut self, id: &str) -> SessionView {
        match self.engine.handle(&USER, Command::Status { id: Some(id.into()) }).unwrap() {
            Reply::Session(Some(view)) => *view,
            other => panic!("{other:?}"),
        }
    }
    fn stop(&mut self, client: &Client, id: &str) -> Result<Reply, Error> {
        self.engine.handle(client, Command::Stop { id: Some(id.into()), all: false })
    }
    fn configure(&mut self, values: serde_json::Value) -> Result<Reply, Error> {
        self.engine.handle(&USER, Command::Configure { values: values.as_object().unwrap().clone() })
    }
    fn change(&mut self, change: impl FnOnce(&mut World)) {
        change(&mut self.world.lock().unwrap());
        self.engine.tick();
    }
    fn ended_because(&mut self, id: &str) -> Option<EndReason> {
        self.status(id).session.end_reason
    }
    fn events(&mut self) -> Vec<EventKind> {
        self.engine.take_events().iter().map(|e| e.kind).collect()
    }
}

fn code<T: std::fmt::Debug>(result: Result<T, Error>) -> ErrorCode {
    result.unwrap_err().code
}

#[test]
fn timed_session_holds_until_its_deadline() {
    let mut f = fixture();
    let session = f.start(timed(3600)).unwrap();
    assert_eq!(session.session.status, SessionStatus::Active);
    assert_eq!(session.remaining_seconds, Some(3600));
    assert!(session.idle_protection && f.world.lock().unwrap().idle);
    f.change(|w| w.elapsed += 3599);
    assert_eq!(f.engine.next_tick(), Some(Duration::from_secs(1)));
    assert!(f.engine.is_active());
    f.change(|w| w.elapsed += 1);
    assert_eq!(f.ended_because(&session.session.id), Some(EndReason::Expired));
    assert_eq!(f.status(&session.session.id).session.status, SessionStatus::Completed);
    assert!(!f.world.lock().unwrap().idle);
    assert_eq!(f.engine.next_tick(), None, "an idle daemon must not wake up");
}

#[test]
fn deadline_is_reconciled_after_the_computer_slept() {
    let mut f = fixture();
    let session = f.start(timed(3600)).unwrap();
    f.change(|w| (w.elapsed, w.asleep) = (w.elapsed + 7200, 7200));
    assert_eq!(f.ended_because(&session.session.id), Some(EndReason::Expired));
}

#[test]
fn failed_acquisition_is_never_reported_as_active() {
    let mut f = fixture();
    f.world.lock().unwrap().fail_idle = true;
    assert_eq!(code(f.start(timed(60))), ErrorCode::Internal);
    assert!(!f.engine.is_active());
    assert!(f.events().is_empty());
}

#[test]
fn half_applied_lid_change_is_rolled_back() {
    let mut f = fixture();
    f.world.lock().unwrap().fail_lid = true;
    f.start(StartOptions { require_closed_lid: Some(true), ..timed(60) }).unwrap_err();
    let w = f.world.lock().unwrap();
    assert_eq!((w.lid_setting, w.idle), (1, false));
}

#[test]
fn concurrent_sessions_release_only_what_nobody_needs() {
    let mut f = fixture();
    let backup = f.start(StartOptions { keep_display_awake: Some(true), require_closed_lid: Some(true), ..timed(7200) }).unwrap();
    let agent = f.start(timed(28800)).unwrap();
    let render = f.start(StartOptions { process_id: Some(42), ..Default::default() }).unwrap();
    f.stop(&USER, &backup.session.id).unwrap();
    {
        let w = f.world.lock().unwrap();
        assert!(w.idle && !w.display);
        assert_eq!(w.lid_setting, 1);
    }
    f.change(|w| {
        w.processes.remove(&42);
    });
    assert_eq!(f.ended_because(&render.session.id), Some(EndReason::ProcessExited));
    assert!(f.world.lock().unwrap().idle);
    f.stop(&USER, &agent.session.id).unwrap();
    assert!(!f.world.lock().unwrap().idle);
}

#[test]
fn invalid_requests_are_rejected() {
    let mut f = fixture();
    for options in
        [timed(0), timed(MAX_DURATION_SECONDS + 1), StartOptions { unlimited: true, ..timed(60) }, StartOptions { battery_threshold: Some(5), ..timed(60) }]
    {
        assert_eq!(code(f.start(options)), ErrorCode::InvalidArgument);
    }
    assert_eq!(code(f.start(StartOptions { process_id: Some(5), ..Default::default() })), ErrorCode::ProcessNotFound);
    assert_eq!(code(f.stop(&USER, "ns_nope")), ErrorCode::SessionNotFound);
}

#[test]
fn extension_moves_the_deadline_within_limits() {
    let mut f = fixture();
    let id = f.start(timed(3600)).unwrap().session.id;
    f.engine.handle(&USER, Command::Extend { id: None, seconds: 1800 }).unwrap();
    assert_eq!(f.status(&id).remaining_seconds, Some(5400));
    assert_eq!(code(f.engine.handle(&USER, Command::Extend { id: Some(id), seconds: MAX_DURATION_SECONDS })), ErrorCode::InvalidArgument);
    let unlimited = f.start(StartOptions { unlimited: true, ..Default::default() }).unwrap().session.id;
    assert_eq!(code(f.engine.handle(&USER, Command::Extend { id: Some(unlimited), seconds: 60 })), ErrorCode::InvalidArgument);
    assert_eq!(code(f.engine.handle(&USER, Command::Extend { id: None, seconds: 60 })), ErrorCode::SessionConflict);
}

#[test]
fn losing_the_charger_ends_only_ac_sessions() {
    let mut f = fixture();
    let ac = f.start(timed(3600)).unwrap().session.id;
    let battery = f.start(StartOptions { allow_battery: Some(true), battery_threshold: Some(30), ..timed(3600) }).unwrap().session.id;
    f.change(|w| w.power.source = PowerSource::Battery);
    assert_eq!(f.ended_because(&ac), Some(EndReason::PowerDisconnected));
    assert_eq!(f.ended_because(&battery), None);
    f.engine.take_events();
    f.change(|w| w.power.percentage = Some(35));
    f.change(|w| w.power.percentage = Some(34));
    assert_eq!(f.events().iter().filter(|e| **e == EventKind::BatteryWarning).count(), 1);
    f.change(|w| w.power.percentage = Some(30));
    assert_eq!(f.ended_because(&battery), Some(EndReason::BatteryThreshold));
    assert_eq!(code(f.start(timed(60))), ErrorCode::AcPowerRequired);
    assert_eq!(code(f.start(StartOptions { allow_battery: Some(true), battery_threshold: Some(30), ..timed(60) })), ErrorCode::BatteryTooLow);
}

#[test]
fn heat_ends_sessions_unless_the_user_opted_out() {
    let mut f = fixture();
    let id = f.start(timed(3600)).unwrap().session.id;
    f.change(|w| w.power.thermal = Thermal::Elevated);
    assert!(f.engine.is_active());
    f.change(|w| w.power.thermal = Thermal::Serious);
    assert_eq!(f.ended_because(&id), Some(EndReason::ThermalPressure));
    assert_eq!(code(f.start(timed(60))), ErrorCode::ThermalPressure);
    f.configure(serde_json::json!({"thermal_protection": false})).unwrap();
    f.start(timed(60)).unwrap();
}

#[test]
fn a_reused_pid_is_a_different_process() {
    let mut f = fixture();
    let id = f.start(StartOptions { process_id: Some(42), ..Default::default() }).unwrap().session.id;
    f.engine.tick();
    assert!(f.engine.is_active());
    f.change(|w| {
        w.processes.insert(42, 8);
    });
    assert_eq!(f.ended_because(&id), Some(EndReason::ProcessExited));
}

#[test]
fn finish_records_the_exit_code() {
    let mut f = fixture();
    let id = f.start(StartOptions { process_id: Some(99), ..Default::default() }).unwrap().session.id;
    f.engine.handle(&USER, Command::Attach { id: id.clone(), process_id: 42 }).unwrap();
    f.change(|w| {
        w.processes.remove(&99);
    });
    assert!(f.engine.is_active(), "the session now follows the command, not the launcher");
    f.engine.handle(&USER, Command::Finish { id: id.clone(), exit_code: Some(3) }).unwrap();
    assert_eq!(f.status(&id).session.exit_code, Some(3));
}

#[test]
fn only_unlimited_sessions_end_at_logout() {
    let mut f = fixture();
    let unlimited = f.start(StartOptions { unlimited: true, ..Default::default() }).unwrap().session.id;
    f.start(timed(3600)).unwrap();
    f.change(|w| w.logged_in = false);
    assert_eq!(f.ended_because(&unlimited), Some(EndReason::LoggedOut));
    assert!(f.engine.is_active());
}

#[test]
fn agents_control_only_their_own_sessions() {
    let mut f = fixture();
    let (a, b) = (agent("a"), agent("b"));
    let users = f.start(timed(3600)).unwrap().session.id;
    let mine = f.start_as(&a, StartOptions::default()).unwrap();
    assert_eq!(mine.remaining_seconds, Some(3600), "agents default to one hour");
    assert_eq!(code(f.stop(&b, &mine.session.id)), ErrorCode::NotOwner);
    assert_eq!(code(f.stop(&a, &users)), ErrorCode::NotOwner);
    assert!(matches!(f.engine.handle(&b, Command::List).unwrap(), Reply::Sessions(list) if list.is_empty()));
    let state = f.engine.handle(&a, Command::State).unwrap();
    assert!(!serde_json::to_string(&state).unwrap().contains(&users));
    f.engine.handle(&a, Command::Stop { id: None, all: true }).unwrap();
    assert!(f.engine.is_active(), "stop-all from an agent leaves the user's session alone");
    f.stop(&USER, &users).unwrap();
    assert_eq!(code(f.engine.handle(&b, Command::Status { id: Some(mine.session.id) })), ErrorCode::SessionNotFound);
}

#[test]
fn agents_stay_within_the_users_limits() {
    let mut f = fixture();
    let a = agent("a");
    assert_eq!(code(f.start_as(&a, timed(9 * 3600))), ErrorCode::AgentLimitExceeded);
    assert_eq!(code(f.start_as(&a, StartOptions { unlimited: true, ..Default::default() })), ErrorCode::AgentLimitExceeded);
    assert_eq!(code(f.start_as(&a, StartOptions { allow_battery: Some(true), ..Default::default() })), ErrorCode::PermissionDenied);
    assert_eq!(code(f.start_as(&a, StartOptions { require_closed_lid: Some(true), ..Default::default() })), ErrorCode::PermissionDenied);
    let id = f.start_as(&a, timed(7 * 3600)).unwrap().session.id;
    assert_eq!(code(f.engine.handle(&a, Command::Extend { id: Some(id), seconds: 2 * 3600 })), ErrorCode::AgentLimitExceeded);
    for command in [Command::Shutdown, Command::Reset, Command::Restore, Command::Subscribe, Command::Configure { values: Default::default() }] {
        assert_eq!(code(f.engine.handle(&a, command)), ErrorCode::PermissionDenied);
    }
    assert_eq!(code(f.engine.handle(&Client { source: Source::Agent, owner: None }, Command::List)), ErrorCode::InvalidArgument);
    let process = f.start_as(&a, StartOptions { process_id: Some(42), ..Default::default() }).unwrap();
    assert_eq!(process.remaining_seconds, Some(8 * 3600), "even process sessions of agents are bounded");
    f.configure(serde_json::json!({"agents_enabled": false})).unwrap();
    assert_eq!(code(f.start_as(&a, timed(60))), ErrorCode::AgentsDisabled);
}

#[test]
fn an_abandoned_agent_session_is_released() {
    let mut f = fixture();
    let id = f.start_as(&agent("a"), StartOptions { owner_process_id: Some(42), ..Default::default() }).unwrap().session.id;
    f.change(|w| {
        w.processes.remove(&42);
    });
    assert_eq!(f.ended_because(&id), Some(EndReason::OwnerExited));
}

#[test]
fn lid_change_is_restored_after_a_crash() {
    let mut f = fixture();
    f.start(StartOptions { require_closed_lid: Some(true), ..timed(3600) }).unwrap();
    assert_eq!(f.world.lock().unwrap().lid_setting, 0);
    let mut platform = Fake(f.world.clone());
    let store = Store::open(&f.path).unwrap();
    assert_eq!(recover(&store, &mut platform).unwrap(), 1);
    assert_eq!(recover(&store, &mut platform).unwrap(), 0, "recovery is idempotent");
    assert_eq!(f.world.lock().unwrap().lid_setting, 1);
}

#[test]
fn a_newer_user_choice_wins_over_restoring() {
    let mut f = fixture();
    let id = f.start(StartOptions { require_closed_lid: Some(true), ..timed(3600) }).unwrap().session.id;
    f.change(|w| w.lid_setting = 2);
    f.stop(&USER, &id).unwrap();
    assert_eq!(f.world.lock().unwrap().lid_setting, 2);
}

#[test]
fn a_failed_restore_is_visible_and_retried() {
    let mut f = fixture();
    let id = f.start(StartOptions { require_closed_lid: Some(true), ..timed(3600) }).unwrap().session.id;
    f.world.lock().unwrap().fail_restore = true;
    f.stop(&USER, &id).unwrap();
    assert_eq!(f.status(&id).session.status, SessionStatus::RecoveryRequired);
    assert!(f.events().contains(&EventKind::RecoveryFailed));
    assert_eq!(code(f.start(timed(60))), ErrorCode::RecoveryRequired);
    assert_eq!(code(f.engine.handle(&USER, Command::Restore)), ErrorCode::RecoveryRequired);
    f.world.lock().unwrap().fail_restore = false;
    f.engine.handle(&USER, Command::Restore).unwrap();
    assert_eq!(f.world.lock().unwrap().lid_setting, 1);
    f.start(timed(60)).unwrap();
}

#[test]
fn sessions_resume_only_after_a_crash() {
    let mut f = fixture();
    let id = f.start(StartOptions { require_closed_lid: Some(true), ..timed(3600) }).unwrap().session.id;
    f.world.lock().unwrap().elapsed += 600;
    let open = |f: &Fixture| Engine::new(Fake(f.world.clone()), Store::open(&f.path).unwrap()).unwrap();
    for restarts in 1..=3 {
        f.engine = open(&f);
        let resumed = f.status(&id);
        assert_eq!((resumed.remaining_seconds, resumed.closed_lid_protection, f.engine.restarts), (Some(3000), true, restarts));
    }
    f.engine = open(&f);
    assert!(!f.engine.is_active(), "a session that keeps crashing the service is given up");
    assert_eq!(f.world.lock().unwrap().lid_setting, 1);
    f.engine = open(&f);
    assert_eq!(f.engine.restarts, 0);
    f.start(timed(3600)).unwrap();
    f.engine.handle(&USER, Command::Shutdown).unwrap();
    f.engine = open(&f);
    assert!(!f.engine.is_active(), "a clean stop forgets sessions for good");
}

#[test]
fn reading_the_power_source_tells_everyone_about_a_change() {
    let mut f = fixture();
    f.start(StartOptions { allow_battery: Some(true), ..timed(3600) }).unwrap();
    f.events();
    f.world.lock().unwrap().power.source = PowerSource::Battery;
    f.engine.handle(&USER, Command::Power).unwrap();
    assert_eq!(f.events(), [EventKind::Changed]);
    f.engine.tick();
    assert_eq!(f.events(), []);
}

#[test]
fn a_finished_command_waits_for_its_launcher_to_report() {
    let mut f = fixture();
    f.world.lock().unwrap().processes.extend([(50, 1), (51, 1)]);
    let id = f.start(StartOptions { process_id: Some(50), ..Default::default() }).unwrap().session.id;
    f.engine.handle(&USER, Command::Attach { id: id.clone(), process_id: 51 }).unwrap();
    f.world.lock().unwrap().processes.remove(&51);
    f.engine.tick();
    assert!(f.engine.is_active());
    f.engine.handle(&USER, Command::Finish { id: id.clone(), exit_code: Some(3) }).unwrap();
    assert_eq!(f.status(&id).session.exit_code, Some(3));
}

#[test]
fn the_first_of_several_endless_sessions_is_the_main_one() {
    let mut f = fixture();
    let endless = || StartOptions { unlimited: true, ..Default::default() };
    let first = f.start(endless()).unwrap().session.id;
    f.start(endless()).unwrap();
    let Reply::Session(Some(main)) = f.engine.handle(&USER, Command::Status { id: None }).unwrap() else { panic!() };
    assert_eq!(main.session.id, first);
}

#[test]
fn lid_support_is_verified_by_observation() {
    let mut f = fixture();
    f.start(StartOptions { require_closed_lid: Some(true), ..timed(36000) }).unwrap();
    let verified = |f: &Fixture| f.engine.capabilities.capabilities.closed_lid.verified;
    f.change(|w| w.lid_closed = Some(true));
    f.change(|w| w.elapsed += 59);
    assert!(!verified(&f));
    f.change(|w| w.elapsed += 1);
    assert!(verified(&f));
    assert!(f.events().contains(&EventKind::LidVerified));
    f.change(|w| (w.elapsed, w.asleep, w.lid_closed) = (w.elapsed + 500, 490, Some(false)));
    assert!(!verified(&f));
    assert!(f.events().contains(&EventKind::LidFailed));
}

#[test]
fn unsupported_lid_is_refused_when_required_and_ignored_as_a_preference() {
    let mut f = fixture();
    f.world.lock().unwrap().lid_supported = false;
    f.engine = Engine::new(Fake(f.world.clone()), Store::open(&f.path).unwrap()).unwrap();
    assert_eq!(code(f.start(StartOptions { require_closed_lid: Some(true), ..timed(60) })), ErrorCode::UnsupportedCapability);
    f.configure(serde_json::json!({"closed_lid": true})).unwrap();
    assert!(!f.start(timed(60)).unwrap().closed_lid_protection);
}

#[test]
fn a_changed_power_scheme_moves_the_lid_change() {
    let mut f = fixture();
    let id = f.start(StartOptions { require_closed_lid: Some(true), ..timed(3600) }).unwrap().session.id;
    f.change(|w| (w.lid_setting, w.lid_context_valid) = (3, false));
    assert_eq!(f.world.lock().unwrap().lid_setting, 0);
    f.stop(&USER, &id).unwrap();
    assert_eq!(f.world.lock().unwrap().lid_setting, 3);
}

#[test]
fn ending_soon_is_announced_once() {
    let mut f = fixture();
    f.start(timed(3600)).unwrap();
    f.change(|w| w.elapsed += 3400);
    f.change(|w| w.elapsed += 2);
    assert_eq!(f.events().iter().filter(|e| **e == EventKind::SessionEndingSoon).count(), 1);
}

#[test]
fn settings_reject_unknown_keys_and_bad_values() {
    let mut f = fixture();
    assert!(f.configure(serde_json::json!({"nope": 1})).is_err());
    assert!(f.configure(serde_json::json!({"battery_threshold": 5})).is_err());
    f.configure(serde_json::json!({"battery_threshold": 40})).unwrap();
    assert_eq!(Store::open(&f.path).unwrap().settings().unwrap().battery_threshold, 40);
}

#[test]
fn shutdown_ends_everything() {
    let mut f = fixture();
    f.start(StartOptions { require_closed_lid: Some(true), ..timed(3600) }).unwrap();
    f.engine.handle(&USER, Command::Shutdown).unwrap();
    let w = f.world.lock().unwrap();
    assert_eq!((w.idle, w.lid_setting), (false, 1));
}
