use crate::daemon::log;
use neversnap_core::client::{executable, spawn_daemon};
use neversnap_core::engine::{Platform, recover};
use neversnap_core::store::Store;
use neversnap_core::*;
use neversnap_platform::Native;
use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

const BEAT: u8 = b'.';
const GOODBYE: u8 = b'q';
const TIMEOUT: Duration = Duration::from_secs(30);
const GRACE: Duration = Duration::from_secs(5);
const MAX_RESTARTS: u32 = 3;

pub struct Guard {
    process: Option<Child>,
    restarts: u32,
}

impl Guard {
    pub fn new(restarts: u32) -> Self {
        Self { process: None, restarts }
    }

    pub fn update(&mut self, needed: bool) -> Watchdog {
        if !needed {
            self.release();
            return Watchdog::Idle;
        }
        if self.beat() {
            return Watchdog::Healthy;
        }
        self.release();
        self.process = self.spawn().inspect_err(|e| log(&format!("could not start the watchdog: {e}"))).ok();
        if self.beat() { Watchdog::Healthy } else { Watchdog::Unavailable }
    }

    fn spawn(&self) -> std::io::Result<Child> {
        let mut command = Command::new(std::env::current_exe()?);
        command.args(["watchdog", "--parent", &std::process::id().to_string(), "--restarts", &self.restarts.to_string()]);
        command.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::inherit());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        command.spawn()
    }

    fn beat(&mut self) -> bool {
        self.process.as_mut().and_then(|p| p.stdin.as_mut()).is_some_and(|pipe| pipe.write_all(&[BEAT]).is_ok())
    }

    pub fn release(&mut self) {
        if let Some(mut process) = self.process.take() {
            if let Some(mut pipe) = process.stdin.take() {
                let _ = pipe.write_all(&[GOODBYE]);
            }
            let _ = process.wait();
        }
    }
}

pub fn run(parent: u32, restarts: u32) -> Result<(), Error> {
    #[cfg(unix)]
    unsafe {
        libc::setsid()
    };
    let mut native = Native::new();
    let identity = native.process_start(parent);
    let (sender, beats) = channel();
    std::thread::spawn(move || {
        for byte in std::io::stdin().lock().bytes().map_while(Result::ok) {
            if sender.send(byte).is_err() {
                return;
            }
        }
    });
    loop {
        match beats.recv_timeout(TIMEOUT).or_else(|e| if e == RecvTimeoutError::Timeout { beats.recv_timeout(GRACE) } else { Err(e) }) {
            Ok(GOODBYE) => return Ok(()),
            Ok(_) => {}
            Err(RecvTimeoutError::Disconnected) => {
                log("watchdog: the background service crashed");
                break;
            }
            Err(RecvTimeoutError::Timeout) => {
                log("watchdog: the background service is frozen, ending it");
                if identity.is_some() && native.process_start(parent) == identity {
                    kill(parent);
                }
                break;
            }
        }
    }
    let store = Store::open(&paths::database())?;
    let restored = recover(&store, &mut native);
    log(&match &restored {
        Ok(count) => format!("watchdog: restored {count} power settings"),
        Err(e) => format!("watchdog: {e}"),
    });
    if restarts < MAX_RESTARTS && !store.sessions(&native.boot_id())?.is_empty() {
        spawn_daemon(&executable().map_err(Error::internal)?, Some(restarts + 1)).map_err(Error::internal)?;
    }
    restored.map(drop)
}

fn kill(pid: u32) {
    #[cfg(unix)]
    unsafe {
        libc::kill(pid as i32, libc::SIGKILL)
    };
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_TERMINATE, TerminateProcess};
        let process = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if !process.is_null() {
            TerminateProcess(process, 1);
            windows_sys::Win32::Foundation::CloseHandle(process);
        }
    }
}
