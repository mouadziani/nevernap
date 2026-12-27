//! The session engine. It runs on one thread and owns every power hold, so concurrent requests are
//! serialised and a hold is released only when the last session that needs it has ended.

use crate::protocol::*;
use crate::store::Store;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::time::Duration;

/// How often sessions are checked. There are no checks at all while no session is active.
pub const TICK: Duration = Duration::from_secs(2);
const ENDING_SOON: Duration = Duration::from_secs(300);
/// The lid must stay closed this long without the computer sleeping to count as verified.
const LID_PROOF: Duration = Duration::from_secs(60);
const LID_FACT: &str = "lid_verified_on";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clocks {
    /// Time since boot *including* sleep. Unaffected by changes to the wall clock.
    pub elapsed: Duration,
    /// The part of `elapsed` that the computer spent asleep.
    pub asleep: Duration,
}

/// Everything the engine needs from an operating system.
pub trait Platform: Send {
    fn set_idle_hold(&mut self, on: bool) -> Result<(), Error>;
    fn set_display_hold(&mut self, on: bool) -> Result<(), Error>;
    /// `(original, applied)` values to journal before the lid action changes, or `None` when the
    /// operating system undoes the change by itself once the daemon is gone.
    fn lid_snapshot(&self) -> Result<Option<(String, String)>, Error>;
    fn lid_apply(&mut self) -> Result<(), Error>;
    /// Re-asserts the lid hold. `false` means the change now targets the wrong place, such as an
    /// inactive power scheme, and must be restored and applied again.
    fn lid_refresh(&mut self) -> Result<bool, Error>;
    /// Undoes `lid_apply`, leaving values alone that someone else changed in the meantime. Idempotent.
    fn lid_restore(&mut self, original: Option<&str>) -> Result<(), Error>;
    /// `None` when unknown, or when an external display would keep the computer awake regardless.
    fn lid_closed(&self) -> Option<bool>;
    /// Asks the operating system whether it currently honours our idle hold.
    fn idle_hold_effective(&self) -> Result<bool, Error>;
    fn power(&self) -> Power;
    fn process_start(&self, pid: u32) -> Option<u64>;
    fn logged_in(&self) -> bool;
    fn clocks(&self) -> Clocks;
    fn boot_id(&self) -> String;
    fn capabilities(&self) -> Capabilities;
}

#[derive(Serialize, Deserialize)]
struct Active {
    session: Session,
    owner: Option<String>,
    /// On the [`Clocks::elapsed`] clock.
    deadline: Option<Duration>,
    process: Option<ProcessRef>,
    owner_process: Option<ProcessRef>,
    warned: bool,
    battery_warned: bool,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
struct Holds {
    idle: bool,
    display: bool,
    lid: bool,
}

pub struct Engine<P: Platform> {
    platform: P,
    store: Store,
    settings: Settings,
    capabilities: Capabilities,
    boot_id: String,
    power: Power,
    active: Vec<Active>,
    ended: VecDeque<(Option<String>, SessionView)>,
    holds: Holds,
    was_logged_in: bool,
    /// Clock reading from when the lid was first seen closed under a lid hold.
    lid_closed_since: Option<Clocks>,
    recovery_required: bool,
    pub watchdog: Watchdog,
    events: Vec<Event>,
}

/// Undoes every journaled power change. Used by the daemon, the watchdog and `neversnap recover`.
pub fn recover(store: &Store, platform: &mut impl Platform) -> Result<usize, Error> {
    let mut failure = None;
    let operations = store.pending_operations()?;
    for operation in &operations {
        let result = platform.lid_restore(Some(&operation.original));
        store.finish_operation(&operation.id, result.is_ok())?;
        failure = failure.or(result.err());
    }
    match failure {
        Some(e) => Err(Error::new(ErrorCode::RecoveryRequired, format!("Could not restore the lid setting: {e}"))),
        None => Ok(operations.len()),
    }
}

impl<P: Platform> Engine<P> {
    /// `resume` continues the previous daemon's sessions. Only the watchdog asks for it, right after
    /// a crash; an ordinary start never brings old sessions back.
    pub fn new(platform: P, store: Store, resume: bool) -> Result<Self, Error> {
        let mut engine = Self {
            settings: store.settings()?,
            capabilities: platform.capabilities(),
            boot_id: platform.boot_id(),
            power: platform.power(),
            was_logged_in: platform.logged_in(),
            platform,
            store,
            active: vec![],
            ended: VecDeque::new(),
            holds: Holds::default(),
            lid_closed_since: None,
            recovery_required: false,
            watchdog: Watchdog::Idle,
            events: vec![],
        };
        engine.capabilities.capabilities.closed_lid.verified = engine.lid_verified();
        match recover(&engine.store, &mut engine.platform) {
            Ok(0) => {}
            Ok(_) => engine.emit(EventKind::RecoveryCompleted, None),
            Err(_) => {
                engine.recovery_required = true;
                engine.emit(EventKind::RecoveryFailed, None);
            }
        }
        if resume && !engine.boot_id.is_empty() {
            engine.active = engine.store.sessions(&engine.boot_id)?.iter().filter_map(|data| serde_json::from_str(data).ok()).collect();
            if engine.apply_holds().is_err() {
                engine.end_where(|_| Some(EndReason::ProtectionLost));
            }
            engine.tick();
        }
        engine.save()?;
        Ok(engine)
    }

    fn lid_verified(&self) -> bool {
        self.store.fact(LID_FACT).ok().flatten().is_some_and(|v| v == self.capabilities.os_version)
    }

    pub fn is_active(&self) -> bool {
        !self.active.is_empty()
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// Time until the next [`Engine::tick`], or `None` when nothing needs checking.
    pub fn next_tick(&self) -> Option<Duration> {
        let now = self.platform.clocks().elapsed;
        self.active.iter().map(|a| a.deadline.map_or(TICK, |d| d.saturating_sub(now).min(TICK))).min()
    }

    pub fn handle(&mut self, client: &Client, command: Command) -> Result<Reply, Error> {
        if client.source == Source::Agent {
            if client.owner.as_deref().unwrap_or_default().is_empty() {
                return Err(Error::invalid("Agent requests must identify their owner."));
            }
            if matches!(command, Command::Configure { .. } | Command::Restore | Command::Shutdown | Command::Subscribe) {
                return Err(Error::new(ErrorCode::PermissionDenied, "Agents cannot change global settings."));
            }
        }
        match command {
            Command::Ping => Ok(Reply::Pong { daemon_version: crate::VERSION.into(), active_sessions: self.active.len() }),
            Command::Start(options) => self.start(client, options).map(|v| Reply::Session(Some(Box::new(v)))),
            Command::Stop { id, all } => self.stop(client, id, all),
            Command::Status { id: Some(id) } => match self.find(client, &id) {
                Ok(index) => Ok(Reply::Session(Some(Box::new(self.view(&self.active[index]))))),
                Err(error) => {
                    let ended = self.ended.iter().find(|(owner, v)| v.session.id == id && (client.source != Source::Agent || *owner == client.owner));
                    ended.map(|(_, v)| Reply::Session(Some(Box::new(v.clone())))).ok_or(error)
                }
            },
            // Without an id, describe the session that lasts longest: it decides when sleep returns.
            Command::Status { id: None } => {
                let longest = self.visible(client).max_by_key(|a| a.deadline.unwrap_or(Duration::MAX));
                Ok(Reply::Session(longest.map(|a| Box::new(self.view(a)))))
            }
            Command::List => Ok(Reply::Sessions(self.visible(client).map(|a| self.view(a)).collect())),
            Command::Extend { id, seconds } => self.extend(client, id, seconds),
            Command::Attach { id, process_id } => {
                let index = self.find(client, &id)?;
                let process = self.process(process_id)?;
                self.active[index].process = Some(process);
                self.active[index].session.process_id = Some(process_id);
                self.save()?;
                Ok(Reply::Session(Some(Box::new(self.view(&self.active[index])))))
            }
            Command::Finish { id, exit_code } => {
                let index = self.find(client, &id)?;
                self.active[index].session.exit_code = exit_code;
                let view = self.end(index, EndReason::ProcessExited);
                self.settle();
                Ok(Reply::Session(Some(Box::new(view))))
            }
            Command::Power => {
                self.power = self.platform.power();
                Ok(Reply::Power(self.power))
            }
            Command::Capabilities => Ok(Reply::Capabilities(Box::new(self.capabilities.clone()))),
            Command::State => {
                self.power = self.platform.power();
                Ok(Reply::State(Box::new(State {
                    daemon_version: crate::VERSION.into(),
                    sessions: self.visible(client).map(|a| self.view(a)).collect(),
                    power: self.power,
                    capabilities: self.capabilities.clone(),
                    settings: self.settings.clone(),
                    watchdog: self.watchdog,
                    recovery_required: self.recovery_required,
                })))
            }
            Command::Settings => Ok(Reply::Settings(Box::new(self.settings.clone()))),
            Command::Configure { values } => {
                let mut merged = serde_json::to_value(&self.settings).map_err(Error::internal)?;
                for (key, value) in values {
                    merged[key] = value;
                }
                let settings: Settings = serde_json::from_value(merged).map_err(|e| Error::invalid(e.to_string()))?;
                settings.validate()?;
                self.store.save_settings(&settings)?;
                self.settings = settings;
                self.emit(EventKind::Changed, None);
                Ok(Reply::Settings(Box::new(self.settings.clone())))
            }
            Command::Doctor => self.doctor().map(Reply::Doctor),
            Command::Restore => {
                if self.is_active() {
                    return Err(Error::new(ErrorCode::SessionConflict, "Stop all sessions before restoring power settings."));
                }
                let operations = recover(&self.store, &mut self.platform)?;
                self.recovery_required = false;
                self.emit(EventKind::Changed, None);
                Ok(Reply::Restored { operations })
            }
            Command::Subscribe => Ok(Reply::Done {}),
            Command::Shutdown => {
                self.end_where(|_| Some(EndReason::DaemonStopped));
                if self.recovery_required {
                    return Err(Error::new(ErrorCode::RecoveryRequired, "Power settings could not be restored. Run `neversnap doctor`."));
                }
                Ok(Reply::Done {})
            }
        }
    }

    fn visible<'a>(&'a self, client: &'a Client) -> impl Iterator<Item = &'a Active> {
        self.active.iter().filter(move |a| client.source != Source::Agent || a.owner == client.owner)
    }

    /// Finds a session the client may control. The user controls everything, an agent only its own.
    fn find(&self, client: &Client, id: &str) -> Result<usize, Error> {
        let index = self.active.iter().position(|a| a.session.id == id);
        let index = index.ok_or_else(|| Error::new(ErrorCode::SessionNotFound, format!("There is no active session with id {id}.")))?;
        if client.source == Source::Agent && self.active[index].owner != client.owner {
            return Err(Error::new(ErrorCode::NotOwner, "This session belongs to someone else."));
        }
        Ok(index)
    }

    /// Resolves an optional id to the only session the client can see.
    fn find_one(&self, client: &Client, id: Option<String>) -> Result<usize, Error> {
        if let Some(id) = id {
            return self.find(client, &id);
        }
        let ids: Vec<_> = self.visible(client).map(|a| a.session.id.clone()).collect();
        match ids.as_slice() {
            [] => Err(Error::new(ErrorCode::SessionNotFound, "No session is active.")),
            [id] => self.find(client, id),
            _ => Err(Error::new(ErrorCode::SessionConflict, "Several sessions are active. Choose one with --id.")),
        }
    }

    fn process(&self, pid: u32) -> Result<ProcessRef, Error> {
        let started = self.platform.process_start(pid);
        started.map(|started| ProcessRef { pid, started }).ok_or_else(|| Error::new(ErrorCode::ProcessNotFound, format!("Process {pid} is not running.")))
    }

    fn start(&mut self, client: &Client, options: StartOptions) -> Result<SessionView, Error> {
        let agent = client.source == Source::Agent;
        let settings = &self.settings;
        if agent && !settings.agents_enabled {
            return Err(Error::new(ErrorCode::AgentsDisabled, "Agent sessions are turned off in NeverSnap settings."));
        }
        if options.unlimited && options.duration_seconds.is_some() {
            return Err(Error::invalid("Choose either a duration or unlimited, not both."));
        }
        let mut duration = options.duration_seconds;
        if agent {
            if options.unlimited {
                return Err(Error::new(ErrorCode::AgentLimitExceeded, "Agent sessions must have a duration."));
            }
            // A process may legitimately outlast the default, so it gets the full allowance.
            let default = if options.process_id.is_some() { settings.agent_max_seconds } else { settings.agent_default_seconds };
            duration = Some(duration.unwrap_or(default));
        } else if duration.is_none() && !options.unlimited && options.process_id.is_none() {
            duration = Some(settings.default_duration_seconds).filter(|s| *s > 0);
        }
        if let Some(seconds) = duration {
            check_duration(seconds)?;
            if agent && seconds > settings.agent_max_seconds {
                let limit = format_duration(settings.agent_max_seconds);
                return Err(Error::new(ErrorCode::AgentLimitExceeded, format!("Agent sessions are limited to {limit}.")));
            }
        }
        let allow_battery = options.allow_battery.unwrap_or(settings.allow_battery);
        let battery_threshold = options.battery_threshold.unwrap_or(settings.battery_threshold);
        check_threshold(battery_threshold)?;
        let lid = &self.capabilities.capabilities.closed_lid;
        // The saved preference is best effort; an explicit request must be honoured or refused.
        let require_closed_lid = options.require_closed_lid.unwrap_or(settings.closed_lid && lid.supported);
        if agent {
            let denied = |what: &str| Err(Error::new(ErrorCode::PermissionDenied, format!("Ask the user to turn on {what} in NeverSnap settings first.")));
            if allow_battery && !settings.allow_battery {
                return denied("battery operation");
            }
            if allow_battery && battery_threshold < settings.battery_threshold {
                return denied("a lower battery cutoff");
            }
            if require_closed_lid && !settings.closed_lid {
                return denied("closed-lid operation");
            }
        }
        let name = options.name.unwrap_or_default();
        let name: String = name.chars().filter(|c| !c.is_control()).take(80).collect();
        let name = name.trim();

        let capabilities = &self.capabilities.capabilities;
        if !capabilities.prevent_idle_sleep.supported {
            return Err(unsupported("Preventing sleep", &capabilities.prevent_idle_sleep));
        }
        if require_closed_lid && !lid.supported {
            return Err(unsupported("Closed-lid operation", lid));
        }
        if self.recovery_required {
            recover(&self.store, &mut self.platform)?;
            self.recovery_required = false;
        }
        self.power = self.platform.power();
        if self.power.source == PowerSource::Battery {
            if !allow_battery {
                return Err(Error::new(ErrorCode::AcPowerRequired, "Connect your charger or enable battery operation."));
            }
            if self.power.percentage.is_some_and(|p| p <= battery_threshold) {
                return Err(Error::new(ErrorCode::BatteryTooLow, format!("The battery is at or below the {battery_threshold}% cutoff.")));
            }
        }
        if self.settings.thermal_protection && self.overheating() {
            return Err(Error::new(ErrorCode::ThermalPressure, "Your computer is too hot. Let it cool down and try again."));
        }
        let process = options.process_id.map(|pid| self.process(pid)).transpose()?;
        let owner_process = options.owner_process_id.map(|pid| self.process(pid)).transpose()?;

        let session_type = match (process, duration) {
            (Some(_), _) => SessionType::Process,
            (None, Some(_)) => SessionType::Timed,
            (None, None) => SessionType::Unlimited,
        };
        let id = uuid::Uuid::new_v4().simple().to_string();
        let session = Session {
            id: format!("ns_{}", &id[..12]),
            name: if name.is_empty() { default_name(client.source, session_type).into() } else { name.into() },
            source: client.source,
            session_type,
            status: SessionStatus::Acquiring,
            created_at: Utc::now(),
            started_at: None,
            expires_at: None,
            duration_seconds: duration,
            process_id: options.process_id,
            allow_battery,
            battery_threshold,
            require_closed_lid,
            keep_display_awake: options.keep_display_awake.unwrap_or(self.settings.keep_display_awake),
            ended_at: None,
            end_reason: None,
            exit_code: None,
        };
        self.active.push(Active { session, owner: client.owner.clone(), deadline: None, process, owner_process, warned: false, battery_warned: false });
        if let Err(error) = self.apply_holds() {
            self.active.pop();
            self.settle();
            return Err(error);
        }
        let now = self.platform.clocks().elapsed;
        if let Some(added) = self.active.last_mut() {
            added.session.status = SessionStatus::Active;
            added.session.started_at = Some(Utc::now());
            added.deadline = duration.map(|s| now + Duration::from_secs(s));
        }
        if let Err(error) = self.save() {
            self.active.pop();
            self.settle();
            return Err(error);
        }
        let view = self.view(&self.active[self.active.len() - 1]);
        self.emit(EventKind::SessionStarted, Some(view.clone()));
        Ok(view)
    }

    fn stop(&mut self, client: &Client, id: Option<String>, all: bool) -> Result<Reply, Error> {
        if !all {
            let index = self.find_one(client, id)?;
            let view = self.end(index, EndReason::StoppedByUser);
            self.settle();
            return Ok(Reply::Session(Some(Box::new(view))));
        }
        let ids: Vec<_> = self.visible(client).map(|a| a.session.id.clone()).collect();
        let stopped = self.end_where(|a| ids.contains(&a.session.id).then_some(EndReason::StoppedByUser));
        Ok(Reply::Sessions(stopped))
    }

    fn extend(&mut self, client: &Client, id: Option<String>, seconds: u64) -> Result<Reply, Error> {
        check_duration(seconds)?;
        let index = self.find_one(client, id)?;
        let now = self.platform.clocks().elapsed;
        let agent_max = self.settings.agent_max_seconds;
        let active = &mut self.active[index];
        let (Some(deadline), Some(duration)) = (active.deadline, active.session.duration_seconds) else {
            return Err(Error::invalid("Only sessions with a time limit can be extended."));
        };
        let deadline = deadline + Duration::from_secs(seconds);
        if (deadline.saturating_sub(now)).as_secs() > MAX_DURATION_SECONDS {
            return Err(Error::invalid("A session cannot have more than 168 hours remaining."));
        }
        let total = duration + seconds;
        if active.session.source == Source::Agent && client.source == Source::Agent && total > agent_max {
            return Err(Error::new(ErrorCode::AgentLimitExceeded, format!("Agent sessions are limited to {}.", format_duration(agent_max))));
        }
        active.deadline = Some(deadline);
        active.session.duration_seconds = Some(total);
        active.warned = false;
        self.save()?;
        self.emit(EventKind::Changed, None);
        Ok(Reply::Session(Some(Box::new(self.view(&self.active[index])))))
    }

    fn overheating(&self) -> bool {
        matches!(self.power.thermal, Thermal::Serious | Thermal::Critical)
    }

    /// Ends sessions whose conditions no longer hold and re-asserts what the others need.
    pub fn tick(&mut self) {
        let clocks = self.platform.clocks();
        let previous = std::mem::replace(&mut self.power, self.platform.power());
        let power = self.power;
        let hot = self.settings.thermal_protection && self.overheating();
        let logged_out = self.was_logged_in && !self.platform.logged_in();
        let mut reasons = std::collections::HashMap::new();
        for active in &self.active {
            let gone = |p: Option<ProcessRef>| p.is_some_and(|p| self.platform.process_start(p.pid) != Some(p.started));
            let on_battery = power.source == PowerSource::Battery;
            let reason = if active.deadline.is_some_and(|d| clocks.elapsed >= d) {
                Some(EndReason::Expired)
            } else if gone(active.process) {
                Some(EndReason::ProcessExited)
            } else if gone(active.owner_process) {
                Some(EndReason::OwnerExited)
            } else if on_battery && !active.session.allow_battery {
                Some(EndReason::PowerDisconnected)
            } else if on_battery && power.percentage.is_some_and(|p| p <= active.session.battery_threshold) {
                Some(EndReason::BatteryThreshold)
            } else if hot {
                Some(EndReason::ThermalPressure)
            } else if logged_out && active.session.session_type == SessionType::Unlimited {
                Some(EndReason::LoggedOut)
            } else {
                None
            };
            if let Some(reason) = reason {
                reasons.insert(active.session.id.clone(), reason);
            }
        }
        self.end_where(|a| reasons.get(&a.session.id).copied());
        if self.holds.lid {
            match self.platform.lid_refresh() {
                Ok(true) => {}
                // The active power scheme changed: undo the old change, then apply it to the new scheme.
                Ok(false) => {
                    self.release_lid();
                    if self.apply_holds().is_err() {
                        self.end_where(|a| a.session.require_closed_lid.then_some(EndReason::ProtectionLost));
                    }
                }
                Err(_) => drop(self.end_where(|a| a.session.require_closed_lid.then_some(EndReason::ProtectionLost))),
            }
            self.observe_lid(clocks);
        }
        self.warn(clocks);
        if previous != power {
            self.emit(EventKind::Changed, None);
        }
    }

    fn warn(&mut self, clocks: Clocks) {
        let mut warnings = vec![];
        for (index, active) in self.active.iter_mut().enumerate() {
            let long = active.session.duration_seconds.is_some_and(|s| s > 2 * ENDING_SOON.as_secs());
            if !active.warned && long && active.deadline.is_some_and(|d| d.saturating_sub(clocks.elapsed) <= ENDING_SOON) {
                active.warned = true;
                warnings.push((index, EventKind::SessionEndingSoon));
            }
            let low = self.power.percentage.is_some_and(|p| p <= active.session.battery_threshold.saturating_add(5));
            let low = low && self.power.source == PowerSource::Battery;
            if low && !active.battery_warned {
                warnings.push((index, EventKind::BatteryWarning));
            }
            active.battery_warned = low;
        }
        for (index, kind) in warnings {
            let view = self.view(&self.active[index]);
            self.emit(kind, Some(view));
        }
    }

    /// Watches what really happens while the lid is closed, because a successful API call proves nothing.
    fn observe_lid(&mut self, now: Clocks) {
        if self.platform.lid_closed() != Some(true) {
            // It may have slept and been reopened between two ticks.
            if let Some(since) = self.lid_closed_since.take()
                && now.asleep.saturating_sub(since.asleep) > TICK
            {
                self.lid_result(false);
            }
            return;
        }
        let since = *self.lid_closed_since.get_or_insert(now);
        if now.asleep.saturating_sub(since.asleep) > TICK {
            self.lid_closed_since = Some(now);
            self.lid_result(false);
        } else if now.elapsed.saturating_sub(since.elapsed) >= LID_PROOF {
            self.lid_result(true);
        }
    }

    fn lid_result(&mut self, stayed_awake: bool) {
        let lid = &mut self.capabilities.capabilities.closed_lid;
        if stayed_awake && lid.verified {
            return;
        }
        lid.verified = stayed_awake;
        // Without a saved result the proof is simply collected again next time.
        let _ = self.store.set_fact(LID_FACT, if stayed_awake { &self.capabilities.os_version } else { "" });
        self.emit(if stayed_awake { EventKind::LidVerified } else { EventKind::LidFailed }, None);
    }

    /// Ends one session and keeps the result. The caller must [`Engine::settle`] afterwards.
    fn end(&mut self, index: usize, reason: EndReason) -> SessionView {
        let mut active = self.active.remove(index);
        active.session.status = match reason {
            EndReason::Expired | EndReason::ProcessExited => SessionStatus::Completed,
            EndReason::ProtectionLost => SessionStatus::Failed,
            _ => SessionStatus::Cancelled,
        };
        active.session.ended_at = Some(Utc::now());
        active.session.end_reason = Some(reason);
        if self.apply_holds().is_err() && self.recovery_required {
            active.session.status = SessionStatus::RecoveryRequired;
        }
        let view = self.view(&active);
        self.ended.push_front((active.owner, view.clone()));
        self.ended.truncate(20);
        self.emit(EventKind::SessionEnded, Some(view.clone()));
        view
    }

    fn end_where(&mut self, reason: impl Fn(&Active) -> Option<EndReason>) -> Vec<SessionView> {
        let mut ended = vec![];
        let mut index = 0;
        while index < self.active.len() {
            match reason(&self.active[index]) {
                Some(reason) => ended.push(self.end(index, reason)),
                None => index += 1,
            }
        }
        if !ended.is_empty() {
            self.settle();
        }
        ended
    }

    /// Brings holds and saved sessions in line after sessions were removed. Failures stay visible
    /// through `recovery_required`; a stale row is harmless because its deadline is still checked.
    fn settle(&mut self) {
        let _ = self.apply_holds();
        let _ = self.save();
    }

    fn save(&mut self) -> Result<(), Error> {
        let rows: Result<Vec<_>, _> = self.active.iter().map(|a| serde_json::to_string(a).map(|data| (a.session.id.as_str(), data))).collect();
        self.store.save_sessions(&self.boot_id, rows.map_err(Error::internal)?.into_iter())
    }

    fn apply_holds(&mut self) -> Result<(), Error> {
        let idle = !self.active.is_empty();
        let display = self.active.iter().any(|a| a.session.keep_display_awake);
        let lid = self.active.iter().any(|a| a.session.require_closed_lid);
        if idle != self.holds.idle {
            self.platform.set_idle_hold(idle)?;
            self.holds.idle = idle;
        }
        if display != self.holds.display {
            self.platform.set_display_hold(display)?;
            self.holds.display = display;
        }
        if lid && !self.holds.lid {
            if let Some((original, applied)) = self.platform.lid_snapshot()? {
                self.store.begin_operation(&self.capabilities.platform, &self.boot_id, &original, &applied)?;
            }
            // Marked first, so that a half-applied change is undone when this session is dropped.
            self.holds.lid = true;
            self.platform.lid_apply()?;
        } else if !lid && self.holds.lid {
            self.release_lid();
        }
        if self.recovery_required {
            Err(Error::new(ErrorCode::RecoveryRequired, "A power setting could not be restored. Run `neversnap doctor`."))
        } else {
            Ok(())
        }
    }

    fn release_lid(&mut self) {
        self.holds.lid = false;
        self.lid_closed_since = None;
        let result = self.platform.lid_restore(None).and_then(|()| recover(&self.store, &mut self.platform));
        if result.is_err() {
            self.recovery_required = true;
            self.emit(EventKind::RecoveryFailed, None);
        }
    }

    fn view(&self, active: &Active) -> SessionView {
        let running = active.session.ended_at.is_none();
        let remaining = active.deadline.filter(|_| running).map(|d| d.saturating_sub(self.platform.clocks().elapsed));
        let mut session = active.session.clone();
        // Derived from the monotonic deadline, so it stays right when the wall clock is changed.
        if let Some(remaining) = remaining {
            session.expires_at = Some(Utc::now() + remaining);
        }
        SessionView {
            remaining_seconds: remaining.map(|r| r.as_millis().div_ceil(1000) as u64),
            power_source: self.power.source,
            battery_percentage: self.power.percentage,
            idle_protection: running && self.holds.idle,
            closed_lid_protection: running && session.require_closed_lid && self.holds.lid,
            watchdog: self.watchdog,
            session,
        }
    }

    fn emit(&mut self, kind: EventKind, session: Option<SessionView>) {
        self.events.push(Event { kind, session, sleep_restored: self.active.is_empty() && !self.recovery_required });
    }

    fn doctor(&mut self) -> Result<Vec<Check>, Error> {
        let mut checks = vec![];
        let mut check = |name: &str, ok: bool, detail: String| checks.push(Check { name: name.into(), ok, detail });
        // With no session, take the hold briefly to test the real path end to end.
        let probe = !self.holds.idle;
        let effective = if probe { self.platform.set_idle_hold(true) } else { Ok(()) }.and_then(|()| self.platform.idle_hold_effective());
        if probe {
            self.platform.set_idle_hold(false)?;
        }
        match effective {
            Ok(true) => check("Sleep prevention", true, "The operating system confirms the hold.".into()),
            Ok(false) => check("Sleep prevention", false, "The operating system does not list the hold.".into()),
            Err(e) => check("Sleep prevention", false, e.message),
        }
        let lid = &self.capabilities.capabilities.closed_lid;
        let detail = match (lid.supported, lid.verified) {
            (true, true) => "Observed working on this computer.".into(),
            (true, false) => "Available, but not yet observed on this computer.".into(),
            _ => lid.reason.clone().unwrap_or_default(),
        };
        check("Closed lid", true, detail);
        let power = self.platform.power();
        let battery = power.percentage.map_or("no battery".into(), |p| format!("battery {p}%"));
        check("Power", true, format!("{}, {battery}, thermal state {}", label(&power.source), label(&power.thermal)));
        check("Watchdog", self.watchdog != Watchdog::Unavailable, label(&self.watchdog));
        let pending = self.store.pending_operations()?.len();
        let expected = usize::from(self.holds.lid);
        let detail = if pending <= expected {
            "Nothing to restore.".into()
        } else {
            format!("{pending} power changes still need restoring. Run `neversnap doctor --restore`.")
        };
        check("Recovery", pending <= expected && !self.recovery_required, detail);
        Ok(checks)
    }
}

fn unsupported(what: &str, capability: &Capability) -> Error {
    let reason = capability.reason.as_deref().unwrap_or("It is not available on this computer.");
    Error::new(ErrorCode::UnsupportedCapability, format!("{what} is not supported. {reason}"))
}

/// The JSON name of a unit variant, for human-readable output.
pub fn label(value: &impl Serialize) -> String {
    serde_json::to_value(value).ok().and_then(|v| v.as_str().map(|s| s.replace('_', " "))).unwrap_or_default()
}

fn default_name(source: Source, kind: SessionType) -> &'static str {
    match (source, kind) {
        (Source::Agent, _) => "Agent session",
        (_, SessionType::Timed) => "Timed session",
        (_, SessionType::Unlimited) => "Unlimited session",
        (_, SessionType::Process) => "Process session",
    }
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
