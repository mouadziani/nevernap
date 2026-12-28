use nevernap_core::client::Connection;
use nevernap_core::*;
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::Path;

const MODERN: &str = "2026-07-28";
const LEGACY: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const INSTRUCTIONS: &str = "Keeps the user's computer awake while you work. Start a session before long-running work and stop it when the work is done. \
You only see and control your own sessions, and they end by themselves when their time is up or when you disconnect. \
If a request is refused because of battery, lid or time limits, tell the user; do not try to work around it.";

struct Fault(i64, String, Option<Value>);

pub fn run(executable: &Path) -> Result<(), Error> {
    let client = Client { source: Source::Agent, owner: Some(format!("mcp:{}", uuid::Uuid::new_v4())) };
    let mut server = Server { client, executable, initialized: false };
    let mut output = std::io::stdout().lock();
    for line in std::io::stdin().lock().split(b'\n') {
        let line = line.map_err(Error::internal)?;
        if line.trim_ascii().is_empty() {
            continue;
        }
        if let Some(response) = server.answer(&line) {
            writeln!(output, "{response}").and_then(|()| output.flush()).map_err(Error::internal)?;
        }
    }
    if let Ok(mut connection) = Connection::open() {
        let _ = connection.request(&server.client, Command::Stop { id: None, all: true });
    }
    Ok(())
}

struct Server<'a> {
    client: Client,
    executable: &'a Path,
    initialized: bool,
}

impl Server<'_> {
    fn answer(&mut self, line: &[u8]) -> Option<Value> {
        match serde_json::from_slice(line) {
            Ok(Value::Array(batch)) if !batch.is_empty() => {
                let answers: Vec<_> = batch.iter().filter_map(|message| self.reply(message)).collect();
                (!answers.is_empty()).then_some(Value::Array(answers))
            }
            Ok(message) => self.reply(&message),
            Err(_) => Some(json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "Parse error"}})),
        }
    }

    fn reply(&mut self, message: &Value) -> Option<Value> {
        let id = match message.get("id") {
            Some(id) => id.clone(),
            None if message["method"].is_string() => return None,
            None => Value::Null,
        };
        let result = match message["method"].as_str() {
            Some(method) if message["jsonrpc"] == "2.0" => self.dispatch(method, &message["params"]),
            _ => Err(Fault(-32600, "Invalid request".into(), None)),
        };
        Some(match result {
            Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
            Err(Fault(code, message, data)) => {
                let mut error = json!({"code": code, "message": message});
                if let Some(data) = data {
                    error["data"] = data;
                }
                json!({"jsonrpc": "2.0", "id": id, "error": error})
            }
        })
    }

    fn dispatch(&mut self, method: &str, params: &Value) -> Result<Value, Fault> {
        let info = json!({"name": "nevernap", "title": "NeverNap", "version": VERSION});
        if method == "initialize" {
            self.initialized = true;
            let requested = params["protocolVersion"].as_str().unwrap_or_default();
            let version = LEGACY.iter().find(|v| **v == requested).unwrap_or(&LEGACY[0]);
            return Ok(json!({"protocolVersion": version, "capabilities": {"tools": {}}, "serverInfo": info, "instructions": INSTRUCTIONS}));
        }
        match params["_meta"]["io.modelcontextprotocol/protocolVersion"].as_str() {
            Some(MODERN) => {}
            Some(version) if self.initialized && LEGACY.contains(&version) => {}
            Some(version) => {
                let supported: Vec<_> = std::iter::once(MODERN).chain(LEGACY).collect();
                return Err(Fault(-32022, "Unsupported protocol version".into(), Some(json!({"supported": supported, "requested": version}))));
            }
            None if self.initialized => {}
            None => return Err(Fault(-32602, "Missing _meta[\"io.modelcontextprotocol/protocolVersion\"]".into(), None)),
        }
        match method {
            "ping" => Ok(json!({})),
            "server/discover" => {
                let supported: Vec<_> = std::iter::once(MODERN).chain(LEGACY).collect();
                Ok(json!({"resultType": "complete", "supportedVersions": supported, "capabilities": {"tools": {}}, "serverInfo": info,
                    "instructions": INSTRUCTIONS, "ttlMs": 3_600_000, "cacheScope": "public"}))
            }
            "tools/list" => Ok(json!({"resultType": "complete", "tools": tools(), "ttlMs": 3_600_000, "cacheScope": "public"})),
            "tools/call" => self.call(params),
            _ => Err(Fault(-32601, format!("Method not found: {method}"), None)),
        }
    }

    fn call(&self, params: &Value) -> Result<Value, Fault> {
        let name = params["name"].as_str().unwrap_or_default();
        let arguments = if params["arguments"].is_null() { json!({}) } else { params["arguments"].clone() };
        let command = command(name, arguments)?;
        let response = Response::from(Connection::open_or_start(self.executable).and_then(|mut c| c.request(&self.client, command)));
        let failed = !response.success;
        let content = serde_json::to_value(response).map_err(|e| Fault(-32603, e.to_string(), None))?;
        Ok(json!({"resultType": "complete", "content": [{"type": "text", "text": content.to_string()}], "structuredContent": content, "isError": failed}))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StartArguments {
    name: Option<String>,
    duration_minutes: Option<u64>,
    allow_battery: Option<bool>,
    require_closed_lid: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IdArguments {
    session_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExtendArguments {
    session_id: Option<String>,
    minutes: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NoArguments {}

fn command(name: &str, arguments: Value) -> Result<Command, Fault> {
    fn parse<T: serde::de::DeserializeOwned>(arguments: Value) -> Result<T, Fault> {
        serde_json::from_value(arguments).map_err(|e| Fault(-32602, format!("Invalid arguments: {e}"), None))
    }
    Ok(match name {
        "start_session" => {
            let a: StartArguments = parse(arguments)?;
            Command::Start(StartOptions {
                name: a.name,
                duration_seconds: a.duration_minutes.map(|m| m.saturating_mul(60)),
                allow_battery: a.allow_battery,
                require_closed_lid: a.require_closed_lid,
                owner_process_id: Some(std::process::id()),
                ..Default::default()
            })
        }
        "stop_session" => Command::Stop { id: parse::<IdArguments>(arguments)?.session_id, all: false },
        "get_status" => Command::Status { id: parse::<IdArguments>(arguments)?.session_id },
        "extend_session" => {
            let a: ExtendArguments = parse(arguments)?;
            Command::Extend { id: a.session_id, seconds: a.minutes.saturating_mul(60) }
        }
        "list_sessions" => parse::<NoArguments>(arguments).map(|_| Command::List)?,
        "get_battery" => parse::<NoArguments>(arguments).map(|_| Command::Power)?,
        "get_capabilities" => parse::<NoArguments>(arguments).map(|_| Command::Capabilities)?,
        _ => return Err(Fault(-32602, format!("Unknown tool: {name}"), None)),
    })
}

fn tools() -> Value {
    let id = json!({"type": "string", "description": "Session id. Optional while you have only one session."});
    let tool = |name: &str, title: &str, description: &str, read_only: bool, properties: Value, required: Value| {
        json!({"name": name, "title": title, "description": description,
            "inputSchema": {"type": "object", "properties": properties, "required": required, "additionalProperties": false},
            "annotations": {"readOnlyHint": read_only, "destructiveHint": false, "openWorldHint": false}})
    };
    json!([
        tool(
            "start_session",
            "Keep the computer awake",
            "Prevent the computer from sleeping for a limited time. The display may still turn off. Lasts one hour unless you choose a duration; the user sets the maximum.",
            false,
            json!({
                "name": {"type": "string", "description": "Short label the user will recognise, such as 'Test suite'."},
                "duration_minutes": {"type": "integer", "minimum": 1, "description": "How long to stay awake."},
                "allow_battery": {"type": "boolean", "description": "Continue on battery power. Only works if the user allows it in settings."},
                "require_closed_lid": {"type": "boolean", "description": "Continue with the lid closed. Only works if the user allows it in settings."}
            }),
            json!([])
        ),
        tool(
            "stop_session",
            "Allow sleep again",
            "End one of your sessions. Call this as soon as the work is done.",
            false,
            json!({"session_id": id}),
            json!([])
        ),
        tool("get_status", "Session status", "Describe one of your sessions, including why it ended.", true, json!({"session_id": id}), json!([])),
        tool("list_sessions", "List sessions", "List your active sessions.", true, json!({}), json!([])),
        tool(
            "extend_session",
            "Extend a session",
            "Add time to one of your sessions, within the user's maximum.",
            false,
            json!({"session_id": id, "minutes": {"type": "integer", "minimum": 1, "description": "Minutes to add."}}),
            json!(["minutes"])
        ),
        tool("get_battery", "Power state", "Read the power source, battery level and thermal state.", true, json!({}), json!([])),
        tool("get_capabilities", "Capabilities", "Read what this computer supports, including closed-lid operation.", true, json!({}), json!([])),
    ])
}
