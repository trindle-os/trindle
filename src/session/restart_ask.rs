//! `trindle-boxed --restart-ask`.

use crate::toolkit::t;
use std::cell::Cell;
use std::rc::Rc;

use crate::common::over_screen;
use crate::toolkit::event::Loop;
use crate::toolkit::ui::App;
use crate::toolkit::widget::{button, column, headline, main_action, note, row, space, Node};
use crate::toolkit::window::{Edges, Keys, Kind, Layer, Panel};

#[derive(Clone)]
pub enum Msg {
    Restart,
    Cancel,
}

pub struct Ask {
    restart: Rc<Cell<bool>>,
    events: Loop,
}

impl App for Ask {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        self.restart.set(matches!(msg, Msg::Restart));
        self.events.quit();
    }

    fn view(&self) -> Node<Msg> {
        view_of()
    }
}

pub fn view_of() -> Node<Msg> {
    let actions = vec![
        space(),
        button(crate::common::icons::CLOSE_ICON, t!("session-restart-cancel")).on_press(Msg::Cancel),
        main_action(crate::common::icons::RESTART_ICON, t!("session-restart-go")).on_press(Msg::Restart),
    ];
    let items = vec![headline(t!("session-restart-question")), note(t!("session-restart-windows")), row(actions).gap(12.0).centred()];
    over_screen::framed(column(items).gap(16.0)).on_escape(Msg::Cancel)
}

const WIDTH: u32 = 520;

fn lock() -> Option<std::fs::File> {
    use std::os::fd::AsRawFd;
    let path = crate::common::restart::flag()?.with_extension("asking");
    let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(path).ok()?;
    // SAFETY: flock on a file this program holds open.
    (unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0).then_some(file)
}

fn everything() {
    let Some(flag) = crate::common::restart::flag() else { return };
    everything_with(&flag, || { crate::common::restart::end(crate::common::restart::PARTS); }, crate::common::compositor::desktop(),
                    |pid| { crate::common::run::signal_found(pid as libc::pid_t, libc::SIGTERM); });
}

fn everything_with(flag: &std::path::Path, end_parts: impl FnOnce(), compositor: Option<u32>, end_compositor: impl FnOnce(u32)) {
    let _ = std::fs::write(flag, "");
    end_parts();
    match compositor {
        Some(pid) => end_compositor(pid),
        None => { let _ = std::fs::remove_file(flag); }
    }
}

pub fn after_update() -> i32 {
    use crate::common::updating::{begin_waiting, Who};
    let Some(_turn) = begin_waiting(Who::Boxes, std::time::Duration::from_secs(3600)) else { return 0 };
    crate::common::app_theme::write();
    crate::store::loose::give_files_once(&crate::store::loose::root());
    crate::store::boxed::forget_images(&crate::store::loose::sweep(&crate::store::loose::root(), &crate::icons::appimages::added_ids()));
    crate::common::restart::parts_now("an update");
    0
}

pub fn main() -> i32 {
    let Some(_one_at_a_time) = lock() else { return 1 };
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
    let restart = Rc::new(Cell::new(false));
    let ask = Ask { restart: restart.clone(), events: events.clone() };
    let Some(shown) = over_screen::open(&events, &display, shape, WIDTH, ask) else { return 1 };
    let quit = events.clone();
    shown.window.on_close(move || quit.quit());
    events.run();
    if restart.get() {
        everything();
    }
    0
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    #[test]
    fn the_restart_question_draws_only_pairs_the_table_holds() {
        use crate::toolkit::theme::{drawn, Theme};
        drawn::none(drawn::in_every_look("the restart question", 5, || {
            drawn::window("the question", view_of(), Theme::chosen(), (over_screen::window_width(WIDTH), 280), true);
        }));
    }

    #[test]
    fn only_restart_restarts_and_anything_else_does_nothing() {
        let events = Loop::new();
        for (msg, want) in [(Msg::Restart, true), (Msg::Cancel, false)] {
            let restart = Rc::new(Cell::new(!want));
            Ask { restart: restart.clone(), events: events.clone() }.update(msg);
            assert_eq!(restart.get(), want);
        }
    }

    #[test]
    fn everything_marks_then_ends_the_parts_then_the_compositor_and_never_leaves_a_mark_with_nothing_to_end() {
        let dir = std::env::temp_dir().join(format!("trindle-restart-all-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let flag = dir.join("trindle-restart-all");
        let order = RefCell::new(Vec::new());
        everything_with(&flag, || { assert!(flag.exists(), "the mark comes first"); order.borrow_mut().push("parts".to_string()) },
            Some(4242), |pid| order.borrow_mut().push(format!("compositor {pid}")));
        assert_eq!(*order.borrow(), ["parts", "compositor 4242"]);
        assert!(flag.exists(), "the session finds the mark after the compositor ends");
        let _ = std::fs::remove_file(&flag);
        everything_with(&flag, || {}, None, |_| panic!("nothing to end"));
        assert!(!flag.exists(), "no compositor found: no mark left to log anyone out later");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_parts_restarted_are_renewing_ones_and_no_window() {
        use crate::common::renewed::{part_named, Rule};
        for p in crate::common::restart::PARTS {
            let rule = part_named(p.name).map(|r| r.rule);
            assert!(matches!(rule, Some(Rule::InPlace | Rule::HandsOver)), "{} is not a renewing part", p.name);
        }
    }

    #[test]
    fn it_is_one_floating_card_in_every_language() {
        use crate::common::{cut_window::unframed, shipped_languages::{in_language, tags}};
        let wrong: Vec<String> = tags().iter().flat_map(|tag| in_language(tag, || unframed(view_of, over_screen::window_width(WIDTH)))).collect();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
