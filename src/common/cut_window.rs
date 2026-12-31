//! Tests' picture of a window sized from its words, cut as `Shown::open` and `fit` cut it.

use crate::toolkit::ui::Ui;
use crate::toolkit::widget::{Node, Rect};
use crate::toolkit::theme::{sheet, Theme};

pub(crate) fn painted<M: Clone>(view: Node<M>, wide: f32, scale: f32) -> (Ui<M>, tiny_skia::Pixmap) {
    let mut ui = Ui::new(view, Theme::new(true, "#fbc711"));
    let high = ui.natural_height(wide).ceil();
    let (w, h) = ((wide * scale).round() as u32, (high * scale).round() as u32);
    let mut pix = tiny_skia::Pixmap::new(w, h).unwrap();
    ui.paint(&mut pix.as_mut(), scale);
    ui.lay_at(w, h);
    (ui, pix)
}

pub(crate) fn surface_from(pix: &tiny_skia::Pixmap, from: (u32, u32)) -> u32 {
    let at = |x| pix.pixel(x, from.1);
    (0..from.0).rev().take_while(|x| at(*x) == at(from.0)).last().unwrap_or(from.0)
}

pub(crate) fn card_is_whole<M: Clone>(view: impl Fn() -> Node<M>, wide: f32, margin: f32) {
    for scale in SCALES {
        let pix = painted(view(), wide, scale).1;
        let inside = (((margin + 4.0) * scale) as u32, pix.height() / 2);
        let starts = surface_from(&pix, inside) as f32 / scale;
        assert!((starts - margin).abs() <= 2.0, "at {scale} the card starts at {starts}, not {margin}");
    }
}

const SCALES: [f32; 5] = [1.0, 1.25, 1.5, 1.75, 2.0];

fn places<M: Clone>(view: Node<M>, wide: u32, scale: f32) -> (Vec<Rect>, (f32, f32)) {
    let mut ui = Ui::new(view, Theme::new(true, "#fbc711"));
    let (w, h) = ((wide as f32 * scale).round(), (ui.natural_height(wide as f32).ceil() * scale).round());
    ui.paint(&mut tiny_skia::Pixmap::new(1, 1).unwrap().as_mut(), scale);
    ui.lay_at(w as u32, h as u32);
    let points = |r: Rect| Rect { x: r.x / scale, y: r.y / scale, w: r.w / scale, h: r.h / scale };
    let all = ui.boxes().into_iter().map(|(_, r, clip)| points(clip.map_or(r, |c| c.intersect(&r)))).filter(|r| r.w > 0.0 && r.h > 0.0).collect();
    (all, (w / scale, h / scale))
}

pub(crate) fn unframed<M: Clone>(view: impl Fn() -> Node<M>, wide: u32) -> Vec<String> {
    let (margin, inside) = (crate::common::over_screen::margin(), sheet().card_padding);
    let mut wrong = Vec::new();
    for scale in SCALES {
        let (all, (w, h)) = places(view(), wide, scale);
        let Some((card, held)) = all.split_first() else { return vec!["nothing was laid".into()] };
        let least = |of: fn(&Rect) -> f32| held.iter().map(of).fold(f32::MAX, f32::min);
        let most = |of: fn(&Rect) -> f32| held.iter().map(of).fold(0.0, f32::max);
        let round = [card.x, card.y, w - card.x - card.w, h - card.y - card.h];
        let within = [least(|r| r.x) - card.x, least(|r| r.y) - card.y, card.x + card.w - most(|r| r.x + r.w), card.y + card.h - most(|r| r.y + r.h)];
        let off = |got: [f32; 4], want: f32, by: f32| got.iter().any(|g| (g - want).abs() > by + 0.01);
        if off(round, margin, 4.0) || off(within, inside, 2.0) {
            wrong.push(format!("at {scale}: {round:?} round the card, not {margin}; {within:?} inside it, not {inside}"));
        }
    }
    let mut ui = Ui::new(view(), Theme::new(true, "#fbc711"));
    ui.see_through = true;
    let mut pix = tiny_skia::Pixmap::new(wide, ui.natural_height(wide as f32).ceil() as u32).unwrap();
    ui.paint(&mut pix.as_mut(), 1.0);
    let (left, foot) = (margin as u32, pix.height().saturating_sub(margin as u32));
    let seen = |x: u32, y: u32| pix.pixel(x, y).map_or(0, |p| p.alpha());
    let (corner, under) = (seen(left, left), seen(wide / 2, foot + 3));
    if corner == 255 || !(1..255).contains(&under) {
        wrong.push(format!("the card's corner is {corner} solid and the shadow under it {under}"));
    }
    wrong
}

pub(crate) fn needless_bar<M: Clone>(view: impl Fn() -> Node<M>, wide: u32, lines: usize) -> Vec<String> {
    let mut wrong = Vec::new();
    for scale in SCALES {
        let widths = |more: u32| -> Vec<f32> {
            let mut ui = Ui::new(view(), Theme::new(true, "#fbc711"));
            let tall = (crate::common::over_screen::list_tall(&ui, wide, lines) + more) as f32;
            ui.paint(&mut tiny_skia::Pixmap::new(1, 1).unwrap().as_mut(), scale);
            ui.lay_at((wide as f32 * scale).round() as u32, (tall * scale).round() as u32);
            ui.boxes().iter().map(|b| b.1.w).collect()
        };
        if widths(0) != widths(400) {
            wrong.push(format!("at {scale}: the list has a bar and nothing to scroll"));
        }
    }
    wrong
}

pub(crate) fn not_beside<M: Clone>(view: impl Fn() -> Node<M>, words: &str, beside: &str, wide: u32) -> Vec<String> {
    let mut wrong = Vec::new();
    for scale in [1.0, 1.5] {
        let mut ui = Ui::new(view(), Theme::new(true, "#fbc711"));
        let (w, h) = ((wide as f32 * scale).round() as u32, (ui.natural_height(wide as f32).ceil() * scale).round() as u32);
        ui.paint(&mut tiny_skia::Pixmap::new(1, 1).unwrap().as_mut(), scale);
        ui.lay_at(w, h);
        let tree = ui.access("card");
        let of = |said: &str| tree.nodes.iter().find(|(_, p)| p.label() == Some(said) || p.value() == Some(said)).and_then(|(_, p)| p.bounds());
        let (Some(line), Some(button)) = (of(words), of(beside)) else { return vec![format!("{words:?} or {beside:?} is not there")] };
        let room = (line.x1 - line.x0) as f32 / scale;
        let lines = crate::common::widest::text_tall(words, room) / crate::common::widest::text_tall("x", room);
        let middle = |r: accesskit::Rect| (r.y0 + r.y1) / 2.0;
        if lines > 2.2 || (middle(line) - middle(button)).abs() > 2.0 || line.y1 - line.y0 > button.y1 - button.y0 + 2.0 {
            wrong.push(format!("at {scale}: {words:?} takes {lines} lines in {room} points, {line:?} beside {button:?}"));
        }
    }
    wrong
}

pub(crate) fn moved<M: Clone>(before: impl Fn() -> Node<M>, after: impl Fn() -> Node<M>, wide: u32) -> Vec<String> {
    let mut wrong = Vec::new();
    for scale in SCALES {
        let ((had, was), (has, is)) = (places(before(), wide, scale), places(after(), wide, scale));
        let gone: Vec<&Rect> = had.iter().filter(|a| !has.iter().any(|b| (a.x, a.y) == (b.x, b.y))).collect();
        if was != is || !gone.is_empty() {
            wrong.push(format!("at {scale}: {was:?} is now {is:?}, and these are elsewhere: {gone:?}"));
        }
    }
    wrong
}
