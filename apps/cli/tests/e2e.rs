#![cfg(unix)]

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

const EXE: &str = env!("CARGO_BIN_EXE_nevernap");

struct Home(PathBuf);

impl Home {
    fn new() -> Self {
        let home = Self(PathBuf::from("/tmp").join(format!("ns-{}", &uuid::Uuid::new_v4().simple().to_string()[..10])));
        std::fs::create_dir(&home.0).unwrap();
        home.power("ac", 87, "normal");
        home
    }
    fn power(&self, source: &str, percentage: u8, thermal: &str) {
        let power = json!({"source": source, "battery_present": true, "percentage": percentage, "charging": source == "ac", "thermal": thermal});
        let file = self.0.join("power.json");
        std::fs::write(file.with_extension("new"), power.to_string()).unwrap();
        std::fs::rename(file.with_extension("new"), file).unwrap();
    }
    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(EXE);
        command.args(args).env("NEVERNAP_HOME", &self.0).env("NEVERNAP_SIM_POWER", self.0.join("power.json")).env_remove("NEVERNAP_AGENT");
        command
    }
    fn output(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }
    fn json(&self, args: &[&str]) -> (i32, Value) {
        let output = self.output(&[args, &["--json"]].concat());
        let value = serde_json::from_slice(&output.stdout).unwrap_or_else(|e| panic!("{args:?}: {e}: {output:?}"));
        (output.status.code().unwrap(), value)
    }
    fn start(&self, args: &[&str]) -> String {
        let (code, value) = self.json(&[&["start"], args].concat());
        assert_eq!(code, 0, "{value}");
        assert_eq!(value["session"]["status"], "active");
        value["session"]["id"].as_str().unwrap().to_string()
    }
    fn sessions(&self) -> Vec<Value> {
        self.json(&["list"]).1["sessions"].as_array().unwrap().clone()
    }
    fn log(&self) -> String {
        std::fs::read_to_string(self.0.join("daemon.log")).unwrap_or_default()
    }
    fn daemon(&self) -> i32 {
        let log = self.log();
        let line = log.lines().rev().find(|l| l.contains("started, version")).unwrap();
        line.split(['[', ']']).nth(1).unwrap().parse().unwrap()
    }
    fn watchdog(&self) -> i32 {
        let output = Command::new("pgrep").args(["-f", &format!("watchdog --parent {}$", self.daemon())]).output().unwrap();
        String::from_utf8(output.stdout).unwrap().trim().parse().unwrap()
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = self.output(&["recover", "--shutdown"]);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn kill(pid: i32, signal: i32) {
    assert_eq!(unsafe { libc::kill(pid, signal) }, 0);
}

fn wait_for(what: &str, seconds: u64, mut condition: impl FnMut() -> bool) {
    let start = Instant::now();
    while !condition() {
        assert!(start.elapsed() < Duration::from_secs(seconds), "timed out: {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn session_lifecycle_and_exit_codes() {
    let home = Home::new();
    let (code, value) = home.json(&["status"]);
    assert_eq!((code, &value["session"]), (0, &Value::Null));
    let id = home.start(&["--duration", "8h", "--name", "Nightly"]);
    let (_, value) = home.json(&["status"]);
    let session = &value["session"];
    assert_eq!(session["id"], id.as_str());
    assert!((28790..=28800).contains(&session["remaining_seconds"].as_u64().unwrap()));
    assert_eq!((&session["power_source"], &session["battery_percentage"], &session["watchdog"]), (&json!("ac"), &json!(87), &json!("healthy")));
    assert_eq!((&session["idle_protection"], &session["closed_lid_protection"]), (&json!(true), &json!(false)));
    let (_, value) = home.json(&["extend", "--id", &id, "--by", "2h"]);
    assert!(value["session"]["remaining_seconds"].as_u64().unwrap() > 35990);
    let (code, value) = home.json(&["stop", "--id", &id]);
    assert_eq!((code, &value["session"]["end_reason"]), (0, &json!("stopped_by_user")));
    let (code, value) = home.json(&["stop", "--id", &id]);
    assert_eq!((code, &value["error"]["code"]), (5, &json!("SESSION_NOT_FOUND")));
    for bad in [&["start", "--duration", "9"][..], &["start", "--duration", "169h"], &["start", "--unlimited", "--duration", "1h"], &["nonsense"], &["run"]] {
        assert_eq!(home.output(bad).status.code(), Some(2), "{bad:?}");
    }
    assert_eq!(home.json(&["start", "--duration", "1h", "--battery-floor", "95"]).0, 2);
}

#[test]
fn sessions_expire_on_time() {
    let home = Home::new();
    let id = home.start(&["--duration", "3s"]);
    std::thread::sleep(Duration::from_millis(2500));
    assert_eq!(home.sessions().len(), 1);
    std::thread::sleep(Duration::from_millis(800));
    assert_eq!(home.json(&["status", "--id", &id]).1["session"]["end_reason"], "expired");
}

#[test]
fn run_is_transparent() {
    let home = Home::new();
    let mut child = home
        .command(&["run", "--", "sh", "-c", "read line; echo \"out $line\"; echo \"err $1\" >&2; exit 42", "sh", "a b;$(id)"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_for("session", 5, || home.sessions().len() == 1);
    assert_eq!(home.sessions()[0]["name"], "sh", "arguments must not leak into the name");
    child.stdin.take().unwrap().write_all(b"hello\n").unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(42));
    assert_eq!(output.stdout, b"out hello\n");
    assert!(String::from_utf8_lossy(&output.stderr).contains("err a b;$(id)\n"));
    assert!(home.sessions().is_empty());
}

#[test]
fn short_commands_release_protection_quietly() {
    let home = Home::new();
    for _ in 0..15 {
        let output = home.output(&["run", "--", "true"]);
        let messages = String::from_utf8_lossy(&output.stderr);
        assert!(messages.contains("Sleep protection released"), "{messages}");
    }
    assert!(home.sessions().is_empty());
}

#[test]
fn run_forwards_signals_and_reports_them() {
    let home = Home::new();
    let mut child = home
        .command(&["run", "--", "sh", "-c", "trap 'echo caught; exit 7' TERM; echo ready; while :; do sleep 0.1; done"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    output.read_line(&mut line).unwrap();
    kill(child.id() as i32, libc::SIGTERM);
    output.read_line(&mut line).unwrap();
    assert_eq!((line.as_str(), child.wait().unwrap().code()), ("ready\ncaught\n", Some(7)));
    assert_eq!(home.output(&["run", "--", "sh", "-c", "kill -9 $$"]).status.code(), Some(137));
    assert_eq!(home.output(&["run", "--", "/nonexistent/program"]).status.code(), Some(127));
    assert!(home.sessions().is_empty());
}

#[test]
fn the_session_outlives_a_killed_launcher_but_not_the_command() {
    let home = Home::new();
    let mut launcher = home.command(&["run", "--", "sleep", "6"]).spawn().unwrap();
    wait_for("attached", 5, || home.sessions().first().is_some_and(|s| s["process_id"] != launcher.id()));
    launcher.kill().unwrap();
    launcher.wait().unwrap();
    std::thread::sleep(Duration::from_millis(2500));
    assert_eq!(home.sessions().len(), 1);
    wait_for("release", 10, || home.sessions().is_empty());
}

#[test]
fn watch_follows_a_process() {
    let home = Home::new();
    let mut process = Command::new("sleep").arg("60").spawn().unwrap();
    assert_eq!(home.json(&["watch", "--pid", &process.id().to_string()]).0, 0);
    process.kill().unwrap();
    process.wait().unwrap();
    wait_for("release", 5, || home.sessions().is_empty());
    assert_eq!(home.json(&["watch", "--pid", &process.id().to_string()]).0, 5);
}

#[test]
fn a_killed_daemon_is_replaced_and_sessions_continue() {
    let home = Home::new();
    let id = home.start(&["--duration", "1h"]);
    let daemon = home.daemon();
    kill(daemon, libc::SIGKILL);
    wait_for("replacement", 10, || home.daemon() != daemon);
    let sessions = home.sessions();
    assert_eq!((sessions.len(), &sessions[0]["id"]), (1, &json!(id)));
    assert!(sessions[0]["remaining_seconds"].as_u64().unwrap() > 3580);
}

#[test]
fn whoever_replaces_a_killed_daemon_keeps_its_sessions() {
    for _ in 0..8 {
        let home = Home::new();
        let id = home.start(&["--duration", "1h"]);
        kill(home.daemon(), libc::SIGKILL);
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    let sessions = home.sessions();
                    assert_eq!((sessions.len(), &sessions[0]["id"]), (1, &json!(id)));
                });
            }
        });
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(home.sessions().len(), 1);
    }
}

#[test]
fn the_daemon_does_not_keep_handles_of_whoever_started_it() {
    use std::os::fd::AsRawFd;
    use std::os::unix::process::CommandExt;
    let home = Home::new();
    let (mut reader, writer) = std::io::pipe().unwrap();
    let handle = writer.as_raw_fd();
    let mut command = home.command(&["start", "--duration", "1h"]);
    unsafe {
        command.pre_exec(move || if libc::fcntl(handle, libc::F_SETFD, 0) == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) });
    }
    assert!(command.stdout(Stdio::null()).status().unwrap().success());
    drop(writer);
    let (sender, closed) = std::sync::mpsc::channel();
    std::thread::spawn(move || sender.send(reader.read_to_end(&mut vec![]).is_ok()));
    assert_eq!(closed.recv_timeout(Duration::from_secs(5)), Ok(true));
    assert_eq!(home.sessions().len(), 1);
}

#[test]
fn a_frozen_daemon_is_replaced() {
    let home = Home::new();
    home.start(&["--duration", "1h"]);
    let daemon = home.daemon();
    kill(daemon, libc::SIGSTOP);
    wait_for("replacement", 45, || home.daemon() != daemon);
    assert!(home.log().contains("frozen"));
    assert_eq!(unsafe { libc::kill(daemon, 0) }, -1, "the frozen daemon must be gone, with its power hold");
    assert_eq!(home.sessions().len(), 1);
}

#[test]
fn a_killed_watchdog_is_replaced() {
    let home = Home::new();
    home.start(&["--duration", "1h"]);
    let watchdog = home.watchdog();
    kill(watchdog, libc::SIGKILL);
    wait_for("replacement", 8, || {
        Command::new("pgrep").args(["-f", &format!("watchdog --parent {}$", home.daemon())]).output().unwrap().stdout != format!("{watchdog}\n").as_bytes()
            && home.json(&["status"]).1["session"]["watchdog"] == "healthy"
    });
    assert_ne!(home.watchdog(), watchdog);
}

#[test]
fn terminating_the_daemon_ends_sessions_cleanly() {
    let home = Home::new();
    home.start(&["--duration", "1h"]);
    let (daemon, watchdog) = (home.daemon(), home.watchdog());
    kill(daemon, libc::SIGTERM);
    wait_for("exit", 5, || unsafe { libc::kill(daemon, 0) } == -1 && unsafe { libc::kill(watchdog, 0) } == -1);
    assert!(home.sessions().is_empty());
}

#[test]
fn power_conditions_end_sessions() {
    let home = Home::new();
    let ac = home.start(&["--duration", "1h"]);
    let battery = home.start(&["--duration", "1h", "--allow-battery", "--battery-floor", "30"]);
    let reason = |id: &str| home.json(&["status", "--id", id]).1["session"]["end_reason"].clone();
    home.power("battery", 80, "normal");
    wait_for("charger", 5, || reason(&ac) == "power_disconnected");
    assert_eq!(reason(&battery), Value::Null);
    let (code, value) = home.json(&["start", "--duration", "1h"]);
    assert_eq!((code, &value["error"]["code"], &value["error"]["retryable"]), (4, &json!("AC_POWER_REQUIRED"), &json!(true)));
    assert_eq!(home.output(&["run", "--", "touch", home.0.join("ran").to_str().unwrap()]).status.code(), Some(4));
    assert!(!home.0.join("ran").exists(), "without protection the command must not start");
    home.power("battery", 30, "normal");
    wait_for("cutoff", 5, || reason(&battery) == "battery_threshold");
    home.power("ac", 30, "normal");
    let hot = home.start(&["--duration", "1h"]);
    home.power("ac", 30, "critical");
    wait_for("heat", 5, || reason(&hot) == "thermal_pressure");
}

#[test]
fn simultaneous_requests_are_consistent() {
    let home = Home::new();
    let ids: Vec<String> = std::thread::scope(|scope| {
        let starts: Vec<_> = (0..20).map(|_| scope.spawn(|| home.start(&["--duration", "1h"]))).collect();
        starts.into_iter().map(|s| s.join().unwrap()).collect()
    });
    assert_eq!(home.sessions().len(), 20);
    assert_eq!(home.log().matches("started, version").count(), 1, "exactly one daemon");
    std::thread::scope(|scope| {
        for id in &ids[..15] {
            scope.spawn(|| assert_eq!(home.json(&["stop", "--id", id]).0, 0));
        }
    });
    assert_eq!(home.sessions().len(), 5);
    assert_eq!(home.json(&["stop"]).0, 5, "ambiguous");
    assert_eq!(home.json(&["stop", "--all"]).1["sessions"].as_array().unwrap().len(), 5);
}

#[test]
fn stopping_the_daemon_leaves_no_spare_one_behind() {
    let home = Home::new();
    std::thread::scope(|scope| {
        for _ in 0..12 {
            scope.spawn(|| home.sessions());
        }
    });
    assert!(home.output(&["recover", "--shutdown"]).status.success());
    std::thread::sleep(Duration::from_secs(1));
    assert!(UnixStream::connect(home.0.join("daemon.sock")).is_err());
    assert_eq!(home.log().matches("started, version").count(), 1);
}

#[test]
fn agents_are_confined() {
    let home = Home::new();
    let users = home.start(&["--duration", "1h"]);
    let mine = home.start(&["--agent", "a"]);
    assert_eq!(home.json(&["recover", "--shutdown", "--agent", "a"]).1["error"]["code"], "PERMISSION_DENIED");
    for (agent, id) in [("a", &users), ("b", &mine)] {
        let (code, value) = home.json(&["stop", "--id", id, "--agent", agent]);
        assert_eq!((code, &value["error"]["code"]), (5, &json!("NOT_OWNER")));
    }
    assert_eq!(home.json(&["start", "--duration", "9h", "--agent", "a"]).0, 4);
    assert_eq!(home.json(&["config", "set", "agent_max_seconds", "24h", "--agent", "a"]).0, 4);
    assert_eq!(home.json(&["stop", "--all", "--agent", "a"]).0, 0);
    assert_eq!(home.sessions().len(), 1);
}

#[test]
fn settings_persist_across_daemons() {
    let home = Home::new();
    assert_eq!(home.json(&["config", "set", "battery_threshold", "35"]).0, 0);
    assert_eq!(home.json(&["config", "set", "agent_max_seconds", "4h"]).0, 0);
    assert_eq!(home.json(&["config", "set", "battery_threshold", "3"]).0, 2);
    assert_eq!(home.json(&["config", "set", "unknown", "3"]).0, 2);
    assert!(home.output(&["recover", "--shutdown"]).status.success());
    assert_eq!(home.output(&["config", "get", "battery_threshold"]).stdout, b"35\n");
    assert_eq!(home.output(&["config", "get", "agent_max_seconds"]).stdout, b"14400\n");
}

#[test]
fn the_socket_is_private_and_survives_abuse() {
    let home = Home::new();
    home.start(&["--duration", "1h"]);
    let mode = |path: PathBuf| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!((mode(home.0.clone()), mode(home.0.join("daemon.sock"))), (0o700, 0o600));
    let send = |bytes: &[u8]| {
        let mut stream = UnixStream::connect(home.0.join("daemon.sock")).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let _ = stream.write_all(bytes);
        let mut line = String::new();
        let _ = BufReader::new(stream).read_line(&mut line);
        serde_json::from_str::<Value>(&line).unwrap_or_default()
    };
    assert_eq!(send(b"garbage\n")["error"]["code"], "INVALID_ARGUMENT");
    assert_eq!(send(b"{\"version\":99,\"client\":{\"source\":\"cli\"},\"op\":\"ping\"}\n")["error"]["code"], "INVALID_ARGUMENT");
    assert_eq!(send(b"{\"version\":1,\"client\":{\"source\":\"cli\"},\"op\":\"exec\",\"cmd\":\"id\"}\n")["error"]["code"], "INVALID_ARGUMENT");
    send(&vec![b'x'; 300_000]);
    drop(UnixStream::connect(home.0.join("daemon.sock")).unwrap());
    assert_eq!(home.sessions().len(), 1);
}

#[test]
fn doctor_confirms_the_hold() {
    let home = Home::new();
    if cfg!(target_os = "linux") && home.json(&["capabilities"]).1["capabilities"]["capabilities"]["prevent_idle_sleep"]["supported"] == false {
        return;
    }
    let (code, value) = home.json(&["doctor"]);
    assert_eq!(code, 0, "{value}");
    assert_eq!(value["doctor"][0]["ok"], true);
}

struct Mcp {
    process: Child,
    output: BufReader<std::process::ChildStdout>,
}

impl Mcp {
    fn new(home: &Home) -> Self {
        let mut process = home.command(&["mcp"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let output = BufReader::new(process.stdout.take().unwrap());
        Self { process, output }
    }
    fn send(&mut self, line: &str) -> Value {
        writeln!(self.process.stdin.as_mut().unwrap(), "{line}").unwrap();
        let mut answer = String::new();
        self.output.read_line(&mut answer).unwrap();
        serde_json::from_str(&answer).unwrap()
    }
    fn modern(&mut self, method: &str, mut params: Value) -> Value {
        params["_meta"] = json!({"io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientCapabilities": {}});
        self.send(&json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).to_string())
    }
    fn call(&mut self, name: &str, arguments: Value) -> Value {
        self.modern("tools/call", json!({"name": name, "arguments": arguments}))["result"].clone()
    }
}

#[test]
fn mcp_current_revision() {
    let home = Home::new();
    let users = home.start(&["--duration", "1h"]);
    let mut mcp = Mcp::new(&home);
    assert_eq!(mcp.modern("server/discover", json!({}))["result"]["supportedVersions"][0], "2026-07-28");
    assert_eq!(mcp.modern("tools/list", json!({}))["result"]["tools"].as_array().unwrap().len(), 7);
    let started = mcp.call("start_session", json!({"name": "Build", "duration_minutes": 30}));
    assert_eq!((&started["isError"], &started["structuredContent"]["session"]["source"]), (&json!(false), &json!("agent")));
    assert_eq!(mcp.call("list_sessions", json!({}))["structuredContent"]["sessions"].as_array().unwrap().len(), 1);
    let refused = mcp.call("stop_session", json!({"session_id": users}));
    assert_eq!((&refused["isError"], &refused["structuredContent"]["error"]["code"]), (&json!(true), &json!("NOT_OWNER")));
    assert_eq!(mcp.call("start_session", json!({"duration_minutes": 600}))["structuredContent"]["error"]["code"], "AGENT_LIMIT_EXCEEDED");
    assert_eq!(mcp.call("get_battery", json!({}))["structuredContent"]["power"]["percentage"], 87);
    assert_eq!(mcp.modern("tools/call", json!({"name": "run_command", "arguments": {"command": "id"}}))["error"]["code"], -32602);
    assert_eq!(mcp.modern("tools/call", json!({"name": "stop_session", "arguments": {"all": true}}))["error"]["code"], -32602);
    assert_eq!(mcp.send("{oops")["error"]["code"], -32700);
    mcp.process.stdin.as_mut().unwrap().write_all(b"\xff").unwrap();
    assert_eq!(mcp.send("")["error"]["code"], -32700);
    for invalid in ["42", "{}", "[]", "null"] {
        assert_eq!(mcp.send(invalid)["error"]["code"], -32600, "{invalid}");
    }
    let batch = mcp.send(r#"[{"jsonrpc":"2.0","method":"notifications/initialized"},{"jsonrpc":"2.0","id":7,"method":"nothing"},3]"#);
    assert_eq!((batch.as_array().unwrap().len(), &batch[0]["id"], &batch[1]["error"]["code"]), (2, &json!(7), &json!(-32600)));
    let old = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {"_meta": {"io.modelcontextprotocol/protocolVersion": "1900-01-01"}}});
    assert_eq!(mcp.send(&old.to_string())["error"]["code"], -32022);
    assert_eq!(mcp.send(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#)["error"]["code"], -32602);
    drop(mcp.process.stdin.take());
    let mut rest = String::new();
    mcp.output.read_to_string(&mut rest).unwrap();
    assert_eq!((rest.as_str(), mcp.process.wait().unwrap().code()), ("", Some(0)));
    assert_eq!(home.sessions().len(), 1, "only the user's session remains");
}

#[test]
fn mcp_handshake_revision_and_abandoned_sessions() {
    let home = Home::new();
    let mut mcp = Mcp::new(&home);
    let hello = mcp.send(
        r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#,
    );
    assert_eq!(hello["result"]["protocolVersion"], "2025-06-18");
    writeln!(mcp.process.stdin.as_mut().unwrap(), r#"{{"jsonrpc":"2.0","method":"notifications/initialized"}}"#).unwrap();
    assert_eq!(mcp.send(r#"{"jsonrpc":"2.0","id":5,"method":"ping"}"#), json!({"jsonrpc": "2.0", "id": 5, "result": {}}));
    mcp.send(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"start_session"}}"#);
    assert_eq!(home.sessions().len(), 1);
    mcp.process.kill().unwrap();
    mcp.process.wait().unwrap();
    wait_for("cleanup", 5, || home.sessions().is_empty());
}
