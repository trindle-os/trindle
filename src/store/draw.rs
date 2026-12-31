//! Drawing the window.

use std::rc::Rc;

use crate::toolkit::dnd::Way;
use crate::toolkit::event::Flow;
use crate::toolkit::ui::App as Shows;
use crate::toolkit::widget::{button, card, column, drawing, entry, layers, note, row, scroll, word_button, Length, Node, Pointer, Tone};
use crate::toolkit::t;
use crate::common::filling::Dial;
use crate::toolkit::theme;
use super::catalogue::categories;
use super::formats::SearchIn;
use super::side::{side_width, Place};
use super::{app_page, browse, go, help, look, pages, plugin_page, screen, update_page, Do, Msg, Store, View};

pub(crate) const SEARCH_IN: &str = "apps-search-in";
pub(crate) const SEARCH_BOX: &str = "apps-search-box";
pub(crate) const SEARCH_BUTTON: &str = "apps-search-button";

impl Store {
    pub(super) fn moving(&self) -> bool {
        self.dials.values().any(Dial::running) || self.hosted_moving()
    }

    fn hosted_moving(&self) -> bool {
        matches!(self.view, View::Hosted(_)) && self.hosted.as_ref().is_some_and(|h| h.moving())
    }

    pub(super) fn turn(&self) -> bool {
        let moved = self.dials.values().fold(false, |m, d| d.turn() | m);
        update_page::words::overall_ring(self);
        let hosted = self.hosted_moving() && self.hosted.as_ref().is_some_and(|h| h.turn());
        self.turning.turned(moved) | hosted
    }

    fn page_name(&self) -> String {
        match (&self.detail, &self.image, &self.view) {
            (None, None, View::Search(words)) if !self.awaiting() => format!("search:{words}"),
            _ => self.page_key(),
        }
    }

    pub(super) fn grid_title(&self) -> String {
        match &self.view {
            View::Category(code) => categories().iter().find(|(c, _, _)| c == code).map(|(_, t, _)| *t).unwrap_or("").to_string(),
            View::Search(text) => t!("store-grid-results", text = text),
            _ => t!("store-grid-discover").into(),
        }
    }

    fn page(&self) -> Node<Msg> {
        screen::new_page(self.page_name(), self.size.across);
        if self.view == View::Plugins && self.detail.is_none() {
            return plugin_page::view(self);
        }
        if let (View::Hosted(_), None, Some(h)) = (&self.view, &self.detail, &self.hosted) {
            return h.view().map(lift_hosted());
        }
        if let Some(page) = pages::flatpak_page::view(self) {
            return page;
        }
        if self.awaiting() {
            return pages::grid::waiting_for_flathub(&self.grid_title(), self.failed.as_deref(), self.online);
        }
        if let Some(a) = &self.detail {
            return app_page::laid(&app_page::gather(self, a));
        }
        if let Some(f) = &self.image {
            return pages::image_page::laid(&pages::image_page::gather(self, f));
        }
        match &self.view {
            View::Search(_) if self.search_chosen() == [SearchIn::GitHub] => pages::github_page::github(self, &self.grid_title()),
            View::Home | View::Category(_) | View::Search(_) => pages::grid::grid(self, &self.grid_title()),
            View::Installed => pages::installed::installed(self),
            View::Updates => update_page::view::view(self),
            View::Plugins => plugin_page::view(self),
            View::Browse => browse::page(self),
            View::Backup => pages::backup_page::backup(self),
            View::Sources => pages::sources_page::sources(self),
            View::Hosted(_) => pages::grid::grid(self, t!("store-grid-apps")),
        }
    }

    pub(super) fn whole(&self, settings: Vec<Place>) -> Node<Msg> {
        self.pulse.on.set(false);
        let chosen = self.search_chosen();
        let all = self.search_all_on();
        let all = word_button(t!("store-in-all")).on(all).on_press(go(Store::search_all)).key(format!("{}:all", SEARCH_IN));
        let places = std::iter::once(all).chain(self.search_places().into_iter().map(|p| word_button(p.name()).on(chosen.contains(&p))
            .on_press(go(move |s| s.toggle_search(p))).key(format!("{SEARCH_IN}:{}", p.word())))).collect();
        let github = chosen.contains(&SearchIn::GitHub);
        let hint = match (github, chosen.len()) {
            (false, _) => t!("store-search-placeholder"),
            (true, 1) => t!("store-search-placeholder-github"),
            (true, _) => t!("store-search-placeholder-more"),
        };
        let search = button(crate::common::icons::SEARCH_ICON, t!("store-search-button")).on_press(go(Store::entered)).key(SEARCH_BUTTON);
        let top = vec![entry(self.search.clone(), hint, |t| go(move |s| {
            s.pass_words();
            s.typed(t.clone());
        })).on_submit(go(Store::entered)).width(Length::Fill).key(SEARCH_BOX),
                           search, row(places).gap(theme::sheet().gap).width(Length::Shrink)];
        let mut head = vec![row(top).gap(12.0)];
        head.extend(self.said_line());
        let main = column(vec![column(head).gap(theme::sheet().gap).width(Length::Fill).padding(12.0), self.page().height(Length::Fill).opacity(self.fade_in.shown), crate::toolkit::corner::room()])
            .width(Length::Fill).height(Length::Fill);
        self.keep_pulsing();
        let window = row(vec![card(scroll("side", self.side(settings)).padding(crate::toolkit::theme::sheet().sidebar_room)).snug().side()
                     .width(Length::Fixed(side_width())).height(Length::Fill), main]).gap(crate::toolkit::theme::sheet().gap);
        let files = drawing((0.0, 0.0), "", |_, _| {}).passes().width(Length::Fill).height(Length::Fill)
            .on_drop_from_outside(
                |held| (held.offered.files && held.offered.ways.has(Way::Copy)).then_some(Way::Copy),
                |_, given, _| go(move |s| s.dropped(given.clone())));
        let mut over = vec![window, files];
        over.extend(pages::appimage_warning::over(self));
        if let Some(panel) = pages::github_key::key_box(self) {
            let outside = drawing((0.0, 0.0), "", |_, _| {}).width(Length::Fill).height(Length::Fill)
                .on_pointer(|p| match p {
                    Pointer::Down(..) | Pointer::Menu(..) | Pointer::Middle(..) => go(pages::github_key::close_key_box),
                    _ => go(|_| {}),
                });
            over.extend([outside, panel]);
        }
        if let (View::Hosted(_), None, Some((panel, close))) = (&self.view, &self.detail, self.hosted.as_ref().and_then(|h| h.info_box())) {
            let lift = lift_hosted();
            let shut = lift(close);
            let outside = drawing((0.0, 0.0), "", |_, _| {}).width(Length::Fill).height(Length::Fill)
                .on_pointer(move |p| match p {
                    Pointer::Down(..) | Pointer::Menu(..) | Pointer::Middle(..) => shut.clone(),
                    _ => go(|_| {}),
                });
            over.extend([outside, panel.map(lift)]);
        }
        layers(over)
    }

    fn said_line(&self) -> Option<Node<Msg>> {
        let (words, tone) = self.top.as_ref().filter(|(w, _)| !crate::common::refused::closed_box(w))?;
        Some(if *tone == Tone::Problem {
            pages::links::red_about(words.clone(), help::INSTALL)
        } else {
            note(words.clone()).tone(*tone)
        })
    }

    fn keep_pulsing(&self) {
        if !self.pulse.on.get() || self.pulse.timer.get() {
            return;
        }
        self.pulse.timer.set(true);
        let (pulsing, running, asks) = (self.pulse.on.clone(), self.pulse.timer.clone(), self.asks.clone());
        self.events.every(look::PULSE_FRAME, move || {
            if pulsing.get() && asks.send(Do::Pulse) {
                return Flow::Continue;
            }
            running.set(false);
            Flow::Stop
        });
    }
}

impl Shows for Store {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        let was = self.page_key();
        self.moving_on(|s| (msg.0)(s));
        self.turned(&was);
    }

    fn pressed(&mut self, place: crate::toolkit::widget::Rect) {
        self.pressed_at = Some(place);
        if let Some(h) = self.hosted.as_mut() {
            h.pressed(place);
        }
    }

    fn intercept(&self, input: &crate::toolkit::input::Input, _keys: bool) -> Option<Msg> {
        match input {
            crate::toolkit::input::Input::Key { sym: crate::toolkit::input::Keysym::Escape, .. }
                if pages::appimage_warning::showing(self) => Some(go(pages::appimage_warning::cancel)),
            crate::toolkit::input::Input::Key { sym: crate::toolkit::input::Keysym::Escape, .. }
                if pages::flatpak_page::showing(self) => Some(go(pages::flatpak_page::cancel_first)),
            crate::toolkit::input::Input::Key { sym: crate::toolkit::input::Keysym::Escape, .. }
                if pages::github_key::key_box_open(self) => Some(go(pages::github_key::close_key_box)),
            crate::toolkit::input::Input::Key { sym: crate::toolkit::input::Keysym::Escape, .. }
                if matches!(self.view, View::Hosted(_)) => Some(go(|s| {
                    if let Some(h) = s.hosted.as_mut() {
                        h.escape();
                    }
                })),
            crate::toolkit::input::Input::Focus(false)
                if self.hosted.as_ref().is_some_and(|h| h.info_box().is_some()) => Some(go(|s| {
                    if let Some(h) = s.hosted.as_mut() {
                        h.escape();
                    }
                })),
            _ => None,
        }
    }

    fn resized(&mut self, w: f32, h: f32) -> bool {
        let changed = self.size.across != w;
        self.size.across = w;
        let taller = (self.size.tall - h).abs() >= 1.0;
        self.size.tall = h;
        (changed && (self.detail.is_some() || self.image.is_some() || self.view == View::Installed)) || taller
    }

    fn view(&self) -> Node<Msg> {
        self.whole(self.settings_places())
    }
}

fn lift_hosted() -> Rc<dyn Fn(crate::settings::ui::Msg) -> Msg> {
    Rc::new(|m: crate::settings::ui::Msg| go(move |s| {
        if let Some(h) = s.hosted.as_mut() {
            h.update(m.clone());
        }
    }))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::store::catalogue::App;

    fn store() -> Store {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: Do| {});
        Store::new(&events, asks, None)
    }

    #[test]
    fn a_hosted_pages_i_box_sits_under_its_i_and_shuts_on_leaving() {
        let mut s = store();
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let mut h = crate::settings::Hosted::new(&events, asks, None, None);
        h.show("startup");
        let at = crate::toolkit::widget::Rect { x: 600.0, y: 300.0, w: 30.0, h: 30.0 };
        h.open_info(at);
        s.hosted = Some(h);
        s.view = View::Hosted("startup".into());
        let mut ui = crate::toolkit::ui::Ui::new(Shows::view(&s), crate::toolkit::theme::Theme::new(true, "#fbc711"));
        ui.lay_at(1400, 900);
        let gap = crate::toolkit::theme::gaps().medium;
        let found = ui.boxes().into_iter().any(|(_, r, _)| (r.w - 360.0).abs() < 1.0 && (r.x + r.w / 2.0 - 615.0).abs() < 1.0 && (r.y - (330.0 + gap)).abs() < 1.0);
        assert!(found, "no 360 wide box centred a gap under the i: {:?}", ui.boxes().into_iter().filter(|(_, r, _)| (r.w - 360.0).abs() < 1.0).collect::<Vec<_>>());
        assert!(Shows::intercept(&s, &crate::toolkit::input::Input::Focus(false), false).is_some(), "leaving the window does not shut it");
        s.hosted.as_mut().unwrap().show("default-apps");
        assert!(s.hosted.as_ref().unwrap().info_box().is_none(), "going to another page leaves it open");
    }

    #[test]
    fn the_first_plugins_settings_open_without_apps_being_opened_again() {
        if crate::common::scratch_home::inside().is_none() {
            return crate::common::scratch_home::rerun(module_path!(), "the_first_plugins_settings_open_without_apps_being_opened_again");
        }
        let mut s = store();
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        s.hosted = Some(crate::settings::Hosted::new(&events, asks, None, None));
        let before: Vec<_> = s.hosted.as_ref().unwrap().pages();
        assert!(!s.hosted.as_ref().unwrap().has("plugins"), "there is no plugin yet");
        let app = crate::plugins::folder("org.example.First").join("app");
        std::fs::create_dir_all(app.join("bin")).unwrap();
        std::fs::write(app.join("plugin.ini"), "[Plugin]\nInterface=1\nId=org.example.First\nName=First\nVersion=1.0\n\n[Ring]\nIcon=icon.svg\nLabel=First\nRun=bin/go\n").unwrap();
        std::fs::write(app.join("icon.svg"), "<svg/>").unwrap();
        crate::common::test_tmp::write_program(app.join("bin/go"), "#!/bin/sh\n");
        crate::store::plugin_page::open_settings(&mut s);
        assert!(s.view == View::Hosted("plugins".into()), "the gear opened another page");
        let after = s.hosted.as_ref().unwrap().pages();
        assert_eq!((&after[..before.len()], after.len()), (&before[..], before.len() + 1), "the side bar has it once, last");
        crate::store::plugin_page::open_settings(&mut s);
        assert_eq!(s.hosted.as_ref().unwrap().pages().len(), after.len());
    }

    #[test]
    fn a_turning_dial_asks_for_the_page_at_most_once_a_second() {
        let mut s = store();
        let app = App { id: "org.example.Paint".into(), ..Default::default() };
        let mut d = Dial::default();
        d.expect(1.0);
        d.begun(crate::common::test_clock::origin());
        s.dials.insert(app.id.clone(), d);
        let app_page::State::Fetching(ring) = app_page::gather(&s, &app).state else { panic!("the app is being fetched") };
        let was = ring.get();
        let mut built = 0;
        for turn in 1..=12 {
            s.dials[&app.id].pin(crate::common::test_clock::origin() + Duration::from_millis(40) * turn);
            built += usize::from(s.moving() && s.turn());
        }
        assert!(ring.get() > was, "the page's ring followed the dial");
        assert!((1..=3).contains(&built), "the view was asked for {built} times in 12 turns");
        s.dials.get_mut(&app.id).unwrap().finish(true, "");
        assert!(!s.moving(), "a finished job turns nothing");
    }

    #[test]
    fn loading_alone_keeps_no_clock() {
        let mut s = store();
        s.loading = true;
        assert!(!s.moving());
    }
}
