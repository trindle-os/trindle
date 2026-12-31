//! The question an app in a box brings up when it wants to record.

use std::cell::Cell;
use std::rc::Rc;

use crate::common::{over_screen, widest};
use crate::settings::ui::app_icon;
use crate::toolkit::event::Loop;
use crate::toolkit::t;
use crate::toolkit::ui::App;
use crate::toolkit::widget::{column, headline, note, row, space, word_button, Length, Node};
use super::pulse_guard::{Answer, WAIT};
use super::sandbox_ask::{self, one_line, ICON};

const GAP: f32 = 16.0;

#[derive(Clone)]
pub enum Msg {
    Say(Answer),
}

pub struct Ask {
    name: String,
    icons: Vec<String>,
    said: Rc<Cell<Answer>>,
    early: Rc<Cell<bool>>,
    late: bool,
    keeps: bool,
    events: Loop,
}

impl App for Ask {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        let Msg::Say(answer) = msg;
        if self.early.get() && answer != Answer::No {
            return;
        }
        self.said.set(answer);
        self.events.quit();
    }

    fn view(&self) -> Node<Msg> {
        view_of(&self.name, &self.icons, self.late, self.keeps)
    }
}

pub fn view_of(name: &str, icons: &[String], late: bool, keeps: bool) -> Node<Msg> {
    let name = one_line(name);
    let gone = t!("store-mic-late", app = &name);
    let tall = widest::note_tall(&gone, over_screen::room(sandbox_ask::WIDTH, ICON + GAP));
    let later = over_screen::kept(late.then(|| note(gone)), tall);
    let title = vec![headline(t!("store-mic-asks", app = &name)), later];
    let button = |words: &str, answer| word_button(words).on_press(Msg::Say(answer));
    let mut said = vec![space(), button(t!("store-sandbox-no"), Answer::No), button(t!("store-mic-allow"), Answer::Allow)];
    if keeps {
        said.insert(1, button(t!("store-mic-never"), Answer::Never));
        said.push(button(t!("store-mic-always"), Answer::Always));
    }
    let answers = row(said).gap(12.0).centred();
    over_screen::framed(column(vec![
        row(vec![app_icon(icons.to_vec(), ICON), column(title).gap(4.0).width(Length::Fill)]).gap(GAP).centred(),
        answers,
    ]).gap(GAP)).on_escape(Msg::Say(Answer::No))
}

pub fn ask(name: &str, icons: &[String], keeps: bool) -> Answer {
    let (events, said) = (Loop::new(), Rc::new(Cell::new(Answer::No)));
    let make = |early| Ask { name: name.to_string(), icons: icons.to_vec(), said: said.clone(), early, late: false, keeps, events: events.clone() };
    let late = events.clone();
    let _ = sandbox_ask::put(&events, make, |shown| {
        let shown = Rc::downgrade(shown);
        late.after(WAIT, move || if let Some(shown) = shown.upgrade() {
            shown.change(|a| a.late = true);
        });
    });
    said.get()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asking() -> Ask {
        Ask { name: "Call".into(), icons: vec!["audio-input-microphone-symbolic".into()], said: Rc::new(Cell::new(Answer::No)), early: Rc::default(), late: false, keeps: true, events: Loop::new() }
    }

    #[test]
    fn the_microphone_question_draws_only_pairs_the_table_holds() {
        use crate::toolkit::theme::{drawn, Theme};
        drawn::none(drawn::in_every_look("the microphone question", 8, || {
            for (state, late) in [("asked", false), ("no longer waiting", true)] {
                drawn::window(state, view_of("Call", &[], late, true), Theme::chosen(), (over_screen::window_width(sandbox_ask::WIDTH), 280), true);
            }
        }));
    }

    #[test]
    fn it_has_the_four_answers_and_nothing_is_chosen_already() {
        let a = asking();
        assert_eq!(a.view().buttons().into_iter().map(|(tip, _)| tip).collect::<Vec<_>>(),
                   [t!("store-mic-never"), t!("store-sandbox-no"), t!("store-mic-allow"), t!("store-mic-always")]);
        assert_eq!(a.said.get(), Answer::No);
        assert!(!a.view().said().join("\n").contains("stopped waiting"));
        assert!(view_of("Call", &[], true, true).said().join("\n").contains("stopped waiting"));
    }

    #[test]
    fn where_nothing_can_be_kept_there_are_two_answers() {
        let a = Ask { keeps: false, ..asking() };
        assert_eq!(a.view().buttons().into_iter().map(|(tip, _)| tip).collect::<Vec<_>>(), [t!("store-sandbox-no"), t!("store-mic-allow")]);
    }

    #[test]
    fn only_a_press_after_it_could_be_read_allows() {
        for yes in [Answer::Always, Answer::Allow, Answer::Never] {
            let mut a = asking();
            a.early.set(true);
            a.update(Msg::Say(yes));
            assert_eq!(a.said.get(), Answer::No);
            a.early.set(false);
            a.update(Msg::Say(yes));
            assert_eq!(a.said.get(), yes);
        }
    }

    #[test]
    fn it_is_one_floating_card_and_the_late_words_move_nothing() {
        use crate::common::{cut_window::{moved, unframed}, shipped_languages::{in_language, tags}};
        let mut wrong = Vec::new();
        for tag in tags() {
            in_language(&tag, || for name in ["Call", "A much longer name than most apps have, which is cut in the end"] {
                let view = |late| view_of(name, &[], late, true);
                let wide = over_screen::window_width(sandbox_ask::WIDTH);
                wrong.extend(unframed(|| view(false), wide).into_iter().chain(moved(|| view(false), || view(true), wide)).map(|w| format!("{tag}: {w}")));
            });
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
