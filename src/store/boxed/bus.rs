//! The filtered session bus the box of an app in Apps is given.

use std::io::{BufRead, Read};
use std::os::fd::{AsRawFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::common::system_programs::{DBUS_PROXY, SYSTEMD_RUN};

pub const NOTIFICATIONS: &str = "org.freedesktop.Notifications";

pub const NOTIFY_PATH: &str = "/org/freedesktop/Notifications";
const NOTIFY_CALLS: [&str; 4] = ["Notify", "CloseNotification", "GetCapabilities", "GetServerInformation"];

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
const PORTAL_CALLS: [&str; 5] = ["org.freedesktop.portal.FileChooser.*", "org.freedesktop.DBus.Properties.Get", "org.freedesktop.portal.Settings.Read",
                                 "org.freedesktop.portal.Settings.ReadAll", "org.freedesktop.portal.Settings.ReadOne"];

pub const WATCHER: &str = crate::ring::sni::WATCHER;

const ITEM_FAMILIES: [&str; 2] = ["org.kde.StatusNotifierItem", "org.freedesktop.StatusNotifierItem"];
const ITEM_NUMBERS: u32 = 4;
const BAND_FIRST: u32 = 64;
const BAND_PIDS: u32 = 64;
const BANDS: u32 = 15;

pub struct Band {
    n: u32,
    _lock: std::fs::File,
}

impl Band {
    pub fn take(dir: &Path) -> Option<Band> {
        use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
        std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir).ok()?;
        (0..BANDS).find_map(|n| {
            let lock = std::fs::OpenOptions::new().read(true).write(true).create(true).mode(0o600)
                .custom_flags(libc::O_NOFOLLOW).open(dir.join(n.to_string())).ok()?;
            // SAFETY: flock only takes or refuses the lock on the descriptor it is given.
            (unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0).then_some(Band { n, _lock: lock })
        })
    }

    pub fn pids(&self) -> std::ops::RangeInclusive<u32> {
        let first = BAND_FIRST + self.n * BAND_PIDS;
        first..=first + BAND_PIDS - 1
    }
}

const READY_MS: i32 = 5000;

const SOON: Duration = Duration::from_secs(5);
const LINE_MOST: u64 = 1024;
const PLAYER: &str = "org.mpris.";

#[derive(Debug, Default, PartialEq)]
pub struct Heard {
    first: Option<Instant>,
    refused: Option<String>,
}

impl Heard {
    pub fn needs(self, code: i32, ended: Instant) -> Option<String> {
        let soon = ended.saturating_duration_since(self.first?) <= SOON;
        self.refused.filter(|_| soon && (1..128).contains(&code))
    }
}

fn refused_name(line: &str) -> Option<&str> {
    let (name, policy) = line.strip_prefix("Filtering message due to arg0 ")?.split_once(", policy: ")?;
    let own = policy.trim_end().ends_with("(required 3)") && super::names::well_formed(name);
    (own && !name.starts_with(PLAYER) && !ITEM_FAMILIES.iter().any(|f| name.starts_with(f))).then_some(name)
}

fn hear(mut log: impl BufRead, now: impl Fn() -> Instant) -> Heard {
    let (mut heard, mut line) = (Heard::default(), Vec::new());
    loop {
        line.clear();
        if !matches!((&mut log).take(LINE_MOST).read_until(b'\n', &mut line), Ok(1..)) {
            return heard;
        }
        heard.first.get_or_insert_with(&now);
        if let Some(name) = std::str::from_utf8(&line).ok().and_then(refused_name) {
            heard.refused = Some(name.to_string());
        }
    }
}

pub struct Bus {
    child: Child,
    _alive: OwnedFd,
    log: Option<JoinHandle<Heard>>,
    socket: PathBuf,
    name: Option<String>,
}

impl Bus {
    pub fn start(run: &Path, band: Option<&Band>, (app_id, name): (&str, Option<&str>), own: &[String]) -> Result<Bus, String> {
        let address = session_address(std::env::var("DBUS_SESSION_BUS_ADDRESS").ok().as_deref())?;
        let socket = run.join("bus");
        if let Some(name) = name.filter(|_| Path::new(&scoped_by()).is_file()) {
            let unit = format!("--unit={}", super::docs::scope(name, std::process::id()));
            let scope = [&scoped_by(), "--user", "--scope", "--quiet", "--collect", &unit, "--", DBUS_PROXY].map(String::from);
            match launch(&scope, &address, &socket, band.map(Band::pids), own) {
                Ok((child, alive, log)) => return Ok(Bus { child, _alive: alive, log: Some(log), socket, name: Some(name.to_string()) }),
                Err(why) => eprintln!("trindle-boxed: {app_id}: the bus in a scope of its own: {why}; files picked outside its folders cannot be handed in"),
            }
        }
        Bus::start_at(Some(&address), run, band, own)
    }

    pub(super) fn start_at(address: Option<&str>, run: &Path, band: Option<&Band>, own: &[String]) -> Result<Bus, String> {
        let socket = run.join("bus");
        let (child, alive, log) = launch(&[DBUS_PROXY.into()], &session_address(address)?, &socket, band.map(Band::pids), own)?;
        Ok(Bus { child, _alive: alive, log: Some(log), socket, name: None })
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn socket(&self) -> String {
        self.socket.to_string_lossy().into_owned()
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    pub fn end(mut self) -> Heard {
        self.stop();
        self.log.take().and_then(|log| log.join().ok()).unwrap_or_default()
    }

    fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Bus {
    fn drop(&mut self) {
        self.stop();
    }
}

fn session_address(var: Option<&str>) -> Result<String, String> {
    let rest = var.and_then(|v| v.strip_prefix("unix:path=")).ok_or("the session's bus is not on a socket file")?;
    let path = rest.split(',').next().unwrap_or_default();
    if !path.starts_with('/') || path.contains(['%', ';']) {
        return Err("the session's bus address is not a plain path".into());
    }
    use std::os::unix::fs::FileTypeExt;
    if !std::fs::metadata(path).is_ok_and(|m| m.file_type().is_socket()) {
        return Err(format!("{path} is not a socket"));
    }
    Ok(format!("unix:path={path}"))
}

fn scoped_by() -> String {
    #[cfg(test)]
    if let Ok(named) = std::env::var(TEST_SCOPES) {
        return named;
    }
    SYSTEMD_RUN.into()
}

#[cfg(test)]
pub(super) const TEST_SCOPES: &str = "TRINDLE_TEST_SYSTEMD_RUN";

fn launch(command: &[String], address: &str, socket: &Path, pids: Option<std::ops::RangeInclusive<u32>>, own: &[String]) -> Result<(Child, OwnedFd, JoinHandle<Heard>), String> {
    let (program, before) = command.split_first().ok_or("no program")?;
    let (alive, theirs) = crate::store::secctx::close_pipe().ok_or("no pipe could be made")?;
    crate::store::secctx::keep_across_exec(&theirs);
    let child = Command::new(program).args(before).args(proxy_args(address, socket, theirs.as_raw_fd(), pids, own)).arg("--log")
        .stdin(Stdio::null()).stdout(Stdio::piped()).spawn()
        .map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { format!("{program} is not installed") } else { format!("{program}: {e}") })?;
    drop(theirs);
    let mut child = child;
    match ready(&alive) {
        Ok(()) => {
            let log = std::io::BufReader::new(child.stdout.take().ok_or("no pipe could be made")?);
            Ok((child, alive, std::thread::spawn(move || hear(log, Instant::now))))
        }
        Err(why) => {
            let _ = child.kill();
            let _ = child.wait();
            Err(format!("{program} {why}"))
        }
    }
}

fn ready(fd: &OwnedFd) -> Result<(), &'static str> {
    let mut p = libc::pollfd { fd: fd.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    // SAFETY: poll reads and writes the one pollfd it is given.
    if unsafe { libc::poll(&mut p, 1, READY_MS) } <= 0 {
        return Err("did not start in time");
    }
    let mut byte = 0u8;
    // SAFETY: read writes at most one byte into the one it is given.
    match unsafe { libc::read(fd.as_raw_fd(), (&mut byte as *mut u8).cast(), 1) } {
        1 => Ok(()),
        _ => Err("ended as it started"),
    }
}

pub fn proxy_args(address: &str, socket: &Path, fd: i32, pids: Option<std::ops::RangeInclusive<u32>>, own: &[String]) -> Vec<String> {
    let mut a = vec![format!("--fd={fd}"), address.to_string(), socket.to_string_lossy().into_owned(), "--filter".into()];
    a.extend(NOTIFY_CALLS.iter().map(|m| format!("--call={NOTIFICATIONS}={NOTIFICATIONS}.{m}@{NOTIFY_PATH}")));
    a.push(format!("--broadcast={NOTIFICATIONS}={NOTIFICATIONS}.*@{NOTIFY_PATH}"));
    a.push(format!("--talk={WATCHER}"));
    a.extend(PORTAL_CALLS.iter().map(|m| format!("--call={PORTAL}={m}@{PORTAL_PATH}")));
    a.push(format!("--call={PORTAL}=org.freedesktop.portal.Request.Close@{PORTAL_PATH}/request/*"));
    a.push(format!("--broadcast={PORTAL}=org.freedesktop.portal.Request.Response@{PORTAL_PATH}/request/*"));
    a.push(format!("--broadcast={PORTAL}=org.freedesktop.portal.Settings.SettingChanged@{PORTAL_PATH}"));
    a.extend(own.iter().map(|name| format!("--own={name}")));
    for pid in pids.into_iter().flatten() {
        for family in ITEM_FAMILIES {
            a.extend((1..=ITEM_NUMBERS).map(|n| format!("--own={family}-{pid}-{n}")));
        }
    }
    a
}

#[path = "bus_tests.rs"]
#[cfg(test)]
mod bus_tests;
