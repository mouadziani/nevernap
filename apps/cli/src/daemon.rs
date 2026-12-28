use crate::watchdog::Guard;
use nevernap_core::engine::Engine;
use nevernap_core::store::Store;
use nevernap_core::*;
use nevernap_platform::Native;
use std::fs::File;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::{broadcast, oneshot};

const MAX_REQUEST: u64 = 64 * 1024;
const IDLE_EXIT: Duration = Duration::from_secs(60);

enum Message {
    Request(Client, Command, oneshot::Sender<Response>),
    ClientLeft,
}

#[derive(Clone)]
struct Hub {
    engine: Sender<Message>,
    events: broadcast::Sender<Event>,
    clients: Arc<AtomicUsize>,
}

pub fn run() -> Result<(), Error> {
    #[cfg(unix)]
    {
        close_inherited();
        unsafe { libc::setsid() };
    }
    let dir = paths::data_dir();
    paths::create_private_dir(&dir).map_err(Error::internal)?;
    let Some(_lock) = lock(&dir.join("daemon.lock"))? else { return Ok(()) };
    let mut engine = Engine::new(Native::new(), Store::open(&paths::database())?)?;

    let (sender, messages) = channel();
    let hub = Hub { engine: sender, events: broadcast::channel(64).0, clients: Arc::default() };
    let (ready, started) = channel();
    let server = hub.clone();
    std::thread::spawn(move || serve(server, ready));
    started.recv().map_err(Error::internal)??;
    log(&format!("started, version {VERSION}, resumed after a crash: {}", engine.restarts > 0));

    let mut guard = Guard::default();
    work(&mut engine, &messages, &hub, &mut guard);
    let result = engine.handle(&Client { source: Source::Cli, owner: None }, Command::Shutdown).map(drop);
    publish(&mut engine, &hub);
    guard.release();
    #[cfg(unix)]
    let _ = std::fs::remove_file(paths::endpoint());
    log("stopped");
    std::thread::sleep(Duration::from_millis(50));
    result
}

#[cfg(unix)]
fn close_inherited() {
    let open: Vec<i32> = std::fs::read_dir("/dev/fd").into_iter().flatten().flatten().filter_map(|e| e.file_name().to_str()?.parse().ok()).collect();
    for handle in open.into_iter().filter(|handle| *handle > 2) {
        unsafe { libc::close(handle) };
    }
}

fn work(engine: &mut Engine<Native>, messages: &Receiver<Message>, hub: &Hub, guard: &mut Guard) {
    let mut idle_since = Instant::now();
    loop {
        engine.watchdog = guard.update(engine.is_active());
        publish(engine, hub);
        let tick = engine.next_tick();
        let idle = tick.is_none() && hub.clients.load(Ordering::Relaxed) == 0;
        if !idle {
            idle_since = Instant::now();
        }
        let wait = if idle { Some(IDLE_EXIT.saturating_sub(idle_since.elapsed())) } else { tick };
        let message = match wait {
            Some(wait) => messages.recv_timeout(wait),
            None => messages.recv().map_err(RecvTimeoutError::from),
        };
        match message {
            Ok(Message::Request(client, command, reply)) => {
                if matches!(command, Command::Start(_)) {
                    engine.watchdog = guard.update(true);
                }
                let stop = matches!(command, Command::Shutdown);
                let result = engine.handle(&client, command);
                let stop = stop && result.is_ok();
                let _ = reply.send(result.into());
                if stop {
                    return;
                }
            }
            Ok(Message::ClientLeft) => {}
            Err(RecvTimeoutError::Timeout) if idle => return,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if engine.is_active() {
            engine.tick();
        }
    }
}

fn publish(engine: &mut Engine<Native>, hub: &Hub) {
    for event in engine.take_events() {
        if event.kind != EventKind::Changed {
            let session = event.session.as_ref().map(|v| format!(" {} {}", v.session.id, engine::label(&v.session.end_reason)));
            log(&format!("{}{}", engine::label(&event.kind), session.unwrap_or_default()));
        }
        let _ = hub.events.send(event);
    }
}

pub fn log(message: &str) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    eprintln!("{now} [{}] {message}", std::process::id());
}

pub fn lock(path: &std::path::Path) -> Result<Option<File>, Error> {
    let file = File::create(path).map_err(Error::internal)?;
    let start = Instant::now();
    while file.try_lock().is_err() {
        let user = Client { source: Source::Cli, owner: None };
        if client::Connection::open().and_then(|mut c| c.request(&user, Command::Ping)).is_ok() {
            return Ok(None);
        }
        if start.elapsed() > Duration::from_secs(3) {
            return Err(Error::new(ErrorCode::SessionConflict, "Another NeverNap background service does not respond."));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    Ok(Some(file))
}

fn serve(hub: Hub, ready: Sender<Result<(), Error>>) {
    let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(runtime) => runtime,
        Err(e) => return drop(ready.send(Err(Error::internal(e)))),
    };
    runtime.block_on(async {
        tokio::spawn(stop_on_signal(hub.clone()));
        if let Err(e) = accept(hub, &ready).await {
            log(&format!("could not listen: {e}"));
            let _ = ready.send(Err(Error::internal(e)));
        }
    });
}

async fn stop_on_signal(hub: Hub) {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let (Ok(mut terminate), Ok(mut interrupt)) = (signal(SignalKind::terminate()), signal(SignalKind::interrupt())) else { return };
        tokio::select! { _ = terminate.recv() => {}, _ = interrupt.recv() => {} }
    }
    #[cfg(windows)]
    if tokio::signal::ctrl_c().await.is_err() {
        return;
    }
    let (reply, _) = oneshot::channel();
    let _ = hub.engine.send(Message::Request(Client { source: Source::Cli, owner: None }, Command::Shutdown, reply));
}

#[cfg(unix)]
async fn accept(hub: Hub, ready: &Sender<Result<(), Error>>) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let path = paths::endpoint();
    if let Some(dir) = path.parent() {
        paths::create_private_dir(dir)?;
    }
    let _ = std::fs::remove_file(&path);
    let listener = tokio::net::UnixListener::bind(&path)?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
    let _ = ready.send(Ok(()));
    let me = unsafe { libc::getuid() };
    loop {
        let Ok((stream, _)) = listener.accept().await else {
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        };
        if stream.peer_cred().is_ok_and(|peer| peer.uid() == me) {
            tokio::spawn(converse(hub.clone(), stream));
        }
    }
}

#[cfg(windows)]
async fn accept(hub: Hub, ready: &Sender<Result<(), Error>>) -> std::io::Result<()> {
    use tokio::net::windows::named_pipe::ServerOptions;
    use windows_sys::Win32::Security::Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
    use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
    let sddl: Vec<u16> = "D:P(A;;GA;;;OW)".encode_utf16().chain([0]).collect();
    let mut descriptor = std::ptr::null_mut();
    if unsafe { ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.as_ptr(), SDDL_REVISION_1, &mut descriptor, std::ptr::null_mut()) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    let descriptor = descriptor as usize;
    let create = move |first: bool| {
        let mut attributes =
            SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: descriptor as *mut _, bInheritHandle: 0 };
        unsafe {
            ServerOptions::new()
                .first_pipe_instance(first)
                .reject_remote_clients(true)
                .create_with_security_attributes_raw(paths::endpoint(), (&raw mut attributes).cast())
        }
    };
    let mut pipe = create(true)?;
    let _ = ready.send(Ok(()));
    loop {
        pipe.connect().await?;
        let connected = std::mem::replace(&mut pipe, create(false)?);
        tokio::spawn(converse(hub.clone(), connected));
    }
}

async fn converse(hub: Hub, stream: impl AsyncRead + AsyncWrite) {
    hub.clients.fetch_add(1, Ordering::Relaxed);
    let _ = exchange(&hub, stream).await;
    hub.clients.fetch_sub(1, Ordering::Relaxed);
    let _ = hub.engine.send(Message::ClientLeft);
}

async fn exchange(hub: &Hub, stream: impl AsyncRead + AsyncWrite) -> std::io::Result<()> {
    let (reader, mut writer) = tokio::io::split(stream);
    let mut reader = BufReader::new(reader);
    loop {
        let mut line = vec![];
        if (&mut reader).take(MAX_REQUEST).read_until(b'\n', &mut line).await? == 0 {
            return Ok(());
        }
        let complete = line.ends_with(b"\n");
        let (response, subscribed) = match serde_json::from_slice::<Request>(&line) {
            Ok(request) if request.version != PROTOCOL_VERSION => (Err(Error::invalid("Unsupported protocol version.")).into(), None),
            Ok(request) => {
                let events = matches!(request.command, Command::Subscribe).then(|| hub.events.subscribe());
                let (reply, answer) = oneshot::channel();
                let _ = hub.engine.send(Message::Request(request.client, request.command, reply));
                let Ok(response) = answer.await else { return Ok(()) };
                let events = events.filter(|_| response.success);
                (response, events)
            }
            Err(e) => (Err(Error::invalid(format!("Malformed request: {e}"))).into(), None),
        };
        send(&mut writer, &response).await?;
        if !complete {
            return Ok(());
        }
        let Some(mut events) = subscribed else { continue };
        let mut rest = [0; 1];
        loop {
            let event = tokio::select! {
                event = events.recv() => event,
                _ = reader.read(&mut rest) => return Ok(()),
            };
            match event {
                Ok(event) => send(&mut writer, &event).await?,
                Err(broadcast::error::RecvError::Lagged(_)) => {
                    send(&mut writer, &Event { kind: EventKind::Changed, session: None, sleep_restored: false }).await?
                }
                Err(broadcast::error::RecvError::Closed) => return Ok(()),
            }
        }
    }
}

async fn send(writer: &mut (impl AsyncWrite + Unpin), value: &impl serde::Serialize) -> std::io::Result<()> {
    let mut line = serde_json::to_vec(value)?;
    line.push(b'\n');
    writer.write_all(&line).await?;
    writer.flush().await
}
