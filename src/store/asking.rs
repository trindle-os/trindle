//! The permission window.

use std::rc::Rc;

use super::boxed;
use crate::common::access;
use crate::plugins::NotGiven;
use crate::toolkit::event::Loop;
use crate::toolkit::t;
use crate::toolkit::ui::App;
use crate::toolkit::widget::{button, card, column, form_label, headline, icon_circle, main_action, note, row, scroll, section, space, switch, Length, Node, Tone};
use crate::toolkit::window::{Edges, Keys, Kind, Layer, Panel};

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub key: String,
    pub name: String,
    pub warning: Option<String>,
    pub detail: Option<String>,
    pub refused: Option<String>,
    pub on: bool,
}

pub fn lines(wants: &[String], asked: &[String], allowed: &[String], categories: &str) -> Vec<Line> {
    lines_of(boxed::ALLOWED, wants, asked, allowed, categories)
}

pub fn lines_of(known: &[&str], wants: &[String], asked: &[String], allowed: &[String], categories: &str) -> Vec<Line> {
    let new: Vec<&String> = wants.iter().filter(|w| !asked.contains(w)).collect();
    let shown: Vec<&String> = if new.is_empty() { wants.iter().collect() } else { new };
    shown.into_iter().filter(|k| known.contains(&k.as_str())).map(|k| {
        Line {
            key: k.clone(),
            name: access::title(k).to_string(),
            warning: access::warning(k).map(String::from).or_else(|| access::unusual(categories, k)),
            detail: None,
            refused: None,
            on: allowed.contains(k),
        }
    }).collect()
}

pub fn plugin_lines(p: &crate::plugins::Plugin, asked: &[String], allowed: &[String], refusal: Option<String>) -> Vec<Line> {
    let mut lines = lines_of(crate::plugins::PERMISSIONS, &p.asks, asked, allowed, "");
    for l in lines.iter_mut().filter(|l| l.key == "control") {
        l.detail = access::background_control(&p.asks, p.background.is_some()).map(String::from);
    }
    for l in lines.iter_mut().filter(|l| l.key == "listen") {
        l.detail = Some(access::listen_detail(&p.listen));
        if refusal.is_some() {
            l.refused = refusal.clone();
            l.on = false;
        }
    }
    lines
}

#[derive(Clone)]
pub enum Msg {
    Set(usize, bool),
    AllowAll,
    Done,
    Escape,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Whose {
    Deb,
    Plugin,
}

pub struct Asking {
    pub app: String,
    pub name: String,
    pub whose: Whose,
    pub lines: Vec<Line>,
    events: Loop,
    failed: Option<NotGiven>,
}

impl App for Asking {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Set(i, on) => {
                if let Some(l) = self.lines.get_mut(i) {
                    l.on = on;
                }
            }
            Msg::AllowAll => {
                for l in self.lines.iter_mut().filter(|l| l.refused.is_none()) {
                    l.on = true;
                }
                self.update(Msg::Done);
            }
            Msg::Done => self.keep(),
            Msg::Escape if self.failed.is_some() => self.events.quit(),
            Msg::Escape => self.keep(),
        }
    }

    fn view(&self) -> Node<Msg> {
        view_said(&self.name, &self.lines, self.failed.as_ref().map(|f| f.why.as_str()))
    }
}

impl Asking {
    fn keep(&mut self) {
        let plugin = self.whose == Whose::Plugin;
        let now = || crate::plugins::find(&self.app).map(|p| crate::plugins::allowed(&p)).unwrap_or_default();
        let had = if plugin { now() } else { Vec::new() };
        let not = keep_answers(&self.app, self.whose, &self.lines);
        if plugin && !not.as_ref().is_some_and(|n| n.press) {
            crate::plugins::take_up(&self.app, &changed_from(&had, &now()), crate::common::run::spawn);
        }
        let Some(not) = not else {
            let _ = match self.whose {
                Whose::Deb => boxed::mark_asked(&self.app),
                Whose::Plugin => crate::plugins::find(&self.app).map_or(Ok(()), |p| crate::plugins::mark_asked(&p)),
            };
            return self.events.quit();
        };
        if !not.press {
            if self.failed.as_ref().is_some_and(|f| !f.press && f.why == not.why) {
                return self.events.quit();
            }
            for l in self.lines.iter_mut().filter(|l| not.keys.contains(&l.key)) {
                l.on = false;
            }
        }
        self.failed = Some(not);
    }
}

fn changed_from<'a>(had: &'a [String], now: &'a [String]) -> Vec<&'a str> {
    had.iter().filter(|k| !now.contains(k)).chain(now.iter().filter(|k| !had.contains(k))).map(String::as_str).collect()
}

fn keep_answers(app: &str, whose: Whose, lines: &[Line]) -> Option<NotGiven> {
    let changes: Vec<(&str, bool)> = lines.iter().map(|l| (l.key.as_str(), l.on && l.refused.is_none())).collect();
    if whose == Whose::Plugin {
        return crate::plugins::give(app, &changes, crate::toolkit::window::press_now());
    }
    let mut not: Option<NotGiven> = None;
    for (key, on) in changes {
        if let Err(e) = boxed::allow(app, key, on) {
            let why = t!("plugins-not-saved", why = e.to_string()).to_string();
            not.get_or_insert_with(|| NotGiven { keys: Vec::new(), why, press: false }).keys.push(key.to_string());
        }
    }
    not
}

#[cfg(test)]
pub fn view_of(app: &str, lines: &[Line]) -> Node<Msg> {
    view_said(app, lines, None)
}

fn view_said(app: &str, lines: &[Line], said: Option<&str>) -> Node<Msg> {
    let mut rows = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let mut words = vec![form_label(l.name.clone())];
        if let Some(d) = &l.detail {
            words.push(note(d.clone()));
        }
        if let Some(w) = &l.warning {
            words.push(note(w.clone()));
        }
        if let Some(w) = &l.refused {
            words.push(note(w.clone()));
        }
        let mut cells = vec![icon_circle(access::icon(&l.key).to_string()), column(words).gap(4.0).width(Length::Fill)];
        if l.refused.is_none() {
            cells.push(switch(l.on, access::title(&l.key), move |on| Msg::Set(i, on)));
        }
        rows.push(row(cells).gap(12.0).centred());
    }
    let rows = super::listing::rows(rows);
    let mut items = vec![section(t!("store-ask-title", app = app))];
    if let Some(said) = said_above(lines) {
        items.push(headline(said).dialog_message());
    }
    items.extend([
        scroll("asked", card(column(rows).gap(4.0))),
    ]);
    let mut actions = vec![space()];
    if lines.iter().filter(|l| l.refused.is_none()).count() > 1 {
        actions.push(button(crate::common::icons::CONFIRM_ICON, t!("store-ask-allow-all")).on_press(Msg::AllowAll));
    }
    actions.push(main_action(crate::common::no_tick::CONFIRM_ICON, t!("store-ask-keep")).on_press(Msg::Done));
    items.extend(said.map(|w| note(w.to_string()).tone(Tone::Problem).alert_message()));
    items.push(row(actions).gap(12.0).centred());
    crate::common::over_screen::framed(column(items).gap(16.0)).on_escape(Msg::Escape)
}

fn said_above(lines: &[Line]) -> Option<&'static str> {
    (!lines.iter().any(|l| l.on)).then(|| t!("store-ask-above-off"))
}

const WIDTH: u32 = 560;

pub fn main(name: &str) -> i32 {
    if boxed::version(name).is_none() {
        eprintln!("trindle-boxed: {name} is not installed in its own folder");
        return 1;
    }
    let lines = lines(&boxed::wants(name), &boxed::asked(name), &boxed::allowed(name), &boxed::categories(name));
    if lines.is_empty() {
        let _ = boxed::mark_asked(name);
        return 0;
    }
    show(name, name, Whose::Deb, lines)
}

pub fn plugin_main(id: &str, again: bool) -> i32 {
    let Some(p) = crate::plugins::find(id) else {
        eprintln!("trindle-plugin: {id} is not an installed plugin that conforms");
        return 1;
    };
    // The lock is held until this program ends, and is not handed on.
    let lock = std::fs::File::create(crate::plugins::folder(id).join("asking.lock")).ok();
    if let Some(f) = &lock {
        use std::os::fd::AsRawFd;
        // SAFETY: the descriptor is that of `f`, which is open for as long as `lock` lives.
        if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return 0;
        }
    }
    let asked = if again { Vec::new() } else { crate::plugins::asked(id) };
    if !again && p.asks.iter().all(|a| asked.contains(a)) {
        return 0;
    }
    let allowed = crate::plugins::allowed(&p);
    let lines = plugin_lines(&p, &asked, &allowed, crate::plugins::listen_refusal(&p));
    if lines.is_empty() {
        let _ = crate::plugins::mark_asked(&p);
        return 0;
    }
    show(id, &p.name, Whose::Plugin, lines)
}

fn show(app: &str, name: &str, whose: Whose, lines: Vec<Line>) -> i32 {
    let events = Loop::new();
    let gone = events.clone();
    let Some(display) = crate::common::screen::connect(&events, move || gone.quit()) else {
        eprintln!("trindle-boxed: no screen to ask on");
        return 1;
    };
    let kind = Kind::Panel(Panel {
        layer: Layer::Overlay, edges: Edges::NONE, keep: -1, margins: [0; 4], keys: Keys::Always,
        name: "trindle-permissions".into(), screen: None,
    });
    let count = lines.len();
    let asking = Asking { app: app.to_string(), name: name.to_string(), whose, lines, events: events.clone(), failed: None };
    let Some(shown) = crate::common::over_screen::open_list(&events, &display, kind, WIDTH, count, asking) else { return 1 };
    let shown = Rc::new(shown);
    let quit = events.clone();
    shown.window.on_close(move || quit.quit());
    events.run();
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &[&str]) -> Vec<String> {
        s.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn what_an_answer_changed_is_what_was_given_and_what_was_taken() {
        assert_eq!(changed_from(&v(&["sound"]), &v(&["sound", "microphone"])), ["microphone"]);
        assert_eq!(changed_from(&v(&["sound", "microphone"]), &v(&["network", "sound"])), ["microphone", "network"]);
        assert!(changed_from(&v(&["sound"]), &v(&["sound"])).is_empty());
    }

    #[test]
    fn what_a_program_may_use_draws_only_pairs_the_table_holds() {
        use crate::toolkit::theme::{drawn, Theme};
        let events = Loop::new();
        drawn::none(drawn::in_every_look("what a program may use", 12, || {
            let first = lines(&v(&["network", "microphone", "files"]), &[], &[], "Graphics;");
            let again = lines(&v(&["network", "sound", "computer"]), &v(&["network", "sound", "computer"]), &v(&["network"]), "System;");
            let mut plugin = lines_of(crate::plugins::PERMISSIONS, &v(&["network", "listen", "control"]), &[], &v(&["control"]), "");
            for l in plugin.iter_mut().filter(|l| l.key == "listen") {
                l.detail = Some("Ports 8080 and 8443".into());
                l.refused = Some("Another program is already listening there.".into());
                l.on = false;
            }
            for (state, whose, lines) in [("a package, first asked", Whose::Deb, first), ("a package, opened again", Whose::Deb, again), ("a plugin", Whose::Plugin, plugin)] {
                assert!(!lines.is_empty(), "{state}");
                let asking = Asking { app: "org.example.paint".into(), name: "Paint".into(), whose, lines, events: events.clone(), failed: None };
                drawn::window(state, asking.view(), Theme::chosen(), (crate::common::over_screen::window_width(WIDTH), 700), true);
            }
        }));
    }

    #[test]
    fn a_screen_reader_reaches_every_switch() {
        use crate::toolkit::theme::Theme;
        use crate::toolkit::ui::Ui;
        let l = lines_of(crate::plugins::PERMISSIONS, &v(&["network", "notifications", "background", "control", "files", "sound", "microphone"]), &[], &[], "");
        assert!(l.len() >= 6);
        let fitted = Ui::new(view_of("Sync", &l), Theme::new(true, "#fbc711")).natural_height(WIDTH as f32).ceil() as u32;
        for h in [1, fitted, 300] {
            let mut ui = Ui::new(view_of("Sync", &l), Theme::new(true, "#fbc711"));
            ui.lay_at(WIDTH, h);
            let kept = ui.kept_from_a_reader();
            assert!(kept.is_empty(), "at a height of {h} a screen reader could not reach {kept:?}");
        }
    }

    #[test]
    fn the_window_takes_the_keyboard_as_it_opens() {
        let code = crate::common::source::code(include_str!("asking.rs"));
        let made = code.split("fn show(").nth(1).expect("the window is made in show");
        assert!(made.contains(&["keys: Keys::", "Always,"].concat()), "the permission window no longer takes the keyboard as it opens");
        let l = lines_of(crate::plugins::PERMISSIONS, &v(&["network", "control"]), &[], &[], "");
        let mut ui = crate::toolkit::ui::Ui::new(view_of("Sync", &l), crate::toolkit::theme::Theme::new(true, "#fbc711"));
        ui.lay_at(WIDTH, 400);
        assert_eq!(ui.access("Sync").focus, accesskit::NodeId(0), "something in the window takes the keyboard by itself, so a stray Enter could press it");
    }

    #[test]
    fn allow_all_switches_on_only_what_can_be_allowed() {
        let mut l = lines_of(crate::plugins::PERMISSIONS, &v(&["network", "sound"]), &[], &[], "");
        l[1].refused = Some("Not on this computer.".into());
        for l in l.iter_mut().filter(|l| l.refused.is_none()) {
            l.on = true;
        }
        assert!(l[0].on && !l[1].on);
        let hears = |lines: &[Line]| {
            let mut ui = crate::toolkit::ui::Ui::new(view_of("Sync", lines), crate::toolkit::theme::Theme::new(true, "#fbc711"));
            ui.lay_at(WIDTH, 400);
            ui.access("Sync").nodes.iter().any(|(_, part)| part.label() == Some("Allow all"))
        };
        assert!(hears(&lines_of(crate::plugins::PERMISSIONS, &v(&["network", "sound"]), &[], &[], "")), "two switches and no Allow all");
        let code = crate::common::source::code(include_str!("asking.rs"));
        assert!(code.contains("Msg::AllowAll => {") && code.contains("filter(|l| l.refused.is_none())"));
        assert!(!hears(&lines_of(crate::plugins::PERMISSIONS, &v(&["network"]), &[], &[], "")), "one switch needs no Allow all");
    }

    #[test]
    fn every_switch_is_off_until_pressed() {
        let l = lines(&v(&["network", "sound", "computer"]), &[], &[], "System;TerminalEmulator;");
        assert_eq!(l.iter().map(|l| l.key.as_str()).collect::<Vec<_>>(), ["network", "sound", "computer"]);
        assert!(l.iter().all(|l| !l.on));
        assert_eq!(l[0].name, "The internet");
        assert!(l.iter().all(|l| l.warning.is_none()));
    }

    #[test]
    fn an_update_asks_only_for_what_is_new() {
        let l = lines(&v(&["network", "microphone"]), &v(&["network"]), &v(&["network"]), "Graphics;");
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].key, "microphone");
        assert_eq!(l[0].name, "The microphone");
        assert!(l[0].warning.as_deref().is_some_and(|w| w.contains("a graphics app")));
        let again = lines(&v(&["network", "microphone"]), &v(&["network", "microphone"]), &v(&["network"]), "Graphics;");
        assert_eq!(again.iter().map(|l| l.on).collect::<Vec<_>>(), [true, false]);
    }

    #[test]
    fn unusual_wants_are_warned_of_plainly() {
        let l = lines(&v(&["computer", "network"]), &[], &[], "Utility;Calculator;");
        assert!(l[0].warning.as_deref().is_some_and(|w| w.contains("a calculator")));
        assert!(l[1].warning.is_some(), "a calculator wanting the internet is unusual");
        for l in &l {
            assert!(!l.name.contains('\u{2014}'));
        }
    }

    #[test]
    fn a_plugin_is_asked_only_for_what_a_plugin_can_have() {
        let l = lines_of(crate::plugins::PERMISSIONS, &v(&["network", "notifications", "background", "computer"]), &[], &[], "");
        assert_eq!(l.iter().map(|l| l.key.as_str()).collect::<Vec<_>>(), ["network", "notifications", "background"]);
        assert!(l.iter().all(|l| !l.on));
        let c = lines_of(crate::plugins::PERMISSIONS, &v(&["control"]), &[], &[], "");
        assert_eq!(c[0].name, "Control the keyboard, mouse and clipboard");
        assert!(!c[0].on && c[0].warning.as_deref().is_some_and(|w| w.contains("trusted plugin")));
    }

    #[test]
    fn every_permission_a_box_has_is_put_in_plain_words() {
        for k in boxed::ALLOWED {
            let a = access::ask(k);
            assert_ne!(a.title, access::ask("nothing").title, "{k} has no words in common::access");
        }
    }

    #[test]
    #[ignore]
    fn shoot_the_permission_window() {
        use crate::toolkit::theme::Theme;
        use crate::toolkit::ui::Ui;
        let dir = std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/style-check".into());
        std::fs::create_dir_all(&dir).unwrap();
        let p = syncing();
        let l = plugin_lines(&p, &[], &[], None);
        for scale in [1.0f32, 1.75] {
            let mut ui = Ui::new(view_of("Sync", &l), Theme::new(false, "#fbc711"));
            let h = ui.natural_height(WIDTH as f32).ceil() as u32;
            let mut pix = tiny_skia::Pixmap::new((WIDTH as f32 * scale) as u32, (h as f32 * scale) as u32).unwrap();
            ui.paint(&mut pix.as_mut(), scale);
            pix.save_png(std::path::Path::new(&dir).join(format!("permission-window-{scale}.png"))).unwrap();
        }
    }

    #[test]
    fn opened_again_the_window_shows_everything_as_it_stands() {
        let p = syncing();
        let asked = v(&["network", "listen"]);
        let again = plugin_lines(&p, &[], &v(&["network"]), None);
        assert_eq!(again.iter().map(|l| (l.key.as_str(), l.on)).collect::<Vec<_>>(), [("network", true), ("listen", false)]);
        assert_eq!(plugin_lines(&p, &asked, &v(&["network"]), None), again);
        assert_eq!(plugin_lines(&p, &v(&["network"]), &[], None).len(), 1);
        assert_eq!(plugin_lines(&p, &[], &[], None).len(), 2);
        assert_eq!(said_above(&again), None);
        assert_eq!(said_above(&plugin_lines(&p, &[], &[], None)), Some("Nothing allowed yet"));
    }

    #[test]
    fn the_window_builds_with_a_switch_for_each() {
        let l = lines(&v(&["network", "x11"]), &[], &[], "");
        let mut app = Asking { app: "galculator".into(), name: "galculator".into(), whose: Whose::Deb, lines: l.clone(), events: Loop::new(), failed: None };
        let _ = view_of("galculator", &l);
        app.update(Msg::Set(1, true));
        assert!(!app.lines[0].on && app.lines[1].on);
    }

    fn syncing() -> crate::plugins::Plugin {
        use crate::common::firewall::Door;
        crate::plugins::Plugin {
            id: "org.example.Sync".into(), name: "Sync".into(), version: "1".into(), summary: String::new(),
            asks: v(&["network", "listen"]), ring: None, float: None, fields: Vec::new(), background: None, shortcuts: Vec::new(),
            listen: vec![Door::parse("tcp:24810").unwrap(), Door::parse("udp:24811").unwrap()],
        }
    }

    #[test]
    fn control_for_a_plugin_with_a_background_part_says_it_acts_at_any_time() {
        let mut p = syncing();
        p.asks = v(&["control", "background"]);
        p.background = Some(v(&["/app/flow", "--keep"]));
        let control = |p: &crate::plugins::Plugin| plugin_lines(p, &[], &[], None).into_iter().find(|l| l.key == "control").expect("the control line");
        assert_eq!(control(&p).detail.as_deref(), Some("Its background part can move the mouse and type at any time."));
        let _ = view_of("Sync", &[control(&p)]);
        p.background = None;
        assert_eq!(control(&p).detail, None, "a plugin with no background part was said to act at any time");
    }

    #[test]
    fn the_window_names_the_ports_a_plugin_listens_on() {
        let p = syncing();
        let l = plugin_lines(&p, &[], &[], None);
        assert_eq!(l.iter().map(|l| l.key.as_str()).collect::<Vec<_>>(), ["network", "listen"]);
        let listen = &l[1];
        assert_eq!(listen.name, "Reachable on local network");
        assert!(listen.detail.as_deref().is_some_and(|d| d.starts_with("Ports TCP 24810 and UDP 24811")));
        assert!(!listen.on && listen.refused.is_none());
        assert!(l[0].detail.is_none());
        let _ = view_of("Sync", &l);
    }

    #[test]
    fn a_port_that_cannot_be_had_is_said_and_cannot_be_switched_on() {
        let p = syncing();
        let why = "TCP 24810 is already used by Mirror, so it cannot be opened for this plugin too.".to_string();
        let l = plugin_lines(&p, &[], &v(&["network", "listen"]), Some(why.clone()));
        assert_eq!(l[1].refused.as_deref(), Some(why.as_str()));
        assert!(!l[1].on, "shown off even if it had been on");
        assert!(l[0].on && l[0].refused.is_none());
        let _ = view_of("Sync", &l);
    }

    const STEER: &str = "org.example.Steer";

    fn with_a_desktop(name: &str, record: &str, holds: (bool, bool), f: impl FnOnce()) {
        if crate::common::scratch_home::inside().is_none() {
            return crate::common::scratch_home::rerun(module_path!(), name);
        }
        with_a_desktop_at(record, holds, f);
    }

    fn with_a_desktop_at(record: &str, holds: (bool, bool), f: impl FnOnce()) {
        use crate::plugins::press_asks::stand;
        let home = crate::common::scratch_home::inside().expect("a home of the test's own");
        let _ = std::fs::remove_dir_all(crate::plugins::folder(SHARE));
        std::fs::create_dir_all(crate::plugins::folder(STEER)).unwrap();
        let file = home.join("record");
        std::fs::write(&file, record).unwrap();
        std::fs::set_permissions(&file, std::os::unix::fs::PermissionsExt::from_mode(trindle_shared::hands_record::RECORD_MODE)).unwrap();
        crate::common::own_helpers::kept_at(&file, || {
            stand::standing(8, || {
                stand::holds(holds);
                crate::common::password_ask::given(|| crate::toolkit::window::with_press(Some(7), f));
            });
        });
    }

    fn steering_on() -> Vec<Line> {
        lines_of(crate::plugins::PERMISSIONS, &v(&["control", "capture"]), &[], &v(&["control", "capture"]), "")
    }

    #[test]
    fn control_and_capture_are_both_given_from_one_press_on_keep() {
        with_a_desktop("control_and_capture_are_both_given_from_one_press_on_keep", "", (false, false), || {
            keep_answers(STEER, Whose::Plugin, &steering_on());
            assert_eq!(crate::plugins::press_asks::stand::seen().held, (true, true), "not both given by the desktop");
            assert_eq!(crate::common::own_helpers::record().steers(STEER), (true, true), "not both kept for the next login");
            let boxes = crate::plugins::press_asks::stand::seen().passwords + crate::common::password_ask::asked_since().len();
            assert_eq!(boxes, 1, "both are to be asked as one question");
        });
    }

    #[test]
    fn the_box_names_both_where_root_keeps_both_already() {
        let record = "control org.example.Steer\ncapture org.example.Steer\n";
        with_a_desktop("the_box_names_both_where_root_keeps_both_already", record, (false, false), || {
            keep_answers(STEER, Whose::Plugin, &steering_on());
            assert_eq!(crate::common::password_ask::asked_since(), Vec::new(), "a box about one of them gave both");
            assert_eq!(crate::plugins::press_asks::stand::seen().passwords, 1);
            assert_eq!(crate::plugins::press_asks::stand::seen().held, (true, true));
        });
    }

    #[test]
    fn capture_is_given_where_control_was_already_held() {
        with_a_desktop("capture_is_given_where_control_was_already_held", "control org.example.Steer\n", (true, false), || {
            keep_answers(STEER, Whose::Plugin, &steering_on());
            assert_eq!(crate::plugins::press_asks::stand::seen().held, (true, true), "capture was not given");
            assert_eq!(crate::common::own_helpers::record().steers(STEER), (true, true));
        });
    }

    #[test]
    fn what_roots_record_does_not_hold_is_not_shown_as_allowed() {
        with_a_desktop("what_roots_record_does_not_hold_is_not_shown_as_allowed", "control org.example.Steer\n", (true, false), || {
            std::fs::write(crate::plugins::folder(STEER).join("allowed"), "network\ncontrol\ncapture\n").unwrap();
            let mut p = syncing();
            p.id = STEER.into();
            p.asks = v(&["network", "control", "capture"]);
            assert_eq!(crate::plugins::allowed(&p), v(&["network", "control"]));
            assert_eq!(crate::plugins::standing(&p), (3, 2), "the card would not ask for it");
        });
    }

    const SHARE: &str = "org.example.Share";

    fn installed_sharer() -> crate::plugins::Plugin {
        let app = crate::plugins::folder(SHARE).join("app");
        std::fs::create_dir_all(app.join("bin")).unwrap();
        std::fs::write(app.join("plugin.ini"), "[Plugin]\nInterface=1\nId=org.example.Share\nName=Share\nVersion=1.0\n\
            Permissions=network;listen;control;capture\n\n[Network]\nListen=tcp:24810\n\n[Ring]\nIcon=icon.svg\nLabel=Share\nRun=bin/go\n").unwrap();
        std::fs::write(app.join("icon.svg"), "<svg/>").unwrap();
        crate::common::test_tmp::write_program(app.join("bin/go"), "#!/bin/sh\n");
        crate::plugins::find(SHARE).expect("the sharer")
    }

    fn window(p: &crate::plugins::Plugin) -> Asking {
        let lines = plugin_lines(p, &[], &crate::plugins::allowed(p), None);
        Asking { app: SHARE.into(), name: p.name.clone(), whose: Whose::Plugin, lines, events: Loop::new(), failed: None }
    }

    fn shown_is_held(p: &crate::plugins::Plugin, everything: bool, road: &str) {
        let shown = crate::plugins::allowed(p);
        let (control, capture) = crate::common::own_helpers::record().steers(SHARE);
        assert_eq!((shown.iter().any(|a| a == "control"), shown.iter().any(|a| a == "capture")), (control, capture), "{road}: {shown:?}");
        if everything {
            assert_eq!(shown.len(), p.asks.len(), "{road}: {shown:?}");
        }
    }

    #[test]
    fn every_road_leaves_the_page_and_root_agreeing() {
        let Some(_) = crate::common::scratch_home::inside() else {
            return crate::common::scratch_home::rerun(module_path!(), "every_road_leaves_the_page_and_root_agreeing");
        };
        for half in [false, true] {
            for road in ["tick all", "ticks and keep", "switches"] {
                let record = if half { "control org.example.Share\n" } else { "" };
                with_a_desktop_at(record, (half, false), || {
                    let p = installed_sharer();
                    if road == "switches" {
                        for k in &p.asks {
                            crate::plugins::press_asks::stand::press_counts(true);
                            assert_eq!(crate::plugins::give(SHARE, &[(k.as_str(), true)], Some(7)), None, "{k} from Settings");
                        }
                    } else {
                        let mut w = window(&p);
                        if road == "tick all" {
                            w.update(Msg::AllowAll);
                        } else {
                            (0..w.lines.len()).for_each(|i| w.update(Msg::Set(i, true)));
                            w.update(Msg::Done);
                        }
                        assert!(w.events.quitting() && w.failed.is_none(), "{road}: {:?}", w.failed);
                    }
                    shown_is_held(&p, true, road);
                });
            }
        }
    }

    #[test]
    fn a_press_that_does_not_count_keeps_the_window_and_the_next_one_gives_everything() {
        with_a_desktop("a_press_that_does_not_count_keeps_the_window_and_the_next_one_gives_everything", "", (false, false), || {
            let p = installed_sharer();
            let mut w = window(&p);
            crate::plugins::press_asks::stand::press_counts(false);
            w.update(Msg::AllowAll);
            assert!(!w.events.quitting(), "the window closed on a refused press");
            assert_eq!(w.failed.as_ref().map(|f| f.why.as_str()), Some("Press again"));
            assert!(w.lines.iter().all(|l| l.on), "a switch was dropped");
            assert_eq!(crate::plugins::press_asks::stand::seen().firewalls, 0, "something was done for a press that did not count");
            w.update(Msg::AllowAll);
            w.update(Msg::Done);
            assert!(!w.events.quitting(), "a press that does not count closed the window on the button");
            crate::plugins::press_asks::stand::press_counts(true);
            w.update(Msg::AllowAll);
            assert!(w.events.quitting(), "{:?}", w.failed);
            shown_is_held(&p, true, "the second press");
        });
    }

    #[test]
    fn a_password_typed_too_late_leaves_nothing_apart_and_the_next_press_gives_everything() {
        with_a_desktop("a_password_typed_too_late_leaves_nothing_apart_and_the_next_press_gives_everything", "", (false, false), || {
            use crate::plugins::press_asks::stand;
            let p = installed_sharer();
            let mut w = window(&p);
            stand::wait_lapses(true);
            w.update(Msg::AllowAll);
            assert_eq!(w.failed.as_ref().map(|f| f.why.as_str()), Some("Press again"));
            w.update(Msg::Escape);
            assert!(w.events.quitting());
            assert!(!crate::plugins::allowed(&p).iter().any(|a| a == "control" || a == "capture"), "shown on");
            assert_eq!(stand::seen().held, (false, false), "the desktop holds it");
            assert_eq!(crate::common::own_helpers::record().steers(SHARE), (false, false), "root kept what was not given");

            let mut w = window(&p);
            stand::press_counts(true);
            w.update(Msg::AllowAll);
            assert!(!w.events.quitting());
            stand::wait_lapses(false);
            stand::press_counts(true);
            w.update(Msg::AllowAll);
            assert!(w.events.quitting(), "{:?}", w.failed);
            assert_eq!(stand::seen().held, (true, true));
            shown_is_held(&p, true, "the second press");
        });
    }

    #[test]
    fn a_yes_too_late_for_root_is_withdrawn_from_the_desktop() {
        for had in [false, true] {
            let record = if had { "control org.example.Share\n" } else { "" };
            with_a_desktop("a_yes_too_late_for_root_is_withdrawn_from_the_desktop", record, (had, false), || {
                use crate::plugins::press_asks::stand;
                let p = installed_sharer();
                let mut w = window(&p);
                stand::root_late(true);
                w.update(Msg::AllowAll);
                assert_eq!(w.failed.as_ref().map(|f| f.why.as_str()), Some("Press again"));
                assert_eq!(stand::seen().held, (had, false), "the desktop holds what root does not keep, or lost what it held");
                assert_eq!(crate::common::own_helpers::record().steers(SHARE), (had, false));
            });
        }
    }

    #[test]
    fn a_firewall_left_shut_is_said_and_the_rest_is_kept() {
        with_a_desktop("a_firewall_left_shut_is_said_and_the_rest_is_kept", "", (false, false), || {
            let p = installed_sharer();
            let mut w = window(&p);
            crate::plugins::press_asks::stand::firewall(false);
            w.update(Msg::AllowAll);
            assert!(!w.events.quitting() && w.failed.is_some(), "a firewall left shut was not said");
            assert!(w.lines.iter().all(|l| l.on == (l.key != "listen")), "what is not open was shown on");
            shown_is_held(&p, false, "a firewall left shut");
            assert_eq!(crate::common::own_helpers::record().steers(SHARE), (true, true));
        });
    }

    #[test]
    fn a_password_box_closed_is_said_once() {
        with_a_desktop("a_password_box_closed_is_said_once", "", (false, false), || {
            let p = installed_sharer();
            let mut w = window(&p);
            crate::common::password_ask::refused(|| w.update(Msg::AllowAll));
            assert_eq!(w.failed.as_ref().map(|f| f.why.as_str()), Some(t!("polkit-ask-not-given")));
            assert_eq!(crate::common::own_helpers::record().steers(SHARE), (false, false));
        });
    }

    #[test]
    fn escape_after_a_refused_press_closes_and_leaves_it_to_be_asked_again() {
        with_a_desktop("escape_after_a_refused_press_closes_and_leaves_it_to_be_asked_again", "", (false, false), || {
            let p = installed_sharer();
            let mut w = window(&p);
            w.lines.iter_mut().for_each(|l| l.on = true);
            crate::plugins::press_asks::stand::press_counts(false);
            w.update(Msg::Escape);
            assert!(!w.events.quitting() && w.failed.is_some(), "the refusal was not said");
            w.update(Msg::Escape);
            assert!(w.events.quitting(), "a window nobody can close");
            assert!(crate::plugins::asked(SHARE).is_empty(), "marked as asked");
        });
    }

    #[test]
    fn a_save_that_fails_twice_the_same_way_closes_the_window() {
        with_a_desktop("a_save_that_fails_twice_the_same_way_closes_the_window", "", (false, false), || {
            let p = installed_sharer();
            std::fs::create_dir_all(crate::plugins::folder(SHARE).join("allowed")).unwrap();
            let mut w = window(&p);
            w.update(Msg::AllowAll);
            assert!(!w.events.quitting() && w.failed.is_some(), "the failure was not said");
            w.update(Msg::Done);
            assert!(w.events.quitting(), "{:?}", w.failed);
            assert!(crate::plugins::asked(SHARE).is_empty(), "marked as asked");
        });
    }

    #[test]
    fn what_was_not_given_is_said_without_moving_a_button() {
        use crate::toolkit::theme::Theme;
        use crate::toolkit::ui::Ui;
        let wide = crate::common::over_screen::window_width(WIDTH);
        for tag in ["en", "de", "ar"] {
            crate::common::shipped_languages::in_language(tag, || {
                let mut l = lines_of(crate::plugins::PERMISSIONS, &v(&["network", "listen", "control", "capture"]), &[], &[], "");
                l.iter_mut().for_each(|l| l.on = true);
                let fitted = Ui::new(view_of("Sync", &l), Theme::new(true, "#fbc711")).natural_height(wide as f32).ceil() as u32;
                let long = [t!("greeter-press-again"), t!("store-ask-above-off")].join(" ").repeat(6);
                let laid = |said: Option<&str>| {
                    let mut ui = Ui::new(view_said("Sync", &l, said), Theme::new(true, "#fbc711"));
                    ui.lay_at(wide, fitted);
                    let tree = ui.access("Sync");
                    let of = |words: &str| tree.nodes.iter().find(|(_, p)| p.label() == Some(words) || p.value() == Some(words)).and_then(|(_, p)| p.bounds());
                    (of(t!("store-ask-keep")).expect("Keep choices"), said.map(|w| of(w).expect("the words")))
                };
                let (keep, _) = laid(None);
                let (short, long) = (laid(Some(t!("greeter-press-again"))), laid(Some(&long)));
                assert_eq!((short.0, long.0), (keep, keep), "{tag}: a button moved");
                let (one, many) = (short.1.unwrap(), long.1.unwrap());
                assert!(many.y1 - many.y0 > (one.y1 - one.y0) * 1.5, "{tag}: not wrapped, {many:?}");
                assert!(many.x0 >= 0.0 && many.x1 <= f64::from(wide) && many.y1 <= keep.y0, "{tag}: not whole, {many:?}");
            });
        }
    }

    #[test]
    fn it_is_one_floating_card_in_every_language() {
        use crate::common::{cut_window::{needless_bar, unframed}, over_screen, shipped_languages::{in_language, tags}};
        let wrong: Vec<String> = tags().iter().flat_map(|tag| in_language(tag, || {
            let all = lines(&v(&["network", "microphone", "files"]), &[], &[], "Graphics;");
            let wide = over_screen::window_width(WIDTH);
            unframed(|| view_of("Paint", &all), wide).into_iter().chain(needless_bar(|| view_of("Paint", &all), wide, all.len())).map(|w| format!("{tag}: {w}")).collect::<Vec<_>>()
        })).collect();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
