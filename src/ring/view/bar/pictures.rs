//! An app's windows as small live pictures, in a tab rising over its icon.

use std::rc::Rc;

use tiny_skia::{FillRule, FilterQuality, Paint, Pattern, SpreadMode, Transform};

use crate::common::style::BarSize as S;
use crate::common::{apps, style};
use crate::ring::bar as rule;
use crate::ring::ctx::{msg, Msg};
use crate::ring::open_windows::{self, paint_icon, shown_title};
use crate::ring::windows::{Handle, Window};
use crate::toolkit::text::Style;
use crate::toolkit::widget::{column, drawing, layers, row, scroll, Length, Node, Pointer, Rect};

use super::super::app_tile::{LABEL_SIZE, NAME_GAP};
use super::super::live::KEPT;
use super::super::paint::fill_round;
use super::super::Face;
use super::{corner, popup_tab_radius, size, with_press_and_menu};

const SHAPE: f32 = 0.625;

const MINIMISED_SHOWS: f32 = 0.6;

#[derive(Clone)]
pub(super) struct Pictured {
    pub title: String,
    pub name: Option<String>,
    pub icons: Vec<String>,
    pub picture: Option<Rc<tiny_skia::Pixmap>>,
    pub minimised: bool,
}

pub(super) fn names_under(app: &str, titles: &[&str]) -> Vec<Option<String>> {
    let mut names = vec![None; titles.len()];
    for (at, name) in open_windows::window_lines(app, titles) {
        names[at] = Some(name);
    }
    names
}

pub(super) fn picture_px() -> u32 {
    (style::bar_picture() * 2.0).ceil() as u32
}

impl Face {
    pub(super) fn kept_windows(&self, i: usize) -> Vec<Handle> {
        self.all().get(i).map(|app| self.windows_of(app).into_iter().map(|w| w.handle).collect()).unwrap_or_default()
    }

    fn pictured_windows(&self, key: &[Handle]) -> Vec<Window> {
        let Some(ws) = &self.windows else { return Vec::new() };
        ws.windows().into_iter().filter(|w| key.contains(&w.handle)).collect()
    }

    pub(super) fn take_pictures(&mut self, key: Vec<Handle>) {
        self.let_pictures_go();
        let turn = self.live.watch(self.pictured_windows(&key).into_iter().map(|w| w.handle).collect(), picture_px());
        self.bar.pictures = Some(key);
        self.snap(turn);
    }

    pub(super) fn let_pictures_go(&mut self) {
        (self.bar.by_pointer, self.bar.on_icon, self.bar.on_pictures) = (false, false, false);
        if self.bar.pictures.take().is_some() {
            self.live.stop();
        }
    }

    fn other_out(&self) -> bool {
        self.bar.menu || self.bar.tools || self.bar.favs || self.bar.tray || self.bar.window || self.bar.more.is_some()
            || (self.bar.pictures.is_some() && !self.bar.by_pointer && !self.bar.falling)
            || self.power || self.quick.is_open() || self.beside.is_some() || self.menu.is_some() || self.win_menu.is_some()
    }

    pub(in crate::ring) fn pictures_give_way(&self) -> bool {
        self.bar.pictures.is_some() && !self.other_out()
    }

    pub(in crate::ring) fn empty_pictures_go(&mut self) {
        if self.bar.pictures.as_ref().is_some_and(|key| self.pictured_windows(key).is_empty()) {
            self.popup_close();
        }
    }

    pub(in crate::ring) fn pictures_by_pointer(&mut self, key: Vec<Handle>, x: f32, w: f32) {
        if self.bar.pictures.as_ref() == Some(&key) {
            self.bar.on_icon = true;
            return;
        }
        if self.other_out() {
            return;
        }
        self.over_page(super::Over::Pictures(key), x, w);
        (self.bar.by_pointer, self.bar.on_icon) = (true, true);
    }

    pub(in crate::ring) fn pointer_on_pictures(&mut self, icon: bool, on: bool) {
        if icon {
            self.bar.on_icon = on;
        } else {
            self.bar.on_pictures = on;
        }
        if on {
            return;
        }
        let ctx = self.ctx.clone();
        self.ctx.lp.after(KEPT, move || ctx.face(|f| {
            if f.bar.pictures.is_some() && rule::pictures_leave(f.bar.by_pointer, f.bar.on_icon, f.bar.on_pictures) {
                f.popup_close();
            }
        }));
    }

    pub(super) fn pictures_card(&self, key: &[Handle]) -> Node<Msg> {
        let wins = self.pictured_windows(key);
        let all = self.ctx.apps();
        let app = wins.first().map(|w| self.ctx.app_for_window(&all, &w.app_id).map_or_else(|| w.app_id.clone(), |a| a.name.clone())).unwrap_or_default();
        let titles: Vec<&str> = wins.iter().map(|w| w.title.as_str()).collect();
        let items = wins.iter().zip(names_under(&app, &titles)).map(|(w, name)| Pictured {
            title: w.title.clone(),
            name,
            icons: apps::window_icons(self.ctx.app_for_window(&all, &w.app_id), &w.app_id),
            picture: self.live.shot(&w.handle),
            minimised: w.minimized,
        }).collect();
        let across = self.size.0 as f32 - 4.0 * popup_tab_radius();
        let columns = rule::columns(across, style::bar_picture(), style::bar_gap());
        let room = self.size.1 as f32 - 2.0 * super::strip_height() as f32;
        let ws = self.windows.clone();
        let press = move |k: usize| {
            let (ws, w) = (ws.clone(), wins.get(k).cloned());
            msg(move |f| {
                if let (Some(ws), Some(w)) = (&ws, &w) {
                    ws.activate(w);
                }
                f.close();
            })
        };
        pictures_grid(items, columns, room, Msg::idle(), press, |on| msg(move |f| f.pointer_on_pictures(false, on)))
    }
}

pub(super) fn pictures_grid<M: Clone + 'static>(items: Vec<Pictured>, columns: usize, room: f32, idle: M, press: impl Fn(usize) -> M,
                                                on: impl Fn(bool) -> M + Clone + 'static) -> Node<M> {
    let gap = style::bar_gap();
    let named = items.iter().any(|i| i.name.is_some());
    let (_, high) = tile_size(named);
    let hovered = |on: &dyn Fn(bool) -> M, p: Pointer, idle: &M| match p {
        Pointer::Hover(..) => on(true),
        Pointer::Leave => on(false),
        _ => idle.clone(),
    };
    let mut tiles: Vec<Node<M>> = items.into_iter().enumerate().map(|(k, item)| {
        let (menu, other, on) = (idle.clone(), idle.clone(), on.clone());
        with_press_and_menu(picture_tile(item, named), press(k), move |_| menu.clone(), move |p| hovered(&on, p, &other))
    }).collect();
    let mut lines = Vec::new();
    while !tiles.is_empty() {
        let rest = tiles.split_off(columns.max(1).min(tiles.len()));
        lines.push(row(std::mem::replace(&mut tiles, rest)).gap(gap).width(Length::Shrink));
    }
    let n = lines.len() as f32;
    let (outside, inside) = super::room_round(style::bar_strip_pad());
    let tall = (n * high + (n - 1.0).max(0.0) * gap).min(room.max(high)) + 2.0 * inside;
    let grid = column(vec![scroll("bar:pictures", column(lines).gap(gap).padding(inside)).width(Length::Shrink).height(Length::Fixed(tall))])
        .padding(outside).width(Length::Shrink);
    let (other, on) = (idle.clone(), on.clone());
    let back = drawing((1.0, 1.0), "", |_, _| {}).width(Length::Fill).height(Length::Fill).on_hover().on_pointer(move |p| hovered(&on, p, &other));
    layers(vec![back, grid]).width(Length::Shrink)
}

pub(super) fn tile_size(named: bool) -> (f32, f32) {
    (style::bar_picture(), picture_height() + if named { name_line() } else { 0.0 })
}

fn picture_height() -> f32 {
    (style::bar_picture() * SHAPE).round()
}

fn picture_tile<M: Clone + 'static>(item: Pictured, named: bool) -> Node<M> {
    let (wide, high) = tile_size(named);
    let pad = style::bar_strip_pad();
    let spoken = rule::window_spoken(&shown_title(&item.title), false, item.minimised, false);
    drawing((wide, high), shown_title(&item.title), move |pm, pen| {
        let s = pen.scale;
        let r = Rect { x: 0.0, y: 0.0, w: pm.width() as f32 / s, h: picture_height() };
        fill_round(pm, r, pen.theme.raised, corner(pen, r), s);
        let inner = Rect { x: pad, y: pad, w: (r.w - 2.0 * pad).max(1.0), h: (r.h - 2.0 * pad).max(1.0) };
        match &item.picture {
            Some(p) => paint_picture(pm, p, inner, corner(pen, inner) * s, s, item.minimised),
            None => {
                let icon = style::bar_icon().min(inner.h).max(1.0);
                paint_icon(pm, pen, &item.icons, (r.w - icon) / 2.0, inner.y + (inner.h - icon) / 2.0, icon);
            }
        }
        if let Some(name) = &item.name {
            let mut text = Style::new(LABEL_SIZE * s);
            text.italic = item.minimised;
            let dots = pen.fonts.layout("\u{2026}", &text, None);
            let l = pen.fonts.layout(name, &text, None).cut(r.w * s, &dots);
            let ink = if item.minimised { pen.theme.muted } else { pen.theme.fg };
            pen.fonts.draw(pm, &l, ((pm.width() as f32 - l.width) / 2.0).max(0.0), (r.h + NAME_GAP) * s, ink);
        }
    })
    .called(spoken)
    .width(Length::Fixed(wide))
    .height(Length::Fixed(high))
}

fn name_line() -> f32 {
    NAME_GAP + size(S::NameHeight)
}

fn paint_picture(pm: &mut tiny_skia::PixmapMut, p: &tiny_skia::Pixmap, inner: Rect, round: f32, s: f32, minimised: bool) {
    let (pw, ph) = (p.width() as f32, p.height() as f32);
    let k = (inner.w * s / pw).min(inner.h * s / ph);
    let (bw, bh) = ((pw * k).round(), (ph * k).round());
    let (x, y) = (((inner.x + inner.w / 2.0) * s - bw / 2.0).round(), ((inner.y + inner.h / 2.0) * s - bh / 2.0).round());
    let Some(path) = crate::toolkit::ui::rounded(Rect { x, y, w: bw, h: bh }, round) else { return };
    let place = Transform::from_translate(x, y).pre_scale(bw / pw, bh / ph);
    let shows = if minimised { MINIMISED_SHOWS } else { 1.0 };
    let shader = Pattern::new(p.as_ref(), SpreadMode::Pad, FilterQuality::Bilinear, shows, place);
    let paint = Paint { shader, anti_alias: true, ..Paint::default() };
    pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
}
