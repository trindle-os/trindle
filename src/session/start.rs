//! trindle-session (becomes Trindle's compositor, which starts the desktop),
//! trindle-greeter-session (the compositor holding the login screen, with a
//! text-login fallback) and trindle-autostart.

use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use crate::common::files::{config_home, home, read_env, user_environment};

/// The compositor: it draws the desktop and the login screen.
pub const COMPOSE: &str = "/usr/lib/trindle/bin/trindle-compose";
/// Trindle's own shortcuts and icons, searched before the ordinary places.
pub const SYSTEM_SHARE: &str = "/usr/share/trindle";

fn prepend_path(dir: &str) {
    let path = std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin".into());
    if !path.split(':').any(|p| p == dir) {
        std::env::set_var("PATH", format!("{dir}:{path}"));
    }
}

fn append_path(dir: &str) {
    let path = std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin".into());
    if !path.split(':').any(|p| p == dir) && std::path::Path::new(dir).is_dir() {
        std::env::set_var("PATH", format!("{path}:{dir}"));
    }
}

/// Keyboard from /etc/default/keyboard; Settings overrides it in the
/// person's own environment file.
fn installed_keyboard() {
    let kb = read_env(Path::new("/etc/default/keyboard"));
    let get = |k: &str| kb.get(k).map(|v| v.trim_matches('"').to_string()).filter(|v| !v.is_empty());
    std::env::set_var("XKB_DEFAULT_LAYOUT", get("XKBLAYOUT").unwrap_or_else(|| "us".into()));
    for (from, to) in [("XKBVARIANT", "XKB_DEFAULT_VARIANT"), ("XKBOPTIONS", "XKB_DEFAULT_OPTIONS")] {
        if let Some(v) = get(from) {
            std::env::set_var(to, v);
        }
    }
}

/// What the compositor's end means for this program's own: ended by the
/// signal that asks a program to finish (a log out by the ring sends the
/// compositor SIGTERM, and logind sends the same) is an ending that was
/// asked for, so it is a clean one, 0, or every log out would look like a
/// failure. Any other signal, or a code, is kept.
fn exit_code(status: std::process::ExitStatus) -> i32 {
    if asked_to_end(status) {
        return 0;
    }
    status.code().unwrap_or(1)
}

/// The compositor finished, or was asked to by a signal that asks.
fn asked_to_end(status: std::process::ExitStatus) -> bool {
    use std::os::unix::process::ExitStatusExt;
    status.success() || matches!(status.signal(), Some(libc::SIGTERM | libc::SIGHUP | libc::SIGINT))
}

fn open_log(path: &Path) -> Option<std::fs::File> {
    std::fs::OpenOptions::new().create(true).append(true).open(path).ok()
}

pub fn session(_args: Vec<String>) -> i32 {
    set_environment();
    set_share_dirs();
    qt_look();
    gtk_portal();
    crate::keyring::migrate::refresh_portals();
    move_off_labwc();
    crate::common::compositor::end_programs();

    // Keep the compositor's output so an immediate exit can be diagnosed from a console.
    let state = home().join(".local/state/trindle");
    let _ = std::fs::create_dir_all(&state);
    let log = start_log(&state);
    choose_drawing(&log);
    // The turning mark over the moment between the login screen going and
    // the desktop being drawn, which would otherwise be black.
    between_screens();
    // Left up by a desktop that ended without logging out.
    end_services();
    // A graphics driver that once refused the desktop's extra planes (the
    // cursor and full-screen windows sent straight to the screen) is drawn
    // without them from the start.
    let plain = state.join("plain-drawing");
    if plain.exists() {
        std::env::set_var(PLAIN_DRAWING, "1");
    }
    if std::env::var_os(PLAIN_DRAWING).is_none() {
        if let Some(code) = first_try(&log, &plain) {
            return code;
        }
    }
    keep_running(&log)
}

/// The paths and names every program of the session is started with.
fn set_environment() {
    prepend_path("/usr/local/bin");
    // The names of AI programs start them inside the fence (store/fence.rs).
    let ai = crate::store::fence::root();
    crate::store::fence::sync_wrappers(&ai);
    prepend_path(&crate::store::fence::wrappers(&ai).to_string_lossy());
    // Printing puts lpadmin and lpinfo in sbin, and a person managing their
    // own printer is not an administrator of anything.
    append_path("/usr/sbin");
    append_path("/sbin");
    std::env::set_var("XDG_SESSION_TYPE", "wayland");
    std::env::set_var("XDG_CURRENT_DESKTOP", "Trindle");
    std::env::set_var("XDG_SESSION_DESKTOP", "trindle");
    // Chrome-based browsers and Electron apps only
    // keep logins in the keyring on a desktop they recognise; this old
    // marker, read only after XDG_CURRENT_DESKTOP, tells them there is one.
    std::env::set_var("GNOME_DESKTOP_SESSION_ID", "this-is-deprecated");
    installed_keyboard();
}

/// Where programs look for shared files: Trindle's own folder first, so a
/// shortcut it renames wins.
fn set_share_dirs() {
    let data = std::env::var("XDG_DATA_DIRS").ok().filter(|d| !d.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    let h = home();
    let mut dirs = vec![SYSTEM_SHARE.to_string()];
    if !data.contains("flatpak") {
        dirs.push(h.join(".local/share/flatpak/exports/share").display().to_string());
        dirs.push("/var/lib/flatpak/exports/share".to_string());
    }
    dirs.push(data);
    std::env::set_var("XDG_DATA_DIRS", dirs.join(":"));
}

/// The log the compositor's output goes to, the last one kept beside it,
/// begun with who is logging in and with what keyboard.
fn start_log(state: &Path) -> PathBuf {
    let log = state.join("session.log");
    if log.exists() {
        let _ = std::fs::rename(&log, state.join("session.log.old"));
    }
    if let Some(mut f) = open_log(&log) {
        use std::io::Write;
        let now = crate::common::clock::Local::now().format("%c");
        let _ = writeln!(f, "Trindle session starting {now}");
        let _ = writeln!(f, "user={} XDG_RUNTIME_DIR={} XDG_SESSION_ID={}", std::env::var("USER").unwrap_or_default(),
                         std::env::var("XDG_RUNTIME_DIR").unwrap_or("unset".into()),
                         std::env::var("XDG_SESSION_ID").unwrap_or("unset".into()));
        let _ = writeln!(f, "keyboard={}", std::env::var("XKB_DEFAULT_LAYOUT").unwrap_or_default());
    }
    log
}

/// Light drawing, when chosen on the login screen or when there is no
/// graphics chip to draw with: set before the compositor starts, so it
/// and everything it starts inherit it. Windows then appear without
/// moving, and GTK draws with cairo.
fn choose_drawing(log: &Path) {
    let light = crate::common::graphics::light_drawing(
        std::env::var(crate::common::graphics::DRAWING).ok().as_deref());
    if light {
        std::env::set_var(crate::common::graphics::DRAWING, "light");
        std::env::set_var("GSK_RENDERER", "cairo");
    }
    if let Some(mut f) = open_log(log) {
        use std::io::Write;
        let _ = writeln!(f, "drawing={} (graphics chip: {})", if light { "light" } else { "normal" },
                         if crate::common::graphics::has_graphics_chip() { "yes" } else { "none found" });
    }
}

/// The compositor, writing to the log.
fn desktop_command(log: &Path) -> Command {
    let mut cmd = Command::new(COMPOSE);
    if let (Some(out), Some(err)) = (open_log(log), open_log(log)) {
        cmd.stdout(out).stderr(err);
    }
    // Ends with this process, as it would have with exec.
    // SAFETY: between fork and exec the hook only calls prctl, which is
    // safe to call there.
    unsafe {
        cmd.pre_exec(|| {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            Ok(())
        });
    }
    cmd
}

/// Runs the desktop until it ends; none if it could not be started.
fn run_desktop(log: &Path) -> Option<ExitStatus> {
    match desktop_command(log).status() {
        Ok(s) => Some(s),
        Err(e) => {
            eprintln!("trindle-session: could not start the desktop: {e}");
            None
        }
    }
}

/// The first try waits, so a desktop that stops at once goes to the
/// second try instead of back to the login screen: the code the session
/// leaves with if it is over, else none, with `plain` noted so the next
/// try is drawn without the extra planes.
fn first_try(log: &Path, plain: &Path) -> Option<i32> {
    let start = Instant::now();
    let Some(mut status) = run_desktop(log) else { return Some(1) };
    // Restart everything: the compositor was ended on purpose, so it starts again.
    while crate::common::restart::all_asked() && asked_to_end(status) {
        end_services();
        let Some(next) = run_desktop(log) else { return Some(1) };
        status = next;
    }
    if asked_to_end(status) || start.elapsed() > FIRST_TRY {
        end_services();
        return Some(exit_code(status));
    }
    if let Some(mut f) = open_log(log) {
        use std::io::Write;
        let _ = writeln!(f, "The desktop stopped at once ({status}); starting it again without extra planes");
    }
    let _ = std::fs::write(plain, "");
    std::env::set_var(PLAIN_DRAWING, "1");
    None
}

/// Runs the desktop again each time it is ended on purpose; the session's
/// exit code when it ends for good.
fn keep_running(log: &Path) -> i32 {
    let result = |status: Option<ExitStatus>| status.map_or((false, 1), |s| (asked_to_end(s), exit_code(s)));
    let mut code = result(run_desktop(log));
    while code.0 && crate::common::restart::all_asked() {
        end_services();
        code = result(run_desktop(log));
    }
    end_services();
    code.1
}

/// Up from login to logout; brings graphical-session.target with it.
pub const SESSION_TARGET: &str = "trindle-session.target";

/// Stops the person's desktop services, waiting, so none restarts into the
/// gap between this desktop and the next. Also run at login, for a desktop
/// that ended without logging out.
pub fn end_services() {
    for args in stop_commands() {
        let _ = Command::new("systemctl").args(args)
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}

/// The portals too: one left up by another desktop that never quite
/// logged out keeps that desktop's choice of portals, which fail here
/// and leave programs waiting at start. Started afresh when next asked.
fn stop_commands() -> [[&'static str; 3]; 2] {
    [["--user", "stop", SESSION_TARGET], ["--user", "stop", "xdg-desktop-portal*.service"]]
}

/// Tells trindle-compose to draw each screen as one picture.
const PLAIN_DRAWING: &str = "TRINDLE_DISABLE_DIRECT_SCANOUT";
/// How soon a desktop must stop for the session to try again.
const FIRST_TRY: Duration = Duration::from_secs(20);

/// GTK 3 programs, and Firefox installed from a package, use the desktop
/// portal's file chooser, Trindle's, only when told to; GTK 4, Chrome-based
/// browsers, Electron apps and everything in Flatpak use it without being
/// told. Unless the person has said otherwise.
fn gtk_portal() {
    if std::env::var_os(GTK_PORTAL).is_none() {
        std::env::set_var(GTK_PORTAL, "1");
    }
}

/// What tells GTK 3 programs to use the portal's file chooser.
const GTK_PORTAL: &str = "GTK_USE_PORTAL";

/// What D-Bus-activated services and the person's own services are told
/// of the session, as the programs started from it are.
const ACTIVATION: [&str; 6] = ["WAYLAND_DISPLAY", "DISPLAY", "XDG_CURRENT_DESKTOP", "XDG_SESSION_TYPE", "GNOME_DESKTOP_SESSION_ID", GTK_PORTAL];

/// Qt programs follow Trindle's look through the KDE theme built into Qt,
/// unless the person has chosen a Qt theme of their own.
fn qt_look() {
    if std::env::var_os("QT_QPA_PLATFORMTHEME").is_some() {
        return;
    }
    std::env::set_var("QT_QPA_PLATFORMTHEME", "kde");
    std::env::set_var("KDE_SESSION_VERSION", "6");
    let system = std::env::var("XDG_CONFIG_DIRS").ok().filter(|d| !d.is_empty())
        .unwrap_or_else(|| "/etc/xdg".into());
    let folder = crate::common::look::qt_folder();
    std::env::set_var("XDG_CONFIG_DIRS", format!("{}:{system}", folder.display()));
    crate::common::look::write_qt();
}

/// An older Trindle kept the keyboard layout chosen in Settings in labwc's
/// folder. Taken over once, the first time Trindle's own compositor starts.
fn move_off_labwc() {
    let mine = user_environment();
    if mine.exists() {
        return;
    }
    let old = config_home().join("labwc/environment.d");
    let mut lines = String::new();
    let Ok(dir) = std::fs::read_dir(&old) else { return };
    let mut files: Vec<PathBuf> = dir.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "env")).collect();
    files.sort();
    for f in files {
        for (k, v) in read_env(&f) {
            lines.push_str(&format!("{k}={v}\n"));
        }
    }
    if !lines.is_empty() {
        let _ = crate::common::files::write_text(&mine, &lines);
    }
}

/// The turning mark for the few seconds between one screen and the next.
fn between_screens() {
    // Handed to a shell that starts it in the background and ends at once,
    // so it belongs to the system rather than to whatever this program
    // becomes next (the compositor, which would never wait for it and so
    // keep it as a dead entry in the process list all session).
    let _ = Command::new("/bin/sh")
        .args(["-c", "/usr/lib/trindle/bin/trindle-unlock --spin-between </dev/null >/dev/null 2>&1 &"])
        .status();
}

/// Falls back to agreety if the graphical login fails quickly, rather than
/// greetd restarting a broken one forever.
pub fn greeter_session(_args: Vec<String>) -> i32 {
    std::env::set_var("PATH", "/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin");
    installed_keyboard();
    // The login screen reads only its own files: without GIO's helpers for
    // network places and the bin, which would otherwise start for it and be
    // left to be stopped after logging in.
    std::env::set_var("GIO_USE_VFS", "local");
    let start = Instant::now();
    // Log to the greeter's home rather than the console, where output flashes up.
    let cache = home().join(".cache");
    let _ = std::fs::create_dir_all(&cache);
    let log = cache.join("trindle-greeter.log");
    let _ = std::fs::rename(&log, cache.join("trindle-greeter.log.old"));
    // Coming back from logging out: the mark over the moment before the
    // login screen is drawn.
    between_screens();
    let mut login = Command::new(COMPOSE);
    login.args(["--greeter", "trindle-greeter"]).stdin(Stdio::null());
    if let (Some(out), Some(err)) = (open_log(&log), open_log(&log)) {
        login.stdout(out).stderr(err);
    }
    let status = login.status();
    let code = match &status {
        Ok(s) => exit_code(*s),
        Err(_) => 127,
    };
    if code != 0 && start.elapsed() < Duration::from_secs(10) {
        println!("The graphical login did not start (exit {code}). Using the text login instead.");
        let e = Command::new("/usr/sbin/agreety").args(["--cmd", "/usr/bin/trindle-session"]).exec();
        eprintln!("trindle-greeter-session: {e}");
        return 1;
    }
    code
}

/// How long startup programs wait for the ring's tray before starting anyway.
const TRAY_WAIT: Duration = Duration::from_secs(10);
/// How long the ring's opening at login waits for a ring the compositor
/// starts: opened sooner, the opener would become the ring itself.
const KEPT_RING_WAIT: Duration = Duration::from_secs(60);
/// Where Trindle's compositor names the door it hands its start-up
/// (compose/own_ring/): a pipe to write to when the ring may start.
const RING_DOOR: &str = "TRINDLE_RING_DOOR";

/// The door Trindle's compositor handed this start-up, if it did. The
/// compositor starts the ring itself, on a connection only that ring holds,
/// and keeps it; all it is told here is when. The door is taken out of the
/// environment and closed in every program started from here, so only this
/// one can say.
fn ring_door() -> Door {
    let named = std::env::var(RING_DOOR).ok();
    std::env::remove_var(RING_DOOR);
    door_named(named.as_deref())
}

/// What the compositor said of the ring as it started this.
enum Door {
    /// Trindle's compositor keeps the ring and waits to be told when.
    Handed(std::fs::File),
    /// Trindle's compositor would keep the ring and cannot: it said so, or
    /// named a door that is not there. A ring is started by name, so there
    /// is a desktop at all, and that ring says what it is.
    Missing,
    /// Another compositor, which knows nothing of any of this: the ring is
    /// started and kept from here, as it always was.
    NotOffered,
}

fn door_named(named: Option<&str>) -> Door {
    match named {
        None => Door::NotOffered,
        Some(named) => door_numbered(named).map_or(Door::Missing, Door::Handed),
    }
}

/// The door from the number it was named by: only a pipe counts, so a
/// stray or made-up number is never written to.
fn door_numbered(named: &str) -> Option<std::fs::File> {
    use std::os::fd::FromRawFd;
    let fd: i32 = named.parse().ok()?;
    if fd < 3 {
        return None;
    }
    // SAFETY: fstat only writes into the stat it is handed, and fcntl only
    // sets a flag; a number that is no open file fails both.
    let pipe = unsafe {
        let mut st: libc::stat = std::mem::zeroed();
        libc::fstat(fd, &mut st) == 0 && (st.st_mode & libc::S_IFMT) == libc::S_IFIFO
            && libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) == 0
    };
    // SAFETY: the number is an open pipe handed to this program alone, and
    // nothing else here holds it.
    pipe.then(|| unsafe { std::fs::File::from_raw_fd(fd) })
}
/// How often the ring is looked for once the desktop is up.
const RING_CHECK: Duration = Duration::from_secs(2);
/// A ring that falls over this many times within RING_WINDOW waits until
/// the oldest of those starts is out of the window before the next, so one
/// that crashes as it starts does not go round and round, yet the panel
/// never stays gone for good.
const RING_TRIES: usize = 5;
const RING_WINDOW: Duration = Duration::from_secs(600);

/// A part the session cannot do without, found gone on two looks in a row
/// and started again, at most RING_TRIES times within RING_WINDOW.
#[derive(Default)]
struct Kept {
    missing: bool,
    starts: Vec<Instant>,
}

impl Kept {
    /// Whether to start the part now, given whether it is there.
    fn start_now(&mut self, there: bool) -> bool {
        if there {
            self.missing = false;
            return false;
        }
        if !self.missing {
            self.missing = true;
            return false;
        }
        self.starts.retain(|t| t.elapsed() < RING_WINDOW);
        if self.starts.len() >= RING_TRIES {
            return false;
        }
        self.starts.push(Instant::now());
        self.missing = false;
        true
    }
}

fn tray_owned(bus: &zbus::blocking::Connection) -> bool {
    bus.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"),
        "NameHasOwner", &(crate::ring::sni::WATCHER,))
        .ok().and_then(|m| m.body().deserialize::<bool>().ok()).unwrap_or(false)
}

/// The session bus, where a question goes unanswered for a second at most.
fn session_bus() -> Option<zbus::blocking::Connection> {
    zbus::blocking::connection::Builder::session().ok()?.method_timeout(Duration::from_secs(1)).build().ok()
}

/// Until the ring holds the tray's name. Qt programs such as Synology Drive
/// look for a tray once, as they start, and one that finds none puts its
/// icon somewhere nothing shows and never looks again.
fn wait_for_tray() {
    wait_for_tray_for(TRAY_WAIT);
}

fn wait_for_tray_for(long: Duration) {
    let Some(bus) = session_bus() else { return };
    let since = Instant::now();
    while since.elapsed() < long {
        if tray_owned(&bus) {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// What the keeper looks after, and what it starts on each look.
#[derive(Default)]
struct Keeper {
    idle: Kept,
    ring: Kept,
    /// When the last ring was started, as it is given time to take the tray.
    waiting: Option<Instant>,
}

impl Keeper {
    /// One look: whether the idle watcher runs, and whether the ring holds
    /// the tray (None where the compositor keeps the ring itself); the
    /// parts to start now.
    fn look(&mut self, idle_running: bool, ring_owned: Option<bool>) -> Vec<&'static str> {
        let mut start = Vec::new();
        if self.idle.start_now(idle_running) {
            start.push("trindle-idle");
        }
        let Some(owned) = ring_owned else { return start };
        if self.waiting.is_some_and(|since| since.elapsed() < TRAY_WAIT) {
            return start;
        }
        self.waiting = None;
        if self.ring.start_now(owned) {
            start.push("trindle-ring");
            self.waiting = Some(Instant::now());
        }
        start
    }
}

/// For as long as the compositor that started this runs: the idle watcher,
/// which alone locks before sleep and on `loginctl lock-session`, is
/// started again if it has gone; and where the compositor does not keep
/// the ring itself (`ring`), a ring that has gone, crashed or stopped, is
/// started again, so the panel and the tray come back by themselves. A
/// ring is gone when the tray's name is free on two looks in a row, which
/// a ring renewing itself after an update never is.
///
/// The bus says when the name is taken or let go, so a look asks it
/// nothing: asking every two seconds, all day, woke three threads here and
/// the bus besides, to be told the same thing each time.
fn keep_parts(ring: bool) {
    use crate::toolkit::event::{Flow, Loop};
    use std::cell::Cell;
    use std::rc::Rc;
    let events = Loop::new();
    let owned = Rc::new(Cell::new(false));
    let bus = if ring { crate::toolkit::bus::Bus::session(&events).ok() } else { None };
    let (taken, let_go) = (owned.clone(), owned.clone());
    let _hearing = bus.as_ref().and_then(|b| b.watch(crate::ring::sni::WATCHER, &events, move |_| taken.set(true), move || let_go.set(false)).ok());
    let ring = ring && _hearing.is_some();
    // SAFETY: getppid and kill with signal 0 only ask; neither can fail harmfully.
    let compositor = unsafe { libc::getppid() };
    // SAFETY: as above, both calls only ask.
    let alive = move || unsafe { libc::getppid() == compositor && libc::kill(compositor, 0) == 0 };
    let mut keeper = Keeper::default();
    let quit = events.clone();
    events.every(RING_CHECK, move || {
        if !alive() {
            quit.quit();
            return Flow::Stop;
        }
        // Clear away children that have ended, the rings among them; but not while a start at login is watched
        // for how it ends, or its end could be taken from under the watch.
        if !crate::common::autostart::watching() {
            // SAFETY: waitpid with WNOHANG only collects ended children.
            while unsafe { libc::waitpid(-1, std::ptr::null_mut(), libc::WNOHANG) } > 0 {}
        }
        for part in keeper.look(super::idle::running(), ring.then(|| owned.get())) {
            if part == "trindle-idle" {
                eprintln!("trindle-autostart: the idle watcher had gone; starting it again, so sleep and lock-session lock");
                let _ = own_part(&["trindle-idle"]).spawn();
            } else {
                let (mut ring, _handed) = handed_part(&["trindle-ring", "--background"]);
                let _ = ring.spawn();
            }
        }
        Flow::Continue
    });
    events.run();
}

/// True until the Welcome has opened once by itself: it writes this file as it opens (trindle-welcome).
fn first_time() -> bool {
    !crate::common::files::config_path("welcome-done").exists()
}

/// What greets a login: the ring, open in the middle (`ring`), and nothing
/// where the desktop is the bar, whose menu stays shut until asked for; at
/// the first login the Welcome, which opens the ring as it closes; and on
/// the stick nothing, as the stick's own welcome opens the ring itself if
/// the person asks to look around.
fn greeting(stick: bool, first: bool, ring: bool) -> Option<&'static [&'static str]> {
    match (stick, first) {
        (true, _) => None,
        (false, true) => Some(&["trindle-welcome", "--first"]),
        (false, false) => ring.then_some(&["trindle-ring"]),
    }
}

/// One of Trindle's own parts, set to start with nothing to read and its
/// output thrown away, but its errors going where this program's go: the
/// session's log, which the compositor that started this was given, so a
/// part that cannot start says why. Other people's programs are still
/// started quiet: what they print is theirs, may be a great deal, and is no
/// part of this log.
fn own_part(argv: &[&str]) -> Command {
    let mut part = Command::new(argv[0]);
    part.args(&argv[1..]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::inherit());
    part
}

pub fn autostart(args: Vec<String>) -> i32 {
    // --folders: home folders only.
    if args.get(1).map(String::as_str) == Some("--folders") {
        super::folders::ensure();
        return 0;
    }
    // Before anything is started, so nothing started here holds the door.
    let door = ring_door();
    // First of all: the sound needs no screen, so it does not wait for one.
    crate::common::sounds::play("login");
    set_up_display_and_keys();
    let housekeeping = start_parts();
    // --background: the ring stays resident and the panel comes up with it.
    // Trindle's compositor starts and keeps the ring itself, and is told
    // now; under any other, it is started and kept from here.
    let kept = matches!(door, Door::Handed(_));
    let _ = housekeeping.recv_timeout(HOUSEKEEPING_WAIT);
    open_ring(door);
    if let Some(greet) = greeting(crate::common::boot::from_stick(), first_time(), crate::ring::bar::Style::chosen().opens_ring()) {
        own(greet);
    }
    start_persons_programs();
    // Lives for the session: the compositor keeps the ring where it can,
    // but nothing else would start the idle watcher again.
    keep_parts(!kept);
    0
}

/// One program started with nothing to read and nothing it says kept.
fn quiet(argv: &[&str]) {
    let _ = Command::new(argv[0]).args(&argv[1..]).stdin(Stdio::null()).stdout(Stdio::null())
        .stderr(Stdio::null()).spawn();
}

/// Trindle's own parts: started the same way, but what each says has
/// gone wrong is kept (`own_part`), and each handed a connection of the
/// desktop's own where it is one of the parts given one (`handed_part`).
fn own(argv: &[&str]) {
    let (mut part, _handed) = handed_part(argv);
    let _ = part.spawn();
}

/// `own_part`, with the connections of the desktop's own Trindle's part `argv` is handed (common/handed.rs): the
/// ring the Welcome or the login opens hands its words on to the one the compositor keeps. The ends are kept open
/// until the start is over.
fn handed_part(argv: &[&str]) -> (Command, Vec<std::os::fd::OwnedFd>) {
    let mut part = own_part(argv);
    let file = if argv[0].contains('/') { Some(std::path::PathBuf::from(argv[0])) } else { crate::common::run::find(argv[0]) };
    let handed = file.map(|file| crate::common::handed::hand_to(&mut part, &file, argv[0])).unwrap_or_default();
    (part, handed)
}

/// The screens' scale. It is set before any window is made, or the wallpaper
/// and the turning mark would be drawn at the compositor's scale and again at the person's.
fn set_up_display_and_keys() {
    // Saved display config, else DPI-based scaling.
    match crate::common::outputs::saved() {
        Some(settings) => crate::common::outputs::apply_saved(&settings),
        None => {
            super::scale::main(vec!["trindle-scale".into()]);
        }
    }
}

/// What the login screen is to remember of the person's choices.
fn remember_for_login() {
    // The login screen draws each screen at this scale next time.
    if let Ok(heads) = crate::common::outputs::heads() {
        crate::common::outputs::remember_for_login(&heads);
    }
    // And with the keys and buttons this person changed (common/remap.rs).
    match crate::common::remap::load() {
        Ok(table) => crate::common::remap::remember_for_login(&table.text()),
        Err(e) => eprintln!("trindle: the changed keys were not kept for the login screen: {e}"),
    }
}

/// The most the ring waits for the housekeeping before it opens.
const HOUSEKEEPING_WAIT: Duration = Duration::from_secs(5);

/// Runs `work` on a thread of its own; the receiver hears when it is done.
fn behind(work: impl FnOnce() + Send + 'static) -> std::sync::mpsc::Receiver<()> {
    let (done, heard) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        work();
        let _ = done.send(());
    });
    heard
}

/// The folders, then what is seen (the wallpaper and the turning mark), then
/// the parts and services every login starts, with the slow upkeep beside them.
fn start_parts() -> std::sync::mpsc::Receiver<()> {
    super::folders::ensure();
    super::folders::terminal();
    own(&["trindle-wallpaper"]);
    // Something moving and saying so, over the wallpaper, until the panel is
    // up: the steps below can take a while, much longer from a USB stick.
    own(&["trindle-starting"]);
    let housekeeping = behind(housekeeping);
    crate::common::clipboard::at_login();
    own(&["trindle-clipboard", "watch"]);
    // Once switched over, Trindle's keyring takes the name at once: left to
    // D-Bus, GNOME's, started by the login, could claim it first.
    if crate::keyring::migrate::switched() {
        own(&["trindle-keyring"]);
    }
    own(&["trindle-idle"]);
    // Finds Windows and Samba computers for the file manager's Network view.
    own(&["trindle-wsdd"]);
    // Exits at once while night light is off.
    own(&["trindle-nightlight"]);
    // So D-Bus-activated services and portals see the Wayland session, and
    // those that draw through Xwayland, such as the preview in Files, find it;
    // and a GTK 3 program started by D-Bus uses Trindle's file chooser too.
    // Waited for: the session's services, started below, need it in place.
    let _ = Command::new("dbus-update-activation-environment")
        .arg("--systemd").args(ACTIVATION)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    // Early, so someone who cannot see the screen hears the rest arrive.
    if crate::common::screen_reader::on() && crate::common::screen_reader::installed() {
        crate::common::screen_reader::start();
    }
    housekeeping
}

/// The upkeep of a login, one step after another on one thread: they write the
/// same settings files and read one another's results, so none may run beside another.
fn housekeeping() {
    remember_for_login();
    crate::store::loose::give_files_once(&crate::store::loose::root());
    crate::store::boxed::forget_images(&crate::store::loose::sweep(&crate::store::loose::root(), &crate::icons::appimages::added_ids()));
    // The apps the image carries go into folders of their own, once: one
    // taken away is never put back. It asks what each may use once the
    // screen is up, so it runs alongside the rest.
    own(&["trindle-boxed", "--first"]);
    // A font chosen before it was kept in trindle.conf is copied there first: the look files below may then go.
    crate::common::own_look::keep_old_font();
    crate::common::style::apply_system_theme();
    // Stand-in icons for the ring's apps; it is held back for them (`HOUSEKEEPING_WAIT`).
    crate::icons::main(vec!["trindle-icons".into(), "--quiet".into()]);
}

/// Tells the compositor to start the ring, or starts one by name.
fn open_ring(door: Door) {
    match door {
        Door::Handed(mut door) => {
            use std::io::Write;
            // The door closing says it too, should the word not be written.
            let _ = door.write_all(b"1");
            drop(door);
            wait_for_tray_for(KEPT_RING_WAIT);
        }
        Door::Missing => {
            // Not silently: the ring started here says, in red under
            // itself, that it is not the one the desktop keeps.
            eprintln!("trindle-autostart: the compositor could not start the ring itself; starting one by name, which says so");
            crate::common::ring_said::leave(crate::common::ring_said::Said::ByName);
            own(&["trindle-ring", "--background"]);
        }
        Door::NotOffered => own(&["trindle-ring", "--background"]),
    }
}

/// Flathub for this account (when Flatpak is installed), then, with the tray there, the services,
/// programs and plugins the person has set to start with a desktop.
fn start_persons_programs() {
    // Apps installs apps per user, so each account needs Flathub once.
    if let Some(flathub) = crate::store::catalogue::flathub_at_login() {
        quiet(&flathub.iter().map(String::as_str).collect::<Vec<_>>());
    }
    wait_for_tray();
    // The person's own services that start with a desktop, such as a tray
    // icon, now that there is a tray to sit in.
    quiet(&["systemctl", "--user", "start", "--no-block", SESSION_TARGET]);
    // Not waited for: each start is watched for a while and may be tried again, and the keeper that follows (the
    // idle watcher, the ring) must not start late for that. The session outlives them.
    drop(crate::common::autostart::start_all());
    // Plugins the person has allowed to run from login.
    crate::plugins::start_background();
}

#[cfg(test)]
mod tests {
    /// 26 November 2026: the starts at login are now watched for seconds, and waiting for them
    /// held back the keeper of the idle watcher (sleep and lock) at every login.
    #[test]
    fn the_keeper_does_not_wait_for_the_programs_started_at_login() {
        let code = include_str!("start.rs");
        let body = code.split("fn start_persons_programs() {").nth(1).and_then(|c| c.split("\n}\n").next()).expect("the function");
        assert!(body.contains("autostart::start_all()") && !body.contains(".join()"), "{body}");
        let main = code.split("    start_persons_programs();\n").nth(1).expect("its caller");
        assert!(main.trim_start().starts_with("// Lives for the session") && main.contains("keep_parts(!kept);"));
        let keeper = code.split("fn keep_parts(").nth(1).and_then(|c| c.split("\n}\n").next()).expect("the keeper");
        let clearing = keeper.split("if !crate::common::autostart::watching() {").nth(1).expect("the keeper asks before it clears");
        assert!(clearing.contains("libc::waitpid(-1") && !keeper.split("autostart::watching()").next().unwrap_or_default().contains("waitpid"));
    }

    use super::*;

    #[test]
    fn services_left_by_an_earlier_desktop_are_stopped_at_login() {
        let stops = stop_commands();
        assert!(stops.contains(&["--user", "stop", SESSION_TARGET]));
        assert!(stops.iter().any(|c| c[..2] == ["--user", "stop"] && c[2].starts_with("xdg-desktop-portal")));
        let login = body_of("session");
        let at = |s: &str| login.find(s).unwrap_or_else(|| panic!("{s}"));
        assert!(at("end_services();") < at("first_try("));
        assert!(at("end_services();") < at("keep_running("));
    }

    /// The body of the function named, comments left out.
    fn body_of(name: &str) -> String {
        let source = include_str!("start.rs");
        let from = source.split_once(&format!("fn {name}(")).unwrap().1;
        let body = from.split_once("\n}\n").unwrap().0;
        body.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n")
    }

    fn at(body: &str, what: &str) -> usize {
        body.find(what).unwrap_or_else(|| panic!("{what} is not there"))
    }

    /// What is seen and heard starts first, and the slow upkeep (the flatpak
    /// override and the settings files, the sweeps, the icons) runs on a
    /// thread of its own, in the one order it always had, never beside the
    /// wallpaper and the mark: before, the sound, the wallpaper and the mark
    /// waited for all of it.
    #[test]
    fn what_is_seen_and_heard_starts_before_the_upkeep_and_the_upkeep_is_in_one_order() {
        let login = body_of("autostart");
        // The sound needs no screen; the screens' scale is set before any window is made.
        assert!(at(&login, "sounds::play(\"login\")") < at(&login, "set_up_display_and_keys()"));
        assert!(at(&login, "set_up_display_and_keys()") < at(&login, "start_parts()"));
        assert!(at(&login, "start_parts()") < at(&login, "(HOUSEKEEPING_WAIT)"));
        assert!(at(&login, "(HOUSEKEEPING_WAIT)") < at(&login, "open_ring("));
        let parts = body_of("start_parts");
        assert!(at(&parts, "trindle-wallpaper") < at(&parts, "trindle-starting"));
        assert!(at(&parts, "trindle-starting") < at(&parts, "behind(housekeeping)"));
        for slow in ["apply_system_theme", "icons::main", "sweep(", "forget_images(", "give_files_once", "remember_for_login", "override"] {
            assert!(!parts.contains(slow) && !body_of("set_up_display_and_keys").contains(slow), "{slow} holds the start back");
        }
        let upkeep = body_of("housekeeping");
        let order = ["remember_for_login()", "give_files_once", "forget_images(", "trindle-boxed", "apply_system_theme()", "icons::main"];
        let places: Vec<usize> = order.iter().map(|w| at(&upkeep, w)).collect();
        assert!(places.windows(2).all(|w| w[0] < w[1]), "the upkeep is out of its order: {places:?}");
    }

    #[test]
    fn upkeep_runs_beside_the_start_and_is_heard_only_when_done() {
        let (open, gate) = std::sync::mpsc::channel::<()>();
        let heard = behind(move || {
            let _ = gate.recv();
        });
        assert_eq!(heard.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty), "starting the upkeep waited for it, or it was called done too soon");
        open.send(()).unwrap();
        assert!(heard.recv().is_ok(), "done");
        // A step that ends the thread by a panic is no reason to wait out the limit.
        let died = behind(|| panic!("a step failed"));
        assert!(died.recv().is_err());
    }

    /// The idle watcher was started once and never looked after: if it
    /// ended, nothing locked on idle, before sleep or on lock-session for the
    /// rest of the session. It is kept under every compositor now.
    #[test]
    fn the_idle_watcher_is_kept_for_the_whole_session() {
        // Where the compositor keeps the ring itself (None), only the watcher.
        let mut k = Keeper::default();
        assert!(k.look(true, None).is_empty());
        assert!(k.look(false, None).is_empty(), "one look is not enough");
        assert_eq!(k.look(false, None), ["trindle-idle"]);
        assert!(k.look(true, None).is_empty());
        // Where it does not, both; a ring just started is given time.
        let mut k = Keeper::default();
        assert!(k.look(false, Some(false)).is_empty());
        assert_eq!(k.look(false, Some(false)), ["trindle-idle", "trindle-ring"]);
        assert!(k.look(true, Some(false)).is_empty(), "the new ring is given time to take the tray");
    }

    #[test]
    fn a_kept_part_is_started_again_on_the_second_look_and_not_round_and_round() {
        let mut kept = Kept::default();
        assert!(!kept.start_now(true));
        assert!(!kept.start_now(false), "one look is not enough: a renewal or restart may be in between");
        assert!(kept.start_now(false), "gone on two looks: started");
        assert!(!kept.start_now(true));
        for _ in 1..RING_TRIES {
            assert!(!kept.start_now(false));
            assert!(kept.start_now(false));
        }
        assert!(!kept.start_now(false));
        assert!(!kept.start_now(false), "after RING_TRIES starts within the window it waits");
    }
    /// A log out sends the compositor SIGTERM, and the session that started
    /// it ended with status 1 as if it had failed (the fault, seen on the
    /// test laptop). Every way the compositor is asked to end is a clean
    /// end of the session, for the desktop and the login screen alike; a
    /// crash, or a code, is not.
    #[test]
    fn a_compositor_asked_to_end_by_a_signal_is_a_clean_end() {
        use std::os::unix::process::ExitStatusExt;
        use std::process::ExitStatus;
        for signal in [libc::SIGTERM, libc::SIGHUP, libc::SIGINT] {
            let status = ExitStatus::from_raw(signal);
            assert!(super::asked_to_end(status), "signal {signal}");
            assert_eq!(super::exit_code(status), 0, "signal {signal}");
        }
        assert_eq!(super::exit_code(ExitStatus::from_raw(0)), 0);
        // A real crash is a failure; so is a code.
        for signal in [libc::SIGSEGV, libc::SIGKILL, libc::SIGABRT] {
            assert!(!super::asked_to_end(ExitStatus::from_raw(signal)), "signal {signal}");
            assert_eq!(super::exit_code(ExitStatus::from_raw(signal)), 1);
        }
        assert_eq!(super::exit_code(ExitStatus::from_raw(3 << 8)), 3);
        assert!(!super::asked_to_end(ExitStatus::from_raw(1 << 8)));
    }

    use super::{door_named, door_numbered, greeting, Door};

    /// GTK 3 programs are told to use the portal's file chooser, Trindle's,
    /// and D-Bus-started programs hear it too.
    #[test]
    fn gtk_programs_are_told_to_use_trindles_file_chooser() {
        assert_eq!(super::GTK_PORTAL, "GTK_USE_PORTAL");
        assert!(super::ACTIVATION.contains(&super::GTK_PORTAL), "D-Bus-started programs are not told");
    }

    /// The ring a login or the Welcome starts, and every other of Trindle's parts given a connection of the
    /// desktop's own, is started handed one; a program that only shares the name is not.
    #[test]
    fn a_part_a_login_starts_is_handed_the_desktops_connection() {
        let dir = crate::common::files::private_temp("login-part").unwrap();
        let ours = dir.join("trindle-ring");
        std::os::unix::fs::symlink(std::env::current_exe().unwrap(), &ours).unwrap();
        let theirs = dir.join("other").join("trindle-ring");
        std::fs::create_dir_all(theirs.parent().unwrap()).unwrap();
        std::fs::copy("/bin/true", &theirs).unwrap();
        let handed_for = |file: &std::path::Path| {
            let name = file.display().to_string();
            let _ = super::handed_part(&[&name, "--background"]);
            crate::common::handed::HANDED_FOR.lock().unwrap().contains(&name)
        };
        assert!(handed_for(&ours), "the ring a login starts was handed no connection of the desktop's own");
        assert!(!handed_for(&theirs), "another program file named as the ring was handed one");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// What one of Trindle's own parts says has gone wrong reaches the
    /// session's log: a part started here writes its errors where this
    /// program's go, and every part of Trindle's that a login starts is
    /// started that way. Only other people's programs are started with
    /// their errors thrown away.
    #[test]
    fn a_parts_errors_go_to_the_sessions_log() {
        use std::io::{Read, Seek};
        use std::os::fd::AsRawFd;
        use std::os::unix::process::CommandExt;
        // For real: this program's errors are a file here, as the log is
        // in a session, and a part that complains is started.
        let sh = crate::common::needs::program("sh");
        let mut log = tempfile_here("trindle-own-part");
        let fd = log.as_raw_fd();
        let mut part = super::own_part(&[&sh.to_string_lossy(), "-c", "echo to-out; echo the library is not installed >&2"]);
        // SAFETY: between fork and exec the hook only calls dup2, which is
        // async-signal-safe, on a descriptor that stays open until the
        // part has ended: the part's errors go where this test says its
        // own would, without touching the test runner's.
        unsafe {
            part.pre_exec(move || if libc::dup2(fd, 2) < 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) });
        }
        assert!(part.status().unwrap().success());
        let mut said = String::new();
        log.rewind().unwrap();
        log.read_to_string(&mut said).unwrap();
        assert_eq!(said, "the library is not installed\n", "a part's errors, and only its errors, are kept");
    }

    /// A file of this test's own, with no name left behind.
    fn tempfile_here(tag: &str) -> std::fs::File {
        let path = std::env::temp_dir().join(format!("{tag}-{}", std::process::id()));
        let file = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        file
    }

    #[test]
    fn a_door_that_was_named_and_is_not_there_is_never_taken_for_another_compositor() {
        // Nothing named: another compositor, and the ring is started as before.
        assert!(matches!(door_named(None), Door::NotOffered));
        // Trindle's compositor saying it has none, or naming what is no
        // door: a ring is started by name, and says so.
        for named in ["none", "", "7000", "door"] {
            assert!(matches!(door_named(Some(named)), Door::Missing), "{named:?}");
        }
        let mut ends = [0i32; 2];
        // SAFETY: pipe writes two file numbers into the array it is handed.
        assert_eq!(unsafe { libc::pipe(ends.as_mut_ptr()) }, 0);
        assert!(matches!(door_named(Some(&ends[1].to_string())), Door::Handed(_)));
        // SAFETY: the read end was just made by pipe and belongs to nothing else.
        unsafe { libc::close(ends[0]) };
    }

    #[test]
    fn the_door_is_a_pipe_and_nothing_else_and_is_closed_in_what_is_started() {
        use std::os::fd::{AsRawFd, IntoRawFd};
        let mut ends = [0i32; 2];
        // SAFETY: pipe writes two file numbers into the array it is handed.
        assert_eq!(unsafe { libc::pipe(ends.as_mut_ptr()) }, 0);
        let door = door_numbered(&ends[1].to_string()).expect("a pipe is a door");
        // SAFETY: fcntl only reads the flags of an open file.
        let flags = unsafe { libc::fcntl(door.as_raw_fd(), libc::F_GETFD) };
        assert_eq!(flags & libc::FD_CLOEXEC, libc::FD_CLOEXEC);
        // What is written reaches the other end.
        use std::io::{Read, Write};
        (&door).write_all(b"1").unwrap();
        drop(door);
        // SAFETY: the read end was just made by pipe and belongs to nothing else.
        let mut read = unsafe { <std::fs::File as std::os::fd::FromRawFd>::from_raw_fd(ends[0]) };
        let mut got = Vec::new();
        read.read_to_end(&mut got).unwrap();
        assert_eq!(got, b"1");
        // An ordinary file, a number that is no file, and nonsense are not.
        let file = std::fs::File::open("/proc/self/status").unwrap().into_raw_fd();
        assert!(door_numbered(&file.to_string()).is_none());
        // SAFETY: the number came from into_raw_fd just above and is closed once.
        unsafe { libc::close(file) };
        for bad in ["", "door", "-1", "0", "2", "1048575"] {
            assert!(door_numbered(bad).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn the_first_login_gets_the_welcome_and_every_other_the_ring() {
        assert_eq!(greeting(false, true, true), Some(&["trindle-welcome", "--first"][..]));
        assert_eq!(greeting(false, false, true), Some(&["trindle-ring"][..]));
        assert_eq!(greeting(false, false, false), None, "with the bar nothing opens: its menu stays shut");
        assert_eq!(greeting(true, true, true), None);
    }

    /// Qt gets Trindle's look when the person has chosen no Qt theme, and a chosen one is left alone.
    #[test]
    fn qt_look_sets_the_theme_only_when_the_person_has_none() {
        let Some(home) = crate::common::scratch_home::inside() else { return crate::common::scratch_home::rerun(module_path!(), "qt_look_sets_the_theme_only_when_the_person_has_none") };
        std::env::remove_var("QT_QPA_PLATFORMTHEME");
        std::env::remove_var("KDE_SESSION_VERSION");
        std::env::set_var("XDG_CONFIG_DIRS", "/etc/xdg");
        super::qt_look();
        assert_eq!(std::env::var("QT_QPA_PLATFORMTHEME").unwrap(), "kde");
        assert_eq!(std::env::var("KDE_SESSION_VERSION").unwrap(), "6");
        let dirs = std::env::var("XDG_CONFIG_DIRS").unwrap();
        assert!(dirs.starts_with(&home.display().to_string()) && dirs.ends_with(":/etc/xdg"), "{dirs}");

        std::env::set_var("QT_QPA_PLATFORMTHEME", "qt6ct");
        std::env::remove_var("KDE_SESSION_VERSION");
        std::env::set_var("XDG_CONFIG_DIRS", "/etc/xdg");
        super::qt_look();
        assert_eq!(std::env::var("QT_QPA_PLATFORMTHEME").unwrap(), "qt6ct");
        assert!(std::env::var_os("KDE_SESSION_VERSION").is_none());
        assert_eq!(std::env::var("XDG_CONFIG_DIRS").unwrap(), "/etc/xdg");
    }
}
