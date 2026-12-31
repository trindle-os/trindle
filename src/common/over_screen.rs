//! The frame of every small window Trindle puts over the screen to ask or tell something.

use std::rc::Rc;

use crate::toolkit::event::Loop;
use crate::toolkit::theme::{sheet, Theme};
use crate::toolkit::ui::{App, Shown, Ui};
use crate::toolkit::widget::{card, column, Length, Node};
use crate::toolkit::window::{Display, Kind};

pub fn margin() -> f32 {
    2.0 * sheet().gaps.large
}

pub fn window_width(wide: u32) -> u32 {
    wide + (2.0 * margin()).ceil() as u32
}

pub fn room(wide: u32, beside: f32) -> f32 {
    (wide as f32 - 2.0 * sheet().card_padding - beside - 2.0).max(1.0)
}

pub fn framed<M>(inside: Node<M>) -> Node<M> {
    let fill = |n: Node<M>| n.width(Length::Fill).height(Length::Fill);
    fill(column(vec![fill(card(fill(inside)).floats())]).padding(margin()))
}

pub fn kept<M>(words: Option<Node<M>>, tall: f32) -> Node<M> {
    column(words.into_iter().collect()).width(Length::Fill).height(Length::Fixed(tall))
}

pub fn open<A: App + 'static>(events: &Loop, display: &Rc<Display>, kind: Kind, wide: u32, app: A) -> Option<Shown<A>>
where
    A::Msg: Clone + 'static,
{
    let shown = Shown::open(events, display, kind, (window_width(wide), 1), app)?;
    shown.see_through();
    shown.fit();
    Some(shown)
}

pub fn open_list<A: App + 'static>(events: &Loop, display: &Rc<Display>, kind: Kind, wide: u32, lines: usize, app: A) -> Option<Shown<A>>
where
    A::Msg: Clone + 'static,
{
    let across = window_width(wide);
    let tall = list_tall(&Ui::new(app.view(), Theme::chosen()), across, lines);
    let shown = Shown::open(events, display, kind, (across, 1), app)?;
    shown.see_through();
    shown.window.resize((across, shown.window.room_tall().map_or(tall, |most| tall.min(most))));
    Some(shown)
}

const LINE_SPARE: u32 = 3;

pub fn list_tall<M: Clone>(ui: &Ui<M>, across: u32, lines: usize) -> u32 {
    ui.natural_height(across as f32).ceil() as u32 + LINE_SPARE * lines as u32
}
