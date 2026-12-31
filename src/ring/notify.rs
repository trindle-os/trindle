//! Notifications.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::time::Duration;

use zbus::zvariant::{Structure, Value};

use crate::toolkit::bus::{Asked, Bus, Offer, Props, Served};
use crate::toolkit::event::Post;

use super::ctx::Ctx;

use crate::common::files::{set_setting, setting};
use crate::toolkit::t;

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

const KEEP: usize = 60;

pub fn how_long_choices() -> [(&'static str, String); 6] {
    [
        ("3", t!("ring-notify-seconds", n = 3)),
        ("5", t!("ring-notify-seconds", n = 5)),
        ("8", t!("ring-notify-seconds", n = 8)),
        ("10", t!("ring-notify-seconds", n = 10)),
        ("15", t!("ring-notify-seconds", n = 15)),
        ("0", t!("ring-notify-until-closed").to_string()),
    ]
}
const LONG_DEFAULT: i32 = 5;

const EXPIRED: u32 = 1;
const DISMISSED: u32 = 2;
const CLOSED_BY_CALL: u32 = 3;

const XML: &str = r#"
  <interface name="org.freedesktop.Notifications">
    <method name="GetCapabilities">
      <arg type="as" direction="out"/>
    </method>
    <method name="Notify">
      <arg type="s" direction="in"/>
      <arg type="u" direction="in"/>
      <arg type="s" direction="in"/>
      <arg type="s" direction="in"/>
      <arg type="s" direction="in"/>
      <arg type="as" direction="in"/>
      <arg type="a{sv}" direction="in"/>
      <arg type="i" direction="in"/>
      <arg type="u" direction="out"/>
    </method>
    <method name="CloseNotification">
      <arg type="u" direction="in"/>
    </method>
    <method name="GetServerInformation">
      <arg type="s" direction="out"/>
      <arg type="s" direction="out"/>
      <arg type="s" direction="out"/>
      <arg type="s" direction="out"/>
    </method>
    <signal name="NotificationClosed"><arg type="u"/><arg type="u"/></signal>
    <signal name="ActionInvoked"><arg type="u"/><arg type="s"/></signal>
    <signal name="ActivationToken"><arg type="u"/><arg type="s"/></signal>
  </interface>
"#;

#[derive(Clone)]
pub struct Note {
    pub id: u32,
    pub app: String,
    pub icon: String,
    pub desktop: String,
    pub summary: String,
    pub body: String,
    pub at: crate::common::clock::Local,
    pub urgent: bool,
    pub pinned: bool,
    pub handoff: String,
    pub drive: String,
    pub allow: String,
    pub clicker: bool,
    pub settings: String,
}

impl Note {
    pub fn when(&self) -> String {
        let days = crate::common::clock::Local::now().day_number() - self.at.day_number();
        let clock = self.at.line(crate::toolkit::lang::format::Pattern::Clock);
        match days {
            0 => clock,
            1 => t!("ring-notify-yesterday", clock = clock),
            _ => self.at.line(crate::toolkit::lang::format::Pattern::WeekdayClock),
        }
    }
}

#[derive(Default)]
struct State {
    notes: Vec<Note>,
    next: u32,
    bus: Option<Bus>,
    served: Option<Served>,
    listeners: Vec<Rc<dyn Fn(&Note)>>,
    gone: Vec<Rc<dyn Fn(u32)>>,
    pins: Vec<Rc<dyn Fn(u32, bool)>>,
    defaults: HashSet<u32>,
    processes: HashMap<u32, String>,
    owners: HashMap<u32, String>,
    lp: Option<crate::toolkit::event::Loop>,
    ctx: Option<std::rc::Weak<Ctx>>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { next: 1, ..State::default() });
}

pub fn list() -> Vec<Note> {
    STATE.with(|s| s.borrow().notes.clone())
}

pub fn forget(id: u32) {
    STATE.with(|s| s.borrow_mut().notes.retain(|n| n.id != id));
    closed(id, DISMISSED);
}

pub fn closed_by_person(id: u32) {
    if list().iter().any(|n| n.id == id && !n.settings.is_empty()) {
        forget(id);
    }
}

pub fn set_pinned(id: u32, pinned: bool) {
    let changed = STATE.with(|s| {
        let mut st = s.borrow_mut();
        match st.notes.iter_mut().find(|n| n.id == id) {
            Some(n) if n.pinned != pinned => {
                n.pinned = pinned;
                true
            }
            _ => false,
        }
    });
    if changed {
        let told: Vec<Rc<dyn Fn(u32, bool)>> = STATE.with(|s| s.borrow().pins.clone());
        for f in told {
            f(id, pinned);
        }
    }
}

pub fn on_pinned(f: impl Fn(u32, bool) + 'static) {
    STATE.with(|s| s.borrow_mut().pins.push(Rc::new(f)));
}

pub fn clear() {
    let ids: Vec<u32> = STATE.with(|s| {
        let mut st = s.borrow_mut();
        let ids = st.notes.iter().filter(|n| !n.pinned).map(|n| n.id).collect();
        st.notes.retain(|n| n.pinned);
        ids
    });
    for id in ids {
        closed(id, DISMISSED);
    }
}

pub fn on_new(f: impl Fn(&Note) + 'static) {
    STATE.with(|s| s.borrow_mut().listeners.push(Rc::new(f)));
}

pub fn on_gone(f: impl Fn(u32) + 'static) {
    STATE.with(|s| s.borrow_mut().gone.push(Rc::new(f)));
}

pub fn showing() -> bool {
    setting("notifications") != "off"
}

pub fn set_showing(on: bool) -> std::io::Result<()> {
    set_setting("notifications", if on { "on" } else { "off" })
}

pub fn how_long(urgent: bool) -> i32 {
    if urgent {
        return 0;
    }
    let saved = setting("notification_seconds");
    match how_long_choices().iter().any(|(v, _)| *v == saved) {
        true => saved.parse().unwrap_or(LONG_DEFAULT),
        false => LONG_DEFAULT,
    }
}

pub fn how_long_setting() -> String {
    let saved = setting("notification_seconds");
    match how_long_choices().iter().any(|(v, _)| *v == saved) {
        true => saved,
        false => LONG_DEFAULT.to_string(),
    }
}

pub fn corner_choices() -> [(&'static str, &'static str); 4] {
    [
        ("bottom-right", t!("ring-notify-bottom-right")),
        ("bottom-left", t!("ring-notify-bottom-left")),
        ("top-left", t!("ring-notify-top-left")),
        ("top-right", t!("ring-notify-top-right")),
    ]
}

pub fn corner_setting() -> String {
    let saved = setting("notification_corner");
    match corner_choices().iter().any(|(v, _)| *v == saved) {
        true => saved,
        false => corner_choices()[0].0.to_string(),
    }
}

pub fn set_corner(value: &str) -> std::io::Result<()> {
    set_setting("notification_corner", value)
}

pub fn set_how_long(value: &str) -> std::io::Result<()> {
    set_setting("notification_seconds", value)
}

const ACCESS_DENIED: &str = "org.freedesktop.DBus.Error.AccessDenied";
const NOT_YOURS: &str = "not-the-senders-notification";

fn closed(id: u32, why: u32) {
    let (bus, owner) = STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.defaults.remove(&id);
        st.processes.remove(&id);
        (st.bus.clone(), st.owners.remove(&id))
    });
    if let (Some(bus), Some(owner)) = (bus, owner) {
        let _ = bus.emit_to(&owner, PATH, NAME, "NotificationClosed", &(id, why));
    }
}

const READ_MOST: usize = 4096;

fn text(fields: &[Value], i: usize) -> String {
    match fields.get(i) {
        Some(Value::Str(s)) => s.as_str().chars().take(READ_MOST).collect(),
        _ => String::new(),
    }
}

pub const SUMMARY_MOST: usize = 80;
pub const BODY_MOST: usize = 240;
pub const LINES_MOST: usize = 8;

pub(crate) fn plain(text: String, most: usize) -> String {
    let (mut out, mut lines, mut blanks) = (String::new(), 1, 0);
    for c in text.chars().take(READ_MOST) {
        let c = match c { '\t' => ' ', '\u{2028}' | '\u{2029}' => '\n', c => c };
        if c == '\r' || (c != '\n' && c.is_control()) || ('\u{202A}'..='\u{202E}').contains(&c) || ('\u{2066}'..='\u{2069}').contains(&c) {
            continue;
        }
        blanks = if c == '\n' { blanks + 1 } else { 0 };
        if c == '\n' && (blanks > 2 || lines >= LINES_MOST) {
            continue;
        }
        lines += usize::from(c == '\n');
        out.push(c);
    }
    clipped(out.trim_end().to_string(), most)
}

pub(crate) fn line(text: String, most: usize) -> String {
    let text: String = text.chars().take(READ_MOST).collect();
    let words: Vec<&str> = text.split(['\n', '\r', '\u{2028}', '\u{2029}']).filter(|l| !l.is_empty()).collect();
    plain(words.join(" "), most)
}

const WORD_BACK: usize = 24;

fn clipped(text: String, most: usize) -> String {
    let Some((mut at, next)) = text.char_indices().nth(most) else { return text };
    if !next.is_whitespace() {
        let near = text[..at].char_indices().rev().take(WORD_BACK).find(|(_, c)| c.is_whitespace()).map(|(i, _)| i);
        match near {
            Some(i) => at = i,
            None => {
                while at > 0 && (joins(text[at..].chars().next().unwrap_or(' ')) || text[..at].ends_with('\u{200D}')) {
                    at = text[..at].char_indices().next_back().map_or(0, |(i, _)| i);
                }
            }
        }
    }
    format!("{}\u{2026}", text[..at].trim_end())
}

fn joins(c: char) -> bool {
    matches!(c as u32,
        0x0300..=0x036F | 0x0483..=0x0489 | 0x0591..=0x05C7 | 0x0610..=0x061A | 0x064B..=0x065F | 0x0670 | 0x06D6..=0x06ED
        | 0x0900..=0x0903 | 0x093A..=0x094F | 0x0951..=0x0957 | 0x0962..=0x0963 | 0x0981..=0x0983 | 0x09BC..=0x09D7 | 0x09E2..=0x09E3
        | 0x0E31 | 0x0E34..=0x0E3A | 0x0E47..=0x0E4E | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x200C..=0x200D | 0x20D0..=0x20FF
        | 0x3099..=0x309A | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F | 0x1F3FB..=0x1F3FF | 0xE0100..=0xE01EF)
}

fn arrived(fields: &[Value]) -> Note {
    let hint = |key: &str| -> Option<Value> {
        let Some(Value::Dict(d)) = fields.get(6) else { return None };
        d.iter().find(|(k, _)| matches!(k, Value::Str(s) if s.as_str() == key)).map(|(_, v)| match v {
            Value::Value(inner) => (**inner).clone(),
            v => v.clone(),
        })
    };
    let hint_string = |key: &str| match hint(key) {
        Some(Value::Str(s)) => s.as_str().chars().take(READ_MOST).collect(),
        _ => String::new(),
    };
    let urgency = match hint("urgency") {
        Some(Value::U8(n)) => n,
        _ => 1,
    };
    let mut icon = text(fields, 2);
    if icon.is_empty() {
        icon = hint_string("image-path");
    }
    Note {
        id: 0,
        app: text(fields, 0),
        icon,
        desktop: hint_string("desktop-entry"),
        summary: text(fields, 3),
        body: text(fields, 4),
        at: crate::common::clock::Local::now(),
        urgent: urgency >= 2,
        pinned: false,
        handoff: String::new(),
        drive: String::new(),
        allow: String::new(),
        clicker: false,
        settings: String::new(),
    }
}

fn next_id(st: &mut State) -> u32 {
    loop {
        let id = st.next;
        st.next = id.checked_add(1).unwrap_or(1);
        if id != 0 && !st.notes.iter().any(|n| n.id == id) {
            return id;
        }
    }
}

fn owns(st: &State, id: u32, owner: Option<&str>) -> bool {
    owner != Some("") && st.notes.iter().any(|n| n.id == id) && st.owners.get(&id).map(String::as_str) == owner
}

fn keep(mut note: Note, replaces: u32, owner: Option<&str>) -> Note {
    for one in [&mut note.app, &mut note.icon, &mut note.desktop, &mut note.summary] {
        *one = line(std::mem::take(one), SUMMARY_MOST);
    }
    note.body = plain(std::mem::take(&mut note.body), BODY_MOST);
    let dropped = STATE.with(|s| {
        let mut st = s.borrow_mut();
        note.id = if owns(&st, replaces, owner) { replaces } else { next_id(&mut st) };
        match owner {
            Some(o) => st.owners.insert(note.id, o.to_string()),
            None => st.owners.remove(&note.id),
        };
        note.pinned = st.notes.iter().any(|n| n.id == note.id && n.pinned);
        st.notes.retain(|n| n.id != note.id);
        st.notes.insert(0, note.clone());
        let mut dropped = Vec::new();
        while st.notes.len() > KEEP {
            match st.notes.iter().rposition(|n| !n.pinned && n.settings.is_empty()) {
                Some(i) => dropped.push(st.notes.remove(i).id),
                None => break,
            }
        }
        dropped
    });
    for id in dropped {
        closed(id, EXPIRED);
    }
    note
}

pub fn restore(app: &str, icon: &str, desktop: &str, summary: &str, body: &str, pinned: bool) -> Note {
    let note = Note {
        id: 0, app: app.into(), icon: icon.into(), desktop: desktop.into(), summary: summary.into(), body: body.into(),
        at: crate::common::clock::Local::now(), urgent: false, pinned: false,
        handoff: String::new(), drive: String::new(), allow: String::new(), clicker: false, settings: String::new(),
    };
    let mut note = keep(note, 0, None);
    if pinned {
        set_pinned(note.id, true);
        note.pinned = true;
    }
    note
}

pub fn say_here(summary: &str, body: &str) {
    say_with(summary, body, crate::settings::ui::UPDATE_ICON, String::new());
}

pub fn say_crash(summary: &str, body: &str, handoff: String) {
    say_with(summary, body, "dialog-warning-symbolic", handoff);
}

pub fn say_as(app: &str, icon: &str, summary: &str, body: &str) {
    say_from(app, summary, body, icon, String::new());
}

fn say_with(summary: &str, body: &str, icon: &str, handoff: String) {
    say_from("Trindle", summary, body, icon, handoff);
}

fn say_from(app: &str, summary: &str, body: &str, icon: &str, handoff: String) {
    let note = Note {
        id: 0,
        app: app.into(),
        icon: icon.into(),
        desktop: String::new(),
        summary: summary.into(),
        body: body.into(),
        at: crate::common::clock::Local::now(),
        urgent: false,
        pinned: false,
        handoff,
        drive: String::new(),
        allow: String::new(),
        clicker: false,
        settings: String::new(),
    };
    let note = keep(note, 0, None);
    tell_everyone(&note);
}

pub fn say_allow(app: &str, icon: &str, summary: &str, body: &str, plugin: &str, replaces: u32) -> u32 {
    let note = Note {
        id: 0,
        app: app.into(),
        icon: icon.into(),
        desktop: String::new(),
        summary: summary.into(),
        body: body.into(),
        at: crate::common::clock::Local::now(),
        urgent: false,
        pinned: false,
        handoff: String::new(),
        drive: String::new(),
        allow: plugin.into(),
        clicker: false,
        settings: String::new(),
    };
    let note = keep(note, replaces, None);
    tell_everyone(&note);
    note.id
}

pub fn say_drive(summary: &str, drive: &str) -> u32 {
    let note = Note {
        id: 0,
        app: "Trindle".into(),
        icon: "drive-removable-media-symbolic".into(),
        desktop: String::new(),
        summary: summary.into(),
        body: String::new(),
        at: crate::common::clock::Local::now(),
        urgent: false,
        pinned: false,
        handoff: String::new(),
        drive: drive.into(),
        allow: String::new(),
        clicker: false,
        settings: String::new(),
    };
    let note = keep(note, 0, None);
    tell_everyone(&note);
    note.id
}

pub fn say_settings(summary: &str, body: &str, panel: &str) -> u32 {
    let note = Note {
        id: 0,
        app: "Trindle".into(),
        icon: crate::common::icons::SETTINGS_ICON.into(),
        desktop: String::new(),
        summary: summary.into(),
        body: body.into(),
        at: crate::common::clock::Local::now(),
        urgent: false,
        pinned: false,
        handoff: String::new(),
        drive: String::new(),
        allow: String::new(),
        clicker: false,
        settings: panel.into(),
    };
    let note = keep(note, 0, None);
    tell_everyone(&note);
    note.id
}

pub fn open_settings(panel: &str) {
    crate::common::run::spawn(&["trindle-settings", "--panel", panel]);
}

pub fn say_clicker() {
    let note = Note {
        id: 0,
        app: "Trindle".into(),
        icon: "input-mouse-symbolic".into(),
        desktop: String::new(),
        summary: t!("ring-clicker-on").into(),
        body: String::new(),
        at: crate::common::clock::Local::now(),
        urgent: true,
        pinned: false,
        handoff: String::new(),
        drive: String::new(),
        allow: String::new(),
        clicker: true,
        settings: String::new(),
    };
    let note = keep(note, 0, None);
    tell_everyone(&note);
}

thread_local! {
    static CLICKER_AGAIN: RefCell<Option<Post<()>>> = const { RefCell::new(None) };
}

pub fn clicker_again(again: Post<()>) {
    CLICKER_AGAIN.with(|a| *a.borrow_mut() = Some(again));
}

pub fn turn_off_clicker() {
    std::thread::spawn(|| {
        if let Err(why) = crate::plugins::press_asks::clicker_off() {
            eprintln!("trindle-ring: the clicking helper was not switched off: {why}");
        }
    });
}

pub fn keep_clicker() {
    let again = CLICKER_AGAIN.with(|a| a.borrow().clone());
    std::thread::spawn(move || {
        if let Err(why) = crate::plugins::press_asks::clicker_keep() {
            eprintln!("trindle-ring: the clicking helper was not kept: {why}");
            if let Some(again) = again {
                again.send(());
            }
        }
    });
}

pub fn take_back(id: u32) {
    forget(id);
    let gone = STATE.with(|s| s.borrow().gone.clone());
    for g in gone {
        g(id);
    }
}

pub fn has_default(id: u32) -> bool {
    STATE.with(|s| s.borrow().defaults.contains(&id))
}

pub fn process_of(id: u32) -> Option<String> {
    STATE.with(|s| s.borrow().processes.get(&id).cloned())
}

fn as_its_box(note: &mut Note, boxed: Option<&str>) {
    let ctx = STATE.with(|s| s.borrow().ctx.as_ref().and_then(std::rc::Weak::upgrade));
    let all = ctx.map(|c| c.apps()).unwrap_or_default();
    let found = boxed.and_then(|b| crate::common::removal::box_launcher(&all, b));
    note.app = found.map(|e| e.name.clone()).filter(|n| !n.to_lowercase().contains("trindle"))
        .unwrap_or_else(|| t!("report-app-other").to_string());
    note.desktop = found.filter(|e| !e.name.to_lowercase().contains("trindle")).map(|e| e.key().to_string()).unwrap_or_default();
    note.icon.clear();
}

pub fn clicked(id: u32) -> bool {
    let (bus, owner) = STATE.with(|s| (s.borrow().bus.clone(), s.borrow().owners.get(&id).cloned()));
    let (Some(bus), Some(owner), true) = (bus, owner, has_default(id)) else { return false };
    crate::common::run::vouched(move |token| {
        for signal in signals(id, token) {
            let _ = match signal {
                Signal::Token(id, t) => bus.emit_to(&owner, PATH, NAME, "ActivationToken", &(id, t)),
                Signal::Action(id) => bus.emit_to(&owner, PATH, NAME, "ActionInvoked", &(id, "default")),
            };
        }
    });
    true
}

#[derive(Debug, PartialEq)]
enum Signal {
    Token(u32, String),
    Action(u32),
}

fn signals(id: u32, token: Option<String>) -> Vec<Signal> {
    token.into_iter().map(|t| Signal::Token(id, t)).chain(std::iter::once(Signal::Action(id))).collect()
}

fn tell_everyone(note: &Note) {
    let listeners = STATE.with(|s| s.borrow().listeners.clone());
    for l in listeners {
        l(note);
    }
}

pub fn start(ctx: &Rc<Ctx>) {
    let Some(bus) = ctx.session.clone() else { return };
    let offer = Offer {
        name: NAME.into(),
        xml: XML.trim().into(),
        call: Box::new(answer),
        props: Box::new(Props::new),
        set: None,
    };
    let Ok(served) = bus.serve(PATH, offer) else { return };
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.bus = Some(bus.clone());
        st.served = Some(served);
        st.lp = Some(ctx.lp.clone());
        st.ctx = Some(Rc::downgrade(ctx));
    });
    const ALLOW_REPLACEMENT_AND_REPLACE: u32 = 1 | 2;
    bus.call("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus")
        .method("RequestName", &(NAME, ALLOW_REPLACEMENT_AND_REPLACE), false, None, &ctx.lp, |r| {
            let got = r.ok().and_then(|m| m.body().deserialize::<u32>().ok());
            if !matches!(got, Some(1) | Some(4)) {
                eprintln!("trindle-ring: something else is already answering notifications");
            }
        });
}

fn close_asked(id: u32, sender: &str) -> bool {
    let gone = STATE.with(|s| {
        let mut st = s.borrow_mut();
        if !owns(&st, id, Some(sender)) {
            return None;
        }
        st.notes.retain(|n| n.id != id);
        Some(st.gone.clone())
    });
    let Some(gone) = gone else { return false };
    closed(id, CLOSED_BY_CALL);
    for g in gone {
        g(id);
    }
    true
}

const WHO_WAIT: Duration = Duration::from_secs(5);
const MOST_WAITING: usize = 64;
const BUSY: &str = "org.freedesktop.DBus.Error.LimitsExceeded";
const TOO_MANY: &str = "too-many-notifications-waiting";

struct InOrder<T, W> {
    queue: VecDeque<(T, Rc<RefCell<Option<W>>>)>,
}

impl<T, W> Default for InOrder<T, W> {
    fn default() -> Self {
        InOrder { queue: VecDeque::new() }
    }
}

impl<T, W> InOrder<T, W> {
    fn wait(&mut self, item: T) -> Result<Rc<RefCell<Option<W>>>, T> {
        if self.queue.len() >= MOST_WAITING {
            return Err(item);
        }
        let slot = Rc::new(RefCell::new(None));
        self.queue.push_back((item, slot.clone()));
        Ok(slot)
    }

    fn next(&mut self) -> Option<(T, W)> {
        let answer = self.queue.front()?.1.borrow_mut().take()?;
        self.queue.pop_front().map(|(item, _)| (item, answer))
    }
}

thread_local! {
    static WAITING: RefCell<InOrder<Asked, crate::common::caller::Who>> = RefCell::default();
}

fn arrive_in_order() {
    while let Some((asked, who)) = WAITING.with(|w| w.borrow_mut().next()) {
        arrive(asked, who);
    }
}

fn arrive(asked: Asked, who: crate::common::caller::Who) {
    use crate::common::caller::Who;
    let sender = asked.sender();
    let (note, default) = {
        let body = asked.message().body();
        let fields = body.deserialize::<Structure>().map(|s| s.into_fields()).unwrap_or_default();
        let replaces = match fields.get(1) {
            Some(Value::U32(n)) => *n,
            _ => 0,
        };
        let mut note = arrived(&fields);
        if let Who::Boxed(boxed) = &who {
            as_its_box(&mut note, boxed.as_deref());
        }
        let default = matches!(fields.get(5), Some(Value::Array(a)) if a.iter().step_by(2).any(|v| matches!(v, Value::Str(s) if s.as_str() == "default")));
        (keep(note, replaces, Some(&sender)), default)
    };
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        if default { st.defaults.insert(note.id) } else { st.defaults.remove(&note.id) };
        match who {
            Who::Program(name) => st.processes.insert(note.id, name),
            Who::Boxed(_) => st.processes.remove(&note.id),
        };
    });
    asked.reply(&(note.id,));
    tell_everyone(&note);
}

fn answer(asked: Asked) {
    match asked.member().as_str() {
        "Notify" => {
            let (bus, lp) = STATE.with(|s| (s.borrow().bus.clone(), s.borrow().lp.clone()));
            let (Some(bus), Some(lp)) = (bus, lp) else { return arrive(asked, crate::common::caller::Who::Boxed(None)) };
            let sender = asked.sender();
            let slot = match WAITING.with(|w| w.borrow_mut().wait(asked)) {
                Ok(slot) => slot,
                Err(asked) => return asked.fail(BUSY, TOO_MANY),
            };
            crate::common::caller::process_of(&bus, &lp, &sender, Some(WHO_WAIT), move |held| {
                    *slot.borrow_mut() = Some(held.map_or(crate::common::caller::Who::Boxed(None), |h| h.who()));
                    arrive_in_order();
                });
        }
        "CloseNotification" => {
            let id = asked.message().body().deserialize::<u32>().unwrap_or(0);
            if close_asked(id, &asked.sender()) {
                asked.reply(&());
            } else {
                asked.fail(ACCESS_DENIED, NOT_YOURS);
            }
        }
        "GetCapabilities" => {
            let caps = vec!["body".to_string(), "icon-static".to_string(), "persistence".to_string()];
            asked.reply(&(caps,));
        }
        "GetServerInformation" => {
            asked.reply(&("Trindle", "Trindle", env!("CARGO_PKG_VERSION"), "1.2"));
        }
        _ => asked.reply(&()),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn notes_waiting_on_their_sender_are_few_and_kept_in_order() {
        let mut line: super::InOrder<u32, &str> = super::InOrder::default();
        let slots: Vec<_> = (0..super::MOST_WAITING as u32).map(|n| line.wait(n).unwrap()).collect();
        assert_eq!(line.wait(999).err(), Some(999), "one more than the most was kept");
        *slots[1].borrow_mut() = Some("second");
        assert_eq!(line.next(), None, "the second went before the first");
        *slots[0].borrow_mut() = Some("first");
        assert_eq!(line.next(), Some((0, "first")));
        assert_eq!(line.next(), Some((1, "second")));
        assert_eq!(line.next(), None);
        assert!(line.wait(1000).is_ok(), "room again once some have gone");
    }

    use super::*;
    use std::collections::HashMap;
    use zbus::zvariant::StructureBuilder;

    #[test]
    fn the_time_of_a_note_follows_the_language() {
        use crate::toolkit::lang::{english, with_catalogue, Bundle, Catalogue};
        let mut note = Note { id: 1, app: String::new(), icon: String::new(), desktop: String::new(), summary: String::new(), body: String::new(),
            at: crate::common::clock::Local::at(crate::common::test_clock::unix()), urgent: false, pinned: false, handoff: String::new(), drive: String::new(), allow: String::new(), clicker: false, settings: String::new() };
        let made_up = "kit-date-pattern-clock = %H.%M\nkit-date-pattern-weekday-clock = %H.%M Zorday\nring-notify-yesterday = Hierau { $clock }\n";
        with_catalogue(Catalogue::new(Bundle::from_text("xx", made_up), english()), || {
            assert_eq!(note.when(), note.at.format("%H.%M"));
            note.at = crate::common::clock::Local::at(note.at.unix - 3 * 86_400);
            assert!(note.when().ends_with(" Zorday"), "{}", note.when());
        });
    }

    #[test]
    fn a_click_hands_the_pass_to_come_forward_before_the_action() {
        assert_eq!(signals(7, Some("abc".into())), [Signal::Token(7, "abc".into()), Signal::Action(7)]);
        assert_eq!(signals(7, None), [Signal::Action(7)]);
    }

    #[test]
    fn a_made_up_replaces_id_never_wraps_the_numbers_or_replaces_another() {
        let first = keep(arrived(&sent(-1, 1)), 0, None);
        let odd = keep(arrived(&sent(-1, 1)), u32::MAX, None);
        assert_ne!(odd.id, u32::MAX);
        assert_ne!(odd.id, first.id);
        assert_eq!(list().len(), 2);
        let again = keep(arrived(&sent(-1, 1)), first.id, None);
        assert_eq!(again.id, first.id);
        assert_eq!(list().len(), 2);
        STATE.with(|s| s.borrow_mut().next = u32::MAX);
        let (top, wrapped) = (keep(arrived(&sent(-1, 1)), 0, None).id, keep(arrived(&sent(-1, 1)), 0, None).id);
        assert_eq!(top, u32::MAX);
        assert!(wrapped != 0 && ![first.id, odd.id, top].contains(&wrapped));
        clear();
    }

    #[test]
    fn a_note_is_replaced_or_closed_only_by_the_connection_that_sent_it() {
        let note = || arrived(&sent(-1, 1));
        let (one, two) = (Some(":1.10"), Some(":1.11"));
        let mine = keep(note(), 0, one);
        let taken = keep(note(), mine.id, two);
        assert_ne!(taken.id, mine.id, "another sender's replaces_id makes a new note");
        assert_eq!(list().len(), 2);
        assert_eq!(keep(note(), mine.id, one).id, mine.id, "its own sender still replaces it");
        let ring = keep(note(), 0, None);
        assert_ne!(keep(note(), ring.id, one).id, ring.id, "no program replaces the ring's own");
        assert_ne!(keep(note(), mine.id, None).id, mine.id, "nor does the ring replace a program's");
        let before = list().len();
        for (id, sender) in [(mine.id, ":1.11"), (ring.id, ":1.10"), (u32::MAX, ":1.10"), (0, ":1.10")] {
            assert!(!close_asked(id, sender), "{sender} may not close {id}");
        }
        assert_eq!(list().len(), before, "a refused close takes nothing away");
        let nameless = keep(note(), 0, Some(""));
        assert_ne!(keep(note(), nameless.id, Some("")).id, nameless.id, "a sender with no name owns nothing");
        assert!(!close_asked(nameless.id, ""));
        assert!(close_asked(mine.id, ":1.10") && close_asked(taken.id, ":1.11"), "each closes its own");
        assert!(!list().iter().any(|n| n.id == mine.id || n.id == taken.id));
        assert!(!close_asked(mine.id, ":1.10"), "and only once");
        clear();
    }

    #[test]
    fn pressing_a_plugin_again_replaces_its_notice_and_a_plugin_cannot_raise_one_itself() {
        clear();
        let plugin = "org.example.Weather";
        let say = |replaces| say_allow("Weather", "", "Weather needs your permission", "It can't work yet.", plugin, replaces);
        let first = say(0);
        assert_eq!(say(first), first, "pressing again takes the place of the notice");
        assert_eq!(list().iter().filter(|n| n.allow == plugin).count(), 1, "never stacked");
        let mut hints: HashMap<String, Value<'static>> = HashMap::new();
        for key in ["allow", "x-trindle-allow", "plugin", "x-allow"] {
            hints.insert(key.into(), Value::new(plugin));
        }
        let fields = StructureBuilder::new().add_field("Weather".to_string()).add_field(0u32).add_field(String::new()).add_field("Weather needs your permission".to_string())
            .add_field(String::new()).add_field(Vec::<String>::new()).add_field(hints).add_field(-1i32).build().expect("a notification").into_fields();
        assert_eq!(arrived(&fields).allow, "", "Allow comes only from the press of the icon");
        let sent = keep(arrived(&fields), first, Some(":1.30"));
        assert_ne!(sent.id, first, "a program cannot take the place of the ring's notice either");
        let code = crate::common::source::code(include_str!("notify.rs"));
        assert_eq!(code.split("\n#[cfg(test)]\nmod tests {").next().unwrap().matches("allow: plugin.into()").count(), 1, "one place puts a plugin's id on a note");
        clear();
    }

    #[test]
    fn a_huge_name_icon_and_desktop_id_are_clipped_when_they_arrive() {
        let big = "w".repeat(1_000_000);
        let mut fields = sent(-1, 1);
        fields[0] = Value::new(big.clone());
        fields[2] = Value::new(big.clone());
        let n = keep(arrived(&fields), 0, None);
        assert_eq!((n.app.chars().count(), n.icon.chars().count()), (SUMMARY_MOST + 1, SUMMARY_MOST + 1));
        assert_eq!(restore(&big, &big, &big, "", "", false).desktop.chars().count(), SUMMARY_MOST + 1);
        clear();
    }

    #[test]
    fn a_huge_title_and_body_are_clipped_when_they_arrive() {
        let big = "w".repeat(1_000_000);
        let mut fields = sent(-1, 1);
        fields[3] = Value::new(big.clone());
        fields[4] = Value::new(big);
        let n = keep(arrived(&fields), 0, None);
        assert_eq!(n.summary.chars().count(), SUMMARY_MOST + 1);
        assert_eq!(n.body.chars().count(), BODY_MOST + 1);
        assert!(n.body.ends_with('\u{2026}'));
        assert_eq!(clipped("short".into(), 10), "short");
        assert_eq!(clipped("é".repeat(5), 5), "ééééé");
        clear();
    }

    #[test]
    fn a_cut_ends_at_a_whole_word_or_between_whole_letters() {
        assert_eq!(clipped("the quick brown fox".into(), 13), "the quick\u{2026}");
        assert_eq!(clipped("the quick brown fox".into(), 10), "the quick\u{2026}", "a cut just after a word's first letter drops the word");
        assert_eq!(clipped("一二三四五六七八九十".into(), 4), "一二三四\u{2026}");
        assert_eq!(clipped("abc".to_string() + "e\u{301}" + "fgh", 4), "abc\u{2026}", "an accent stays with its letter");
        assert_eq!(clipped("ab\u{1F44B}\u{1F3FD}cd".into(), 3), "ab\u{2026}", "a skin tone stays with its hand");
        assert_eq!(clipped("ab\u{1F468}\u{200D}\u{1F469}cd".into(), 4), "ab\u{2026}", "a joined pair is not split");
        assert_eq!(clipped("नमस्ते दुनिया".into(), 9), "नमस्ते\u{2026}");
        assert_eq!(clipped("کتاب بسیار خوبی است".into(), 12), "کتاب بسیار\u{2026}");
        assert_eq!(clipped("x".repeat(30), 10), format!("{}\u{2026}", "x".repeat(10)), "one long word is cut between letters");
    }

    #[test]
    fn every_kind_of_notification_is_capped() {
        let (big, lines) = ("w".repeat(1_000_000), "line\n".repeat(5000));
        say_here(&big, &lines);
        say_crash(&big, &big, String::new());
        say_as(&big, &big, &big, &big);
        say_allow(&big, &big, &big, &lines, "weather", 0);
        say_drive(&big, "/drive");
        let all = list();
        assert_eq!(all.len(), 5);
        for n in all {
            assert!(n.summary.chars().count() <= SUMMARY_MOST + 1 && n.app.chars().count() <= SUMMARY_MOST + 1 && n.icon.chars().count() <= SUMMARY_MOST + 1);
            assert!(n.body.chars().count() <= BODY_MOST + 1 && n.body.lines().count() <= LINES_MOST, "{}", n.body.lines().count());
        }
        clear();
    }

    #[test]
    fn what_a_program_sends_is_plain_words_with_no_controls_forced_direction_or_endless_lines() {
        assert_eq!(plain("a\u{7}b\u{1b}[31mc\r\nd\te".into(), 100), "ab[31mc\nd e");
        assert_eq!(plain("x\u{202E}gnp.exe\u{2066}y".into(), 100), "xgnp.exey");
        assert_eq!(plain("<b>bold</b> <a href=\"x\">y</a>".into(), 100), "<b>bold</b> <a href=\"x\">y</a>", "markup is only ever words");
        assert_eq!(plain("a\n\n\n\n\nb".into(), 100), "a\n\nb");
        let breaks = "line\n".repeat(5000);
        assert_eq!(plain(breaks, 10_000).lines().count(), LINES_MOST);
        assert_eq!(plain("שלום עולם مرحبا".into(), 100), "שלום עולם مرحبا", "right to left words are kept");
        let seps = "line\u{2028}".repeat(5000);
        assert_eq!(plain(seps, 10_000).lines().count(), LINES_MOST, "a line or paragraph separator is a line break");
        assert_eq!(plain("a\u{2029}\u{2029}\u{2029}\u{2029}b".into(), 100), "a\n\nb");
    }

    #[test]
    fn a_title_or_name_is_one_line() {
        assert_eq!(line("Backup\nstopped\r\nat\u{2028}disk\u{2029}three".into(), 100), "Backup stopped at disk three");
        let n = restore("App\nName", "", "", "One\ntwo\nthree", "body\nkept", false);
        assert!(!n.app.contains('\n') && !n.summary.contains('\n'));
        assert_eq!(n.body, "body\nkept");
    }

    fn on_a_bus(lp: &crate::toolkit::event::Loop, address: &str) -> Bus {
        let bus = Bus::at(lp, address).expect("the ring's connection to the test's own bus");
        let served = bus.serve(PATH, Offer { name: NAME.into(), xml: XML.trim().into(), call: Box::new(answer), props: Box::new(Props::new), set: None }).expect("served");
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            (st.bus, st.served, st.lp) = (Some(bus.clone()), Some(served), Some(lp.clone()));
        });
        let got = Rc::new(std::cell::Cell::new(false));
        let g = got.clone();
        bus.own(NAME, false, lp, move |ok| g.set(ok));
        assert!(crate::toolkit::bus::testing::until(lp, move || got.get()), "the name is the test's");
        bus
    }

    type Call<'a> = (&'a str, u32, &'a str, &'a str, &'a str, Vec<&'a str>, HashMap<&'a str, Value<'a>>, i32);

    fn send(lp: &crate::toolkit::event::Loop, from: &Bus, note: &Call) -> u32 {
        let got = Rc::new(std::cell::Cell::new(None));
        let g = got.clone();
        from.call(NAME, PATH, NAME).method("Notify", note, false, None, lp, move |r| g.set(Some(r.ok().and_then(|m| m.body().deserialize::<u32>().ok()).unwrap_or(0))));
        let g = got.clone();
        assert!(crate::toolkit::bus::testing::until(lp, move || g.get().is_some()), "the note is answered");
        got.get().unwrap_or(0)
    }

    #[test]
    fn a_boxed_app_is_never_shown_as_trindle_or_as_another_app() {
        use std::os::fd::AsRawFd;
        crate::common::needs::programs(&["xdg-dbus-proxy", "dbus-daemon"]);
        let d = crate::toolkit::bus::testing::own_daemon();
        assert!(d.1.starts_with("unix:path=/tmp/dbus-"), "the test's own bus: {}", d.1);
        let dir = crate::common::files::private_temp("boxed-note").unwrap();
        let socket = dir.join("bus");
        let (ready, theirs) = crate::common::run::pipe().unwrap();
        // SAFETY: only clears the close-on-exec flag of a descriptor this test owns.
        unsafe { libc::fcntl(theirs.as_raw_fd(), libc::F_SETFD, 0) };
        let address = d.1.split(',').next().unwrap().to_string();
        let mut proxy = std::process::Command::new("xdg-dbus-proxy")
            .args(crate::store::boxed::bus::proxy_args(&address, &socket, theirs.as_raw_fd(), None, &[])).spawn().unwrap();
        std::io::Read::read_exact(&mut std::fs::File::from(ready.try_clone().unwrap()), &mut [0u8; 1]).expect("the proxy says it is ready");
        let lp = crate::toolkit::event::Loop::new();
        let _ring = on_a_bus(&lp, &d.1);
        let boxed = Bus::at(&lp, &format!("unix:path={}", socket.display())).expect("through the proxy");
        let hints = HashMap::from([("desktop-entry", Value::from("firefox"))]);
        let id = send(&lp, &boxed, &("Trindle", 0, "dialog-warning-symbolic", "Update needed", "", vec![], hints, -1));
        let note = list().into_iter().find(|n| n.id == id).expect("the note is kept");
        assert!(!note.app.to_lowercase().contains("trindle"), "shown as {}", note.app);
        assert_eq!((note.desktop.as_str(), note.icon.as_str()), ("", ""), "neither another app's launcher nor Trindle's sign");
        assert_eq!(note.summary, "Update needed", "its words are still shown");
        let plain = Bus::at(&lp, &d.1).unwrap();
        let id = send(&lp, &plain, &("Trindle", 0, "", "Screenshot saved", "", vec![], HashMap::new(), -1));
        assert!(list().iter().any(|n| n.id == id && n.app == "Trindle"), "a program outside every box keeps its name");
        let _ = proxy.kill();
        let _ = proxy.wait();
        drop(theirs);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_click_and_a_close_are_told_only_to_the_program_that_sent_the_note() {
        use std::os::fd::AsRawFd;
        crate::common::needs::programs(&["xdg-dbus-proxy", "dbus-daemon"]);
        let d = crate::toolkit::bus::testing::own_daemon();
        assert!(d.1.starts_with("unix:path=/tmp/dbus-"), "the test's own bus: {}", d.1);
        let dir = crate::common::files::private_temp("note-signals").unwrap();
        let socket = dir.join("bus");
        let (ready, theirs) = crate::common::run::pipe().unwrap();
        // SAFETY: only clears the close-on-exec flag of a descriptor this test owns.
        unsafe { libc::fcntl(theirs.as_raw_fd(), libc::F_SETFD, 0) };
        let address = d.1.split(',').next().unwrap().to_string();
        let mut proxy = std::process::Command::new("xdg-dbus-proxy")
            .args(crate::store::boxed::bus::proxy_args(&address, &socket, theirs.as_raw_fd(), None, &[])).spawn().unwrap();
        std::io::Read::read_exact(&mut std::fs::File::from(ready.try_clone().unwrap()), &mut [0u8; 1]).expect("the proxy says it is ready");
        let lp = crate::toolkit::event::Loop::new();
        let _ring = on_a_bus(&lp, &d.1);
        let boxed = Bus::at(&lp, &format!("unix:path={}", socket.display())).expect("through the proxy");
        let [plain, other] = [0; 2].map(|_| Bus::at(&lp, &d.1).unwrap());
        let heard: Rc<RefCell<Vec<(&str, String)>>> = Rc::default();
        let _ears: Vec<_> = [("boxed", &boxed), ("plain", &plain), ("other", &other)].into_iter().map(|(who, bus)| {
            let h = heard.clone();
            bus.listen(None, NAME, None, None, move |m| h.borrow_mut().push((who, m.header().member().map(|m| m.to_string()).unwrap_or_default()))).unwrap()
        }).collect();
        let note = |from: &Bus| send(&lp, from, &("App", 0, "", "Hello", "", vec!["default", "Open"], HashMap::new(), -1));
        let (in_box, outside) = (note(&boxed), note(&plain));
        assert!(clicked(in_box) && clicked(outside));
        forget(outside);
        _ring.emit(PATH, NAME, "Marker", &()).unwrap();
        let h = heard.clone();
        assert!(crate::toolkit::bus::testing::until(&lp, move || h.borrow().iter().filter(|(_, m)| m == "Marker").count() == 3));
        let mut got: Vec<_> = heard.borrow().iter().filter(|(_, m)| m != "Marker").cloned().collect();
        got.sort();
        assert_eq!(got, [("boxed", "ActionInvoked".to_string()), ("plain", "ActionInvoked".to_string()), ("plain", "NotificationClosed".to_string())]);
        let _ = proxy.kill();
        let _ = proxy.wait();
        drop(theirs);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn of_a_notes_actions_only_whether_a_click_does_something_is_kept() {
        let d = crate::toolkit::bus::testing::own_daemon();
        let lp = crate::toolkit::event::Loop::new();
        let _ring = on_a_bus(&lp, &d.1);
        let from = Bus::at(&lp, &d.1).unwrap();
        let many: Vec<String> = (0..5000).flat_map(|n| [format!("key{n}"), "Words".to_string()]).chain(["default".into(), String::new()]).collect();
        let id = send(&lp, &from, &("App", 0, "", "Hello", "", many.iter().map(String::as_str).collect(), HashMap::new(), -1));
        assert!(has_default(id));
        assert_eq!(STATE.with(|s| s.borrow().defaults.len()), 1, "a number for each note, and nothing of its actions");
        let id = send(&lp, &from, &("App", id, "", "Hello", "", vec!["open", "Open"], HashMap::new(), -1));
        assert!(!has_default(id), "replaced by one a click does nothing for");
    }

    #[test]
    fn no_more_of_a_notes_words_is_read_than_could_be_shown() {
        let far = "\u{7}".repeat(1 << 20) + "far";
        assert_eq!(plain(far.clone(), BODY_MOST), "");
        assert_eq!(line(far, SUMMARY_MOST), "");
        assert_eq!(line("\n".repeat(1 << 20) + "far", SUMMARY_MOST), "");
    }

    fn sent(timeout: i32, urgency: u8) -> Vec<Value<'static>> {
        let mut hints: HashMap<String, Value<'static>> = HashMap::new();
        hints.insert("urgency".into(), Value::new(urgency));
        hints.insert("desktop-entry".into(), Value::new("org.mozilla.firefox"));
        StructureBuilder::new()
            .add_field("Firefox".to_string())
            .add_field(0u32)
            .add_field("firefox".to_string())
            .add_field("One new message".to_string())
            .add_field("From Jo".to_string())
            .add_field(Vec::<String>::new())
            .add_field(hints)
            .add_field(timeout)
            .build()
            .expect("a notification")
            .into_fields()
    }

    #[test]
    fn the_interface_says_what_the_specification_says() {
        let shape = StructureBuilder::new().add_field("").add_field(0u32).add_field("").add_field("").add_field("")
            .add_field(Vec::<String>::new()).add_field(HashMap::<String, Value>::new()).add_field(0i32)
            .build().expect("a notification");
        assert_eq!(shape.signature().to_string(), "(susssasa{sv}i)");
        for m in ["Notify", "CloseNotification", "GetCapabilities", "GetServerInformation", "NotificationClosed"] {
            assert!(XML.contains(&format!("name=\"{m}\"")), "{m} is missing");
        }
    }

    #[test]
    fn a_pinned_one_is_never_cleared_and_never_falls_off_the_end() {
        let first = keep(arrived(&sent(-1, 1)), 0, None);
        set_pinned(first.id, true);
        for _ in 0..(KEEP + 20) {
            keep(arrived(&sent(-1, 1)), 0, None);
        }
        let held = list();
        assert_eq!(held.len(), KEEP);
        assert!(held.iter().any(|n| n.id == first.id), "the pinned one was pushed off the end");
        clear();
        let left = list();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].id, first.id);
        set_pinned(first.id, false);
        clear();
        assert!(list().is_empty());
    }

    #[test]
    fn a_notice_that_leads_to_settings_leaves_the_list_only_by_the_person() {
        let ordinary = keep(arrived(&sent(-1, 1)), 0, None);
        let leads = say_settings("Security chip", "Waiting for the disk password.", "hardware");
        for _ in 0..(KEEP + 1) {
            keep(arrived(&sent(-1, 1)), 0, None);
        }
        let held = list();
        assert_eq!(held.len(), KEEP);
        assert!(held.iter().any(|n| n.id == leads), "pushed off the end by later notices");
        assert!(!held.iter().any(|n| n.id == ordinary.id), "the oldest ordinary one goes");
        let other = held.iter().find(|n| n.id != leads).unwrap().id;
        closed_by_person(other);
        assert!(list().iter().any(|n| n.id == other), "an ordinary notice closed on the screen stays in the list");
        closed_by_person(leads);
        assert!(!list().iter().any(|n| n.id == leads), "closed by the person");
        clear();
    }

    #[test]
    fn rubbish_in_the_hints_is_not_a_reason_to_fall_over() {
        let odd = StructureBuilder::new().add_field("App".to_string()).add_field(0u32).add_field(String::new())
            .add_field("Hello".to_string()).add_field(String::new()).add_field(Vec::<String>::new())
            .add_field(7i32).add_field(-1i32).build().expect("a notification").into_fields();
        let n = arrived(&odd);
        assert_eq!(n.summary, "Hello");
        assert!(!n.urgent);
        assert_eq!(arrived(&[]).summary, "");
    }

    #[test]
    fn what_a_program_sends_becomes_a_note() {
        let n = arrived(&sent(6000, 1));
        assert_eq!(n.app, "Firefox");
        assert_eq!(n.summary, "One new message");
        assert_eq!(n.body, "From Jo");
        assert_eq!(n.desktop, "org.mozilla.firefox");
        assert_eq!(n.icon, "firefox");
        assert!(!n.urgent);
    }

    #[test]
    fn how_long_it_stays_is_the_persons_choice_not_the_programs() {
        for asked in [200, 600_000, -1, 0] {
            let n = arrived(&sent(asked, 1));
            assert!(!n.urgent);
            assert!(!n.pinned);
        }
        assert!(arrived(&sent(0, 2)).urgent);
        assert_eq!(how_long(true), 0);
        for (value, _) in how_long_choices() {
            assert!(value.parse::<i32>().is_ok(), "{value} is not a length");
        }
    }
}
