//! Keyboard.

use std::time::Duration;

use super::{CLICKER, Keyboard, said};
use crate::common::files::{trindle_conf, update_env};
use crate::common::pointer::{self, Pointer, Range};
use crate::settings::ui::{group, line, on, strip_width, Kit, Msg, LINE_MOST};
use crate::toolkit::colour::Colour;
use crate::toolkit::colour::paint as brush;
use crate::toolkit::t;
use crate::toolkit::text::{Align, Style};
use crate::toolkit::theme;
use crate::toolkit::ui::arc_to;
use crate::toolkit::widget::{choice, column, drawing, dropdown, slider, switch, Length, Node};
use tiny_skia::{LineCap, PathBuilder, PixmapMut, Stroke, Transform};

impl Keyboard {
    fn slid(&self, which: Slide) -> (&'static str, f64, &'static Range, Option<&'static [f64; 3]>) {
        let p = &self.pointer;
        match which {
            Slide::Speed => (pointer::SPEED, p.speed, &pointer::SPEEDS, None),
            Slide::Scroll => (pointer::SCROLL, p.scroll, &pointer::SCROLLS, Some(&pointer::WHEEL_PACES)),
            Slide::TouchpadScroll => (pointer::TOUCHPAD_SCROLL, p.touchpad_scroll, &pointer::TOUCHPAD_SCROLLS,
                                      Some(&pointer::TOUCHPAD_PACES)),
        }
    }

    fn set_value(&mut self, which: Slide, value: f64) {
        let p = &mut self.pointer;
        match which {
            Slide::Speed => p.speed = value,
            Slide::Scroll => p.scroll = value,
            Slide::TouchpadScroll => p.touchpad_scroll = value,
        }
    }

    fn slide(&mut self, kit: &mut Kit, which: Slide, value: f32) {
        let value = value as f64;
        self.set_value(which, value);
        self.rounds[which.place()] += 1;
        let round = self.rounds[which.place()];
        kit.after::<Keyboard>(Duration::from_millis(SETTLE_MS), move |me, k| {
            if me.rounds[which.place()] == round {
                me.keep(k, which, value);
            }
        });
    }

    fn pick_pace(&mut self, kit: &mut Kit, which: Slide, value: f64) {
        self.set_value(which, value);
        self.rounds[which.place()] += 1;
        self.keep(kit, which, value);
    }

    fn keep(&mut self, kit: &mut Kit, which: Slide, value: f64) {
        let key = self.slid(which).0;
        let (value, touchpad) = (format!("{value:.2}"), format!("{:.2}", self.pointer.touchpad_scroll));
        let mut changes = vec![(key, Some(value.as_str()))];
        if which == Slide::Scroll {
            changes.push((pointer::TOUCHPAD_SCROLL, Some(touchpad.as_str())));
        }
        if !said(kit, key, update_env(&trindle_conf(), &changes)) {
            self.pointer = Pointer::load();
        }
    }

    fn slider_line(&self, kit: &Kit, which: Slide, title: &str) -> Node<Msg> {
        let (key, value, range, paces) = self.slid(which);
        let share = ((value - range.least) / (range.most - range.least)) as f32;
        let figure = paces.map_or_else(|| along(value, range), |p| times(value, p));
        let bar = slider(value as f32, range.least as f32, range.most as f32, range.step as f32, title, move |v| {
            on::<Keyboard>(move |me, k| me.slide(k, which, v))
        });
        let below = match paces {
            None => bar,
            Some(paces) => {
                let mut words: Vec<String> = pace_words().iter().map(|w| w.to_string()).collect();
                let chosen = pace(value, paces).unwrap_or_else(|| {
                    words.push(figure.clone());
                    pace_words().len()
                });
                let pick = move |i: usize| {
                    let to = paces.get(i).copied();
                    on::<Keyboard>(move |me, k| {
                        if let Some(to) = to {
                            me.pick_pace(k, which, to);
                        }
                    })
                };
                let pick = if pace_strip() <= LINE_MOST { choice(words, chosen, title, pick) } else { dropdown(words, Some(chosen), title, pick) };
                let pick = pick.width(Length::Shrink).key(format!("pace:{key}"));
                column(vec![pick, bar]).gap(12.0)
            }
        };
        line(title).key(key)
            .control(gauge(SLIDER_RING, share, figure))
            .below(below)
            .node(kit)
    }

    pub(super) fn clicker_line(&self, kit: &Kit) -> Node<Msg> {
        let why = (!crate::common::handed::trusted()).then(|| t!("settings-common-desktop-only"));
        let control = switch(self.clicker, t!("settings-keyboard-clicker"), |b| on::<Keyboard>(move |me, k| me.clicking_helper(k, b))).off_because(why);
        let line = line(t!("settings-keyboard-clicker")).key(CLICKER).control(control);
        match why { Some(why) => line.sub(why), None => line }.node(kit)
    }

    pub(super) fn mouse_cards(&self, kit: &Kit) -> Vec<Node<Msg>> {
        let p = &self.pointer;
        let mouse = group(t!("settings-keyboard-mouse-title")).icon("input-mouse-symbolic")
            .rows(vec![
                self.slider_line(kit, Slide::Speed, t!("settings-keyboard-pointer-speed")),
                self.slider_line(kit, Slide::Scroll, t!("settings-keyboard-scroll-speed")),
                Self::switch_line(kit, pointer::MOUSE_NATURAL, p.mouse_natural, t!("settings-keyboard-natural")),
                Self::switch_line(kit, pointer::LEFT_HANDED, p.left_handed, t!("settings-keyboard-left-handed")),
                self.clicker_line(kit),
            ])
            .node(kit);
        let mut cards = vec![mouse];
        if self.touchpad {
            cards.push(group(t!("settings-keyboard-touchpad-title")).icon("input-touchpad-symbolic")
                .rows(vec![
                    self.slider_line(kit, Slide::TouchpadScroll, t!("settings-keyboard-scroll-speed")),
                    Self::switch_line(kit, pointer::TAP, p.tap, t!("settings-keyboard-tap")),
                    Self::switch_line(kit, pointer::TAP_DRAG, p.tap_drag, t!("settings-keyboard-tap-drag")),
                    Self::switch_line(kit, pointer::TOUCHPAD_NATURAL, p.touchpad_natural, t!("settings-keyboard-natural")),
                    Self::switch_line(kit, pointer::QUIET_TYPING, p.quiet_typing, t!("settings-keyboard-quiet")),
                ])
                .node(kit));
        }
        cards
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Slide {
    Speed,
    Scroll,
    TouchpadScroll,
}

impl Slide {
    pub(super) fn place(self) -> usize {
        self as usize
    }
}

fn pace_words() -> [&'static str; 3] {
    [t!("settings-keyboard-pace-slower"), t!("settings-keyboard-pace-normal"), t!("settings-keyboard-pace-faster")]
}

fn pace_strip() -> f32 {
    thread_local! {
        static MEASURED: crate::common::widest::Measured = const { std::cell::RefCell::new(None) };
    }
    crate::common::widest::per_language(&MEASURED, || {
        let words: Vec<String> = pace_words().iter().map(|w| w.to_string()).collect();
        [(&pointer::SCROLLS, &pointer::WHEEL_PACES), (&pointer::TOUCHPAD_SCROLLS, &pointer::TOUCHPAD_PACES)].iter().flat_map(|(range, paces)| {
            let steps = ((range.most - range.least) / range.step).round() as usize;
            (0..=steps).map(move |i| times(range.least + i as f64 * range.step, paces))
        }).map(|figure| strip_width(&[words.clone(), vec![figure]].concat())).fold(0.0, f32::max)
    })
}

fn along(value: f64, range: &Range) -> String {
    format!("{:.0}%", ((value - range.least) / (range.most - range.least)).clamp(0.0, 1.0) * 100.0)
}

pub(super) fn times(value: f64, paces: &[f64; 3]) -> String {
    let value = value / paces[1];
    let shown = trindle_toolkit::lang::format::decimal(value, 2);
    format!("{}\u{d7}", shown.trim_end_matches('0').trim_end_matches(t!("kit-number-decimal")))
}

fn pace(value: f64, paces: &[f64; 3]) -> Option<usize> {
    paces.iter().position(|p| (p - value).abs() < 0.001)
}

const SLIDER_RING: f32 = 60.0;

const SETTLE_MS: u64 = 300;

fn gauge<M>(size: f32, share: f32, text: String) -> Node<M> {
    drawing((size, size), "", move |canvas, pen| {
        let (w, h) = (canvas.width() as f32, canvas.height() as f32);
        let width = size / 8.4 * pen.scale;
        let (c, radius) = ((w / 2.0, h / 2.0), (w.min(h) - width) / 2.0);
        let stroke = |canvas: &mut PixmapMut, from: f32, to: f32, colour: Colour, cap: LineCap| {
            let mut pb = PathBuilder::new();
            arc_to(&mut pb, c, radius, from, to, true);
            if let Some(path) = pb.finish() {
                canvas.stroke_path(&path, &brush(colour), &Stroke { width, line_cap: cap, ..Stroke::default() },
                                   Transform::identity(), None);
            }
        };
        let top = -std::f32::consts::FRAC_PI_2;
        stroke(canvas, top, top + std::f32::consts::TAU, theme::alpha(pen.theme.fg, 0.10), LineCap::Butt);
        let sweep = share.clamp(0.0, 1.0) * std::f32::consts::TAU;
        if sweep > 0.001 {
            stroke(canvas, top, top + sweep, pen.theme.soft, LineCap::Round);
        }
        let size = (w * 0.21 / pen.scale).clamp(11.0, 40.0) * pen.scale;
        let style = Style { weight: 700, align: Align::Centre, ..Style::new(size) };
        let layout = pen.fonts.layout(&text, &style, Some(w));
        pen.fonts.draw(canvas, &layout, 0.0, (h - layout.height) / 2.0, pen.theme.fg);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scroll_speed_control_never_changes_kind_under_a_drag() {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let kit = Kit::new(events, asks, None, None);
        let mut page = Keyboard::made_up();
        for which in [Slide::Scroll, Slide::TouchpadScroll] {
            let (_, _, range, paces) = page.slid(which);
            let steps = ((range.most - range.least) / range.step).round() as usize;
            let paces = paces.expect("a scroll speed has its paces");
            let kinds: Vec<bool> = (0..=steps).map(|i| {
                page.set_value(which, range.least + i as f64 * range.step);
                page.slider_line(&kit, which, "Scroll speed").said().iter().any(|s| s.starts_with("dropdown: "))
            }).collect();
            assert!(kinds.windows(2).all(|k| k[0] == k[1]), "slider {}: the control changed kind along it: {kinds:?}", which.place());
            assert!(kinds.len() > 8 && paces.iter().all(|p| *p >= range.least && *p <= range.most), "the whole slider was tried");
        }
    }
}
