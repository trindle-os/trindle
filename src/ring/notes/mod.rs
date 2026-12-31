//! Notifications as they arrive.

mod card;
pub(super) mod icons;
mod keyboard;
mod actions;
mod moving;
mod keeps;
#[cfg(test)]
pub mod tests;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use card::FRAME;
use icons::note_icons;

use crate::ring::circles::{self, Act, Buttons, Corner, Face, Shape, Sizes};
use crate::ring::ctx::Ctx;
use crate::ring::label_window::{Beside, LabelWindow};
use crate::ring::notify::{self, Note};
use crate::ring::stack::Stack;
use crate::toolkit::{t, theme};
use crate::toolkit::text::Fonts;
use crate::toolkit::ui::Shown;
use crate::toolkit::widget::Rect;
use crate::toolkit::window::{Edges, Keys, Kind, Layer, Panel};

pub const NAME: &str = "trindle-notes";

const PLACED_WITHIN: u64 = 250;

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

#[derive(Clone)]
struct Content {
    icons: Vec<String>,
    title: String,
    body: String,
    id: u32,
    handoff: String,
    drive: String,
    allow: String,
    clicker: bool,
    settings: String,
    why: String,
}

#[derive(Clone)]
struct Look {
    shape: Shape,
    at: (f32, f32),
    fading: Option<(Face, f32)>,
    face: Face,
    buttons: Buttons,
    hover: bool,
    pinned: bool,
    hot: Option<Act>,
    copied: bool,
    moving: bool,
}

struct Card {
    lp: crate::toolkit::event::Loop,
    notes: Weak<Notes>,
    content: Content,
    look: Look,
    inside: Cell<bool>,
    on: Cell<Option<Act>>,
    grab: u32,
    press: Rc<Cell<u32>>,
    last: Cell<(f32, f32)>,
}

#[derive(Clone, Debug, PartialEq)]
enum Msg {
    At { inside: bool, hot: Option<Act> },
    Act(Act),
    Leave,
    Drag { x: f32, y: f32 },
    Drop,
    PutBack,
    Nudge { right: i8, down: i8 },
    Placed,
}

struct Win {
    shown: Shown<Card>,
    last: Cell<((u32, u32), [i32; 4])>,
    placed: Cell<(f32, f32)>,
    asked: Cell<Option<((f32, f32), u64)>>,
    room: Cell<Room>,
    came: Rc<Cell<f32>>,
    region: Cell<[i32; 4]>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Room {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Room {
    fn of((x, y): (f32, f32), d: Shape) -> Room {
        Room { x, y, w: d.w, h: d.h }
    }

    fn with(self, o: Room) -> Room {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        Room { x, y, w: (self.x + self.w).max(o.x + o.w) - x, h: (self.y + self.h).max(o.y + o.h) - y }
    }
}

fn room_for(now: Room, end: Option<Room>, anchor: Option<(f32, f32)>, held_by: Option<Room>, holding: bool) -> Room {
    if holding {
        return now;
    }
    let point = |(x, y): (f32, f32)| Room { x, y, w: 0.0, h: 0.0 };
    [end, anchor.map(point), held_by].into_iter().flatten().fold(now, Room::with)
}

pub struct Notes {
    ctx: Rc<Ctx>,
    me: Weak<Notes>,
    stack: RefCell<Stack>,
    content: RefCell<HashMap<u32, Content>>,
    wins: RefCell<HashMap<u32, Rc<Win>>>,
    corner: Cell<Corner>,
    wake: Cell<u32>,
    framing: Cell<bool>,
    fonts: RefCell<Option<Fonts>>,
    focused: Cell<Option<u32>>,
    turn: Cell<u32>,
    copied: Cell<Option<(u32, u64)>>,
    label: LabelWindow,
    saved: RefCell<String>,
    kept_for: RefCell<Option<KeptFor>>,
    corner_read: Cell<u64>,
    many_was: Cell<bool>,
    on: RefCell<Option<String>>,
}

fn note_screen(names: &[String], places: &[[i32; 4]]) -> (Option<String>, (f32, f32)) {
    let size = |p: [i32; 4]| (p[2] as f32, p[3] as f32);
    match names.first().and_then(|n| crate::ring::bar::place_of(names, places, n).map(|p| (n.clone(), p))) {
        Some((name, place)) => (Some(name), size(place)),
        None => (None, places.first().copied().map_or((1280.0, 800.0), size)),
    }
}

type KeptFor = (Vec<(u32, Option<(f32, f32)>)>, Vec<(u32, u64)>);

const CORNER_LOOK_MS: u64 = 1000;

fn corner_due(read_at: u64, now: u64) -> bool {
    now < read_at || now - read_at >= CORNER_LOOK_MS
}

pub fn start(ctx: &Rc<Ctx>) -> Rc<Notes> {
    Rc::new_cyclic(|me| Notes {
        ctx: ctx.clone(), me: me.clone(), stack: RefCell::new(Stack::new(Sizes::sheet(), slide())),
        content: RefCell::new(HashMap::new()), wins: RefCell::new(HashMap::new()), corner: Cell::new(Corner::chosen()),
        wake: Cell::new(0), framing: Cell::new(false), fonts: RefCell::new(None),
        focused: Cell::new(None), turn: Cell::new(0), copied: Cell::new(None), label: LabelWindow::new(ctx),
        saved: RefCell::new(String::new()), kept_for: RefCell::new(None), corner_read: Cell::new(0), many_was: Cell::new(false), on: RefCell::new(None),
    })
}

fn slide() -> u64 {
    if crate::toolkit::motion::reduced() { 0 } else { theme::sheet().motion_time.as_millis() as u64 }
}

impl Notes {
    pub fn announce(&self, note: &Note) {
        if !notify::showing() {
            return;
        }
        let content = self.content_for(note);
        let fresh = !self.stack.borrow().has(note.id);
        let said = content.said();
        let rest = self.rest_of(&content);
        self.content.borrow_mut().insert(note.id, content.clone());
        let win = self.wins.borrow().get(&note.id).cloned();
        if let Some(w) = &win {
            w.shown.change(|c| c.content = content);
            w.shown.announce(&said);
        }
        self.stack.borrow_mut().add_sized(note.id, notify::how_long(note.urgent), rest, now_ms());
        self.kept_for.take();
        if fresh {
            crate::common::sounds::play("notification");
        }
        self.sync();
        if fresh {
            if let Some(w) = self.wins.borrow().get(&note.id) {
                w.shown.announce(&said);
            }
        }
    }

    fn content_for(&self, note: &Note) -> Content {
        let title = if note.summary.is_empty() { note.app.clone() } else { note.summary.clone() };
        Content {
            icons: note_icons(&self.ctx.apps(), note), title, body: note.body.clone(),
            id: note.id, handoff: note.handoff.clone(), drive: note.drive.clone(), allow: note.allow.clone(), clicker: note.clicker, settings: note.settings.clone(), why: String::new(),
        }
    }

    pub fn bring_back(&self) {
        if !notify::showing() {
            return;
        }
        let all = keeps::load();
        *self.saved.borrow_mut() = keeps::render(&all);
        for k in all {
            let note = notify::restore(&k.app, &k.icon, &k.desktop, &k.summary, &k.body, k.wake.is_none());
            let content = self.content_for(&note);
            let rest = self.rest_of(&content);
            self.content.borrow_mut().insert(note.id, content);
            self.stack.borrow_mut().restore(note.id, rest, k.put, k.wake, now_ms());
        }
        self.sync();
    }

    fn to_keep(&self) -> Vec<keeps::Kept> {
        let s = self.stack.borrow();
        let notes = notify::list();
        let one = |id: u32, put, wake| {
            let n = notes.iter().find(|n| n.id == id).filter(|n| keeps::keepable(n))?;
            Some(keeps::Kept { app: n.app.clone(), icon: n.icon.clone(), desktop: n.desktop.clone(), summary: n.summary.clone(), body: n.body.clone(), put, wake })
        };
        let pinned = s.pinned_places().into_iter().filter_map(|(id, put)| one(id, put, None));
        let asleep = s.sleepers().into_iter().filter_map(|(id, wake)| one(id, None, Some(wake)));
        pinned.chain(asleep).collect()
    }

    fn keep(&self) {
        let kept_for = {
            let s = self.stack.borrow();
            let pinned = s.pinned_places();
            if pinned.iter().any(|(id, _)| s.holding(*id)) {
                return;
            }
            (pinned, s.sleepers())
        };
        if self.kept_for.borrow().as_ref() == Some(&kept_for) {
            return;
        }
        *self.kept_for.borrow_mut() = Some(kept_for);
        let text = keeps::render(&self.to_keep());
        if *self.saved.borrow() != text {
            keeps::save(&text);
            *self.saved.borrow_mut() = text;
        }
    }

    pub fn withdraw(&self, id: u32) {
        self.shut(id);
        self.sync();
        self.keep_keyboard();
    }

    pub fn pinned_elsewhere(&self, id: u32, pinned: bool) {
        if self.stack.borrow_mut().set_pin(id, pinned, now_ms()) {
            self.sync();
        }
    }

    fn ids(&self) -> Vec<u32> {
        let s = self.stack.borrow();
        s.places(self.corner.get(), self.screen(), now_ms()).into_iter().map(|p| p.0).filter(|id| s.has(*id)).collect()
    }

    fn rest_all(&self) {
        let all: Vec<(u32, Content)> = self.content.borrow().iter().map(|(id, c)| (*id, c.clone())).collect();
        for (id, c) in all {
            let rest = self.rest_of(&c);
            self.stack.borrow_mut().set_rest(id, rest, now_ms());
        }
    }

    pub fn restyle(&self) {
        self.corner_read.set(0);
        self.stack.borrow_mut().restyle(Sizes::sheet(), slide(), now_ms());
        self.rest_all();
        let wins: Vec<Rc<Win>> = self.wins.borrow().values().cloned().collect();
        for w in &wins {
            w.shown.restyle();
        }
        self.label.restyle();
        self.sync();
    }

    fn shut(&self, id: u32) {
        self.stack.borrow_mut().leave(id, now_ms());
        self.content.borrow_mut().remove(&id);
        self.label.hide();
    }

    fn buttons_for(&self, c: &Content) -> Buttons {
        Buttons { many: self.stack.borrow().many(), extra: c.extra() }
    }

    fn buttons_with(&self, id: u32, many: bool) -> Buttons {
        Buttons { many, extra: self.content.borrow().get(&id).and_then(Content::extra) }
    }

    fn beside(&self, id: u32, at: Rect) -> Option<Beside> {
        let (corner, screen) = (self.corner.get(), self.screen());
        let (x, y, d) = self.stack.borrow().places(corner, screen, now_ms()).into_iter().find(|p| p.0 == id).map(|p| (p.1, p.2, p.3))?;
        let across = if corner.right() { screen.0 - x } else { x + d.w };
        Some(Beside { right: corner.right(), across: across.round() as i32, middle: (y + at.y + at.h / 2.0).round() as i32 })
    }

    fn point(&self, id: u32, on: bool) {
        if !on && self.focused.get() == Some(id) {
            return;
        }
        let grown = if on { self.grown(id) } else { self.stack.borrow().rest(id) };
        self.stack.borrow_mut().point(id, on, grown, now_ms());
        self.sync();
    }

    fn rest_of(&self, c: &Content) -> Shape {
        let mut fonts = self.fonts.borrow_mut();
        let fonts = fonts.get_or_insert_with(Fonts::new);
        circles::rest(fonts, Sizes::sheet(), self.screen(), self.buttons_for(c).count(), &c.title, c.shown())
    }

    fn grown(&self, id: u32) -> Shape {
        let rest = self.stack.borrow().rest(id);
        let Some(c) = self.content.borrow().get(&id).cloned() else { return rest };
        let n = self.buttons_for(&c).count();
        let mut fonts = self.fonts.borrow_mut();
        let fonts = fonts.get_or_insert_with(Fonts::new);
        circles::grown(fonts, Sizes::sheet(), rest, n, &c.title, c.shown(), self.screen())
    }

    fn screen(&self) -> (f32, f32) {
        note_screen(&self.ctx.display.screens(), &self.ctx.display.places()).1
    }

    fn margins(corner: Corner, screen: (f32, f32), (x, y, d): (f32, f32, Shape)) -> [i32; 4] {
        let (v, h) = (if corner.bottom() { screen.1 - y - d.h } else { y }.round() as i32, if corner.right() { screen.0 - x - d.w } else { x }.round() as i32);
        match (corner.bottom(), corner.right()) {
            (true, true) => [0, h, v, 0],
            (true, false) => [0, 0, v, h],
            (false, true) => [v, h, 0, 0],
            (false, false) => [v, 0, 0, h],
        }
    }

    fn open_window(&self, id: u32, corner: Corner, room: Room, d: Shape, margins: [i32; 4]) -> Option<Rc<Win>> {
        let content = self.content.borrow().get(&id).cloned()?;
        let said = content.said();
        let card = Card {
            lp: self.ctx.lp.clone(), notes: self.me.clone(), content,
            look: Look { shape: d, at: (0.0, 0.0), fading: None, face: Face::Note, buttons: Buttons { many: false, extra: None }, hover: false, pinned: false, hot: None, copied: false, moving: false },
            inside: Cell::new(false), on: Cell::new(None), grab: 0, press: Rc::new(Cell::new(0)), last: Cell::new((0.0, 0.0)),
        };
        let edges = (if corner.bottom() { Edges::BOTTOM } else { Edges::TOP }) | if corner.right() { Edges::RIGHT } else { Edges::LEFT };
        let screen = note_screen(&self.ctx.display.screens(), &self.ctx.display.places()).0;
        let kind = Kind::Panel(Panel { layer: Layer::Overlay, edges, keep: -1, margins, keys: Keys::Never, name: NAME.into(), screen });
        let side = (room.w.ceil() as u32, room.h.ceil() as u32);
        let shown = Shown::open(&self.ctx.lp, &self.ctx.display, kind, side, card)?;
        shown.see_through();
        shown.spoken(t!("ring-notes-name"));
        shown.announce(&said);
        let me = self.me.clone();
        shown.labels_outside(move |out| {
            if let Some(n) = me.upgrade() {
                n.label.show(out, |at| n.beside(id, at));
            }
        });
        shown.set_shown(0.0);
        shown.window.set_visible(true);
        let win = Rc::new(Win {
            shown, last: Cell::new((side, margins)), placed: Cell::new((room.x, room.y)), asked: Cell::new(None),
            room: Cell::new(room), came: Rc::new(Cell::new(0.0)), region: Cell::new([0; 4]),
        });
        let w = Rc::downgrade(&win);
        crate::toolkit::motion::fade(&self.ctx.lp, move |k| if let Some(w) = w.upgrade() {
            w.came.set(k);
            w.shown.set_shown(k);
        }, || {});
        Some(win)
    }

    fn sync(&self) {
        let now = now_ms();
        let corner = if corner_due(self.corner_read.get(), now) {
            self.corner_read.set(now);
            Corner::chosen()
        } else {
            self.corner.get()
        };
        let on = note_screen(&self.ctx.display.screens(), &self.ctx.display.places()).0;
        if corner != self.corner.get() || on != *self.on.borrow() {
            self.wins.borrow_mut().clear();
            self.corner.set(corner);
            *self.on.borrow_mut() = on;
        }
        let screen = self.screen();
        if self.many_was.replace(self.stack.borrow().many()) != self.stack.borrow().many() {
            self.rest_all();
        }
        let (placed, ends, many, moving) = {
            let s = self.stack.borrow();
            (s.places(corner, screen, now), s.places(corner, screen, now + slide()), s.many(), s.moving(now))
        };
        let live: Vec<u32> = placed.iter().map(|p| p.0).collect();
        self.wins.borrow_mut().retain(|id, _| live.contains(id));
        let anchor = circles::column_anchor(corner, screen, Sizes::sheet());
        for (id, x, y, d) in placed {
            let (holding, column, going) = {
                let s = self.stack.borrow();
                (s.holding(id), !s.moved(id), s.going(id, now))
            };
            let end = ends.iter().find(|p| p.0 == id).map(|p| Room::of((p.1, p.2), p.3));
            let have = self.wins.borrow().get(&id).cloned();
            let held_by = have.as_ref().filter(|_| moving).map(|w| w.room.get());
            let room = room_for(Room::of((x, y), d), end, column.then_some(anchor), held_by, holding);
            let size = Shape { w: room.w, h: room.h, ..d };
            let (side, margins) = ((room.w.ceil() as u32, room.h.ceil() as u32), Self::margins(corner, screen, (room.x, room.y, size)));
            let win = match have {
                Some(w) => w,
                None => {
                    let Some(w) = self.open_window(id, corner, room, d, margins) else { continue };
                    self.wins.borrow_mut().insert(id, w.clone());
                    w
                }
            };
            win.room.set(room);
            let at = (x - room.x, y - room.y);
            let region = [at.0.round() as i32, at.1.round() as i32, d.w.round() as i32, d.h.round() as i32];
            if win.region.replace(region) != region {
                win.shown.window.set_input_region(Some(&[region]));
            }
            let waiting = win.asked.get().is_some_and(|(_, at)| now < at + PLACED_WITHIN);
            if win.last.get() != (side, margins) && !waiting {
                if let Some((at, _)) = win.asked.take() {
                    win.placed.set(at);
                }
                win.last.set((side, margins));
                win.asked.set(Some(((room.x, room.y), now)));
                win.shown.window.resize(side);
                win.shown.window.set_margins_placed(margins);
            }
            if let Some(g) = going {
                win.shown.set_shown(win.came.get() * (1.0 - g));
                win.shown.change(|c| c.look = Look { shape: d, at, hot: None, ..c.look.clone() });
                continue;
            }
            let look = {
                let s = self.stack.borrow();
                let copied = self.copied.get().is_some_and(|(c, until)| c == id && until > now);
                Look {
                    shape: d, at, fading: s.face_change(id, now), face: s.face(id), buttons: self.buttons_with(id, many),
                    hover: s.hovering(id), pinned: s.pinned(id), hot: None, copied, moving: s.holding(id),
                }
            };
            win.shown.change(|c| c.look = Look { hot: if look.hover { c.look.hot } else { None }, ..look });
        }
        self.keep();
        self.schedule(now);
    }

    fn schedule(&self, now: u64) {
        if self.stack.borrow().moving(now) && !self.framing.replace(true) {
            let me = self.me.clone();
            self.ctx.lp.after(Duration::from_millis(FRAME), move || {
                let Some(n) = me.upgrade() else { return };
                n.framing.set(false);
                n.sync();
            });
        }
        let this = self.wake.get().wrapping_add(1);
        self.wake.set(this);
        let Some(due) = self.stack.borrow().next_wake() else { return };
        let me = self.me.clone();
        self.ctx.lp.after(Duration::from_millis(due.saturating_sub(now)), move || {
            let Some(n) = me.upgrade() else { return };
            if n.wake.get() != this {
                return;
            }
            let gone = n.stack.borrow_mut().tick(now_ms());
            let mut content = n.content.borrow_mut();
            for id in &gone.closed {
                content.remove(id);
            }
            drop(content);
            n.sync();
        });
    }
}
