//! A connection to the compositor that the desktop made and handed down, which is how the compositor knows Trindle's own parts.

use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::sync::{Mutex, OnceLock};

use wayland_client::Connection;

pub use super::desktop_word::HANDED as NAME;

static HANDED: Mutex<Option<UnixStream>> = Mutex::new(None);
static WAS_HANDED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static FROM_DESKTOP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub(crate) const STARTED: &str = "TRINDLE_STARTED_BY_THE_DESKTOP";
const TOKEN_MOST: usize = 256;
static CONNECTION: OnceLock<Option<Connection>> = OnceLock::new();
#[cfg(test)]
pub(crate) static HANDED_FOR: Mutex<Vec<String>> = Mutex::new(Vec::new());
#[cfg(test)]
pub(crate) static HANDED_UNASKED: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn take() {
    let named = std::env::var(NAME).ok();
    std::env::remove_var(NAME);
    FROM_DESKTOP.store(std::env::var_os(STARTED).is_some(), std::sync::atomic::Ordering::Relaxed);
    std::env::remove_var(STARTED);
    let Some(fd) = named.and_then(|n| n.parse::<RawFd>().ok()).filter(|fd| *fd > 2) else { return };
    if !socket_kept_to_self(fd) {
        return;
    }
    WAS_HANDED.store(true, std::sync::atomic::Ordering::Relaxed);
    // SAFETY: the number was handed to this process for it to own, and is a socket no other part of it holds.
    *HANDED.lock().unwrap_or_else(|e| e.into_inner()) = Some(unsafe { UnixStream::from_raw_fd(fd) });
}

pub fn trusted() -> bool {
    WAS_HANDED.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn reopened(part: &str, args: &[String]) -> bool {
    use std::sync::atomic::Ordering;
    if trusted() || FROM_DESKTOP.load(Ordering::Relaxed) {
        return false;
    }
    let lp = crate::toolkit::event::Loop::new();
    let Ok(bus) = crate::toolkit::bus::Bus::session(&lp) else { return false };
    let argv = asked_for(part, args);
    let token = ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"].iter().find_map(|k| std::env::var(k).ok().filter(|t| !t.is_empty())).unwrap_or_default();
    let taken = std::rc::Rc::new(std::cell::Cell::new(false));
    let (t, ev) = (taken.clone(), lp.clone());
    bus.call(crate::ring::BUS_NAME, crate::ring::BUS_PATH, crate::ring::BUS_NAME).never_start()
        .method("Start", &(argv, token), false, Some(crate::ring::kept::ASK_WAIT), &lp, move |r| {
            t.set(r.is_ok());
            ev.quit();
        });
    lp.run();
    taken.get()
}

fn asked_for(part: &str, args: &[String]) -> Vec<String> {
    std::iter::once(part.to_string()).chain(args.iter().skip(1).cloned()).collect()
}

pub fn startable(argv: &[String]) -> bool {
    const MOST_WORDS: usize = 64;
    const MOST: usize = 4096;
    let plain = argv.len() <= MOST_WORDS && argv.iter().all(|w| w.len() <= MOST && !w.contains('\0'));
    let ring_option = |w: &String| w.starts_with("--") && !w.starts_with("--say") && w != "--listen";
    let shaped = match argv.first().map(String::as_str) {
        Some("trindle-settings" | "trindle-apps" | "trindle-store" | "trindle-screenshot" | "trindle-activity" | "trindle-drives" | "trindle-text"
            | "trindle-report" | "trindle-eye-dropper") => true,
        Some("trindle-plugin") => match argv.get(1).map(String::as_str) {
            Some("ask" | "restart") => argv.len() <= 4,
            Some("run") => argv.len() == 4 && argv[3] == "ring",
            _ => false,
        },
        Some("trindle-ring") => argv[1..].iter().all(ring_option),
        _ => false,
    };
    plain && shaped
}

pub fn start_as_the_desktop(argv: &[String], token: &str) -> bool {
    use crate::plugins::press_asks::Asking;
    let Some(file) = argv.first().and_then(|p| crate::common::run::find(p)) else { return false };
    let mut cmd = Command::new(&file);
    cmd.args(&argv[1..]).env(STARTED, "1").env_remove("XDG_ACTIVATION_TOKEN").env_remove("DESKTOP_STARTUP_ID")
        .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    let plain = token.len() <= TOKEN_MOST && token.bytes().all(|b| b.is_ascii_graphic());
    let asking = if token.is_empty() || !plain { Asking::Program } else { Asking::ProgramAtPress(token) };
    if matches!(asking, Asking::ProgramAtPress(_)) {
        cmd.env("XDG_ACTIVATION_TOKEN", token);
    }
    let _handed = hand_with(&mut cmd, &file, &argv[0], asking);
    match cmd.spawn() {
        Ok(mut child) => {
            drop(std::thread::spawn(move || child.wait()));
            true
        }
        Err(_) => false,
    }
}

fn socket_kept_to_self(fd: RawFd) -> bool {
    // SAFETY: fstat only fills the struct it is handed; fcntl only sets a flag on the number.
    unsafe {
        let mut st: libc::stat = std::mem::zeroed();
        libc::fstat(fd, &mut st) == 0 && st.st_mode & libc::S_IFMT == libc::S_IFSOCK && libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) == 0
    }
}

pub fn connection() -> Option<Connection> {
    if cfg!(test) {
        return None;
    }
    CONNECTION.get_or_init(|| {
        let handed = HANDED.lock().unwrap_or_else(|e| e.into_inner()).take();
        match handed {
            Some(stream) => Connection::from_socket(stream).ok(),
            None => Connection::connect_to_env().ok(),
        }
    }).clone()
}

pub fn own_part(program: &str) -> bool {
    super::desktop_word::handed_to(program, None).is_some()
}

pub fn hand_to(cmd: &mut Command, file: &std::path::Path, program: &str) -> Vec<OwnedFd> {
    hand_with(cmd, file, program, crate::plugins::press_asks::Asking::Person)
}

pub fn hand_with(cmd: &mut Command, file: &std::path::Path, program: &str, asking: crate::plugins::press_asks::Asking) -> Vec<OwnedFd> {
    let this = std::env::current_exe().and_then(std::fs::canonicalize).ok();
    if !own_part(program) || this.is_none() || std::fs::canonicalize(file).ok() != this {
        return Vec::new();
    }
    #[cfg(test)]
    HANDED_FOR.lock().unwrap_or_else(|e| e.into_inner()).push(program.to_string());
    #[cfg(test)]
    if matches!(asking, crate::plugins::press_asks::Asking::Program) {
        HANDED_UNASKED.lock().unwrap_or_else(|e| e.into_inner()).push(program.to_string());
    }
    let first = cmd.get_args().next().and_then(|a| a.to_str());
    let window = super::desktop_word::handed_to(program, first) == Some(true);
    let Some(conn) = connection() else { return Vec::new() };
    let names: &[&str] = if window { &[NAME, "WAYLAND_SOCKET"] } else { &[NAME] };
    let mut kept = Vec::new();
    for name in names {
        let Some(end) = crate::plugins::press_asks::hand_out(&conn, asking) else { break };
        give(cmd, name, end.as_fd().as_raw_fd());
        kept.push(end);
    }
    kept
}

pub fn hand_again(cmd: &mut Command, name: &str) -> Vec<OwnedFd> {
    if !WAS_HANDED.load(std::sync::atomic::Ordering::Relaxed) || !own_part(name) {
        return Vec::new();
    }
    let Some(end) = connection().and_then(|conn| crate::plugins::press_asks::hand_out(&conn, crate::plugins::press_asks::Asking::Person)) else { return Vec::new() };
    give(cmd, NAME, end.as_raw_fd());
    vec![end]
}

pub fn give(cmd: &mut Command, name: &str, fd: RawFd) {
    cmd.env(name, fd.to_string());
    // SAFETY: between fork and exec the hook only calls fcntl, which is safe
    // to call there, on a file the caller keeps open until the start is over.
    unsafe {
        cmd.pre_exec(move || {
            if libc::fcntl(fd, libc::F_SETFD, 0) == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_socket_handed_is_taken() {
        let file = std::fs::File::open("/dev/null").unwrap();
        assert!(!socket_kept_to_self(file.as_raw_fd()));
        let (one, _other) = UnixStream::pair().unwrap();
        assert!(socket_kept_to_self(one.as_raw_fd()));
        // SAFETY: F_GETFD only reads the flag of a number this test holds.
        assert_ne!(unsafe { libc::fcntl(one.as_raw_fd(), libc::F_GETFD) } & libc::FD_CLOEXEC, 0, "it would go on to a program started from here");
    }

    #[test]
    fn a_parts_words_go_to_the_ring_as_given_never_read_as_paths() {
        let here = std::env::current_dir().unwrap();
        let name = std::fs::read_dir(&here).unwrap().flatten().find(|e| e.path().is_file()).unwrap().file_name().to_string_lossy().into_owned();
        let w = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for given in [w(&["trindle-plugin", "run", &name, "ring"]), w(&["trindle-settings", &name]), w(&["trindle-report", "--crash", &name])] {
            let asked = asked_for(&given[0], &given);
            assert_eq!(asked, given, "a word was read as a path");
            assert!(startable(&asked) || given[0] != "trindle-plugin", "the ring would not start {asked:?}");
        }
    }

    #[test]
    fn the_ring_starts_for_another_only_what_it_would_start_anew() {
        let w = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for ok in [&["trindle-settings"][..], &["trindle-settings", "--panel", "keyboard"], &["trindle-apps", "/home/john/a.deb"],
                   &["trindle-plugin", "ask", "org.example.typer", "again"], &["trindle-plugin", "restart", "org.example.flow"],
                   &["trindle-ring"], &["trindle-ring", "--restyle"], &["trindle-ring", "--power", "--all"], &["trindle-screenshot"],
                   &["trindle-activity"], &["trindle-drives"], &["trindle-text", "/home/john/notes.txt"], &["trindle-report", "--crash", "trindle-text"],
                   &["trindle-eye-dropper", "--take"], &["trindle-plugin", "run", "org.example.app", "ring"]] {
            assert!(startable(&w(ok)), "{ok:?}");
        }
        for refused in [&[][..], &["sh", "-c", "x"], &["trindle-plugin", "run", "org.example.typer", "shortcut"], &["trindle-plugin", "run", "x", "ring", "more"],
                        &["trindle-plugin", "run", "x", "background"], &["trindle-plugin", "run", "x", "menu"], &["trindle-ring", "--listen"],
                        &["trindle-ring", "--say", "lock"], &["trindle-ring", "--say=lock"], &["trindle-ring", "x"],
                        &["/tmp/trindle-settings"], &["trindle-settings", "a\0b"], &["trindle-plugin", "ask", "x", "again", "more"]] {
            assert!(!startable(&w(refused)), "{refused:?}");
        }
        assert!(!startable(&vec!["trindle-settings".to_string(); 65]));
    }

    #[test]
    fn only_trindles_own_parts_are_handed_anything() {
        assert!(own_part("trindle-settings") && own_part("/usr/bin/trindle-plugin"));
        assert!(!own_part("sh") && !own_part("/tmp/trindle-settings-not") && !own_part("trindle-keyring"));
        let mut cmd = Command::new("true");
        assert!(hand_to(&mut cmd, std::path::Path::new("/bin/true"), "trindle-settings").is_empty(), "another program file was handed one");
    }
}
