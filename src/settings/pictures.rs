//! The main picture of what each Settings page is about (one main picture per screen, where colour lives), drawn in a box of its own units in the greys, the highlight and the palette.

use crate::toolkit::t;
use crate::toolkit::theme::{alpha, Palette};
use crate::toolkit::tiles::{sketch, Sketch};
use crate::toolkit::widget::Node;

pub const BAR_VIEW: (f32, f32) = (200.0, 200.0);

pub fn bar_art(s: &mut Sketch) {
    let (edge, tall, gap, key) = (8.0, 26.0, 6.0, 16.0);
    let top = BAR_VIEW.1 - edge - tall;
    let (boxed, quiet) = (s.boxed(), alpha(s.words(), 0.22));
    s.rect((edge, top, BAR_VIEW.0 - 2.0 * edge, tall), 7.0, boxed);
    let inside = top + (tall - key) / 2.0;
    let highlight = s.highlight();
    s.rect((edge + gap, inside, key, key), 4.0, highlight);
    for (i, h) in [Palette::Blue, Palette::Orange, Palette::Blue].iter().enumerate() {
        s.rect((edge + 2.0 * gap + (i + 1) as f32 * (key + gap), inside, key, key), 4.0, h.colour());
    }
    for i in 0..3 {
        s.circle((BAR_VIEW.0 - edge - gap - 4.0 - i as f32 * 12.0, top + tall / 2.0), 3.0, quiet);
    }
    let (wide, high) = (116.0, top - edge - gap);
    s.rect((edge, edge, wide, high), 9.0, boxed);
    let pad = 10.0;
    let page = s.page();
    s.rect((edge + pad, edge + pad, wide - 2.0 * pad, 12.0), 6.0, page);
    let app = 18.0;
    let step = (wide - 2.0 * pad - app) / 3.0;
    for row in 0..4 {
        for col in 0..4 {
            let colour = if row == 0 && col == 0 { highlight } else { quiet };
            s.rect((edge + pad + col as f32 * step, edge + 2.0 * pad + 12.0 + row as f32 * (app + pad), app, app), 5.0, colour);
        }
    }
}

pub fn bar<M>() -> Node<M> {
    sketch(t!("installer-live-caption-bar").to_string(), BAR_VIEW, crate::toolkit::theme::bento().picture_least, bar_art)
}

pub fn ring<M>() -> Node<M> {
    let tip = t!("settings-common-ring-name").to_string();
    sketch(tip, (200.0, 200.0), crate::toolkit::theme::bento().picture_least, move |s| {
        let centre = (100.0, 100.0);
        let track = alpha(Palette::Blue.colour(), 0.35);
        s.ring(centre, 70.0, 22.0, track);
        let hues = [Palette::Blue, Palette::Orange, Palette::Blue, Palette::Orange, Palette::Blue, Palette::Orange];
        for (i, h) in hues.iter().enumerate() {
            let a = std::f32::consts::TAU * i as f32 / 6.0 - std::f32::consts::FRAC_PI_2;
            s.circle((centre.0 + 70.0 * a.cos(), centre.1 + 70.0 * a.sin()), 10.0, h.colour());
        }
    })
}
