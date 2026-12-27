//! Blocking client for the daemon, which it starts on demand.

use crate::protocol::*;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[cfg(unix)]
type Stream = std::os::unix::net::UnixStream;
#[cfg(windows)]
type Stream = std::fs::File;

pub struct Connection {
    reader: BufReader<Stream>,
}

fn unavailable(detail: impl std::fmt::Display) -> Error {
    Error::new(ErrorCode::DaemonUnavailable, format!("The NeverSnap background service is not available: {detail}"))
}

fn open() -> std::io::Result<Stream> {
    let endpoint = crate::paths::endpoint();
    #[cfg(unix)]
    {
        let stream = Stream::connect(endpoint)?;
        // A frozen daemon must not freeze its clients.
        stream.set_read_timeout(Some(Duration::from_secs(20)))?;
        Ok(stream)
    }
    #[cfg(windows)]
    std::fs::OpenOptions::new().read(true).write(true).open(endpoint)
}

/// Finds the `neversnap` executable installed next to the current one.
pub fn executable() -> std::io::Result<PathBuf> {
    let current = std::env::current_exe()?;
    Ok(current.with_file_name(if cfg!(windows) { "neversnap.exe" } else { "neversnap" }))
}

/// Starts `neversnap <argument>` in the background, logging to the data directory.
pub fn spawn_daemon(executable: &Path) -> std::io::Result<()> {
    use std::process::{Command, Stdio};
    let dir = crate::paths::data_dir();
    crate::paths::create_private_dir(&dir)?;
    let path = dir.join("daemon.log");
    let full = std::fs::metadata(&path).is_ok_and(|m| m.len() > 1_000_000);
    let log = std::fs::OpenOptions::new().create(true).write(true).append(!full).truncate(full).open(path)?;
    let mut command = Command::new(executable);
    command.arg("daemon").current_dir(dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(log);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
    }
    let mut child = command.spawn()?;
    // Reaps the daemon if this process outlives it.
    std::thread::spawn(move || child.wait());
    Ok(())
}

impl Connection {
    /// Connects to a daemon that is already running.
    pub fn open() -> Result<Self, Error> {
        open().map(|s| Self { reader: BufReader::new(s) }).map_err(unavailable)
    }

    /// Connects, starting the daemon if needed. An idle daemon left over from another version is replaced.
    pub fn open_or_start(executable: &Path) -> Result<Self, Error> {
        if let Ok(mut connection) = Self::open() {
            let user = Client { source: Source::Cli, owner: None };
            match connection.request(&user, Command::Ping)? {
                Reply::Pong { daemon_version, active_sessions: 0 } if daemon_version != crate::VERSION => {
                    connection.request(&user, Command::Shutdown)?;
                    let start = Instant::now();
                    while Self::open().is_ok() && start.elapsed() < Duration::from_secs(5) {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                }
                _ => return Ok(connection),
            }
        }
        spawn_daemon(executable).map_err(unavailable)?;
        let start = Instant::now();
        loop {
            match Self::open() {
                Ok(connection) => return Ok(connection),
                Err(error) if start.elapsed() > Duration::from_secs(5) => return Err(error),
                Err(_) => std::thread::sleep(Duration::from_millis(10)),
            }
        }
    }

    pub fn request(&mut self, client: &Client, command: Command) -> Result<Reply, Error> {
        let request = Request { version: PROTOCOL_VERSION, client: client.clone(), command };
        let mut line = serde_json::to_vec(&request).map_err(Error::internal)?;
        line.push(b'\n');
        self.reader.get_mut().write_all(&line).map_err(unavailable)?;
        let response: Response = self.read()?;
        match (response.reply, response.error) {
            (_, Some(error)) => Err(error),
            (Some(reply), None) => Ok(reply),
            (None, None) => Err(Error::internal("The background service sent an empty response.")),
        }
    }

    fn read<T: serde::de::DeserializeOwned>(&mut self) -> Result<T, Error> {
        let mut line = String::new();
        match self.reader.read_line(&mut line) {
            Ok(0) => Err(unavailable("it closed the connection")),
            Ok(_) => serde_json::from_str(&line).map_err(Error::internal),
            Err(e) => Err(unavailable(e)),
        }
    }

    /// Calls `handle` for every event until the daemon goes away.
    pub fn subscribe(mut self, client: &Client, mut handle: impl FnMut(Event)) -> Result<(), Error> {
        self.request(client, Command::Subscribe)?;
        #[cfg(unix)]
        self.reader.get_ref().set_read_timeout(None).map_err(unavailable)?;
        loop {
            handle(self.read()?);
        }
    }
}
