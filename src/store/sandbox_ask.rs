//! The question a program that did not open in its sandbox brings up.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use super::question_turn;
use crate::common::over_screen;
use crate::settings::ui::app_icon;
use crate::toolkit::event::Loop;
use crate::toolkit::t;
use crate::toolkit::ui::{App, Shown};
use crate::toolkit::widget::{column, headline, label, note, row, space, word_button, Length, Node, Tone};
use crate::toolkit::window::{Edges, Keys, Kind, Layer, Panel};

const NAME_MOST: usize = 60;
pub(super) const WIDTH: u32 = 560;
pub(super) const ICON: f32 = 48.0;
const SETTLES: Duration = Duration::from_millis(500);

#[derive(Clone, Debug, Default)]
pub struct About {
    pub name: String,
    pub what: String,
    pub icons: Vec<String>,
    pub flathub: bool,
}

pub fn one_line(text: &str) -> String {
    let unseen = |c: char| c.is_control() || matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
        | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e007f}');
    let seen: String = text.chars().map(|c| if c.is_whitespace() { ' ' } else { c }).filter(|c| !unseen(*c)).collect();
    let words = seen.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    match words.char_indices().nth(NAME_MOST) {
        Some((at, _)) => format!("{}\u{2026}", words[..at].trim_end()),
        None => words,
    }
}

#[derive(Clone)]
pub enum Msg {
    Yes,
    No,
}

type Keep = Rc<dyn Fn() -> Result<(), String>>;

pub struct Ask {
    about: About,
    keep: Keep,
    yes: Rc<Cell<bool>>,
    early: Rc<Cell<bool>>,
    failed: String,
    events: Loop,
}

impl App for Ask {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        if matches!(msg, Msg::Yes) {
            if self.early.get() {
                return;
            }
            if let Err(why) = (self.keep)() {
                self.failed = why;
                return;
            }
            self.yes.set(true);
        }
        self.events.quit();
    }

    fn view(&self) -> Node<Msg> {
        view_of(&self.about, &self.failed)
    }
}

pub fn view_of(about: &About, failed: &str) -> Node<Msg> {
    let name = one_line(&about.name);
    let title = column(vec![headline(t!("store-sandbox-did-not-open", app = &name)), note(one_line(&about.what))]).gap(4.0).width(Length::Fill);
    let mut items = vec![
        row(vec![app_icon(about.icons.clone(), ICON), title]).gap(16.0).centred(),
    ];
    items.extend(if about.flathub {
        [label(t!("store-sandbox-flathub-can", app = &name)), label(t!("store-sandbox-flathub-may-not", app = &name)), headline(t!("store-sandbox-flathub-allow"))]
    } else {
        [label(t!("store-sandbox-off-can", app = &name)), label(t!("store-sandbox-on-may-not", app = &name)), headline(t!("store-sandbox-turn-off"))]
    });
    let said = if failed.is_empty() { space() } else { label(failed.to_string()).tone(Tone::Problem).width(Length::Fill) };
    items.push(row(vec![said, word_button(t!("store-sandbox-no")).on_press(Msg::No), word_button(t!("store-sandbox-yes")).on_press(Msg::Yes)]).gap(12.0).centred());
    over_screen::framed(column(items).gap(16.0)).on_escape(Msg::No)
}

pub(super) fn put<A: App + 'static>(events: &Loop, app: impl FnOnce(Rc<Cell<bool>>) -> A, out: impl FnOnce(&Rc<Shown<A>>)) -> Option<()>
where
    A::Msg: Clone + 'static,
{
    let gone = events.clone();
    let Some(display) = crate::common::screen::connect(events, move || gone.quit()) else {
        eprintln!("trindle-boxed: no screen to ask on");
        return None;
    };
    let shape = Kind::Panel(Panel {
        layer: Layer::Overlay, edges: Edges::NONE, keep: -1, margins: [0; 4], keys: Keys::Always,
        name: "trindle-permissions".into(), screen: None,
    });
    let early = Rc::new(Cell::new(true));
    let shown = Rc::new(over_screen::open(events, &display, shape, WIDTH, app(early.clone()))?);
    let (seen, later) = (Cell::new(false), events.clone());
    shown.on_painted(move |_| if !seen.replace(true) {
        let early = early.clone();
        later.after(SETTLES, move || early.set(false));
    });
    out(&shown);
    let quit = events.clone();
    shown.window.on_close(move || quit.quit());
    events.run();
    Some(())
}

pub fn ask(about: About, keep: impl Fn() -> Result<(), String> + 'static) -> Option<bool> {
    let _turn = question_turn::take(&question_turn::file(), question_turn::NOT_ANOTHERS)?;
    let (events, yes) = (Loop::new(), Rc::new(Cell::new(false)));
    let make = |early| Ask { about, keep: Rc::new(keep), yes: yes.clone(), early, failed: String::new(), events: events.clone() };
    put(&events, make, |_| ())?;
    Some(yes.get())
}

#[cfg(test)]
#[path = "sandbox_ask_tests.rs"]
mod tests;
