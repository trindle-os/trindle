//! The box that says a restart is needed after updates went in by themselves (common/restart_box.rs).

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Duration;

use super::ctx::Ctx;
use crate::common::remind;
use crate::common::restart_box::{self, Need};
use crate::toolkit::event::{Flow, Loop};
use crate::toolkit::motion::{self, Tween};
use crate::toolkit::theme;
use crate::toolkit::ui::{App, Shown};
use crate::toolkit::widget::{card, column, dropdown, heading, label, main_word, row, space, Length, Node, Tone};
use crate::toolkit::window::{Edges, Keys, Kind, Layer, Panel};
use crate::toolkit::t;

const NAME: &str = "trindle-restart";
const TICK: Duration = Duration::from_secs(30);
const WORDS_WIDTH: f32 = 420.0;
const LIST_EDGE: f32 = 4.0;

fn words(critical: bool) -> (&'static str, &'static str) {
    if critical {
        (t!("ring-restart-critical"), t!("ring-restart-critical-line"))
    } else {
        (t!("ring-restart-needed"), t!("ring-restart-line"))
    }
}

fn next_start() -> Option<&'static str> {
    use trindle_shared::chip_pin::after::{password_next, PASSWORD_NEXT};
    password_next(std::path::Path::new(PASSWORD_NEXT), 0).then(|| t!("ring-restart-password"))
}

pub(crate) fn wanted(need: Option<Need>, shows: bool, closed: bool, locked: bool) -> Option<bool> {
    need.filter(|_| shows && !closed && !locked).map(|n| n.critical)
}

fn panel() -> Panel {
    Panel { layer: Layer::Overlay, edges: Edges::NONE, keep: -1, margins: [0; 4], keys: Keys::OnClick, name: NAME.into(), screen: None }
}

struct Card {
    lp: Loop,
    owner: Weak<RestartBox>,
    critical: bool,
    next: Option<&'static str>,
    failed: Option<String>,
}

#[derive(Clone)]
enum Msg {
    Ok,
    Remind(usize),
}

impl App for Card {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        let owner = self.owner.clone();
        let reminded = match msg {
            Msg::Ok => false,
            Msg::Remind(at) => match remind::choose(at) {
                Ok(()) if remind::hours_of(at).is_none() => {
                    self.failed = None;
                    return;
                }
                Ok(()) => true,
                Err(e) => {
                    self.failed = Some(t!("store-upd-remind-not-saved", why = e.to_string()));
                    return;
                }
            },
        };
        self.lp.after(Duration::ZERO, move || {
            if let Some(b) = owner.upgrade() {
                b.answered(reminded);
            }
        });
    }

    fn view(&self) -> Node<Msg> {
        let (title, line) = words(self.critical);
        let mut items = vec![heading(title), label(line).alert_message().width(Length::Fill)];
        if let Some(next) = self.next {
            items.push(label(next).alert_message().width(Length::Fill));
        }
        items.extend(self.failed.clone().map(|why| label(why).tone(Tone::Problem).width(Length::Fill)));
        let later = t!("store-upd-remind-later");
        items.push(row(vec![
            label(later), dropdown(remind::choices(), Some(0), later, Msg::Remind), space(), main_word(t!("ring-restart-ok")).on_press(Msg::Ok),
        ]).gap(theme::sheet().gap).centred().width(Length::Fill));
        let inside = column(items).gap(theme::sheet().gap).width(Length::Fixed(WORDS_WIDTH));
        let sheet = theme::sheet();
        let list = 2.0 * (LIST_EDGE + sheet.menu_padding) + remind::choices().len() as f32 * sheet.dropdown_row;
        let room = column(Vec::new()).width(Length::Fixed(0.0)).height(Length::Fixed(list.ceil()));
        row(vec![room, column(vec![card(inside).floats()]).padding(crate::common::over_screen::margin()).centred()]).gap(0.0).centred().called(title)
    }
}

struct RestartBox {
    ctx: Rc<Ctx>,
    me: Weak<RestartBox>,
    shown: RefCell<Option<Shown<Card>>>,
    showing: Cell<Option<(bool, Option<&'static str>)>>,
    need: Cell<Option<Need>>,
    looking: Cell<bool>,
    closed: Cell<Option<u64>>,
    seen: Cell<f32>,
    fading: RefCell<Option<Tween>>,
}

pub fn start(ctx: &Rc<Ctx>) {
    let me = Rc::new_cyclic(|me| RestartBox {
        ctx: ctx.clone(), me: me.clone(), shown: RefCell::new(None), showing: Cell::new(None), need: Cell::new(None),
        looking: Cell::new(false), closed: Cell::new(None), seen: Cell::new(0.0), fading: RefCell::new(None),
    });
    let b = me.clone();
    ctx.lp.every(TICK, move || {
        b.tick();
        Flow::Continue
    });
    me.tick();
}

impl RestartBox {
    fn tick(&self) {
        if crate::common::locked::now() {
            self.hide();
            return;
        }
        if self.looking.replace(true) {
            return;
        }
        let (me, known) = (self.me.clone(), self.need.get());
        crate::common::run::on_thread(move || (restart_box::current(known), next_start()), move |((need, shows), next)| {
            let Some(b) = me.upgrade() else { return };
            b.looking.set(false);
            b.need.set(need);
            let closed = need.is_some_and(|n| b.closed.get() == Some(n.at));
            match wanted(need, shows, closed, crate::common::locked::now()) {
                Some(critical) => b.show(critical, next),
                None => b.hide(),
            }
        });
    }

    fn answered(&self, reminded: bool) {
        if let Some(n) = self.need.get() {
            if restart_box::save(n.at).is_err() && !reminded {
                self.closed.set(Some(n.at));
            }
        }
        self.hide();
    }

    fn show(&self, critical: bool, next: Option<&'static str>) {
        if self.showing.get() == Some((critical, next)) {
            return;
        }
        self.showing.set(Some((critical, next)));
        let card = Card { lp: self.ctx.lp.clone(), owner: self.me.clone(), critical, next, failed: None };
        if let Some(shown) = &*self.shown.borrow() {
            shown.change(|c| *c = card);
            shown.window.set_visible(true);
            shown.fit();
            self.fade(true);
            return;
        }
        let kind = Kind::Panel(panel());
        let width = (WORDS_WIDTH + 2.0 * (theme::sheet().card_padding + crate::common::over_screen::margin())).ceil() as u32;
        let Some(shown) = Shown::open(&self.ctx.lp, &self.ctx.display, kind, (width, 1), card) else { return };
        shown.see_through();
        shown.set_shown(0.0);
        shown.fit();
        self.seen.set(0.0);
        *self.shown.borrow_mut() = Some(shown);
        self.fade(true);
    }

    fn hide(&self) {
        if self.showing.take().is_some() {
            self.fade(false);
        }
    }

    fn fade(&self, inwards: bool) {
        if let Some(t) = self.fading.borrow_mut().take() {
            t.stop();
        }
        let (from, step, done) = (self.seen.get(), self.me.clone(), self.me.clone());
        let to = if inwards { 1.0 } else { 0.0 };
        let t = motion::fade(&self.ctx.lp, move |k| {
            let Some(b) = step.upgrade() else { return };
            let seen = from + (to - from) * k;
            b.seen.set(seen);
            let shown = b.shown.borrow();
            if let Some(shown) = &*shown {
                shown.set_shown(seen);
            }
        }, move || {
            if inwards {
                return;
            }
            if let Some(b) = done.upgrade() {
                let shown = b.shown.borrow();
                if let Some(shown) = &*shown {
                    shown.window.set_visible(false);
                }
            }
        });
        *self.fading.borrow_mut() = Some(t);
    }
}

#[cfg(test)]
mod tests {
    use super::{words, Card};

    #[test]
    fn critical_has_its_own_words() {
        assert_ne!(words(true), words(false));
        assert_eq!(words(true).0, crate::toolkit::t!("ring-restart-critical"));
        assert_eq!(words(false).0, crate::toolkit::t!("ring-restart-needed"));
    }

    #[test]
    fn the_box_says_how_the_next_start_differs_only_when_it_does() {
        let said = |next| {
            let card = Card { lp: crate::toolkit::event::Loop::new(), owner: std::rc::Weak::new(), critical: false, next, failed: None };
            crate::toolkit::ui::App::view(&card).said().join("\n")
        };
        let word = crate::toolkit::t!("ring-restart-password");
        assert!(said(Some(word)).contains(word), "{}", said(Some(word)));
        assert!(!said(None).contains(word));
    }

    #[test]
    fn the_box_never_takes_the_keyboard_unasked_and_never_shows_over_the_lock_screen() {
        assert_eq!(format!("{:?}", super::panel().keys), "OnClick");
        let need = |critical| Some(super::Need { at: 1, critical });
        assert_eq!(super::wanted(need(true), true, false, false), Some(true));
        assert_eq!(super::wanted(need(false), true, false, false), Some(false));
        assert_eq!(super::wanted(need(true), true, false, true), None, "locked");
        assert_eq!(super::wanted(need(true), true, true, false), None, "closed for this update");
        assert_eq!(super::wanted(need(true), false, false, false), None, "not due yet");
        assert_eq!(super::wanted(None, true, false, false), None);
    }

    fn opened(critical: bool) -> (crate::toolkit::ui::Ui<super::Msg>, tiny_skia::Pixmap) {
        use crate::toolkit::{theme::Theme, ui::Ui};
        const SCALE: f32 = 1.75;
        let card = Card { lp: crate::toolkit::event::Loop::new(), owner: std::rc::Weak::new(), critical, next: None, failed: None };
        let wide = (super::WORDS_WIDTH + 2.0 * (crate::toolkit::theme::sheet().card_padding + crate::common::over_screen::margin())).ceil();
        let mut ui = Ui::new(crate::toolkit::ui::App::view(&card), Theme::new(true, "#fbc711"));
        let high = ui.natural_height(wide).ceil();
        let (w, h) = ((wide * SCALE) as u32, (high * SCALE) as u32);
        let mut pix = tiny_skia::Pixmap::new(w, h).unwrap();
        ui.paint(&mut pix.as_mut(), SCALE);
        ui.lay_at(w, h);
        let id = ui.dropdowns().remove(0).0;
        ui.keyboard_to(&id);
        let key = crate::toolkit::input::Input::Key { sym: crate::toolkit::input::Keysym::space, text: None, mods: Default::default(), repeat: false };
        ui.input(&key, crate::common::test_clock::origin());
        ui.paint(&mut pix.as_mut(), SCALE);
        (ui, pix)
    }

    #[test]
    fn remind_me_later_shows_every_time_at_once_with_no_search_inside_the_card() {
        for critical in [true, false] {
            let (ui, pix) = opened(critical);
            let (shape, (list, _)) = (ui.open_shape().expect("the list is open"), ui.open_list().unwrap());
            assert_eq!(shape.total, crate::common::remind::HOURS.len() + 1);
            assert_eq!(ui.open_rows()[0], crate::toolkit::t!("store-upd-remind-none"), "None comes first");
            assert!(!shape.search, "no search box over {} times", shape.total);
            assert_eq!(shape.visible, shape.total, "every time shows at once");
            assert!(list.y >= 0.0 && list.y + list.h <= pix.height() as f32, "the list stays inside the window: {list:?}");
        }
    }

    #[test]
    #[ignore]
    fn shoot_the_open_remind_list() {
        let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/restart-pics".into()));
        std::fs::create_dir_all(&out).unwrap();
        opened(true).1.save_png(out.join("restart-dropdown-open.png")).unwrap();
    }

    fn under_ok_and_left_edge(card: &Card, scale: f32) -> (f32, f32) {
        use crate::common::cut_window::{painted, surface_from};
        let wide = (super::WORDS_WIDTH + 2.0 * (crate::toolkit::theme::sheet().card_padding + crate::common::over_screen::margin())).ceil();
        let (ui, pix) = painted(crate::toolkit::ui::App::view(card), wide, scale);
        let ok = ui.pressables().into_iter().find(|p| p.1 == "button").expect("OK").0;
        let ok = ui.boxes().into_iter().find(|b| b.0 == ok).expect("OK is laid out").1;
        let (left, middle) = ((ok.x - 6.0 * scale) as u32, (ok.y + ok.h / 2.0) as u32);
        let surface = pix.pixel(left, middle);
        let below = ((ok.y + ok.h).ceil() as u32..pix.height()).take_while(|y| pix.pixel(left, *y) == surface).count();
        let starts = surface_from(&pix, (left, (ok.y - 5.0 * scale) as u32));
        (below as f32 / scale, starts as f32 / scale)
    }

    #[test]
    fn the_card_has_its_whole_width_and_padding_under_ok_in_every_language_and_scale() {
        use crate::common::shipped_languages::{in_language, tags};
        let mut wrong = Vec::new();
        for tag in tags() {
            in_language(&tag, || {
                let pad = crate::toolkit::theme::sheet().card_padding;
                let next = crate::toolkit::t!("ring-restart-password");
                for (critical, next, failed) in [(false, None, false), (true, None, false), (false, Some(next), false), (true, Some(next), false), (false, None, true), (true, Some(next), true)] {
                    let card = Card { lp: crate::toolkit::event::Loop::new(), owner: std::rc::Weak::new(), critical, next, failed: failed.then(|| crate::toolkit::t!("store-upd-remind-not-saved", why = "disk full".to_string())) };
                    for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
                        let (below, starts) = under_ok_and_left_edge(&card, scale);
                        if (below - pad).abs() > 2.0 || (starts - crate::common::over_screen::margin()).abs() > 2.0 {
                            wrong.push(format!("{tag} critical {critical} next {} failed {} at {scale}: {below} under OK for {pad}, card from {starts} for {}", next.is_some(), card.failed.is_some(), crate::common::over_screen::margin()));
                        }
                    }
                }
            });
        }
        assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
    }

    #[test]
    fn the_box_draws_only_pairs_the_table_holds() {
        use crate::toolkit::theme::{drawn, Theme};
        drawn::none(drawn::in_every_look("the restart box", 4, || {
            for (critical, failed) in [(false, None), (true, Some("Couldn't save the reminder: disk full.".to_string()))] {
                let card = Card { lp: crate::toolkit::event::Loop::new(), owner: std::rc::Weak::new(), critical, next: None, failed };
                drawn::window("restart", crate::toolkit::ui::App::view(&card), Theme::chosen(), (560, 260), true);
            }
        }));
    }
}
