//! Asking which file or folder, for the parts closed to other programs.

use std::cell::Cell;
use std::ffi::OsString;
use std::io::{ErrorKind, Read, Write};
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::{Rc, Weak};

use crate::toolkit::bus::Bus;
use crate::toolkit::chooser as theirs;
use crate::toolkit::event::{Flow, Loop};

pub use theirs::{did_not_answer, Ask};

pub const STEP: &str = "file-ask";
pub const PART: &str = "trindle-file-ask";
const KEPT: [&str; 2] = ["DBUS_SESSION_BUS_ADDRESS", "XDG_RUNTIME_DIR"];
const VERSION: &[u8] = b"1";
const MOST_ASK: usize = 16 * 1024;
const MOST_PATH: usize = 4096;
const MOST_PATHS: usize = 1024;
const MOST_ANSWER: usize = 2 + MOST_PATHS * (MOST_PATH + 1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    One,
    Many,
    Folder,
    Save,
}

const KINDS: [(Kind, &[u8]); 4] = [(Kind::One, b"o"), (Kind::Many, b"m"), (Kind::Folder, b"d"), (Kind::Save, b"s")];

#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Chosen(Vec<PathBuf>),
    Cancelled,
    Failed,
}

pub struct Asking {
    _to_step: UnixStream,
    _wanted: Rc<()>,
}

thread_local! {
    static FAILED: Cell<bool> = const { Cell::new(false) };
}

pub fn failed() -> bool {
    FAILED.with(Cell::get)
}

pub fn open(events: &Loop, ask: Ask, done: impl FnOnce(Option<PathBuf>) + 'static) -> Option<Asking> {
    start(events, Kind::One, &ask, move |all| done(all.into_iter().next()))
}

pub fn open_folder(events: &Loop, ask: Ask, done: impl FnOnce(Option<PathBuf>) + 'static) -> Option<Asking> {
    start(events, Kind::Folder, &ask, move |all| done(all.into_iter().next()))
}

pub fn open_many(events: &Loop, ask: Ask, done: impl FnOnce(Vec<PathBuf>) + 'static) -> Option<Asking> {
    start(events, Kind::Many, &ask, done)
}

pub fn save(events: &Loop, ask: Ask, done: impl FnOnce(Option<PathBuf>) + 'static) -> Option<Asking> {
    start(events, Kind::Save, &ask, move |all| done(all.into_iter().next()))
}

pub fn program() -> PathBuf {
    #[cfg(test)]
    return tests::program();
    #[cfg(not(test))]
    PathBuf::from(crate::common::renewed::INSTALLED)
}

fn start(events: &Loop, kind: Kind, ask: &Ask, done: impl FnOnce(Vec<PathBuf>) + 'static) -> Option<Asking> {
    FAILED.with(|f| f.set(false));
    match spawn(&program(), &written(kind, ask)?) {
        Ok((to_step, from_step)) => {
            let wanted = Rc::new(());
            hear(events, from_step, Rc::downgrade(&wanted), done);
            Some(Asking { _to_step: to_step, _wanted: wanted })
        }
        Err(e) => {
            eprintln!("trindle: the step that asks for a file did not start: {e}");
            None
        }
    }
}

fn spawn(program: &Path, ask: &[u8]) -> std::io::Result<(UnixStream, UnixStream)> {
    let (mut to_step, its_input) = UnixStream::pair()?;
    let (from_step, its_output) = UnixStream::pair()?;
    from_step.set_nonblocking(true)?;
    let mut child = bare(program, STEP).stdin(OwnedFd::from(its_input)).stdout(OwnedFd::from(its_output)).stderr(Stdio::null()).spawn()?;
    drop(std::thread::spawn(move || child.wait()));
    // A step that is already gone has closed its output too, which is heard as a failure.
    let _ = to_step.write_all(ask);
    Ok((to_step, from_step))
}

pub fn bare(program: &Path, step: &str) -> Command {
    let kept = KEPT.iter().filter_map(|name| Some((name, std::env::var_os(name)?)));
    let mut command = Command::new(program);
    command.arg(step).env_clear().envs(kept).current_dir("/");
    // SAFETY: between fork and exec the hook makes one system call, which is safe to make there.
    unsafe {
        command.pre_exec(|| {
            if libc::syscall(libc::SYS_close_range, 3u32, u32::MAX, libc::CLOSE_RANGE_CLOEXEC) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    command
}

fn hear(events: &Loop, mut from_step: UnixStream, wanted: Weak<()>, done: impl FnOnce(Vec<PathBuf>) + 'static) {
    let (mut got, mut done) = (Vec::new(), Some(done));
    events.watch(from_step.as_raw_fd(), move |_| {
        let mut part = [0u8; 4096];
        let whole = loop {
            match from_step.read(&mut part) {
                Ok(0) => break true,
                Ok(n) if got.len() + n <= MOST_ANSWER => got.extend_from_slice(&part[..n]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => return Flow::Continue,
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                _ => break false,
            }
        };
        let (Some(done), Some(_)) = (done.take(), wanted.upgrade()) else { return Flow::Stop };
        let outcome = if whole { heard(&got) } else { Outcome::Failed };
        FAILED.with(|f| f.set(outcome == Outcome::Failed));
        done(match outcome {
            Outcome::Chosen(paths) => paths,
            _ => Vec::new(),
        });
        Flow::Stop
    });
}

fn may_be_chosen(path: &[u8]) -> bool {
    let path_of = Path::new(std::ffi::OsStr::from_bytes(path));
    path.len() <= MOST_PATH && path_of.is_absolute() && !path.contains(&0) && !path_of.components().any(|c| c == Component::ParentDir)
}

fn heard(answer: &[u8]) -> Outcome {
    match answer {
        b"x\0" => Outcome::Cancelled,
        [b'c', paths @ .., 0, 0] => {
            let all: Vec<&[u8]> = paths.split(|b| *b == 0).collect();
            if all.len() > MOST_PATHS || !all.iter().all(|p| may_be_chosen(p)) {
                return Outcome::Failed;
            }
            Outcome::Chosen(all.into_iter().map(|p| OsString::from_vec(p.to_vec()).into()).collect())
        }
        _ => Outcome::Failed,
    }
}

fn answered(outcome: &Outcome) -> Vec<u8> {
    match outcome {
        Outcome::Chosen(paths) => {
            let mut out = b"c".to_vec();
            for path in paths {
                out.extend_from_slice(path.as_os_str().as_bytes());
                out.push(0);
            }
            out.push(0);
            out
        }
        Outcome::Cancelled => b"x\0".to_vec(),
        Outcome::Failed => b"f\0".to_vec(),
    }
}

fn written(kind: Kind, ask: &Ask) -> Option<Vec<u8>> {
    let folder = ask.folder.as_deref().map_or(&[][..], |f| f.as_os_str().as_bytes());
    let code = KINDS.iter().find(|(k, _)| *k == kind)?.1;
    let mut fields: Vec<&[u8]> = vec![VERSION, code, ask.title.as_bytes(), folder, ask.name.as_deref().unwrap_or("").as_bytes()];
    for (label, patterns) in &ask.filters {
        fields.push(label.as_bytes());
        fields.extend(patterns.iter().map(|p| p.as_bytes()));
        fields.push(&[]);
    }
    if fields.iter().any(|f| f.contains(&0)) {
        return None;
    }
    let mut body = fields.join(&0);
    body.push(0);
    let length = u32::try_from(body.len()).ok().filter(|_| body.len() <= MOST_ASK)?;
    Some([&length.to_le_bytes()[..], &body].concat())
}

fn read_ask(input: &mut impl Read) -> Option<(Kind, Ask)> {
    let mut length = [0u8; 4];
    input.read_exact(&mut length).ok()?;
    let length = usize::try_from(u32::from_le_bytes(length)).ok().filter(|n| *n <= MOST_ASK)?;
    let mut body = vec![0; length];
    input.read_exact(&mut body).ok()?;
    let mut fields = body.strip_suffix(&[0])?.split(|b| *b == 0);
    if fields.next()? != VERSION {
        return None;
    }
    let code = fields.next()?;
    let kind = KINDS.iter().find(|(_, c)| *c == code)?.0;
    let text = |f: &[u8]| String::from_utf8(f.to_vec()).ok();
    let title = text(fields.next()?)?;
    let folder = fields.next()?;
    let folder = (!folder.is_empty()).then(|| PathBuf::from(OsString::from_vec(folder.to_vec())));
    let name = text(fields.next()?)?;
    let name = (!name.is_empty()).then_some(name);
    let mut filters = Vec::new();
    while let Some(label) = fields.next() {
        let mut patterns = Vec::new();
        loop {
            match fields.next()? {
                [] => break,
                pattern => patterns.push(text(pattern)?),
            }
        }
        filters.push((text(label)?, patterns));
    }
    Some((kind, Ask { title, folder, name, filters }))
}

fn tell(outcome: &Outcome) {
    let mut out = std::io::stdout().lock();
    if let Err(e) = out.write_all(&answered(outcome)).and_then(|()| out.flush()) {
        eprintln!("trindle: the answer could not be given back: {e}");
    }
}

pub fn step() -> i32 {
    let Ok(input) = std::io::stdin().as_fd().try_clone_to_owned() else { return 2 };
    let mut input = std::fs::File::from(input);
    let events = Loop::new();
    let (Some((kind, ask)), Ok(bus)) = (read_ask(&mut input), Bus::session(&events)) else {
        tell(&Outcome::Failed);
        return 2;
    };
    let quit = events.clone();
    let done = move |paths: Vec<PathBuf>| {
        let fits = paths.len() <= MOST_PATHS && paths.iter().all(|p| may_be_chosen(p.as_os_str().as_bytes()));
        tell(&match () {
            () if theirs::failed() || !fits => Outcome::Failed,
            () if paths.is_empty() => Outcome::Cancelled,
            () => Outcome::Chosen(paths),
        });
        quit.quit();
    };
    let listen = ask_toolkit(&bus, &events, kind, ask, done);
    let quit = events.clone();
    events.watch(input.as_raw_fd(), move |_| match input.read(&mut [0u8; 64]) {
        Ok(n) if n > 0 => Flow::Continue,
        _ => {
            quit.quit();
            Flow::Stop
        }
    });
    events.run();
    drop(listen);
    0
}

fn ask_toolkit(bus: &Bus, events: &Loop, kind: Kind, ask: Ask, done: impl FnOnce(Vec<PathBuf>) + 'static) -> Option<crate::toolkit::bus::Listen> {
    let one = |done: Box<dyn FnOnce(Vec<PathBuf>)>| move |path: Option<PathBuf>| done(path.into_iter().collect());
    match kind {
        Kind::One => theirs::open(bus, events, ask, one(Box::new(done))),
        Kind::Folder => theirs::open_folder(bus, events, ask, one(Box::new(done))),
        Kind::Save => theirs::save(bus, events, ask, one(Box::new(done))),
        Kind::Many => theirs::open_many(bus, events, ask, done),
    }
}

#[cfg(test)]
pub unsafe extern "C" fn as_test_program(argc: libc::c_int, argv: *const *const libc::c_char, _env: *const *const libc::c_char) {
    // SAFETY: glibc passes argc and argv as main gets them.
    if argc == 2 && unsafe { std::ffi::CStr::from_ptr(*argv.add(1)) }.to_bytes() == STEP.as_bytes() {
        crate::common::host::set();
        let code = step();
        // SAFETY: ends the process before the test harness runs.
        unsafe { libc::_exit(code) };
    }
}

#[cfg(test)]
mod tests;
