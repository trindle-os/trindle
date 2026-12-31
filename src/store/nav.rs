//! Which page shows.

use crate::toolkit::motion;
use crate::toolkit::t;
use crate::toolkit::widget::Tone;
use super::catalogue::App;
use super::formats::{self, Kinds, SearchIn, Show};
use super::{browse, pages, plugin_page, reviews, update_page, Do, Store, View, PAGE};

impl Store {
    pub(super) fn page_key(&self) -> String {
        if !pages::flatpak_page::showing(self) && self.awaiting() {
            return "loading".into();
        }
        self.place()
    }

    fn place(&self) -> String {
        match (&self.detail, &self.image, &self.view) {
            _ if pages::flatpak_page::showing(self) => "flatpak".into(),
            (Some(a), _, _) => format!("app:{}", a.id),
            (None, Some(f), _) => format!("image:{}", pages::image_tile::key_of(f)),
            (None, None, View::Search(words)) => format!("search:{words}"),
            (None, None, v) => v.nav_key(),
        }
    }

    fn needs_catalogue(&self) -> bool {
        self.flatpak && (self.detail.is_some() || match self.view {
            View::Home | View::Category(_) => self.prefs.show != Show::Debian,
            View::Search(_) => self.search_chosen() == [SearchIn::Flatpak],
            _ => false,
        })
    }

    pub(super) fn show_chosen(&self) -> Show {
        if Show::offered(self.flatpak).contains(&self.prefs.show) { self.prefs.show } else { Show::All }
    }

    pub(super) fn search_chosen(&self) -> Vec<SearchIn> {
        let offered = SearchIn::offered(self.flatpak);
        let kept: Vec<SearchIn> = self.prefs.search_in.iter().copied().filter(|p| offered.contains(p)).collect();
        if kept.is_empty() { vec![SearchIn::first(self.flatpak)] } else { kept }
    }

    pub(super) fn search_places(&self) -> Vec<SearchIn> {
        SearchIn::offered(self.flatpak)
    }

    pub(super) fn kinds_shown(&self) -> Kinds {
        match self.view {
            View::Search(_) => SearchIn::kinds(&self.search_chosen()),
            _ => { let kinds = self.show_chosen().kinds(); Kinds { flatpaks: kinds.flatpaks && self.flatpak, ..kinds } }
        }
    }

    pub(super) fn searching_github(&self) -> bool {
        matches!(self.view, View::Search(_)) && self.search_chosen().contains(&SearchIn::GitHub)
    }

    pub(super) fn github_results(&self) -> bool {
        self.searching_github() && self.detail.is_none() && self.image.is_none()
    }

    pub(super) fn toggle_search(&mut self, place: SearchIn) {
        let mut places = self.search_chosen();
        match places.iter().position(|p| *p == place) {
            Some(_) if places.len() == 1 => return,
            Some(at) => { places.remove(at); }
            None => places.push(place),
        }
        self.search_in(places);
    }

    pub(super) fn search_all_on(&self) -> bool {
        self.search_chosen().len() == self.search_places().len()
    }

    pub(super) fn search_all(&mut self) {
        if !self.search_all_on() {
            self.search_in(self.search_places());
        }
    }

    pub(super) fn search_in(&mut self, places: Vec<SearchIn>) {
        let before = self.search_chosen();
        let places: Vec<SearchIn> = SearchIn::offered(self.flatpak).into_iter().filter(|p| places.contains(p)).collect();
        self.prefs.search_in = places.clone();
        self.shown = PAGE;
        if let Err(e) = formats::set_search_in_of(&self.prefs.conf, &places) {
            self.top = Some((e.to_string(), Tone::Problem));
        }
        pages::github_key::close_key_box(self);
        for place in places.into_iter().filter(|p| !before.contains(p)) {
            match place {
                SearchIn::AppImage => browse::want_hub(self),
                SearchIn::Debian => super::debian::look_again(self),
                SearchIn::GitHub => pages::github_key::look_for_key(self),
                SearchIn::Flatpak => {}
            }
        }
        browse::fetch_icons(self);
    }

    pub(super) fn pass_words(&mut self) {
        if self.top.as_ref().is_some_and(|(words, _)| words != t!("store-add-adding")) {
            self.top = None;
        }
    }

    pub(super) fn moving_on(&mut self, what: impl FnOnce(&mut Self)) {
        let (place, said) = (self.place(), self.top.clone());
        what(self);
        if self.place() != place && self.top == said {
            self.pass_words();
        }
    }

    pub(super) fn entered(&mut self) {
        if self.search_chosen().contains(&SearchIn::GitHub) {
            pages::github_search::ask_github(self);
        }
    }

    pub(super) fn awaiting(&self) -> bool {
        self.apps.is_empty() && self.needs_catalogue()
    }

    pub(super) fn turned(&mut self, was: &str) {
        if self.page_key() == was {
            return;
        }
        if let Some(t) = self.fade_in.tween.take() {
            t.stop();
        }
        self.fade_in.shown = 0.0;
        let asks = self.asks.clone();
        self.fade_in.tween = Some(motion::fade(&self.events, move |t| { asks.send(Do::Fade(t)); }, || {}));
    }

    pub(super) fn show_pending_app(&mut self) {
        if self.apps.is_empty() {
            return;
        }
        let Some(id) = self.opening.app.take() else { return };
        match self.apps.get(&id).cloned() {
            Some(a) => self.open_detail(a),
            None => self.top = Some((t!("store-not-in-catalogue", id = id), Tone::Problem)),
        }
    }

    fn hosted_key(&self, key: &str) -> Option<String> {
        let id = key.strip_prefix("set:").unwrap_or(key);
        let id = if id == "your-plugins" { "plugins" } else { id };
        if key == "plugins" {
            return None;
        }
        self.hosted.as_ref().filter(|h| h.has(id)).map(|_| id.to_string())
    }

    pub(super) fn select_nav(&mut self, key: &str) {
        if let Some(h) = self.hosted.as_mut() {
            h.plugins_too();
        }
        let hosted = self.hosted_key(key);
        if matches!(self.view, View::Hosted(_)) {
            if let Some(h) = self.hosted.as_mut() {
                h.hide();
            }
        }
        self.search.clear();
        self.detail = None;
        self.image = None;
        self.headline = None;
        pages::flatpak_page::forget(self);
        if let Some(id) = hosted {
            self.show_hosted(id);
            return;
        }
        self.shown = PAGE;
        if key != "updates" {
            self.spot.asked = None;
        }
        self.view = self.opened_view(key);
    }

    fn show_hosted(&mut self, id: String) {
        self.spot.asked = None;
        if let Some(h) = self.hosted.as_mut() {
            h.show(&id);
        }
        self.view = View::Hosted(id);
    }

    fn opened_view(&mut self, key: &str) -> View {
        self.flatpak = crate::common::flatpak_on::installed();
        match key {
            "home" => {
                self.want_listed();
                View::Home
            }
            "installed" => {
                pages::installed::installed_opened(self);
                plugin_page::opened_by_itself(self);
                View::Installed
            }
            "updates" => {
                update_page::check::opened(self);
                View::Updates
            }
            "plugins" => {
                plugin_page::opened(self);
                View::Plugins
            }
            "browse" => {
                browse::opened(self);
                View::Browse
            }
            "backup" => {
                pages::backup_page::backup_opened(self);
                View::Backup
            }
            "sources" => {
                pages::sources_page::sources_opened(self);
                View::Sources
            }
            k => {
                self.want_listed();
                View::Category(k.strip_prefix("cat:").unwrap_or(k).to_string())
            }
        }
    }

    pub(super) fn want_listed(&mut self) {
        if self.show_chosen().appimages() {
            browse::want_hub(self);
        }
    }

    pub(super) fn search_for(&mut self, words: &str) {
        self.typed(words.to_string());
    }

    pub(super) fn typed(&mut self, text: String) {
        self.search = text;
        self.detail = None;
        self.image = None;
        pages::flatpak_page::forget(self);
        self.shown = PAGE;
        let words = self.search.trim().to_string();
        if !words.is_empty() {
            self.view = View::Search(words.clone());
            if self.search_chosen().contains(&SearchIn::AppImage) {
                browse::want_hub(self);
            }
            browse::fetch_icons(self);
        } else if matches!(self.view, View::Search(_)) {
            self.view = View::Home;
        }
        pages::github_search::github_typed(self, words);
    }

    pub(super) fn open_detail(&mut self, a: App) {
        let a = a.complete();
        self.headline = None;
        self.image = None;
        if self.heard.ratings.ask(&a.id) {
            let id = a.id.clone();
            reviews::ratings(&a.id, self.then(move |s: &mut Store, r| s.heard.ratings.answer(id, r)));
            let id = a.id.clone();
            reviews::reviews(&a.id, self.then(move |s: &mut Store, list| {
                s.heard.reviews.insert(id, list);
            }));
        }
        pages::pictures::fetch_pictures(self, &a);
        pages::install::fetch_facts(self, &a);
        pages::github_search::look_up(self, &a.repo);
        self.shot = 0;
        self.detail = Some(a);
    }
}
