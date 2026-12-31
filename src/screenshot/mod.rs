//! trindle-screenshot.

pub(crate) unsafe fn function<F: Copy>(p: *mut std::ffi::c_void) -> F {
    assert_eq!(std::mem::size_of::<F>(), std::mem::size_of::<*mut std::ffi::c_void>(), "a function pointer is as big as an address");
    // SAFETY: F is as big as the address, and the caller says the address is a function of that type.
    unsafe { std::mem::transmute_copy(&p) }
}

mod area;
mod frame;
pub(crate) mod cast_capture;
mod cast_pick;
mod marks;
mod eye_dropper;
mod gbm;
pub mod file_chooser;
pub mod colours;
mod pin;
pub mod portal;
mod portal_access;
mod portal_apps;
mod portal_cast;
mod portal_ask;
mod portal_email;
mod portal_files;
mod portal_hand;
mod portal_inhibit;
mod portal_launcher;
mod portal_lockdown;
mod portal_notify;
mod portal_print;
mod portal_settings;
mod portal_wallpaper;
mod pw;
mod toolbar;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::time::Duration;

use tiny_skia::{FilterQuality, Pixmap, PixmapMut, PixmapPaint, Transform};
use zbus::zvariant::Value;

use area::{Handle, Pt, Rect, View};
use marks::{History, Mark, Move, Shape, Step, Tool, COLOURS, THICKNESS};
use pin::Pin;
use toolbar::{Act, Now};
use crate::common::files::{home, private_temp, set_setting, setting};
use crate::common::clock::Local;
use crate::common::kit::Rgb;
use crate::common::capture;
use crate::toolkit::bus::Bus;
use crate::common::file_ask::{self as chooser, Ask};
use crate::toolkit::event::{Loop, Post};
use crate::toolkit::input::{Cursor, Input, Keysym, Mods, Typing};
use crate::toolkit::t;
use crate::toolkit::text::Fonts;
use crate::toolkit::ui::{App, Shown};
use crate::toolkit::widget::{button, card, drawing, layers, placed, row, Length, Node, Pen, Pointer};
use crate::toolkit::window::{Display, Edges, Keys, Kind, Layer, Panel, Window};

const FOLDER: &str = "Pictures/Screenshots";
const ASKING_DIM: f64 = 0.2;
const CHOOSING_DIM: f64 = 0.45;
const SMALLEST: f64 = 4.0;
const REACH: f64 = 12.0;
const GAP: f64 = 12.0;
const APP: &str = "Screenshots";
const COLOUR_SETTING: &str = "screenshot_colour";
const THICKNESS_SETTING: &str = "screenshot_thickness";
const NAME: &str = "org.trindle.Screenshot";
const PUT_AWAY: Duration = Duration::from_millis(120);

const PART: &str = "trindle-screenshot";

pub fn main(args: Vec<String>) -> i32 {
    if args.iter().skip(1).any(|a| a == "--eye-dropper") {
        crate::common::renewed::closed_now(PART);
        return eye_dropper::main();
    }
    if args.iter().skip(1).any(|a| a == "--whole") {
        crate::common::renewed::closed_now(PART);
        return keep_whole_screen();
    }
    crate::ring::kept::take();
    let for_report = args.iter().position(|a| a == "--for-report").and_then(|i| args.get(i + 1)).map(PathBuf::from);
    let events = Loop::new();
    let bus = Bus::session(&events).ok();
    let handing = for_report.is_some();
    if !handing && (crate::common::handed::reopened(PART, &args) || crate::common::hand_on::hand_on(PART, &[])) {
        return 0;
    }
    let gone = events.clone();
    let Some(display) = Display::connect(&events, move || gone.quit()) else {
        eprintln!("trindle-screenshot: no Wayland display to open; run it inside a Trindle session");
        return 1;
    };
    crate::ring::kept::pulse_while_keys_held(&events, &display);
    let life = Life::new(&events, display, bus.clone());
    if handing {
        life.code.set(1);
    }
    *life.hand_to.borrow_mut() = for_report;
    let served: Rc<RefCell<Option<crate::common::hand_on::Hearing>>> = Rc::new(RefCell::new(None));
    match &bus {
        Some(bus) if !handing => be_the_one(&events, bus, &life, &served),
        _ => {
            crate::common::renewed::closed_now(PART);
            life.show();
        }
    }
    events.run();
    drop(served);
    let code = life.code.get();
    drop(life);
    code
}

fn keep_whole_screen() -> i32 {
    let events = Loop::new();
    let say = Say { bus: Bus::session(&events).ok(), events: events.clone() };
    let Some((scratch, shot)) = photograph() else { return 1 };
    let code = if keep_whole(&shot, &say) { 0 } else { 1 };
    let _ = std::fs::remove_dir_all(scratch);
    let quit = events.clone();
    events.after(Duration::ZERO, move || quit.quit());
    events.run();
    code
}

fn be_the_one(events: &Loop, bus: &Bus, life: &Rc<Life>, served: &Rc<RefCell<Option<crate::common::hand_on::Hearing>>>) {
    let (ev, l, s) = (events.clone(), life.clone(), served.clone());
    bus.own(NAME, false, events, move |ok| {
        if !ok {
            return ev.quit();
        }
        crate::common::renewed::closed_now(PART);
        let shows = l.shows.clone();
        *s.borrow_mut() = crate::common::hand_on::hear(&ev, PART, move |_, _, _| {
            shows.send(());
        });
        l.show();
    });
}

fn photograph() -> Option<(PathBuf, PathBuf)> {
    let scratch = private_temp("trindle-screenshot").ok()?;
    let shot = scratch.join("screen.png");
    if let Err(e) = capture::take(None, false).and_then(|p| p.save_png(&shot)) {
        eprintln!("trindle-screenshot: could not photograph the screen: {e}");
        let _ = std::fs::remove_dir_all(&scratch);
        return None;
    }
    Some((scratch, shot))
}

fn file_name(when: &Local, n: u32) -> String {
    let stamp = when.format("%Y-%m-%d %H.%M.%S");
    if n > 1 { format!("Screenshot {stamp} ({n}).png") } else { format!("Screenshot {stamp}.png") }
}

fn now() -> Local {
    Local::now()
}

fn next_in(folder: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let when = now();
    let mut first_error = None;
    for n in 1..1000 {
        let p = folder.join(file_name(&when, n));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&p) {
            Ok(_) => return Ok(p),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => {
                first_error.get_or_insert(e.to_string());
                break;
            }
        }
    }
    Err(first_error.unwrap_or_else(|| t!("screenshot-no-free-name").to_string()))
}

fn save_new(fill: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    save_in(&home().join(FOLDER), fill)
}

fn save_in(folder: &Path, fill: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    let p = next_in(folder)?;
    fill(&p).inspect_err(|_| {
        let _ = std::fs::remove_file(&p);
    })
}

fn to_clipboard(png: &[u8]) -> bool {
    crate::common::clipboard::hold(png, &["image/png"])
}

fn keep_whole(shot: &Path, say: &Say) -> bool {
    match save_new(|p| std::fs::copy(shot, p).map(|_| ()).map_err(|e| e.to_string())) {
        Ok(()) => {
            // Copied as well, where the clipboard will take it.
            let _ = std::fs::read(shot).is_ok_and(|b| to_clipboard(&b));
            true
        }
        Err(e) => {
            say.not_saved(&e);
            false
        }
    }
}

fn write_png(path: &Path, png: &[u8]) -> Result<(), String> {
    crate::common::files::write_whole(path, png).map_err(|e| t!("screenshot-write-failed", path = path.display().to_string(), why = e.to_string()))
}

struct Say {
    bus: Option<Bus>,
    events: Loop,
}

impl Say {
    fn not_saved(&self, why: &str) {
        eprintln!("trindle-screenshot: {why}");
        self.tell(t!("screenshot-not-saved"), why, "dialog-warning-symbolic");
    }

    fn tell(&self, summary: &str, body: &str, icon: &str) {
        let Some(bus) = &self.bus else { return };
        let hold = self.events.hold();
        bus.call("org.freedesktop.Notifications", "/org/freedesktop/Notifications", "org.freedesktop.Notifications")
            .method("Notify", &(APP, 0u32, icon, summary, body, Vec::<String>::new(), HashMap::<&str, Value>::new(), -1i32),
                    false, Some(Duration::from_secs(2)), &self.events, move |_| drop(hold));
    }
}

fn remembered() -> (Rgb, f64) {
    let colour = setting(COLOUR_SETTING);
    let thick = setting(THICKNESS_SETTING);
    (COLOURS.iter().find(|(_, n)| *n == colour).map(|(c, _)| *c).unwrap_or(COLOURS[0].0),
     THICKNESS.iter().find(|(_, n)| *n == thick).map(|(t, _)| *t).unwrap_or(THICKNESS[1].0))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    Idle,
    Choosing(Pt, Option<Rect>),
    Resizing(Handle, Rect),
    Moving(Rect),
    MovingMark(usize, Pt, Pt),
    Drawing,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Finish {
    Keep,
    Copy,
    Save,
    SaveAs,
    Pin,
}

struct Shot {
    part: Option<Rect>,
    doing: Doing,
    tool: Option<Tool>,
    colour: Rgb,
    thick: f64,
    marks: History<Mark>,
    drawing: Option<Mark>,
    typing: Option<Mark>,
    selected: Option<usize>,
    dragged: bool,
    edit: Edit,
}

#[derive(Default)]
struct Edit {
    caret: usize,
    of: Option<(usize, Mark)>,
}

impl Shot {
    fn empty(colour: Rgb, thick: f64) -> Shot {
        Shot { part: None, doing: Doing::Idle, tool: None, colour, thick, marks: History::default(), drawing: None, typing: None,
               edit: Edit::default(), selected: None, dragged: false }
    }

    fn selected_mark(&self) -> Option<&Mark> {
        self.selected.and_then(|i| self.marks.done().get(i))
    }

    fn words(&self) -> Option<&Mark> {
        self.typing.as_ref().or_else(|| self.edit.of.as_ref().and_then(|(i, _)| self.marks.done().get(*i)))
    }

    fn words_mut(&mut self) -> Option<&mut Mark> {
        match (&mut self.typing, &self.edit.of) {
            (Some(m), _) => Some(m),
            (None, Some((i, _))) => self.marks.done_mut().get_mut(*i),
            (None, None) => None,
        }
    }

    fn forget_emptied(&mut self) {
        if self.selected_mark().is_some_and(|m| matches!(&m.shape, Shape::Text(_, w) if w.is_empty())) {
            self.selected = None;
        }
    }
}

struct Core {
    shot: RefCell<Shot>,
    still: Pixmap,
    size: Pt,
    shown: Cell<Rect>,
    win: RefCell<Weak<Window>>,
    display: Option<Rc<Display>>,
    fonts: Fonts,
}

impl Core {
    fn refresh(&self) {
        let Some(w) = self.win.borrow().upgrade() else { return };
        let Some(display) = &self.display else { return };
        let places = display.places();
        if let Some(this) = w.place().or_else(|| (places.len() == 1).then(|| places[0])) {
            let rect = |p: [i32; 4]| Rect { x: p[0] as f64, y: p[1] as f64, w: p[2] as f64, h: p[3] as f64 };
            let all: Vec<Rect> = places.iter().map(|p| rect(*p)).collect();
            self.shown.set(area::display_in_picture(self.size, &all, rect(this)));
        }
    }

    fn view(&self) -> View {
        let size = self.win.borrow().upgrade().map_or((self.size.0 as u32, self.size.1 as u32), |w| w.size());
        eye_dropper::view(&size, self.shown.get())
    }

    fn result(&self) -> Option<(Pixmap, Vec<u8>, Pt)> {
        let view = self.view();
        let st = self.shot.borrow();
        let part = st.part.unwrap_or(Rect { x: 0.0, y: 0.0, w: view.size.0, h: view.size.1 });
        let picture = marks::render(&self.still, st.marks.done().iter(), area::to_pixels(part, view.size, view.shown), &self.fonts)?;
        let png = marks::png(&picture)?;
        Some((picture, png, (part.w, part.h)))
    }

    fn paint(&self, canvas: &mut PixmapMut, pen: &Pen) {
        let scale = pen.scale;
        let size = (canvas.width() as f64 / scale as f64, canvas.height() as f64 / scale as f64);
        let view = View { shown: self.shown.get(), size };
        let shown = view.shown;
        let k = scale / view.scale() as f32;
        let photo = Transform::from_scale(k, k).pre_translate(-shown.x as f32, -shown.y as f32);
        let good = PixmapPaint { quality: FilterQuality::Bicubic, ..PixmapPaint::default() };
        canvas.draw_pixmap(0, 0, self.still.as_ref(), &good, photo, None);

        let st = self.shot.borrow();
        frame::dim_outside(canvas, pen, size, st.part);
        let Some(part) = st.part else { return };
        let Some(box_) = frame::in_pixels(part, scale) else { return };
        frame::draw_marks(canvas, pen, &st, photo, box_);
        frame::draw_frame(canvas, pen, (part, box_), &st.doing, &view);
        frame::draw_grips(canvas, pen, &st, &view);
    }
}

#[derive(Clone)]
enum Msg {
    Pointer(Pointer),
    Act(Act),
    Whole,
    Close,
    Finish(Finish),
    Undo,
    Redo,
    Typed(String),
    Back,
    Delete,
    Caret(isize),
    StopTyping(bool),
    Then(Box<Msg>),
    Nothing,
}

enum Out {
    Close,
    Then(Box<dyn FnOnce(&Rc<Life>)>),
    SaveAs(Vec<u8>),
    Saved(Option<PathBuf>, Option<Vec<u8>>),
}

struct Screen {
    core: Rc<Core>,
    out: Post<Out>,
    start: Pt,
    handing: bool,
}

impl Screen {
    fn begin(&mut self, p: Pt) {
        self.stop_typing(true);
        let view = self.core.view();
        let mut st = self.core.shot.borrow_mut();
        st.dragged = false;
        let held = st.selected.filter(|_| st.part.is_some() && marks::grip_hit(st.selected_mark(), &self.core.fonts, view.scale(), (view.shown.x, view.shown.y), p));
        if held.is_none() {
            st.selected = None;
        }
        if let Some((part, h)) = st.part.and_then(|part| area::handle_at(part, p, REACH).map(|h| (part, h))) {
            st.doing = Doing::Resizing(h, part);
        } else if let Some(i) = held {
            st.doing = Doing::MovingMark(i, view.in_picture(p), (0.0, 0.0));
        } else if let (Some(tool), Some(_)) = (st.tool, st.part) {
            let n = marks::next_number(st.marks.done());
            st.drawing = Some(Mark::begin(tool, view.in_picture(p), st.colour, st.thick, view.scale(), n));
            st.doing = Doing::Drawing;
        } else if let Some(part) = st.part.filter(|part| part.contains(p)) {
            st.doing = Doing::Moving(part);
        } else {
            st.doing = Doing::Choosing(p, st.part);
            st.part = Some(area::between(p, p));
        }
    }

    fn drag(&mut self, p: Pt) {
        let view = self.core.view();
        let d = (p.0 - self.start.0, p.1 - self.start.1);
        let mut st = self.core.shot.borrow_mut();
        st.dragged |= d.0.hypot(d.1) >= SMALLEST;
        match st.doing {
            Doing::Idle => {}
            Doing::Choosing(from, _) => st.part = Some(area::inside(area::between(from, p), view.size)),
            Doing::Resizing(h, was) => st.part = Some(area::inside(area::resized(was, h, d.0, d.1), view.size)),
            Doing::Moving(was) => st.part = Some(area::moved(was, d.0, d.1, view.size)),
            Doing::MovingMark(i, last, total) => {
                let now = view.in_picture((p.0.clamp(0.0, view.size.0), p.1.clamp(0.0, view.size.1)));
                if let Some(m) = st.marks.done_mut().get_mut(i) {
                    m.translate((now.0 - last.0, now.1 - last.1));
                }
                st.doing = Doing::MovingMark(i, now, (total.0 + now.0 - last.0, total.1 + now.1 - last.1));
            }
            Doing::Drawing => {
                if let Some(m) = st.drawing.as_mut() {
                    m.drag(view.in_picture(p));
                }
            }
        }
    }

    fn end(&mut self) {
        let mut st = self.core.shot.borrow_mut();
        let tiny = |r: Option<Rect>| r.is_none_or(|r| r.w < SMALLEST || r.h < SMALLEST);
        let mut typing = None;
        if !st.dragged && !matches!(st.doing, Doing::MovingMark(..) | Doing::Idle) {
            let view = self.core.view();
            let part = match st.doing {
                Doing::Choosing(_, was) => was,
                Doing::Resizing(_, was) => Some(was),
                _ => st.part,
            };
            let hit = marks::body_at(st.marks.done(), part, &self.core.fonts, view.scale(), (view.shown.x, view.shown.y), self.start);
            if hit.is_some() {
                match st.doing {
                    Doing::Choosing(_, was) => st.part = was,
                    Doing::Resizing(_, was) => st.part = Some(was),
                    _ => {}
                }
                st.drawing = None;
                st.selected = hit;
                st.doing = Doing::Idle;
                if let Some((i, m @ Mark { shape: Shape::Text(_, w), .. })) = hit.and_then(|i| st.marks.done().get(i).map(|m| (i, m))) {
                    st.edit = Edit { caret: w.len(), of: Some((i, m.clone())) };
                }
                return;
            }
        }
        match st.doing {
            Doing::Choosing(_, was) if tiny(st.part) => st.part = was,
            Doing::Resizing(_, was) if tiny(st.part) => st.part = Some(was),
            Doing::MovingMark(i, _, by) => {
                if let Some(m) = st.marks.done_mut().get_mut(i) {
                    m.make_blur(&self.core.still);
                }
                if by != (0.0, 0.0) {
                    st.marks.moved(Move { index: i, by });
                }
            }
            Doing::Drawing => {
                if let Some(mut m) = st.drawing.take() {
                    if st.tool == Some(Tool::Text) {
                        typing = Some(m);
                    } else if m.worth_keeping() {
                        m.make_blur(&self.core.still);
                        st.marks.push(m);
                        st.selected = Some(st.marks.done().len() - 1);
                    }
                }
            }
            _ => {}
        }
        st.doing = Doing::Idle;
        if typing.is_some() {
            st.typing = typing;
            st.edit.caret = 0;
        }
    }

    fn pointer_at(core: &Core, p: Pt) -> Option<Cursor> {
        let st = core.shot.borrow();
        if st.doing != Doing::Idle {
            return None;
        }
        let view = core.view();
        Some(match (st.part, st.tool) {
            (Some(part), _) if area::handle_at(part, p, REACH).is_some() => {
                area::handle_at(part, p, REACH).map_or(Cursor::Crosshair, |h| h.cursor())
            }
            (Some(_), _) if marks::grip_hit(st.selected_mark(), &core.fonts, view.scale(), (view.shown.x, view.shown.y), p) => Cursor::Move,
            (Some(_), Some(Tool::Text)) => Cursor::Text,
            (Some(_), Some(_)) => Cursor::Crosshair,
            (Some(part), None) if part.contains(p) => Cursor::Move,
            _ => Cursor::Crosshair,
        })
    }

    fn pick(&mut self, tool: Tool) {
        let same = self.core.shot.borrow().tool == Some(tool);
        if same {
            self.core.shot.borrow_mut().tool = None;
        } else {
            self.stop_typing(true);
            self.core.shot.borrow_mut().tool = Some(tool);
        }
    }

    fn stop_typing(&mut self, keep: bool) {
        let mut st = self.core.shot.borrow_mut();
        if let Some(m) = st.typing.take() {
            if keep && m.worth_keeping() {
                st.marks.push(m);
                st.selected = Some(st.marks.done().len() - 1);
            }
        }
        if let Some((i, was)) = st.edit.of.take() {
            let Some(mark) = st.marks.done_mut().get_mut(i) else { return };
            if !keep {
                *mark = was;
                return;
            }
            if !mark.worth_keeping() {
                if let Shape::Text(_, w) = &mut mark.shape {
                    w.clear();
                }
            }
            if mark.words() == was.words() && (mark.colour, mark.thick) == (was.colour, was.thick) {
                return;
            }
            let now = mark.clone();
            st.marks.edited(i, was, now);
            st.forget_emptied();
        }
    }

    fn typed(&mut self, words: &str) {
        let mut st = self.core.shot.borrow_mut();
        let at = st.edit.caret;
        if let Some(Mark { shape: Shape::Text(_, w), .. }) = st.words_mut() {
            if w.is_char_boundary(at) {
                w.insert_str(at, words);
                st.edit.caret = at + words.len();
            }
        }
    }

    fn back(&mut self) {
        let mut st = self.core.shot.borrow_mut();
        let at = st.edit.caret;
        if let Some(Mark { shape: Shape::Text(_, w), .. }) = st.words_mut() {
            let from = marks::edge_before(w, at);
            if from < at {
                w.replace_range(from..at, "");
                st.edit.caret = from;
            }
        }
    }

    fn delete(&mut self) {
        let mut st = self.core.shot.borrow_mut();
        let at = st.edit.caret;
        if let Some(Mark { shape: Shape::Text(_, w), .. }) = st.words_mut() {
            let to = marks::edge_after(w, at);
            if w.is_char_boundary(at) {
                w.replace_range(at..to, "");
            }
        }
    }

    fn caret_by(&mut self, by: isize) {
        let mut st = self.core.shot.borrow_mut();
        let at = st.edit.caret;
        let Some(Mark { shape: Shape::Text(_, w), .. }) = st.words() else { return };
        st.edit.caret = if by < 0 { marks::edge_before(w, at) } else { marks::edge_after(w, at) };
    }

    fn finish(&mut self, how: Finish) {
        if self.handing && how != Finish::Keep {
            return;
        }
        self.stop_typing(true);
        let Some((picture, png, size)) = self.core.result() else {
            self.out.send(Out::Then(Box::new(|l: &Rc<Life>| l.say.not_saved(t!("screenshot-no-picture")))));
            return;
        };
        if self.handing {
            self.out.send(Out::Then(Box::new(move |l: &Rc<Life>| l.hand_over(&png))));
            return;
        }
        let view = self.core.view().size;
        let then: Box<dyn FnOnce(&Rc<Life>)> = match how {
            Finish::Keep | Finish::Save => {
                let copy = matches!(how, Finish::Keep);
                Box::new(move |l| match save_new(|p| write_png(p, &png)) {
                    Ok(()) => {
                        if copy {
                            let _ = to_clipboard(&png);
                        }
                    }
                    Err(e) => l.say.not_saved(&e),
                })
            }
            Finish::Copy => Box::new(move |l| {
                if !to_clipboard(&png) {
                    l.say.tell(t!("screenshot-not-copied"), t!("screenshot-clipboard-refused"), "dialog-warning-symbolic");
                }
            }),
            Finish::Pin => Box::new(move |l| l.pin(picture, size, view)),
            Finish::SaveAs => {
                self.out.send(Out::SaveAs(png));
                return;
            }
        };
        self.out.send(Out::Then(then));
    }

    fn colour(&mut self, i: usize) {
        let Some(&(c, name)) = COLOURS.get(i) else { return };
        let mut st = self.core.shot.borrow_mut();
        st.colour = c;
        if let Some(m) = st.words_mut() {
            m.colour = c;
        }
        let _ = set_setting(COLOUR_SETTING, name);
    }

    fn thick(&mut self, i: usize) {
        let Some(&(t, name)) = THICKNESS.get(i) else { return };
        let mut st = self.core.shot.borrow_mut();
        st.thick = t;
        if let Some(m) = st.words_mut() {
            m.thick = t;
        }
        let _ = set_setting(THICKNESS_SETTING, name);
    }

    fn undo(&mut self) {
        if self.core.shot.borrow().words().is_some() {
            self.stop_typing(false);
        } else {
            let mut st = self.core.shot.borrow_mut();
            match st.marks.undo_step() {
                Some(Step::Moved(m)) => self.shift(&mut st, m.index, (-m.by.0, -m.by.1)),
                Some(Step::Edited { index, was, .. }) => Self::put(&mut st, index, was),
                None => {
                    st.marks.undo();
                    let left = st.marks.done().len();
                    st.selected = st.selected.filter(|&i| i < left);
                }
            }
        }
    }

    fn shift(&self, st: &mut Shot, index: usize, by: Pt) {
        if let Some(m) = st.marks.done_mut().get_mut(index) {
            m.translate(by);
            m.make_blur(&self.core.still);
        }
    }

    fn put(st: &mut Shot, index: usize, mark: Mark) {
        if let Some(slot) = st.marks.done_mut().get_mut(index) {
            *slot = mark;
        }
        st.forget_emptied();
    }

    fn redo(&mut self) {
        self.stop_typing(true);
        let mut st = self.core.shot.borrow_mut();
        match st.marks.redo_step() {
            Some(Step::Moved(m)) => self.shift(&mut st, m.index, m.by),
            Some(Step::Edited { index, now, .. }) => Self::put(&mut st, index, now),
            None => {
                st.marks.redo();
            }
        }
    }

    fn keys(sym: Keysym, mods: &Mods) -> Option<Msg> {
        let ctrl = mods.ctrl;
        Some(match sym {
            Keysym::Escape => Msg::Close,
            Keysym::Return | Keysym::KP_Enter => Msg::Finish(Finish::Keep),
            Keysym::c | Keysym::C if ctrl => Msg::Finish(Finish::Copy),
            Keysym::s | Keysym::S if ctrl && mods.shift => Msg::Finish(Finish::SaveAs),
            Keysym::s | Keysym::S if ctrl => Msg::Finish(Finish::Save),
            Keysym::z | Keysym::Z if ctrl && mods.shift => Msg::Redo,
            Keysym::y | Keysym::Y if ctrl => Msg::Redo,
            Keysym::z | Keysym::Z if ctrl => Msg::Undo,
            _ => return None,
        })
    }
}

impl App for Screen {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        self.core.refresh();
        match msg {
            Msg::Pointer(Pointer::Down(x, y)) => {
                self.start = (x as f64, y as f64);
                self.begin(self.start);
            }
            Msg::Pointer(Pointer::Move(x, y)) => self.drag((x as f64, y as f64)),
            Msg::Pointer(Pointer::Up(..)) => self.end(),
            Msg::Pointer(_) => {}
            Msg::Act(Act::Tool(t)) => self.pick(t),
            Msg::Act(Act::Colour(i)) => self.colour(i),
            Msg::Act(Act::Thick(i)) => self.thick(i),
            Msg::Act(Act::Undo) | Msg::Undo => self.undo(),
            Msg::Act(Act::Redo) | Msg::Redo => self.redo(),
            Msg::Act(Act::Copy) => self.finish(Finish::Copy),
            Msg::Act(Act::Save) => self.finish(Finish::Save),
            Msg::Act(Act::SaveAs) => self.finish(Finish::SaveAs),
            Msg::Act(Act::Pin) => self.finish(Finish::Pin),
            Msg::Act(Act::AddToReport) => self.finish(Finish::Keep),
            Msg::Finish(how) => self.finish(how),
            Msg::Act(Act::Cancel) | Msg::Close => {
                self.out.send(Out::Close);
            }
            Msg::Whole => {
                let size = self.core.view().size;
                self.core.shot.borrow_mut().part = Some(Rect { x: 0.0, y: 0.0, w: size.0, h: size.1 });
            }
            Msg::Typed(t) => self.typed(&t),
            Msg::Back => self.back(),
            Msg::Delete => self.delete(),
            Msg::Caret(by) => self.caret_by(by),
            Msg::StopTyping(keep) => self.stop_typing(keep),
            Msg::Then(m) => {
                self.stop_typing(true);
                self.update(*m);
            }
            Msg::Nothing => {}
        }
    }

    fn view(&self) -> Node<Msg> {
        let core = self.core.clone();
        let at = self.core.clone();
        let mut all = vec![
            drawing((0.0, 0.0), t!("screenshot-name"), move |canvas, pen| core.paint(canvas, pen))
                .width(Length::Fill).height(Length::Fill)
                .on_pointer(Msg::Pointer)
                .cursor_with(move |x, y| Screen::pointer_at(&at, (x as f64, y as f64))
                    .unwrap_or_else(|| match at.shot.borrow().doing {
                        Doing::Resizing(h, _) => h.cursor(),
                        Doing::Moving(_) | Doing::MovingMark(..) => Cursor::Move,
                        _ => Cursor::Crosshair,
                    })),
        ];
        let st = self.core.shot.borrow();
        match st.part {
            None => {
                all.push(placed(card(row(vec![
                    button("video-display-symbolic", t!("screenshot-whole")).on_press(Msg::Whole),
                    button(crate::common::icons::CLOSE_ICON, t!("screenshot-close")).on_press(Msg::Close),
                ]).gap(12.0).width(Length::Shrink)).width(Length::Shrink).floats(), |(w, h), (aw, ah)| ((aw - w) / 2.0, ah - h - 48.0)));
            }
            Some(part) if !matches!(st.doing, Doing::Choosing(..)) => {
                let now = Now { tool: st.tool, colour: st.colour, thick: st.thick,
                                undo: st.marks.can_undo() || st.typing.is_some(), redo: st.marks.can_redo() };
                all.push(placed(toolbar::card_of(&now, Msg::Act, self.handing).floats(), move |(w, h), (aw, ah)| {
                    let (x, y) = area::tools_at(part, (w as f64, h as f64), (aw as f64, ah as f64), GAP);
                    (x as f32, y as f32)
                }));
            }
            Some(_) => {}
        }
        layers(all)
    }

    fn intercept(&self, input: &Input, _keys: bool) -> Option<Msg> {
        self.core.refresh();
        let typing = self.core.shot.borrow().words().is_some();
        match input {
            Input::Composed { commit, .. } if typing => {
                Some(if commit.is_empty() { Msg::Nothing } else { Msg::Typed(commit.clone()) })
            }
            Input::Key { sym, text, mods, .. } if typing => Some(match *sym {
                Keysym::Escape => Msg::StopTyping(false),
                Keysym::Return | Keysym::KP_Enter => Msg::StopTyping(true),
                Keysym::BackSpace => Msg::Back,
                Keysym::Delete => Msg::Delete,
                Keysym::Left | Keysym::Right => {
                    let words = self.core.shot.borrow().words().and_then(Mark::words).map(str::to_owned).unwrap_or_default();
                    marks::caret_step(*sym, &words).map_or(Msg::Nothing, Msg::Caret)
                }
                _ if mods.ctrl => Screen::keys(*sym, mods).map_or(Msg::Nothing, |m| Msg::Then(Box::new(m))),
                _ => match text {
                    Some(t) if !t.is_empty() && !t.chars().any(char::is_control) => Msg::Typed(t.clone()),
                    _ => Msg::Nothing,
                },
            }),
            Input::Key { sym, mods, .. } => Screen::keys(*sym, mods),
            _ => None,
        }
    }

    fn typing(&self) -> Option<Typing> {
        let st = self.core.shot.borrow();
        let mark = st.words()?;
        let Shape::Text(_, words) = &mark.shape else { return None };
        let ((x, y), h) = mark.caret(&self.core.fonts, st.edit.caret)?;
        let view = self.core.view();
        let s = view.scale().max(f64::EPSILON);
        Some(Typing {
            id: "shot-words".into(), text: words.clone(), caret: st.edit.caret, anchor: st.edit.caret,
            area: (((x - view.shown.x) / s) as i32, ((y - view.shown.y) / s) as i32, 2, (h / s).ceil() as i32),
            secret: false, purpose: Default::default(),
        })
    }
}

struct Life {
    events: Loop,
    display: Rc<Display>,
    say: Say,
    overlay: RefCell<Option<Rc<Shown<Screen>>>>,
    pins: RefCell<Vec<(u64, Shown<Pin>)>>,
    next: Cell<u64>,
    asking: RefCell<Option<chooser::Asking>>,
    out: Post<Out>,
    unpin: Post<u64>,
    shows: Post<()>,
    hand_to: RefCell<Option<PathBuf>>,
    code: Cell<i32>,
}

impl Life {
    fn new(events: &Loop, display: Rc<Display>, bus: Option<Bus>) -> Rc<Life> {
        Rc::new_cyclic(|me: &Weak<Life>| {
            let m = me.clone();
            let out = events.post(move |o: Out| {
                if let Some(l) = m.upgrade() {
                    l.answer(o);
                }
            });
            let m = me.clone();
            let unpin = events.post(move |id: u64| {
                let Some(l) = m.upgrade() else { return };
                let gone: Vec<_> = {
                    let mut pins = l.pins.borrow_mut();
                    let (gone, kept) = pins.drain(..).partition(|(i, _)| *i == id);
                    *pins = kept;
                    gone
                };
                drop(gone);
                l.maybe_quit();
            });
            let m = me.clone();
            let shows = events.post(move |()| {
                if let Some(l) = m.upgrade() {
                    l.show();
                }
            });
            Life {
                events: events.clone(), display, say: Say { bus, events: events.clone() },
                overlay: RefCell::new(None), pins: RefCell::new(Vec::new()), next: Cell::new(0),
                asking: RefCell::new(None), out, unpin, shows,
                hand_to: RefCell::new(None), code: Cell::new(0),
            }
        })
    }

    fn show(self: &Rc<Self>) {
        if self.overlay.borrow().is_some() {
            return;
        }
        let picture = match capture::take(None, false) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("trindle-screenshot: could not photograph the screen: {e}");
                self.maybe_quit();
                return;
            }
        };
        let Some(still) = eye_dropper::still(&picture) else {
            self.maybe_quit();
            return;
        };
        let size = (picture.width as f64, picture.height as f64);
        drop(picture);
        let (colour, thick) = remembered();
        let core = Rc::new(Core {
            shot: RefCell::new(Shot::empty(colour, thick)),
            still, size, shown: Cell::new(Rect { x: 0.0, y: 0.0, w: size.0, h: size.1 }),
            win: RefCell::new(Weak::new()), display: Some(self.display.clone()), fonts: Fonts::new(),
        });
        let kind = Kind::Panel(Panel {
            layer: Layer::Overlay, edges: Edges::ALL, keep: -1, margins: [0; 4], keys: Keys::Always,
            name: "trindle-screenshot".into(), screen: None,
        });
        let app = Screen { core: core.clone(), out: self.out.clone(), start: (0.0, 0.0), handing: self.hand_to.borrow().is_some() };
        let Some(shown) = Shown::open(&self.events, &self.display, kind, (0, 0), app) else {
            eprintln!("trindle-screenshot: this compositor does not offer the layer-shell protocol; run it inside a Trindle session");
            self.maybe_quit();
            return;
        };
        *core.win.borrow_mut() = Rc::downgrade(&shown.window);
        let out = self.out.clone();
        shown.window.on_close(move || {
            out.send(Out::Close);
        });
        *self.overlay.borrow_mut() = Some(Rc::new(shown));
    }

    fn answer(self: &Rc<Self>, o: Out) {
        match o {
            Out::Close => {
                self.overlay.borrow_mut().take();
                self.maybe_quit();
            }
            Out::Then(then) => self.close_then(then),
            Out::SaveAs(png) => self.save_as(png),
            Out::Saved(path, png) => {
                self.asking.borrow_mut().take();
                match (path, png) {
                    (Some(path), Some(png)) => self.close_then(Box::new(move |l| {
                        if let Err(e) = write_png(&path, &png) {
                            l.say.not_saved(&e);
                        }
                    })),
                    _ => {
                        if chooser::failed() {
                            self.say.not_saved(chooser::did_not_answer());
                        }
                        match self.overlay.borrow().as_ref() {
                            Some(o) => o.window.set_visible(true),
                            None => self.maybe_quit(),
                        }
                    }
                }
            }
        }
    }

    fn close_then(self: &Rc<Self>, then: Box<dyn FnOnce(&Rc<Life>)>) {
        self.overlay.borrow_mut().take();
        let hold = self.events.hold();
        let me = Rc::downgrade(self);
        self.events.after(PUT_AWAY, move || {
            if let Some(l) = me.upgrade() {
                then(&l);
                l.maybe_quit();
            }
            drop(hold);
        });
    }

    fn hand_over(&self, png: &[u8]) {
        let Some(path) = self.hand_to.borrow().clone() else { return };
        match write_png(&path, png) {
            Ok(()) => self.code.set(0),
            Err(e) => eprintln!("trindle-screenshot: {e}"),
        }
    }

    fn pin(&self, picture: Pixmap, size: Pt, view: Pt) {
        let id = self.next.get();
        self.next.set(id + 1);
        let unpin = self.unpin.clone();
        if let Some(shown) = pin::show(&self.events, &self.display, picture, size, view, move || {
            unpin.send(id);
        }) {
            self.pins.borrow_mut().push((id, shown));
        }
    }

    fn save_as(self: &Rc<Self>, png: Vec<u8>) {
        if self.say.bus.is_none() {
            self.say.not_saved(t!("screenshot-no-bus"));
            return;
        }
        let folder = home().join(FOLDER);
        let _ = std::fs::create_dir_all(&folder);
        let out = self.out.clone();
        let ask = Ask { title: t!("screenshot-save-title").into(), folder: Some(folder), name: Some(file_name(&now(), 1)), filters: Vec::new() };
        let Some(listen) = chooser::save(&self.events, ask, move |chosen| { out.send(Out::Saved(chosen, Some(png))); }) else {
            self.say.not_saved(t!("screenshot-no-chooser"));
            return;
        };
        *self.asking.borrow_mut() = Some(listen);
        if let Some(o) = self.overlay.borrow().as_ref() {
            o.window.set_visible(false);
        }
    }

    fn maybe_quit(&self) {
        if self.overlay.borrow().is_none() && self.pins.borrow().is_empty() && self.asking.borrow().is_none() {
            self.events.quit();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blur_is_made_once_on_release_not_at_every_pointer_move() {
        let (w, h) = (400u32, 300u32);
        let size = (f64::from(w), f64::from(h));
        let core = Rc::new(Core {
            shot: RefCell::new(Shot { part: Some(Rect { x: 0.0, y: 0.0, w: size.0, h: size.1 }), tool: Some(Tool::Blur), ..blank() }),
            still: Pixmap::new(w, h).unwrap(), size, shown: Cell::new(Rect { x: 0.0, y: 0.0, w: size.0, h: size.1 }),
            win: RefCell::new(Weak::new()), display: None, fonts: Fonts::new(),
        });
        let mut screen = Screen { core: core.clone(), out: Loop::new().post(|_: Out| {}), start: (0.0, 0.0), handing: false };
        screen.begin((10.0, 10.0));
        for x in [50.0, 120.0, 200.0] {
            screen.drag((x, 100.0));
            let st = core.shot.borrow();
            assert!(matches!(st.drawing.as_ref().map(|m| &m.shape), Some(Shape::Blur(_, _, None))), "nothing is pixelated while dragging");
        }
        let mut blur = Mark::begin(Tool::Blur, (10.0, 10.0), COLOURS[0].0, THICKNESS[1].0, 1.0, 0);
        blur.drag((200.0, 100.0));
        assert!(matches!(blur.shape, Shape::Blur(_, _, None)));
        blur.make_blur(&core.still);
        assert!(matches!(blur.shape, Shape::Blur(_, _, Some(_))), "the blocks are made when asked, as on release");
    }

    fn blank() -> Shot {
        Shot::empty(COLOURS[0].0, THICKNESS[1].0)
    }

    fn with_marks(marks: Vec<Mark>, tool: Option<Tool>) -> (Rc<Core>, Screen) {
        let size = (400.0, 300.0);
        let mut done = History::default();
        marks.into_iter().for_each(|m| done.push(m));
        let core = Rc::new(Core {
            shot: RefCell::new(Shot { part: Some(Rect { x: 0.0, y: 0.0, w: size.0, h: size.1 }), tool, marks: done, ..blank() }),
            still: Pixmap::new(400, 300).unwrap(), size, shown: Cell::new(Rect { x: 0.0, y: 0.0, w: size.0, h: size.1 }),
            win: RefCell::new(Weak::new()), display: None, fonts: Fonts::new(),
        });
        let screen = Screen { core: core.clone(), out: Loop::new().post(|_: Out| {}), start: (0.0, 0.0), handing: false };
        (core, screen)
    }

    fn over(core: &Core, p: Pt) -> Pt {
        let s = core.view().scale();
        (p.0 / s, p.1 / s)
    }

    fn grip_of(core: &Core, i: usize) -> Pt {
        let g = core.shot.borrow().marks.done()[i].grip(&core.fonts, core.view().scale());
        over(core, g)
    }

    fn select(core: &Core, i: usize) {
        core.shot.borrow_mut().selected = Some(i);
    }

    fn click(core: &Core, screen: &mut Screen, at: Pt) {
        let p = over(core, at);
        screen.start = p;
        screen.begin(p);
        screen.end();
    }

    fn selected(core: &Core) -> Option<usize> {
        core.shot.borrow().selected
    }

    fn drag_by(core: &Core, screen: &mut Screen, from: Pt, d: Pt) {
        screen.start = from;
        screen.begin(from);
        screen.drag((from.0 + d.0 / core.view().scale(), from.1 + d.1 / core.view().scale()));
        screen.end();
    }

    #[test]
    fn a_placed_text_mark_moves_by_its_handle_and_keeps_its_words_and_look() {
        let mut words = Mark::begin(Tool::Text, (100.0, 100.0), COLOURS[3].0, THICKNESS[2].0, 1.5, 0);
        words.shape = Shape::Text((100.0, 100.0), "Look here".into());
        let (core, mut screen) = with_marks(vec![words], None);
        select(&core, 0);
        let grip = grip_of(&core, 0);
        drag_by(&core, &mut screen, grip, (40.0, 25.0));
        let st = core.shot.borrow();
        let m = &st.marks.done()[0];
        assert!(matches!(&m.shape, Shape::Text(p, w) if *p == (140.0, 125.0) && w == "Look here"), "{:?}", m.shape);
        assert_eq!((m.colour, m.thick, m.unit), (COLOURS[3].0, THICKNESS[2].0, 1.5));
        assert_eq!(st.doing, Doing::Idle);
    }

    #[test]
    fn every_kind_of_mark_has_a_handle_and_moves_by_it() {
        for tool in Tool::ALL {
            let mut m = Mark::begin(tool, (100.0, 100.0), COLOURS[1].0, THICKNESS[1].0, 1.0, 1);
            if tool == Tool::Text {
                m.shape = Shape::Text((100.0, 100.0), "Words".into());
            } else {
                m.drag((160.0, 140.0));
            }
            let (core, mut screen) = with_marks(vec![m], Some(tool));
            select(&core, 0);
            let before = core.shot.borrow().marks.done()[0].bounds(&core.fonts);
            let grip = grip_of(&core, 0);
            drag_by(&core, &mut screen, grip, (30.0, 20.0));
            let st = core.shot.borrow();
            let after = st.marks.done()[0].bounds(&core.fonts);
            assert_eq!(st.marks.done().len(), 1, "{tool:?} drew a new mark instead");
            assert_eq!((after.x - before.x, after.y - before.y, after.w, after.h), (30.0, 20.0, before.w, before.h), "{tool:?}");
        }
    }

    #[test]
    fn undo_walks_a_move_back_and_redo_forward_in_order_with_drawing() {
        let mut line = Mark::begin(Tool::Line, (100.0, 100.0), COLOURS[0].0, THICKNESS[1].0, 1.0, 0);
        line.drag((200.0, 100.0));
        let (core, mut screen) = with_marks(vec![line], None);
        select(&core, 0);
        let grip = grip_of(&core, 0);
        drag_by(&core, &mut screen, grip, (30.0, 20.0));
        let at = |core: &Core| core.shot.borrow().marks.done().iter().map(|m| m.bounds(&core.fonts).x).collect::<Vec<_>>();
        assert_eq!(at(&core), vec![130.0]);
        screen.undo();
        assert_eq!(at(&core), vec![100.0], "undo takes the move back, and the mark stays");
        assert!(core.shot.borrow().marks.can_redo());
        screen.redo();
        assert_eq!(at(&core), vec![130.0], "redo moves it again");
        screen.undo();
        screen.undo();
        assert!(at(&core).is_empty(), "the next undo takes the mark itself");
        screen.redo();
        assert_eq!(at(&core), vec![100.0], "redo brings the mark back where it was drawn");
        screen.redo();
        assert_eq!(at(&core), vec![130.0]);
        assert!(!core.shot.borrow().marks.can_redo());
    }

    #[test]
    fn a_drag_away_from_every_handle_still_draws_a_new_mark() {
        let mut line = Mark::begin(Tool::Line, (100.0, 100.0), COLOURS[0].0, THICKNESS[1].0, 1.0, 0);
        line.drag((200.0, 100.0));
        let (core, mut screen) = with_marks(vec![line], Some(Tool::Box));
        let from = over(&core, (250.0, 200.0));
        screen.start = from;
        screen.begin(from);
        assert_eq!(core.shot.borrow().doing, Doing::Drawing);
        screen.drag(over(&core, (300.0, 250.0)));
        screen.end();
        let st = core.shot.borrow();
        assert_eq!(st.marks.done().len(), 2);
        assert!(matches!(st.marks.done()[0].shape, Shape::Line(a, b) if a == (100.0, 100.0) && b == (200.0, 100.0)));
    }

    fn line_at(y: f64) -> Mark {
        let mut m = Mark::begin(Tool::Line, (100.0, y), COLOURS[0].0, THICKNESS[1].0, 1.0, 0);
        m.drag((200.0, y));
        m
    }

    #[test]
    fn nothing_selected_shows_no_handle_and_a_handle_that_is_not_shown_cannot_be_pulled() {
        let (core, mut screen) = with_marks(vec![line_at(100.0)], None);
        assert_eq!(selected(&core), None);
        assert!(core.shot.borrow().selected_mark().is_none());
        let grip = grip_of(&core, 0);
        drag_by(&core, &mut screen, grip, (30.0, 20.0));
        assert_eq!(core.shot.borrow().marks.done()[0].bounds(&core.fonts).x, 100.0, "a hidden handle moved the mark");
    }

    #[test]
    fn a_mark_just_drawn_is_the_selected_one_and_can_be_moved_at_once() {
        let (core, mut screen) = with_marks(vec![line_at(100.0)], Some(Tool::Box));
        let from = over(&core, (250.0, 200.0));
        screen.start = from;
        screen.begin(from);
        screen.drag(over(&core, (320.0, 260.0)));
        screen.end();
        assert_eq!(selected(&core), Some(1));
        let grip = grip_of(&core, 1);
        drag_by(&core, &mut screen, grip, (10.0, 10.0));
        assert_eq!(core.shot.borrow().marks.done().len(), 2);
        assert_eq!(core.shot.borrow().marks.done()[1].bounds(&core.fonts).x, 260.0);
    }

    #[test]
    fn clicking_another_mark_moves_the_one_handle_there_whatever_tool_is_chosen() {
        for tool in [None, Some(Tool::Pen), Some(Tool::Text)] {
            let (core, mut screen) = with_marks(vec![line_at(100.0), line_at(200.0)], tool);
            select(&core, 0);
            click(&core, &mut screen, (150.0, 200.0));
            assert_eq!(selected(&core), Some(1), "{tool:?}");
            assert_eq!(core.shot.borrow().marks.done().len(), 2, "{tool:?} drew a dot on a click");
            assert!(core.shot.borrow().typing.is_none() && core.shot.borrow().drawing.is_none());
            assert_eq!(core.shot.borrow().doing, Doing::Idle);
        }
    }

    #[test]
    fn the_topmost_mark_under_a_click_is_taken() {
        let (core, mut screen) = with_marks(vec![line_at(100.0), line_at(100.0)], None);
        click(&core, &mut screen, (150.0, 100.0));
        assert_eq!(selected(&core), Some(1));
    }

    #[test]
    fn clicking_empty_canvas_shows_no_handle() {
        let (core, mut screen) = with_marks(vec![line_at(100.0)], None);
        select(&core, 0);
        click(&core, &mut screen, (300.0, 250.0));
        assert_eq!(selected(&core), None);
    }

    #[test]
    fn clicking_a_text_mark_shows_its_handle() {
        let mut words = Mark::begin(Tool::Text, (100.0, 100.0), COLOURS[3].0, THICKNESS[1].0, 1.0, 0);
        words.shape = Shape::Text((100.0, 100.0), "Look here".into());
        let (core, mut screen) = with_marks(vec![line_at(200.0), words], Some(Tool::Text));
        click(&core, &mut screen, (110.0, 100.0));
        assert_eq!(selected(&core), Some(1));
        assert!(core.shot.borrow().typing.is_none(), "the click began new words");
        click(&core, &mut screen, (110.0, 200.0));
        assert_eq!(selected(&core), Some(0), "one handle at a time");
    }

    #[test]
    fn words_finished_are_the_selected_mark_and_a_drag_over_a_mark_still_draws() {
        let (core, mut screen) = with_marks(vec![line_at(100.0)], Some(Tool::Text));
        let from = over(&core, (300.0, 250.0));
        screen.start = from;
        screen.begin(from);
        screen.end();
        screen.typed("Hi");
        screen.stop_typing(true);
        assert_eq!(selected(&core), Some(1));
        core.shot.borrow_mut().tool = Some(Tool::Box);
        let over_line = over(&core, (120.0, 100.0));
        screen.start = over_line;
        screen.begin(over_line);
        screen.drag(over(&core, (180.0, 150.0)));
        screen.end();
        assert_eq!(core.shot.borrow().marks.done().len(), 3, "a drag from a mark's body did not draw");
        assert_eq!(selected(&core), Some(2));
    }

    #[test]
    fn undo_and_redo_walk_the_selected_handle_with_the_mark() {
        let (core, mut screen) = with_marks(vec![line_at(100.0), line_at(200.0)], None);
        select(&core, 1);
        screen.undo();
        assert_eq!(selected(&core), None, "the selected mark is gone, so nothing is selected");
        screen.redo();
        assert_eq!(selected(&core), None);
        select(&core, 0);
        screen.undo();
        assert_eq!(selected(&core), Some(0), "a mark that is still there keeps its handle");
    }

    fn said(text: &str) -> Mark {
        let mut words = Mark::begin(Tool::Text, (100.0, 100.0), COLOURS[3].0, THICKNESS[1].0, 1.0, 0);
        words.shape = Shape::Text((100.0, 100.0), text.into());
        words
    }

    fn words_of(core: &Core, i: usize) -> String {
        match &core.shot.borrow().marks.done()[i].shape {
            Shape::Text(_, w) => w.clone(),
            other => panic!("{other:?}"),
        }
    }

    fn open_words(text: &str, tool: Option<Tool>) -> (Rc<Core>, Screen) {
        let (core, mut screen) = with_marks(vec![said(text)], tool);
        click(&core, &mut screen, (110.0, 100.0));
        (core, screen)
    }

    #[test]
    fn a_click_on_finished_words_opens_them_with_the_caret_at_the_end_and_the_handle_shown() {
        for tool in [None, Some(Tool::Pen), Some(Tool::Text)] {
            let (core, mut screen) = open_words("Look", tool);
            assert_eq!(selected(&core), Some(0), "{tool:?}");
            screen.typed(" here");
            assert_eq!(words_of(&core, 0), "Look here", "{tool:?}: typing adds at the end");
            assert!(core.shot.borrow().selected_mark().is_some(), "the handle stays while editing");
        }
    }

    #[test]
    fn backspace_and_the_arrows_work_on_the_words_being_edited() {
        let (core, mut screen) = open_words("Look", None);
        screen.back();
        assert_eq!(words_of(&core, 0), "Loo");
        screen.caret_by(-1);
        screen.typed("X");
        assert_eq!(words_of(&core, 0), "LoXo");
        screen.caret_by(1);
        screen.caret_by(1);
        screen.caret_by(1);
        screen.typed("!");
        assert_eq!(words_of(&core, 0), "LoXo!", "the caret stops at the end");
        for _ in 0..9 {
            screen.caret_by(-1);
        }
        screen.back();
        screen.typed("é");
        assert_eq!(words_of(&core, 0), "éLoXo!", "nothing is removed before the start");
    }

    #[test]
    fn a_click_outside_the_chosen_part_picks_no_mark() {
        let (core, mut screen) = with_marks(vec![line_at(100.0)], None);
        core.shot.borrow_mut().part = Some(Rect { x: 0.0, y: 200.0, w: 400.0, h: 100.0 });
        click(&core, &mut screen, (150.0, 100.0));
        assert_eq!(selected(&core), None, "the mark is cut away by the part, so it cannot be picked");
        core.shot.borrow_mut().part = Some(Rect { x: 0.0, y: 0.0, w: 400.0, h: 150.0 });
        click(&core, &mut screen, (150.0, 100.0));
        assert_eq!(selected(&core), Some(0), "a mark inside the part is picked as before");
    }

    #[test]
    fn backspace_and_the_arrows_step_by_whole_letters_as_seen() {
        let (core, mut screen) = open_words("ae\u{301}\u{1F468}\u{200D}\u{1F469}", None);
        screen.back();
        assert_eq!(words_of(&core, 0), "ae\u{301}", "a joined emoji goes in one");
        screen.back();
        assert_eq!(words_of(&core, 0), "a", "a letter with its accent goes in one");
        screen.typed("e\u{301}x");
        screen.caret_by(-1);
        screen.caret_by(-1);
        screen.typed("-");
        assert_eq!(words_of(&core, 0), "a-e\u{301}x", "the caret never stops inside an accented letter");
        screen.caret_by(1);
        screen.caret_by(1);
        screen.typed("+");
        assert_eq!(words_of(&core, 0), "a-e\u{301}x+");
    }

    #[test]
    fn delete_takes_the_whole_letter_after_the_caret() {
        let (core, mut screen) = open_words("e\u{301}\u{1F468}\u{200D}\u{1F469}x", None);
        for _ in 0..3 {
            screen.caret_by(-1);
        }
        screen.delete();
        assert_eq!(words_of(&core, 0), "\u{1F468}\u{200D}\u{1F469}x");
        screen.delete();
        assert_eq!(words_of(&core, 0), "x");
        screen.delete();
        screen.delete();
        assert_eq!(words_of(&core, 0), "");
    }

    #[test]
    fn left_goes_left_on_the_screen_in_hebrew_and_right_in_english() {
        assert_eq!(marks::caret_step(Keysym::Left, "abc"), Some(-1));
        assert_eq!(marks::caret_step(Keysym::Left, "\u{5E9}\u{5DC}"), Some(1));
        assert_eq!(marks::caret_step(Keysym::Right, "\u{5E9}\u{5DC}"), Some(-1));
        assert_eq!(marks::caret_step(Keysym::Up, "abc"), None);
    }

    #[test]
    fn the_caret_of_hebrew_words_starts_at_the_right_and_ends_at_the_left() {
        let mut m = said("\u{5E9}\u{5DC}\u{5D5}\u{5DD}");
        let fonts = Fonts::new();
        let (start, _) = m.caret(&fonts, 0).unwrap();
        let (end, _) = m.caret(&fonts, m.words().unwrap().len()).unwrap();
        assert!(start.0 > end.0, "the first letter is at the right: {start:?} {end:?}");
        m.shape = Shape::Text((100.0, 100.0), "ab".into());
        let (start, _) = m.caret(&fonts, 0).unwrap();
        let (end, _) = m.caret(&fonts, 2).unwrap();
        assert!(start.0 < end.0, "Latin runs the other way");
    }

    #[test]
    fn one_editing_session_is_one_undo_step_in_order_with_draws_and_moves() {
        let (core, mut screen) = with_marks(vec![said("Look")], None);
        click(&core, &mut screen, (110.0, 100.0));
        screen.typed(" here");
        screen.back();
        screen.typed("e!");
        screen.stop_typing(true);
        assert_eq!(words_of(&core, 0), "Look here!");
        let grip = grip_of(&core, 0);
        drag_by(&core, &mut screen, grip, (40.0, 25.0));
        screen.undo();
        assert_eq!(words_of(&core, 0), "Look here!", "undo takes the move back first");
        screen.undo();
        assert_eq!(words_of(&core, 0), "Look", "one undo puts all the old words back");
        assert_eq!(core.shot.borrow().marks.done().len(), 1);
        screen.redo();
        assert_eq!(words_of(&core, 0), "Look here!", "redo puts the new words back");
        screen.redo();
        let st = core.shot.borrow();
        assert!(matches!(&st.marks.done()[0].shape, Shape::Text(p, _) if *p == (140.0, 125.0)), "redo walks on to the move");
    }

    #[test]
    fn words_emptied_are_removed_when_editing_ends_and_undo_brings_them_back() {
        let (core, mut screen) = open_words("Hi", None);
        screen.back();
        screen.back();
        screen.stop_typing(true);
        assert_eq!(words_of(&core, 0), "", "nothing is left to draw");
        assert_eq!(selected(&core), None, "an emptied mark has no handle");
        click(&core, &mut screen, (110.0, 100.0));
        assert!(core.shot.borrow().edit.of.is_none(), "emptied words cannot be picked");
        screen.undo();
        assert_eq!(words_of(&core, 0), "Hi");
    }

    #[test]
    fn escape_ends_editing_as_it_ends_typing_and_leaves_the_old_words() {
        let (core, mut screen) = open_words("Look", None);
        screen.typed(" here");
        screen.stop_typing(false);
        assert_eq!(words_of(&core, 0), "Look");
        assert!(!core.shot.borrow().marks.can_redo());
        screen.undo();
        assert!(core.shot.borrow().marks.done().is_empty(), "no step was made, so undo takes the words themselves");
    }

    #[test]
    fn a_click_elsewhere_ends_editing_and_unchanged_words_make_no_undo_step() {
        let (core, mut screen) = open_words("Look", None);
        click(&core, &mut screen, (300.0, 250.0));
        assert!(core.shot.borrow().edit.of.is_none());
        assert_eq!(selected(&core), None);
        let (core, mut screen) = open_words("Look", None);
        screen.typed("s");
        click(&core, &mut screen, (300.0, 250.0));
        assert_eq!(words_of(&core, 0), "Looks");
        screen.undo();
        assert_eq!(words_of(&core, 0), "Look");
    }

    #[test]
    fn a_drag_on_words_with_a_drawing_tool_still_draws_and_a_slipped_click_still_edits() {
        let (core, mut screen) = with_marks(vec![said("Look here")], Some(Tool::Box));
        let from = over(&core, (110.0, 100.0));
        screen.start = from;
        screen.begin(from);
        screen.drag(over(&core, (180.0, 150.0)));
        screen.end();
        assert_eq!(core.shot.borrow().marks.done().len(), 2, "the drag drew");
        assert!(core.shot.borrow().edit.of.is_none());
        let from = over(&core, (101.0, 100.0));
        screen.start = from;
        screen.begin(from);
        screen.drag((from.0 + 3.0, from.1));
        screen.end();
        assert!(core.shot.borrow().edit.of.is_some(), "under 4 pixels is a click");
    }

    #[test]
    fn saving_while_editing_keeps_the_words_as_they_stand_with_no_caret() {
        let (core, mut screen) = open_words("Look", None);
        screen.typed("s");
        let before = core.result().unwrap().1;
        screen.finish(Finish::Copy);
        assert!(core.shot.borrow().edit.of.is_none(), "editing ended");
        assert_eq!(words_of(&core, 0), "Looks");
        assert_eq!(core.result().unwrap().1, before, "the picture carries the words and no caret");
    }

    #[test]
    #[ignore = "writes a picture when TRINDLE_SHOTS names a folder"]
    fn shoot_the_move_handles() {
        use crate::toolkit::theme::Theme;
        use crate::toolkit::ui::Ui;
        let Some(dir) = std::env::var_os("TRINDLE_SHOTS").map(PathBuf::from) else { return };
        let mut words = Mark::begin(Tool::Text, (300.0, 280.0), COLOURS[0].0, THICKNESS[1].0, 1.0, 0);
        words.shape = Shape::Text((300.0, 280.0), "Look here".into());
        let mut frame = Mark::begin(Tool::Box, (300.0, 400.0), COLOURS[1].0, THICKNESS[0].0, 1.0, 0);
        frame.drag((520.0, 480.0));
        let spot = Mark::begin(Tool::Number, (640.0, 320.0), COLOURS[3].0, THICKNESS[1].0, 1.0, 1);
        let (core, mut screen) = with_marks(vec![words, frame, spot], None);
        let size = (1280.0, 800.0);
        screen.core = Rc::new(Core {
            shot: RefCell::new(Shot { part: Some(Rect { x: 200.0, y: 200.0, w: 700.0, h: 400.0 }), selected: Some(1), ..core.shot.replace(blank()) }),
            still: Pixmap::new(1280, 800).unwrap(), size, shown: Cell::new(Rect { x: 0.0, y: 0.0, w: size.0, h: size.1 }),
            win: RefCell::new(Weak::new()), display: None, fonts: Fonts::new(),
        });
        std::fs::create_dir_all(&dir).unwrap();
        let mut pix = Pixmap::new(2240, 1400).unwrap();
        Ui::new(screen.view(), Theme::chosen()).paint(&mut pix.as_mut(), 1.75);
        pix.save_png(dir.join("screenshot-handle-selected.png")).unwrap();
    }

    #[test]
    #[ignore = "writes a picture when TRINDLE_SHOTS names a folder"]
    fn shoot_the_words_being_edited() {
        use crate::toolkit::theme::Theme;
        use crate::toolkit::ui::Ui;
        let Some(dir) = std::env::var_os("TRINDLE_SHOTS").map(PathBuf::from) else { return };
        let mut words = said("Look here");
        words.shape = Shape::Text((300.0, 280.0), "Look here".into());
        let (core, mut screen) = with_marks(vec![words], None);
        let size = (1280.0, 800.0);
        screen.core = Rc::new(Core {
            shot: RefCell::new(Shot { part: Some(Rect { x: 200.0, y: 200.0, w: 700.0, h: 400.0 }), ..core.shot.replace(blank()) }),
            still: Pixmap::new(1280, 800).unwrap(), size, shown: Cell::new(Rect { x: 0.0, y: 0.0, w: size.0, h: size.1 }),
            win: RefCell::new(Weak::new()), display: None, fonts: Fonts::new(),
        });
        click(&screen.core.clone(), &mut screen, (310.0, 280.0));
        screen.caret_by(-1);
        screen.caret_by(-1);
        std::fs::create_dir_all(&dir).unwrap();
        let mut pix = Pixmap::new(2240, 1400).unwrap();
        Ui::new(screen.view(), Theme::chosen()).paint(&mut pix.as_mut(), 1.75);
        pix.save_png(dir.join("screenshot-text-edit.png")).unwrap();
    }

    #[test]
    fn asked_for_by_the_report_only_handing_over_finishes() {
        let (w, h) = (400u32, 300u32);
        let size = (f64::from(w), f64::from(h));
        let core = Rc::new(Core {
            shot: RefCell::new(Shot { part: Some(Rect { x: 0.0, y: 0.0, w: size.0, h: size.1 }), ..blank() }),
            still: Pixmap::new(w, h).unwrap(), size, shown: Cell::new(Rect { x: 0.0, y: 0.0, w: size.0, h: size.1 }),
            win: RefCell::new(Weak::new()), display: None, fonts: Fonts::new(),
        });
        let events = Loop::new();
        let sent = Rc::new(Cell::new(0));
        let s = sent.clone();
        let mut screen = Screen { core, out: events.post(move |_: Out| s.set(s.get() + 1)), start: (0.0, 0.0), handing: true };
        for other in [Finish::Copy, Finish::Save, Finish::SaveAs, Finish::Pin] {
            screen.finish(other);
        }
        let quit = events.clone();
        events.after(Duration::from_millis(50), move || quit.quit());
        events.run();
        assert_eq!(sent.get(), 0, "a way of finishing other than handing over was taken");
        screen.update(Msg::Act(Act::AddToReport));
        let quit = events.clone();
        events.after(Duration::from_millis(50), move || quit.quit());
        events.run();
        assert_eq!(sent.get(), 1, "Add to report did not hand the part over");
    }

    #[test]
    fn a_failed_save_leaves_no_empty_picture_behind() {
        let dir = std::env::temp_dir().join(format!("trindle-shot-fail-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(save_in(&dir, |_| Err("no room".into())).is_err());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        assert!(save_in(&dir, |p| std::fs::write(p, b"x").map_err(|e| e.to_string())).is_ok());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_folder_that_cannot_be_written_gives_its_own_reason() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("trindle-shot-ro-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o500)).unwrap();
        let why = next_in(&dir).unwrap_err();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        // SAFETY: geteuid takes no arguments and cannot fail.
        if unsafe { libc::geteuid() } != 0 {
            assert_ne!(why, t!("screenshot-no-free-name"));
        }
    }

    #[test]
    fn a_save_or_copy_that_works_shows_nothing() {
        let notice = [["tick_", "at_edge"].concat(), ["say", ".done()"].concat()];
        assert!(notice.iter().all(|w| !include_str!("mod.rs").contains(w)), "the screenshot tool asks the ring for no notice");
        assert!(!crate::ring::XML.contains("Tick"), "the ring offers no Done notice to other programs");
    }

    #[test]
    fn the_screenshot_overlay_draws_only_pairs_the_table_holds() {
        use crate::toolkit::theme::{drawn, Theme};
        let (w, h) = (1280u32, 800u32);
        let mut still = Pixmap::new(w, h).unwrap();
        for (i, px) in still.pixels_mut().iter_mut().enumerate() {
            let (x, y) = ((i % w as usize) as u32, (i / w as usize) as u32);
            *px = tiny_skia::PremultipliedColorU8::from_rgba((x / 6) as u8, (y / 4) as u8, 120, 255).unwrap();
        }
        let size = (f64::from(w), f64::from(h));
        let events = Loop::new();
        let core = Rc::new(Core {
            shot: RefCell::new(blank()),
            still, size, shown: Cell::new(Rect { x: 0.0, y: 0.0, w: size.0, h: size.1 }),
            win: RefCell::new(Weak::new()), display: None, fonts: Fonts::new(),
        });
        let screen = Screen { core: core.clone(), out: events.post(|_: Out| {}), start: (0.0, 0.0), handing: false };
        drawn::none(drawn::in_every_look("the screenshot overlay", 3, || {
            let part = Rect { x: 200.0, y: 150.0, w: 700.0, h: 420.0 };
            *core.shot.borrow_mut() = blank();
            drawn::window("asking for a part", screen.view(), Theme::chosen(), (w, h), true);
            {
                let mut st = core.shot.borrow_mut();
                st.part = Some(part);
                st.doing = Doing::Choosing((200.0, 150.0), None);
            }
            drawn::window("dragging a part out", screen.view(), Theme::chosen(), (w, h), true);
            {
                let mut st = core.shot.borrow_mut();
                st.doing = Doing::Idle;
                st.tool = Some(Tool::Number);
                for (i, (colour, _)) in COLOURS.iter().enumerate() {
                    st.marks.push(Mark::begin(Tool::Number, (260.0 + 80.0 * i as f64, 300.0), *colour, THICKNESS[i % 3].0, 1.0, i as u32 + 1));
                }
            }
            drawn::window("a part chosen, with numbered spots", screen.view(), Theme::chosen(), (w, h), true);
        }));
    }

    #[test]
    fn named_by_the_time_and_never_over_another() {
        let when = Local::utc(1_788_505_389);
        assert_eq!(file_name(&when, 1), "Screenshot 2026-09-04 07.03.09.png");
        assert_eq!(file_name(&when, 2), "Screenshot 2026-09-04 07.03.09 (2).png");
    }

    #[test]
    fn a_picture_replaced_is_whole_as_it_was_when_the_new_one_cannot_be_written() {
        let dir = std::env::temp_dir().join(format!("trindle-screenshot-whole-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("holiday.png");
        std::fs::write(&file, b"the old picture").unwrap();
        crate::common::files::FULL.set(true);
        let failed = write_png(&file, b"a new picture, longer than the old one");
        crate::common::files::FULL.set(false);
        assert!(failed.is_err());
        assert_eq!(std::fs::read(&file).unwrap(), b"the old picture");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        write_png(&file, b"a new picture").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"a new picture");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
