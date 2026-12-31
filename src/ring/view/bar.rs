//! The bar as parts of the ring's own face.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use crate::common::{apps, favourites, style};
use crate::common::style::BarSize as S;
use crate::ring::bar as rule;
use crate::ring::ctx::{msg, Ctx, Do, Msg, Program, time_and_date};
use crate::ring::notice::{words_over_bar, Line};
use crate::ring::open_windows::{paint_icon, shown_title};
use crate::ring::ticker::Ticker;
use crate::ring::windows::{Handle, Window, Windows};
use crate::toolkit::event::Flow;
use crate::toolkit::input::{Input, Keysym, Typing};
use crate::toolkit::motion::{self, Tween};
use crate::toolkit::t;
use crate::toolkit::text::Style;
use crate::toolkit::ui::Shown;
use crate::toolkit::widget::{button, card, column, drawing, label, layers, placed, row, scroll, slider, space, Landmark, Length, Node, Pointer, Rect};
use crate::toolkit::window::{Edges, Keys, Kind, Layer, Panel};

use super::arrange::found;
use super::desktops::DESKTOPS;
use super::app::first_match;
use super::app_tile::{name_is_cut, LABEL_SIZE, NAME_EDGE, NAME_GAP};
use super::middle::{core, tool_rows};
use super::paint::fill_round;
use super::{Face, ALL};

fn size(s: S) -> f32 {
    style::bar_size(s)
}

#[derive(Default)]
pub struct BarState {
    pub strip: bool,
    pub screen: Option<String>,
    pub bars: Vec<String>,
    pub popup: bool,
    pub menu: bool,
    pub slide: f32,
    pub falling: bool,
    pub height: f32,
    pub height_to: f32,
    pub ctl: f32,
    pub ltr: f32,
    pub letters: bool,
    pub shown_letters: String,
    pub shown_typed: bool,
    height_turn: u32,
    fade_turn: u32,
    pub letter_over: Option<char>,
    pub letter_kept: Option<char>,
    hold_turn: u32,
    hold_fired: bool,
    fav_drag: Option<(String, f32, f32, bool)>,
    fav_shift: std::collections::HashMap<String, f32>,
    fav_glide: Option<Tween>,
    fav_turn: u32,
    fav_drop: Option<String>,
    start_room: Rc<Cell<(f32, usize)>>,
    row_drag: Option<(String, f32, f32, bool)>,
    row_shift: std::collections::HashMap<String, f32>,
    row_glide: Option<Tween>,
    row_turn: u32,
    pub tools: bool,
    pub favs: bool,
    pub eye: bool,
    pub tool_menu: Option<(&'static str, [f32; 4])>,
    pub list_hover: Option<usize>,
    pub keep_failed: bool,
    pub tool_lit: Option<&'static str>,
    pub no_backlight: bool,
    pub no_sound: bool,
    pub tray: bool,
    pub window: bool,
    pub more: Option<usize>,
    pub pictures: Option<Vec<crate::ring::windows::Handle>>,
    pub by_pointer: bool,
    pub on_icon: bool,
    pub on_pictures: bool,
    pub notes: usize,
    pub anchor: (f32, f32),
    pub titles: bool,
    pub rtl: bool,
    pub middle: Rc<Cell<f32>>,
    pub keys_held: bool,
    pub grab: u32,
    press_closed: bool,
    pub volume: f32,
    pub brightness: f32,
    bright_gen: u32,
    tween: Option<Tween>,
    pub pointer: Rc<Cell<(f32, f32)>>,
    pub hovered: Option<Vec<Handle>>,
    pub column: Cell<Option<(f32, f32)>>,
    pub over: Option<Opener>,
    leave_turn: Rc<Cell<u32>>,
    pub leaving: Option<Leaving>,
    leave_fall: u32,
    left_measured: RefCell<Option<([usize; 4], f32)>>,
    pub keys_to: Option<Opener>,
}

impl BarState {
    pub fn own_out(&self) -> bool {
        self.tools || self.favs || self.tray || self.more.is_some() || self.pictures.is_some()
    }
}

#[derive(Clone)]
pub struct Leaving {
    node: Rc<RefCell<Option<Node<Msg>>>>,
    shot: Rc<RefCell<Option<(tiny_skia::Pixmap, u32)>>>,
    pub sunk: f32,
}

impl Leaving {
    pub fn of(node: Node<Msg>) -> Leaving {
        Leaving { node: Rc::new(RefCell::new(Some(node))), shot: Rc::default(), sunk: 0.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opener {
    Menu,
    Favourites,
    Tools,
    Tray,
    Battery,
    Clipboard,
    Notes,
    Desktops,
    Power,
}

struct Geo {
    inset: f32,
    radius: f32,
    body: f32,
    cols: usize,
    tile: f32,
    height: f32,
}

fn paint_tab(pm: &mut tiny_skia::PixmapMut, pen: &crate::toolkit::widget::Pen, (left, right): (bool, bool), r: f32) {
    let s = pen.scale;
    let (w, h) = (pm.width() as f32 / s, pm.height() as f32 / s);
    let k = 0.5523 * r;
    let mut pb = tiny_skia::PathBuilder::new();
    if left {
        pb.move_to(0.0, h);
        pb.cubic_to(k, h, r, h - r + k, r, h - r);
    } else {
        pb.move_to(r, h);
    }
    pb.line_to(r, r);
    pb.cubic_to(r, r - k, 2.0 * r - k, 0.0, 2.0 * r, 0.0);
    pb.line_to(w - 2.0 * r, 0.0);
    pb.cubic_to(w - 2.0 * r + k, 0.0, w - r, r - k, w - r, r);
    if right {
        pb.line_to(w - r, h - r);
        pb.cubic_to(w - r, h - r + k, w - k, h, w, h);
    } else {
        pb.line_to(w - r, h);
    }
    pb.close();
    let Some(path) = pb.finish() else { return };
    crate::ring::notice::float_shadow(pm, pen, Rect { x: r * s, y: 0.0, w: (w - 2.0 * r) * s, h: h * s }, r * s);
    let mut paint = tiny_skia::Paint { anti_alias: true, ..tiny_skia::Paint::default() };
    paint.set_color(pen.theme.panel.to_skia());
    pm.fill_path(&path, &paint, tiny_skia::FillRule::Winding, tiny_skia::Transform::from_scale(s, s), None);
}

#[derive(Clone, Debug, PartialEq)]
pub enum Over {
    Tools,
    Favourites,
    ToolMenu(&'static str),
    Tray,
    Window(crate::ring::windows::Handle),
    App(usize),
    Beside,
    Windows(usize),
    Pictures(Vec<crate::ring::windows::Handle>),
    Power,
    Desktops,
}

thread_local! {
    static PRESSED: Cell<(f32, f32)> = const { Cell::new((0.0, 0.0)) };
    static PRESSED_ON: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub fn note_press(x: f32, w: f32) {
    PRESSED.with(|p| p.set((x, w)));
}

pub fn last_press() -> (f32, f32) {
    PRESSED.with(|p| p.get())
}

pub fn note_screen(screen: Option<&str>) {
    PRESSED_ON.with(|p| *p.borrow_mut() = screen.map(str::to_string));
}

pub fn pressed_screen() -> Option<String> {
    PRESSED_ON.with(|p| p.borrow().clone())
}

pub type Probe = Option<Rc<RefCell<Vec<(f32, bool, bool)>>>>;

fn tile_height() -> f32 {
    rule::tile_height(size(S::TilePad), style::bar_icon(), NAME_GAP, size(S::NameHeight))
}

const MISSING_ICON: &str = "application-x-executable-symbolic";

const TOOLS_ICON: &str = "applications-utilities-symbolic";

const TOOL_KEYS: [&str; 10] = ["keep-awake", "settings", "store", "activity", "drives", "screenshot", "magnifier", "eye-dropper", "report", "keyboard"];

pub const START: &str = "bar_start";
pub const START_FIRST: &str = "first";
const FAV: &str = "f:";
const TOOL: &str = "t:";
const FAVS_BUTTON: &str = "b:favourites";
const TOOLS_BUTTON: &str = "b:tools";
const FIRST_KEPT: [&str; 2] = ["trindle-folders.desktop", "trindle-settings.desktop"];
pub const TOOLS_ORDER: &str = "bar_tools_order";

fn is_button(token: &str) -> bool {
    token == FAVS_BUTTON || token == TOOLS_BUTTON
}

pub(crate) fn start_from(text: &str, favourites: &[String], tools: &[&str]) -> Vec<String> {
    let mut seq: Vec<String> = if text.trim() == START_FIRST {
        let mut first: Vec<String> = FIRST_KEPT.iter().filter(|id| favourites.iter().any(|f| f == *id)).map(|id| format!("{FAV}{id}")).collect();
        if !favourites.iter().any(|f| f == FIRST_KEPT[1]) {
            first.push(format!("{TOOL}settings"));
        }
        first
    } else {
        text.split(',').map(str::trim).filter(|t| !t.is_empty()).map(String::from).collect()
    };
    let real = |t: &str| is_button(t) || t.strip_prefix(FAV).is_some_and(|id| favourites.iter().any(|f| f == id)) || t.strip_prefix(TOOL).is_some_and(|k| tools.contains(&k));
    let mut out: Vec<String> = Vec::new();
    for t in seq.drain(..) {
        if real(&t) && !out.contains(&t) {
            out.push(t);
        }
    }
    for b in [FAVS_BUTTON, TOOLS_BUTTON] {
        if !out.iter().any(|t| t == b) {
            out.push(b.to_string());
        }
    }
    out
}

pub(crate) fn start_kept(seq: &[String], token: &str, keep: bool) -> Vec<String> {
    let mut out: Vec<String> = seq.iter().filter(|t| *t != token).cloned().collect();
    if keep {
        let at = out.iter().rposition(|t| !is_button(t)).map_or(0, |i| i + 1);
        out.insert(at, token.to_string());
    }
    out
}

pub(crate) fn start_moved(seq: &[String], token: &str, steps: i32) -> Vec<String> {
    let mut out = seq.to_vec();
    let Some(at) = out.iter().position(|t| t == token) else { return out };
    let to = (at as i64 + steps as i64).clamp(0, out.len() as i64 - 1) as usize;
    let t = out.remove(at);
    out.insert(to, t);
    out
}

pub(crate) fn start_shown(seq: &[String], fit: usize) -> (Vec<String>, Vec<String>) {
    let (mut shown, mut over, mut items) = (Vec::new(), Vec::new(), 0);
    for t in seq {
        if is_button(t) {
            shown.push(t.clone());
        } else if items < fit {
            items += 1;
            shown.push(t.clone());
        } else {
            over.push(t.clone());
        }
    }
    (shown, over)
}

pub(crate) fn items_fit(room: f32, step: f32, least: f32) -> usize {
    if !room.is_finite() || step <= 0.0 {
        return usize::MAX;
    }
    ((room - least) / step).floor().max(0.0) as usize
}

pub(crate) fn tools_ordered<'a>(tools: &[&'a str], text: &str) -> Vec<&'a str> {
    let mut out: Vec<&'a str> = Vec::new();
    for k in text.split(',').map(str::trim) {
        if let Some(t) = tools.iter().copied().find(|t| *t == k).filter(|t| !out.contains(t)) {
            out.push(t);
        }
    }
    for t in tools {
        if !out.contains(t) {
            out.push(t);
        }
    }
    out
}

impl Face {
    pub(in crate::ring) fn look_at_clock(&mut self, now: (String, String), using: Vec<crate::common::in_use::User>) -> bool {
        let new_time = self.clock != now;
        self.clock = now;
        let held = self.using_hold.settle(std::time::Instant::now(), using);
        let new_use = self.using != held;
        self.using = held;
        let counted = self.bar.strip && self.count_waiting();
        let pinned = self.bar.strip && self.favourites_moved();
        self.updates.notice() || new_time || new_use || counted || pinned
    }

    fn favourites_moved(&mut self) -> bool {
        let before = self.favourites.clone();
        self.read_favourites(false);
        before != self.favourites
    }

    fn count_waiting(&mut self) -> bool {
        let notes = crate::ring::notify::list().len();
        std::mem::replace(&mut self.bar.notes, notes) != notes
    }

    pub(in crate::ring) fn popup_opened(&mut self, menu: bool) {
        self.bar.popup = true;
        self.bar.menu = menu;
        self.bar.falling = false;
        self.bar.slide = if menu { 0.0 } else { 1.0 };
        self.bar.titles = rule::titles_on();
        self.bar.rtl = rule::right_to_left(&crate::toolkit::lang::in_use());
        self.quick.set_card(style::bar_card());
        self.read_levels();
        self.bar.height_turn = self.bar.height_turn.wrapping_add(1);
        self.bar.fade_turn = self.bar.fade_turn.wrapping_add(1);
        (self.bar.ctl, self.bar.ltr, self.bar.letters) = (1.0, 0.0, false);
        self.bar.shown_letters.clear();
        (self.bar.letter_over, self.bar.letter_kept) = (None, None);
        if menu {
            self.level = ALL;
            self.typed.clear();
        }
        let natural = if menu { self.menu_geo().height } else { 0.0 };
        (self.bar.height, self.bar.height_to) = (natural, natural);
        if let Some(t) = self.bar.tween.take() {
            t.stop();
        }
        if menu {
            self.rise();
        }
    }

    pub(super) fn rise(&mut self) {
        self.bar.slide = 0.0;
        if let Some(t) = self.bar.tween.take() {
            t.stop();
        }
        let ctx = self.ctx.clone();
        self.bar.tween = Some(motion::slide(&self.ctx.lp, move |k| ctx.face(move |f| if !f.bar.falling { f.bar.slide = k }), || {}));
    }

    fn slides(&self) -> bool {
        self.bar.menu || self.bar.own_out()
            || (self.bar.popup && (self.beside.is_some() || self.power || self.quick.is_open()))
    }

    pub(in crate::ring) fn popup_close(&mut self) {
        if !self.slides() {
            return self.ctx.tell(Do::PopupGone);
        }
        if self.bar.falling {
            return;
        }
        self.bar.falling = true;
        if let Some(t) = self.bar.tween.take() {
            t.stop();
        }
        let (step, done) = (self.ctx.clone(), self.ctx.clone());
        self.bar.tween = Some(motion::slide(&self.ctx.lp, move |k| step.face(move |f| f.bar.slide = 1.0 - k), move || done.tell(Do::PopupGone)));
    }

    fn stop_fall(&mut self) {
        if std::mem::take(&mut self.bar.falling) {
            if let Some(t) = self.bar.tween.take() {
                t.stop();
            }
        }
    }

    pub(in crate::ring) fn popup_gone(&mut self) {
        self.closed();
        self.bar.popup = false;
        (self.bar.tools, self.bar.favs, self.bar.eye, self.bar.tool_menu, self.bar.list_hover) = (false, false, false, None, None);
        self.bar.tray = false;
        self.bar.window = false;
        self.bar.more = None;
        self.let_pictures_go();
        self.bar.falling = false;
        self.bar.slide = 0.0;
        if let Some(t) = self.bar.tween.take() {
            t.stop();
        }
    }

    pub(in crate::ring) fn menu_button(&mut self) {
        match rule::menu_button_does(std::mem::take(&mut self.bar.press_closed), self.bar.menu, self.bar.falling) {
            rule::MenuButton::Nothing => {}
            rule::MenuButton::Close => self.popup_close(),
            rule::MenuButton::Open => {
                self.away_cards();
                self.popup_opened(true);
            }
        }
    }

    pub(in crate::ring) fn escape_to_button(&mut self) -> bool {
        if !self.bar.popup {
            return false;
        }
        if self.bar.tool_menu.take().is_some() {
            return true;
        }
        if self.menu.is_some() || self.win_menu.is_some() {
            return false;
        }
        let Some(from) = self.showing_opener() else { return false };
        self.close();
        self.ctx.tell(Do::BarKeysTo(from));
        true
    }

    pub(in crate::ring) fn pointer_heard(&self, input: &Input) {
        match input {
            Input::PointerIn { x, y } => {
                self.bar.pointer.set((*x, *y));
            }
            Input::PointerMove { x, y } => {
                self.bar.pointer.set((*x, *y));
                if self.bar.popup {
                    self.list_menu_leave((*x, *y));
                }
                if self.bar.column.get().is_some() {
                    self.icon_left();
                }
            }
            Input::PointerOut if self.bar.column.take().is_some() => self.ctx.face(|f| f.pointer_on_pictures(true, false)),
            _ => {}
        }
    }

    pub(in crate::ring) fn bar_pressed(&mut self) {
        self.bar.press_closed = rule::press_closes_menu(self.bar.popup, self.bar.menu, self.bar.falling);
        if self.bar.press_closed {
            self.popup_close();
        }
    }

    pub(in crate::ring) fn card_away(&mut self) {
        if self.bar.popup && !self.bar.menu {
            self.close();
        }
    }

    fn away_cards(&mut self) {
        self.hand_over();
        self.stop_fall();
        self.show_power(false);
        self.close_menu();
        self.close_beside();
        self.quick.hide();
        self.win_menu = None;
        (self.bar.tools, self.bar.favs, self.bar.tray, self.bar.window, self.bar.more) = (false, false, false, false, None);
        (self.bar.eye, self.bar.tool_menu, self.bar.list_hover) = (false, None, None);
        self.let_pictures_go();
    }

    pub(super) fn power_over_bar(&mut self) {
        self.hand_over();
        self.stop_fall();
        self.win_menu = None;
        (self.bar.tools, self.bar.favs, self.bar.tray, self.bar.window, self.bar.more) = (false, false, false, false, None);
        (self.bar.eye, self.bar.tool_menu, self.bar.list_hover) = (false, None, None);
        self.let_pictures_go();
        self.bar.menu = false;
        self.bar.anchor = rule::power_place(self.size.0 as f32, style::bar_button(), style::bar_gap(), self.bar.rtl);
        self.rise();
    }

    pub(in crate::ring) fn status_page(&mut self, panel: &'static str) {
        if self.quick.shows(panel) && !self.bar.menu {
            return self.close();
        }
        self.away_cards();
        self.bar.menu = false;
        self.bar.anchor = last_press();
        self.quick.show(panel);
        self.rise();
    }

    pub(in crate::ring) fn over_page(&mut self, over: Over, x: f32, w: f32) {
        if let Over::Pictures(key) = &over {
            if rule::pictures_click(self.bar.pictures.as_ref() == Some(key), self.bar.by_pointer) == rule::PicturesClick::Keep {
                self.bar.by_pointer = false;
                return;
            }
        }
        let same = !self.bar.menu && match &over {
            Over::Tools => self.bar.tools,
            Over::Favourites => self.bar.favs,
            Over::Tray => self.bar.tray,
            Over::Windows(_) => self.bar.more.is_some(),
            Over::Pictures(key) => self.bar.pictures.as_ref() == Some(key),
            Over::Power => self.power,
            Over::Desktops => self.beside.as_ref().is_some_and(|(k, ..)| k == DESKTOPS),
            Over::Window(_) | Over::App(_) | Over::Beside | Over::ToolMenu(_) => false,
        };
        if same {
            return self.close();
        }
        let beside = self.beside.take();
        self.away_cards();
        if over == Over::Beside {
            self.beside = beside;
        }
        self.bar.menu = false;
        self.bar.slide = 1.0;
        self.bar.anchor = (x, w);
        self.bar.tools = over == Over::Tools;
        self.bar.favs = over == Over::Favourites;
        self.bar.tray = over == Over::Tray;
        self.bar.more = if let Over::Windows(from) = over { Some(from) } else { None };
        if let Over::Pictures(key) = &over {
            self.take_pictures(key.clone());
        }
        if self.bar.tools || self.bar.favs {
            (self.bar.height, self.bar.height_to) = (0.0, 0.0);
        }
        if over == Over::Power {
            self.show_power(true);
            self.bar.anchor = (x, w);
        }
        if over == Over::Desktops {
            self.desktops_beside(x, w);
        }
        if matches!(over, Over::Tools | Over::Favourites | Over::Tray | Over::Beside | Over::Desktops | Over::Windows(_) | Over::Pictures(_) | Over::Power) {
            self.rise();
        }
        match over {
            Over::Window(h) => {
                self.win_menu = Some((h, [x, 0.0, w, 0.0]));
                self.bar.window = true;
            }
            Over::App(i) => self.open_menu(i, [x, 0.0, w, 0.0]),
            Over::ToolMenu(key) => self.bar.tool_menu = Some((key, [x, 0.0, w, 0.0])),
            _ => {}
        }
    }

    pub(in crate::ring) fn showing_opener(&self) -> Option<Opener> {
        if !self.bar.popup || self.bar.falling {
            return None;
        }
        let status = |panel| !self.bar.menu && self.quick.shows(panel);
        [(self.bar.menu, Opener::Menu), (self.bar.tools, Opener::Tools), (self.bar.favs, Opener::Favourites), (self.power, Opener::Power), (self.bar.tray, Opener::Tray), (status("power"), Opener::Battery),
         (status("clipboard"), Opener::Clipboard), (status("notes"), Opener::Notes),
         (self.beside.as_ref().is_some_and(|(k, ..)| k == DESKTOPS), Opener::Desktops)]
            .into_iter().find(|(on, _)| *on).map(|(_, o)| o)
    }

    fn opener_pressed(&mut self, x: f32) {
        let across = style::bar_button();
        let (at, _) = rule::button_place(self.bar.pointer.get().0, x, across);
        self.strip_pressed(Rect { x: at, y: 0.0, w: across, h: across });
    }

    pub(in crate::ring) fn strip_pressed(&mut self, p: Rect) {
        self.pressed_at = [p.x, p.y, p.w, p.h];
        note_press(p.x, p.w);
        note_screen(self.bar.screen.as_deref());
        self.ctx.face(|f| f.bar_pressed());
        if std::mem::take(&mut self.bar.keys_held) {
            self.ctx.tell(Do::BarKeys(false));
        }
    }

    fn opener(&self, which: Opener, icon: String, tip: String, press: Msg, menu: Option<Msg>, badge: Option<String>) -> Node<Msg> {
        let across = style::bar_button();
        let lit = self.bar.over == Some(which);
        let node = drawing((across, across), tip, move |pm, pen| {
            paint_icon_button(pm, pen, &icon, lit);
            if let Some(words) = &badge {
                paint_badge(pm, pen, words);
            }
        });
        let token = match which {
            Opener::Favourites => Some(FAVS_BUTTON.to_string()),
            Opener::Tools => Some(TOOLS_BUTTON.to_string()),
            _ => None,
        };
        let (keyed, up) = (press.clone(), press.clone());
        let up = match token {
            Some(_) => msg(move |f| if !f.end_favourite_drag() { (up.0)(f) }),
            None => up,
        };
        let talk = which == Opener::Menu && menu.is_some();
        let (kt, dt, mt) = (token.clone(), token.clone(), token.clone());
        let node = node.pressable(press)
            .on_hover()
            .on_keys(move |input| match input {
                Input::Key { sym: Keysym::Return | Keysym::KP_Enter | Keysym::space, .. } => Some(keyed.clone()),
                _ => kt.clone().and_then(|t| start_key(input, t)),
            })
            .on_pointer(move |p| match p {
                Pointer::Hover(..) => Msg::unless(move |f| f.bar.over = Some(which), move |f| f.bar.over == Some(which)),
                Pointer::Leave => msg(move |f| {
                    if f.bar.over == Some(which) {
                        f.bar.over = None;
                    }
                    if which == Opener::Menu {
                        f.bar.hold_turn = f.bar.hold_turn.wrapping_add(1);
                    }
                }),
                Pointer::Down(x, _) => {
                    let dt = dt.clone();
                    msg(move |f| {
                        f.opener_pressed(x);
                        if talk {
                            f.start_hold();
                        }
                        if let Some(t) = &dt {
                            f.bar.fav_drag = Some((t.clone(), x, 0.0, false));
                        }
                    })
                }
                Pointer::Move(x, _) if mt.is_some() => msg(move |f| f.drag_favourite(x)),
                Pointer::Up(..) => up.clone(),
                _ => Msg::idle(),
            });
        let node = match menu {
            Some(m) => node.on_menu_request_at(move |_| m.clone()),
            None => node,
        };
        let node = if self.bar.keys_to.unwrap_or(Opener::Menu) == which { node.grab(self.bar.grab) } else { node };
        let node = node.width(Length::Fixed(across)).height(Length::Fixed(across));
        match token {
            Some(t) => self.start_item(&t, node),
            None => node,
        }
    }

    fn start_item(&self, token: &str, node: Node<Msg>) -> Node<Msg> {
        let dragging = self.bar.fav_drag.as_ref().is_some_and(|d| d.3);
        start_slot(token, node, rule::drag_shift(token, &self.bar.fav_shift, dragging, self.bar.fav_drop.as_deref()))
    }

    pub(in crate::ring) fn settle_popup(&mut self) {
        self.animate_menu();
        self.animate_list();
        let showing = self.bar.menu || self.bar.falling || self.power || self.quick.is_open() || self.bar.own_out()
            || self.beside.is_some() || self.menu.is_some() || self.win_menu.is_some() || self.words.is_some() || self.said.is_some();
        if self.bar.popup && !showing {
            self.close();
        }
    }

    pub(in crate::ring) fn shade_click(&mut self) {
        if self.menu.is_some() || self.beside.is_some() || self.win_menu.is_some() {
            self.close_menu();
            self.close_beside();
            self.win_menu = None;
            return;
        }
        self.close();
    }

    pub(super) fn bar_view(&self) -> Node<Msg> {
        let gap = style::bar_gap();
        let mut items = self.bar_start();
        items.push(divider());
        items.push(self.window_row(None));
        let end = self.bar_end();
        let last = end.len();
        for (k, part) in end.into_iter().enumerate() {
            items.push(part);
            if k + 1 < last {
                items.push(divider());
            }
        }
        bar_region(rule::in_reading_order(items, self.bar.rtl), gap)
    }

    fn bar_start(&self) -> Vec<Node<Msg>> {
        let size = style::bar_button();
        let all = self.all();
        let talk = crate::voice::available().then(|| msg(|f| f.talk_from_bar(crate::ring::kept::own_press())));
        let open = msg(|f| {
            f.bar.hold_turn = f.bar.hold_turn.wrapping_add(1);
            if !std::mem::take(&mut f.bar.hold_fired) {
                f.ctx.tell(Do::BarMenu)
            }
        });
        let menu = self.opener(Opener::Menu, "view-app-grid-symbolic".into(), t!("ring-all-apps").into(), open, talk, None);
        let mut left = vec![menu];
        let (shown, _) = self.start_now();
        let items = shown.iter().filter(|t| !is_button(t)).count();
        self.bar.start_room.set((self.bar.start_room.get().0, items));
        for token in shown {
            if token == FAVS_BUTTON {
                if !self.favourites_listed().is_empty() {
                    left.push(self.opener(Opener::Favourites, crate::common::icons::FAVOURITES_ICON.into(), t!("ring-bar-favourites").into(), over_here(Over::Favourites), None, None));
                }
            } else if token == TOOLS_BUTTON {
                if !self.tools_listed_now().is_empty() || !self.hidden_tools().is_empty() {
                    left.push(self.opener(Opener::Tools, TOOLS_ICON.into(), t!("ring-bar-tools").into(), over_here(Over::Tools), None, None));
                }
            } else if let Some(id) = token.strip_prefix(FAV) {
                left.extend(all.iter().position(|a| a.id == id).map(|i| self.bar_favourite(i, &all[i], size)));
            } else if let Some(key) = token.strip_prefix(TOOL) {
                left.extend(TOOL_KEYS.iter().copied().find(|k| *k == key).and_then(|k| self.bar_tool(k)));
            }
        }
        left
    }

    fn bar_end(&self) -> Vec<Node<Msg>> {
        let size = style::bar_button();
        let mut items = Vec::new();
        let (tray, hidden) = crate::ring::sni::tray().map(|t| t.split(false)).unwrap_or_default();
        let mut tray: Vec<Node<Msg>> = self.layout_button(size).into_iter().chain(tray.into_iter().map(|n| n.size(size))).collect();
        if !hidden.is_empty() {
            tray.push(self.opener(Opener::Tray, crate::common::icons::MORE_ICON.into(), t!("ring-tray-all").into(), over_here(Over::Tray), None, None));
        }
        if !tray.is_empty() {
            items.push(icon_strip(tray, self.bar.rtl));
        }
        items.extend(self.battery_button());
        items.push(icon_strip(self.status_strip(size), self.bar.rtl));
        items.push(self.bar_clock());
        items.push(self.opener(Opener::Power, crate::common::icons::POWER_ICON.into(), t!("ring-power").into(), over_here(Over::Power), None, None)
            .called(t!("ring-power-spoken")));
        items
    }

    fn status_strip(&self, size: f32) -> Vec<Node<Msg>> {
        let rows = tool_rows();
        let mut status: Vec<Node<Msg>> = Vec::new();
        status.extend(self.desktops_tip().map(|tip| self.opener(Opener::Desktops, crate::common::desktops::ICON.into(), tip, over_here(Over::Desktops), None, None)));
        status.extend(rows[1].iter().filter(|(k, _, _)| matches!(*k, "clipboard" | "notes")).map(|&(k, icon, tip)| {
            let which = if k == "notes" { Opener::Notes } else { Opener::Clipboard };
            self.opener(which, icon.into(), tip.into(), msg(move |f| f.use_tool(k)), None, rule::badge_words(status_count(k, self.bar.notes)))
        }));
        status.push(self.updates.button(size));
        status
    }

    fn bar_favourite(&self, i: usize, app: &Program, size: f32) -> Node<Msg> {
        let icons = apps::window_icons(Some(app), &app.id);
        let id = format!("{FAV}{}", app.id);
        let dragged = self.bar.fav_drag.as_ref().is_some_and(|(d, _, _, moving)| *moving && *d == id);
        let dragging = self.bar.fav_drag.as_ref().is_some_and(|d| d.3);
        let wins = self.windows_of(app);
        let state = WindowState { front: wins.iter().any(|w| w.active && !w.minimized), minimised: false, attention: wins.iter().any(|w| w.attention), several: false };
        let look = KeptLook { lit: self.hover_app == Some(i) && !dragging, dragged, open: !wins.is_empty(), state };
        let node = kept_face(app.name.clone(), icons, size, look);
        let press = msg(move |f| {
            if f.end_favourite_drag() {
                return;
            }
            let count = f.all().get(i).map_or(0, |app| f.windows_of(app).len());
            if rule::kept_press(count) == rule::KeptPress::Pictures {
                let at = f.pressed_at;
                return f.ctx.tell(Do::Over(Over::Pictures(f.kept_windows(i)), at[0], at[2]));
            }
            f.ctx.face(|r| r.card_away());
            f.activate(i)
        });
        let menu = move |at: [f32; 4]| msg(move |f| f.ctx.tell(Do::Over(Over::App(i), at[0], at[2])));
        let (token, keyed_token) = (id.clone(), id.clone());
        let node = with_press_and_menu(node, press.clone(), menu, move |p| match p {
            Pointer::Hover(x, _) => Msg::unless(move |f| f.kept_hovered(i, x, size), move |f| f.hover_app == Some(i)),
            Pointer::Leave => Msg::unless(Face::kept_left, |f| f.hover_app.is_none()),
            Pointer::Down(x, _) => {
                let id = id.clone();
                msg(move |f| f.bar.fav_drag = Some((id.clone(), x, 0.0, false)))
            }
            Pointer::Move(x, _) => msg(move |f| f.drag_favourite(x)),
            _ => Msg::idle(),
        });
        let node = with_start_keys(node, press, keyed_token);
        self.start_item(&token, node.width(Length::Fixed(size)).height(Length::Fixed(size)))
    }

    fn kept_hovered(&mut self, i: usize, x: f32, size: f32) {
        self.hover_app = Some(i);
        let count = self.all().get(i).map_or(0, |app| self.windows_of(app).len());
        if self.bar.fav_drag.is_some() || !rule::hover_shows_pictures(count) {
            return;
        }
        let (at, w) = rule::button_place(self.bar.pointer.get().0, x, size);
        note_screen(self.bar.screen.as_deref());
        self.bar.column.set(Some((at, w)));
        self.ctx.tell(Do::Pictures(self.kept_windows(i), at, w));
    }

    fn window_hovered(&mut self, key: Vec<Handle>, x: f32, wide: f32) {
        if self.bar.fav_drag.is_some() {
            return;
        }
        self.bar.hovered = Some(key.clone());
        let (at, w) = rule::button_place(self.bar.pointer.get().0, x, wide);
        note_screen(self.bar.screen.as_deref());
        self.bar.column.set(Some((at, w)));
        self.ctx.tell(Do::Pictures(key, at, w));
    }

    fn kept_left(&mut self) {
        self.hover_app = None;
        self.icon_left();
    }

    fn window_left(&mut self) {
        self.bar.hovered = None;
        self.icon_left();
    }

    pub(in crate::ring) fn icon_left(&self) {
        if !rule::in_column(self.bar.column.get(), self.bar.pointer.get().0) {
            self.bar.column.set(None);
            self.ctx.face(|f| f.pointer_on_pictures(true, false));
        }
    }

    fn bar_tool(&self, key: &'static str) -> Option<Node<Msg>> {
        let (icon, name) = Face::tool_spec(key)?;
        let icon = if key == "keep-awake" { self.tray.cup_icon() } else { icon.to_string() };
        let size = style::bar_button();
        let token = format!("{TOOL}{key}");
        let lit = self.bar.tool_lit == Some(key) || (key == "keep-awake" && crate::session::idle::keep_awake());
        let node = drawing((size, size), name, move |pm, pen| paint_icon_button(pm, pen, &icon, lit));
        let press = msg(move |f| {
            if f.end_favourite_drag() {
                return;
            }
            f.use_listed_tool(key);
        });
        let menu = move |at: [f32; 4]| msg(move |f| f.ctx.tell(Do::Over(Over::ToolMenu(key), at[0], at[2])));
        let drag = token.clone();
        let node = with_press_and_menu(node, press.clone(), menu, move |p| match p {
            Pointer::Hover(..) => Msg::unless(move |f| f.bar.tool_lit = Some(key), move |f| f.bar.tool_lit == Some(key)),
            Pointer::Leave => Msg::unless(|f| f.bar.tool_lit = None, |f| f.bar.tool_lit.is_none()),
            Pointer::Down(x, _) => {
                let t = drag.clone();
                msg(move |f| f.bar.fav_drag = Some((t.clone(), x, 0.0, false)))
            }
            Pointer::Move(x, _) => msg(move |f| f.drag_favourite(x)),
            _ => Msg::idle(),
        });
        let node = with_start_keys(node, press, token.clone());
        Some(self.start_item(&token, node.width(Length::Fixed(size)).height(Length::Fixed(size))))
    }

    pub(in crate::ring) fn bar_start_items(&self) -> Vec<String> {
        let tools = self.tools_here();
        let hidden = self.hidden_tools();
        let tools: Vec<&str> = tools.into_iter().filter(|t| !hidden.iter().any(|h| h == t)).collect();
        start_from(&crate::common::files::setting(START), &self.favourites, &tools)
    }

    fn start_now(&self) -> (Vec<String>, Vec<String>) {
        let step = style::bar_button() + style::bar_gap();
        let least = middle_least(self.bar.titles);
        let room = self.bar.start_room.get().0;
        start_shown(&self.bar_start_items(), if room > 0.0 { items_fit(room, step, least) } else { usize::MAX })
    }

    fn save_start(&mut self, seq: &[String]) {
        if let Err(e) = crate::common::files::set_setting(START, &seq.join(",")) {
            eprintln!("trindle-ring: could not keep the bar's start: {e}");
        }
        self.ctx.bar_faces_if(|_| true);
    }

    fn move_start(&mut self, token: &str, by: i32) {
        let by = if self.bar.rtl { -by } else { by };
        let (shown, _) = self.start_now();
        let Some(to) = rule::moved_to(&shown, token, by) else { return };
        let seq = self.bar_start_items();
        let target = seq.iter().position(|t| *t == to).unwrap_or(0) as i32;
        let at = seq.iter().position(|t| t == token).unwrap_or(0) as i32;
        let moved = start_moved(&seq, token, target - at);
        self.save_start(&moved);
    }

    fn drag_favourite(&mut self, x: f32) {
        let Some((id, from, dx, moving)) = self.bar.fav_drag.as_mut() else { return };
        let drawn = self.bar.fav_shift.get(id.as_str()).copied().unwrap_or(0.0);
        *dx = x + drawn - *from;
        let began = !*moving && dx.abs() >= style::bar_gap();
        *moving = *moving || began;
        if !*moving {
            return;
        }
        let (id, dx) = (id.clone(), *dx);
        if began {
            self.bar.fav_drop = None;
            self.bar.fav_shift.retain(|k, _| *k == id);
        }
        let step = style::bar_button() + style::bar_gap();
        let steps = rule::favourite_steps(dx, step, self.bar.rtl);
        let (kept, _) = self.start_now();
        let at = kept.iter().position(|f| *f == id).unwrap_or(0) as i32;
        let to = (at + steps).clamp(0, kept.len().saturating_sub(1) as i32);
        let aside = if self.bar.rtl { step } else { -step };
        let targets: std::collections::HashMap<String, f32> = kept.iter().enumerate().filter(|(_, f)| **f != id)
            .map(|(k, f)| {
                let k = k as i32;
                let by = if to > at && k > at && k <= to { aside } else if to < at && k >= to && k < at { -aside } else { 0.0 };
                (f.clone(), by)
            }).collect();
        self.bar.fav_shift.insert(id, dx);
        self.glide_favourites(targets);
    }

    fn glide_favourites(&mut self, targets: std::collections::HashMap<String, f32>) {
        let changed = targets.iter().any(|(k, v)| (self.bar.fav_shift.get(k).copied().unwrap_or(0.0) - v).abs() > 0.5);
        if !changed {
            return;
        }
        let from: Vec<(String, f32, f32)> = targets.iter().map(|(k, v)| (k.clone(), self.bar.fav_shift.get(k).copied().unwrap_or(0.0), *v)).collect();
        let turn = self.stop_favourite_glide();
        let (ctx, screen) = (self.ctx.clone(), self.bar.screen.clone());
        self.bar.fav_glide = Some(motion::slide(&self.ctx.lp, move |k| {
            let (from, screen) = (from.clone(), screen.clone());
            ctx.bar_faces_if(move |f| {
                if !f.bar.strip || f.bar.screen != screen || f.bar.fav_turn != turn {
                    return false;
                }
                for (id, a, b) in &from {
                    f.bar.fav_shift.insert(id.clone(), a + (b - a) * k);
                }
                true
            })
        }, || {}));
    }

    fn stop_favourite_glide(&mut self) -> u32 {
        if let Some(t) = self.bar.fav_glide.take() {
            t.stop();
        }
        self.bar.fav_turn = self.bar.fav_turn.wrapping_add(1);
        self.bar.fav_turn
    }

    fn end_favourite_drag(&mut self) -> bool {
        let Some((id, _, dx, moving)) = self.bar.fav_drag.take() else { return false };
        if !moving {
            return false;
        }
        self.hover_app = None;
        let step = style::bar_button() + style::bar_gap();
        let steps = rule::favourite_steps(dx, step, self.bar.rtl);
        let (kept, _) = self.start_now();
        let before = kept.iter().position(|f| *f == id);
        if let Some(to) = rule::moved_to(&kept, &id, steps) {
            let seq = self.bar_start_items();
            let (at, target) = (seq.iter().position(|t| *t == id).unwrap_or(0) as i32, seq.iter().position(|t| *t == to).unwrap_or(0) as i32);
            self.save_start(&start_moved(&seq, &id, target - at));
        }
        let moved = match (before, self.start_now().0.iter().position(|f| *f == id)) {
            (Some(a), Some(b)) => (b as f32 - a as f32) * if self.bar.rtl { -step } else { step },
            _ => 0.0,
        };
        self.stop_favourite_glide();
        self.bar.fav_shift.clear();
        self.bar.fav_shift.insert(id.clone(), dx - moved);
        self.bar.fav_drop = Some(id.clone());
        self.glide_favourites(std::iter::once((id, 0.0)).collect());
        true
    }

    fn bar_clock(&self) -> Node<Msg> {
        let (time, date) = self.clock.clone();
        clock_node(time, date)
    }

    pub(in crate::ring) fn window_row(&self, probe: Probe) -> Node<Msg> {
        let Some(ws) = self.windows.clone() else { return space().width(Length::Fill) };
        let all = self.ctx.apps();
        let (wins, groups) = self.middle(&ws);
        let (gap, least) = (style::bar_gap(), middle_least(self.bar.titles));
        let placed = rule::windows_placed(groups.len(), self.bar.middle.get(), least, gap);
        let wide = if self.bar.titles { rule::window_button_width(self.bar.middle.get(), placed, placed < groups.len(), least, gap) } else { least };
        let mut buttons: Vec<Node<Msg>> = groups.iter().take(placed).map(|group| {
            let first = &wins[group[0]];
            let app = self.ctx.app_for_window(&all, &first.app_id);
            let icons = apps::window_icons(app, &first.app_id);
            match rule::middle_press(group.len()) {
                rule::MiddlePress::Raise => window_button(first.clone(), icons, self.bar.titles, self.bar.rtl, ws.clone(), probe.clone(), Some(wide)),
                rule::MiddlePress::Pictures => {
                    let menu = app.and_then(|a| self.all().iter().position(|p| p.id == a.id)).map_or_else(|| Over::Window(first.handle.clone()), Over::App);
                    let name = app.map_or_else(|| first.app_id.clone(), |a| a.name.clone());
                    app_button(&name, group.iter().map(|&k| wins[k].clone()).collect(), icons, self.bar.rtl, probe.clone(), (wide, menu))
                }
            }
        }).map(|b| middle_slot(b, self.bar.titles, least)).collect();
        if placed < groups.len() {
            let more = button("view-more-horizontal-symbolic", t!("ring-bar-more-windows", count = rule::past_the_room(&groups, placed).len())).size(core())
                .on_press(msg(move |f| {
                    let at = f.pressed_at;
                    f.ctx.tell(Do::Over(Over::Windows(placed), at[0], at[2]))
                }));
            buttons.push(row(vec![more]).centred().width(Length::Fixed(least)).height(Length::Fill));
        }
        let buttons = rule::in_reading_order(buttons, self.bar.rtl);
        let row = row(buttons).gap(gap).width(Length::Fill).height(Length::Fill);
        layers(vec![self.measure_middle(groups.len(), least, gap), row]).width(Length::Fill).height(Length::Fill)
    }

    fn middle(&self, ws: &Windows) -> (Vec<Window>, Vec<Vec<usize>>) {
        let wins = self.own_windows(ws);
        let all = self.ctx.apps();
        let apps: Vec<String> = wins.iter().map(|w| self.ctx.app_for_window(&all, &w.app_id).map_or_else(|| w.app_id.clone(), |a| a.id.clone())).collect();
        let buttons = rule::middle_buttons(&apps, self.bar.titles);
        (wins, buttons)
    }

    fn own_windows(&self, ws: &Windows) -> Vec<Window> {
        let (mine, bars) = (self.bar.screen.as_deref(), &self.bar.bars);
        let (all, shown) = (self.ctx.apps(), self.kept_shown());
        let kept: Vec<&Program> = shown.iter().collect();
        ws.windows().into_iter().filter(|w| rule::listed_on(&w.screens, mine, bars) && !rule::kept_carries(&all, &kept, &w.app_id)).collect()
    }

    fn kept_shown(&self) -> Vec<Program> {
        let all = self.all();
        self.start_now().0.iter().filter_map(|t| t.strip_prefix(FAV)).filter_map(|id| all.iter().find(|a| a.id == id).cloned()).collect()
    }

    fn measure_middle(&self, count: usize, least: f32, gap: f32) -> Node<Msg> {
        let (seen, room, ctx) = (self.bar.middle.clone(), self.bar.start_room.clone(), self.ctx.clone());
        let step = style::bar_button() + style::bar_gap();
        drawing((1.0, 1.0), "", move |pm, pen| {
            let now = pm.width() as f32 / pen.scale;
            let was = seen.replace(now);
            let (old, items) = room.get();
            let whole = now + items as f32 * step;
            room.set((whole, items));
            let refit = items_fit(old, step, least) != items_fit(whole, step, least);
            if refit || rule::windows_placed(count, was, least, gap) != rule::windows_placed(count, now, least, gap) {
                ctx.tell(Do::Redraw);
            }
        }).width(Length::Fill).height(Length::Fill)
    }

    fn windows_card(&self, from: usize) -> Node<Msg> {
        let Some(ws) = self.windows.clone() else { return space() };
        let all = self.ctx.apps();
        let wide = style::bar_card();
        let (wins, groups) = self.middle(&ws);
        let rows: Vec<Node<Msg>> = rule::past_the_room(&groups, from).into_iter().map(|k| wins[k].clone()).map(|w| {
            let icons = apps::window_icons(self.ctx.app_for_window(&all, &w.app_id), &w.app_id);
            window_button(w, icons, true, self.bar.rtl, ws.clone(), None, None).width(Length::Fixed(wide)).height(Length::Fixed(core()))
        }).collect();
        windows_list(rows)
    }

    pub(super) fn popup_view(&self) -> Node<Msg> {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let shade = if self.bar.menu { style::bar_shade() * self.bar.slide } else { 0.0 };
        let backing = drawing((1.0, 1.0), "", move |pm, _| pm.fill(tiny_skia::Color::from_rgba(0.0, 0.0, 0.0, shade).unwrap_or(tiny_skia::Color::TRANSPARENT)))
            .width(Length::Fill).height(Length::Fill)
            .on_pointer(|p| match p {
                Pointer::Up(..) => msg(|f| f.shade_click()),
                _ => Msg::idle(),
            });
        let mut all_layers = vec![backing];
        all_layers.extend(self.bar.leaving.clone().map(|l| leaving_node(l, (w, h), true)));
        let mut foot = size(S::Edge);
        if let Some((out, risen)) = self.out_now() {
            foot += risen;
            all_layers.push(out);
        }
        self.menus_over(&mut all_layers);
        all_layers.extend(self.floats_going((w, h)));
        all_layers.extend(self.tool_menu_card());
        all_layers.extend(self.bar_words(w, foot));
        layers(all_layers).width(Length::Fixed(w)).height(Length::Fixed(h))
    }

    fn out_now(&self) -> Option<(Node<Msg>, f32)> {
        if let Some(card) = self.popup_card() {
            return Some((card, 0.0));
        }
        if !(self.bar.menu || self.bar.falling) {
            return None;
        }
        let g = self.menu_geo();
        let height = if self.bar.height > 0.0 { self.bar.height.min(self.size.1 as f32) } else { g.height };
        let (tab, slide) = (self.apps_menu(&g, height), self.bar.slide);
        Some((placed(tab, move |_, (_, ah)| (g.inset - g.radius, ah - height * slide)).landmark(Landmark::Region).called(t!("ring-bar-menu")), height * slide))
    }

    fn hand_over(&mut self) {
        if !self.bar.popup || !self.slides() {
            return;
        }
        let Some((node, _)) = self.out_now() else { return };
        self.bar.leaving = Some(Leaving::of(node));
        self.bar.leave_fall = self.bar.leave_fall.wrapping_add(1);
        let (fall, ctx) = (self.bar.leave_fall, self.ctx.clone());
        let done = ctx.clone();
        let _ = motion::slide(&self.ctx.lp,
                              move |k| ctx.face(move |f| if f.bar.leave_fall == fall {
                                  if let Some(l) = f.bar.leaving.as_mut() {
                                      l.sunk = k;
                                  }
                              }),
                              move || done.face(move |f| if f.bar.leave_fall == fall { f.bar.leaving = None }));
    }

    fn popup_card(&self) -> Option<Node<Msg>> {
        if self.power {
            return Some(power_tab(self.can_hibernate, self.armed.as_deref(), self.bar.anchor, self.bar.slide, self.bar.rtl));
        }
        if self.bar.tray {
            return Some(self.hidden_tray_tab());
        }
        if self.bar.tools {
            return Some(self.tools_list());
        }
        if self.bar.favs {
            return Some(self.favourites_list());
        }
        if let Some(from) = self.bar.more {
            return Some(tab_rising(self.windows_card(from), None, self.bar.anchor, self.bar.slide));
        }
        if let Some(key) = &self.bar.pictures {
            return Some(tab_rising(self.pictures_card(key), None, self.bar.anchor, self.bar.slide));
        }
        if self.quick.is_open() {
            let page = column(vec![self.quick.view()]).padding(crate::toolkit::theme::sheet().card_padding).width(Length::Fixed(style::bar_card())).on_pointer(|_| Msg::idle());
            return Some(tab_rising(page, None, self.bar.anchor, self.bar.slide));
        }
        None
    }

    fn bar_words(&self, w: f32, foot: f32) -> Vec<Node<Msg>> {
        let mut lines = Vec::new();
        if let Some(said) = self.said {
            lines.push(Line::problem(said.words()));
        }
        if self.bar.keep_failed {
            lines.push(Line::problem(t!("ring-bar-tools-not-kept")));
        }
        if let Some(words) = self.words.clone().filter(|_| !self.bar.menu) {
            lines.push(Line::new(words));
        }
        words_over_bar(&lines, w, foot)
    }

    fn tool_spec(key: &str) -> Option<(&'static str, &'static str)> {
        match key {
            "keep-awake" => Some((crate::ring::tray::CUP_ICON, t!("ring-tray-keep-awake"))),
            "keyboard" => Some(("input-keyboard-symbolic", t!("ring-tray-keyboard"))),
            _ => tool_rows().iter().flatten().find(|(k, _, _)| *k == key).map(|(_, i, tip)| (*i, *tip)),
        }
    }

    fn tools_here(&self) -> Vec<&'static str> {
        TOOL_KEYS.iter().copied().filter(|k| *k != "keyboard" || self.tray.has_keyboard()).collect()
    }

    fn hidden_tools(&self) -> Vec<String> {
        rule::hidden_from(&crate::common::files::setting(rule::TOOLS_HIDDEN), &TOOL_KEYS)
    }

    fn hide_tool(&mut self, key: &str, hide: bool) {
        let mut hidden = self.hidden_tools();
        if hide {
            rule::hide(&mut hidden, key);
        } else {
            rule::show(&mut hidden, key);
        }
        self.bar.keep_failed = !save_hidden(&hidden, crate::common::files::set_setting);
        self.bar.tool_menu = None;
        self.bar.eye &= rule::eye_shown(&self.hidden_tools());
    }

    fn use_listed_tool(&mut self, key: &'static str) {
        match key {
            "keep-awake" => crate::session::idle::set_keep_awake(!crate::session::idle::keep_awake()),
            "keyboard" => crate::ring::tray::keyboard(),
            other => self.use_tool(other),
        }
        self.close();
    }

    fn tools_list(&self) -> Node<Msg> {
        let hidden = self.hidden_tools();
        let rows: Vec<Node<Msg>> = rule::tools_listed(&self.tools_listed_now(), &hidden, self.bar.eye).into_iter().enumerate().filter_map(|(i, (key, greyed))| {
            let (icon, name) = Face::tool_spec(key)?;
            let icon = if key == "keep-awake" { self.tray.cup_icon() } else { icon.to_string() };
            let on = key == "keep-awake" && crate::session::idle::keep_awake();
            let look = RowLook { lit: self.bar.list_hover == Some(i), on, greyed, ..RowLook::default() };
            let spoken = if greyed { format!("{name}, {}", t!("ring-bar-hidden-said")) } else { name.to_string() };
            let press = if greyed { Msg::idle() } else { msg(move |f| f.use_listed_tool(key)) };
            let token = format!("{TOOL}{key}");
            let shift = self.row_shift(&token);
            Some(list_row(i, ListIcon::Symbolic(icon), name.to_string(), look, press, move |at| msg(move |f| f.bar.tool_menu = Some((key, at))), Some((token, shift))).called(spoken))
        }).collect();
        let header = rule::eye_shown(&hidden).then(|| {
            let (icon, tip) = if self.bar.eye { (rule::HIDE_ICON, t!("ring-bar-eye-off")) } else { (rule::UNHIDE_ICON, t!("ring-bar-eye-on")) };
            button(icon, tip).size(style::bar_button()).on(self.bar.eye).on_press(msg(|f| {
                f.bar.eye = !f.bar.eye;
                f.bar.tool_menu = None;
            }))
        });
        let names: Vec<&str> = self.tools_here().iter().filter_map(|k| Face::tool_spec(k).map(|s| s.1)).collect();
        self.list_tab(header, rows, list_width(&names, 0), t!("ring-bar-tools"))
    }

    fn list_wanted(&self) -> f32 {
        let room = self.size.1 as f32 - size(S::Edge);
        if self.bar.favs {
            return list_height(self.favourites_listed().len(), false, room);
        }
        let hidden = self.hidden_tools();
        list_height(rule::tools_listed(&self.tools_listed_now(), &hidden, self.bar.eye).len(), rule::eye_shown(&hidden), room)
    }

    pub(in crate::ring) fn kept(&self) -> Vec<String> {
        self.bar_start_items().iter().filter_map(|t| t.strip_prefix(FAV).map(String::from)).collect()
    }

    pub(in crate::ring) fn keep_on_bar(&mut self, id: &str, keep: bool) {
        let seq = start_kept(&self.bar_start_items(), &format!("{FAV}{id}"), keep);
        self.save_start(&seq);
    }

    fn favourites_listed(&self) -> Vec<usize> {
        let all = self.all();
        let (shown, _) = self.start_now();
        self.favourites.iter().filter(|id| !shown.iter().any(|t| t.strip_prefix(FAV) == Some(id.as_str())))
            .filter_map(|id| all.iter().position(|a| a.id == *id)).collect()
    }

    fn list_tokens(&self) -> Vec<String> {
        if self.bar.favs {
            let all = self.all();
            return self.favourites_listed().into_iter().map(|i| format!("{FAV}{}", all[i].id)).collect();
        }
        let hidden = self.hidden_tools();
        rule::tools_listed(&self.tools_listed_now(), &hidden, self.bar.eye).into_iter().map(|(k, _)| format!("{TOOL}{k}")).collect()
    }

    fn drag_row(&mut self, y: f32) {
        let Some((token, from, dy, moving)) = self.bar.row_drag.as_mut() else { return };
        let drawn = self.bar.row_shift.get(token.as_str()).copied().unwrap_or(0.0);
        *dy = y + drawn - *from;
        let began = !*moving && dy.abs() >= style::bar_gap();
        *moving = *moving || began;
        if !*moving {
            return;
        }
        let (token, dy) = (token.clone(), *dy);
        if began {
            self.bar.row_shift.retain(|k, _| *k == token);
        }
        let step = size(S::ListRow);
        let rows = self.list_tokens();
        let at = rows.iter().position(|t| *t == token).unwrap_or(0) as i32;
        let to = (at + rule::favourite_steps(dy, step, false)).clamp(0, rows.len().saturating_sub(1) as i32);
        let targets: std::collections::HashMap<String, f32> = rows.iter().enumerate().filter(|(_, t)| **t != token).map(|(k, t)| {
            let k = k as i32;
            let by = if to > at && k > at && k <= to { -step } else if to < at && k >= to && k < at { step } else { 0.0 };
            (t.clone(), by)
        }).collect();
        self.bar.row_shift.insert(token, dy);
        self.glide_rows(targets);
    }

    fn glide_rows(&mut self, targets: std::collections::HashMap<String, f32>) {
        if !targets.iter().any(|(k, v)| (self.bar.row_shift.get(k).copied().unwrap_or(0.0) - v).abs() > 0.5) {
            return;
        }
        let from: Vec<(String, f32, f32)> = targets.iter().map(|(k, v)| (k.clone(), self.bar.row_shift.get(k).copied().unwrap_or(0.0), *v)).collect();
        let turn = self.stop_row_glide();
        let ctx = self.ctx.clone();
        self.bar.row_glide = Some(motion::slide(&self.ctx.lp, move |k| {
            let from = from.clone();
            ctx.face(move |f| if f.bar.row_turn == turn {
                for (t, a, b) in &from {
                    f.bar.row_shift.insert(t.clone(), a + (b - a) * k);
                }
            })
        }, || {}));
    }

    fn stop_row_glide(&mut self) -> u32 {
        if let Some(t) = self.bar.row_glide.take() {
            t.stop();
        }
        self.bar.row_turn = self.bar.row_turn.wrapping_add(1);
        self.bar.row_turn
    }

    fn row_shift(&self, token: &str) -> f32 {
        rule::drag_shift(token, &self.bar.row_shift, self.bar.row_drag.as_ref().is_some_and(|d| d.3), None)
    }

    fn end_row_drag(&mut self) -> bool {
        let Some((token, _, dy, moving)) = self.bar.row_drag.take() else { return false };
        if !moving {
            return false;
        }
        let steps = rule::favourite_steps(dy, size(S::ListRow), false);
        self.stop_row_glide();
        self.bar.row_shift.clear();
        self.move_list_row(&token, steps);
        true
    }

    fn move_list_row(&mut self, token: &str, by: i32) {
        let rows = self.list_tokens();
        let Some(to) = rule::moved_to(&rows, token, by) else { return };
        if let (Some(id), Some(target)) = (token.strip_prefix(FAV), to.strip_prefix(FAV)) {
            if crate::ring::store::move_favourite(&mut self.favourites, id, target) {
                crate::ring::store::save_favourites(&self.favourites);
                self.ctx.bar_faces_if(|f| {
                    f.read_favourites(true);
                    true
                });
            }
        } else if let (Some(key), Some(target)) = (token.strip_prefix(TOOL), to.strip_prefix(TOOL)) {
            let order: Vec<String> = tools_ordered(&self.tools_here(), &crate::common::files::setting(TOOLS_ORDER)).into_iter().map(String::from).collect();
            let (at, goal) = (order.iter().position(|k| k == key).unwrap_or(0) as i32, order.iter().position(|k| k == target).unwrap_or(0) as i32);
            if let Err(e) = crate::common::files::set_setting(TOOLS_ORDER, &start_moved(&order, key, goal - at).join(",")) {
                eprintln!("trindle-ring: could not keep the tools' order: {e}");
            }
        }
    }

    fn tools_listed_now(&self) -> Vec<&'static str> {
        let (shown, _) = self.start_now();
        let here = self.tools_here();
        tools_ordered(&here, &crate::common::files::setting(TOOLS_ORDER)).into_iter()
            .filter(|k| !shown.iter().any(|t| t.strip_prefix(TOOL) == Some(*k))).collect()
    }

    fn favourites_list(&self) -> Node<Msg> {
        let (all, kept) = (self.all(), self.kept());
        let listed = self.favourites_listed();
        let rows: Vec<Node<Msg>> = listed.iter().enumerate().map(|(row, &i)| {
            let app = &all[i];
            let look = RowLook { lit: self.bar.list_hover == Some(row), open: !self.windows_of(app).is_empty(), kept: kept.contains(&app.id), ..RowLook::default() };
            let spoken = if look.kept { format!("{}, {}", app.name, t!("ring-bar-kept-said")) } else { app.name.clone() };
            let token = format!("{FAV}{}", app.id);
            let shift = self.row_shift(&token);
            list_row(row, ListIcon::App(apps::window_icons(Some(app), &app.id)), app.name.clone(), look, msg(move |f| f.activate(i)), move |place| msg(move |f| f.open_menu(i, place)), Some((token, shift)))
                .called(spoken)
        }).collect();
        let names: Vec<&str> = listed.iter().map(|&i| all[i].name.as_str()).collect();
        self.list_tab(None, rows, list_width(&names, MARKS_MOST), t!("ring-bar-favourites"))
    }

    fn animate_list(&mut self) {
        if !self.bar.popup || !(self.bar.tools || self.bar.favs) || self.bar.falling {
            return;
        }
        let to = self.list_wanted();
        if self.bar.height_to <= 0.0 {
            (self.bar.height, self.bar.height_to) = (0.0, to);
        } else {
            self.glide_height(to);
        }
    }

    fn glide_height(&mut self, to: f32) {
        if (to - self.bar.height_to).abs() <= 0.5 {
            return;
        }
        let from = if self.bar.height > 0.0 { self.bar.height } else { self.bar.height_to };
        self.bar.height_to = to;
        self.bar.height_turn = self.bar.height_turn.wrapping_add(1);
        let (turn, ctx) = (self.bar.height_turn, self.ctx.clone());
        let _ = motion::slide(&self.ctx.lp, move |k| ctx.face(move |f| if f.bar.height_turn == turn { f.bar.height = rule::glided(from, to, k) }), || {});
    }

    fn list_tab(&self, header: Option<Node<Msg>>, rows: Vec<Node<Msg>>, body: f32, name: &str) -> Node<Msg> {
        let height = if self.bar.height > 0.0 { self.bar.height } else { self.list_wanted() };
        tab_rising(list_inner(header, rows, body), Some(height), self.bar.anchor, self.bar.slide).landmark(Landmark::Region).called(name)
    }

    fn tool_menu_card(&self) -> Option<Node<Msg>> {
        let (key, at) = self.bar.tool_menu?;
        let hidden = self.hidden_tools().iter().any(|h| h == key);
        let (icon, words) = if hidden { (rule::UNHIDE_ICON, t!("ring-bar-unhide")) } else { (rule::HIDE_ICON, t!("ring-bar-hide")) };
        let mut choices = Vec::new();
        if !hidden {
            let kept = self.bar_start_items().iter().any(|t| *t == format!("{TOOL}{key}"));
            choices.push(button(crate::common::icons::PIN_ICON, if kept { t!("ring-bar-take-off") } else { t!("ring-bar-keep") }).on(kept).size(style::bar_button())
                .on_press(msg(move |f| {
                    let seq = start_kept(&f.bar_start_items(), &format!("{TOOL}{key}"), !kept);
                    f.save_start(&seq);
                    f.bar.tool_menu = None;
                })));
        }
        choices.push(button(icon, words).size(style::bar_button()).on_press(msg(move |f| f.hide_tool(key, !hidden))));
        let card = card(crate::ring::menu_look::frame(vec![row(choices).gap(style::bar_button_gap()).width(Length::Shrink)])).snug().floats()
            .on_escape(msg(|f| f.bar.tool_menu = None));
        Some(if super::app::from_a_tile(at) { super::app::beside(card, at) } else { over_button(card, (at[0], at[2])) })
    }

    fn list_menu_row(&self) -> Option<[f32; 4]> {
        if !(self.bar.tools || self.bar.favs) {
            return None;
        }
        self.bar.tool_menu.map(|(_, at)| at).or(self.menu.as_ref().map(|(_, _, at)| *at).filter(|at| super::app::from_a_tile(*at)))
    }

    fn list_menu_leave(&self, at: (f32, f32)) {
        let Some(row) = self.list_menu_row() else { return };
        if rule::within(row, at) || rule::within(super::app::menu_place(), at) {
            return;
        }
        let turn = self.bar.leave_turn.get().wrapping_add(1);
        self.bar.leave_turn.set(turn);
        let ctx = self.ctx.clone();
        self.ctx.lp.after(Duration::from_millis(size(S::Leave) as u64), move || ctx.face_if(move |f| {
            let at = f.bar.pointer.get();
            let away = f.bar.leave_turn.get() == turn && f.list_menu_row().is_some_and(|row| !rule::within(row, at) && !rule::within(super::app::menu_place(), at));
            if away {
                f.bar.tool_menu = None;
                f.close_menu();
            }
            away
        }));
    }

    fn hidden_tray_tab(&self) -> Node<Msg> {
        let hidden = crate::ring::sni::tray().map(|t| t.split(false).1).unwrap_or_default();
        icons_tab(hidden.into_iter().map(|n| n.size(style::bar_button())).collect(), self.bar.anchor, self.bar.slide, self.bar.rtl)
    }

    fn battery_button(&self) -> Option<Node<Msg>> {
        let (icon, tip, text) = self.tray.battery()?;
        let b = self.opener(Opener::Battery, icon, tip, msg(|f| f.open_quick("power")), None, None);
        Some(match text {
            Some(text) => row(rule::in_reading_order(vec![b, label(text)], self.bar.rtl)).gap(style::bar_gap()).width(Length::Shrink).centred(),
            None => b,
        })
    }

    fn grid_items(&self) -> Vec<usize> {
        let all = self.all();
        if !self.typed.trim().is_empty() {
            return found(&all, &self.typed);
        }
        match self.bar.letter_over.or(self.bar.letter_kept) {
            Some(c) => (0..all.len()).filter(|&i| rule::first_letter(&all[i].name) == Some(c)).collect(),
            None => (0..all.len()).collect(),
        }
    }

    fn left_letters(&self) -> (String, bool) {
        rule::left_letters(&self.typed, self.words.as_deref())
    }

    fn menu_geo(&self) -> Geo {
        let (inset, radius) = (style::bar_tab_inset(), style::bar_tab_radius());
        let (w, room) = (self.size.0 as f32, self.size.1 as f32);
        let body = (w - 2.0 * inset).max(1.0);
        let pad = size(S::TilePad);
        let edge = apps_edge();
        let grid_w = grid_room(body, edge).max(style::bar_tile());
        let cols = rule::columns(grid_w, style::bar_tile(), style::bar_tile_gap());
        let narrowed = !self.typed.trim().is_empty() || self.bar.letter_kept.is_some();
        let count = if narrowed { self.grid_items().len() } else { self.all().len() };
        let (tile_h, rows) = (tile_height(), count.div_ceil(cols) as f32);
        let between = rule::row_gap(style::bar_space(), pad);
        let rows_h = rows * tile_h + (rows - 1.0).max(0.0) * between;
        let wanted = rule::menu_wanted(2.0 * edge, rows_h, !self.left_letters().0.is_empty(), self.left_floor(rule::letter_line_shown(self.all().len(), cols)), size(S::Typed));
        let height = rule::menu_height(wanted, room);
        Geo { inset, radius, body, cols, tile: style::bar_tile(), height }
    }

    fn left_floor(&self, line: bool) -> f32 {
        let status = self.tray.buttons_for_bar(core()).len();
        let key = [line as usize, self.bar.no_sound as usize, self.bar.no_backlight as usize, status];
        if let Some((_, h)) = self.bar.left_measured.borrow().as_ref().filter(|(k, _)| *k == key) {
            return *h;
        }
        let found = side_floor(&self.bar, self.tray.buttons_for_bar(core()), line.then(|| self.letter_line(&self.all())), size(S::SideHeight));
        *self.bar.left_measured.borrow_mut() = Some((key, found));
        found
    }

    pub(super) fn bar_typing(&self) -> Option<Typing> {
        if !self.bar.menu || self.bar.falling || self.quick.is_open() || self.power || self.menu.is_some() {
            return None;
        }
        let g = self.menu_geo();
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let height = if self.bar.height > 0.0 { self.bar.height.min(h) } else { g.height };
        let (side, typed) = (size(S::Side), size(S::Typed));
        let from_side = g.inset + size(S::MenuPad) + size(S::MenuGap);
        let x = if self.bar.rtl { w - from_side - side } else { from_side };
        let y = h - height + (height - typed) / 2.0;
        let area = (x.round() as i32, y.round() as i32, side.round() as i32, typed.round() as i32);
        Some(Typing { id: "bar-find".into(), text: self.typed.clone(), caret: self.typed.len(), anchor: self.typed.len(), area, secret: false, purpose: Default::default() })
    }

    fn menu_tile(&self, i: usize, app: &Program, tile: f32) -> Node<Msg> {
        let at = [0.0, 0.0, tile, tile_height()];
        let icons = if favourites::is_path(&app.id) { app.icon.clone().into_iter().chain([apps::generic_icon_for(&app.id, &app.name)]).collect() } else { app.icons() };
        let name = app.name.clone();
        let (best, lit) = (Some(i) == self.best_match && self.searching(), self.hover_app == Some(i));
        let node = tile_face(name, icons, rule::marked(&app.name, &self.typed), best || lit, tile)
        .pressable(msg(move |f| {
            f.pressed_at = at;
            f.activate(i)
        }))
        .on_hover()
        .on_keys(move |input| match input {
            Input::Key { sym: Keysym::Return | Keysym::space, .. } => Some(msg(move |f| f.activate(i))),
            _ => None,
        })
        .on_menu_request_at(move |place| msg(move |f| f.open_menu(i, place)))
        .on_pointer(move |p| match p {
            Pointer::Menu(..) => Msg::idle(),
            Pointer::Hover(..) => Msg::unless(move |f| f.pointer_on_app(i, at, p), move |f| f.hover_app == Some(i)),
            Pointer::Leave => Msg::unless(move |f| f.pointer_on_app(i, at, p), move |f| f.hover_app.is_none()),
            _ => msg(move |f| f.pointer_on_app(i, at, p)),
        });
        first_match(node, best, self.typed_turn)
    }

    fn apps_menu(&self, g: &Geo, height: f32) -> Node<Msg> {
        let all = self.all();
        let rows: Vec<Node<Msg>> = self.grid_items().chunks(g.cols)
            .map(|c| {
                let tiles = c.iter().filter_map(|&i| all.get(i).map(|a| self.menu_tile(i, a, g.tile))).collect();
                row(rule::in_reading_order(tiles, self.bar.rtl)).gap(style::bar_tile_gap()).width(Length::Shrink)
            }).collect();
        let line = rule::letter_line_shown(all.len(), g.cols).then(|| self.letter_line(&all));
        let left = left_column(&self.bar, || self.tray.buttons_for_bar(core()), line);
        folder_tab(menu_row(left, apps_list(rows, height), g.body, self.bar.rtl), g.radius, Some(height), Rc::new(Cell::new((true, true))))
    }

    fn start_hold(&mut self) {
        self.bar.hold_turn = self.bar.hold_turn.wrapping_add(1);
        self.bar.hold_fired = false;
        let (ctx, turn, own) = (self.ctx.clone(), self.bar.hold_turn, crate::ring::kept::own_press());
        self.ctx.lp.after(Duration::from_millis(style::bar_hold() as u64), move || ctx.face(move |f| {
            if f.bar.hold_turn == turn {
                f.talk_from_bar(own);
            }
        }));
    }

    fn talk_from_bar(&mut self, own: bool) {
        self.bar.hold_fired = true;
        if own {
            self.ctx.tell(Do::Command(vec!["--listen".into()]));
        }
    }

    fn letter_line(&self, all: &[Program]) -> Node<Msg> {
        let letters = rule::letter_line(all.iter().map(|a| a.name.as_str()));
        let (lit, kept) = (self.bar.letter_over.or(self.bar.letter_kept), self.bar.letter_kept);
        let (button_size, gap) = (style::bar_button(), style::bar_gap());
        let room = ((size(S::Side) - button_size - gap).max(1.0), button_size * 1.5);
        let all_button = button("view-app-grid-symbolic", t!("ring-all-apps")).size(button_size).on(kept.is_none() && lit.is_none())
            .on_press(msg(|f| {
                (f.bar.letter_over, f.bar.letter_kept) = (None, None);
                f.animate_menu();
            }));
        let (drawn, n) = (letters.clone(), letters.len());
        let line = drawing(room, t!("ring-bar-letters").to_string(), move |pm, pen| {
            let s = pen.scale;
            let (w, h) = (pm.width() as f32, pm.height() as f32);
            let (cols, rows) = (n.div_ceil(rule::LETTER_ROWS).max(1), rule::LETTER_ROWS);
            let (step, tall) = (w / cols as f32, (h - s) / rows as f32);
            fill_round(pm, Rect { x: 0.0, y: h / s - 1.0, w: w / s, h: 1.0 }, pen.theme.well, 0.0, s);
            for (k, (c, has)) in drawn.iter().enumerate() {
                let on = *has && lit == Some(*c);
                let mut st = Style::new(size(if on { S::ClockText } else { S::DateText }) * s);
                st.weight = if on { 700 } else { 400 };
                let l = pen.fonts.layout(&c.to_string(), &st, None);
                let (x, y) = (step * (k % cols) as f32 + (step - l.width) / 2.0, tall * (k / cols) as f32 + ((tall - l.height) / 2.0).max(0.0));
                let ink = if on { pen.theme.accent } else if *has { pen.theme.fg } else { pen.theme.muted };
                pen.fonts.draw(pm, &l, x, y, ink);
            }
        }).width(Length::Fixed(room.0)).height(Length::Fixed(room.1));
        let pick = move |x: f32, y: f32| rule::letter_at(x, y, room, n).and_then(|k| letters.get(k)).filter(|l| l.1).map(|l| l.0);
        let line = line.on_hover().on_pointer(move |p| match p {
            Pointer::Hover(x, y) | Pointer::Move(x, y) => {
                let c = pick(x, y);
                Msg::unless(move |f| if f.bar.letter_kept.is_none() { f.bar.letter_over = c }, move |f| f.bar.letter_over == c || f.bar.letter_kept.is_some())
            }
            Pointer::Down(x, y) => {
                let c = pick(x, y);
                Msg::unless(move |f| f.bar.letter_over = c, move |f| f.bar.letter_over == c)
            }
            Pointer::Up(x, y) => {
                let c = pick(x, y);
                msg(move |f| {
                    (f.bar.letter_over, f.bar.letter_kept) = (None, c.or(f.bar.letter_kept));
                    f.animate_menu();
                })
            }
            Pointer::Leave => Msg::unless(|f| f.bar.letter_over = None, |f| f.bar.letter_over.is_none()),
            _ => Msg::idle(),
        });
        row(rule::in_reading_order(vec![all_button, line], self.bar.rtl)).gap(gap).centred().width(Length::Fixed(size(S::Side)))
    }

    pub(in crate::ring) fn animate_menu(&mut self) {
        if !self.bar.popup || !self.bar.menu || self.bar.falling {
            return;
        }
        self.glide_height(self.menu_geo().height);
        let (shown, typed) = self.left_letters();
        let letters = !shown.is_empty();
        if letters {
            (self.bar.shown_letters, self.bar.shown_typed) = (shown, typed);
        }
        if letters != self.bar.letters {
            self.bar.letters = letters;
            self.fade_left(letters);
        }
    }

    fn fade_left(&mut self, letters: bool) {
        let turn = self.bar.fade_turn.wrapping_add(1);
        self.bar.fade_turn = turn;
        let (ctl, ltr) = (self.bar.ctl, self.bar.ltr);
        let (going, coming) = if letters { (ctl, ltr) } else { (ltr, ctl) };
        let ctx = self.ctx.clone();
        // The face going out is the controls when typing starts, the letters when it ends.
        let _ = motion::fade(&self.ctx.lp, move |k| ctx.face(move |f| if f.bar.fade_turn == turn {
            let (out, into) = rule::cross_over(k);
            let (gone, come) = (going * (1.0 - out), coming + (1.0 - coming) * into);
            if letters { (f.bar.ctl, f.bar.ltr) = (gone, come) } else { (f.bar.ltr, f.bar.ctl) = (gone, come) }
        }), || {});
    }

    pub(in crate::ring) fn read_levels(&mut self) {
        let ctx = self.ctx.clone();
        crate::common::run::capture(&["wpctl", "get-volume", "@DEFAULT_AUDIO_SINK@"], None, move |ok, out, _| {
            let level = out.split_whitespace().nth(1).and_then(|v| v.parse::<f64>().ok()).filter(|l| ok && l.is_finite());
            ctx.face(move |f| {
                f.bar.no_sound = level.is_none();
                if let Some(l) = level {
                    f.bar.volume = (l * 100.0).round().clamp(0.0, 100.0) as f32;
                }
            });
        });
        let light = crate::session::brightness::backlight().filter(|b| b.2 > 0);
        self.bar.no_backlight = light.is_none();
        if let Some((_, now, max)) = light {
            self.bar.brightness = (now as f64 * 100.0 / max as f64).round().clamp(0.0, 100.0) as f32;
        }
    }

    fn set_menu_volume(&mut self, v: f32) {
        self.bar.volume = v.round();
        crate::common::run::capture(&["wpctl", "set-volume", "-l", "1.0", "@DEFAULT_AUDIO_SINK@", &format!("{:.2}", v.round() / 100.0)], None, |_, _, _| {});
    }

    fn set_menu_brightness(&mut self, v: f32) {
        self.bar.brightness = v.round();
        self.bar.bright_gen = self.bar.bright_gen.wrapping_add(1);
        let (ctx, at, v) = (self.ctx.clone(), self.bar.bright_gen, v.round() as i32);
        self.ctx.lp.after(Duration::from_millis(300), move || ctx.face(move |f| {
            if f.bar.bright_gen == at {
                crate::common::run::spawn(&["trindle-brightness", &v.to_string()]);
            }
        }));
    }
}

const DIVIDER: f32 = 1.0;
const MENU_GAPS: f32 = 4.0;

fn grid_room(body: f32, edge: f32) -> f32 {
    let sheet = crate::toolkit::theme::sheet();
    let beside = 2.0 * size(S::MenuPad) + size(S::Side) + DIVIDER + MENU_GAPS * size(S::MenuGap);
    body - beside - 2.0 * edge - (sheet.scrollbar_hover + 2.0 * sheet.scrollbar_inset)
}

fn menu_row(left: Node<Msg>, apps: Node<Msg>, body: f32, rtl: bool) -> Node<Msg> {
    let (pad, gap) = (size(S::MenuPad), size(S::MenuGap));
    let divider = drawing((1.0, 1.0), "", |pm, pen| pm.fill(pen.theme.well.to_skia())).width(Length::Fixed(DIVIDER)).height(Length::Fill);
    let parts = vec![space().width(Length::Fixed(pad)), left, divider, apps, space().width(Length::Fixed(pad))];
    row(rule::in_reading_order(parts, rtl)).gap(gap).centred().width(Length::Fixed(body))
}

fn left_column(bar: &BarState, status: impl FnOnce() -> Vec<Node<Msg>>, line: Option<Node<Msg>>) -> Node<Msg> {
    let mut faces = Vec::new();
    if bar.ctl > 0.01 {
        faces.push(side_controls(bar, status(), line).opacity(bar.ctl));
    }
    if bar.ltr > 0.01 {
        faces.push(letters_face(bar).opacity(bar.ltr));
    }
    let centred = faces.into_iter().map(|f| placed(f, |(w, h), (aw, ah)| ((aw - w) / 2.0, (ah - h) / 2.0))).collect();
    layers(centred).width(Length::Fixed(size(S::Side))).height(Length::Fill)
}

pub(super) fn side_floor(bar: &BarState, status: Vec<Node<Msg>>, line: Option<Node<Msg>>, least: f32) -> f32 {
    let ui = crate::toolkit::ui::Ui::new(side_controls(bar, status, line), super::app::look());
    ui.natural_height(size(S::Side)).max(least)
}

fn side_controls(bar: &BarState, status: Vec<Node<Msg>>, line: Option<Node<Msg>>) -> Node<Msg> {
    let (volume, bright, gap, icon, rtl) = (bar.volume, bar.brightness, size(S::MenuGap), size(S::SliderIcon), bar.rtl);
    let slide = |icon_name: &'static str, tip: &str, value: f32, set: fn(&mut Face, f32)| {
        let parts = vec![crate::toolkit::widget::icon_image(icon_name, icon, crate::toolkit::widget::Tone::Plain),
                         slider(value, 0.0, 100.0, 1.0, tip, move |v| msg(move |f| set(f, v)))];
        row(rule::in_reading_order(parts, rtl)).gap(gap).centred().width(Length::Fill)
    };
    let mut parts = Vec::new();
    if !bar.no_sound {
        parts.push(slide("audio-volume-high-symbolic", t!("ring-quick-title-sound"), volume, Face::set_menu_volume));
    }
    if !bar.no_backlight {
        parts.push(slide("display-brightness-symbolic", t!("ring-quick-title-brightness"), bright, Face::set_menu_brightness));
    }
    let per_row = rule::columns(self::size(S::Side), core(), style::bar_gap());
    let mut status = status.into_iter().peekable();
    while status.peek().is_some() {
        let line: Vec<Node<Msg>> = status.by_ref().take(per_row).collect();
        parts.push(row(rule::in_reading_order(line, rtl)).gap(style::bar_gap()));
    }
    parts.extend(line);
    column(parts).gap(gap * 1.5).width(Length::Fixed(self::size(S::Side))).centred()
}

fn letters_face(bar: &BarState) -> Node<Msg> {
    let (text, typed) = (bar.shown_letters.clone(), bar.shown_typed);
    let said = if typed { t!("ring-finding", typed = &text).to_string() } else { text.clone() };
    let (side, big_text, caret_w) = (size(S::Side), size(S::TypedText), size(S::Caret));
    let (button_size, gap) = (style::bar_button(), style::bar_gap());
    let all = typed.then(|| button("view-app-grid-symbolic", t!("ring-all-apps")).size(button_size).on_press(msg(|f| {
        (f.bar.letter_over, f.bar.letter_kept) = (None, None);
        f.set_typed(String::new());
    })));
    let side = if all.is_some() { (side - button_size - gap).max(1.0) } else { side };
    let letters = drawing((side, size(S::Typed)), said, move |pm, pen| {
        let s = pen.scale;
        let mut big = Style::new((if typed { big_text } else { big_text / 2.0 }) * s);
        big.weight = if typed { 300 } else { 400 };
        let (caret, after) = if typed { ((caret_w * s).round().max(1.0), caret_w * 1.5 * s) } else { (0.0, 0.0) };
        let room = pm.width() as f32 - caret - after;
        let l = pen.fonts.layout(&text, &big, (!typed).then_some(room));
        let x = if l.width <= room { (room - l.width) / 2.0 } else { room - l.width };
        let y = (pm.height() as f32 - l.height) / 2.0;
        pen.fonts.draw(pm, &l, x, y, pen.theme.fg);
        if typed {
            let r = Rect { x: (x + l.width + after) / s, y: y / s, w: caret / s, h: l.height / s };
            fill_round(pm, r, pen.theme.accent, 0.0, s);
        }
    }).width(Length::Fixed(side)).height(Length::Fill);
    match all {
        Some(all) => row(rule::in_reading_order(vec![all, letters], bar.rtl)).gap(gap).centred().width(Length::Fixed(size(S::Side))),
        None => letters,
    }
}

type Feet = Rc<Cell<(bool, bool)>>;

fn folder_tab(inner: Node<Msg>, r: f32, height: Option<f32>, feet: Feet) -> Node<Msg> {
    let back = drawing((1.0, 1.0), "", move |pm, pen| paint_tab(pm, pen, feet.get(), r)).width(Length::Fill).height(Length::Fill)
        .on_pointer(|_| Msg::idle());
    let side = || space().width(Length::Fixed(r)).height(Length::Fixed(0.0));
    let inner = match height {
        Some(h) => inner.height(Length::Fixed(h)),
        None => inner,
    };
    layers(vec![back, row(vec![side(), inner, side()]).gap(0.0).width(Length::Shrink)]).width(Length::Shrink)
}

pub(crate) fn tab_place(x: f32, w: f32, body: f32, r: f32, across: f32) -> (f32, bool, bool) {
    let at = (x + (w - body) / 2.0).clamp(0.0, (across - body).max(0.0));
    (at - r, at >= r, at + body + r <= across)
}

pub(crate) fn popup_tab_radius() -> f32 {
    style::bar_tab_radius()
}

pub(super) fn tab_rising(inner: Node<Msg>, height: Option<f32>, (x, w): (f32, f32), slide: f32) -> Node<Msg> {
    let r = popup_tab_radius();
    let feet: Feet = Rc::new(Cell::new((true, true)));
    let tab = folder_tab(inner, r, height, feet.clone());
    placed(tab, move |(cw, ch), (aw, ah)| {
        let (left, l, rt) = tab_place(x, w, cw - 2.0 * r, r, aw);
        feet.set((l, rt));
        (left, ah - ch * slide)
    })
}

fn tile_face(name: String, icons: Vec<String>, marks: Vec<(usize, usize)>, lit: bool, tile: f32) -> Node<Msg> {
    let (h, pad, mark) = (tile_height(), size(S::TilePad), size(S::Mark));
    let cut = Rc::new(Cell::new(false));
    let was_cut = cut.clone();
    drawing((tile, h), name.clone(), move |pm, pen| {
        let s = pen.scale;
        was_cut.set(name_is_cut(pen, &name, pm.width() as f32));
        if lit {
            let r = Rect { x: 0.0, y: 0.0, w: pm.width() as f32 / s, h: pm.height() as f32 / s };
            fill_round(pm, r, pen.theme.raised_more, corner(pen, r), s);
        }
        let size = style::bar_icon();
        paint_icon(pm, pen, &icons, (pm.width() as f32 / s - size) / 2.0, pad, size);
        paint_marked_name(pm, pen, &name, &marks, (pad + size + NAME_GAP) * s, mark);
    })
    .named(true)
    .tip_if_cut(cut)
    .width(Length::Fixed(tile)).height(Length::Fixed(h))
}

fn paint_marked_name(pm: &mut tiny_skia::PixmapMut, pen: &crate::toolkit::widget::Pen, name: &str, marks: &[(usize, usize)], y: f32, mark: f32) {
    let s = pen.scale;
    let style = Style::new(LABEL_SIZE * s);
    let room = (pm.width() as f32 - 2.0 * NAME_EDGE * s).max(0.0);
    let dots = pen.fonts.layout("\u{2026}", &style, None);
    let l = pen.fonts.layout(name, &style, None).cut(room, &dots);
    let x = ((pm.width() as f32 - l.width) / 2.0).max(NAME_EDGE * s);
    pen.fonts.draw(pm, &l, x, y, pen.theme.fg);
    let at = |letters: usize| pen.fonts.layout(&name.chars().take(letters).collect::<String>(), &style, None).width;
    for &(a, b) in marks {
        let (from, to) = (x + at(a), (x + at(b)).min(x + l.width));
        if to > from {
            let r = Rect { x: from / s, y: (y + l.height) / s, w: (to - from) / s, h: mark };
            fill_round(pm, r, pen.theme.accent, 0.0, s);
        }
    }
}

fn with_press_and_menu<M: Clone + 'static>(node: Node<M>, press: M, menu: impl Fn([f32; 4]) -> M + 'static, other: impl Fn(Pointer) -> M + 'static) -> Node<M> {
    let (keyed, up) = (press.clone(), press.clone());
    node.pressable(press)
        .on_hover()
        .on_keys(move |input| match input {
            Input::Key { sym: Keysym::Return | Keysym::KP_Enter | Keysym::space, .. } => Some(keyed.clone()),
            _ => None,
        })
        .on_menu_request_at(menu)
        .on_pointer(move |p| match p {
            Pointer::Up(..) => up.clone(),
            other_one => other(other_one),
        })
}

const MARKS_MOST: usize = 2;

fn row_beside_name(marks: usize) -> f32 {
    let gap = style::bar_gap();
    3.0 * gap + size(S::AppIcon) + marks as f32 * (size(S::ListMark) + gap)
}

fn list_width(names: &[&str], marks: usize) -> f32 {
    let widest = names.iter().map(|n| crate::common::widest::words(n)).fold(0.0, f32::max);
    (2.0 * style::bar_strip_pad() + row_beside_name(marks) + widest + 1.0).ceil().min(size(S::ListWidth))
}

fn list_height(rows: usize, eye: bool, room: f32) -> f32 {
    let head = eye.then(|| style::bar_button() + style::bar_gap());
    rule::list_height(rows.min(size(S::ListRowsMost).round() as usize), size(S::ListRow), head, style::bar_strip_pad(), room)
}

pub(super) fn room_round(edge: f32) -> (f32, f32) {
    let ring = crate::ring::circles::edge_room();
    ((edge - ring).max(0.0), ring)
}

fn apps_edge() -> f32 {
    rule::edge_room(style::bar_space(), size(S::TilePad)).max(crate::ring::circles::edge_room())
}

fn apps_list(rows: Vec<Node<Msg>>, height: f32) -> Node<Msg> {
    let (outside, inside) = room_round(apps_edge());
    let grid = column(rows).gap(rule::row_gap(style::bar_space(), size(S::TilePad))).padding(inside).centred().width(Length::Fill);
    column(vec![scroll("bar:apps", grid).height(Length::Fixed((height - 2.0 * outside).max(0.0))).width(Length::Fill)]).padding(outside).width(Length::Fill)
}

fn windows_list(rows: Vec<Node<Msg>>) -> Node<Msg> {
    let (outside, inside) = room_round(style::bar_strip_pad());
    column(vec![scroll("bar:windows", column(rows).gap(style::bar_gap()).padding(inside)).width(Length::Shrink)]).padding(outside).width(Length::Shrink)
        .on_pointer(|_| Msg::idle())
}

fn list_inner(header: Option<Node<Msg>>, rows: Vec<Node<Msg>>, body: f32) -> Node<Msg> {
    let most = size(S::ListRowsMost).round() as usize;
    let (list, outside, inside) = if rows.len() <= most {
        (column(rows.into_iter().map(|r| r.height(Length::Fill)).collect()).gap(0.0).width(Length::Fill).height(Length::Fill), style::bar_strip_pad(), 0.0)
    } else {
        let (outside, inside) = room_round(style::bar_strip_pad());
        (scroll("bar:list", column(rows).gap(0.0).padding(inside).width(Length::Fill)).width(Length::Fill).height(Length::Fill), outside, inside)
    };
    let head = header.map(|h| row(vec![space().width(Length::Fill), h]).padding(inside).width(Length::Fill));
    column(head.into_iter().chain([list]).collect()).gap(style::bar_gap()).padding(outside).width(Length::Fixed(body))
        .on_hover().on_pointer(|_| Msg::idle())
}

pub(super) fn leaving_node(l: Leaving, (w, h): (f32, f32), sinks: bool) -> Node<Msg> {
    drawing((w, h), "", move |pm, pen| {
        let mut shot = l.shot.borrow_mut();
        if shot.is_none() {
            let Some(node) = l.node.borrow_mut().take() else { return };
            let Some(mut pix) = tiny_skia::Pixmap::new(pm.width(), pm.height()) else { return };
            let node = layers(vec![node]).width(Length::Fixed(w)).height(Length::Fixed(h));
            crate::toolkit::ui::Ui::new(node, pen.theme.clone()).paint(&mut pix.as_mut(), pen.scale);
            let top = rule::drawn_top(pix.pixels().iter().map(|p| p.alpha()), pix.width() as usize).unwrap_or(pix.height() as usize) as u32;
            *shot = Some((pix, top));
        }
        let Some((pix, top)) = shot.as_ref() else { return };
        let down = if sinks { rule::sunk_by(pix.height().saturating_sub(*top) as f32, l.sunk).round() as i32 } else { 0 };
        let paint = tiny_skia::PixmapPaint { opacity: 1.0 - l.sunk, ..tiny_skia::PixmapPaint::default() };
        pm.draw_pixmap(0, down, pix.as_ref(), &paint, tiny_skia::Transform::identity(), None);
    }).width(Length::Fill).height(Length::Fill).passes()
}

pub enum ListIcon {
    Symbolic(String),
    App(Vec<String>),
}

#[derive(Clone, Copy, Default)]
pub struct RowLook {
    pub lit: bool,
    pub on: bool,
    pub greyed: bool,
    pub open: bool,
    pub kept: bool,
}

fn list_row(i: usize, icon: ListIcon, name: String, look: RowLook, press: Msg, menu: impl Fn([f32; 4]) -> Msg + 'static, drag: Option<(String, f32)>) -> Node<Msg> {
    let (tall, app, gap, mark) = (size(S::ListRow), size(S::AppIcon), style::bar_gap(), size(S::ListMark));
    let dot = crate::toolkit::theme::sheet().ring_windows_dot;
    let node = drawing((1.0, tall), name.clone(), move |pm, pen| {
        let (s, t) = (pen.scale, pen.theme);
        let r = Rect { x: 0.0, y: 0.0, w: pm.width() as f32 / s, h: pm.height() as f32 / s };
        if look.lit || look.on {
            let fill = if look.on { crate::toolkit::theme::mix(t.raised, t.accent, style::bar_front_tint()) } else { t.raised_more };
            fill_round(pm, r, fill, corner(pen, r), s);
        }
        let ink = if look.greyed { t.muted } else { t.fg };
        let y = (r.h - app) / 2.0;
        match &icon {
            ListIcon::Symbolic(name) => {
                let i = crate::toolkit::theme::icon();
                let (x, y) = (gap + (app - i) / 2.0, (r.h - i) / 2.0);
                draw_symbolic(pm, pen, name, ((x * s).round() as i32, (y * s).round() as i32), (i * s).round() as u32, ink);
            }
            ListIcon::App(icons) => paint_icon(pm, pen, icons, gap, y, app),
        }
        let k = crate::toolkit::theme::sheet();
        let style = Style { weight: k.text.1, ..Style::new(k.text.0 * s) };
        let room = ((r.w - row_beside_name(look.open as usize + look.kept as usize)) * s).max(0.0);
        let dots = pen.fonts.layout("\u{2026}", &style, None);
        let l = pen.fonts.layout(&name, &style, None).cut(room, &dots);
        pen.fonts.draw(pm, &l, (2.0 * gap + app) * s, (pm.height() as f32 - l.height) / 2.0, ink);
        let mut x = r.w - gap - mark;
        if look.kept {
            pen.icons.draw(pm, crate::common::icons::PIN_ICON, (x * s).round() as i32, ((r.h - mark) / 2.0 * s).round() as i32, (mark * s).round() as u32, 1, t.muted);
            x -= mark + gap;
        }
        if look.open {
            fill_round(pm, Rect { x: x + (mark - dot) / 2.0, y: (r.h - dot) / 2.0, w: dot, h: dot }, t.muted, dot / 2.0, s);
        }
    });
    let Some((token, shift)) = drag else {
        return with_press_and_menu(node, press, menu, move |p| row_hover(i, p)).width(Length::Fill).height(Length::Fixed(tall));
    };
    let used = press.clone();
    let press = msg(move |f| if !f.end_row_drag() { (used.0)(f) });
    let (down, keyed) = (token.clone(), token);
    let node = with_press_and_menu(node, press.clone(), menu, move |p| match p {
        Pointer::Down(_, y) => {
            let t = down.clone();
            msg(move |f| f.bar.row_drag = Some((t.clone(), y, 0.0, false)))
        }
        Pointer::Move(_, y) => msg(move |f| f.drag_row(y)),
        other => row_hover(i, other),
    }).on_keys(move |input| match input {
        Input::Key { sym: Keysym::Return | Keysym::KP_Enter | Keysym::space, .. } => Some(press.clone()),
        Input::Key { sym, mods, .. } if mods.ctrl && matches!(*sym, Keysym::Up | Keysym::Down) => {
            let (t, by) = (keyed.clone(), if *sym == Keysym::Up { -1 } else { 1 });
            Some(msg(move |f| f.move_list_row(&t, by)))
        }
        _ => None,
    });
    layers(vec![placed(node.width(Length::Fill).height(Length::Fixed(tall)), move |_, _| (0.0, shift))]).width(Length::Fill).height(Length::Fixed(tall))
}

fn row_hover(i: usize, p: Pointer) -> Msg {
    match p {
        Pointer::Hover(..) => Msg::unless(move |f| f.bar.list_hover = Some(i), move |f| f.bar.list_hover == Some(i)),
        Pointer::Leave => Msg::unless(move |f| if f.bar.list_hover == Some(i) { f.bar.list_hover = None }, move |f| f.bar.list_hover != Some(i)),
        _ => Msg::idle(),
    }
}

fn start_key(input: &Input, token: String) -> Option<Msg> {
    let Input::Key { sym, mods, .. } = input else { return None };
    let by = match *sym {
        Keysym::Left if mods.ctrl => -1,
        Keysym::Right if mods.ctrl => 1,
        _ => return None,
    };
    Some(msg(move |f| f.move_start(&token, by)))
}

fn with_start_keys(node: Node<Msg>, press: Msg, token: String) -> Node<Msg> {
    node.on_keys(move |input| match input {
        Input::Key { sym: Keysym::Return | Keysym::KP_Enter | Keysym::space, .. } => Some(press.clone()),
        _ => start_key(input, token.clone()),
    })
}

fn divider() -> Node<Msg> {
    drawing((1.0, 1.0), "", |pm, pen| pm.fill(pen.theme.well.to_skia())).width(Length::Fixed(1.0))
        .height(Length::Fixed(style::bar_button() - 2.0 * style::bar_strip_pad()))
}

fn icons_tab(icons: Vec<Node<Msg>>, anchor: (f32, f32), slide: f32, rtl: bool) -> Node<Msg> {
    let (size, pad, gap) = (style::bar_button(), style::bar_strip_pad(), style::bar_button_gap());
    let inner = row(rule::in_reading_order(icons, rtl)).gap(gap).padding(pad).width(Length::Shrink).on_pointer(|_| Msg::idle());
    tab_rising(inner, Some(size + 2.0 * pad), anchor, slide)
}

fn power_tab(hibernate: bool, armed: Option<&str>, anchor: (f32, f32), slide: f32, rtl: bool) -> Node<Msg> {
    let (away, leaving) = super::power::power_list(hibernate);
    icons_tab(away.into_iter().chain(leaving).map(|c| super::power::power_button(c, armed, style::bar_button())).collect(), anchor, slide, rtl)
}

pub(super) fn over_button(node: Node<Msg>, (x, w): (f32, f32)) -> Node<Msg> {
    let edge = size(S::Edge);
    placed(node, move |(cw, ch), (aw, ah)| (rule::over_x(x, w, cw, aw, edge), ah - ch - edge))
}

fn save_hidden(hidden: &[String], write: impl FnOnce(&str, &str) -> std::io::Result<()>) -> bool {
    let kept = write(rule::TOOLS_HIDDEN, &rule::hidden_text(hidden));
    if let Err(e) = &kept {
        eprintln!("trindle-ring: could not keep the hidden tools: {e}");
    }
    kept.is_ok()
}

fn icon_strip(items: Vec<Node<Msg>>, rtl: bool) -> Node<Msg> {
    row(rule::in_reading_order(items, rtl)).gap(style::bar_button_gap()).centred().width(Length::Shrink)
        .height(Length::Fixed(style::bar_button() + 2.0 * style::bar_strip_pad()))
}

fn status_count(key: &str, notes: usize) -> usize {
    if key == "notes" { notes } else { 0 }
}

fn paint_badge(pm: &mut tiny_skia::PixmapMut, pen: &crate::toolkit::widget::Pen, words: &str) {
    let (side, text, s) = (size(S::Badge), size(S::BadgeText), pen.scale);
    let at = pm.width() as f32 - side * s;
    let r = Rect { x: at / s, y: 0.0, w: side, h: side };
    fill_round(pm, r, pen.theme.accent, side / 2.0, s);
    let l = pen.fonts.layout(words, &Style::new(text * s), None);
    pen.fonts.draw(pm, &l, at + (side * s - l.width) / 2.0, (side * s - l.height) / 2.0, pen.theme.on_accent);
}

fn paint_icon_button(pm: &mut tiny_skia::PixmapMut, pen: &crate::toolkit::widget::Pen, icon: &str, lit: bool) {
    use crate::toolkit::theme::{corner_px, icon as icon_share, icon_button, Part};
    let (s, t) = (pen.scale, pen.theme);
    let r = Rect { x: 0.0, y: 0.0, w: pm.width() as f32 / s, h: pm.height() as f32 / s };
    let across = r.w.min(r.h);
    fill_round(pm, r, if lit { t.hover } else { t.well }, corner_px(Part::IconButton, across * s, s) / s, s);
    let i = ((across * icon_share() / icon_button()).round() * s).round();
    let (x, y) = (((r.w * s - i) / 2.0) as i32, ((r.h * s - i) / 2.0) as i32);
    draw_symbolic(pm, pen, icon, (x, y), i as u32, if lit { t.fg } else { t.muted });
}

fn draw_symbolic(pm: &mut tiny_skia::PixmapMut, pen: &crate::toolkit::widget::Pen, name: &str, (x, y): (i32, i32), size: u32, ink: crate::toolkit::colour::Colour) {
    if pen.icons.draw(pm, name, x, y, size, 1, ink).is_none() {
        pen.icons.draw(pm, MISSING_ICON, x, y, size, 1, ink);
    }
}

fn over_here(over: Over) -> Msg {
    msg(move |f| {
        let at = f.pressed_at;
        f.ctx.tell(Do::Over(over.clone(), at[0], at[2]))
    })
}

fn corner(pen: &crate::toolkit::widget::Pen, r: Rect) -> f32 {
    crate::toolkit::theme::corner_px(crate::toolkit::theme::Part::Box, r.w.min(r.h) * pen.scale, pen.scale) / pen.scale
}

fn bar_region(items: Vec<Node<Msg>>, gap: f32) -> Node<Msg> {
    let backing = drawing((1.0, 1.0), "", |pm, pen| pm.fill(pen.theme.panel.to_skia())).width(Length::Fill).height(Length::Fill);
    let mut items = items;
    items.insert(0, space().width(Length::Fixed(gap)));
    items.push(space().width(Length::Fixed(gap)));
    let bar = row(items).gap(gap).centred().width(Length::Fill).height(Length::Fill);
    layers(vec![backing, bar]).width(Length::Fill).height(Length::Fill).landmark(Landmark::Region).called(t!("ring-bar"))
}

fn clock_node(time: String, date: String) -> Node<Msg> {
    let said = t!("ring-bar-clock", time = &time, date = &date).to_string();
    let (big_text, small_text) = (size(S::ClockText), size(S::DateText));
    let node = drawing((size(S::ClockWidth), strip_height() as f32), said.clone(), move |pm, pen| {
        let s = pen.scale;
        let mut big = Style::new(big_text * s);
        big.weight = 600;
        let (a, b) = (pen.fonts.layout(&time, &big, None), pen.fonts.layout(&date, &Style::new(small_text * s), None));
        let top = ((pm.height() as f32 - a.height - b.height) / 2.0).max(0.0);
        pen.fonts.draw(pm, &a, (pm.width() as f32 - a.width) / 2.0, top, pen.theme.fg);
        pen.fonts.draw(pm, &b, (pm.width() as f32 - b.width) / 2.0, top + a.height, pen.theme.muted);
    }).called(said);
    let open = msg(|f| f.settings(Some("datetime")));
    with_press_and_menu(node, open.clone(), move |_| open.clone(), |_| Msg::idle())
}

#[derive(Clone, Copy, Default)]
pub struct WindowState {
    pub front: bool,
    pub minimised: bool,
    pub attention: bool,
    pub several: bool,
}

fn start_slot(token: &str, node: Node<Msg>, shift: f32) -> Node<Msg> {
    let across = style::bar_button();
    layers(vec![placed(node, move |_, _| (shift, 0.0))]).key(format!("start:{token}")).width(Length::Fixed(across)).height(Length::Fixed(across))
}

#[derive(Clone, Copy, Default)]
pub struct KeptLook {
    pub lit: bool,
    pub dragged: bool,
    pub open: bool,
    pub state: WindowState,
}

fn kept_face(name: String, icons: Vec<String>, size: f32, look: KeptLook) -> Node<Msg> {
    let (icon, front_tint) = (self::size(S::AppIcon).min(size), style::bar_front_tint());
    let dot = crate::toolkit::theme::sheet().ring_windows_dot;
    drawing((size, size), name, move |pm, pen| {
        let s = pen.scale;
        let r = Rect { x: 0.0, y: 0.0, w: pm.width() as f32 / s, h: pm.height() as f32 / s };
        let t = pen.theme;
        let fill = if look.dragged {
            Some(crate::toolkit::theme::mix(t.raised, t.accent, front_tint))
        } else if look.lit {
            Some(t.raised)
        } else if look.state.front {
            Some(crate::toolkit::theme::mix(t.raised_more, t.accent, front_tint))
        } else {
            None
        };
        if let Some(fill) = fill {
            fill_round(pm, r, fill, corner(pen, r), s);
        }
        paint_icon(pm, pen, &icons, (r.w - icon) / 2.0, (r.h - icon) / 2.0, icon);
        if look.open {
            let ink = if look.state.attention { t.accent } else { t.muted };
            fill_round(pm, Rect { x: r.w - dot, y: 0.0, w: dot, h: dot }, ink, dot / 2.0, s);
        }
    })
}

fn window_face(title: &str, icons: Vec<String>, state: WindowState, titles: bool, rtl: bool, probe: Probe) -> Node<Msg> {
    let title = shown_title(title);
    let (shown, tip) = (title.clone(), title.clone());
    let cut = Rc::new(Cell::new(false));
    let was_cut = cut.clone();
    let (edge, gap, letters) = (size(S::Edge), style::bar_gap(), style::bar_letters());
    let (window_icon, front_tint) = (size(S::WindowIcon).min(core()), style::bar_front_tint());
    let dot = crate::toolkit::theme::sheet().ring_windows_dot;
    drawing((40.0, core()), tip, move |pm, pen| {
        let s = pen.scale;
        let share = pm.width() as f32 / s;
        let icon = window_icon;
        if state.front {
            let h = (icon + edge).min(pm.height() as f32 / s);
            let r = Rect { x: 0.0, y: (pm.height() as f32 / s - h) / 2.0, w: share, h };
            fill_round(pm, r, crate::toolkit::theme::mix(pen.theme.raised_more, pen.theme.accent, front_tint), corner(pen, r), s);
        }
        let mut text = Style::new(LABEL_SIZE * s);
        text.italic = state.minimised;
        let five = pen.fonts.layout(&"n".repeat(letters), &text, None).width / s;
        let room = rule::title_room(share, icon, gap, edge);
        let titled = titles && rule::titles_fit(room, five);
        let y = (pm.height() as f32 / s - icon) / 2.0;
        let icon_x = if titled {
            let dots = pen.fonts.layout("\u{2026}", &text, None);
            let l = pen.fonts.layout(&shown, &text, None).cut(room * s, &dots);
            let (icon_x, text_x) = rule::title_places(share, icon, gap, l.width / s, rtl);
            let ink = if state.minimised { pen.theme.muted } else { pen.theme.fg };
            pen.fonts.draw(pm, &l, text_x * s, (pm.height() as f32 - l.height) / 2.0, ink);
            was_cut.set(name_is_cut(pen, &shown, room * s + 2.0 * NAME_EDGE * s));
            icon_x
        } else {
            was_cut.set(true);
            (share - icon) / 2.0
        };
        paint_icon(pm, pen, &icons, icon_x, y, icon);
        if state.attention || state.several {
            let at_x = if rtl { icon_x - dot / 2.0 } else { icon_x + icon - dot / 2.0 };
            let ink = if state.attention { pen.theme.accent } else { pen.theme.muted };
            fill_round(pm, Rect { x: at_x.max(0.0), y: (y - dot / 2.0).max(0.0), w: dot, h: dot }, ink, dot / 2.0, s);
        }
        if let Some(p) = &probe {
            p.borrow_mut().push((share, titled, was_cut.get()));
        }
    })
    .called(rule::window_spoken(&title, state.front, state.minimised, state.attention))
    .tip_if_cut(cut)
    .width(Length::Fill)
    .height(Length::Fill)
}

fn middle_least(titles: bool) -> f32 {
    if titles { size(S::WindowLeast).max(core()) } else { style::bar_button() }
}

fn middle_slot<M: Clone + 'static>(button: Node<M>, titles: bool, least: f32) -> Node<M> {
    if titles {
        return button;
    }
    row(vec![button.width(Length::Fixed(least)).height(Length::Fixed(least))]).centred().width(Length::Fixed(least)).height(Length::Fill)
}

fn window_button(w: Window, icons: Vec<String>, titles: bool, rtl: bool, ws: Rc<Windows>, probe: Probe, raises: Option<f32>) -> Node<Msg> {
    let state = WindowState { front: w.active && !w.minimized, minimised: w.minimized, attention: w.attention, several: false };
    let node = window_face(&w.title, icons, state, titles, rtl, probe);
    let (handle, shown) = (w.handle.clone(), w.handle.clone());
    let menu = move |at: [f32; 4]| {
        let handle = handle.clone();
        msg(move |f| f.ctx.tell(Do::Over(Over::Window(handle.clone()), at[0], at[2])))
    };
    let press = msg(move |f| {
        f.ctx.face(|r| r.card_away());
        if f.bar.more.is_some() {
            f.close();
        }
        if w.active && !w.minimized { ws.minimize(&w) } else { ws.activate(&w) }
    });
    match raises {
        Some(wide) => with_press_and_menu(node, press, menu, pictures_on_rest(vec![shown], wide)),
        None => with_press_and_menu(node, press, menu, |_| Msg::idle()),
    }
}

fn pictures_on_rest(key: Vec<Handle>, wide: f32) -> impl Fn(Pointer) -> Msg + 'static {
    move |p| match p {
        Pointer::Hover(x, _) => {
            let (key, same) = (key.clone(), key.clone());
            Msg::unless(move |f| f.window_hovered(key.clone(), x, wide), move |f| f.bar.hovered.as_ref() == Some(&same))
        }
        Pointer::Leave => Msg::unless(Face::window_left, |f| f.bar.hovered.is_none()),
        _ => Msg::idle(),
    }
}

fn app_button(name: &str, wins: Vec<Window>, icons: Vec<String>, rtl: bool, probe: Probe, (wide, menu): (f32, Over)) -> Node<Msg> {
    let state = WindowState { front: wins.iter().any(|w| w.active && !w.minimized), minimised: wins.iter().all(|w| w.minimized),
                              attention: wins.iter().any(|w| w.attention), several: true };
    let node = window_face(name, icons, state, false, rtl, probe);
    let key: Vec<Handle> = wins.into_iter().map(|w| w.handle).collect();
    let pressed = key.clone();
    let press = msg(move |f| {
        let at = f.pressed_at;
        f.ctx.tell(Do::Over(Over::Pictures(pressed.clone()), at[0], at[2]))
    });
    let menu = move |at: [f32; 4]| {
        let over = menu.clone();
        msg(move |f| f.ctx.tell(Do::Over(over.clone(), at[0], at[2])))
    };
    with_press_and_menu(node, press, menu, pictures_on_rest(key, wide))
}

pub struct Strip {
    shown: Shown<Face>,
    height: Cell<u32>,
    screen: Option<String>,
    _tick: Ticker,
}

pub(crate) fn strip_height() -> u32 {
    style::bar_height().max(core() + 2.0 * style::bar_gap()).ceil() as u32
}

fn strip_face(ctx: &Rc<Ctx>, windows: Option<Rc<Windows>>, screen: Option<String>) -> Face {
    let mut face = Face::fresh(ctx, windows);
    face.bar.strip = true;
    face.bar.screen = screen;
    face.bar.titles = rule::titles_on();
    face.bar.rtl = rule::right_to_left(&crate::toolkit::lang::in_use());
    face
}

impl Strip {
    pub fn start(ctx: &Rc<Ctx>, windows: Option<Rc<Windows>>, screen: Option<String>) -> Option<Rc<Strip>> {
        let face = strip_face(ctx, windows.clone(), screen.clone());
        let height = strip_height();
        let places = ctx.display.places();
        let place = screen.as_deref().and_then(|n| rule::place_of(&ctx.display.screens(), &places, n));
        let across = place.or(places.first().copied()).map_or(1280, |p| p[2]);
        let kind = Kind::Panel(Panel { layer: Layer::Top, edges: Edges::BOTTOM | Edges::LEFT | Edges::RIGHT, keep: height as i32,
                                       margins: [0; 4], keys: Keys::OnClick, name: "trindle-bar".into(), screen: screen.clone() });
        let shown = Shown::open(&ctx.lp, &ctx.display, kind, (across.max(1) as u32, height), face)?;
        shown.set_look(super::app::look);
        shown.tips_outside();
        shown.change(|f| f.tray.set_open(true));
        let tick = Ticker::default();
        let strip = Rc::new_cyclic(|me: &std::rc::Weak<Strip>| {
            let me = me.clone();
            tick.start(&ctx.lp, Duration::from_secs(1), move || match me.upgrade() {
                Some(s) => {
                    s.look_at_the_clock();
                    Flow::Continue
                }
                None => Flow::Stop,
            });
            Strip { shown, height: Cell::new(height), screen, _tick: tick }
        });
        if let Some(ws) = windows {
            let me = Rc::downgrade(&strip);
            ws.on_change(move || {
                if let Some(s) = me.upgrade() {
                    s.redraw();
                }
            });
        }
        Some(strip)
    }

    pub fn screen(&self) -> Option<&str> {
        self.screen.as_deref()
    }

    pub fn set_bars(&self, bars: Vec<String>) {
        self.shown.change(move |f| f.bar.bars = bars);
    }

    fn look_at_the_clock(&self) {
        let (now, using) = (time_and_date(), crate::common::in_use::read_all());
        self.shown.change_if(move |f| f.look_at_clock(now, using));
    }

    pub fn redraw(&self) {
        self.shown.change(|_| {});
    }

    pub fn reload_icons(&self) {
        self.shown.reload_icons();
        self.redraw();
    }

    pub fn restyle(&self) {
        self.shown.set_look(super::app::look);
        self.shown.reload_icons();
        let height = strip_height();
        if rule::new_height(self.height.get(), height) {
            self.height.set(height);
            let (across, _) = self.shown.window.size();
            self.shown.window.resize((across.max(1), height));
            self.shown.window.set_keep(height as i32);
        }
        let rtl = rule::right_to_left(&crate::toolkit::lang::in_use());
        self.shown.change(move |f| {
            f.bar.titles = rule::titles_on();
            f.bar.rtl = rtl;
        });
    }

    pub fn keyboard(&self, take: bool) {
        self.keyboard_on(take, None);
    }

    pub fn keyboard_on(&self, take: bool, on: Option<Opener>) {
        self.shown.window.set_keys(if take { Keys::Always } else { Keys::OnClick });
        self.shown.change(move |f| {
            f.bar.keys_held = take;
            f.bar.keys_to = on;
            if take {
                f.bar.grab = f.bar.grab.wrapping_add(1).max(1);
            }
        });
    }

    pub fn change_if(&self, f: Box<dyn FnOnce(&mut Face) -> bool>) {
        self.shown.change_if(f);
    }
}

mod pictures;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod pointer_tests;
