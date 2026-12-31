//! The ring as a toolkit `App`.

use crate::ring::{kept, notice};
use crate::ring::ctx::{msg, Msg};
use crate::ring::layout::{button_size, CENTRE};
use crate::ring::notice::Line;
use crate::toolkit::input::{Input, Keysym, Typing};
use crate::toolkit::theme::Theme;
use crate::toolkit::ui::App;
use crate::toolkit::widget::{card, layers, Length, Node, placed, Rect};

use super::{ALL, Face, REFUSED_SECONDS};
use super::floats::Float;
use super::app_tile::app_button;
use super::arrange::{less_word, quick_side};
use super::middle::FINDING;
use super::paint::disc;
use super::power::power_closed;

pub(super) fn look() -> Theme {
    Theme::chosen()
}

impl App for Face {
    type Msg = Msg;

    fn update(&mut self, m: Msg) {
        self.watching(|f| (m.0)(f));
        self.settle_popup();
    }

    fn unchanged(&self, m: &Msg) -> bool {
        m.is_moot(self)
    }

    fn pressed(&mut self, p: Rect) {
        self.pressed_at = [p.x, p.y, p.w, p.h];
        if self.bar.strip {
            return self.strip_pressed(p);
        }
        super::bar::note_press(p.x, p.w);
    }

    fn blend(&self) -> Option<(u64, f32)> {
        Some((self.level_turn, self.level_k))
    }

    fn resized(&mut self, w: f32, h: f32) -> bool {
        let size = (w as f64, h as f64);
        if size == self.size || w < 1.0 || h < 1.0 {
            return false;
        }
        self.size = size;
        self.relayout();
        true
    }

    fn intercept(&self, input: &Input, keys: bool) -> Option<Msg> {
        self.pointer_heard(input);
        if self.bar.strip {
            let escape = matches!(input, Input::Key { sym: Keysym::Escape, .. }) && self.bar.keys_held;
            return escape.then(|| msg(|f| {
                f.bar.keys_held = false;
                f.ctx.tell(crate::ring::ctx::Do::BarKeys(false));
            }));
        }
        if matches!(input, Input::Key { sym: Keysym::Escape, .. }) {
            return Some(msg(|f| f.escape()));
        }
        if let Input::Key { sym, mods, repeat: false, .. } = input {
            if self.list_keys.as_ref().is_some_and(|c| crate::common::key_list::pressed(c, *sym, *mods)) {
                return Some(msg(|f| f.toggle_shortcuts(true)));
            }
        }
        if self.power && matches!(input, Input::Key { .. }) && !kept::own_press() {
            return Some(msg(|f| {
                f.show_power(false);
                f.say(power_closed(), REFUSED_SECONDS);
            }));
        }
        if self.quick.is_open() || self.power || self.menu.is_some() {
            return None;
        }
        self.typed_key(input, keys)
    }

    fn typing(&self) -> Option<Typing> {
        if self.bar.popup {
            return self.bar_typing();
        }
        if self.level != ALL || self.quick.is_open() || self.power || self.menu.is_some() {
            return None;
        }
        let (w, h) = (self.size.0 as i32, self.size.1 as i32);
        let (fw, fh) = (FINDING.0 as i32, FINDING.1 as i32);
        Some(Typing { id: "ring-find".into(), text: self.typed.clone(), caret: self.typed.len(), anchor: self.typed.len(),
                      area: ((w - fw) / 2, (h - fh) / 2, fw, fh), secret: false, purpose: Default::default() })
    }

    fn view(&self) -> Node<Msg> {
        if self.bar.strip {
            return self.bar_view();
        }
        if self.bar.popup {
            return self.popup_view();
        }
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        if !round_ring_drawn(self.bar.popup, crate::ring::bar::popups_only()) {
            return layers(Vec::new()).width(Length::Fixed(w)).height(Length::Fixed(h));
        }
        if let Some(ws) = &self.windows {
            ws.forget_closes();
        }
        let open = self.open_ring();
        let pointed = self.middle_picture(open.as_ref().map(|o| o.1.as_slice()));
        let hiding = pointed.is_some();
        let mut all_layers = vec![self.backdrop(hiding)];
        if self.listening {
            all_layers.push(in_middle(super::paint::listening_rings(self.listening_since)));
        }
        if let Some((ring, wins)) = &open {
            all_layers.extend(self.windows_ring(ring, wins));
        }
        let (cover, mid) = (self.covered(), (w / 2.0, h / 2.0));
        let mut under = vec![(mid, in_middle(pointed.unwrap_or_else(|| self.centre())))];
        self.app_layers(&mut under);
        if !hiding {
            under.push((mid, self.segment(mid.0, mid.1)));
            under.extend(self.top_segment(mid.0, mid.1).map(|n| (mid, n)));
        }
        all_layers.extend(uncovered(cover, mid, under));
        self.faded_in(Float::Middle, &mut all_layers);
        self.menu_layers(&mut all_layers);
        self.faded_in(Float::Power, &mut all_layers);
        all_layers.extend(self.floats_going((w, h)));
        all_layers.extend(self.words_layers());
        layers(all_layers).width(Length::Fixed(w)).height(Length::Fixed(h)).spoken("trindle-ring")
    }
}

pub(super) fn round_ring_drawn(popup: bool, popups_only: bool) -> bool {
    !popup && !popups_only
}

pub(super) const MIDDLE_COVER: f32 = (CENTRE + 2.0) as f32;

pub(super) fn uncovered<N>(cover: Option<f32>, mid: (f32, f32), under: Vec<((f32, f32), N)>) -> impl Iterator<Item = N> {
    under.into_iter().filter(move |((x, y), _)| cover.is_none_or(|r| (x - mid.0).hypot(y - mid.1) >= r)).map(|(_, n)| n)
}

fn in_middle(n: Node<Msg>) -> Node<Msg> {
    placed(n, |(w, h), (aw, ah)| ((aw - w) / 2.0, (ah - h) / 2.0))
}

const BESIDE_GAP: f32 = 8.0;

pub(super) fn beside_at(r: [f32; 4], (mw, mh): (f32, f32), (aw, ah): (f32, f32)) -> (f32, f32) {
    let (right, left) = (r[0] + r[2] + BESIDE_GAP, r[0] - BESIDE_GAP - mw);
    let x = if right + mw + BESIDE_GAP <= aw {
        right
    } else if left >= BESIDE_GAP {
        left
    } else {
        (aw - mw - BESIDE_GAP).max(BESIDE_GAP)
    };
    (x, r[1].min(ah - mh - BESIDE_GAP).max(BESIDE_GAP))
}

pub(super) fn beside(n: Node<Msg>, r: [f32; 4]) -> Node<Msg> {
    placed(n, move |menu, area| {
        let at = beside_at(r, menu, area);
        MENU_PLACE.with(|p| p.set([at.0, at.1, menu.0, menu.1]));
        at
    })
}

thread_local! {
    static MENU_PLACE: std::cell::Cell<[f32; 4]> = const { std::cell::Cell::new([0.0; 4]) };
}

pub(super) fn menu_place() -> [f32; 4] {
    MENU_PLACE.with(|p| p.get())
}

pub(super) fn from_a_tile(r: [f32; 4]) -> bool {
    r[3] > 0.0
}

pub(super) fn first_match<M>(tile: Node<M>, best: bool, turn: u32) -> Node<M> {
    if best { tile.grab(turn) } else { tile }
}

impl Face {
    fn typed_key(&self, input: &Input, keys: bool) -> Option<Msg> {
        let finding = self.level == ALL;
        match input {
            Input::Composed { commit, .. } if finding && !commit.is_empty() => {
                let more = commit.clone();
                Some(msg(move |f| f.type_more(&more)))
            }
            Input::Key { sym, text, mods, .. } => {
                if mods.alt || mods.logo {
                    return None;
                }
                if !finding {
                    if mods.ctrl {
                        return None;
                    }
                    let c = text.as_ref().and_then(|t| t.chars().next()).filter(|c| c.is_alphanumeric())?;
                    return Some(msg(move |f| {
                        f.set_level(ALL);
                        f.typed_in = true;
                        f.set_typed(c.to_string());
                    }));
                }
                match *sym {
                    Keysym::BackSpace if mods.ctrl => Some(msg(|f| f.take_back(less_word(&f.typed)))),
                    Keysym::BackSpace => Some(msg(|f| {
                        let mut t = f.typed.clone();
                        t.pop();
                        f.take_back(t);
                    })),
                    Keysym::Return | Keysym::KP_Enter | Keysym::space if keys => None,
                    Keysym::Return | Keysym::KP_Enter => Some(msg(|f| if let Some(i) = f.best_match { f.activate(i) })),
                    Keysym::space if self.typed.is_empty() => None,
                    _ if mods.ctrl => None,
                    _ => {
                        let t = text.as_ref().filter(|t| !t.is_empty() && !t.chars().any(char::is_control))?.clone();
                        Some(msg(move |f| f.type_more(&t)))
                    }
                }
            }
            _ => None,
        }
    }

    fn app_layers(&self, out: &mut Vec<((f32, f32), Node<Msg>)>) {
        let lay = &self.lay;
        let names = self.all();
        let best = self.best_match;
        for p in lay.placed.iter() {
            let (bw, bh) = button_size(lay.icon, lay.names);
            let at = [p.x as f32 - bw as f32 / 2.0, p.y as f32 - bh as f32 / 2.0, bw as f32, bh as f32];
            let Some(app) = names.get(p.item) else { continue };
            let node = app_button(app, p.item, lay.icon, lay.names, Some(p.item) == best, Some(p.item) == self.hover_app, at, self.ink_of(&app.id));
            let node = first_match(node, Some(p.item) == best && self.searching(), self.typed_turn);
            out.push(((p.x as f32, p.y as f32), placed(node, move |_, _| (at[0], at[1]))));
        }
    }

    pub(super) fn covered(&self) -> Option<f32> {
        if self.power || self.quick.is_tray() {
            Some(MIDDLE_COVER / 2.0)
        } else if self.quick.is_open() {
            Some(quick_side(self.lay.disc_radius) as f32 / 2.0)
        } else {
            None
        }
    }

    fn quick_layers(&self, out: &mut Vec<Node<Msg>>) {
        if self.quick.is_tray() {
            out.push(in_middle(disc(MIDDLE_COVER, |t| t.raised)));
            out.push(in_middle(super::middle::tray_cover()));
        } else if self.quick.is_open() {
            let q = quick_side(self.lay.disc_radius) as f32;
            out.push(in_middle(disc(q, |t| t.raised)));
            out.push(in_middle(self.quick.view()));
        }
    }

    pub(super) fn float_layers(&self, which: Float) -> Vec<Node<Msg>> {
        let mut out = Vec::new();
        match which {
            Float::Middle => self.quick_layers(&mut out),
            Float::Power if self.power => {
                out.push(in_middle(disc(MIDDLE_COVER, |t| t.raised)));
                out.push(in_middle(self.power_cover()));
            }
            Float::Beside => if let Some((_, r, make)) = &self.beside {
                out.push(if self.bar.popup {
                    super::bar::tab_rising(make(), None, self.bar.anchor, self.bar.slide)
                } else {
                    beside(card(make()).width(Length::Shrink).snug().floats(), *r)
                });
            },
            Float::WindowMenu => if let Some((h, r)) = self.win_menu.clone() {
                let card = self.window_menu_card(&h).floats();
                out.push(if self.bar.popup { super::bar::over_button(card, self.bar.anchor) } else { beside(card, r) });
            },
            Float::AppMenu => if let Some((i, _, r)) = self.menu {
                let card = self.menu_card(i).floats();
                out.push(if self.bar.popup && !from_a_tile(r) { super::bar::over_button(card, self.bar.anchor) } else { beside(card, r) });
            },
            Float::Power => {}
        }
        out
    }

    fn faded_in(&self, which: Float, out: &mut Vec<Node<Msg>>) {
        let seen = self.seen(which);
        out.extend(self.float_layers(which).into_iter().map(|n| if seen < 1.0 { n.opacity(seen) } else { n }));
    }

    pub(super) fn menus_over(&self, out: &mut Vec<Node<Msg>>) {
        self.menu_layers(out);
    }

    fn menu_layers(&self, out: &mut Vec<Node<Msg>>) {
        for which in [Float::Beside, Float::WindowMenu, Float::AppMenu] {
            self.faded_in(which, out);
        }
    }

    fn words_layers(&self) -> Vec<Node<Msg>> {
        let mut lines = Vec::new();
        if let Some(said) = self.said {
            lines.push(Line::problem(said.words()));
        }
        if let Some(words) = self.words.clone() {
            lines.push(Line::new(words));
        }
        notice::words_outside(&lines, (self.size.0 as f32, self.size.1 as f32), self.lay.outer_radius as f32)
    }
}

#[cfg(test)]
mod placing_tests {
    use super::{beside_at, from_a_tile, BESIDE_GAP};

    #[test]
    fn an_apps_menu_opens_beside_its_tile_never_over_it_and_never_off_the_area() {
        let (area, menu) = ((1280.0, 800.0), (190.0, 120.0));
        let tile = [180.0, 420.0, 150.0, 110.0];
        assert_eq!(beside_at(tile, menu, area), (tile[0] + tile[2] + BESIDE_GAP, tile[1]), "just right of it, level with its top");
        for col in 0..8 {
            for row in 0..7 {
                let r = [col as f32 * 160.0, row as f32 * 115.0, 150.0, 110.0];
                let (x, y) = beside_at(r, menu, area);
                assert!(x >= BESIDE_GAP && y >= BESIDE_GAP && x + menu.0 <= area.0 - BESIDE_GAP + 0.01 && y + menu.1 <= area.1 - BESIDE_GAP + 0.01, "{r:?} -> {x} {y}");
                let beside = x >= r[0] + r[2] || x + menu.0 <= r[0];
                assert!(beside, "the menu covers its own tile {r:?} at {x}");
                let near = (x - (r[0] + r[2])).abs() <= BESIDE_GAP + 0.01 || (r[0] - (x + menu.0)).abs() <= BESIDE_GAP + 0.01;
                assert!(near, "the menu is not touching distance from {r:?}: {x}");
            }
        }
        let (x, _) = beside_at([500.0, 10.0, 150.0, 110.0], (900.0, 100.0), area);
        assert!(x >= BESIDE_GAP && x + 900.0 <= area.0);
    }

    #[test]
    fn every_app_menu_is_opened_with_a_real_place() {
        assert!(from_a_tile([10.0, 20.0, 150.0, 110.0]) && !from_a_tile([10.0, 0.0, 48.0, 0.0]));
        let mut callers = 0;
        for (file, code) in [("app_tile.rs", include_str!("app_tile.rs")), ("bar.rs", include_str!("bar.rs"))] {
            for line in code.lines().filter(|l| l.contains("open_menu(i, ")) {
                callers += 1;
                let ok = line.contains("open_menu(i, at)") && file == "app_tile.rs"
                    || line.contains("on_menu_request_at(move |place| msg(move |f| f.open_menu(i, place)))")
                    || line.contains("look, msg(move |f| f.activate(i)), move |place| msg(move |f| f.open_menu(i, place)), Some((token, shift)))")
                    || line.contains("open_menu(i, [x, 0.0, w, 0.0])");
                assert!(ok, "{file}: {line}");
            }
        }
        assert!(callers >= 4, "only {callers} callers found: the reader no longer finds them");
        let bar = include_str!("bar.rs");
        let tile = bar.split("fn menu_tile(").nth(1).and_then(|c| c.split("\n    }\n").next()).expect("the bar's tile");
        assert!(tile.contains("Pointer::Menu(..) => Msg::idle()"), "a right click would open the menu twice");
        let layers = include_str!("app.rs").split("fn float_layers(").nth(1).and_then(|c| c.split("\n    }\n").next()).expect("the layers");
        assert!(layers.contains("if self.bar.popup && !from_a_tile(r) { super::bar::over_button(card, self.bar.anchor) } else { beside(card, r) }"));
    }

    #[test]
    fn with_the_bar_chosen_the_round_ring_is_never_drawn_by_any_path() {
        assert!(super::round_ring_drawn(false, false), "with the ring chosen it is drawn");
        assert!(!super::round_ring_drawn(false, true), "with the bar chosen it is not, even with no pop-up out");
        assert!(!super::round_ring_drawn(true, false) && !super::round_ring_drawn(true, true), "a pop-up is drawn instead");
        let code = crate::common::source::code(include_str!("app.rs"));
        let view = &code[code.find("fn view(&self)").unwrap()..];
        let view = &view[..view.find("\n    }\n").unwrap()];
        let guard = view.find("round_ring_drawn(self.bar.popup, crate::ring::bar::popups_only())").expect("the guard");
        for part in ["self.open_ring()", "self.backdrop(", "self.centre()", "self.segment(", "self.faded_in(", "self.words_layers()"] {
            assert!(view.find(part).is_some_and(|at| at > guard), "{part} is made before the guard");
        }
        let panel = crate::common::source::code(include_str!("panel.rs"));
        assert_eq!(panel.matches("Shown::open(").count(), 1, "the ring panel is the only window these open");
        assert!(panel.contains("Shown::open(&self.ctx.lp, &self.ctx.display, kind, (w as u32, h as u32), face)"), "and it shows a Face");
        for opener in ["pub fn open_fresh(", "pub fn status(", "pub fn over(", "pub fn menu_button(", "pub fn show_words(",
                       "pub fn show_note(", "pub fn show_power_choice(", "pub fn toggle_shortcuts(", "pub fn show_all("] {
            assert!(panel.contains(opener), "{opener} is one of the ways in, and goes through that panel");
        }
    }
}
