//! The window an AI program's request opens.

use crate::toolkit::t;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use crate::common::over_screen;
use crate::toolkit::event::Loop;
use crate::toolkit::ui::{App, Shown};
use crate::toolkit::widget::{button, card, column, form_label, headline, label, main_action, note, row, section, space, switch, Length, Node, Tone};
use crate::toolkit::window::{Edges, Keys, Kind, Layer, Panel};

#[derive(Clone)]
pub enum Msg {
    ReadOnly(bool),
    Answer(i32),
}

type Given = Rc<RefCell<Option<(i32, Result<(), String>)>>>;

pub struct Ask {
    kind: String,
    text: String,
    read_only: bool,
    code: Rc<Cell<i32>>,
    events: Loop,
    refused: String,
    asking: bool,
    given: Given,
    shown: Rc<RefCell<Weak<Shown<Ask>>>>,
}

impl Ask {
    fn new(kind: &str, text: &str, read_only: bool, code: Rc<Cell<i32>>, events: Loop) -> Ask {
        Ask { kind: kind.into(), text: text.into(), read_only, code, events, refused: String::new(), asking: false, given: Given::default(), shown: Rc::default() }
    }

    fn answered(&mut self) {
        let Some((code, given)) = self.given.borrow_mut().take() else { return };
        self.asking = false;
        match given {
            Ok(()) => self.done(code),
            Err(why) => self.refused = why,
        }
    }

    fn done(&mut self, code: i32) {
        self.code.set(code);
        self.events.quit();
    }
}

pub fn question(kind: &str) -> &'static str {
    if kind == "share" {
        t!("store-fence-ask-share")
    } else {
        t!("store-fence-ask-admin")
    }
}

impl App for Ask {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::ReadOnly(on) => self.read_only = on,
            Msg::Answer(_) if self.asking => {}
            Msg::Answer(code) => {
                let code = if self.kind == "share" && code >= 10 && self.read_only { code + 2 } else { code };
                if code >= 10 {
                    self.asking = true;
                    let (given, shown) = (self.given.clone(), self.shown.clone());
                    let thing = crate::common::password_ask::shown_path(&self.text);
                    crate::common::password_ask::ask_then(crate::common::password_ask::Guard::AiShare, &thing, move |answer| {
                        *given.borrow_mut() = Some((code, answer.map(|_| ())));
                        if let Some(window) = shown.borrow().upgrade() {
                            window.change(|a| a.answered());
                            window.fit();
                        }
                    });
                    return self.answered();
                }
                self.done(code);
            }
        }
    }

    fn view(&self) -> Node<Msg> {
        view_of(&self.kind, &self.text, self.read_only, &self.refused)
    }
}

pub fn view_of(kind: &str, text: &str, read_only: bool, refused: &str) -> Node<Msg> {
    let mut items = vec![section(t!("store-fence-ai-program")), headline(question(kind)), card(column(vec![form_label(text.to_string())]).padding(12.0)).sunk()];
    let mut actions = vec![if refused.is_empty() { space() } else { label(refused.to_string()).tone(Tone::Problem).width(Length::Fill) }];
    if kind == "share" {
        items.push(row(vec![note(t!("store-fence-read-only")), switch(read_only, t!("store-fence-read-only"), Msg::ReadOnly)]).gap(12.0).centred());
        items.push(note(t!("store-fence-sees-next")));
        actions.push(button(crate::common::icons::CLOSE_ICON, t!("store-fence-no")).on_press(Msg::Answer(1)));
        actions.push(button("folder-symbolic", t!("store-fence-share-session")).on_press(Msg::Answer(10)));
        actions.push(main_action(crate::common::no_tick::CONFIRM_ICON, t!("store-fence-share-always")).on_press(Msg::Answer(11)));
    } else {
        actions.push(button(crate::common::icons::CLOSE_ICON, t!("store-fence-dont-allow")).on_press(Msg::Answer(1)));
        actions.push(main_action(crate::common::no_tick::CONFIRM_ICON, t!("store-fence-allow")).on_press(Msg::Answer(0)));
    }
    items.push(row(actions).gap(12.0).centred());
    over_screen::framed(column(items).gap(16.0)).on_escape(Msg::Answer(1))
}

const WIDTH: u32 = 560;

pub fn main(kind: &str, text: &str) -> i32 {
    if kind != "share" && kind != "sudo" {
        return 1;
    }
    let events = Loop::new();
    let gone = events.clone();
    let Some(display) = crate::common::screen::connect(&events, move || gone.quit()) else {
        eprintln!("trindle-boxed: no screen to ask on");
        return 1;
    };
    let shape = Kind::Panel(Panel {
        layer: Layer::Overlay, edges: Edges::NONE, keep: -1, margins: [0; 4], keys: Keys::Always,
        name: "trindle-permissions".into(), screen: None,
    });
    let code = Rc::new(Cell::new(1));
    let ask = Ask::new(kind, text, false, code.clone(), events.clone());
    let wake = ask.shown.clone();
    let Some(shown) = over_screen::open(&events, &display, shape, WIDTH, ask) else { return 1 };
    let shown = Rc::new(shown);
    *wake.borrow_mut() = Rc::downgrade(&shown);
    let quit = events.clone();
    shown.window.on_close(move || quit.quit());
    events.run();
    code.get()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_requests_draw_only_pairs_the_table_holds() {
        use crate::toolkit::theme::{drawn, Theme};
        drawn::none(drawn::in_every_look("an AI program's request", 12, || {
            for (state, kind, text) in [("a folder", "share", "/home/john/Projects/notes"), ("a command", "sudo", "apt install -y gimp")] {
                drawn::window(state, view_of(kind, text, false, ""), Theme::chosen(), (over_screen::window_width(WIDTH), 420), true);
            }
        }));
    }

    #[test]
    fn a_folder_request_has_the_three_answers_and_a_command_has_two() {
        let tips = |kind: &str| view_of(kind, "/home/john/Projects", false, "").buttons().into_iter().map(|(tip, _)| tip).collect::<Vec<_>>();
        assert_eq!(tips("share"), [t!("store-fence-no"), t!("store-fence-share-session"), t!("store-fence-share-always")]);
        assert_eq!(tips("sudo"), [t!("store-fence-dont-allow"), t!("store-fence-allow")]);
        assert!(view_of("share", "/home/john/Projects", false, "").said().iter().any(|w| w.contains("/home/john/Projects")), "the full path is shown");
    }

    #[test]
    fn a_folder_is_shared_only_once_the_password_is_given() {
        use crate::common::password_ask::{self, Guard};
        let events = Loop::new();
        let code = Rc::new(Cell::new(-1));
        let folder = "/home/john/Projects";
        let mut a = Ask::new("share", folder, false, code.clone(), events.clone());
        let ((), asked) = password_ask::refused(|| a.update(Msg::Answer(11)));
        assert_eq!((code.get(), asked), (-1, vec![(Guard::AiShare, folder.to_string())]), "shared with the password box closed");
        assert_eq!(a.refused, "Password not given");
        assert!(a.view().said().iter().any(|w| w == "Password not given"));
        let ((), asked) = password_ask::given(|| a.update(Msg::Answer(1)));
        assert_eq!((code.get(), asked.len()), (1, 0), "No asked for the password");
        let ((), asked) = password_ask::given(|| a.update(Msg::Answer(10)));
        assert_eq!((code.get(), asked.len()), (10, 1));
    }

    #[test]
    fn the_window_keeps_drawing_while_the_password_is_asked() {
        use crate::common::password_ask::{self, Guard};
        let events = Loop::new();
        let code = Rc::new(Cell::new(-1));
        let folder = format!("/home/john/{}/Projects", "deep/".repeat(20));
        let mut a = Ask::new("share", &folder, false, code.clone(), events.clone());
        password_ask::held(|| a.update(Msg::Answer(11)));
        assert_eq!(code.get(), -1, "the window did not wait for the box");
        assert!(a.view().said().iter().any(|w| w.contains("/Projects")), "the window stopped drawing while the box was up");
        a.update(Msg::Answer(1));
        assert_eq!(code.get(), -1, "a press went through while the box was up");
        let asked = password_ask::answered(false);
        assert_eq!(asked, [(Guard::AiShare, password_ask::shown_path(&folder))]);
        a.answered();
        assert_eq!((code.get(), a.refused.as_str()), (-1, "Password not given"));
        password_ask::held(|| a.update(Msg::Answer(10)));
        password_ask::answered(true);
        a.answered();
        assert_eq!(code.get(), 10, "the folder was not shared once the password was given");
    }

    #[test]
    fn a_read_only_choice_changes_the_code_for_a_folder_only() {
        let events = Loop::new();
        for (kind, ro, press, want) in [("share", true, 11, 13), ("share", true, 10, 12), ("share", false, 11, 11), ("share", true, 1, 1), ("sudo", false, 0, 0)] {
            let code = Rc::new(Cell::new(-1));
            let mut a = Ask::new(kind, "x", ro, code.clone(), events.clone());
            a.update(Msg::Answer(press));
            assert_eq!(code.get(), want, "{kind} {ro} {press}");
        }
    }

    #[test]
    fn it_is_one_floating_card_and_a_refusal_moves_nothing() {
        use crate::common::{cut_window::{moved, not_beside, unframed}, shipped_languages::{in_language, tags}};
        let mut wrong = Vec::new();
        for tag in tags() {
            in_language(&tag, || for kind in ["share", "sudo"] {
                let ask = |refused: &str| Ask { refused: refused.into(), ..Ask::new(kind, "/home/john/Projects/notes", false, Rc::default(), Loop::new()) };
                let wide = over_screen::window_width(WIDTH);
                let (not_given, no) = (t!("polkit-ask-not-given"), if kind == "share" { t!("store-fence-no") } else { t!("store-fence-dont-allow") });
                wrong.extend(unframed(|| ask("").view(), wide).into_iter().chain(moved(|| ask("").view(), || ask(not_given).view(), wide))
                    .chain(not_beside(|| ask(not_given).view(), not_given, no, wide)).map(|w| format!("{tag}: {w}")));
            });
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
