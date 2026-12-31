//! The cards that come and go over the ring.

use crate::ring::ctx::Msg;
use crate::toolkit::motion;
use crate::toolkit::widget::{layers, Node};

use super::Face;
use super::bar::Leaving;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Float {
    Beside,
    WindowMenu,
    AppMenu,
    Middle,
    Power,
}

const ALL: [Float; 5] = [Float::Beside, Float::WindowMenu, Float::AppMenu, Float::Middle, Float::Power];

#[derive(Default)]
pub struct Floats {
    seen: [f32; 5],
    turns: [u32; 5],
    gone: Vec<(u32, Leaving)>,
    next: u32,
}

impl Floats {
    pub(super) fn new() -> Floats {
        Floats { seen: [1.0; 5], ..Floats::default() }
    }
}

impl Face {
    fn floats_out(&self) -> Vec<Float> {
        ALL.into_iter().filter(|w| self.is_out(*w)).collect()
    }

    fn is_out(&self, which: Float) -> bool {
        match which {
            Float::Beside => self.beside.is_some(),
            Float::WindowMenu => self.win_menu.is_some(),
            Float::AppMenu => self.menu.is_some(),
            Float::Middle => !self.bar.popup && (self.quick.is_tray() || self.quick.is_open()),
            Float::Power => !self.bar.popup && self.power,
        }
    }

    pub(super) fn seen(&self, which: Float) -> f32 {
        self.floats.seen[which as usize]
    }

    pub(super) fn watching(&mut self, f: impl FnOnce(&mut Face)) {
        let before = self.floats_out();
        let pictures: Vec<(Float, Vec<Node<Msg>>)> = before.iter().map(|w| (*w, self.float_layers(*w))).collect();
        f(self);
        let after = self.floats_out();
        for (which, nodes) in pictures {
            if !after.contains(&which) && !nodes.is_empty() {
                self.fade_away(nodes);
            }
        }
        for which in after.into_iter().filter(|w| !before.contains(w)) {
            self.fade_in(which);
        }
    }

    fn fade_in(&mut self, which: Float) {
        let i = which as usize;
        self.floats.turns[i] = self.floats.turns[i].wrapping_add(1);
        self.floats.seen[i] = 0.0;
        let (turn, ctx) = (self.floats.turns[i], self.ctx.clone());
        let _ = motion::fade(&self.ctx.lp, move |k| ctx.face(move |f| if f.floats.turns[i] == turn { f.floats.seen[i] = k }), || {});
    }

    fn fade_away(&mut self, nodes: Vec<Node<Msg>>) {
        let id = self.floats.next;
        self.floats.next = id.wrapping_add(1);
        self.floats.gone.push((id, Leaving::of(layers(nodes))));
        let (step, done) = (self.ctx.clone(), self.ctx.clone());
        let _ = motion::fade(&self.ctx.lp, move |k| step.face(move |f| {
            if let Some((_, l)) = f.floats.gone.iter_mut().find(|(g, _)| *g == id) {
                l.sunk = k;
            }
        }), move || done.face(move |f| f.floats.gone.retain(|(g, _)| *g != id)));
    }

    pub(super) fn floats_going(&self, (w, h): (f32, f32)) -> Vec<Node<Msg>> {
        self.floats.gone.iter().map(|(_, l)| super::bar::leaving_node(l.clone(), (w, h), false)).collect()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_card_over_the_ring_comes_and_goes_through_one_watch() {
        let panel = crate::common::source::code(include_str!("panel.rs"));
        for change in ["pub fn change(", "pub fn change_if("] {
            let body = &panel[panel.find(change).unwrap()..];
            assert!(body[..body.find("\n    }\n").unwrap()].contains("watching("), "{change} watches the cards");
        }
        let app = crate::common::source::code(include_str!("app.rs"));
        let update = &app[app.find("fn update(").unwrap()..];
        assert!(update[..update.find("\n    }\n").unwrap()].contains("watching("), "so does every message");
        let layers = &app[app.find("fn float_layers(").unwrap()..];
        let layers = &layers[..layers.find("\n    }\n").unwrap()];
        for float in ["Float::Beside", "Float::WindowMenu", "Float::AppMenu", "Float::Middle", "Float::Power"] {
            assert!(layers.contains(float), "{float} is drawn through the one place that fades it");
        }
    }
}
