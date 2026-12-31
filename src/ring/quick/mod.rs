//! The quick panels opened from the tray row.

mod sound;
mod bluetooth;
mod wifi;
mod battery;
mod clip_panel;
mod notifications;
mod shortcuts;
#[cfg(test)]
pub mod tests;

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use battery::battery_view;
use shortcuts::{settings_page, shortcut_rows};
use sound::PCT_WIDTH;
use zeroize::Zeroizing;

use crate::common::clipboard;
use crate::common::kept_order::KeptOrder;
use crate::ring::{Job, menu_button, meter, sni, view};
use crate::ring::ctx::{Ctx, Msg, msg};
use crate::ring::circles::{NOTE_GAP, UNDER_WORDS};
use crate::ring::notify::Note;
use crate::settings::ui::icon;
use crate::toolkit::{t, theme};
use crate::toolkit::event::Flow;
use crate::toolkit::text::{Align, Style};
use crate::toolkit::widget::{button, card, column, drawing, label, Length, Node, row, scroll, slider, space, title};

const BODY_GAP: f32 = 8.0;

const FRAME_GAP: f32 = 12.0;

const HEAD_GAP: f32 = 8.0;

const ROW_GAP: f32 = 8.0;

const LIST_GAP: f32 = 0.0;

const HEAD_ICON: f32 = 18.0;

const ROW_ICON: f32 = 16.0;

const LINE_HEIGHT: f32 = 22.0;

const BIG_TEXT: f32 = 44.0;

const BIG_WEIGHT: u16 = 200;

const BIG_HEIGHT: f32 = 58.0;

const BOLD: u16 = 600;

const LIST_HEIGHT: f32 = 170.0;

const TRAY_PER_ROW: usize = 3;

const COLUMN_SHARE: f32 = 0.78;

const LIST_SHARE: f32 = 0.48;
const MEASURED_ROWS: usize = 12;

const NOTE_CARD_LEAST_SHARE: f32 = 0.5;

const FIT_PASSES: usize = 8;
const NOTE_CARD_LIST_LEAST: f32 = 40.0;

#[derive(Clone, Copy, Default)]
struct RingCard {
    width: f32,
    cap: f32,
    force: Option<f32>,
}

const POP_SHARE: f32 = 0.68;

const POP_LEAST: f32 = 300.0;

const POP_BODY_SHARE: f32 = 0.64;

use crate::common::icons::CLOSE_ICON as NO_ICON;

const BLANK: &str = "\u{a0}";

struct Frame {
    fits: bool,
    width: Option<f32>,
    disc: Option<f32>,
    gap: Option<f32>,
    spread: bool,
}

fn framed(head: Node<Msg>, body: Vec<Node<Msg>>, foot: Vec<Node<Msg>>, said: &str, f: Frame) -> Node<Msg> {
    let said_row = label(if said.is_empty() { BLANK.to_string() } else { said.to_string() }).cut_after(2);
    let (frame_gap, body_gap) = (f.gap.unwrap_or(FRAME_GAP), f.gap.unwrap_or(BODY_GAP));
    let between = |tall: f32| space().height(Length::Fixed(tall));
    let mut rows = vec![head, between(frame_gap)];
    for (i, row) in body.into_iter().enumerate() {
        if i > 0 {
            rows.push(between(body_gap));
        }
        rows.push(row);
    }
    if !f.fits || !said.is_empty() {
        rows.extend([between(frame_gap), said_row]);
    }
    let mut foot = foot;
    let close = button(NO_ICON, t!("ring-close")).key("quick-close").on_press(msg(|f| f.quick_done())).well();
    let gap = f.gap.unwrap_or(ROW_GAP);
    let foot = if f.spread {
        foot.extend([space().width(Length::Fill), close]);
        row(foot).gap(gap).width(Length::Fill).banded()
    } else {
        foot.push(close);
        row(foot).gap(gap).width(Length::Shrink)
    };
    let above_foot = if f.spread { UNDER_WORDS - BAND_PADDING } else { frame_gap };
    rows.extend([between(above_foot), foot]);
    on_disc(column(rows).gap(0.0).centred(), f.disc).width(f.width.map_or(Length::Fill, Length::Fixed)).on_escape(msg(|f| f.quick_done()))
}

const BAND_PADDING: f32 = 10.0;

pub fn on_disc(column: Node<Msg>, disc: Option<f32>) -> Node<Msg> {
    match disc {
        Some(across) => column.in_circle(across, crate::common::style::ring_page_margin()),
        None => column,
    }
}

trait Well {
    fn well(self) -> Node<Msg>;
}

impl Well for Node<Msg> {
    fn well(self) -> Node<Msg> {
        view::middle::band(vec![self.size(menu_button()).tinted(Job::Tools.share())])
    }
}

fn m(f: impl Fn(&mut Quick) + 'static) -> Msg {
    msg(move |face| f(&mut face.quick))
}

#[derive(Clone)]
struct Back {
    ctx: Weak<Ctx>,
    gen: Rc<Cell<u32>>,
    at: u32,
}

impl Back {
    fn live(&self) -> bool {
        self.gen.get() == self.at && self.ctx.strong_count() > 0
    }

    fn then(&self, f: impl FnOnce(&mut Quick) + 'static) {
        self.then_if(move |q| {
            f(q);
            true
        });
    }

    fn then_if(&self, f: impl FnOnce(&mut Quick) -> bool + 'static) {
        let Some(ctx) = self.ctx.upgrade() else { return };
        let at = self.at;
        ctx.face_if(move |face| face.quick.gen.get() == at && f(&mut face.quick));
    }
}

struct Level {
    name: &'static str,
    target: &'static str,
    out: bool,
    value: f32,
    pct: String,
    muted: bool,
    touched: Option<Instant>,
    nodes: Vec<(i64, String)>,
    chosen: usize,
}

#[derive(Clone, Debug, PartialEq)]
struct Dev {
    mac: String,
    name: String,
    paired: bool,
    connected: bool,
}

enum Body {
    Empty,
    Sound(Vec<Level>),
    Bt(Option<bool>, Vec<Dev>),
    Wifi(Option<bool>, trindle_common::wifi::Seen),
    Battery { big: String, state: String, health: String, mode: Option<String> },
    Bright(f32, String),
    Clip(Vec<clipboard::Item>, String),
    Notes(Vec<(Note, String)>),
    Whole(Box<Note>, String),
    Tray,
    Shortcuts(Vec<crate::common::key_list::Row>),
}

pub struct Quick {
    ctx: Option<Rc<Ctx>>,
    gen: Rc<Cell<u32>>,
    panel: Option<&'static str>,
    head: (&'static str, &'static str),
    said: String,
    body: Body,
    turn: u32,
    ticked: bool,
    tick_gen: u32,
    bright_gen: u32,
    width: Option<f32>,
    across: Option<f32>,
    pop_width: Option<f32>,
    list_height: f32,
    ring_card: std::cell::Cell<RingCard>,
    fits: bool,
    wifi_typing: Option<(String, Zeroizing<String>, &'static str)>,
    wifi_joining: Option<String>,
    bt_names: HashMap<String, String>,
    scan: bool,
    meter: Option<meter::Meter>,
    heard: f32,
    busy: HashSet<String>,
    order: KeptOrder,
}

pub fn tray_rows() -> Node<Msg> {
    let mut all: Vec<Option<Node<Msg>>> = sni::tray().map(|t| t.split(true).1).unwrap_or_default().into_iter().map(Some).collect();
    if all.is_empty() {
        return line_of(t!("ring-tray-none").into(), true, 400);
    }
    let mut rows = Vec::new();
    while !all.is_empty() {
        let take = all.len().min(TRAY_PER_ROW);
        let icons: Vec<Node<Msg>> = all.drain(..take).flatten().collect();
        rows.push(view::middle::band(icons));
    }
    column(rows).gap(crate::toolkit::theme::sheet().ring_band_gap).centred()
}

fn banded(rows: Vec<Node<Msg>>) -> Vec<Node<Msg>> {
    crate::toolkit::widget::banded_list(rows)
}

fn line_of(text: String, dim: bool, weight: u16) -> Node<Msg> {
    let (spoken, copied) = (text.clone(), text.clone());
    drawing((1.0, LINE_HEIGHT), spoken, move |canvas, pen| {
        let mut style = Style::new(theme::sheet().text.0 * pen.scale);
        style.weight = weight;
        let dots = pen.fonts.layout("\u{2026}", &style, None);
        let layout = pen.fonts.layout(&text, &style, None).cut(canvas.width() as f32, &dots);
        let y = ((canvas.height() as f32 - layout.height) / 2.0).round();
        pen.fonts.draw(canvas, &layout, 0.0, y, if dim { pen.theme.muted } else { pen.theme.fg });
    }).copies(copied).width(Length::Fill)
}

fn big_line(text: String) -> Node<Msg> {
    let (spoken, copied) = (text.clone(), text.clone());
    drawing((1.0, BIG_HEIGHT), spoken, move |canvas, pen| {
        let mut style = Style::new(BIG_TEXT * pen.scale);
        style.weight = BIG_WEIGHT;
        style.align = Align::Start;
        let layout = pen.fonts.layout(&text, &style, None);
        let x = ((canvas.width() as f32 - layout.width) / 2.0).max(0.0).round();
        let y = ((canvas.height() as f32 - layout.height) / 2.0).round();
        pen.fonts.draw(canvas, &layout, x, y, pen.theme.fg);
    }).copies(copied).width(Length::Fill)
}

impl Drop for Quick {
    fn drop(&mut self) {
        self.stop_scan();
    }
}

impl Quick {
    pub fn new(ctx: &Rc<Ctx>) -> Quick {
        Quick::with(Some(ctx.clone()))
    }

    fn ctx(&self) -> &Rc<Ctx> {
        self.ctx.as_ref().expect("a panel that is only drawn asks the ring for nothing")
    }

    fn with(ctx: Option<Rc<Ctx>>) -> Quick {
        Quick {
            ctx, gen: Rc::new(Cell::new(0)), panel: None, head: ("", ""), said: String::new(),
            body: Body::Empty, turn: 0, ticked: false, tick_gen: 0,
            bright_gen: 0, width: None, across: None, pop_width: None, list_height: LIST_HEIGHT, ring_card: std::cell::Cell::new(RingCard::default()), fits: false, wifi_typing: None, wifi_joining: None,
            bt_names: HashMap::new(), scan: false, meter: None, heard: 0.0, busy: HashSet::new(), order: KeptOrder::default(),
        }
    }

    pub fn set_size(&mut self, across: i32) {
        let across = across as f32;
        self.across = Some(across);
        self.fits = false;
        self.width = Some(across * COLUMN_SHARE);
        self.list_height = across * LIST_SHARE;
        self.pop_width = Some(self.pop_size(across as i32) as f32 * POP_BODY_SHARE);
    }

    pub fn set_card(&mut self, card: f32) {
        self.set_size((card / COLUMN_SHARE).round() as i32);
        self.width = Some(card - 2.0 * theme::sheet().card_padding);
        self.fits = true;
    }

    fn list_tall(&self, rows: usize, again: &dyn Fn() -> Vec<Node<Msg>>, gap: f32) -> f32 {
        if let Some(forced) = self.ring_card.get().force {
            return forced;
        }
        if !self.tight() || rows > MEASURED_ROWS {
            return self.list_cap();
        }
        let wide = self.page_width().unwrap_or(self.list_height / LIST_SHARE * COLUMN_SHARE);
        crate::toolkit::ui::Ui::new(column(again()).gap(gap), theme::Theme::chosen()).natural_height(wide).ceil().min(self.list_cap())
    }

    pub fn pop_size(&self, across: i32) -> i32 {
        (across as f32 * POP_SHARE).max(POP_LEAST).min(across as f32) as i32
    }

    pub fn is_open(&self) -> bool {
        self.panel.is_some()
    }

    pub fn is_tray(&self) -> bool {
        self.panel == Some("tray")
    }

    pub fn shows(&self, panel: &str) -> bool {
        self.panel == Some(panel)
    }

    pub fn show(&mut self, panel: &str) {
        let was = self.panel;
        self.hide();
        self.said.clear();
        let (key, icon, words) = match panel {
            "audio" => ("audio", "audio-volume-high-symbolic", t!("ring-quick-title-sound")),
            "bluetooth" => ("bluetooth", "bluetooth-active-symbolic", t!("ring-quick-title-bluetooth")),
            "network" => ("network", "network-wireless-symbolic", t!("ring-quick-title-wifi")),
            "brightness" => ("brightness", "display-brightness-symbolic", t!("ring-quick-title-brightness")),
            "clipboard" => ("clipboard", crate::common::icons::CLIPBOARD_ICON, t!("ring-quick-title-clipboard")),
            "notes" => ("notes", crate::common::icons::NOTIFICATIONS_ICON, t!("ring-quick-title-notifications")),
            "tray" => ("tray", crate::common::icons::MORE_ICON, t!("ring-quick-title-tray")),
            "shortcuts" => ("shortcuts", "input-keyboard-symbolic", t!("ring-quick-title-shortcuts")),
            _ => ("power", "battery-good-symbolic", t!("ring-quick-title-battery")),
        };
        if was != Some(key) {
            self.order.forget();
        }
        if key != "audio" {
            self.meter = None;
        }
        self.panel = Some(key);
        self.head = (icon, words);
        self.turn = crate::ring::next_turn();
        match key {
            "audio" => self.sound(),
            "bluetooth" => self.bluetooth(),
            "network" => self.wifi(),
            "brightness" => self.brightness(),
            "clipboard" => self.clipboard(),
            "notes" => self.notes(),
            "tray" => self.body = Body::Tray,
            "shortcuts" => self.body = Body::Shortcuts(crate::common::key_list::rows()),
            _ => self.battery(),
        }
    }

    pub fn hide(&mut self) {
        self.gen.set(self.gen.get().wrapping_add(1));
        self.stop_scan();
        self.meter = None;
        self.panel = None;
        self.body = Body::Empty;
        self.wifi_typing = None;
        self.wifi_joining = None;
        self.ticked = false;
        self.busy.clear();
    }

    pub fn show_note(&mut self, id: u32) {
        self.show("notes");
        self.whole(id);
    }

    fn refresh_now(&mut self) {
        if let Some(p) = self.panel {
            self.show(p);
        }
    }

    fn say(&mut self, words: &str) {
        self.said = words.to_string();
    }

    fn back(&self) -> Back {
        Back { ctx: Rc::downgrade(self.ctx()), gen: self.gen.clone(), at: self.gen.get() }
    }

    fn repeat(&self, every: Duration, f: impl Fn(&mut Quick) + 'static) {
        self.repeat_if(every, move |q| {
            f(q);
            true
        });
    }

    fn repeat_if(&self, every: Duration, f: impl Fn(&mut Quick) -> bool + 'static) {
        let (b, f) = (self.back(), Rc::new(f));
        self.ctx().lp.every(every, move || {
            if !b.live() {
                return Flow::Stop;
            }
            let f = f.clone();
            b.then_if(move |q| f(q));
            Flow::Continue
        });
    }

    fn tight(&self) -> bool {
        self.fits || matches!(self.body, Body::Whole(..))
    }

    fn list_cap(&self) -> f32 {
        if self.fits || !self.tight() || self.across.is_none() { self.list_height } else { self.ring_card.get().cap }
    }

    fn page_width(&self) -> Option<f32> {
        if self.fits || !self.tight() || self.across.is_none() { self.width } else { Some((self.ring_card.get().width - 2.0 * Self::ring_card_padding()).max(1.0)) }
    }

    fn card_height(&self, across: f32) -> f32 {
        crate::toolkit::ui::Ui::new(self.ring_card_node(), theme::Theme::chosen()).natural_height(across)
    }

    fn corner_room(&self) -> f32 {
        crate::common::style::ring_page_margin().max(crate::ring::circles::edge_room())
    }

    fn ring_card_node(&self) -> Node<Msg> {
        card(self.page_view()).lies().width(Length::Shrink)
    }

    fn ring_card_padding() -> f32 {
        theme::sheet().card_padding
    }

    fn fit_ring_card(&self) {
        let Some(across) = self.across else { return };
        let reach = across / 2.0 - self.corner_room();
        let widest = |h: f32| 2.0 * (reach * reach - h * h / 4.0).max(0.0).sqrt();
        let least = across * NOTE_CARD_LEAST_SHARE;
        let measure = |card: RingCard| {
            self.ring_card.set(card);
            self.card_height(across)
        };
        let square = reach * std::f32::consts::SQRT_2;
        let room_at = |w: f32| 2.0 * (reach * reach - w * w / 4.0).max(0.0).sqrt() - measure(RingCard { width: w, cap: 0.0, force: Some(0.0) });
        let cap = room_at(square).min(room_at(least)).max(NOTE_CARD_LIST_LEAST);
        let mut width = square;
        for _ in 0..FIT_PASSES {
            let tall = measure(RingCard { width, cap, force: None });
            let wide = widest(tall).max(least);
            if width <= wide + 0.5 {
                break;
            }
            width = wide;
        }
        self.ring_card.set(RingCard { width, cap, force: None });
    }

    fn disc(&self) -> Option<f32> {
        self.across
    }

    pub fn view(&self) -> Node<Msg> {
        if self.panel.is_none() {
            return space();
        }
        if self.tight() && !self.fits {
            self.fit_ring_card();
            return self.ring_card_node();
        }
        self.page_view()
    }

    fn page_view(&self) -> Node<Msg> {
        let Some(panel) = self.panel else { return space() };
        let page = settings_page(panel);
        let head = row(vec![
            icon(self.head.0, HEAD_ICON),
            title(self.head.1),
            button(crate::common::icons::SETTINGS_ICON, t!("ring-quick-more-settings")).key("quick-settings").on_press(msg(move |face| face.settings(Some(page)))).well(),
        ]).gap(HEAD_GAP).width(Length::Shrink);
        let gap = matches!(self.body, Body::Notes(_) | Body::Whole(..)).then_some(NOTE_GAP);
        let (tight, spread) = (self.tight(), matches!(self.body, Body::Whole(..)));
        framed(head, self.body_view(), self.foot_view(), &self.said,
               Frame { fits: tight, width: self.page_width(), disc: if tight { None } else { self.disc() }, gap, spread })
    }

    fn foot_view(&self) -> Vec<Node<Msg>> {
        match &self.body {
            Body::Clip(..) => self.clip_foot(),
            Body::Notes(notes) => self.notes_foot(notes),
            Body::Whole(n, _) => self.whole_foot(n),
            _ => vec![],
        }
    }

    fn body_view(&self) -> Vec<Node<Msg>> {
        match &self.body {
            Body::Empty => vec![],
            Body::Sound(levels) => self.sound_view(levels),
            Body::Bt(on, devices) => self.bt_view(*on, devices),
            Body::Wifi(on, seen) => self.wifi_view(*on, seen),
            Body::Battery { big, state, health, mode } => battery_view(big, state, health, mode.as_deref()),
            Body::Bright(value, pct) => vec![row(vec![
                icon("display-brightness-symbolic", ROW_ICON),
                slider(*value, 1.0, 100.0, 1.0, t!("ring-quick-brightness-slider"), |v| m(move |q| q.set_brightness(v))),
                label(pct.clone()).width(Length::Fixed(PCT_WIDTH)),
            ]).gap(ROW_GAP)],
            Body::Clip(items, filter) => self.clip_view(items, filter),
            Body::Notes(notes) => self.notes_view(notes),
            Body::Whole(n, icon_name) => self.whole_view(n, icon_name),
            Body::Tray => vec![scroll("quick:tray", tray_rows()).height(Length::Fixed(self.list_tall(1, &|| vec![tray_rows()], 0.0)))],
            Body::Shortcuts(rows) => vec![self.scrolling(&|| banded(shortcut_rows(rows)))],
        }
    }

    fn scrolling(&self, rows: &dyn Fn() -> Vec<Node<Msg>>) -> Node<Msg> {
        let shown = rows();
        let tall = self.list_tall(shown.len(), rows, LIST_GAP);
        scroll(format!("quick:{}", self.panel.unwrap_or("")), column(shown).gap(LIST_GAP)).height(Length::Fixed(tall))
    }
}
