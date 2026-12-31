//! The button's menu.

use std::rc::Rc;

use crate::plugins::MenuItem;
use crate::ring::ctx::Ctx;
use crate::ring::menu_look;
use crate::ring::sni::menu::{menu_frame, menu_line, Part};
use crate::toolkit::input::{Input, Keysym};
use crate::toolkit::t;
use crate::toolkit::theme::Theme;
use crate::toolkit::ui::{App, Shown, Ui};
use crate::toolkit::widget::{self, Length, Node};
use crate::toolkit::window::{Edges, Keys, Kind, Layer, Panel};

pub const NAME: &str = "trindle-float-menu";
pub(super) const SHADOW: i32 = 24;

#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Item(String),
    Hide,
    Settings,
    Escape,
    Away,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    Hide,
    Escape,
    Other,
}

pub struct Menu {
    closable: bool,
    id: String,
    items: Vec<MenuItem>,
    ctx: Rc<Ctx>,
    turn: u32,
    end: bool,
    done: Rc<dyn Fn(Why)>,
}

impl App for Menu {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Item(item) => {
                if let Some(item) = self.items.iter().find(|i| i.id == item) {
                    super::ask::choose(&self.ctx, &self.id, item);
                }
                (self.done)(Why::Other);
            }
            Msg::Hide => (self.done)(Why::Hide),
            Msg::Settings => {
                self.ctx.face(|f| f.settings(Some("plugins")));
                (self.done)(Why::Other);
            }
            Msg::Escape => (self.done)(Why::Escape),
            Msg::Away => (self.done)(Why::Other),
        }
    }

    fn view(&self) -> Node<Msg> {
        toward(card(&self.items, self.turn, self.closable), self.end)
    }

    fn intercept(&self, input: &Input, _keys: bool) -> Option<Msg> {
        match input {
            Input::Key { sym: Keysym::Escape, .. } => Some(Msg::Escape),
            Input::Focus(false) => Some(Msg::Away),
            _ => None,
        }
    }
}

pub fn card(items: &[MenuItem], turn: u32, closable: bool) -> Node<Msg> {
    let mut parts: Vec<Part<Msg>> = items.iter().map(|i| menu_line(i.label.clone(), Msg::Item(i.id.clone()))).collect();
    if closable {
        parts.push(menu_line(t!("ring-close").into(), Msg::Hide));
    }
    parts.push(menu_line(t!("ring-settings").into(), Msg::Settings));
    let parts = parts.into_iter().enumerate().map(|(n, part)| if n == 0 { part.grab(turn) } else { part }).collect();
    widget::column(vec![widget::card(menu_frame(parts)).snug().floats().width(Length::Shrink)]).padding(SHADOW as f32)
}

pub fn toward(card: Node<Msg>, end: bool) -> Node<Msg> {
    if !end {
        return card;
    }
    widget::row(vec![widget::space().width(Length::Fill), card.width(Length::Shrink)]).gap(0.0)
}

pub fn width(items: &[MenuItem], closable: bool) -> f32 {
    let mut words: Vec<&str> = items.iter().map(|i| i.label.as_str()).collect();
    if closable {
        words.push(t!("ring-close"));
    }
    words.push(t!("ring-settings"));
    menu_look::window_width(words, SHADOW as f32)
}

pub fn height(items: &[MenuItem], closable: bool, width: f32) -> f32 {
    Ui::new(card(items, 0, closable), Theme::chosen()).natural_height(width).ceil()
}

pub fn margins(at: (f64, f64), size: f64, screen: (f64, f64), window: (u32, u32)) -> ([i32; 4], bool) {
    let (w, h) = (f64::from(window.0), f64::from(window.1));
    let (shadow, gap) = (f64::from(SHADOW), f64::from(menu_look::beside()));
    let (card_w, card_h) = (w - 2.0 * shadow, h - 2.0 * shadow);
    let fits_across = |x: f64| x - shadow >= 0.0 && x + card_w + shadow <= screen.0;
    let fits_down = |y: f64| y - shadow >= 0.0 && y + card_h + shadow <= screen.1;
    let (right, left) = (at.0 + size + gap, at.0 - gap - card_w);
    let (above, below) = (at.1 - gap - card_h, at.1 + size + gap);
    let (card, end) = if fits_across(right) {
        ((right, at.1), false)
    } else if fits_across(left) {
        ((left, at.1), true)
    } else if fits_down(above) {
        ((at.0, above), false)
    } else if fits_down(below) {
        ((at.0, below), false)
    } else {
        (at, false)
    };
    let on = |v: f64, room: f64| v.clamp(0.0, room.max(0.0)).round() as i32;
    ([on(card.1 - shadow, screen.1 - h), 0, 0, on(card.0 - shadow, screen.0 - w)], end)
}

pub fn open(ctx: &Rc<Ctx>, id: &str, items: Vec<MenuItem>, button: (f64, f64, f64), screen: (f64, f64), by_key: bool, closable: bool, done: Rc<dyn Fn(Why)>) -> Option<Shown<Menu>> {
    let (at, size) = ((button.0, button.1), button.2);
    let across = width(&items, closable);
    let window = (across as u32, height(&items, closable, across) as u32);
    let (margins, end) = margins(at, size, screen, window);
    let kind = Kind::Panel(Panel {
        layer: Layer::Overlay, edges: Edges::TOP | Edges::LEFT, keep: -1, margins, keys: Keys::Always, name: NAME.into(), screen: None,
    });
    let menu = Menu { id: id.to_string(), items, ctx: ctx.clone(), turn: u32::from(by_key), end, closable, done };
    let shown = Shown::open(&ctx.lp, &ctx.display, kind, window, menu)?;
    shown.see_through();
    Some(shown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolkit::theme::{sheet, Theme};
    use crate::toolkit::ui::Ui;

    fn item(label: &str) -> MenuItem {
        MenuItem { id: label.to_lowercase(), label: label.into(), run: vec!["bin/x".into()], ask: Vec::new() }
    }

    fn size(items: &[MenuItem], closable: bool) -> (f32, f32) {
        let across = width(items, closable);
        let room = 2.0 * SHADOW as f32;
        (across - room, Ui::new(card(items, 0, closable), Theme::new(false, "")).natural_height(across) - room)
    }

    #[test]
    fn a_three_line_menu_is_three_rows_and_the_menu_padding_all_round() {
        let (_, tall) = size(&[item("Add")], true);
        let k = sheet();
        assert_eq!(tall, 3.0 * k.menu_row + 2.0 * k.menu_padding.max(k.snug_padding));
        let (_, two) = size(&[], true);
        assert_eq!(two, 2.0 * k.menu_row + 2.0 * k.menu_padding.max(k.snug_padding));
        let (_, shorter) = size(&[], false);
        assert_eq!(shorter, k.menu_row + 2.0 * k.menu_padding.max(k.snug_padding), "no Close while busy");
    }

    #[test]
    fn the_menu_is_as_wide_as_its_longest_line_and_no_wider() {
        let (short, _) = size(&[item("Add")], true);
        let (long, _) = size(&[item("Teach the dictionary a new word")], true);
        assert!(long > short + 40.0, "the plugin's longer line widens the card: {short} then {long}");
        let k = sheet();
        let widest = ["Add", "Close", "Settings"].iter().map(|w| crate::common::widest::words(w)).fold(0.0, f32::max);
        assert!(short <= widest + 2.0 * (k.menu_padding.max(k.snug_padding) + k.menu_padding) + 40.0, "{short} is wider than its words need");
        assert!(short < 240.0, "the old fixed width");
    }

    #[test]
    fn the_room_on_the_right_is_the_room_on_the_left_whatever_the_lines() {
        let theme = Theme::new(false, "");
        for (items, closable) in [(vec![], true), (vec![item("Add")], true), (vec![item("Teach the dictionary a new word")], true), (vec![item("Add")], false)] {
            let across = width(&items, closable);
            let tall = Ui::new(card(&items, 0, closable), theme.clone()).natural_height(across).ceil() as u32;
            let [left, _, right, _] = menu_look::drawn::room_round_the_words(card(&items, 0, closable), &theme, (across as u32, tall));
            assert!((left - right).abs() <= 2.0, "{} lines: {left} on the left, {right} on the right", items.len());
            let k = sheet();
            assert!((left - (2.0 * k.menu_padding + k.snug_padding)).abs() <= 4.0, "the left room is the style sheet's, not {left}");
        }
    }

    fn menus() -> Vec<(Vec<MenuItem>, bool)> {
        vec![(vec![item("Add")], true), (vec![], true), (vec![], false), (vec![item("Teach the dictionary a new word")], true)]
    }

    #[test]
    fn no_line_of_the_bubbles_menu_breaks_or_is_cut_at_any_scale_or_in_any_language() {
        for tag in crate::common::shipped_languages::tags() {
            crate::common::shipped_languages::in_language(&tag, || {
                for (items, closable) in menus() {
                    let across = width(&items, closable);
                    let tall = height(&items, closable, across);
                    let lines = items.len() + usize::from(closable) + 1;
                    for scale in menu_look::drawn::SCALES {
                        menu_look::drawn::whole(&format!("{tag}: the bubble's menu of {lines} lines"), card(&items, 0, closable), lines, (across, tall), scale, true);
                    }
                }
            });
        }
    }

    #[test]
    fn a_line_is_lit_in_the_drawing_after_the_pointer_reaches_it() {
        use crate::toolkit::input::Input;
        let items = [item("Add")];
        let (across, tall) = (width(&items, true), height(&items, true, width(&items, true)));
        let mut ui = Ui::new(card(&items, 0, true), Theme::new(true, ""));
        let mut pix = tiny_skia::Pixmap::new(across as u32, tall as u32).unwrap();
        let k = sheet();
        let top = SHADOW as f32 + k.menu_padding.max(k.snug_padding);
        let (x, close, settings) = (SHADOW as f32 + k.menu_padding + 2.0, top + 1.5 * k.menu_row, top + 2.5 * k.menu_row);
        let now = crate::common::test_clock::origin();
        let mut row = |ui: &mut Ui<Msg>, y: f32| {
            ui.paint(&mut pix.as_mut(), 1.0);
            let half = (k.menu_row / 2.0 - 2.0) as u32;
            (y as u32 - half..y as u32 + half).flat_map(|y| (SHADOW as u32..(across as u32 - SHADOW as u32)).map(move |x| (x, y)))
                .map(|(x, y)| pix.pixel(x, y).unwrap()).collect::<Vec<_>>()
        };
        let (close_rest, settings_rest) = (row(&mut ui, close), row(&mut ui, settings));
        ui.input(&Input::PointerMove { x, y: close }, now);
        assert_ne!(row(&mut ui, close), close_rest, "Close is not lit under the pointer");
        ui.input(&Input::PointerMove { x, y: settings }, now);
        assert_ne!(row(&mut ui, settings), settings_rest, "Settings is not lit the moment the pointer reaches it");
        assert_eq!(row(&mut ui, close), close_rest, "Close is still lit after the pointer left it");
    }

    #[test]
    #[ignore]
    fn shoot_bubble_menu() {
        let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/menu-pics".into()));
        std::fs::create_dir_all(&out).unwrap();
        for (n, (items, closable)) in menus().into_iter().enumerate() {
            let across = width(&items, closable);
            let tall = height(&items, closable, across);
            let lines = items.len() + usize::from(closable) + 1;
            for scale in [1.25, 1.5, 2.0] {
                let pix = menu_look::drawn::whole("the bubble's menu", card(&items, 0, closable), lines, (across, tall), scale, true);
                menu_look::drawn::on_page(&pix).save_png(out.join(format!("bubble-{n}-at-{scale}.png"))).unwrap();
            }
        }
    }
}
