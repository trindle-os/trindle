//! A notification as a rounded square, stacking from a corner of the screen.

use crate::toolkit::colour::paint;
use crate::toolkit::text::{Align, Fonts, Layout, Style};
use crate::toolkit::theme;
use crate::toolkit::ui::rounded;
use crate::toolkit::widget::{Pen, Rect};

use super::notify;
use crate::toolkit::t;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    BottomRight,
    BottomLeft,
    TopLeft,
    TopRight,
}

impl Corner {
    pub fn from_setting(value: &str) -> Corner {
        match value {
            "bottom-left" => Corner::BottomLeft,
            "top-left" => Corner::TopLeft,
            "top-right" => Corner::TopRight,
            _ => Corner::BottomRight,
        }
    }

    pub fn chosen() -> Corner {
        Corner::from_setting(&notify::corner_setting())
    }

    pub fn right(self) -> bool {
        matches!(self, Corner::BottomRight | Corner::TopRight)
    }

    pub fn bottom(self) -> bool {
        matches!(self, Corner::BottomRight | Corner::BottomLeft)
    }
}

pub const MIN_TARGET: f32 = 24.0;

pub const EDGE_SHARE: f32 = 0.15;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sizes {
    pub across: f32,
    pub least: f32,
    pub gap: f32,
    pub margin: f32,
    pub button: f32,
}

impl Sizes {
    pub fn sheet() -> Sizes {
        let s = theme::sheet();
        Sizes {
            across: s.circle.round(),
            least: s.circle_rest_least.round().min(s.circle.round()),
            gap: s.circle_gap.round(),
            margin: s.circle_margin.round(),
            button: (s.ring_button * s.circle_button).round().max(MIN_TARGET),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub w: f32,
    pub h: f32,
    pub words: f32,
}

impl Shape {
    pub fn square(d: f32, words: f32) -> Shape {
        Shape { w: d, h: d, words }
    }

    pub fn at_least(self, other: Shape) -> Shape {
        Shape { w: self.w.max(other.w), h: self.h.max(other.h), words: self.words }
    }

    pub fn whole(self) -> Shape {
        Shape { w: self.w.round(), h: self.h.round(), words: self.words }
    }

    pub fn holds(self, x: f32, y: f32) -> bool {
        (0.0..=self.w).contains(&x) && (0.0..=self.h).contains(&y)
    }
}

#[cfg(test)]
pub fn places(corner: Corner, screen: (f32, f32), shapes: &[Shape], k: Sizes) -> Vec<(f32, f32, Shape)> {
    places_sharing(corner, screen, &shapes.iter().map(|s| (*s, 1.0)).collect::<Vec<_>>(), k)
}

pub fn places_sharing(corner: Corner, (w, h): (f32, f32), shapes: &[(Shape, f32)], k: Sizes) -> Vec<(f32, f32, Shape)> {
    let shift = (h * EDGE_SHARE).round();
    let mut away = shift;
    let mut out = Vec::new();
    for &(s, kept) in shapes {
        let x = if corner.right() { w - k.margin - s.w } else { k.margin };
        let y = if corner.bottom() { h - k.margin - away - s.h } else { k.margin + away };
        if kept >= 1.0 && (y < k.margin || y + s.h > h - k.margin || s.w > w - 2.0 * k.margin) {
            break;
        }
        out.push((x, y.round(), s));
        away += ((s.h + k.gap) * kept.clamp(0.0, 1.0)).round();
    }
    out
}

pub fn column_anchor(corner: Corner, (w, h): (f32, f32), k: Sizes) -> (f32, f32) {
    let shift = (h * EDGE_SHARE).round();
    (if corner.right() { w - k.margin } else { k.margin }, if corner.bottom() { h - k.margin - shift } else { k.margin + shift })
}

pub fn room(k: Sizes, (w, h): (f32, f32)) -> (f32, f32) {
    ((w - 2.0 * k.margin).floor(), (h - 2.0 * k.margin - (h * EDGE_SHARE).round()).floor())
}

pub fn size_at(from: Shape, to: Shape, t: f32) -> Shape {
    let e = crate::toolkit::motion::ease().at(t);
    Shape { w: from.w + (to.w - from.w) * e, h: from.h + (to.h - from.h) * e, words: to.words }
}

pub const TEXT: f32 = 14.0;

const WORDS_LEAST: f32 = 4.0;

pub fn rest(fonts: &Fonts, k: Sizes, screen: (f32, f32), n: usize, title: &str, body: &str) -> Shape {
    shape(fonts, k, screen, n, TEXT, title, body)
}

pub fn grown(fonts: &Fonts, k: Sizes, rest: Shape, n: usize, title: &str, body: &str, screen: (f32, f32)) -> Shape {
    let size = words(true);
    if size == rest.words {
        return rest;
    }
    let grown = shape(fonts, k, screen, n, size, title, body);
    if grown.w >= rest.w {
        return grown;
    }
    let holds = |h: f32| flow(fonts, 1.0, k, Shape { w: rest.w, h, words: size }, title, body, (SLACK, SLACK)).fits;
    Shape { w: rest.w, h: smallest(height_least(k), grown.h, 2.0, holds), words: size }
}

pub fn shape(fonts: &Fonts, k: Sizes, screen: (f32, f32), n: usize, words: f32, title: &str, body: &str) -> Shape {
    let (rw, rh) = room(k, screen);
    let (least_w, least_h) = (width_least(n, k), height_least(k));
    let most = (theme::sheet().circle_most * screen.1).round().min(rh).max(least_h);
    let mut words = words;
    loop {
        let holds = |w: f32, h: f32| flow(fonts, 1.0, k, Shape { w, h, words }, title, body, (SLACK, SLACK)).fits;
        if holds(most, most) {
            let w = smallest(least_w.max(least_h), most, 2.0, |d| holds(d, d));
            return Shape { w, h: smallest(least_h, w, 2.0, |h| holds(w, h)), words };
        }
        if holds(rw, most) {
            let w = smallest(most, rw, 2.0, |w| holds(w, most));
            return Shape { w, h: smallest(least_h, most, 2.0, |h| holds(w, h)), words };
        }
        if holds(rw, rh) || words <= WORDS_LEAST {
            let h = smallest(most, rh, 2.0, |h| holds(rw, h));
            return Shape { w: smallest(least_w, rw, 2.0, |w| holds(w, h)), h, words };
        }
        words = (words - 1.0).max(WORDS_LEAST);
    }
}

fn smallest(from: f32, most: f32, step: f32, holds: impl Fn(f32) -> bool) -> f32 {
    let at = |i: u32| (from + i as f32 * step).min(most);
    let (mut lo, mut hi) = (0u32, ((most - from) / step).ceil().max(0.0) as u32);
    while lo < hi {
        let mid = (lo + hi) / 2;
        if holds(at(mid)) { hi = mid } else { lo = mid + 1 }
    }
    at(lo)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Note,
    Snooze,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Snooze {
    Minutes10,
    Hour1,
    Hours6,
    Morning,
}

pub const SNOOZES: [Snooze; 4] = [Snooze::Minutes10, Snooze::Hour1, Snooze::Hours6, Snooze::Morning];

pub const MORNING_HOUR: i32 = 8;

impl Snooze {
    pub fn words(self) -> &'static str {
        match self {
            Snooze::Minutes10 => t!("ring-snooze-10-minutes"),
            Snooze::Hour1 => t!("ring-snooze-1-hour"),
            Snooze::Hours6 => t!("ring-snooze-6-hours"),
            Snooze::Morning => t!("ring-snooze-next-morning"),
        }
    }

    pub fn tip(self) -> &'static str {
        match self {
            Snooze::Minutes10 => t!("ring-snooze-for-10-minutes"),
            Snooze::Hour1 => t!("ring-snooze-for-1-hour"),
            Snooze::Hours6 => t!("ring-snooze-for-6-hours"),
            Snooze::Morning => t!("ring-snooze-for-next-morning"),
        }
    }

    pub fn seconds(self, hour: i32, minute: i32, second: i32) -> i64 {
        match self {
            Snooze::Minutes10 => 10 * 60,
            Snooze::Hour1 => 3600,
            Snooze::Hours6 => 6 * 3600,
            Snooze::Morning => {
                let now = (hour * 3600 + minute * 60 + second) as i64;
                let at = MORNING_HOUR as i64 * 3600;
                if now < at { at - now } else { 24 * 3600 - now + at }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Open,
    Close,
    Pin,
    Snooze,
    ClearAll,
    Copy,
    Drive,
    Allow,
    Settings,
    Keep,
    TurnOff,
    Pick(Snooze),
    Back,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub act: Act,
    pub at: Rect,
    pub round: bool,
}

const ROW: f32 = MIN_TARGET;
const EDGE_ROOM: f32 = 2.0;
const BUTTON_GAP: f32 = 6.0;

pub fn edge_room() -> f32 {
    let s = theme::sheet();
    (s.focus_offset + s.focus_width).ceil().max(EDGE_ROOM)
}
const ICON: f32 = 16.0;
const ICON_GAP: f32 = 2.0;

pub const NOTE_GAP: f32 = 4.0;

pub const UNDER_WORDS: f32 = 25.0;

fn foot_gap() -> f32 {
    UNDER_WORDS
}
const MEASURE: f32 = 30.0;
const SLACK: f32 = 0.96;
const SNOOZE_WIDTH: f32 = 168.0;

const CARD_PAD: f32 = 8.0;

fn card_pad() -> f32 {
    CARD_PAD.max(edge_room())
}

fn strip_height(k: Sizes) -> f32 {
    k.button + 2.0 * edge_room()
}

fn width_least(n: usize, k: Sizes) -> f32 {
    let b = k.button;
    (2.0 * card_pad() + n as f32 * b + n.saturating_sub(1) as f32 * BUTTON_GAP).max(SNOOZE_WIDTH)
}

fn height_least(k: Sizes) -> f32 {
    2.0 * card_pad() + ICON + ICON_GAP + foot_gap() + strip_height(k)
}

pub fn snoozing(shape: Shape) -> Shape {
    let tall = 2.0 * card_pad() + 2.0 * ROW + BUTTON_GAP + foot_gap() + strip_height(Sizes::sheet());
    Shape { w: shape.w.max(SNOOZE_WIDTH), h: shape.h.max(tall), words: shape.words }
}

fn button_places(n: usize, shape: Shape, k: Sizes) -> Vec<Rect> {
    let (b, pad) = (k.button, card_pad());
    let y = shape.h - strip_height(k) + edge_room();
    (0..n).map(|i| {
        let x = if i + 1 == n { shape.w - pad - b } else { pad + i as f32 * (b + BUTTON_GAP) };
        Rect { x, y, w: b, h: b }
    }).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Buttons {
    pub many: bool,
    pub extra: Option<Act>,
}

impl Buttons {
    pub fn count(self) -> usize {
        self.list().len()
    }

    pub fn list(self) -> Vec<Act> {
        let mut out = vec![Act::Pin, Act::Snooze, Act::Copy];
        if self.extra == Some(Act::TurnOff) {
            out.push(Act::Keep);
        }
        out.extend(self.extra.filter(|a| matches!(a, Act::Drive | Act::Allow | Act::Settings | Act::TurnOff)));
        if self.many {
            out.push(Act::ClearAll);
        }
        out.push(Act::Close);
        out
    }
}

impl Act {
    pub fn name(self, pinned: bool, copied: bool) -> String {
        match self {
            Act::Open => t!("ring-open").into(),
            Act::Close => t!("ring-close").into(),
            Act::Back => t!("ring-act-back").into(),
            Act::Pin if pinned => t!("ring-act-unpin").into(),
            Act::Pin => t!("ring-act-pin").into(),
            Act::Snooze => t!("ring-act-snooze").into(),
            Act::ClearAll => t!("ring-act-clear-all").into(),
            Act::Copy if copied => t!("ring-act-copied").into(),
            Act::Copy => t!("ring-act-copy").into(),
            Act::Drive => t!("ring-open").into(),
            Act::Allow => crate::plugins::allow_word().into(),
            Act::Settings => t!("ring-quick-more-settings").into(),
            Act::Keep => t!("ring-act-keep").into(),
            Act::TurnOff => t!("ring-act-switch-off").into(),
            Act::Pick(s) => s.tip().into(),
        }
    }
}

pub fn text_box(k: Sizes, shape: Shape) -> Rect {
    let (pad, top) = (card_pad(), card_pad() + ICON + ICON_GAP);
    let foot = shape.h - strip_height(k) - foot_gap();
    Rect { x: pad, y: top, w: shape.w - 2.0 * pad, h: foot - top }
}

pub struct Piece {
    pub text: Layout,
    pub x: f32,
    pub y: f32,
    pub heavy: bool,
}

pub struct Message {
    pub pieces: Vec<Piece>,
    pub fits: bool,
}

pub fn words(pointed: bool) -> f32 {
    if pointed { theme::sheet().text.0 } else { TEXT }
}

fn style(s: f32, size: f32, heavy: bool, align: Align) -> Style {
    let mut st = Style::new((size * s).round());
    st.align = align;
    if heavy {
        st.weight = theme::sheet().note_title_weight;
    }
    st
}

fn columns(shape: Shape, area: Rect) -> usize {
    let gap = theme::sheet().gap;
    (((area.w + gap) / (MEASURE * shape.words + gap)).ceil() as usize).max(1)
}

fn right_to_left(all: &[&Layout]) -> bool {
    let (rtl, every) = all.iter().flat_map(|l| &l.lines).flat_map(|l| &l.glyphs)
        .fold((0usize, 0usize), |(r, n), g| (r + usize::from(g.rtl), n + 1));
    2 * rtl > every
}

fn lines_of(text: &Layout, from: usize, to: usize) -> Layout {
    let mut out = text.clone();
    out.lines = text.lines[from..to].to_vec();
    out.height = out.lines.last().map_or(0.0, |l| l.top + l.height) - out.lines.first().map_or(0.0, |l| l.top);
    out.width = out.widest();
    out
}

pub fn message(fonts: &Fonts, s: f32, k: Sizes, shape: Shape, title: &str, body: &str) -> Message {
    let measured = flow(fonts, s, k, shape, title, body, (SLACK, 1.0));
    if measured.fits { measured } else { flow(fonts, s, k, shape, title, body, (1.0, 1.0)) }
}

fn flow(fonts: &Fonts, s: f32, k: Sizes, shape: Shape, title: &str, body: &str, slack: (f32, f32)) -> Message {
    let area = text_box(k, shape);
    let n = columns(shape, area);
    let gap = theme::sheet().gap;
    let column = (area.w - (n - 1) as f32 * gap) / n as f32;
    let (wide, high) = ((column * s * slack.0).floor(), area.h * s * slack.1);
    let laid: Vec<(Layout, bool)> = [(title, true), (body, false)].into_iter().filter(|(t, _)| !t.is_empty())
        .map(|(t, heavy)| (fonts.layout(t, &style(s, shape.words, heavy, Align::Start), Some(wide)), heavy)).collect();
    let rtl = right_to_left(&laid.iter().map(|(l, _)| l).collect::<Vec<_>>());
    let (mut runs, mut col, mut used) = (Vec::new(), 0usize, 0.0f32);
    let mut fits = true;
    for (i, (text, _)) in laid.iter().enumerate() {
        let mut from = 0;
        for (j, line) in text.lines.iter().enumerate() {
            fits &= line.width <= wide + 0.5 && line.height <= high;
            if used > 0.0 && used + line.height > high + 0.5 {
                if j > from {
                    runs.push((i, from, j, col, used - (text.lines[j].top - text.lines[from].top)));
                }
                (col, used, from) = (col + 1, 0.0, j);
            }
            used += line.height;
        }
        if text.lines.len() > from {
            let tall = text.lines.last().map_or(0.0, |l| l.top + l.height) - text.lines[from].top;
            runs.push((i, from, text.lines.len(), col, used - tall));
        }
    }
    fits &= col < n;
    let step = (column + gap) * s;
    let pieces = runs.into_iter().map(|(i, from, to, c, top)| {
        let (text, heavy) = &laid[i];
        let at = if rtl { n.saturating_sub(c + 1) } else { c };
        Piece {
            x: area.x * s + at as f32 * step,
            y: area.y * s + top - text.lines[from].top,
            text: lines_of(text, from, to),
            heavy: *heavy,
        }
    }).collect();
    Message { pieces, fits }
}

pub fn parts(face: Face, buttons: Buttons, k: Sizes, shape: Shape) -> Vec<Part> {
    let mut out = Vec::new();
    match face {
        Face::Note => {
            let list = buttons.list();
            for (act, at) in list.iter().zip(button_places(list.len(), shape, k)) {
                out.push(Part { act: *act, at, round: true });
            }
            out.push(Part { act: Act::Open, at: Rect { x: 0.0, y: 0.0, w: shape.w, h: shape.h }, round: false });
        }
        Face::Snooze => {
            let (pad, b) = (card_pad(), k.button);
            let (across, down) = ((shape.w - 2.0 * pad - BUTTON_GAP) / 2.0, (shape.h - strip_height(k) - foot_gap() - 2.0 * pad - BUTTON_GAP) / 2.0);
            for (i, s) in SNOOZES.iter().enumerate() {
                let (c, r) = ((i % 2) as f32, (i / 2) as f32);
                out.push(Part { act: Act::Pick(*s), at: Rect { x: pad + c * (across + BUTTON_GAP), y: pad + r * (down + BUTTON_GAP), w: across, h: down }, round: false });
            }
            out.push(Part { act: Act::Back, at: Rect { x: shape.w - pad - b, y: shape.h - strip_height(k) + edge_room(), w: b, h: b }, round: true });
        }
    }
    out
}

pub fn pressed(face: Face, buttons: Buttons, k: Sizes, shape: Shape, x: f32, y: f32) -> Option<Act> {
    if !shape.holds(x, y) {
        return None;
    }
    let all = parts(face, buttons, k, shape);
    all.iter().filter(|p| p.act != Act::Open).chain(all.iter().filter(|p| p.act == Act::Open))
        .find(|p| p.at.contains(x, y)).map(|p| p.act)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    pub id: u32,
    pub pinned: bool,
    pub moved: bool,
}

pub fn cleared(all: &[Held]) -> Vec<u32> {
    all.iter().filter(|h| !h.pinned && !h.moved).map(|h| h.id).collect()
}

pub struct Spec<'a> {
    pub shape: Shape,
    pub icon: &'a str,
    pub title: &'a str,
    pub body: &'a str,
    pub face: Face,
    pub buttons: Buttons,
    pub copied: bool,
    pub pinned: bool,
    pub hot: Option<Act>,
    pub moving: bool,
}

const MOVING_EDGE: f32 = 3.0;

fn button_icon(act: Act) -> &'static str {
    match act {
        Act::Close => crate::common::icons::CLOSE_ICON,
        Act::Back => crate::common::icons::BACK_ICON,
        Act::Pin => crate::common::icons::PIN_ICON,
        Act::Snooze => crate::common::icons::SNOOZE_ICON,
        Act::Copy => crate::common::icons::COPY_ICON,
        Act::Drive => crate::common::icons::OPEN_FOLDER_ICON,
        Act::Allow => crate::common::icons::CONFIRM_ICON,
        Act::Settings => crate::common::icons::SETTINGS_ICON,
        Act::Keep => crate::common::icons::CONFIRM_ICON,
        Act::TurnOff => crate::common::icons::STOP_ICON,
        Act::ClearAll => crate::common::icons::REMOVE_ICON,
        Act::Open | Act::Pick(_) => crate::common::icons::OPEN_ICON,
    }
}

fn fill(canvas: &mut tiny_skia::PixmapMut, r: Rect, c: crate::toolkit::colour::Colour) {
    fill_with(canvas, r, c, crate::toolkit::theme::corner_px(crate::toolkit::theme::Part::Button, r.w.min(r.h), 1.0));
}

fn fill_with(canvas: &mut tiny_skia::PixmapMut, r: Rect, c: crate::toolkit::colour::Colour, corner: f32) {
    if let Some(path) = rounded(r, corner) {
        let mut p = paint(c);
        p.anti_alias = true;
        canvas.fill_path(&path, &p, tiny_skia::FillRule::Winding, tiny_skia::Transform::identity(), None);
    }
}

fn rounded_bottom(r: Rect, corner: f32) -> Option<tiny_skia::Path> {
    const ARC: f32 = 0.447_715;
    let c = corner.min(r.w / 2.0).min(r.h).max(0.0);
    let (right, bottom, k) = (r.x + r.w, r.y + r.h, c * ARC);
    let mut p = tiny_skia::PathBuilder::new();
    p.move_to(r.x, r.y);
    p.line_to(right, r.y);
    p.line_to(right, bottom - c);
    p.cubic_to(right, bottom - k, right - k, bottom, right - c, bottom);
    p.line_to(r.x + c, bottom);
    p.cubic_to(r.x + k, bottom, r.x, bottom - k, r.x, bottom - c);
    p.close();
    p.finish()
}

pub fn paint_note(canvas: &mut tiny_skia::PixmapMut, pen: &Pen, (x, y): (f32, f32), spec: &Spec) {
    let (s, t, k, shape) = (pen.scale, pen.theme, Sizes::sheet(), spec.shape);
    let whole = Rect { x, y, w: shape.w * s, h: shape.h * s };
    let edge = if spec.moving { t.accent } else { t.card_edge };
    let rim = if spec.moving { MOVING_EDGE * s } else { s };
    let corner = theme::corner_px(theme::Part::Card, whole.h, s);
    fill_with(canvas, whole, edge, corner);
    let inner = Rect { x: x + rim, y: y + rim, w: whole.w - 2.0 * rim, h: whole.h - 2.0 * rim };
    fill_with(canvas, inner, t.raised, (corner - rim).max(0.0));
    let strip = ((strip_height(k) * s).round()).min(inner.h);
    let strip_at = Rect { x: inner.x, y: inner.y + inner.h - strip, w: inner.w, h: strip };
    if let Some(path) = rounded_bottom(strip_at, (corner - rim).max(0.0)) {
        let mut p = paint(theme::over(t.band, t.raised));
        p.anti_alias = true;
        canvas.fill_path(&path, &p, tiny_skia::FillRule::Winding, tiny_skia::Transform::identity(), None);
    }
    let place = |r: Rect| Rect { x: x + r.x * s, y: y + r.y * s, w: r.w * s, h: r.h * s };
    if spec.face == Face::Note {
        let icon = (ICON * s).round() as u32;
        let m = message(pen.fonts, s, k, shape, spec.title, spec.body);
        let (cx, iy) = (x + card_pad() * s, y + card_pad() * s);
        if pen.icons.draw(canvas, spec.icon, cx.round() as i32, iy.round() as i32, icon, 1, t.fg).is_none() {
            pen.icons.draw(canvas, crate::common::icons::NOTIFICATIONS_ICON, cx.round() as i32, iy.round() as i32, icon, 1, t.fg);
        }
        if spec.pinned {
            pen.icons.draw(canvas, crate::common::icons::PIN_ICON, (cx + (ICON * 1.5 * s).round()).round() as i32, iy.round() as i32, icon, 1, t.fg);
        }
        for p in &m.pieces {
            pen.fonts.draw(canvas, &p.text, x + p.x, y + p.y, if p.heavy { t.fg } else { t.muted });
        }
    }
    for p in parts(spec.face, spec.buttons, k, shape) {
        match p.act {
            Act::Open => {}
            Act::Pick(choice) => {
                let r = place(p.at);
                fill(canvas, r, if spec.hot == Some(p.act) { t.hover } else { t.control });
                let mut st = style(s, TEXT, false, Align::Centre);
                st.weight = theme::sheet().note_title_weight;
                let layout = pen.fonts.layout(choice.words(), &st, None);
                pen.fonts.draw(canvas, &layout, r.x + ((r.w - layout.width) / 2.0).round(), r.y + ((r.h - layout.height) / 2.0).round(), t.fg);
            }
            act => {
                let r = place(p.at);
                let on = (act == Act::Pin && spec.pinned) || (act == Act::Copy && spec.copied);
                fill(canvas, r, if on { t.picked } else if spec.hot == Some(act) { t.hover } else { t.control });
                let side = (r.w * 0.58).round() as u32;
                let icon = button_icon(act);
                pen.icons.draw(canvas, icon, (r.x + (r.w - side as f32) / 2.0).round() as i32, (r.y + (r.h - side as f32) / 2.0).round() as i32,
                               side, 1, if on { t.on_picked } else { t.fg });
            }
        }
    }
}

#[cfg(test)]
mod tests;
