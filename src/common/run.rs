//! Non-blocking process spawning.

use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use zeroize::Zeroizing;

pub use crate::toolkit::common::run::*;

pub const MAX_ANSWER: &str = "16m";
pub const MAX_CATALOGUE: &str = "128m";
pub const MAX_DOWNLOAD: &str = "4g";

pub fn spawn(argv: &[&str]) -> bool {
    if flatpak_off(argv) {
        return false;
    }
    let program = argv.first().and_then(|p| match p.contains('/') {
        true => Some(std::path::PathBuf::from(p)).filter(|p| p.is_file()),
        false => find(p),
    });
    let Some(program) = program else {
        eprintln!("trindle: could not run {}: not found", argv.first().unwrap_or(&""));
        return false;
    };
    let args: Vec<String> = argv[1..].iter().map(|a| a.to_string()).collect();
    let name = argv[0].to_string();
    let start = move |token: Option<String>| {
        let mut command = std::process::Command::new(&program);
        command.args(&args).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        if let Some(token) = token {
            command.env("XDG_ACTIVATION_TOKEN", token);
        }
        let _handed = crate::common::handed::hand_to(&mut command, &program, &name);
        match command.spawn() {
            Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
            Err(e) => eprintln!("trindle: could not run {}: {e}", program.display()),
        }
    };
    vouched(start);
    true
}

pub fn may_signal(pid: i32) -> bool {
    let allowed = pid > 1;
    #[cfg(test)]
    let allowed = allowed && super::test_tmp::ours(pid);
    allowed
}

pub fn signal_found(pid: i32, signal: libc::c_int) -> bool {
    !signal_all(&[pid], signal).is_empty()
}

pub fn signal_all(pids: &[i32], signal: libc::c_int) -> Vec<i32> {
    let held: Vec<(i32, OwnedFd)> = pids.iter().filter_map(|&pid| hold(pid).map(|fd| (pid, fd))).collect();
    let ours: Vec<(i32, OwnedFd)> = held.into_iter().filter(|(pid, _)| may_signal(*pid)).collect();
    ours.into_iter().filter(|(_, fd)| send(fd, signal)).map(|(pid, _)| pid).collect()
}

pub fn hold(pid: i32) -> Option<OwnedFd> {
    use std::os::fd::FromRawFd;
    if pid <= 0 {
        return None;
    }
    // SAFETY: pidfd_open takes a process number and flags and returns a new descriptor or -1; nothing is borrowed.
    let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
    // SAFETY: a descriptor pidfd_open has just returned belongs to nothing else.
    (fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(fd as i32) })
}

pub fn send(held: &OwnedFd, signal: libc::c_int) -> bool {
    use std::os::fd::AsRawFd;
    // SAFETY: the descriptor is open for the call, and a null siginfo asks for the plain signal.
    unsafe { libc::syscall(libc::SYS_pidfd_send_signal, held.as_raw_fd(), signal, std::ptr::null::<libc::siginfo_t>(), 0) == 0 }
}

pub fn line_by_line<'a>(argv: &[&'a str]) -> Vec<&'a str> {
    let mut out = vec!["stdbuf", "-oL"];
    out.extend_from_slice(argv);
    out
}

#[derive(Clone)]
pub struct Proc {
    pid: libc::pid_t,
    group: bool,
    gone: Arc<Mutex<bool>>,
}

impl Proc {
    pub fn force_exit(&self) {
        self.signal(libc::SIGKILL);
    }

    pub fn signal(&self, signal: libc::c_int) {
        if let Ok(gone) = self.gone.lock() {
            if !*gone {
                let target = if self.group { -self.pid } else { self.pid };
                // SAFETY: the program is not yet collected, so this number
                // is still its own; a group's number is its head's.
                unsafe { libc::kill(target, signal) };
            }
        }
    }

    pub fn running(&self) -> bool {
        self.gone.lock().is_ok_and(|gone| !*gone)
    }

    pub fn end(&self, grace: Duration) {
        self.signal(libc::SIGTERM);
        let me = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(grace);
            me.signal(libc::SIGKILL);
        });
    }
}

pub fn start_group(command: &mut Command) -> std::io::Result<(std::process::Child, Proc)> {
    let child = command.process_group(0).spawn()?;
    let proc = Proc { pid: child.id() as libc::pid_t, group: true, gone: Arc::new(Mutex::new(false)) };
    Ok((child, proc))
}

pub fn collect(child: &mut std::process::Child, proc: &Proc) -> Option<std::process::ExitStatus> {
    settled(child, &proc.gone)
}

pub fn child(mut command: Command, ended: impl FnOnce(i32) + 'static) -> Option<Proc> {
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(e) => {
            eprintln!("trindle: could not run {}: {e}", command.get_program().to_string_lossy());
            return None;
        }
    };
    let proc = Proc { pid: child.id() as libc::pid_t, group: false, gone: Arc::new(Mutex::new(false)) };
    let gone = proc.gone.clone();
    on_thread(move || {
        use std::os::unix::process::ExitStatusExt;
        settled(&mut child, &gone).map(|s| s.into_raw()).unwrap_or(0)
    }, ended);
    Some(proc)
}

enum Heard {
    Line(String),
    Ended(bool),
}

pub fn stream(argv: &[&str], on_line: impl Fn(&str) + 'static, done: impl FnOnce(bool) + 'static) {
    stream_stoppable(argv, on_line, done);
}

pub fn stream_stoppable(argv: &[&str], on_line: impl Fn(&str) + 'static,
                        done: impl FnOnce(bool) + 'static) -> Option<Proc> {
    streamed(argv, false, None, on_line, done)
}

pub fn stream_fed(argv: &[&str], secret: Zeroizing<String>, on_line: impl Fn(&str) + 'static, done: impl FnOnce(bool) + 'static) {
    let mut line = Zeroizing::new(Vec::with_capacity(secret.len() + 1));
    line.extend_from_slice(secret.as_bytes());
    line.push(b'\n');
    streamed(argv, false, Some(line), on_line, done);
}

pub fn stream_group(argv: &[&str], on_line: impl Fn(&str) + 'static, done: impl FnOnce(bool) + 'static) -> Option<Proc> {
    streamed(argv, true, None, on_line, done)
}

fn streamed(argv: &[&str], group: bool, fed: Option<Zeroizing<Vec<u8>>>, on_line: impl Fn(&str) + 'static,
            done: impl FnOnce(bool) + 'static) -> Option<Proc> {
    let mut done = Some(done);
    let id = wait_for(Box::new(move |v| match v.downcast::<Heard>().map(|h| *h) {
        Ok(Heard::Line(line)) => {
            on_line(&line);
            true
        }
        Ok(Heard::Ended(ok)) => {
            if let Some(done) = done.take() {
                done(ok);
            }
            false
        }
        Err(_) => false,
    }));
    let Some((mut child, out)) = merged(argv, group, fed.is_some()) else {
        answer(id, Box::new(Heard::Ended(false)));
        return None;
    };
    if let (Some(text), Some(pipe)) = (fed, child.stdin.take()) {
        feed(pipe, text);
    }
    let proc = Proc { pid: child.id() as libc::pid_t, group, gone: Arc::new(Mutex::new(false)) };
    let gone = proc.gone.clone();
    std::thread::spawn(move || {
        let mut lines = BufReader::new(std::fs::File::from(out));
        let mut line = Vec::new();
        while matches!(lines.read_until(b'\n', &mut line), Ok(n) if n > 0) {
            let text = String::from_utf8_lossy(&line).trim_end_matches(['\n', '\r']).to_string();
            if !text.is_empty() {
                answer(id, Box::new(Heard::Line(text)));
            }
            line.clear();
        }
        let ok = settle(&mut child, &gone);
        answer(id, Box::new(Heard::Ended(ok)));
    });
    Some(proc)
}

fn merged(argv: &[&str], group: bool, fed: bool) -> Option<(std::process::Child, OwnedFd)> {
    if flatpak_off(argv) {
        return None;
    }
    asks_polkit(argv.first()?);
    let (read, write) = pipe()?;
    let also = write.try_clone().ok()?;
    let mut command = Command::new(argv.first()?);
    command.args(&argv[1..]).stdin(if fed { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::from(write)).stderr(Stdio::from(also));
    if group {
        command.process_group(0);
    }
    let child = command.spawn().ok()?;
    Some((child, read))
}

fn settle(child: &mut std::process::Child, gone: &Mutex<bool>) -> bool {
    settled(child, gone).is_some_and(|s| s.success())
}

fn settled(child: &mut std::process::Child, gone: &Mutex<bool>) -> Option<std::process::ExitStatus> {
    // SAFETY: an all-zero siginfo_t is a valid one for waitid to fill in.
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    loop {
        // SAFETY: waits on this child alone, writing only into `info`.
        let got = unsafe { libc::waitid(libc::P_PID, child.id(), &mut info, libc::WEXITED | libc::WNOWAIT) };
        if got == 0 || std::io::Error::last_os_error().raw_os_error() != Some(libc::EINTR) {
            break;
        }
    }
    let mut gone = gone.lock().unwrap_or_else(|e| e.into_inner());
    *gone = true;
    child.wait().ok()
}

pub fn capture<F>(argv: &[&str], stdin: Option<&str>, done: F)
where
    F: FnOnce(bool, String, String) + 'static,
{
    let argv: Vec<String> = argv.iter().map(|a| a.to_string()).collect();
    let input = stdin.map(|s| s.to_string());
    let off = flatpak_off(&argv);
    on_thread(move || if off { (false, String::new(), String::new()) } else { captured(&argv, input) }, move |(ok, out, err)| done(ok, out, err));
}

pub fn captured(argv: &[String], stdin: Option<String>) -> (bool, String, String) {
    run_fed(argv, stdin.map(|s| Zeroizing::new(s.into_bytes())))
}

pub fn captured_secret(argv: &[&str], secret: Zeroizing<String>) -> (bool, String, String) {
    let argv: Vec<String> = argv.iter().map(|a| a.to_string()).collect();
    let mut line = Zeroizing::new(Vec::with_capacity(secret.len() + 1));
    line.extend_from_slice(secret.as_bytes());
    line.push(b'\n');
    run_fed(&argv, Some(line))
}

fn run_fed(argv: &[String], stdin: Option<Zeroizing<Vec<u8>>>) -> (bool, String, String) {
    let Some(program) = argv.first() else { return (false, String::new(), String::new()) };
    if flatpak_off(argv) {
        return (false, String::new(), String::new());
    }
    asks_polkit(program);
    let child = parsed(Command::new(program).args(&argv[1..]))
        .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => return (false, String::new(), e.to_string()),
    };
    if let (Some(text), Some(pipe)) = (stdin, child.stdin.take()) {
        feed(pipe, text);
    }
    let mut err = String::new();
    let complaints = child.stderr.take().map(|mut e| std::thread::spawn(move || {
        let mut got = Vec::new();
        let _ = e.read_to_end(&mut got);
        String::from_utf8_lossy(&got).to_string()
    }));
    let mut got = Vec::new();
    if let Some(mut o) = child.stdout.take() {
        let _ = o.read_to_end(&mut got);
    }
    if let Some(Ok(e)) = complaints.map(|t| t.join()) {
        err = e;
    }
    let ok = child.wait().map(|s| s.success()).unwrap_or(false);
    (ok, String::from_utf8_lossy(&got).to_string(), err)
}

pub fn held(argv: &[String], taken: impl FnOnce() -> std::io::Result<()>) -> std::io::Result<()> {
    use trindle_shared::hands_record::{KEPT, TAKEN};
    let Some(program) = argv.first() else { return Err(std::io::ErrorKind::InvalidInput.into()) };
    asks_polkit(program);
    let mut child = parsed(Command::new(program).args(&argv[1..]))
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let mut said = String::new();
    if let Some(out) = child.stdout.take() {
        let _ = BufReader::new(out.take(64)).read_line(&mut said);
    }
    let kept = said.trim_end() == KEPT;
    let took = kept.then(taken);
    if let (Some(Ok(())), Some(pipe)) = (&took, child.stdin.as_mut()) {
        let _ = writeln!(pipe, "{TAKEN}");
    }
    let done = child.wait_with_output()?;
    match took {
        Some(Ok(())) if !done.status.success() => Err(std::io::ErrorKind::PermissionDenied.into()),
        Some(taken) => taken,
        None => Err(std::io::Error::other(admin_error(&String::from_utf8_lossy(&done.stderr)))),
    }
}

fn feed(mut pipe: std::process::ChildStdin, text: Zeroizing<Vec<u8>>) -> Option<std::thread::JoinHandle<()>> {
    if text.len() <= libc::PIPE_BUF {
        let _ = pipe.write_all(&text);
        return None;
    }
    Some(std::thread::spawn(move || {
        let _ = pipe.write_all(&text);
    }))
}

pub fn parsed(command: &mut Command) -> &mut Command {
    command.env("LC_ALL", "C")
}

pub fn text(argv: &[&str]) -> String {
    if flatpak_off(argv) {
        return String::new();
    }
    parsed(Command::new(argv[0]).args(&argv[1..])).output().ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

const WRAPPERS: [&str; 5] = ["env", "ionice", "nice", "stdbuf", "timeout"];

pub fn flatpak_off<S: AsRef<str>>(argv: &[S]) -> bool {
    let starts = argv.iter().map(AsRef::as_ref).find_map(|w| {
        let name = std::path::Path::new(w).file_name().and_then(|n| n.to_str()).unwrap_or(w);
        let skipped = WRAPPERS.contains(&name) || w.starts_with('-') || w.contains('=') || w.starts_with(|c: char| c.is_ascii_digit());
        (name == "flatpak" || !skipped).then_some(name == "flatpak")
    }) == Some(true);
    let off = starts && !super::flatpak_on::installed();
    #[cfg(test)]
    REFUSED.with(|r| r.set(r.get() + u32::from(off)));
    off
}

#[cfg(test)]
thread_local! {
    static REFUSED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
pub fn refused() -> u32 {
    REFUSED.with(|r| r.get())
}

pub fn have(program: &str) -> bool {
    find(program).is_some()
}

pub fn find(program: &str) -> Option<std::path::PathBuf> {
    std::env::var_os("PATH")
        .and_then(|paths| std::env::split_paths(&paths).map(|d| d.join(program)).find(|p| p.is_file()))
}

pub const ADMIN_HELPER: &str = "/usr/lib/trindle/libexec/trindle-admin";

pub fn admin_helper() -> String {
    if let Ok(exe) = std::env::current_exe() {
        for dir in exe.ancestors().skip(1).take(3) {
            let p = dir.join("libexec").join("trindle-admin");
            if p.is_file() {
                return p.to_string_lossy().to_string();
            }
        }
    }
    ADMIN_HELPER.to_string()
}

pub fn bluetooth_power(on: bool) -> [String; 4] {
    [super::system_programs::PKEXEC.to_string(), admin_helper(), "bt-power".into(), if on { "on" } else { "off" }.into()]
}

#[cfg(test)]
pub const NO_PASSWORD: &str = "That wasn't done, because no administrator's password was given.";

fn asks_polkit(program: &str) {
    if program == "pkexec" || program.ends_with("/pkexec") {
        super::refused::prime(&[super::refused::ADMIN_ACTION]);
    }
}

pub fn admin_error(err: &str) -> String {
    use super::refused;
    let e = err.trim();
    if e.is_empty() {
        return crate::toolkit::t!("common-refused-no-reason").into();
    }
    if let Some(heard) = refused::heard_pkexec(e) {
        return refused::not_done(heard.settled(|| refused::would_ask(&[refused::ADMIN_ACTION])));
    }
    e.lines().last().unwrap_or(e).to_string()
}

pub fn admin_command(cmdline: &[u8]) -> Option<(String, Vec<String>)> {
    let mut words = cmdline.split(|b| *b == 0).map(|w| String::from_utf8_lossy(w).into_owned());
    let (program, helper, step) = (words.next()?, words.next()?, words.next()?);
    let pkexec = program.rsplit('/').next() == Some("pkexec");
    let mut given: Vec<String> = words.collect();
    if given.last().is_some_and(String::is_empty) {
        given.pop();
    }
    (pkexec && helper == ADMIN_HELPER && !step.is_empty()).then_some((step, given))
}

#[cfg(test)]
pub fn admin_step(cmdline: &[u8]) -> Option<String> {
    admin_command(cmdline).map(|(step, _)| step)
}

#[cfg(test)]
pub fn stand_in_flatpak() -> (std::path::PathBuf, std::path::PathBuf) {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!("trindle-stand-in-flatpak-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap();
    let (program, marker) = (dir.join("flatpak"), dir.join("started"));
    crate::common::test_tmp::write_program(&program, format!("#!/bin/sh\ntouch '{}'\necho listed\n", marker.display()));
    (program, marker)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_held_step_hears_taken_only_when_it_was() {
        let heard = std::env::temp_dir().join(format!("trindle-held-step-{}", std::process::id()));
        let step = format!("echo kept; read a; printf %s \"$a\" > '{}'", heard.display());
        let argv = ["sh", "-c", &step].map(String::from);
        assert!(super::held(&argv, || Ok(())).is_ok());
        assert_eq!(std::fs::read_to_string(&heard).unwrap(), "taken");
        let refused = super::held(&argv, || Err(std::io::ErrorKind::PermissionDenied.into()));
        assert_eq!(refused.unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
        assert_eq!(std::fs::read_to_string(&heard).unwrap(), "", "told to keep what was not taken");
        let late = ["sh", "-c", "echo kept; read a; exit 1"].map(String::from);
        let ended = super::held(&late, || Ok(()));
        assert_eq!(ended.unwrap_err().kind(), std::io::ErrorKind::PermissionDenied, "a step that took back was believed");
        let failed = ["sh", "-c", "echo no >&2; exit 1"].map(String::from);
        assert!(super::held(&failed, || panic!("run though nothing was written")).is_err());
        let _ = std::fs::remove_file(&heard);
    }

    use super::*;
    use crate::common::flatpak_on::with;

    #[test]
    fn a_secret_is_fed_at_once_and_more_alongside() {
        let mut child = Command::new("cat").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let secret = Zeroizing::new(vec![b's'; libc::PIPE_BUF]);
        assert!(feed(child.stdin.take().unwrap(), secret).is_none(), "fed on this thread, nothing left holding it");
        let mut got = Vec::new();
        child.stdout.take().unwrap().read_to_end(&mut got).unwrap();
        assert_eq!(got.len(), libc::PIPE_BUF);
        child.wait().unwrap();
        let mut child = Command::new("cat").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let alongside = feed(child.stdin.take().unwrap(), Zeroizing::new(vec![b'm'; 1 << 20])).expect("written alongside");
        let mut got = Vec::new();
        child.stdout.take().unwrap().read_to_end(&mut got).unwrap();
        alongside.join().unwrap();
        assert_eq!(got.len(), 1 << 20);
        child.wait().unwrap();
    }

    #[test]
    fn a_signal_reaches_only_the_process_judged() {
        let mut child = Command::new("cat").stdin(Stdio::piped()).spawn().unwrap();
        let pid = child.id() as i32;
        let held = hold(pid).unwrap();
        assert_eq!(signal_all(&[pid, 0, -pid], libc::SIGTERM), [pid]);
        child.wait().unwrap();
        assert!(!send(&held, libc::SIGTERM), "the hold names the ended process alone");
        assert!(signal_all(&[pid], libc::SIGTERM).is_empty());
    }

    #[test]
    fn only_a_start_of_flatpak_is_refused_and_only_when_it_is_not_installed() {
        let words = |a: &[&str]| with(false, || flatpak_off(a));
        for yes in [&["flatpak", "list"][..], &["/usr/bin/flatpak", "ps"], &["env", "LC_ALL=C", "flatpak", "list"],
                    &["ionice", "-c", "3", "nice", "-n", "19", "flatpak", "install"], &["timeout", "-k", "3", "20", "flatpak", "info"]] {
            assert!(words(yes), "{yes:?}");
            assert!(!with(true, || flatpak_off(yes)), "{yes:?} on");
        }
        for no in [&["apt-get", "install", "flatpak"][..], &["pkexec", "trindle-admin", "flatpak-on"], &["ls", "flatpak"], &["flatpak-spawn"], &[]] {
            assert!(!words(no), "{no:?}");
        }
    }

    #[test]
    fn with_flatpak_off_every_way_of_running_a_program_starts_no_flatpak() {
        let (program, marker) = stand_in_flatpak();
        let p = program.to_string_lossy().to_string();
        with(false, || {
            assert_eq!(text(&[&p]), "");
            assert_eq!(captured(std::slice::from_ref(&p), None), (false, String::new(), String::new()));
            assert!(!spawn(&[&p]));
            assert!(merged(&[&p], false, false).is_none());
            capture(&[&p], None, |_, _, _| {});
            assert_eq!(refused(), 5);
        });
        assert!(!marker.exists(), "a start slipped through");
        with(true, || assert_eq!(text(&[&p]), "listed"));
        assert!(marker.exists());
        let _ = std::fs::remove_dir_all(program.parent().unwrap());
    }

    fn argv(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn captured_keeps_output_and_complaints_apart() {
        let (ok, out, err) = captured(&argv(&["sh", "-c", "echo hi; echo no >&2; exit 3"]), None);
        assert!(!ok);
        assert_eq!((out.as_str(), err.as_str()), ("hi\n", "no\n"));
        let (ok, out, _) = captured(&argv(&["cat"]), Some("fed in".into()));
        assert!(ok);
        assert_eq!(out, "fed in");
        assert!(!captured(&argv(&["no-such-program-here"]), None).0);
    }

    #[test]
    fn a_step_that_failed_without_a_word_is_not_a_closed_password_box() {
        for silent in ["", "  \n"] {
            let said = admin_error(silent);
            assert_ne!(said, NO_PASSWORD, "{silent:?}");
            assert_eq!(crate::common::refused::of_words(&said), None, "no refusal is read into it");
            assert!(said.starts_with("That wasn't done") && said.ends_with('.'), "{said}");
        }
        assert_eq!(admin_error("Error executing command as another user: Request dismissed"), NO_PASSWORD);
    }

    #[test]
    fn a_step_is_read_only_for_the_helpers_own_path() {
        let read = |helper: &str| admin_command(format!("pkexec\0{helper}\0apt-upgrade\0").as_bytes());
        assert_eq!(read(ADMIN_HELPER), Some(("apt-upgrade".to_string(), Vec::new())));
        for other in ["/home/john/libexec/trindle-admin", "/tmp/usr/lib/trindle/libexec/trindle-admin", "trindle-admin"] {
            assert_eq!(read(other), None, "{other}");
        }
    }

    #[test]
    fn merged_mixes_both_and_settles() {
        let (mut child, out) = merged(&["sh", "-c", "echo one; echo two >&2"], false, false).unwrap();
        let mut text = String::new();
        std::fs::File::from(out).read_to_string(&mut text).unwrap();
        assert_eq!(text, "one\ntwo\n");
        let gone = Mutex::new(false);
        assert!(settle(&mut child, &gone));
        assert!(*gone.lock().unwrap());
    }

    #[test]
    fn a_fed_program_reads_its_secret_and_an_unfed_one_reads_nothing() {
        let (mut child, out) = merged(&["sh", "-c", "read -r line; echo \"got $line\""], false, true).unwrap();
        child.stdin.take().unwrap().write_all(b"secret\n").unwrap();
        let mut text = String::new();
        std::fs::File::from(out).read_to_string(&mut text).unwrap();
        assert_eq!(text, "got secret\n");
        assert!(settle(&mut child, &Mutex::new(false)));
        let (mut child, out) = merged(&["sh", "-c", "read -r line; echo \"got $line\""], false, false).unwrap();
        assert!(child.stdin.is_none());
        let mut text = String::new();
        std::fs::File::from(out).read_to_string(&mut text).unwrap();
        assert_eq!(text, "got \n");
        settle(&mut child, &Mutex::new(false));
    }

    #[test]
    fn a_child_is_watched_to_its_end() {
        use std::os::unix::process::ExitStatusExt;
        for (script, crashed) in [("kill -SEGV $$", true), ("true", false)] {
            let mut child = Command::new("sh").args(["-c", script]).spawn().unwrap();
            let status = settled(&mut child, &Mutex::new(false)).map(|s| s.into_raw()).unwrap_or(0);
            assert_eq!(crate::common::crash::is_fault(status), crashed, "{script}");
        }
    }

    #[test]
    fn text_is_asked_for_in_the_c_locale() {
        assert_eq!(text(&["sh", "-c", "echo $LC_ALL"]), "C");
        let mut command = Command::new("sh");
        let out = parsed(command.args(["-c", "echo $LC_ALL"]).env("LC_ALL", "de_DE.UTF-8")).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "C", "a caller's own setting is not left in place");
    }

    #[test]
    fn captured_output_is_in_the_c_locale() {
        let argv: Vec<String> = ["sh", "-c", "echo $LC_ALL"].map(String::from).to_vec();
        assert_eq!(captured(&argv, None).1.trim(), "C");
    }

    #[test]
    fn force_exit_ends_the_whole_group() {
        let mut command = Command::new("sh");
        command.args(["-c", "sleep 30 & echo $!; wait"]).stdout(Stdio::piped());
        let (mut child, proc) = start_group(&mut command).unwrap();
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap()).read_line(&mut line).unwrap();
        let grandchild: libc::pid_t = line.trim().parse().unwrap();
        proc.force_exit();
        collect(&mut child, &proc);
        let mut alive = true;
        crate::common::test_clock::until(crate::common::test_clock::TURNS, || {
            // SAFETY: signal 0 only asks whether the number is in use.
            alive = unsafe { libc::kill(grandchild, 0) } == 0
                && !std::fs::read_to_string(format!("/proc/{grandchild}/stat")).is_ok_and(|s| s.contains(") Z "));
            !alive
        });
        assert!(!alive, "what the program started went with it");
    }

    fn own_runtime() -> String {
        // SAFETY: getuid cannot fail.
        format!("/run/user/{}", unsafe { libc::getuid() })
    }

    #[test]
    fn a_test_run_has_no_runtime_folder_bus_or_compositor_of_the_session() {
        let own = own_runtime();
        let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_default();
        assert!(!runtime.is_empty() && !runtime.starts_with(&own), "the session's runtime folder: {runtime}");
        let bus = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap_or_default();
        assert!(!bus.contains(&own), "the session's bus: {bus}");
        assert!(std::env::var_os("WAYLAND_DISPLAY").is_none_or(|w| !std::path::Path::new(&w).starts_with(&own)));
        assert_eq!(std::env::var_os("TRINDLE_COMPOSE_PID"), None, "the session's compositor");
    }

    #[test]
    fn a_test_run_cannot_start_an_installed_part() {
        let own = std::env::temp_dir();
        for name in ["trindle-idle", "trindle-nightlight", "trindle-wallpaper", "trindle"] {
            assert!(find(name).is_none_or(|p| p.starts_with(&own)), "{name} is the installed one: {:?}", find(name));
        }
    }

    #[test]
    fn a_test_signals_only_what_it_started() {
        let runner = std::os::unix::process::parent_id() as i32;
        assert!(!may_signal(runner) && !signal_found(runner, 0), "the program that ran the tests");
        assert!(!may_signal(1) && !may_signal(0) && !may_signal(-1));
        let mut child = Command::new("sleep").arg("60").spawn().unwrap();
        assert!(signal_found(child.id() as i32, libc::SIGTERM), "a test's own child");
        let _ = child.wait();
    }
}
