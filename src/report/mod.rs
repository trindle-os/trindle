//! trindle-report.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::common::files::{home, setting};
use crate::toolkit::bus::{Bus, Listen};
use crate::toolkit::chooser::{self, Ask};
use crate::toolkit::event::{Loop, Post};
use crate::toolkit::input::{Input, Keysym};
use crate::toolkit::t;
use crate::toolkit::theme;
use crate::toolkit::ui::App;
use crate::toolkit::widget::{button, card, column, dropdown, entry, image_view, label, main_word, page_title, row, scroll, space, Length, Node, Tone};

mod picture;
pub mod probe;
pub mod scrub;
pub mod send;
pub mod system;
mod which;
mod room;
mod window;

use probe::Crash;
use scrub::{scrub, Who};
use send::{Answer, Backoff, Server};

pub const LOG_LINES: usize = 200;
const SESSION_MOST: u64 = 16 * 1024 * 1024;
const WORDS_MOST: usize = 2000;
pub const HARDWARE_MOST: usize = 20000;
const LINE_MOST: usize = 1000;
pub const TRACE_MOST: usize = 30000;
const VERSION_MOST: usize = 40;
const PROGRAM_MOST: usize = 120;
const SIGNAL_MOST: usize = 40;
const NOTE_LEAST: usize = 10;
const NAME_MOST: usize = 39;
const BM_NAME: std::ops::RangeInclusive<usize> = 2..=31;
const SIZE: (u32, u32) = (640, 1000);
const WRITING_LINES: usize = 10;
const WRITING_LINES_LEAST: usize = 3;
const WRITING_LINES_DETAILS_LEAST: usize = 1;
const DETAILS_HIGH: f32 = 160.0;
const DETAILS_LEAST: f32 = 16.0;
const CARD_GAP: f32 = 12.0;
const PAGE_GAP: f32 = 16.0;
const GAP_TIGHT: f32 = 4.0;
const ROW_GAP: f32 = CARD_GAP;
const PAGE_PADDING_TIGHT: f32 = 8.0;
const NAME: &str = "org.trindle.report";
const PATH: &str = "/org/trindle/report";
use crate::common::icons::{CLOSE_ICON as CANCEL_ICON, COPY_ICON, SEND_ICON, SHOW_ICON as DETAILS_ICON};
const PICTURE_ICON: &str = "image-x-generic-symbolic";
const SHOT_ICON: &str = "camera-photo-symbolic";
const PICTURE_HIGH: f32 = 72.0;
const PICTURE_HIGH_TIGHT: f32 = 36.0;
const PICTURE_WIDE: f32 = 128.0;

pub const OFFER_KEY: &str = "report_offer";
pub const USERNAME_KEY: &str = "report_username";
pub const GITHUB_KEY: &str = "report_github";

pub fn offered() -> bool {
    setting(OFFER_KEY) == "on"
}

pub fn username() -> String {
    setting(USERNAME_KEY).trim().to_string()
}

pub fn server() -> Server {
    Server::live()
}

pub fn github() -> String {
    setting(GITHUB_KEY).trim().to_string()
}

pub fn not_taken() -> &'static str {
    t!("report-not-taken")
}
pub fn waiting() -> &'static str {
    t!("report-waiting")
}
pub fn no_at() -> &'static str {
    t!("report-no-at")
}
pub fn name_chars() -> &'static str {
    t!("report-name-chars")
}
pub fn title_crash() -> &'static str {
    t!("report-title-crash")
}
pub fn title_note() -> &'static str {
    t!("report-title-note")
}

pub fn summary() -> &'static str {
    t!("report-summary")
}

pub fn name_fault(n: &str) -> Option<&'static str> {
    let n = n.trim();
    if n.contains('@') {
        return Some(no_at());
    }
    if n.is_empty() {
        return None;
    }
    if !BM_NAME.contains(&n.chars().count()) || !n.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        return Some(name_chars());
    }
    None
}

pub fn github_fault(n: &str) -> Option<&'static str> {
    let n = n.trim();
    if n.chars().count() > NAME_MOST || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Some(t!("report-github-chars"));
    }
    None
}

pub fn pending_dir() -> PathBuf {
    crate::common::files::state_home().join("trindle/reports")
}

fn keep_for_later(dir: &Path, body: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let name = format!("{}-{}.json", crate::common::clock::Local::now().format("%Y%m%d-%H%M%S"), std::process::id());
    crate::common::files::write_whole_private(&dir.join(name), body.as_bytes())
}

const STALE: std::time::Duration = std::time::Duration::from_secs(30 * 24 * 3600);

fn drop_stale(dir: &Path, age: std::time::Duration) {
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let old = f.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|t| t >= age);
        if old && f.path().extension().is_some_and(|e| e == "json") {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

pub fn flush_in(dir: &Path, on: bool, backoff: &mut Backoff, now: u64, accepting: &dyn Fn(&str) -> bool, post: &dyn Fn(&str) -> Answer) -> usize {
    drop_stale(dir, STALE);
    if !on {
        return 0;
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|f| f.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    if files.is_empty() {
        return 0;
    }
    files.sort();
    let mut sent = 0;
    let mut asked: Vec<(String, bool)> = Vec::new();
    for f in files {
        let Ok(body) = std::fs::read_to_string(&f) else { continue };
        let slug = send::slug_of(&body);
        let yes = match asked.iter().find(|(s, _)| *s == slug) {
            Some((_, yes)) => *yes,
            None => {
                let yes = backoff.due(&slug, now) && accepting(&slug);
                if !yes && backoff.due(&slug, now) {
                    backoff.failed(&slug, now);
                }
                asked.push((slug.clone(), yes));
                yes
            }
        };
        if !yes {
            continue;
        }
        let taken = match post(&body) {
            Answer::Taken(_) => {
                backoff.worked(&slug);
                true
            }
            Answer::Refused(_) => false,
            Answer::Later(_) => {
                backoff.failed(&slug, now);
                if let Some(entry) = asked.iter_mut().find(|(s, _)| *s == slug) {
                    entry.1 = false;
                }
                continue;
            }
        };
        if std::fs::remove_file(&f).is_ok() && taken {
            sent += 1;
        }
    }
    sent
}

pub fn flush() -> usize {
    let server = server();
    let on = offered();
    send::with_backoff(|b| flush_in(&pending_dir(), on, b, send::now_secs(), &|_| send::accepting(&server), &|body| send::post(&server, body)))
}

fn programs() -> Vec<&'static str> {
    crate::NAMES.iter().copied().filter(|n| n.starts_with("trindle") && !matches!(*n, "trindle-disks" | "trindle-store" | "trindle-files")).collect()
}

fn read_log() -> String {
    let n = LOG_LINES.to_string();
    let own = crate::common::run::text(&own_log_argv(&n));
    with_input_counts(first_with_lines(own, || crate::common::run::text(&unit_log_argv(&n))))
}

fn with_input_counts(log: String) -> String {
    let file = crate::common::files::state_home().join("trindle/session.log");
    // SAFETY: getuid has no preconditions.
    let session = crate::common::files::read_theirs(&file, unsafe { libc::getuid() }, SESSION_MOST);
    match session.as_deref().and_then(input_counts_in) {
        Some(line) => format!("{line}\n{log}"),
        None => log,
    }
}

fn input_counts_in(session: &str) -> Option<String> {
    use crate::common::input_counts::{MARK, NAMES};
    session.lines().rev().find_map(|line| {
        let mut words = line.split_once(MARK)?.1.split_whitespace();
        let mut out = MARK.to_string();
        for name in NAMES {
            let n: u64 = words.next()?.strip_prefix(name)?.strip_prefix('=')?.parse().ok()?;
            out.push_str(&format!(" {name}={n}"));
        }
        words.next().is_none().then_some(out)
    })
}

fn own_log_argv(n: &str) -> Vec<&str> {
    let mut argv = vec!["journalctl", "--user", "--no-pager", "-q", "-o", "short-iso", "-b", "-r", "-n", n];
    for p in programs() {
        argv.push("-t");
        argv.push(p);
    }
    argv
}

fn unit_log_argv(n: &str) -> Vec<&str> {
    vec!["journalctl", "--user", "--no-pager", "-q", "-o", "short-iso", "-b", "-r", "-n", n, "-u", "trindle-*"]
}

fn first_with_lines(first: String, second: impl FnOnce() -> String) -> String {
    if first.lines().any(|l| !l.trim().is_empty()) { first } else { second() }
}

fn model() -> String {
    let get = |f: &str| std::fs::read_to_string(format!("/sys/class/dmi/id/{f}")).unwrap_or_default().trim().to_string();
    let (vendor, name, version) = (get("sys_vendor"), get("product_name"), get("product_version"));
    let model = if vendor.eq_ignore_ascii_case("lenovo") && !version.is_empty() { version } else { name };
    let text = format!("{vendor} {model}").trim().to_string();
    if text.is_empty() { "unknown".into() } else { text }
}

pub fn log_lines(raw: &str, who: &Who) -> Vec<String> {
    raw.lines().take(LOG_LINES).map(|l| scrub(l, who)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Note,
    Crash,
}

impl Mode {
    fn word(self) -> &'static str {
        match self {
            Mode::Note => "note",
            Mode::Crash => "crash",
        }
    }
}

pub struct Parts<'a> {
    pub mode: Mode,
    pub version: &'a str,
    pub words: &'a str,
    pub hardware: &'a str,
    pub crash: Option<&'a Crash>,
    pub log: &'a [String],
    pub username: &'a str,
    pub github: &'a str,
}

fn cut(text: &str, n: usize) -> String {
    text.chars().take(n).collect()
}

fn plain(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_control() || !crate::common::unseen::unseen(*c))
        .map(|c| if c.is_control() && c != '\n' { ' ' } else { c })
        .collect()
}

fn untagged(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        match after.find('>').filter(|&end| is_tag(&after[..end])) {
            Some(end) => rest = &after[end + 1..],
            None => {
                out.push('<');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn is_tag(inner: &str) -> bool {
    if inner.starts_with(['!', '?']) {
        return true;
    }
    let body = inner.strip_prefix('/').unwrap_or(inner);
    let name = body.chars().take_while(|c| c.is_ascii_alphanumeric()).count();
    if name == 0 || !body.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return false;
    }
    let tail = body[name..].trim();
    let element = ["a", "audio", "button", "details", "form", "iframe", "img", "input", "option", "script", "select", "style", "svg", "video"]
        .iter()
        .any(|e| body[..name].eq_ignore_ascii_case(e));
    tail.is_empty() || tail == "/" || tail.contains('=') || element
}

#[cfg(test)]
pub fn document(p: &Parts, who: &Who) -> String {
    document_in(p, who, &p.crash.map_or(send::OWN.to_string(), |c| send::slug_for(&c.program)))
}

fn hardware_field(hardware: &str, who: &Who) -> String {
    let all = plain(hardware);
    let (head, rest) = all.split_once('\n').unwrap_or((&all, ""));
    format!("{head}\n{}", system::blanked(rest, |l| scrub(l, who))).trim_end().to_string()
}

fn document_in(p: &Parts, who: &Who, project: &str) -> String {
    let mut doc = serde_json::Map::new();
    doc.insert("kind".into(), json!(p.mode.word()));
    doc.insert("project".into(), json!(project));
    let mut put = |key: &str, value: String| {
        if !value.trim().is_empty() {
            doc.insert(key.into(), json!(value));
        }
    };
    put("version", cut(p.version, VERSION_MOST));
    put("words", cut(untagged(&plain(p.words).replace('\n', " ")).trim(), WORDS_MOST));
    put("hardware", cut(&hardware_field(p.hardware, who), HARDWARE_MOST));
    put("username", p.username.trim().to_string());
    put("github", p.github.trim().to_string());
    let mut log: Vec<String> = p.log.iter().map(|l| cut(&scrub(&plain(l), who), LINE_MOST)).collect();
    log.truncate(LOG_LINES);
    let mut crash = p.crash.map(|c| (cut(&scrub(&plain(&c.program), who), PROGRAM_MOST), cut(&scrub(&plain(&c.signal), who), SIGNAL_MOST), cut(&scrub(&plain(&c.trace), who), TRACE_MOST)));
    loop {
        let mut whole = doc.clone();
        if let Some((program, signal, trace)) = &crash {
            let parts: serde_json::Map<String, Value> = [("program", program), ("signal", signal), ("trace", trace)].into_iter()
                .filter(|(_, v)| !v.trim().is_empty()).map(|(k, v)| (k.to_string(), json!(v))).collect();
            whole.insert("crash".into(), Value::Object(parts));
        }
        if !log.is_empty() {
            whole.insert("log".into(), json!(log));
        }
        let text = serde_json::to_string_pretty(&Value::Object(whole)).unwrap_or_default();
        if text.len() <= send::MOST_BYTES {
            return text;
        }
        if log.len() > 1 {
            log.truncate(log.len() - log.len().div_ceil(4));
        } else if let Some((_, _, trace)) = crash.as_mut().filter(|c| !c.2.is_empty()) {
            *trace = trace.chars().take(trace.chars().count() / 2).collect();
        } else if !log.is_empty() {
            log.clear();
        } else {
            return text;
        }
    }
}

#[derive(Clone)]
pub enum Msg {
    Typed(String),
    App(usize),
    Username(String),
    Details,
    PicturePick,
    PictureShot,
    PictureRemove,
    Send,
    Save,
    Copy,
    Cancel,
}

enum Do {
    Who(Who),
    Log(String),
    Hardware(Option<String>),
    Crash(Crash, String),
    Copy(String),
    Post(String),
    Chosen(Option<PathBuf>),
    Shoot,
    Picture(Result<picture::Loaded, picture::Fault>),
    Status(bool),
    Fit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Gate {
    Asking,
    Open,
    Shut,
}

struct Picked {
    png: Vec<u8>,
    size: (u32, u32),
    preview: std::rc::Rc<image::DynamicImage>,
}

struct Reporter {
    mode: Mode,
    picture: Option<Picked>,
    picture_fault: Option<String>,
    picture_busy: bool,
    chooser: Option<Listen>,
    bus: Option<Bus>,
    lines: usize,
    tight: bool,
    box_high: Option<f32>,
    details_high: f32,
    wide: f32,
    scrolls: bool,
    program: String,
    typed: String,
    app: Option<String>,
    plugins: Vec<(String, String)>,
    username: String,
    log: Option<Vec<String>>,
    hardware: Option<String>,
    crash: Option<Crash>,
    who: Who,
    model: String,
    version: String,
    dir: PathBuf,
    waiting_dir: PathBuf,
    switch: bool,
    keeps_username: bool,
    gate: Gate,
    github: String,
    rejected: bool,
    details: bool,
    saved: Option<String>,
    sent: bool,
    posted: String,
    sending: bool,
    delivered: bool,
    bug: Option<u64>,
    waiting: Option<String>,
    refusal: String,
    events: Option<Loop>,
    asks: Option<Post<Do>>,
    outbox: Vec<String>,
    shown: std::cell::RefCell<Option<(u64, String)>>,
}

impl Reporter {
    fn new(who: Who, model: String, dir: PathBuf) -> Reporter {
        Reporter {
            picture: None, picture_fault: None, picture_busy: false, chooser: None, bus: None, lines: WRITING_LINES, tight: false, box_high: None, details_high: DETAILS_HIGH, wide: SIZE.0 as f32, scrolls: false, mode: Mode::Note, program: String::new(), typed: String::new(), app: None, plugins: Vec::new(), username: String::new(), log: None, hardware: None,
            crash: None, who, model, version: crate::common::version::own(), waiting_dir: dir.join("waiting"), dir, switch: false, keeps_username: false,
            gate: Gate::Asking, github: String::new(), rejected: false, details: false, saved: None, sent: false, posted: String::new(), sending: false,
            delivered: false, bug: None, waiting: None, refusal: String::new(), events: None, asks: None, outbox: Vec::new(), shown: Default::default(),
        }
    }

    fn writing(&self) -> Node<Msg> {
        let node = entry(self.typed.clone(), t!("report-what-doing"), Msg::Typed).lines(self.lines).first();
        match self.box_high {
            Some(high) => node.height(Length::Fixed(high)),
            None => node,
        }
    }

    fn hardware_text(&self) -> String {
        probe::hardware_text(&self.model, self.hardware.as_deref())
    }

    fn text(&self) -> String {
        let crash = match self.mode {
            Mode::Crash => Some(self.crash.clone().unwrap_or(Crash { program: self.program.clone(), signal: String::new(), trace: String::new() })),
            _ => None,
        };
        let log: &[String] = self.log.as_deref().unwrap_or(&[]);
        let app = self.app_picked();
        let words = format!("{}{}", which::line(&app).unwrap_or_default(), self.typed);
        document_in(&Parts {
            mode: self.mode, version: &self.version, words: &words, hardware: &self.hardware_text(),
            crash: crash.as_ref(), log, username: &self.username, github: &self.github,
        }, &self.who, &send::slug_for(&app.program))
    }

    fn body(&self) -> String {
        let text = self.text();
        let Some(picked) = &self.picture else { return text };
        match text.trim_end().strip_suffix('}') {
            Some(head) => format!("{},\n  \"picture\": \"{}\"\n}}", head.trim_end(), picture::base64(&picked.png)),
            None => text,
        }
    }

    fn picks(&self) -> Vec<which::Pick> {
        which::picks(&self.plugins, &self.program)
    }

    fn app_program(&self) -> String {
        match (&self.app, &self.crash) {
            (Some(program), _) => program.clone(),
            (None, Some(crash)) => crash.program.clone(),
            (None, None) => self.program.clone(),
        }
    }

    fn app_row(&self) -> Node<Msg> {
        let all = self.picks();
        let at = which::place(&all, &self.app_program());
        let names = all.into_iter().map(|p| p.name).collect();
        row(vec![label(t!("report-app-box")), space(), dropdown(names, Some(at), t!("report-app-box"), Msg::App)]).gap(ROW_GAP)
    }

    fn app_picked(&self) -> which::Pick {
        let mut all = self.picks();
        let at = which::place(&all, &self.app_program());
        all.swap_remove(at)
    }

    fn shown_text(&self) -> String {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (format!("{:?}", self.mode), &self.program, &self.app, &self.typed, &self.username, &self.github, &self.log, &self.hardware, &self.model).hash(&mut h);
        if let Some(c) = &self.crash {
            (&c.program, &c.signal, &c.trace).hash(&mut h);
        }
        let key = h.finish();
        if let Some((k, text)) = &*self.shown.borrow() {
            if *k == key {
                return text.clone();
            }
        }
        let text = self.text();
        *self.shown.borrow_mut() = Some((key, text.clone()));
        text
    }

    fn refused(&self) -> Option<&'static str> {
        name_fault(&self.username).or_else(|| github_fault(&self.github))
    }

    fn send_off(&self) -> Option<&'static str> {
        if self.rejected || self.sent {
            Some("")
        } else if self.picture_busy {
            Some(t!("report-picture-reading"))
        } else if self.mode == Mode::Note && self.typed.trim().chars().count() < NOTE_LEAST {
            Some(t!("report-say-more"))
        } else if self.mode == Mode::Note && self.log.is_none() {
            Some(t!("report-reading-log"))
        } else if self.mode == Mode::Note && self.log.as_ref().is_some_and(|l| l.is_empty()) {
            Some(t!("report-no-log"))
        } else {
            match self.gate {
                Gate::Asking => Some(t!("report-checking")),
                Gate::Shut => Some(not_taken()),
                Gate::Open => None,
            }
        }
    }

    fn send(&mut self) {
        if self.rejected {
            return;
        }
        if let Some(why) = self.send_off() {
            self.refusal = why.into();
            return;
        }
        if let Some(why) = self.refused() {
            self.refusal = why.into();
            return;
        }
        self.refusal.clear();
        self.sent = true;
        self.sending = true;
        self.posted = self.body();
        match &self.asks {
            Some(asks) => {
                asks.send(Do::Post(self.posted.clone()));
            }
            None => self.outbox.push(self.posted.clone()),
        }
    }

    fn pick_picture(&mut self) {
        let (Some(events), Some(asks)) = (self.events.clone(), self.asks.clone()) else { return };
        if self.picture_busy || self.sent {
            return;
        }
        let Ok(bus) = Bus::session(&events) else {
            self.picture_fault = Some(t!("report-picture-no-chooser").into());
            return;
        };
        let ask = Ask { title: t!("report-picture-choose-title").into(), filters: vec![(t!("report-picture-filter").into(), vec!["*.png".into(), "*.PNG".into()])], ..Ask::default() };
        self.chooser = chooser::open(&bus, &events, ask, move |path| {
            asks.send(Do::Chosen(path));
        });
        self.picture_fault = self.chooser.is_none().then(|| t!("report-picture-no-chooser").into());
        self.bus = Some(bus);
    }

    fn shoot_picture(&mut self) {
        if self.picture_busy || self.sent {
            return;
        }
        if let Some(asks) = &self.asks {
            self.picture_busy = true;
            self.picture_fault = None;
            asks.send(Do::Shoot);
        }
    }

    fn picture_is(&mut self, result: Result<picture::Loaded, picture::Fault>) {
        self.picture_busy = false;
        match result {
            Err(picture::Fault::Cancelled) => {}
            Ok(loaded) => {
                self.picture_fault = None;
                self.picture = Some(Picked { png: loaded.png, size: loaded.size, preview: std::rc::Rc::new(image::DynamicImage::ImageRgba8(loaded.preview)) });
            }
            Err(why) => self.picture_fault = Some(why.words()),
        }
    }

    fn picture_view(&self, picked: &Picked) -> Node<Msg> {
        let high = if self.tight { PICTURE_HIGH_TIGHT } else { PICTURE_HIGH };
        let (w, h) = (picked.size.0 as f32, picked.size.1 as f32);
        let wide = (high * w / h.max(1.0)).clamp(high / 4.0, PICTURE_WIDE);
        image_view(picked.preview.clone(), t!("report-picture-name", width = picked.size.0, height = picked.size.1), (wide, high))
    }

    fn remove_button(&self) -> Node<Msg> {
        button(crate::common::icons::REMOVE_ICON, t!("report-picture-remove")).on_press(Msg::PictureRemove).off(self.sent || self.picture_busy)
    }

    fn picture_shown(&self) -> Option<Node<Msg>> {
        let picked = self.picture.as_ref().filter(|_| !self.tight)?;
        Some(row(vec![self.picture_view(picked), label(t!("report-picture-line")), space(), self.remove_button()]).gap(ROW_GAP))
    }

    fn controls_row(&self) -> Node<Msg> {
        let busy = self.picture_busy || self.sent;
        let mut across = vec![];
        let inline = self.picture.as_ref().filter(|_| self.tight);
        across.extend(inline.map(|picked| self.picture_view(picked)));
        across.push(button(PICTURE_ICON, t!("report-picture-choose")).on_press(Msg::PicturePick).off(busy));
        across.push(button(SHOT_ICON, t!("report-picture-shot")).on_press(Msg::PictureShot).off(busy));
        if inline.is_some() {
            across.push(self.remove_button());
        }
        if self.picture.is_none() {
            across.push(label(t!("report-picture-line")));
        }
        across.push(space());
        across.push(button(DETAILS_ICON, if self.details { t!("report-hide-details") } else { t!("report-show-details") }).on_press(Msg::Details));
        row(across).gap(ROW_GAP)
    }

    fn username_is(&mut self, t: String) {
        self.username = t;
        match name_fault(&self.username) {
            Some(why) => self.refusal = why.into(),
            None => {
                self.refusal.clear();
                if self.keeps_username {
                    let _ = crate::common::files::set_setting(USERNAME_KEY, self.username.trim());
                }
            }
        }
    }

    fn gate_is(&mut self, open: bool) {
        self.gate = if open { Gate::Open } else { Gate::Shut };
    }

    fn answered(&mut self, result: Answer) {
        self.sending = false;
        let why = match result {
            Answer::Taken(bug) => {
                self.delivered = true;
                self.bug = bug;
                return;
            }
            Answer::Refused(why) => {
                if self.picture.is_some() {
                    self.sent = false;
                } else {
                    self.rejected = true;
                }
                self.refusal = why;
                return;
            }
            Answer::Later(why) => why,
        };
        if !self.switch {
            self.sent = false;
            self.refusal = t!("report-try-again", why = why);
            return;
        }
        match keep_for_later(&self.waiting_dir, &self.posted) {
            Ok(()) => self.waiting = Some(why),
            Err(e) => {
                self.sent = false;
                self.refusal = t!("report-keep-failed", reason = reason(&e));
            }
        }
    }

    fn leave_word(&self) -> &'static str {
        if self.sent && (self.delivered || self.waiting.is_some()) {
            t!("screenshot-close")
        } else if self.mode == Mode::Note {
            t!("report-cancel")
        } else {
            t!("report-dont-send")
        }
    }

    fn save(&mut self) {
        if self.saved.is_some() {
            return;
        }
        if let Some(why) = self.refused() {
            self.refusal = why.into();
            return;
        }
        let name = format!("trindle-report-{}.json", crate::common::clock::Local::now().format("%Y%m%d-%H%M%S"));
        let made = std::fs::create_dir_all(&self.dir)
            .and_then(|()| crate::common::files::write_whole_private(&self.dir.join(&name), self.text().as_bytes()));
        match made {
            Ok(()) => {
                self.refusal.clear();
                self.saved = Some(name);
            }
            Err(e) => self.refusal = t!("report-save-failed", reason = reason(&e)),
        }
    }

    fn quit(&self) {
        if let Some(events) = &self.events {
            events.quit();
        }
    }
}

fn reason(e: &std::io::Error) -> &'static str {
    match e.kind() {
        std::io::ErrorKind::PermissionDenied => t!("report-reason-permission"),
        std::io::ErrorKind::StorageFull => t!("report-reason-full"),
        std::io::ErrorKind::NotFound => t!("report-reason-missing"),
        _ => t!("report-reason-refused"),
    }
}

impl App for Reporter {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Typed(t) => {
                self.typed = t;
                self.refusal.clear();
            }
            Msg::App(at) => self.app = self.picks().get(at).map(|p| p.program.clone()),
            Msg::Username(t) => self.username_is(t),
            Msg::Details => {
                self.details = !self.details;
                if let Some(asks) = &self.asks {
                    asks.send(Do::Fit);
                }
            }
            Msg::PicturePick => self.pick_picture(),
            Msg::PictureShot => self.shoot_picture(),
            Msg::PictureRemove => {
                if !self.sent {
                    self.picture = None;
                    self.picture_fault = None;
                    self.refusal.clear();
                }
            }
            Msg::Send => self.send(),
            Msg::Save => self.save(),
            Msg::Copy => match self.refused() {
                Some(why) => self.refusal = why.into(),
                None => {
                    self.refusal.clear();
                    if let Some(asks) = &self.asks {
                        asks.send(Do::Copy(self.text()));
                    }
                }
            },
            Msg::Cancel => self.quit(),
        }
    }

    fn view(&self) -> Node<Msg> {
        let title = match self.mode {
            Mode::Crash => title_crash(),
            Mode::Note => title_note(),
        };
        let below = if !self.refusal.is_empty() {
            label(self.refusal.clone()).tone(Tone::Problem)
        } else if let Some(why) = &self.picture_fault {
            label(why.clone()).tone(Tone::Problem)
        } else if self.picture_busy {
            label(t!("report-picture-reading"))
        } else if let Some(name) = &self.saved {
            label(t!("report-saved-as", name = name))
        } else if self.delivered {
            label(match self.bug { Some(n) => t!("report-sent-as-bug", number = n).to_string(), None => t!("report-sent").to_string() })
        } else if let Some(why) = &self.waiting {
            label(t!("report-waiting-why", why = why))
        } else if self.sending {
            label(t!("report-sending"))
        } else {
            label(" ")
        };
        let off = self.send_off();
        let mut bottom = vec![];
        match off {
            Some("") => {}
            Some(why) => bottom.push(label(why)),
            None if self.waiting.is_some() => bottom.push(label(waiting())),
            None => {}
        }
        bottom.push(space());
        bottom.push(button(CANCEL_ICON, self.leave_word()).on_press(Msg::Cancel));
        if off.is_none() {
            bottom.push(button(SEND_ICON, t!("report-send")).on_press(Msg::Send));
        }
        let mut inner = vec![self.app_row(), self.writing(), entry(self.username.clone(), t!("report-username-box"), Msg::Username)];
        inner.extend(self.picture_shown());
        inner.extend([below, label(summary()), self.controls_row()]);
        if self.details {
            inner.push(scroll("report-details", label(self.shown_text())).height(Length::Fixed(self.details_high)));
            inner.push(row(vec![space(), button(COPY_ICON, t!("report-copy")).on_press(Msg::Copy),
                                main_word(t!("report-save")).on_press(Msg::Save).off(self.saved.is_some())]).gap(ROW_GAP));
        }
        let foot = row(bottom).gap(ROW_GAP);
        let padding = theme::sheet().page_padding;
        let (card_gap, page_gap, padding) = if self.tight { (GAP_TIGHT, GAP_TIGHT, padding.min(PAGE_PADDING_TIGHT)) } else { (CARD_GAP, PAGE_GAP, padding) };
        if !self.scrolls {
            inner.push(foot);
            return column(vec![page_title(title), card(column(inner).gap(card_gap))]).gap(page_gap).padding(padding);
        }
        let middle = column(vec![page_title(title), card(column(inner).gap(card_gap))]).gap(page_gap);
        column(vec![scroll("report-page", middle).height(Length::Fill), foot]).gap(page_gap).padding(padding)
    }

    fn intercept(&self, input: &Input, _keys: bool) -> Option<Msg> {
        match input {
            Input::Key { sym: Keysym::Escape, .. } => Some(Msg::Cancel),
            _ => None,
        }
    }
}

fn mode_of(args: &[String]) -> (Mode, String) {
    if let Some(at) = args.iter().position(|a| a == "--crash") {
        let name = args.get(at + 1).map(String::as_str).unwrap_or("trindle");
        let program = if crate::NAMES.contains(&name) || name == send::FOLDERS_PROGRAM { name } else { "trindle" };
        return (Mode::Crash, program.to_string());
    }
    (Mode::Note, String::new())
}

pub fn opens_by_itself(mode: Mode) -> bool {
    mode == Mode::Crash
}

fn same_window(mode: Mode, program: &str, crash: bool, wanted: &str) -> bool {
    match (mode, crash) {
        (Mode::Note, false) => true,
        (Mode::Crash, true) => program == wanted,
        _ => false,
    }
}

const APART: &str = "--apart";
const PART: &str = "trindle-report";

pub fn main(args: Vec<String>) -> i32 {
    let (mode, program) = mode_of(&args);
    if opens_by_itself(mode) && !offered() {
        return 0;
    }
    if crate::common::handed::reopened(PART, &args) {
        return 0;
    }
    let events = Loop::new();
    let bus = Bus::session(&events).ok().filter(|_| !args.iter().any(|a| a == APART));
    let Some(bus) = bus else {
        let Some(_shown) = window::open(&events, mode, program) else { return 1 };
        events.run();
        return 0;
    };
    window::share(&events, &bus, mode, program, args.get(1..).unwrap_or_default().to_vec())
}

fn second_start(mode: Mode, program: &str, words: &[String]) -> Option<Vec<String>> {
    let (crash, wanted) = mode_of(words);
    if same_window(mode, program, crash == Mode::Crash, &wanted) {
        return None;
    }
    Some(std::iter::once(PART.to_string()).chain(words.iter().filter(|w| *w != APART).cloned()).chain(std::iter::once(APART.to_string())).collect())
}

#[cfg(test)]
pub const FIELDS: [&str; 9] = ["kind", "project", "version", "words", "hardware", "crash", "log", "username", "github"];

#[cfg(test)]
pub const CRASH_FIELDS: [&str; 3] = ["program", "signal", "trace"];

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_send;
#[cfg(test)]
mod tests_window;
#[cfg(test)]
mod tests_system;
#[cfg(test)]
mod tests_picture;
