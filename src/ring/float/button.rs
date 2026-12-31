//! The button's window.

use std::cell::RefCell;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::rc::{Rc, Weak};
use std::time::Duration;

use tiny_skia::{FillRule, Mask, PathBuilder, Pixmap, PixmapMut, PixmapPaint, Stroke, Transform};

use super::keys::{self, Act};
use crate::common::float::{self, Place, Said, State};
use crate::common::style;
use crate::ring::ctx::Ctx;
use crate::toolkit::colour::{paint, Colour};
use crate::toolkit::event::Loop;
use crate::toolkit::input::Input;
use crate::toolkit::theme;
use crate::toolkit::ui::{rounded, App, Shown};
use crate::toolkit::widget::{drawing, layers, Length, Node, Pen, Pointer, Rect};
use crate::toolkit::window::{Edges, Keys, Kind, Layer, Panel, Window};

pub const NAME: &str = "trindle-float";
const BARS: (f32, f32) = (0.56, 0.5);
const BAR_LEAST: f32 = 0.14;
const RIM: f32 = 1.0;
const RIM_RED: f32 = 2.0;
const RIM_PROGRESS: f32 = 3.0;
const PAUSED: f32 = 0.55;
const ARC_STEPS: f32 = 96.0;

pub fn spoken_name(label: &str, line: &str) -> String {
    if line.is_empty() { label.to_string() } else { format!("{label}: {line}") }
}

pub fn sweep(progress: f32) -> f32 {
    if (0.0..=1.0).contains(&progress) { progress * TAU } else { 0.0 }
}

pub fn disc_rows(side: u32) -> Vec<[i32; 4]> {
    let r = side as f32 / 2.0;
    (0..side).filter_map(|y| {
        let half = (r * r - (y as f32 + 0.5 - r).powi(2)).max(0.0).sqrt();
        let (from, to) = ((r - half).round() as i32, (r + half).round() as i32);
        (to > from).then_some([from, y as i32, to - from, 1])
    }).collect()
}

pub fn heights(level: f32, n: usize) -> Vec<f32> {
    let level = if (0.0..=1.0).contains(&level) { level } else { 0.0 };
    (0..n).map(|i| {
        let shape = ((i as f32 + 0.5) / n as f32 * PI).sin();
        (BAR_LEAST + (1.0 - BAR_LEAST) * level * shape).clamp(BAR_LEAST, 1.0)
    }).collect()
}

#[derive(Debug, Default)]
pub struct Drag {
    start: Option<(f32, f32)>,
    dragging: bool,
}

#[derive(Debug, PartialEq)]
pub enum Ended {
    Press,
    Dragged,
    Nothing,
}

impl Drag {
    pub fn down(&mut self, x: f32, y: f32) {
        *self = Drag { start: Some((x, y)), dragging: false };
    }

    pub fn step(&mut self, x: f32, y: f32) -> Option<(f32, f32)> {
        let (sx, sy) = self.start?;
        let d = (x - sx, y - sy);
        if !self.dragging && f64::from(d.0).hypot(f64::from(d.1)) <= float::DRAG {
            return None;
        }
        self.dragging = true;
        Some(d)
    }

    pub fn up(&mut self) -> Ended {
        let ended = match (self.start, self.dragging) {
            (None, _) => Ended::Nothing,
            (Some(_), true) => Ended::Dragged,
            (Some(_), false) => Ended::Press,
        };
        *self = Drag::default();
        ended
    }

    pub fn cancel(&mut self) {
        *self = Drag::default();
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesture {
    Press { own: bool },
    Menu { by_key: bool },
    Placed(Place),
    Leave,
}

#[derive(Clone, Debug)]
pub enum Msg {
    Pointer(Pointer),
    Key(Act),
}

pub struct Button {
    icon: Rc<str>,
    label: String,
    said: Said,
    size: f32,
    drag: Drag,
    held: bool,
    moved: bool,
    at: (f64, f64),
    screen: (f64, f64),
    events: Loop,
    win: Rc<RefCell<Weak<Window>>>,
    on: Rc<dyn Fn(Gesture)>,
}

impl Button {
    fn later(&self, call: impl FnOnce(&Window) + 'static) {
        let win = self.win.borrow().clone();
        self.events.after(Duration::ZERO, move || {
            if let Some(w) = win.upgrade() {
                call(&w);
            }
        });
    }

    pub fn at(&self) -> (f64, f64) {
        self.at
    }

    pub fn set_said(&mut self, said: Said) {
        self.said = said;
    }

    pub fn place(&self) -> Place {
        float::place_at(self.at, f64::from(self.size), self.screen, f64::from(style::float_edge()))
    }

    pub fn set_held(&mut self, held: bool) {
        self.held = held;
    }

    pub fn take_moved(&mut self) -> Option<Place> {
        std::mem::take(&mut self.moved).then(|| self.place())
    }

    fn go_to(&mut self, to: (f64, f64)) {
        let (size, edge) = (f64::from(self.size), f64::from(style::float_edge()));
        self.at = float::corner(float::place_at(to, size, self.screen, edge), size, self.screen, edge);
        let (x, y) = (self.at.0.round() as i32, self.at.1.round() as i32);
        self.later(move |w| w.set_margins([y, 0, 0, x]));
    }

    fn pressed_by_key(&mut self) {
        self.held = false;
        (self.on)(Gesture::Leave);
        (self.on)(Gesture::Press { own: crate::ring::kept::own_press() });
    }
}

impl Button {
    fn keyed(&mut self, act: Act) {
        match act {
            Act::Press => self.pressed_by_key(),
            Act::Move(dx, dy) => {
                self.go_to((self.at.0 + dx, self.at.1 + dy));
                self.moved = true;
            }
            Act::Menu | Act::Leave => {
                self.held = false;
                (self.on)(if act == Act::Menu { Gesture::Menu { by_key: true } } else { Gesture::Leave });
            }
        }
    }
}

impl App for Button {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        let p = match msg {
            Msg::Pointer(p) => p,
            Msg::Key(act) => return self.keyed(act),
        };
        match p {
            Pointer::Down(x, y) => self.drag.down(x, y),
            Pointer::Move(x, y) => {
                let Some((dx, dy)) = self.drag.step(x, y) else { return };
                self.go_to((self.at.0 + f64::from(dx), self.at.1 + f64::from(dy)));
            }
            Pointer::Up(..) => match self.drag.up() {
                Ended::Press => (self.on)(Gesture::Press { own: crate::ring::kept::own_press() }),
                Ended::Dragged => (self.on)(Gesture::Placed(self.place())),
                Ended::Nothing => {}
            },
            Pointer::Menu(..) => {
                self.drag.cancel();
                (self.on)(Gesture::Menu { by_key: false });
            }
            _ => {}
        }
    }

    fn intercept(&self, input: &Input, _keys: bool) -> Option<Msg> {
        let Input::Key { sym, mods, repeat, .. } = input else { return None };
        keys::act(self.held, *sym, *mods, *repeat).map(Msg::Key)
    }

    fn view(&self) -> Node<Msg> {
        let (icon, said, held) = (self.icon.clone(), self.said.clone(), self.held);
        let name = spoken_name(&self.label, &said.line);
        let working = said.state == State::Working;
        let face = drawing((self.size, self.size), "", move |canvas, pen| paint_button(canvas, pen, &icon, &said, held))
            .width(Length::Fill).height(Length::Fill).on_pointer(Msg::Pointer).called(name);
        if !working {
            return face;
        }
        layers(vec![face, crate::ring::attention::spinner_mark(self.size)])
    }
}

fn fill_disc(canvas: &mut PixmapMut, (cx, cy): (f32, f32), r: f32, colour: Colour) {
    if let Some(path) = PathBuilder::from_circle(cx, cy, r.max(0.1)) {
        let mut p = paint(colour);
        p.anti_alias = true;
        canvas.fill_path(&path, &p, FillRule::Winding, Transform::identity(), None);
    }
}

const ICON_SHARE: f32 = 0.6;

pub(super) fn icon_square((cx, cy): (f32, f32), r: f32) -> (i32, i32, u32) {
    let half = r * ICON_SHARE;
    ((cx - half).round() as i32, (cy - half).round() as i32, (half * 2.0).round().max(1.0) as u32)
}

fn icon_in_disc(canvas: &mut PixmapMut, pen: &Pen, icon: &str, (cx, cy): (f32, f32), r: f32) {
    let (w, h) = (canvas.width(), canvas.height());
    let (Some(mut layer), Some(mut mask), Some(disc)) = (Pixmap::new(w, h), Mask::new(w, h), PathBuilder::from_circle(cx, cy, r.max(0.1))) else { return };
    mask.fill_path(&disc, FillRule::Winding, true, Transform::identity());
    let (x, y, side) = icon_square((cx, cy), r);
    if pen.icons.draw(&mut layer.as_mut(), icon, x, y, side, 1, pen.theme.fg).is_some() {
        canvas.draw_pixmap(0, 0, layer.as_ref(), &PixmapPaint::default(), Transform::identity(), Some(&mask));
    }
}

fn arc(canvas: &mut PixmapMut, (cx, cy): (f32, f32), r: f32, width: f32, turn: f32, colour: Colour) {
    if turn <= 0.0 {
        return;
    }
    let steps = ((turn / TAU * ARC_STEPS).ceil() as usize).max(2);
    let mut path = PathBuilder::new();
    for k in 0..=steps {
        let a = -FRAC_PI_2 + turn * k as f32 / steps as f32;
        let (x, y) = (cx + r * a.cos(), cy + r * a.sin());
        if k == 0 { path.move_to(x, y) } else { path.line_to(x, y) }
    }
    let Some(path) = path.finish() else { return };
    let mut p = paint(colour);
    p.anti_alias = true;
    let line = Stroke { width, line_cap: tiny_skia::LineCap::Round, ..Stroke::default() };
    canvas.stroke_path(&path, &p, &line, Transform::identity(), None);
}

pub fn paint_button(canvas: &mut PixmapMut, pen: &Pen, icon: &str, said: &Said, held: bool) {
    let (s, t) = (pen.scale, pen.theme);
    let (w, h) = (canvas.width() as f32, canvas.height() as f32);
    let (centre, r) = ((w / 2.0, h / 2.0), w.min(h) / 2.0);
    let fetching = said.state == State::Fetching && !held;
    let (rim, edge) = if held {
        (theme::sheet().focus_width.max(RIM), t.lit_edge)
    } else if said.state == State::Error {
        (RIM_RED, t.danger)
    } else if fetching {
        (RIM_PROGRESS, t.control)
    } else {
        (RIM, t.card_edge)
    };
    let rim = rim * s;
    let inner = r - rim;
    fill_disc(canvas, centre, r, edge);
    fill_disc(canvas, centre, inner, t.raised);
    match said.state {
        State::Listening => bars(canvas, Rect { x: w * (1.0 - BARS.0) / 2.0, y: h * (1.0 - BARS.1) / 2.0, w: w * BARS.0, h: h * BARS.1 }, said.level, s, t.accent),
        State::Working => {}
        _ => icon_in_disc(canvas, pen, icon, centre, inner),
    }
    if said.state == State::Paused {
        fill_disc(canvas, centre, inner, Colour { a: 1.0 - PAUSED, ..t.raised });
    }
    if fetching {
        #[cfg(test)]
        theme::drawn::ink(canvas, theme::drawn::Kind::Icon, t.soft, (0.0, 0.0, w, h));
        arc(canvas, centre, r - rim / 2.0, rim, sweep(said.progress), t.soft);
    }
}

fn bars(canvas: &mut PixmapMut, room: Rect, level: f32, s: f32, colour: Colour) {
    let n = style::float_bars();
    let gap = (style::float_bar_gap() * s).round();
    let wide = ((room.w - gap * (n as f32 - 1.0)) / n as f32).max(1.0);
    #[cfg(test)]
    theme::drawn::ink(canvas, theme::drawn::Kind::Icon, colour, (room.x, room.y, room.w, room.h));
    for (i, part) in heights(level, n).into_iter().enumerate() {
        let tall = (room.h * part).max(wide);
        let bar = Rect { x: room.x + i as f32 * (wide + gap), y: room.y + (room.h - tall) / 2.0, w: wide, h: tall };
        if let Some(path) = rounded(bar, wide / 2.0) {
            let mut p = paint(colour);
            p.anti_alias = true;
            canvas.fill_path(&path, &p, FillRule::Winding, Transform::identity(), None);
        }
    }
}

pub fn open(ctx: &Rc<Ctx>, icon: Rc<str>, label: String, said: Said, at: (f64, f64), screen: (f64, f64), on: Rc<dyn Fn(Gesture)>) -> Option<Shown<Button>> {
    let size = style::float_size();
    let kind = Kind::Panel(Panel {
        layer: Layer::Overlay, edges: Edges::TOP | Edges::LEFT, keep: -1,
        margins: [at.1.round() as i32, 0, 0, at.0.round() as i32], keys: Keys::Never, name: NAME.into(), screen: None,
    });
    let win = Rc::new(RefCell::new(Weak::new()));
    let button = Button { icon, label: label.clone(), said, size, drag: Drag::default(), held: false, moved: false, at, screen, events: ctx.lp.clone(), win: win.clone(), on };
    let shown = Shown::open(&ctx.lp, &ctx.display, kind, (size as u32, size as u32), button)?;
    *win.borrow_mut() = Rc::downgrade(&shown.window);
    shown.see_through();
    shown.window.set_input_region(Some(&disc_rows(size as u32)));
    shown.spoken(&label);
    Some(shown)
}

#[cfg(test)]
pub fn test_button(icon: Rc<str>, said: Said, on: Rc<dyn Fn(Gesture)>) -> Button {
    test_button_of(icon, said, style::float_size(), on)
}

#[cfg(test)]
pub fn test_button_of(icon: Rc<str>, said: Said, size: f32, on: Rc<dyn Fn(Gesture)>) -> Button {
    let screen = (1920.0, 1080.0);
    let at = float::corner(float::START, f64::from(size), screen, f64::from(style::float_edge()));
    Button { icon, label: "Example".into(), said, size, drag: Drag::default(), held: false, moved: false, at, screen, events: Loop::new(), win: Rc::new(RefCell::new(Weak::new())), on }
}
