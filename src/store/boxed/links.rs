//! The one way a link leaves an app's box.

use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::link_opener::{self, Opener};
use super::link_rules::{self, Kind, Link};
use super::run::boxed_runs;
use super::x11::tell_once_a_login;
use crate::store::{link_ask, pulse_guard, question_turn, sandbox_ask::one_line};
use crate::toolkit::t;

const LINKS_MOST: usize = 10;
const WITHIN_S: u64 = 20;
const AT_ONCE: usize = 8;
const SAY_FOR: Duration = Duration::from_secs(2);
const PASS_MOST: usize = 512;
pub const SOCKET: &str = "out";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Opened = b'1' as isize,
    Failed = b'0' as isize,
    Inside = b'i' as isize,
}

pub struct Who {
    pub app_id: String,
    pub at: PathBuf,
    pub name: String,
    pub icons: Vec<String>,
    pub network: bool,
}

type Tell = Box<dyn Fn(&str, &str) + Send + Sync>;

pub struct Desktop {
    pub opener: Box<dyn Fn(&Link) -> Option<Opener> + Send + Sync>,
    pub ask: Box<dyn Fn(&Who, &str) -> bool + Send + Sync>,
    pub start: Box<dyn Fn(&Opener, &str) -> bool + Send + Sync>,
    pub tell: Tell,
    pub counted: PathBuf,
}

impl Desktop {
    fn real(who: &Who) -> Desktop {
        let title = t!("store-link-failed", app = one_line(&who.name)).to_string();
        let app_id = who.app_id.clone();
        Desktop {
            opener: Box::new(link_opener::chosen), ask: Box::new(asked), start: Box::new(link_opener::start),
            tell: Box::new(move |key, why| tell_once_a_login(&format!("{app_id}.link-{key}"), &title, why)),
            counted: boxed_runs().join("links").join(&who.app_id),
        }
    }
}

fn asked(who: &Who, opener: &str) -> bool {
    let turn = question_turn::take(&question_turn::file(), question_turn::NOT_ANOTHERS).filter(|_| !pulse_guard::screen_locked());
    turn.is_some_and(|_turn| link_ask::ask(&who.name, &who.icons, opener))
}

pub struct Road {
    who: Who,
    desktop: Desktop,
    asking: AtomicBool,
    talking: AtomicUsize,
}

impl Road {
    pub fn new(who: Who, desktop: Desktop) -> Road {
        Road { who, desktop, asking: AtomicBool::new(false), talking: AtomicUsize::new(0) }
    }

    fn no(&self, key: &str, why: &str) -> Answer {
        (self.desktop.tell)(key, why);
        Answer::Failed
    }

    pub fn open(&self, text: &str, pass: &str) -> Answer {
        if !counts(&self.desktop.counted, now()) {
            return self.no("many", t!("store-link-many"));
        }
        if self.asking.load(Ordering::SeqCst) {
            return Answer::Failed;
        }
        let Some(link) = link_rules::read(text) else { return self.no("kind", t!("store-link-kind")) };
        let Some(opener) = (self.desktop.opener)(&link) else {
            return match link.kind {
                Kind::Web => self.no("web", t!("store-link-no-browser")),
                Kind::Mail => self.no("mail", t!("store-link-no-mail")),
                Kind::App => self.no(&link.scheme, &t!("store-link-no-app", kind = &link.scheme)),
            };
        };
        let own = opener.of_box.as_deref() == Some(self.who.at.as_path());
        if own && link.kind == Kind::App && !self.who.app_id.starts_with("appimage-") {
            return Answer::Inside;
        }
        if !own && (link.kind == Kind::App || !self.who.network) && !self.lets(&opener.name) {
            return Answer::Failed;
        }
        match (self.desktop.start)(&opener, pass) {
            true => Answer::Opened,
            false => self.no(&format!("start-{}", opener.name), &t!("store-link-not-started", opener = one_line(&opener.name))),
        }
    }

    fn lets(&self, opener: &str) -> bool {
        if self.asking.swap(true, Ordering::SeqCst) {
            return false;
        }
        let yes = (self.desktop.ask)(&self.who, opener);
        self.asking.store(false, Ordering::SeqCst);
        yes
    }

    fn answer(&self, mut from: UnixStream) {
        let said = heard(&mut from, Instant::now() + SAY_FOR);
        let words = said.as_deref().and_then(|s| std::str::from_utf8(s).ok()).and_then(|s| s.split_once('\n'));
        let answer = words.map_or(Answer::Failed, |(pass, link)| self.open(link, if passes(pass) { pass } else { "" }));
        let _ = from.write_all(&[answer as u8]);
    }
}

fn passes(pass: &str) -> bool {
    pass.len() <= PASS_MOST && pass.chars().all(|c| c.is_ascii_alphanumeric() || "-_.:+/=".contains(c))
}

fn heard(from: &mut UnixStream, until: Instant) -> Option<Vec<u8>> {
    let (mut all, mut some) = (Vec::new(), [0u8; 4096]);
    loop {
        let left = until.checked_duration_since(Instant::now()).filter(|l| !l.is_zero())?;
        from.set_read_timeout(Some(left)).ok()?;
        match from.read(&mut some) {
            Ok(0) => return Some(all),
            Ok(n) if all.len() + n <= PASS_MOST + 1 + link_rules::MOST => all.extend(&some[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            _ => return None,
        }
    }
}

fn now() -> u64 {
    // SAFETY: timespec is two numbers, for which zero is a value.
    let mut t: libc::timespec = unsafe { std::mem::zeroed() };
    // SAFETY: clock_gettime fills the one timespec it is given.
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) };
    t.tv_sec.max(0) as u64
}

fn counts(at: &Path, now: u64) -> bool {
    let noted = || -> std::io::Result<bool> {
        std::fs::create_dir_all(at.parent().unwrap_or(at))?;
        let _held = pulse_guard::lock(at)?;
        let mut times: Vec<u64> = std::fs::read_to_string(at).unwrap_or_default().lines().filter_map(|l| l.parse().ok()).collect();
        times.retain(|t| *t <= now && now - t < WITHIN_S);
        let few = times.len() < LINKS_MOST;
        match few {
            true => times.push(now),
            false => times.fill(now),
        }
        crate::common::files::write_text(at, &times.iter().fold(String::new(), |all, t| all + &t.to_string() + "\n"))?;
        Ok(few)
    };
    noted().unwrap_or_else(|e| {
        eprintln!("trindle-boxed: {}: links cannot be counted, so none is opened: {e}", at.display());
        false
    })
}

fn serve(listener: UnixListener, road: Arc<Road>) {
    for from in listener.incoming() {
        let Ok(from) = from else {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        if road.talking.fetch_add(1, Ordering::SeqCst) >= AT_ONCE {
            road.talking.fetch_sub(1, Ordering::SeqCst);
            continue;
        }
        let own = road.clone();
        let talk = move || {
            own.answer(from);
            own.talking.fetch_sub(1, Ordering::SeqCst);
        };
        if std::thread::Builder::new().name("box-link".into()).spawn(talk).is_err() {
            road.talking.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

pub fn start(at: &Path, who: Who) -> std::io::Result<()> {
    let desktop = Desktop::real(&who);
    start_with(at, Road::new(who, desktop))
}

fn start_with(at: &Path, road: Road) -> std::io::Result<()> {
    let listener = UnixListener::bind(at.join(SOCKET))?;
    std::thread::Builder::new().name("box-links".into()).spawn(move || serve(listener, Arc::new(road))).map(|_| ())
}

#[cfg(test)]
#[path = "links_tests.rs"]
mod tests;
