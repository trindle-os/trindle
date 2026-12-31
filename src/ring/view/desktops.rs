//! Desktops in the ring.

use std::rc::Rc;

use crate::common::desktops::ICON;
use crate::ring::menu_button;
use crate::ring::ctx::{msg, Msg};
use crate::ring::windows::{Handle, Windows};
use crate::toolkit::t;
use crate::toolkit::text::Style;
use crate::toolkit::widget::{button, row, Length, Node};

use super::Face;

pub(super) const DESKTOPS: &str = "desktops";

fn numbered(i: usize, on: bool, tip: String) -> Node<Msg> {
    let digit = (i + 1).to_string();
    button(ICON, tip).on(on).size(menu_button()).face(move |canvas, r, ink, pen| {
        let l = pen.fonts.layout(&digit, &Style::new(r.h * 0.9), None);
        pen.fonts.draw(canvas, &l, r.x + (r.w - l.width) / 2.0, r.y + (r.h - l.height) / 2.0, ink);
    })
}

fn numbers(count: usize, marked: usize, tip: impl Fn(usize, bool) -> String, act: impl Fn(usize) -> Msg) -> Node<Msg> {
    row((0..count).map(|i| numbered(i, i == marked, tip(i, i == marked)).on_press(act(i))).collect()).gap(crate::ring::menu_look::group_gap())
}

fn desktops_card(ws: &Windows) -> Node<Msg> {
    let (count, showing) = ws.desktops();
    numbers(count, showing, |i, _| t!("ring-desktop-go", n = i + 1).to_string(), |i| msg(move |f| f.go_to_desktop(i))).width(Length::Shrink).padding(crate::ring::menu_look::edge())
}

fn desktops_button_of(count: usize, showing: usize, size: f32, press: impl FnOnce() -> Msg) -> Option<Node<Msg>> {
    (count > 1).then(|| button(ICON, t!("ring-desktops", n = showing + 1, count = count)).size(size).on_press(press()))
}

pub(super) fn move_row_of(count: usize, own: usize, act: impl Fn(usize) -> Msg) -> Option<Node<Msg>> {
    let tip = |i: usize, own: bool| if own { t!("ring-window-on-desktop", n = i + 1) } else { t!("ring-window-move-desktop", n = i + 1) }.to_string();
    (count > 1).then(|| numbers(count, own, tip, act))
}

impl Face {
    pub(super) fn desktops_button(&self, size: f32) -> Option<Node<Msg>> {
        let ws = self.windows.clone()?;
        let (count, showing) = ws.desktops();
        desktops_button_of(count, showing, size, || msg(move |f| {
            let ws = ws.clone();
            f.show_beside(DESKTOPS, Rc::new(move || desktops_card(&ws)));
        }))
    }

    pub(super) fn desktops_tip(&self) -> Option<String> {
        let (count, showing) = self.windows.as_ref()?.desktops();
        (count > 1).then(|| t!("ring-desktops", n = showing + 1, count = count).to_string())
    }

    pub(super) fn desktops_beside(&mut self, x: f32, w: f32) {
        if let Some(ws) = self.windows.clone() {
            self.beside = Some((DESKTOPS.to_string(), [x, 0.0, w, 0.0], Rc::new(move || desktops_card(&ws))));
        }
    }

    fn go_to_desktop(&mut self, index: usize) {
        if let Some(ws) = self.windows.clone() {
            ws.go_to_desktop(index);
        }
        self.close_beside();
        self.close();
    }

    pub(super) fn move_row(&self, h: &Handle) -> Option<Node<Msg>> {
        let ws = self.windows.as_ref()?;
        let (count, _) = ws.desktops();
        let win = ws.windows().into_iter().find(|w| &w.handle == h)?;
        move_row_of(count, win.desktop, |i| {
            let h = h.clone();
            msg(move |f| f.move_window(&h, i))
        })
    }

    fn move_window(&mut self, h: &Handle, index: usize) {
        let Some(ws) = self.windows.clone() else { return };
        if let Some(w) = ws.windows().into_iter().find(|w| &w.handle == h) {
            ws.move_to_desktop(&w, index);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_button_and_the_menus_row_show_only_with_more_than_one_desktop() {
        assert!(desktops_button_of(1, 0, 32.0, Msg::idle).is_none());
        assert!(move_row_of(1, 0, |_| Msg::idle()).is_none());
        let b = desktops_button_of(4, 1, 32.0, Msg::idle).expect("a button with four desktops");
        assert_eq!(b.buttons(), vec![(t!("ring-desktops", n = 2, count = 4).to_string(), true)]);
    }

    #[test]
    fn the_menus_row_has_a_button_for_each_desktop_and_names_the_windows_own() {
        let row = move_row_of(3, 2, |_| Msg::idle()).expect("a row with three desktops");
        let tips: Vec<String> = row.buttons().into_iter().map(|(t, _)| t).collect();
        assert_eq!(tips, vec![t!("ring-window-move-desktop", n = 1).to_string(), t!("ring-window-move-desktop", n = 2).to_string(),
                              t!("ring-window-on-desktop", n = 3).to_string()]);
    }
}
