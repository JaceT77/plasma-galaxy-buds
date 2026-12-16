//! galaxybudsd: keeps a link to paired Galaxy Buds and serves their state on
//! the session bus as org.kde.GalaxyBuds1 (see service.rs).

mod bluez;
mod model;
mod protocol;
mod service;
mod settings;
mod notify;

use model::{Model, Status};
use protocol::{id, Decoder, Message};
use service::{BudsService, SharedRef};
use std::io;
use std::os::fd::{AsRawFd, OwnedFd};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::unix::AsyncFd;
use tokio::sync::{mpsc, Notify};
use tokio::time::{sleep, timeout};

struct Options {
    address: Option<String>,
    model: Option<Model>,
}

fn parse_args() -> Options {
    let mut opts = Options { address: None, model: None };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--address" => opts.address = args.next(),
            "--model" => {
                let v = args.next().unwrap_or_default();
                opts.model = Model::from_override(&v);
                if opts.model.is_none() {
                    eprintln!("unknown model {v:?}, e.g. \"buds2-pro\", \"buds4-pro\"");
                    std::process::exit(2);
                }
            }
            "-h" | "--help" => {
                println!("usage: galaxybudsd [--address AA:BB:CC:DD:EE:FF] [--model buds2-pro]\nLogging: RUST_LOG=debug");
                std::process::exit(0);
            }
            other => {
                eprintln!("unknown argument {other}");
                std::process::exit(2);
            }
        }
    }
    opts
}

const MIN_BACKOFF: Duration = Duration::from_secs(2);
const MAX_BACKOFF: Duration = Duration::from_secs(60);

/// Publishes which earbuds we found (or that there are none).
fn set_target(shared: &SharedRef, target: Option<&bluez::Candidate>) {
    let mut s = service::lock(shared);
    match target {
        Some(t) => {
            s.info.name = t.name.clone();
            s.info.address = t.address.clone();
            s.info.model = Some(t.model);
        }
        None => {
            s.info.name.clear();
            s.info.address.clear();
            s.info.model = None;
        }
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let opts = parse_args();

    let shared = service::new_shared();
    let changed = Arc::new(Notify::new());
    let session = zbus::connection::Builder::session()?
        .serve_at(service::OBJECT_PATH, BudsService { shared: shared.clone(), changed: changed.clone() })?
        .name(service::BUS_NAME)?
        .build()
        .await?;
    let iface = session
        .object_server()
        .interface::<_, BudsService>(service::OBJECT_PATH)
        .await?;
    tokio::spawn(service::publish_changes(iface, changed.clone()));

    let system = zbus::Connection::system().await?;
    let dbus = zbus::fdo::DBusProxy::new(&system).await?;
    let (fd_tx, mut fd_rx) = mpsc::channel(4);
    let release = Arc::new(Notify::new());
    log::info!("ready on {}", service::BUS_NAME);

    let main_loop = async {
        // Unique bus name of the bluetoothd our profiles are registered with.
        // When BlueZ restarts the registration is gone and has to be redone.
        let mut registered_with: Option<String> = None;
        let mut last_error = String::new();
        let mut backoff = MIN_BACKOFF;
        loop {
            let owner = dbus
                .get_name_owner(zbus::names::BusName::try_from("org.bluez").expect("valid name"))
                .await
                .ok()
                .map(|o| o.to_string());
            let Some(owner) = owner else {
                if registered_with.take().is_some() || last_error != "no-bluez" {
                    log::warn!("BlueZ is not running; waiting for it");
                    last_error = "no-bluez".into();
                }
                set_target(&shared, None);
                changed.notify_one();
                sleep(Duration::from_secs(5)).await;
                continue;
            };
            if registered_with.as_deref() != Some(owner.as_str()) {
                match bluez::register_profiles(&system, fd_tx.clone(), release.clone()).await {
                    Ok(()) => {
                        log::info!("registered SPP profiles with BlueZ ({owner})");
                        registered_with = Some(owner);
                    }
                    Err(e) => {
                        log::warn!("registering profiles with BlueZ failed: {e}");
                        sleep(Duration::from_secs(5)).await;
                        continue;
                    }
                }
            }

            let target = match bluez::find_buds(&system, opts.address.as_deref(), opts.model).await {
                Ok(list) => list.into_iter().next(),
                Err(e) => {
                    log::warn!("cannot list Bluetooth devices: {e}");
                    None
                }
            };
            set_target(&shared, target.as_ref());
            changed.notify_one();

            let Some(t) = target.filter(|t| t.connected) else {
                backoff = MIN_BACKOFF;
                sleep(Duration::from_secs(3)).await;
                continue;
            };

            while fd_rx.try_recv().is_ok() {}
            log::info!("connecting to {} ({}, {})", t.name, t.model.display_name(), t.address);
            let conn = match timeout(Duration::from_secs(20), bluez::connect_profile(&system, &t.path, t.model.service_uuid())).await {
                Ok(Ok(())) => timeout(Duration::from_secs(10), fd_rx.recv()).await.ok().flatten(),
                Ok(Err(e)) => {
                    let msg = e.to_string();
                    if msg != last_error {
                        log::warn!("ConnectProfile failed: {msg}");
                        last_error = msg;
                    }
                    None
                }
                Err(_) => {
                    log::warn!("ConnectProfile timed out");
                    None
                }
            };
            match conn {
                Some(c) if c.device == t.path => {
                    last_error.clear();
                    let started = std::time::Instant::now();
                    if let Err(e) = run_session(c.fd, &t.name, t.model, &shared, &changed, &release, &session).await {
                        log::info!("link closed: {e}");
                    }
                    // A session that held for a while was healthy: retry quickly.
                    if started.elapsed() > Duration::from_secs(30) {
                        backoff = MIN_BACKOFF;
                    }
                }
                Some(c) => log::warn!("got socket for unexpected device {}", c.device.as_str()),
                None => log::debug!("no socket from BlueZ"),
            }
            log::debug!("retrying in {}s", backoff.as_secs());
            sleep(backoff).await;
            backoff = (backoff * 2).min(MAX_BACKOFF);
        }
    };

    tokio::select! {
        _ = main_loop => {}
        _ = tokio::signal::ctrl_c() => log::info!("exiting"),
    }
    Ok(())
}

/// Talks to the earbuds until the socket closes.
async fn run_session(
    fd: OwnedFd,
    name: &str,
    model: Model,
    shared: &SharedRef,
    changed: &Notify,
    release: &Notify,
    session_bus: &zbus::Connection,
) -> io::Result<()> {
    set_nonblocking(&fd)?;
    // A stale request from an earlier link must not close this one.
    let _ = tokio::time::timeout(Duration::ZERO, release.notified()).await;
    // SAFETY: we own the fd and keep it registered until it is dropped.
    let fd = unsafe { AsyncFd::register(fd) }?;
    let (tx, mut rx) = mpsc::unbounded_channel::<Message>();
    {
        let mut s = service::lock(shared);
        s.tx = Some(tx.clone());
        s.info.connected = true;
        s.info.status = Status::unknown();
    }
    changed.notify_one();

    let result = async {
        let mut decoder = Decoder::default();
        let mut buf = [0u8; 2048];
        let mut greeted = false;
        let mut low = notify::LowBattery::default();
        loop {
            tokio::select! {
                _ = release.notified() => {
                    return Err(io::Error::new(io::ErrorKind::ConnectionAborted, "BlueZ requested disconnection"));
                }
                Some(msg) = rx.recv() => {
                    log::debug!("-> id {} {:02x?}", msg.id, msg.payload);
                    write_all(&fd, &msg.encode()).await?;
                }
                n = read_some(&fd, &mut buf) => {
                    let n = n?;
                    if n == 0 {
                        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "earbuds closed the connection"));
                    }
                    for msg in decoder.push(&buf[..n]) {
                        if matches!(msg.id, 242 | 244 | 33) { log::trace!("<- id {} {:02x?}", msg.id, msg.payload); } else { log::debug!("<- id {} {:02x?}", msg.id, msg.payload); }
                        let applied = {
                            let mut s = service::lock(shared);
                            if msg.id == id::EXTENDED_STATUS_UPDATED {
                                s.info.settings.parse(model, &msg.payload);
                            }
                            s.info.status.apply(model, &msg)
                        };
                        if applied {
                            changed.notify_one();
                            let status = service::lock(shared).info.status.clone();
                            for (side, pct) in low.check(&status) {
                                notify::low_battery(session_bus, name, side, pct);
                            }
                        }
                        // The official app introduces itself after the first full status.
                        if msg.id == id::EXTENDED_STATUS_UPDATED && !greeted {
                            greeted = true;
                            let _ = tx.send(Message::new(id::MANAGER_INFO, [1, 1, 34]));
                        }
                    }
                }
            }
        }
    }
    .await;

    {
        let mut s = service::lock(shared);
        s.tx = None;
        s.info.connected = false;
        s.info.status = Status::unknown();
        s.info.settings = Default::default();
    }
    changed.notify_one();
    result
}

fn set_nonblocking(fd: &OwnedFd) -> io::Result<()> {
    let raw = fd.as_raw_fd();
    let flags = unsafe { libc::fcntl(raw, libc::F_GETFL) };
    if flags < 0 || unsafe { libc::fcntl(raw, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

async fn read_some(fd: &AsyncFd<OwnedFd>, buf: &mut [u8]) -> io::Result<usize> {
    loop {
        let mut guard = fd.readable().await?;
        match guard.try_io(|inner| {
            let n = unsafe { libc::read(inner.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) };
            if n < 0 { Err(io::Error::last_os_error()) } else { Ok(n as usize) }
        }) {
            Ok(r) => return r,
            Err(_would_block) => continue,
        }
    }
}

async fn write_all(fd: &AsyncFd<OwnedFd>, mut data: &[u8]) -> io::Result<()> {
    while !data.is_empty() {
        let mut guard = fd.writable().await?;
        match guard.try_io(|inner| {
            let n = unsafe { libc::write(inner.as_raw_fd(), data.as_ptr().cast(), data.len()) };
            if n < 0 { Err(io::Error::last_os_error()) } else { Ok(n as usize) }
        }) {
            Ok(Ok(0)) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(Ok(n)) => data = &data[n..],
            Ok(Err(e)) => return Err(e),
            Err(_would_block) => continue,
        }
    }
    Ok(())
}
