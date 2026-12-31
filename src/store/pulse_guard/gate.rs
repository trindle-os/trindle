//! Whether this run of a box may record now, and the one question that decides it.

use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use super::answers::{self, Entry, Key, Standing};
use crate::common::places::started;
use crate::store::question_turn;

pub const WAIT: Duration = Duration::from_secs(25);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Answer {
    Always,
    Allow,
    Never,
    No,
}

type AskFn = dyn Fn(&str, &[String], bool) -> Answer + Send + Sync;

pub struct Mic {
    pub package: String,
    pub key: Arc<dyn Fn() -> Option<Key> + Send + Sync>,
    pub name: String,
    pub icons: Vec<String>,
    pub standing: Option<Box<dyn Fn() -> bool + Send + Sync>>,
    pub ask: Box<AskFn>,
    pub locked: Box<dyn Fn() -> bool + Send + Sync>,
    pub answers: PathBuf,
    pub plays: Box<dyn Fn() -> bool + Send + Sync>,
    pub turn: PathBuf,
    pub mark: PathBuf,
    pub wait: Duration,
    pub thread: fn(Box<dyn FnOnce() + Send>) -> bool,
}

impl Mic {
    pub fn new(package: String, key: Arc<dyn Fn() -> Option<Key> + Send + Sync>, name: String, icons: Vec<String>, ask: Box<AskFn>) -> Mic {
        let name = crate::store::sandbox_ask::one_line(&name);
        let turn = question_turn::file();
        let mark = super::mark_of(&package);
        Mic { package, key, name, icons, standing: None, ask, locked: Box::new(screen_locked), answers: answers::file(), turn, mark, wait: WAIT, thread: |job| started(job), plays: Box::new(|| true) }
    }
}

impl Mic {
    pub fn standing(name: String, allowed: Box<dyn Fn() -> bool + Send + Sync>) -> Mic {
        let mic = Mic::new(name.clone(), Arc::new(|| None), name, Vec::new(), Box::new(|_, _, _| Answer::No));
        Mic { standing: Some(allowed), ..mic }
    }
}

#[derive(Default)]
struct State {
    open: bool,
    asked: bool,
    until_closed: Option<(Entry, Entry)>,
    marked: Option<File>,
}

pub(super) struct Gate {
    pub(super) mic: Mic,
    key: OnceLock<Option<Key>>,
    state: Mutex<State>,
    changed: Condvar,
}

impl Gate {
    pub(super) fn new(mic: Mic) -> Arc<Gate> {
        Arc::new(Gate { mic, key: OnceLock::new(), state: Mutex::default(), changed: Condvar::new() })
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn key(&self) -> Option<&Key> {
        self.key.get_or_init(|| (self.mic.key)()).as_ref()
    }

    fn kept(&self) -> std::io::Result<Entry> {
        self.key().map_or(Ok(None), |key| answers::read(&self.mic.answers, key))
    }

    fn switched(&self) -> std::io::Result<Entry> {
        answers::read(&self.mic.answers, &answers::name_line(&self.mic.package))
    }

    fn settled(&self, state: &mut State) -> Option<bool> {
        if let Some(allowed) = &self.mic.standing {
            return Some(allowed());
        }
        let (Ok(kept), Ok(switched)) = (self.kept(), self.switched()) else { return Some(false) };
        match kept {
            Some((Standing::Never, _)) => return Some(false),
            Some((Standing::Always, _)) => return Some(true),
            _ => {}
        }
        match state.until_closed {
            Some(then) if then == (kept, switched) => Some(true),
            Some(_) => Some(false),
            None => None,
        }
    }

    pub(super) fn still_allowed(&self) -> bool {
        self.settled(&mut self.state()) == Some(true)
    }

    pub(super) fn permit(self: &Arc<Self>, gone: &AtomicBool) -> bool {
        let yes = self.decide(gone);
        if yes && self.mic.standing.is_none() {
            self.show();
        }
        yes
    }

    fn show(&self) {
        let Ok(switched) = self.switched() else { return };
        let file = mark_file(&mark_at(&self.mic.mark, switched), true);
        self.state().marked = file.filter(|f| lock(f, libc::F_OFD_SETLK, libc::F_RDLCK).is_some());
    }

    fn decide(self: &Arc<Self>, gone: &AtomicBool) -> bool {
        let until = Instant::now() + self.mic.wait;
        let mut state = self.state();
        if let Some(yes) = self.settled(&mut state) {
            return yes;
        }
        if !state.open {
            if state.asked || (self.mic.locked)() {
                return false;
            }
            state.open = true;
            let gate = self.clone();
            if !started(move || gate.put_question()) {
                state.open = false;
                return false;
            }
        }
        while state.open && !gone.load(Ordering::Acquire) {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            state = self.changed.wait_timeout(state, left).unwrap_or_else(|e| e.into_inner()).0;
        }
        !state.open && !gone.load(Ordering::Acquire) && self.settled(&mut state) == Some(true)
    }

    pub(super) fn wake(&self) {
        let _state = self.state();
        self.changed.notify_all();
    }

    fn put_question(&self) {
        let turn = question_turn::take(&self.mic.turn, self.mic.wait).filter(|_| !(self.mic.locked)());
        let answer = turn.as_ref().map(|_| (self.mic.ask)(&self.mic.name, &self.mic.icons, self.key().is_some()));
        let mut state = self.state();
        if let Some(answer) = answer {
            self.keep(&mut state, answer);
        }
        state.open = false;
        self.changed.notify_all();
        let yes = answer.is_some() && self.settled(&mut state) == Some(true);
        drop(state);
        if yes {
            self.show();
        }
        drop(turn);
    }

    fn keep(&self, state: &mut State, answer: Answer) {
        state.asked = true;
        let set = |standing| {
            self.key().ok_or_else(|| std::io::ErrorKind::NotFound.into()).and_then(|key| answers::set(&self.mic.answers, key, standing))
                .map_err(|e: std::io::Error| eprintln!("trindle-boxed: {}: the answer was not kept: {e}", self.mic.name))
        };
        match answer {
            Answer::Always if set(Standing::Always).is_ok() => {}
            Answer::Always | Answer::Allow => state.until_closed = self.kept().ok().zip(self.switched().ok()),
            Answer::Never => drop(set(Standing::Never)),
            Answer::No => {}
        }
    }
}

fn mark_at(mark: &Path, switched: Entry) -> PathBuf {
    let mut at = mark.as_os_str().to_owned();
    at.push(format!("-{}", switched.map_or(0, |(_, count)| count)));
    PathBuf::from(at)
}

fn lock(file: &File, command: libc::c_int, kind: libc::c_int) -> Option<libc::flock> {
    // SAFETY: flock is plain numbers, for which all zero is the whole file and no process.
    let mut lock: libc::flock = unsafe { std::mem::zeroed() };
    lock.l_type = kind as libc::c_short;
    // SAFETY: fcntl reads and writes the one struct it is given, on a file held open.
    (unsafe { libc::fcntl(file.as_raw_fd(), command, &mut lock) } == 0).then_some(lock)
}

fn mark_file(at: &Path, make: bool) -> Option<File> {
    std::fs::OpenOptions::new().read(true).write(make).create(make).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(at).ok()
}

pub fn held(answers: &Path, mark: &Path, package: &str) -> bool {
    let Ok(switched) = answers::read(answers, &answers::name_line(package)) else { return false };
    let asked = mark_file(&mark_at(mark, switched), false).and_then(|f| lock(&f, libc::F_OFD_GETLK, libc::F_WRLCK));
    asked.is_some_and(|l| l.l_type != libc::F_UNLCK as libc::c_short)
}

pub fn screen_locked() -> bool {
    let (said, hear) = std::sync::mpsc::channel();
    let asked = started(move || {
        let locked = || -> zbus::Result<bool> {
            let bus = zbus::blocking::Connection::system()?;
            let session = zbus::blocking::Proxy::new(&bus, "org.freedesktop.login1", "/org/freedesktop/login1/session/auto",
                                                     "org.freedesktop.login1.Session")?;
            session.get_property("LockedHint")
        };
        let _ = said.send(locked().unwrap_or(true));
    });
    !asked || hear.recv_timeout(Duration::from_secs(2)).unwrap_or(true)
}
