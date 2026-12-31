//! What an app is allowed, shown beside it the first time the person opens it and again only when an update brought it more.

use std::cell::{Cell, RefCell};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use crate::common::{access, over_screen};
use crate::ring::fading::{Fader, Held};
use crate::settings::ui::app_icon;
use crate::toolkit::event::{Flow, Loop};
use crate::toolkit::t;
use crate::toolkit::ui::App;
use crate::toolkit::widget::{column, form_label, headline, icon_circle, label, note, row, scroll, space, switch, word_button, Length, Node, Tone};
use crate::toolkit::window::{Display, Edges, Keys, Kind as Shape, Layer, Panel};
use super::{boxed, question_turn};
use super::cameras::CAMERA;
use super::sandbox_ask::one_line;

const WIDTH: u32 = 639;
const ICON: f32 = 48.0;
const GAP: f32 = 12.0;
const LOOK_EVERY: Duration = Duration::from_secs(1);
const TOLD: &str = "told";
pub const FLATHUB_TOLD: &str = "trindle/flathub-told";
const MAY_RECORD: &str = "may-record";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Deb,
    AppImage,
    Flathub,
}

impl Kind {
    const ALL: [(Kind, &'static str); 3] = [(Kind::Deb, "deb"), (Kind::AppImage, "appimage"), (Kind::Flathub, "flathub")];

    pub fn place(self, id: &str) -> PathBuf {
        match self {
            Kind::Deb => boxed::folder(id),
            Kind::AppImage => super::loose::root().join(format!("appimage-{id}")),
            Kind::Flathub => crate::common::files::data_home().join(FLATHUB_TOLD).join(id),
        }
    }

    fn allowed(self, id: &str) -> Vec<String> {
        match self {
            Kind::Flathub => {
                let records = access::flatpak_may_record(id).then_some(MAY_RECORD);
                access::flatpak_allowed(id).into_iter().chain(records).map(String::from).collect()
            }
            _ => boxed::allowed_of(&self.place(id)).into_iter().filter(|k| k != "computer").collect(),
        }
    }

    fn allow(self, id: &str, key: &str, on: bool) -> Result<(), String> {
        match self {
            Kind::Flathub => access::flatpak_set(id, key, on),
            _ => boxed::allow_of(&self.place(id), key, on).map_err(|e| e.to_string()),
        }
    }

    fn kept_in(self, id: &str) -> [PathBuf; 2] {
        match self {
            Kind::Flathub => [flathub_overrides().join(id), flathub_overrides().join("global")],
            _ => [self.place(id).join("allowed"), super::pulse_guard::answers_file()],
        }
    }

    fn words(self, key: &str) -> &str {
        match self {
            Kind::Flathub => access::FLATPAK.iter().find(|p| p.key == key).map_or(key, |p| p.words),
            _ => key,
        }
    }
}

pub fn flathub_overrides() -> PathBuf {
    crate::common::files::data_home().join("flatpak/overrides")
}

fn due(now: Vec<String>, told: &[String]) -> Vec<String> {
    let old = |k: &String| k == boxed::mic::MICROPHONE || told.contains(k);
    if now.iter().all(old) { Vec::new() } else { now }
}

fn tell(at: &Path, keys: impl IntoIterator<Item = String>) {
    let file = at.join(TOLD);
    let mut told = boxed::lines_at(&file);
    let had = told.len();
    for key in keys {
        if !told.contains(&key) {
            told.push(key);
        }
    }
    if told.len() == had {
        return;
    }
    if let Err(e) = std::fs::create_dir_all(at).and_then(|()| boxed::write_lines(&file, &told)) {
        eprintln!("trindle-boxed: {}: what was shown could not be kept: {e}", at.display());
    }
}

pub fn turned(kind: Kind, at: &Path, key: &str) {
    let all = access::FLATPAK.iter().map(|p| p.key).chain([MAY_RECORD]);
    let keys: Vec<&str> = match (kind, key) {
        (_, access::SANDBOX_OFF) => return,
        (Kind::Flathub, access::FLATHUB_ALL) => all.collect(),
        (Kind::Flathub, "sound" | "devices") => vec![key, MAY_RECORD],
        _ => vec![key],
    };
    tell(at, keys.into_iter().map(String::from));
}

fn may_call(kind: Kind, now: &[String]) -> bool {
    let has = |key: &str| now.iter().any(|k| k == key);
    kind != Kind::Flathub && has("sound") && has("network") && !has(CAMERA)
}

fn told(kind: Kind, id: &str) -> Vec<String> {
    boxed::lines_at(&kind.place(id).join(TOLD))
}

pub fn show(kind: Kind, id: &str) {
    let Some((_, word)) = Kind::ALL.into_iter().find(|(k, _)| *k == kind) else { return };
    if !due(kind.allowed(id), &told(kind, id)).is_empty() {
        crate::common::run::spawn(&["trindle-boxed", "--allowed", word, id]);
    }
}

fn runs_file(kind: Kind, id: &str) -> PathBuf {
    let word = Kind::ALL.into_iter().find(|(k, _)| *k == kind).map_or("", |(_, word)| word);
    super::pulse_guard::runtime_dir().join(format!("trindle-runs-{word}-{id}"))
}

pub fn runs(kind: Kind, id: &str) -> Option<File> {
    runs_at(&runs_file(kind, id))
}

fn runs_at(at: &Path) -> Option<File> {
    question_turn::open(at).ok().filter(|f| question_turn::wait_for(f, libc::LOCK_SH))
}

#[derive(Clone, Debug, PartialEq)]
struct Line {
    key: String,
    words: String,
    on: bool,
    changed: bool,
    failed: bool,
}

#[derive(Clone)]
enum Msg {
    Set(usize, bool),
    Close,
}

struct Allowed {
    kind: Kind,
    id: String,
    name: String,
    icons: Vec<String>,
    lines: Vec<Line>,
    close: Rc<dyn Fn()>,
}

impl App for Allowed {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Set(i, on) => {
                let Some(l) = self.lines.get_mut(i) else { return };
                let kept = self.kind.allow(&self.id, &l.key, on);
                l.failed = kept.is_err();
                if let Err(e) = kept {
                    eprintln!("trindle-boxed: {}: {} could not be saved: {e}", self.id, l.key);
                    return;
                }
                l.on = on;
                l.changed |= from_next(self.kind, &l.key);
                turned(self.kind, &self.kind.place(&self.id), &l.key);
            }
            Msg::Close => (self.close)(),
        }
    }

    fn view(&self) -> Node<Msg> {
        view_of(&self.name, &self.icons, &self.lines)
    }
}

fn from_next(kind: Kind, key: &str) -> bool {
    !(key == boxed::mic::MICROPHONE || key == "sound" && kind != Kind::Flathub)
}

fn said(lines: &[Line]) -> Node<Msg> {
    if lines.iter().any(|l| l.failed) {
        return label(t!("store-sandbox-not-saved")).tone(Tone::Problem).width(Length::Fill);
    }
    if lines.iter().any(|l| l.changed) { label(t!("store-first-next")).width(Length::Fill) } else { space() }
}

fn beside(right_to_left: bool) -> Edges {
    if right_to_left { Edges::LEFT } else { Edges::RIGHT }
}

fn view_of(name: &str, icons: &[String], lines: &[Line]) -> Node<Msg> {
    let line = |key: &str, end: Node<Msg>| {
        row(vec![icon_circle(access::icon(key).to_string()), form_label(access::title(key).to_string()).width(Length::Fill), end]).gap(GAP).centred()
    };
    let mut rows: Vec<Node<Msg>> = lines.iter().enumerate()
        .map(|(i, l)| match l.key.as_str() {
            MAY_RECORD => line("microphone", note(t!("store-first-may-record"))),
            _ => line(&l.words, switch(l.on, access::title(&l.words), move |on| Msg::Set(i, on))),
        }).collect();
    if lines.iter().any(|l| l.words == "sound") && !lines.iter().any(|l| l.words == "microphone") {
        rows.push(line("microphone", note(t!("store-first-asks"))));
    }
    let title = headline(t!("store-first-title", app = one_line(name))).width(Length::Fill);
    over_screen::framed(column(vec![
        row(vec![app_icon(icons.to_vec(), ICON), title]).gap(16.0).centred(),
        scroll("allowed", column(super::listing::rows(rows)).gap(4.0)),
        row(vec![said(lines), word_button(t!("store-first-close")).on_press(Msg::Close)]).gap(GAP).centred(),
    ]).gap(16.0)).on_escape(Msg::Close)
}

impl Line {
    fn new(kind: Kind, key: &str, on: bool) -> Line {
        Line { key: key.to_string(), words: kind.words(key).to_string(), on, changed: false, failed: false }
    }
}

fn lines_for(kind: Kind, keys: &[String]) -> Vec<Line> {
    let line = |key: &str, on| Line::new(kind, key, on);
    let camera = may_call(kind, keys).then(|| line(CAMERA, false));
    let mut all: Vec<Line> = keys.iter().map(|k| line(k, true)).chain(camera).collect();
    all.sort_by_key(|l| l.key == boxed::mic::MICROPHONE);
    all
}

fn heard_of_the_microphone(kind: Kind, id: &str, lines: &mut Vec<Line>) {
    let has = |key: &str| lines.iter().position(|l| l.key == key);
    let (at, sound) = (has(boxed::mic::MICROPHONE), has("sound").is_some());
    if kind == Kind::Flathub || at.is_none() && !sound {
        return;
    }
    let now = boxed::mic::settled(&kind.place(id)).or((!sound).then_some(false));
    match (at, now) {
        (Some(at), Some(on)) => lines[at].on = on,
        (None, Some(on)) => lines.push(Line::new(kind, boxed::mic::MICROPHONE, on)),
        (Some(at), None) => drop(lines.remove(at)),
        (None, None) => {}
    }
}

fn heard_of_the_rest(kind: Kind, id: &str, lines: &mut Vec<Line>) {
    let now = kind.allowed(id);
    for l in lines.iter_mut().filter(|l| ![MAY_RECORD, boxed::mic::MICROPHONE].contains(&l.key.as_str())) {
        let on = now.contains(&l.key);
        if l.on != on {
            (l.on, l.changed, l.failed) = (on, l.changed || from_next(kind, &l.key), false);
        }
    }
    heard_of_the_microphone(kind, id, lines);
}

struct Beside {
    kind: Kind,
    id: String,
    events: Loop,
    display: Rc<Display>,
    fader: Fader,
    shown: Held<Allowed>,
    out: Cell<bool>,
    stood: RefCell<Vec<Option<[i64; 4]>>>,
    ending: Cell<bool>,
}

impl Beside {
    fn new(kind: Kind, id: &str, events: &Loop, display: Rc<Display>) -> Rc<Beside> {
        Rc::new(Beside {
            kind, id: id.to_string(), events: events.clone(), display, fader: Fader::default(), shown: Held::default(), out: Cell::new(true), stood: RefCell::default(),
            ending: Cell::new(false),
        })
    }

    fn question(self: &Rc<Self>, out: bool) {
        if self.ending.get() || self.out.replace(out) == out {
            return;
        }
        if out {
            return self.fader.fade(&self.events, &self.shown, false);
        }
        if self.shown.borrow().is_none() && !self.open() {
            return self.events.quit();
        }
        if let Some(shown) = &*self.shown.borrow() {
            shown.change(|a| heard_of_the_microphone(a.kind, &a.id, &mut a.lines));
            shown.window.set_visible(true);
        }
        self.fader.fade(&self.events, &self.shown, true);
    }

    fn look(&self) {
        if let Some(shown) = &*self.shown.borrow() {
            let now = boxed::stands_of(self.kind.kept_in(&self.id));
            if self.stood.replace(now.clone()) != now {
                shown.change(|a| heard_of_the_rest(a.kind, &a.id, &mut a.lines));
            }
        }
    }

    fn leave(&self) {
        if self.ending.replace(true) {
            return;
        }
        let events = self.events.clone();
        self.fader.fade_then(&self.events, &self.shown, false, move || events.quit());
    }

    fn open(self: &Rc<Self>) -> bool {
        let (kind, id) = (self.kind, &self.id);
        self.stood.replace(boxed::stands_of(kind.kept_in(id)));
        let keys = due(kind.allowed(id), &told(kind, id));
        if keys.is_empty() {
            return false;
        }
        let (name, icons) = boxed::opening::face_of(kind, id);
        let mut lines = lines_for(kind, &keys);
        heard_of_the_microphone(kind, id, &mut lines);
        let edges = beside(crate::ring::bar::right_to_left(&crate::toolkit::lang::in_use()));
        let shape = Shape::Panel(Panel {
            layer: Layer::Overlay, edges, keep: -1, margins: [0; 4], keys: Keys::OnClick,
            name: "trindle-permissions".into(), screen: None,
        });
        let (count, shows) = (lines.len() + 1, lines.iter().map(|l| l.key.clone()).collect::<Vec<_>>());
        let me = Rc::downgrade(self);
        let close = Rc::new(move || if let Some(me) = me.upgrade() { me.leave() });
        let app = Allowed { kind, id: id.clone(), name, icons, lines, close };
        let Some(shown) = over_screen::open_list(&self.events, &self.display, shape, WIDTH, count, app) else { return false };
        shown.set_shown(0.0);
        let quit = self.events.clone();
        shown.window.on_close(move || quit.quit());
        *self.shown.borrow_mut() = Some(shown);
        tell(&kind.place(id), shows);
        true
    }
}

fn stand(beside: &Rc<Beside>, runs: &Path, turn: &Path) -> std::io::Result<()> {
    let events = &beside.events;
    let (me, runs) = (beside.clone(), question_turn::open(runs)?);
    let ended = events.post(move |()| me.leave());
    crate::common::places::started(move || {
        question_turn::wait_for(&runs, libc::LOCK_EX);
        drop(runs);
        ended.send(());
    });
    let me = beside.clone();
    events.every(LOOK_EVERY, move || {
        me.look();
        Flow::Continue
    });
    let me = beside.clone();
    let heard = events.post(move |out| me.question(out));
    if !question_turn::follow(turn, move |out| heard.send(out)) {
        beside.question(false);
    }
    Ok(())
}

pub fn main(kind: &str, id: &str) -> i32 {
    let Some((kind, _)) = Kind::ALL.into_iter().find(|(_, word)| *word == kind) else { return 2 };
    let named = match kind {
        Kind::Deb => super::deb::valid_name(id),
        Kind::AppImage => super::loose::id_for(id) == id,
        Kind::Flathub => access::plain_app_id(id),
    };
    if !named {
        return 2;
    }
    if due(kind.allowed(id), &told(kind, id)).is_empty() {
        return 0;
    }
    let events = Loop::new();
    let gone = events.clone();
    let Some(display) = crate::common::screen::connect(&events, move || gone.quit()) else { return 1 };
    if let Err(e) = stand(&Beside::new(kind, id, &events, display), &runs_file(kind, id), &question_turn::file()) {
        eprintln!("trindle-boxed: {id}: whether it still runs cannot be known: {e}");
        return 1;
    }
    events.run();
    0
}

#[cfg(test)]
#[path = "first_opening_tests.rs"]
mod tests;
