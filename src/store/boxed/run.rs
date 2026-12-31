//! Running a command in its box, and what is made for it to start.

use crate::toolkit::t;
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::path::{Path, PathBuf};
use std::process::Command;
use crate::store::parts;
use crate::common::float_socket;
use crate::common::x11_rooms::{self};
use super::mic::Asks;
use super::bus::{Band, Bus};
use super::names::{self, Held};
use super::walls::{ALSA_PULSE, Gates, engine_for, real_dir, sys_args, walls};
use super::x11::{XNext, own_x11, tell, tell_would_not_start, x_next};

pub fn run_boxed(at: &Path, app_id: &str, allowed: &[String], command: &[String]) -> i32 {
    run_boxed_extra(at, app_id, allowed, &[], command)
}

pub fn run_boxed_extra(at: &Path, app_id: &str, allowed: &[String], extra: &[String], command: &[String]) -> i32 {
    run_boxed_loop((at, None), app_id, allowed, (extra, &[]), command, Desk::Window)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Desk {
    None,
    Window,
    WindowAndBus,
}

pub fn run_boxed_handed(at: &Path, app_id: &str, allowed: &[String], handed: (&[String], &[RawFd]), command: &[String], desk: Desk) -> i32 {
    run_boxed_running(at, app_id, allowed, handed, command, desk, None)
}

pub fn run_boxed_running(at: &Path, app_id: &str, allowed: &[String], (extra, lent): (&[String], &[RawFd]), command: &[String], desk: Desk,
                         running: Option<super::mic::Running>) -> i32 {
    let allowed = super::mic::before(allowed.to_vec());
    let asks = super::mic::Asks::of(at, app_id, running);
    run_boxed_loop((at, Some(&asks)), app_id, &allowed, (extra, lent), command, desk)
}

pub(super) struct Lent<'a>(&'a [RawFd]);

impl<'a> Lent<'a> {
    pub(super) fn new(fds: &'a [RawFd]) -> Lent<'a> {
        for fd in fds {
            on_exec(*fd, false);
        }
        Lent(fds)
    }
}

impl Drop for Lent<'_> {
    fn drop(&mut self) {
        for fd in self.0 {
            on_exec(*fd, true);
        }
    }
}

fn on_exec(fd: RawFd, close: bool) {
    // SAFETY: F_GETFD/F_SETFD only change the descriptor's close-on-exec flag.
    unsafe {
        let flags = libc::fcntl(fd, libc::F_GETFD);
        if flags >= 0 {
            libc::fcntl(fd, libc::F_SETFD, if close { flags | libc::FD_CLOEXEC } else { flags & !libc::FD_CLOEXEC });
        }
    }
}

fn run_boxed_loop(at: (&Path, Option<&Asks>), app_id: &str, allowed: &[String], extra: (&[String], &[RawFd]), command: &[String], desk: Desk) -> i32 {
    let (mut tries, mut needs) = (0, None);
    loop {
        tries += 1;
        let ended = run_boxed_once(at, app_id, allowed, extra, command, desk, needs.as_deref());
        let code = ended.code;
        match x_next(ended.told, tries) {
            XNext::Done if tries == 1 && ended.needs.is_some() => {
                needs = ended.needs;
                eprintln!("trindle-boxed: {app_id}: it ended when refused its name on the bus; starting it again");
            }
            XNext::Done => return code,
            XNext::Again => eprintln!("trindle-boxed: {app_id}: its Xwayland ended under it; starting it again"),
            XNext::Say => {
                tell_would_not_start(app_id);
                return code;
            }
        }
    }
}

fn no_bus(app_id: &str, why: &str) {
    eprintln!("trindle-boxed: {app_id}: no session bus: {why}");
    super::x11::tell_once_a_login(&format!("{app_id}.bus"), &t!("store-boxed-no-bus", app = app_id), t!("store-boxed-no-bus-why"));
}

struct Ended {
    code: i32,
    told: Option<x11_rooms::Told>,
    needs: Option<String>,
}

impl Ended {
    const NOT_STARTED: Ended = Ended { code: 1, told: None, needs: None };
}

fn run_boxed_once((at, asks): (&Path, Option<&Asks>), app_id: &str, allowed: &[String], (extra, lent): (&[String], &[RawFd]), command: &[String], desk: Desk, needs: Option<&str>) -> Ended {
    let bus = desk == Desk::WindowAndBus;
    let has = |k: &str| allowed.iter().any(|w| w == k);
    let Some(folder) = RunFolder::make(app_id) else { return Ended::NOT_STARTED };
    let run = folder.0.clone();
    let mut start = Start { gates: Gates { mounts: super::layers::mounted(), sys: sys_args(), extra: extra.to_vec(), ..Gates::default() }, keep: Vec::new() };
    let own = own_program(app_id);
    let band = if bus && own.is_some() { lend_band(app_id) } else { None };
    let bus = if bus { box_bus(at, &run, band.as_ref(), app_id, needs) } else { None };
    let _held = bus.as_ref().and_then(|b| Held::keep(&held_boxes(), b.pid(), app_id)
        .map_err(|e| eprintln!("trindle-boxed: {app_id}: a second window of it cannot be told from another program: {e}")).ok());
    start.gates.bus = bus.as_ref().map(Bus::socket);
    start.gates.docs = bus.as_ref().and_then(Bus::name).and_then(|name| super::docs::ready_view(app_id, &crate::store::pulse_guard::runtime_dir(), name));
    if let Some(own) = own.as_deref().filter(|_| asks.is_some() && desk != Desk::None) {
        start.links((at, &run), app_id, allowed, own);
    }
    start.gates.starter = starter(at, own, band.as_ref().filter(|_| bus.is_some()), start.gates.links.is_some() || start.gates.again.is_some());
    if desk != Desk::None && start.own_wayland(&run, app_id, allowed).is_none() {
        return Ended::NOT_STARTED;
    }
    if desk != Desk::None {
        start.gtk3_settings(at, &run, app_id);
    }
    let _copied = if has("copied") { crate::store::copied_guard::start(&run, app_id, at) } else { None };
    start.gates.copied = _copied.as_ref().map(|g| g.socket());
    start.gates.float = has(crate::plugins::FLOAT).then(|| float_socket::ensure_folder(app_id)).flatten().map(|p| p.to_string_lossy().into_owned());
    if has("sound") || has("microphone") {
        start.sound_guard((at, &run), app_id, asks);
        start.alsa_settings(&run);
    }
    let (x11, x11_held) = if has("x11") { own_x11(app_id) } else { (None, None) };
    start.gates.x11 = x11;
    if start.call_filter(app_id).is_none() {
        return Ended::NOT_STARTED;
    }
    if has(crate::store::cameras::CAMERA) {
        start.gates.cameras = crate::store::cameras::args();
    }
    if has(crate::plugins::USB_DEVICES) {
        start.gates.usb = crate::store::usb_devices::args();
    }
    if has(crate::plugins::ACCESSIBILITY) && at.parent().is_some_and(|f| crate::common::own_hands::is_screen_reader_in(f, app_id)) {
        let runtime = crate::store::pulse_guard::runtime_dir();
        use crate::store::accessibility as a;
        start.gates.a11y = a::bus_socket(&runtime).zip(a::keys_folder(&runtime)).zip(a::voice_folder(&runtime)).map(|((b, k), v)| (b, k, v));
    }
    let _lent = Lent::new(lent);
    let room = home_room(app_id, allowed, &start.gates, &run);
    start.gates.home_room = room.as_ref().map(|r| r.ids());
    let _in_use = in_use_rows(app_id, allowed, room.is_some(), !start.gates.usb.is_empty());
    let code = start.launch(room, app_id, (at, allowed, command));
    let ended = std::time::Instant::now();
    Ended { code, told: x11_held.as_ref().and_then(|h| h.told(code)), needs: bus.and_then(|b| b.end().needs(code, ended)) }
}

fn box_bus(at: &Path, run: &Path, band: Option<&Band>, app_id: &str, needs: Option<&str>) -> Option<Bus> {
    let mut wanted = names::wanted(at);
    wanted.launchers.extend(needs.map(str::to_string));
    let own = if wanted == names::Wanted::default() { Ok(Vec::new()) } else {
        names::bus().and_then(|bus| names::may_own(&wanted, app_id, &names::Places::here(at), &bus, &held_boxes()))
    };
    let name = super::docs::own_name(at).map_err(|e| {
        eprintln!("trindle-boxed: {app_id}: its name for the desktop portal: {e}; files picked outside its folders cannot be handed in");
    }).ok();
    let (bus, own) = own.and_then(|own| Ok((Bus::start(run, band, (app_id, name.as_deref()), &own)?, own))).map_err(|why| no_bus(app_id, &why)).ok()?;
    names::keep_given(at, &own);
    Some(bus)
}

fn held_boxes() -> PathBuf {
    boxed_runs().join("named")
}

pub(super) fn own_program(app_id: &str) -> Option<String> {
    let exe = std::env::current_exe().ok().map(|e| e.to_string_lossy().trim_end_matches(" (deleted)").to_string());
    let Some(exe) = exe.filter(|e| Path::new(e).is_file()) else {
        eprintln!("trindle-boxed: {app_id}: Trindle's own program cannot be found, so it has no tray icon and no lists of its own");
        return None;
    };
    Some(exe)
}

fn starter(at: &Path, own: Option<String>, band: Option<&Band>, links: bool) -> Option<(super::start::Host, u32)> {
    let first = band.map(|b| *b.pids().start());
    own.filter(|_| links || first.is_some() || !super::lists::asked(&at.join("files")).is_empty())
        .map(|exe| (super::start::Host::now(exe), first.unwrap_or(0)))
}

fn lend_band(app_id: &str) -> Option<Band> {
    let Some(band) = Band::take(&boxed_runs().join(BANDS_AT)) else {
        eprintln!("trindle-boxed: {app_id}: too many boxes are running for another tray icon");
        return None;
    };
    Some(band)
}

const BANDS_AT: &str = "bands";

pub(crate) fn boxed_runs() -> PathBuf {
    crate::store::pulse_guard::runtime_dir().join("trindle-boxed")
}

static LIVE: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

pub(super) struct RunFolder(pub(super) PathBuf);

impl RunFolder {
    pub(super) fn make(app_id: &str) -> Option<RunFolder> {
        RunFolder::make_in(&boxed_runs(), app_id)
    }

    pub(super) fn make_in(base: &Path, app_id: &str) -> Option<RunFolder> {
        sweep(base, |pid| Path::new(&format!("/proc/{pid}")).exists());
        let run = run_in(base, app_id, std::process::id());
        let _ = std::fs::remove_dir_all(&run);
        if let Err(e) = std::fs::create_dir_all(&run) {
            eprintln!("trindle-boxed: {}: {e}", run.display());
            return None;
        }
        clean_on_stop();
        LIVE.lock().unwrap_or_else(|e| e.into_inner()).push(run.clone());
        Some(RunFolder(run))
    }
}

impl Drop for RunFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
        LIVE.lock().unwrap_or_else(|e| e.into_inner()).retain(|p| *p != self.0);
    }
}

fn run_in(base: &Path, app_id: &str, pid: u32) -> PathBuf {
    let short: String = app_id.chars().take(24).collect();
    base.join(format!("{short}-{pid}"))
}

pub(super) fn is_run_of(name: &str, app_id: &str) -> bool {
    name.rsplit_once('-').and_then(|(_, pid)| pid.parse().ok()).is_some_and(|pid| run_in(Path::new(""), app_id, pid) == Path::new(name))
}

const GUARDING: &str = "guarding";

pub(crate) fn guard_sees(base: &Path, app_id: &str, pid: u32, wait: std::time::Duration) -> Option<[bool; 2]> {
    crate::store::pulse_guard::seen_by(&run_in(base, app_id, pid).join(GUARDING), wait)
}

pub(super) fn sweep(base: &Path, alive: impl Fn(u32) -> bool) {
    for e in std::fs::read_dir(base).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Some(pid) = name.rsplit_once('-').and_then(|(_, p)| p.parse::<u32>().ok()) else { continue };
        if !alive(pid) && real_dir(&e.path()) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

const STOPS: [i32; 3] = [libc::SIGTERM, libc::SIGINT, libc::SIGHUP];

static STOPPED: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

extern "C" fn on_stop(sig: libc::c_int) {
    let byte = sig as u8;
    // SAFETY: write is async-signal-safe and writes the one byte it is given.
    unsafe { libc::write(STOPPED.load(std::sync::atomic::Ordering::Relaxed), (&byte as *const u8).cast(), 1) };
}

fn clean_on_stop() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let Some((read, write)) = crate::store::secctx::close_pipe() else { return };
        STOPPED.store(std::os::fd::IntoRawFd::into_raw_fd(write), std::sync::atomic::Ordering::Relaxed);
        std::thread::spawn(move || {
            let mut byte = [0u8];
            if !matches!(std::io::Read::read(&mut std::fs::File::from(read), &mut byte), Ok(1)) {
                return;
            }
            for run in LIVE.lock().unwrap_or_else(|e| e.into_inner()).iter() {
                let _ = std::fs::remove_dir_all(run);
            }
            let sig = libc::c_int::from(byte[0]);
            // SAFETY: puts the signal's own ending back and sends it to this process.
            unsafe {
                libc::signal(sig, libc::SIG_DFL);
                libc::raise(sig);
            }
        });
        for sig in STOPS {
            // SAFETY: the handler only writes one byte to a pipe.
            unsafe { libc::signal(sig, on_stop as *const () as libc::sighandler_t) };
        }
    });
}

struct Start {
    gates: Gates,
    keep: Vec<OwnedFd>,
}

impl Start {
    fn own_wayland(&mut self, run: &Path, app_id: &str, allowed: &[String]) -> Option<()> {
        let base = crate::store::pulse_guard::runtime_dir();
        let plain = std::env::var("WAYLAND_DISPLAY").ok().filter(|w| !w.is_empty())
            .map(|w| if w.starts_with('/') { w } else { base.join(w).to_string_lossy().into_owned() });
        self.gates.wayland = match plain {
            Some(_) if !allowed.iter().any(|w| w == "screen") => match crate::store::secctx::close_pipe() {
                Some((read, write)) => {
                    let socket = crate::store::secctx::socket_in(run);
                    match crate::store::secctx::listen(&socket, app_id, engine_for(allowed), &read) {
                        Ok(()) => {
                            crate::store::secctx::keep_across_exec(&write);
                            self.gates.sync = Some(write.as_raw_fd());
                            self.keep.push(write);
                            Some(socket.to_string_lossy().into_owned())
                        }
                        Err(e) => {
                            eprintln!("trindle-boxed: {app_id}: {e}; it does not start without its own socket");
                            return None;
                        }
                    }
                }
                None => {
                    eprintln!("trindle-boxed: {app_id}: no pipe for its own socket; it does not start");
                    return None;
                }
            },
            other => other,
        };
        Some(())
    }

    fn gtk3_settings(&mut self, at: &Path, run: &Path, app_id: &str) {
        let to = run.join("gtk3");
        match crate::common::gtk_look::dark_for_box(&at.join("files"), &to, crate::common::style::kept_light()) {
            Ok(made) => self.gates.gtk3 = made.then(|| to.to_string_lossy().into_owned()),
            Err(e) => eprintln!("trindle-boxed: {app_id}: it is not told the desktop is dark: {e}"),
        }
    }

    fn links(&mut self, (at, run): (&Path, &Path), app_id: &str, allowed: &[String], own: &str) {
        let (road, kinds) = (run.join("links"), super::link_opener::kinds_not_of(at));
        if let Err(e) = super::link_road::put_list(&at.join("home"), &kinds) {
            eprintln!("trindle-boxed: {app_id}: a program in its box may open its links: {e}");
        }
        let (name, icons) = super::opening::face_at(at, app_id);
        let who = super::links::Who { app_id: app_id.to_string(), at: at.to_path_buf(), name, icons, network: allowed.iter().any(|a| a == "network") };
        match super::link_road::make(&road, &super::start::Host::now(own.to_string()), &kinds).and_then(|()| super::links::start(&road, who)) {
            Ok(()) => self.gates.links = Some(road.to_string_lossy().into_owned()),
            Err(e) => eprintln!("trindle-boxed: {app_id}: its links do not open: {e}"),
        }
        match super::again::listen(run, app_id, allowed) {
            Ok(end) => {
                crate::store::secctx::keep_across_exec(&end);
                self.gates.again = Some(end.as_raw_fd());
                self.keep.push(end);
            }
            Err(e) => eprintln!("trindle-boxed: {app_id}: a link does not reach it while it runs: {e}"),
        }
    }

    fn alsa_settings(&mut self, run: &Path) {
        let conf = run.join("asound.conf");
        if std::fs::write(&conf, ALSA_PULSE).is_ok() {
            self.gates.alsa = Some(conf.to_string_lossy().into_owned());
        }
    }

    fn sound_guard(&mut self, (at, run): (&Path, &Path), app_id: &str, asks: Option<&Asks>) {
        let guard = run.join("pulse-guard");
        match std::os::unix::net::UnixListener::bind(&guard) {
            Ok(listener) => {
                let real = crate::store::pulse_guard::real_socket();
                let mut mic = asks.map_or_else(|| {
                    let name = crate::plugins::find(app_id).map_or_else(|| app_id.to_string(), |p| p.name);
                    let id = app_id.to_string();
                    crate::store::pulse_guard::Mic::standing(name, Box::new(move || crate::plugins::may_record(&id)))
                }, Asks::mic);
                let (kept, plugin) = (at.to_path_buf(), asks.is_none().then(|| app_id.to_string()));
                mic.plays = Box::new(move || match &plugin {
                    Some(id) => crate::plugins::may_play(id),
                    None => super::plays(&kept),
                });
                let asked = asks.is_none().then(|| std::os::unix::net::UnixListener::bind(run.join(GUARDING)).ok()).flatten();
                std::thread::spawn(move || crate::store::pulse_guard::serve(listener, asked, real, mic));
                self.gates.pulse = Some(guard.to_string_lossy().into_owned());
            }
            Err(e) => eprintln!("trindle-boxed: {app_id}: no sound: {e}"),
        }
    }

    fn call_filter(&mut self, app_id: &str) -> Option<()> {
        match crate::common::seccomp::memfd() {
            Some(fd) => {
                self.gates.seccomp = Some(fd.as_raw_fd());
                self.keep.push(fd);
                Some(())
            }
            None => {
                eprintln!("trindle-boxed: {app_id}: the system call filter could not be made; it does not start");
                None
            }
        }
    }

    fn launch(self, room: Option<crate::store::home_net::Room>, app_id: &str, what: (&Path, &[String], &[String])) -> i32 {
        let Start { mut gates, keep } = self;
        let (at, allowed, command) = what;
        match room {
            Some(room) => {
                let mut argv = vec![crate::common::system_programs::BWRAP.to_string()];
                argv.extend(walls(at, allowed, &gates, command));
                let out = room.run(&argv);
                if out.started {
                    drop(keep);
                    out.code
                } else {
                    tell_home_network_off(app_id, t!("store-boxed-home-why-rules"));
                    gates.home_room = None;
                    let status = Command::new(crate::common::system_programs::BWRAP).args(walls(at, allowed, &gates, command)).spawn();
                    drop(keep);
                    code_of(status)
                }
            }
            None => {
                let status = Command::new(crate::common::system_programs::BWRAP).args(walls(at, allowed, &gates, command)).spawn();
                drop(keep);
                code_of(status)
            }
        }
    }
}

pub(super) fn code_of(status: std::io::Result<std::process::Child>) -> i32 {
    use std::os::unix::process::ExitStatusExt;
    match status {
        Ok(mut child) => match child.wait() {
            Ok(s) => s.code().unwrap_or_else(|| 128 + s.signal().unwrap_or(0)),
            Err(_) => 1,
        },
        Err(e) => {
            eprintln!("trindle-boxed: it could not be started: {e}");
            1
        }
    }
}

pub(super) fn home_room(app_id: &str, allowed: &[String], gates: &Gates, run: &Path) -> Option<crate::store::home_net::Room> {
    use crate::store::home_net::{Refused, Room, Tools};
    let has = |k: &str| allowed.iter().any(|w| w == k);
    if !has(crate::plugins::HOME_NETWORK) || has("network") {
        return None;
    }
    if gates.seccomp.is_none() {
        tell_home_network_off(app_id, t!("store-boxed-home-why-filter"));
        return None;
    }
    let made = Tools::installed().map_err(Refused::Because).and_then(|t| Room::prepare(&t, run));
    match made {
        Ok(room) => Some(room),
        Err(Refused::Offline) => {
            eprintln!("trindle-boxed: {app_id}: this computer has no network to reach, so it has none");
            None
        }
        Err(Refused::Because(why)) => {
            tell_home_network_off(app_id, &why);
            None
        }
    }
}

fn tell_home_network_off(app: &str, why: &str) {
    eprintln!("trindle-boxed: {app}: no home network: {why}");
    tell(t!("store-boxed-home-off"), &t!("store-boxed-home-off-why", app = crate::plugins::find(app).map_or_else(|| app.to_string(), |p| p.name), why = why));
}

fn in_use_rows(app_id: &str, allowed: &[String], room: bool, usb: bool) -> Option<crate::common::in_use::BoxRows> {
    use crate::common::in_use::{BoxRows, Kind};
    let has = |k: &str| allowed.iter().any(|w| w == k);
    let name = crate::plugins::find(app_id).map_or_else(|| app_id.to_string(), |p| p.name);
    let mut rows: Vec<(Kind, &str, &str)> = Vec::new();
    if room && has(crate::plugins::HOME_NETWORK) {
        rows.push((Kind::HomeNetwork, &name, app_id));
    }
    if usb && has(crate::plugins::USB_DEVICES) {
        rows.push((Kind::Usb, &name, app_id));
    }
    BoxRows::start(std::process::id(), &rows)
}

pub(super) fn loader() -> &'static str {
    if cfg!(target_arch = "aarch64") { "/lib/ld-linux-aarch64.so.1" } else { "/lib64/ld-linux-x86-64.so.2" }
}

pub fn plain_command(at: &Path, command: &[String]) -> Command {
    let files = at.join("files");
    let triplet = parts::triplet();
    let bins: Vec<PathBuf> = ["usr/bin", "usr/games", "usr/sbin"].iter().map(|b| files.join(b)).collect();
    let mut path = std::env::var("PATH").unwrap_or_else(|_| "/usr/local/bin:/usr/bin:/bin".into());
    for b in &bins {
        path.push(':');
        path.push_str(&b.to_string_lossy());
    }
    let first = command.first().map(String::as_str).unwrap_or("");
    let found = (!first.contains('/')).then(|| bins.iter().map(|b| b.join(first)).find(|p| p.is_file())).flatten();
    let mut c = match found {
        Some(p) if parts::is_elf(&p) => {
            let libs = format!("{}:{}", files.join(format!("usr/lib/{triplet}")).display(), files.join("usr/lib").display());
            let mut c = Command::new(loader());
            c.arg("--library-path").arg(libs).arg("--argv0").arg(first).arg(&p);
            c
        }
        Some(p) => Command::new(p),
        None => Command::new(first),
    };
    c.args(command.iter().skip(1));
    let data = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    c.env("PATH", path)
        .env("TERMINFO_DIRS", format!("{}:", files.join("usr/share/terminfo").display()))
        .env("XDG_DATA_DIRS", format!("{data}:{}", files.join("usr/share").display()));
    c
}

#[cfg(test)]
mod guard_word_tests {
    use super::*;

    #[test]
    fn an_app_s_sound_is_its_file_as_it_stands() {
        let at = std::env::temp_dir().join(format!("trindle-plays-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).unwrap();
        for (kept, plays) in [("", false), ("sound\n", true), ("network\n", false), ("microphone\n", true), ("", false)] {
            std::fs::write(at.join("allowed"), kept).unwrap();
            assert_eq!(crate::store::boxed::plays(&at), plays, "{kept:?}");
        }
        let _ = std::fs::remove_dir_all(&at);
    }

    #[test]
    fn only_a_run_s_own_guard_answers_for_it() {
        let base = std::env::temp_dir().join(format!("gw{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (me, wait) = (std::process::id(), std::time::Duration::from_secs(2));
        let sees = |id: &str, pid: u32| guard_sees(&base, id, pid, wait);
        let run = run_in(&base, "a.b.Talk", me);
        std::fs::create_dir_all(&run).unwrap();
        assert_eq!(sees("a.b.Talk", me), None, "no guard");
        let mut start = Start { gates: Gates::default(), keep: Vec::new() };
        start.sound_guard((&run, &run), "a.b.Talk", None);
        assert_eq!(sees("a.b.Talk", me), Some([false, false]), "its guard answers");
        assert_eq!(sees("a.b.Talk", me + 1), None, "another run of the same plugin");
        assert_eq!(sees("a.b.Other", me), None, "another plugin");
        std::fs::remove_dir_all(&run).unwrap();
        std::fs::create_dir_all(&run).unwrap();
        assert_eq!(sees("a.b.Talk", me), None, "another box of the same process");
        let _ = std::fs::remove_dir_all(&base);
    }
}
