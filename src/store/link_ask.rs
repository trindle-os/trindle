//! The question an app in a box brings up when a link of its own would open another program.

use std::cell::Cell;
use std::rc::Rc;

use super::sandbox_ask::{self, one_line, ICON};
use crate::common::over_screen;
use crate::settings::ui::app_icon;
use crate::toolkit::event::Loop;
use crate::toolkit::t;
use crate::toolkit::ui::App;
use crate::toolkit::widget::{column, headline, row, space, word_button, Length, Node};

const GAP: f32 = 16.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Msg {
    Open,
    No,
}

pub struct Ask {
    name: String,
    icons: Vec<String>,
    opener: String,
    yes: Rc<Cell<bool>>,
    early: Rc<Cell<bool>>,
    events: Loop,
}

impl App for Ask {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        if msg == Msg::Open {
            if self.early.get() {
                return;
            }
            self.yes.set(true);
        }
        self.events.quit();
    }

    fn view(&self) -> Node<Msg> {
        view_of(&self.name, &self.icons, &self.opener)
    }
}

pub fn view_of(name: &str, icons: &[String], opener: &str) -> Node<Msg> {
    let title = headline(t!("store-link-asks", app = one_line(name), opener = one_line(opener)));
    let answers = row(vec![space(), word_button(t!("store-sandbox-no")).on_press(Msg::No), word_button(t!("store-link-open")).on_press(Msg::Open)]).gap(12.0).centred();
    over_screen::framed(column(vec![
        row(vec![app_icon(icons.to_vec(), ICON), column(vec![title]).width(Length::Fill)]).gap(GAP).centred(),
        answers,
    ]).gap(GAP)).on_escape(Msg::No)
}

pub fn ask(name: &str, icons: &[String], opener: &str) -> bool {
    let (events, yes) = (Loop::new(), Rc::new(Cell::new(false)));
    let make = |early| Ask { name: name.to_string(), icons: icons.to_vec(), opener: opener.to_string(), yes: yes.clone(), early, events: events.clone() };
    let _ = sandbox_ask::put(&events, make, |_| {});
    yes.get()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asking() -> Ask {
        Ask { name: "Chat".into(), icons: Vec::new(), opener: "Meetings".into(), yes: Rc::default(), early: Rc::default(), events: Loop::new() }
    }

    #[test]
    fn the_link_question_draws_only_pairs_the_table_holds() {
        use crate::toolkit::theme::{drawn, Theme};
        drawn::none(drawn::in_every_look("the link question", 3, || {
            drawn::window("asked", view_of("Chat", &[], "Meetings"), Theme::chosen(), (over_screen::window_width(sandbox_ask::WIDTH), 220), true);
        }));
    }

    #[test]
    fn it_opens_only_for_a_press_of_open_after_it_could_be_read() {
        let mut a = asking();
        assert_eq!(a.view().buttons().into_iter().map(|(tip, _)| tip).collect::<Vec<_>>(), [t!("store-sandbox-no"), t!("store-link-open")]);
        a.early.set(true);
        a.update(Msg::Open);
        assert!(!a.yes.get(), "a press meant for what was there before");
        a.early.set(false);
        a.update(Msg::No);
        assert!(!a.yes.get());
        a.update(Msg::Open);
        assert!(a.yes.get());
    }

    #[test]
    fn it_names_both_programs_on_one_floating_card_in_every_language() {
        use crate::common::{cut_window::unframed, shipped_languages::{in_language, tags}};
        let mut wrong = Vec::new();
        for tag in tags() {
            in_language(&tag, || for (name, opener) in [("Chat", "Meetings"), ("A much longer name than most apps have, which is cut in the end", "Another\u{202e} name\nthat is as long as that one is, and is cut as well")] {
                let view = || view_of(name, &[], opener);
                let said = view().said().join("\n");
                if !said.contains(&one_line(name)) || !said.contains(&one_line(opener)) || said.contains('\u{202e}') {
                    wrong.push(format!("{tag}: {said}"));
                }
                wrong.extend(unframed(view, over_screen::window_width(sandbox_ask::WIDTH)).into_iter().map(|w| format!("{tag}: {w}")));
            });
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
