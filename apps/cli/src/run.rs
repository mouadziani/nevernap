use nevernap_core::client::Connection;
use nevernap_core::*;
use std::path::Path;
use std::process::ExitStatus;

pub fn run(client: &Client, executable: &Path, mut options: StartOptions, command: &[String]) -> Result<u8, Error> {
    let (program, arguments) = command.split_first().ok_or_else(|| Error::invalid("No command given."))?;
    let file_name = Path::new(program).file_name().map(|n| n.to_string_lossy().into_owned());
    options.name = options.name.or(file_name);
    options.process_id = Some(std::process::id());
    let mut connection = Connection::open_or_start(executable)?;
    let Reply::Session(Some(view)) = connection.request(client, Command::Start(options))? else {
        return Err(Error::internal("Unexpected reply."));
    };
    let id = view.session.id;
    eprintln!("✓ Sleep protection active");

    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(Error::internal)?;
    let status = runtime.block_on(async {
        let mut signals = Signals::new()?;
        let mut child = tokio::process::Command::new(program).args(arguments).spawn()?;
        if let Some(pid) = child.id()
            && let Err(e) = connection.request(client, Command::Attach { id: id.clone(), process_id: pid })
            && e.code != ErrorCode::ProcessNotFound
        {
            eprintln!("nevernap: {e}");
        }
        drop(connection);
        loop {
            tokio::select! {
                status = child.wait() => return status,
                signal = signals.next() => forward(&child, signal),
            }
        }
    });
    let exit_code = match &status {
        Ok(status) => code(*status),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => 127,
        Err(_) => 126,
    };
    let finished = Connection::open().and_then(|mut c| {
        match c.request(client, Command::Finish { id: id.clone(), exit_code: status.is_ok().then_some(exit_code.into()) }) {
            Err(e) if e.code == ErrorCode::SessionNotFound => c.request(client, Command::Status { id: Some(id.clone()) }),
            reply => reply,
        }
    });
    match finished {
        Ok(Reply::Session(Some(view))) if view.session.end_reason == Some(EndReason::ProcessExited) => eprintln!("✓ Sleep protection released"),
        _ => eprintln!("nevernap: sleep protection had already ended"),
    }
    if let Err(e) = status {
        eprintln!("nevernap: could not run {program}: {e}");
    }
    Ok(exit_code)
}

fn code(status: ExitStatus) -> u8 {
    #[cfg(unix)]
    if let Some(signal) = std::os::unix::process::ExitStatusExt::signal(&status) {
        return 128u8.wrapping_add(signal as u8);
    }
    status.code().map_or(1, |c| u8::try_from(c).unwrap_or(1))
}

#[cfg(unix)]
struct Signals {
    signals: Vec<(i32, tokio::signal::unix::Signal)>,
    interactive: bool,
}

#[cfg(unix)]
impl Signals {
    fn new() -> std::io::Result<Self> {
        use std::io::IsTerminal;
        use tokio::signal::unix::{SignalKind, signal};
        let kinds = [libc::SIGTERM, libc::SIGHUP, libc::SIGINT, libc::SIGQUIT, libc::SIGUSR1, libc::SIGUSR2];
        let signals = kinds.into_iter().map(|n| signal(SignalKind::from_raw(n)).map(|s| (n, s))).collect::<std::io::Result<_>>()?;
        Ok(Self { signals, interactive: std::io::stdin().is_terminal() })
    }

    async fn next(&mut self) -> i32 {
        loop {
            let number = std::future::poll_fn(|context| {
                for (number, signal) in &mut self.signals {
                    if signal.poll_recv(context).is_ready() {
                        return std::task::Poll::Ready(*number);
                    }
                }
                std::task::Poll::Pending
            })
            .await;
            if !(self.interactive && matches!(number, libc::SIGINT | libc::SIGQUIT)) {
                return number;
            }
        }
    }
}

#[cfg(unix)]
fn forward(child: &tokio::process::Child, signal: i32) {
    if let Some(pid) = child.id() {
        unsafe { libc::kill(pid as i32, signal) };
    }
}

#[cfg(windows)]
struct Signals(tokio::signal::windows::CtrlC, tokio::signal::windows::CtrlBreak);

#[cfg(windows)]
impl Signals {
    fn new() -> std::io::Result<Self> {
        Ok(Self(tokio::signal::windows::ctrl_c()?, tokio::signal::windows::ctrl_break()?))
    }
    async fn next(&mut self) {
        tokio::select! { _ = self.0.recv() => {}, _ = self.1.recv() => {} }
    }
}

#[cfg(windows)]
fn forward(_child: &tokio::process::Child, _signal: ()) {}
