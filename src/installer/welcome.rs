//! trindle-live-welcome.

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use crate::common::files::{set_setting, setting};
use crate::common::run::spawn;
use crate::common::style;
use crate::common::ring_or_bar::STYLE;
use crate::ring::bar::Style;
use crate::toolkit::colour::Colour;
use crate::toolkit::event::{Flow, Loop, Post};
use crate::toolkit::t;
use crate::toolkit::theme;
use crate::toolkit::tiles::tile_head;
use crate::toolkit::ui::{App, Shown};
use crate::toolkit::widget::{card, choice, column, drawing, form_label, headline, label, lead, main_action, page_title, quiet_action, space,
                             row, Length, Node};
use crate::toolkit::window::Kind;

use super::SIZE;
const PICTURE: (f32, f32) = (200.0, 120.0);

fn caption(bar: bool) -> &'static str {
    if bar { t!("installer-live-caption-bar") } else { t!("installer-live-caption") }
}
const FRAME: Duration = Duration::from_millis(50);
const STILL: Duration = Duration::from_secs(30);

#[derive(Clone)]
enum Msg {
    Look(bool),
    Bar(bool),
    Later,
    Install,
}

struct Welcome {
    name: String,
    light: bool,
    bar: bool,
    unsaved: bool,
    vm: Option<(&'static str, String)>,
    accent: Colour,
    began: Instant,
    events: Loop,
    restyle: Post<()>,
}

impl Welcome {
    fn choose(&mut self, bar: bool, save: impl FnOnce(&str) -> bool) -> bool {
        if bar == self.bar {
            return false;
        }
        self.unsaved = !save((if bar { Style::Bar } else { Style::Ring }).value());
        if !self.unsaved {
            self.bar = bar;
        }
        !self.unsaved
    }
}

impl App for Welcome {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Look(light) => {
                if light == self.light {
                    return;
                }
                self.light = light;
                let _ = set_setting("theme", if light { "light" } else { "dark" });
                self.restyle.send(());
                std::thread::spawn(|| {
                    style::apply_system_theme();
                    spawn(&["trindle-ring", "--restyle"]);
                });
            }
            Msg::Bar(bar) => {
                if self.choose(bar, |value| set_setting(STYLE, value).is_ok()) {
                    spawn(&["trindle-ring", "--restyle"]);
                }
            }
            Msg::Later => {
                spawn(&["trindle-ring"]);
                self.events.quit();
            }
            Msg::Install => {
                spawn(&["trindle-installer"]);
                self.events.quit();
            }
        }
    }

    fn view(&self) -> Node<Msg> {
        let (accent, began) = (self.accent, self.began);
        let ring = drawing(PICTURE, caption(false), move |canvas, pen| {
            super::poster::paint(canvas, pen, accent, began.elapsed().as_secs_f32() * super::poster::SPEED);
        });
        let bar = drawing(PICTURE, caption(true), super::poster::paint_bar);
        let answers = [(false, ring, t!("settings-ring-where-ring")), (true, bar, t!("settings-ring-where-bar"))].into_iter().map(|(is_bar, shown, name)| {
            let body = column(vec![shown.width(Length::Fill).height(Length::Fill), lead(name)]).gap(theme::sheet().gap);
            card(body).height(Length::Fill).current(self.bar == is_bar).on_press(Msg::Bar(is_bar))
        }).collect();
        let question = column(vec![headline(t!("settings-ring-where-title")), row(answers).gap(theme::bento().gap).height(Length::Fill)])
            .gap(theme::sheet().gap).height(Length::Fill);

        let bar = self.bar;
        let steps = [
            ("input-mouse-symbolic", if bar { t!("installer-live-open-bar") } else { t!("installer-live-open") }),
            ("audio-input-microphone-symbolic", t!("installer-live-speak")),
            ("view-app-grid-symbolic", if bar { t!("installer-live-tab-bar") } else { t!("installer-live-tab") }),
        ];
        let rows: Vec<Node<Msg>> = steps.iter().map(|(icon, name)| {
            let r = row(vec![crate::settings::ui::icon(*icon, 24.0), form_label(*name).width(Length::Fill)])
                .gap(12.0).padding(8.0);
            card(r).snug().flat().width(Length::Fill)
        }).collect();
        let first = panel("view-app-grid-symbolic", t!("installer-live-begin"), vec![row(rows).gap(theme::sheet().gap)]);

        let strip = choice(vec![t!("installer-live-dark").to_string(), t!("installer-live-light").to_string()], usize::from(self.light),
                           t!("installer-live-look"), |i| Msg::Look(i == 1)).hushed();

        let head = page_title(t!("installer-welcome-title", name = &self.name));
        let foot = row(vec![
            space().width(Length::Fill),
            strip,
            quiet_action(crate::common::icons::PREVIEW_ICON, t!("installer-live-around")).on_press(Msg::Later),
            main_action(crate::common::icons::INSTALL_ICON, t!("installer-live-install", name = &self.name))
                .on_press(Msg::Install).first(),
        ]).gap(theme::sheet().gap);
        let mut all = vec![head, question];
        if self.unsaved {
            all.push(label(crate::settings::ui::not_saved()).tone(crate::toolkit::widget::Tone::Problem));
        }
        if let Some((heading, body)) = &self.vm {
            all.push(panel("dialog-information-symbolic", heading, vec![label(body.clone()).width(Length::Fill)]));
        }
        all.push(first);
        all.push(foot);
        column(all).gap(16.0).padding(theme::sheet().page_padding)
    }
}

fn panel(icon: &str, name: &str, body: Vec<Node<Msg>>) -> Node<Msg> {
    let mut all = vec![tile_head(icon, name, Vec::new())];
    all.extend(body);
    card(column(all).gap(theme::sheet().gap))
}

pub fn main(_args: Vec<String>) -> i32 {
    let brand = super::brand::brand();
    let events = Loop::new();
    let gone = events.clone();
    let Some(display) = crate::common::screen::connect(&events, move || gone.quit()) else { return 1 };

    let slot: Rc<RefCell<Weak<Shown<Welcome>>>> = Rc::new(RefCell::new(Weak::new()));
    let s = slot.clone();
    let restyle = events.post(move |()| {
        if let Some(shown) = s.borrow().upgrade() {
            shown.restyle();
        }
    });
    let (r, g, b) = brand.accent;
    let vm = crate::common::graphics::virtual_machine().map(|m| crate::common::graphics::vm_note(&m));
    let app = Welcome {
        name: brand.name.clone(),
        light: setting("theme") == "light",
        bar: Style::chosen().shows_bar(),
        unsaved: false,
        vm: vm.clone(),
        accent: Colour::rgb(r as f32, g as f32, b as f32),
        began: Instant::now(),
        events: events.clone(),
        restyle,
    };
    let kind = Kind::Window { title: t!("installer-welcome-title", name = &brand.name), app_id: "org.trindle.Welcome".into() };
    let Some(shown) = Shown::open(&events, &display, kind, SIZE, app) else { return 1 };
    let shown = Rc::new(shown);
    *slot.borrow_mut() = Rc::downgrade(&shown);
    if vm.is_some() {
        shown.fit();
    }
    let ev = events.clone();
    shown.window.on_close(move || ev.quit());

    let w = Rc::downgrade(&shown.window);
    let every = if crate::common::graphics::moving() { FRAME } else { STILL };
    events.every(every, move || match w.upgrade() {
        Some(window) => {
            window.redraw();
            Flow::Continue
        }
        None => Flow::Stop,
    });
    events.run();
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolkit::theme::Theme;
    use crate::toolkit::ui::Ui;

    #[test]
    fn it_is_measured_with_the_fonts_it_is_drawn_with() {
        crate::common::screen::tests::measured_as_drawn(module_path!(), "it_is_measured_with_the_fonts_it_is_drawn_with", SIZE.0, |events| Welcome {
            name: "Trindle".into(), light: false, bar: false, unsaved: false, vm: Some(crate::common::graphics::vm_note("QEMU")),
            accent: Theme::chosen().accent, began: crate::common::test_clock::origin(), events: events.clone(), restyle: events.post(|()| {}),
        });
    }

    #[test]
    fn everything_fits_the_window() {
        let events = Loop::new();
        let mut app = Welcome {
            name: "Trindle".into(), light: false, bar: false, unsaved: false, vm: None,
            accent: Theme::chosen().accent, began: crate::common::test_clock::origin(),
            events: events.clone(), restyle: events.post(|()| {}),
        };
        let ui = Ui::new(app.view(), Theme::chosen());
        let h = ui.natural_height(SIZE.0 as f32);
        assert!(h <= SIZE.1 as f32, "{h}");
        app.bar = true;
        let ui = Ui::new(app.view(), Theme::chosen());
        let h = ui.natural_height(SIZE.0 as f32);
        assert!(h <= SIZE.1 as f32, "with the bar: {h}");
        app.vm = Some(crate::common::graphics::vm_note("QEMU"));
        let ui = Ui::new(app.view(), Theme::chosen());
        let h = ui.natural_height(SIZE.0 as f32);
        assert!(h <= 720.0, "{h}");
    }

    #[test]
    fn the_window_names_only_the_desktop_chosen() {
        let events = Loop::new();
        for (bar, other) in [(false, t!("settings-ring-where-bar")), (true, t!("settings-ring-where-ring"))] {
            let app = Welcome {
                name: "Trindle".into(), light: false, bar, unsaved: false, vm: None, accent: Theme::chosen().accent, began: crate::common::test_clock::origin(),
                events: events.clone(), restyle: events.post(|()| {}),
            };
            let mut ui = Ui::new(app.view(), Theme::chosen());
            ui.lay_at(SIZE.0, SIZE.1);
            let said: Vec<String> = ui.access("Welcome").nodes.iter().filter_map(|(_, n)| n.label().map(str::to_string))
                .filter(|w| ![other.to_string(), caption(!bar).to_string(), format!("{} {other}", caption(!bar)), t!("settings-ring-where-title").to_string()].contains(w)).collect();
            assert!(said.len() > 6, "the page's words are read: {said:?}");
            let banned = if bar { "ring" } else { "bar" };
            let named: Vec<&String> = said.iter().filter(|w| w.to_lowercase().split(|c: char| !c.is_alphabetic()).any(|p| p == banned)).collect();
            assert!(named.is_empty(), "bar {bar}: {named:?}");
        }
    }

    #[test]
    fn the_sticks_welcome_draws_only_pairs_the_table_holds() {
        use crate::toolkit::theme::drawn;
        let events = Loop::new();
        drawn::none(drawn::in_every_look("the stick's welcome", 20, || {
            for (state, vm, bar) in [("plain", None, false), ("in a virtual machine", Some(crate::common::graphics::vm_note("QEMU")), false),
                                     ("with the bar", None, true)] {
                let look = Theme::for_page("installer");
                let app = Welcome {
                    name: "Trindle".into(), light: look.light, bar, unsaved: false, vm, accent: look.accent, began: crate::common::test_clock::origin(),
                    events: events.clone(), restyle: events.post(|()| {}),
                };
                drawn::window(state, app.view(), look, (SIZE.0, 720), false);
            }
        }));
    }

    #[test]
    fn the_choice_is_taken_only_once_saved() {
        let events = Loop::new();
        let mut app = Welcome {
            name: "Trindle".into(), light: false, bar: false, unsaved: false, vm: None, accent: Theme::chosen().accent, began: crate::common::test_clock::origin(),
            events: events.clone(), restyle: events.post(|()| {}),
        };
        let said = |app: &Welcome| app.view().said().iter().any(|w| w == crate::settings::ui::not_saved());
        assert!(!app.choose(false, |_| panic!("the same choice saves nothing")));
        assert!(!app.choose(true, |value| value != Style::Bar.value()) && !app.bar && said(&app), "not saved: said, and still the ring");
        assert!(app.choose(true, |value| value == Style::Bar.value()) && app.bar && !said(&app));
        assert!(app.choose(false, |value| value == Style::Ring.value()) && !app.bar);
    }

    #[test]
    #[ignore = "writes pictures to TRINDLE_SHOTS and asserts nothing"]
    fn shoot_the_sticks_welcome() {
        let Some(out) = std::env::var_os("TRINDLE_SHOTS").map(std::path::PathBuf::from) else { return };
        let events = Loop::new();
        for (bar, name) in [(false, "ring"), (true, "bar")] {
            let look = Theme::for_page("installer");
            let app = Welcome {
                name: "Trindle".into(), light: look.light, bar, unsaved: false, vm: None, accent: look.accent, began: crate::common::test_clock::origin(),
                events: events.clone(), restyle: events.post(|()| {}),
            };
            let mut ui = Ui::new(app.view(), look);
            ui.lay_at(SIZE.0, SIZE.1);
            let mut pix = tiny_skia::Pixmap::new(SIZE.0, SIZE.1).unwrap();
            ui.paint(&mut pix.as_mut(), 1.0);
            pix.save_png(out.join(format!("stick-welcome-{name}.png"))).unwrap();
        }
    }
}
