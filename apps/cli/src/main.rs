mod daemon;
mod mcp;
mod run;
mod watchdog;

use clap::{Args, Parser, Subcommand};
use nevernap_core::client::Connection;
use nevernap_core::engine::{label, recover};
use nevernap_core::store::Store;
use nevernap_core::*;
use std::process::ExitCode;

#[derive(Parser)]
#[command(about = "Keep your computer awake while your work is running.", name = "nevernap", version, disable_help_subcommand = false)]
struct Cli {
    #[arg(help = "Print one JSON object instead of text", long, global = true)]
    json: bool,
    #[arg(
        help = "Act as this agent: limited to its own sessions and to the user's agent limits",
        long,
        global = true,
        env = "NEVERNAP_AGENT",
        value_name = "NAME"
    )]
    agent: Option<String>,
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    #[command(about = "Start a session")]
    Start {
        #[arg(help = "How long, for example 30m, 8h or 1h30m (default: from settings)", long, short, value_parser = parse_duration, conflicts_with = "unlimited")]
        duration: Option<u64>,
        #[arg(help = "Until you stop it", long)]
        unlimited: bool,
        #[command(flatten)]
        options: Options,
    },
    #[command(about = "Stop a session")]
    Stop {
        #[arg(long)]
        id: Option<String>,
        #[arg(help = "Stop every session you control", long, conflicts_with = "id")]
        all: bool,
    },
    #[command(about = "Show whether your computer is being kept awake")]
    Status {
        #[arg(long)]
        id: Option<String>,
    },
    #[command(about = "List active sessions")]
    List,
    #[command(about = "Give a session more time")]
    Extend {
        #[arg(long)]
        id: Option<String>,
        #[arg(long, value_parser = parse_duration)]
        by: u64,
    },
    #[command(about = "Run a command and keep awake until it finishes")]
    Run {
        #[command(flatten)]
        options: Options,
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
    #[command(about = "Keep awake until a running process exits")]
    Watch {
        #[arg(long)]
        pid: u32,
        #[command(flatten)]
        options: Options,
    },
    #[command(about = "Show what this computer supports")]
    Capabilities,
    #[command(about = "Check that everything works")]
    Doctor {
        #[arg(help = "Restore power settings that a failed recovery left behind", long)]
        restore: bool,
    },
    #[command(about = "Read or change settings")]
    Config {
        #[command(subcommand)]
        action: Option<ConfigAction>,
    },
    #[command(about = "Show the version")]
    Version,
    #[command(about = "Serve AI agents over the Model Context Protocol (stdio)")]
    Mcp,
    #[command(hide = true)]
    Daemon,
    #[command(hide = true)]
    Watchdog {
        #[arg(long)]
        parent: u32,
    },
    #[command(about = "Restore power settings after an interrupted session. Used at sign-in and by uninstallers.", hide = true)]
    Recover {
        #[arg(help = "Also end all sessions and the background service", long)]
        shutdown: bool,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    Get { key: String },
    Set { key: String, value: String },
}

#[derive(Args)]
struct Options {
    #[arg(help = "A name to recognise the session by", long)]
    name: Option<String>,
    #[arg(help = "Keep going on battery power", long)]
    allow_battery: bool,
    #[arg(help = "End the session at this battery percentage (10-90)", long, value_name = "PERCENT")]
    battery_floor: Option<u8>,
    #[arg(help = "Keep running with the lid closed, or fail if that is not supported", long)]
    require_lid: bool,
    #[arg(help = "Keep the display on as well", long)]
    display: bool,
}

impl From<Options> for StartOptions {
    fn from(o: Options) -> Self {
        StartOptions {
            name: o.name,
            allow_battery: o.allow_battery.then_some(true),
            battery_threshold: o.battery_floor,
            require_closed_lid: o.require_lid.then_some(true),
            keep_display_awake: o.display.then_some(true),
            ..Default::default()
        }
    }
}

fn main() -> ExitCode {
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL)
    };
    let cli = Cli::parse();
    let json = cli.json;
    match execute(cli) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            let code = error.exit_code();
            if json {
                print_json(Err(error));
            } else {
                eprintln!("nevernap: {error}");
            }
            ExitCode::from(code)
        }
    }
}

fn execute(cli: Cli) -> Result<u8, Error> {
    let client = match cli.agent.filter(|name| !name.trim().is_empty()) {
        Some(name) => Client { source: Source::Agent, owner: Some(format!("cli:{name}")) },
        None => Client { source: Source::Cli, owner: None },
    };
    let executable = client::executable().map_err(Error::internal)?;
    let request = |command| Connection::open_or_start(&executable)?.request(&client, command);
    let command = match cli.command {
        Action::Daemon => {
            #[cfg(unix)]
            unsafe {
                libc::signal(libc::SIGPIPE, libc::SIG_IGN)
            };
            return daemon::run().inspect_err(|e| daemon::log(&e.message)).map(|()| 0);
        }
        Action::Watchdog { parent } => return watchdog::run(parent).map(|()| 0),
        Action::Mcp => return mcp::run(&executable).map(|()| 0),
        Action::Recover { .. } if client.source == Source::Agent => {
            return Err(Error::new(ErrorCode::PermissionDenied, "Agents cannot change global settings."));
        }
        Action::Recover { shutdown } => return recover_now(shutdown).map(|()| 0),
        Action::Run { options, command } => return run::run(&client, &executable, options.into(), &command),
        Action::Version => {
            if cli.json {
                println!("{}", serde_json::json!({"version": PROTOCOL_VERSION, "success": true, "app_version": VERSION}));
            } else {
                println!("nevernap {VERSION}");
            }
            return Ok(0);
        }
        Action::Start { duration, unlimited, options } => Command::Start(StartOptions { duration_seconds: duration, unlimited, ..options.into() }),
        Action::Watch { pid, options } => Command::Start(StartOptions { process_id: Some(pid), ..options.into() }),
        Action::Stop { id, all } => Command::Stop { id, all },
        Action::Status { id } if cli.json || id.is_some() => Command::Status { id },
        Action::Status { .. } | Action::List => Command::List,
        Action::Extend { id, by } => Command::Extend { id, seconds: by },
        Action::Capabilities => Command::Capabilities,
        Action::Doctor { restore: true } => Command::Restore,
        Action::Doctor { restore: false } => Command::Doctor,
        Action::Config { action: Some(ConfigAction::Set { key, value }) } => {
            Command::Configure { values: [(key.clone(), setting(&key, value)?)].into_iter().collect() }
        }
        Action::Config { action: Some(ConfigAction::Get { key }) } => {
            let Reply::Settings(settings) = request(Command::Settings)? else { return Err(Error::internal("Unexpected reply.")) };
            let settings = serde_json::to_value(settings).map_err(Error::internal)?;
            let value = settings.get(&key).ok_or_else(|| Error::invalid(format!("There is no setting named {key}.")))?;
            if cli.json {
                println!("{}", serde_json::json!({"version": PROTOCOL_VERSION, "success": true, "settings": {key: value}}));
            } else {
                println!("{}", plain(value));
            }
            return Ok(0);
        }
        Action::Config { action: None } => Command::Settings,
    };
    let reply = request(command)?;
    let healthy = !matches!(&reply, Reply::Doctor(checks) if checks.iter().any(|c| !c.ok));
    if cli.json {
        print_json(Ok(reply));
    } else {
        print_text(reply);
    }
    Ok(if healthy { 0 } else { 7 })
}

fn recover_now(shutdown: bool) -> Result<(), Error> {
    if let Ok(mut connection) = Connection::open() {
        let user = Client { source: Source::Cli, owner: None };
        let command = if shutdown { Command::Shutdown } else { Command::Restore };
        return match connection.request(&user, command) {
            Err(e) if e.code == ErrorCode::SessionConflict => Ok(()),
            other => other.map(drop),
        };
    }
    if !paths::database().exists() {
        return Ok(());
    }
    recover(&Store::open(&paths::database())?, &mut nevernap_platform::Native::new()).map(drop)
}

fn setting(key: &str, value: String) -> Result<serde_json::Value, Error> {
    if key.ends_with("_seconds")
        && let Ok(seconds) = parse_duration(&value)
    {
        return Ok(seconds.into());
    }
    Ok(serde_json::from_str(&value).unwrap_or(serde_json::Value::String(value)))
}

fn print_json(result: Result<Reply, Error>) {
    println!("{}", serde_json::to_string(&Response::from(result)).expect("responses always serialise"));
}

fn plain(value: &serde_json::Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), str::to_string)
}

fn describe(view: &SessionView) {
    let s = &view.session;
    let time = match (s.end_reason, view.remaining_seconds) {
        (Some(reason), _) => format!("{} ({})", label(&s.status), label(&reason)),
        (None, Some(seconds)) => format!("{} left", format_duration(seconds)),
        (None, None) if s.session_type == SessionType::Process => format!("until process {} exits", s.process_id.unwrap_or_default()),
        (None, None) => "until stopped".into(),
    };
    println!("{}  {}  {time}", s.id, s.name);
}

fn print_text(reply: Reply) {
    match reply {
        Reply::Session(Some(view)) => describe(&view),
        Reply::Session(None) => println!("Not active. Your computer sleeps normally."),
        Reply::Sessions(list) if list.is_empty() => println!("Not active. Your computer sleeps normally."),
        Reply::Sessions(list) => list.iter().for_each(describe),
        Reply::Capabilities(c) => {
            println!("{} on {}", c.os_version, c.architecture);
            let values = serde_json::to_value(&c.capabilities).unwrap_or_default();
            for (name, value) in values.as_object().into_iter().flatten() {
                let state = if value["supported"] == true { "yes" } else { "no" };
                println!("{:<20} {state:<4} {}", name.replace('_', " "), value["reason"].as_str().unwrap_or_default());
            }
        }
        Reply::Doctor(checks) => {
            for check in checks {
                println!("{} {:<18} {}", if check.ok { "✓" } else { "✗" }, check.name, check.detail);
            }
        }
        Reply::Settings(settings) => {
            for (key, value) in serde_json::to_value(settings).unwrap_or_default().as_object().into_iter().flatten() {
                println!("{key} = {}", plain(value));
            }
        }
        Reply::Restored { operations: 0 } => println!("Nothing to restore."),
        Reply::Restored { operations } => println!("Restored {operations} power settings."),
        Reply::Pong { .. } | Reply::Power(_) | Reply::State(_) | Reply::Done {} => println!("Done."),
    }
}
