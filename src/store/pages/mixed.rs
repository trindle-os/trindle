//! What Discover, a kind and results list.

use crate::store::catalogue::{App, POPULAR};
use crate::store::debian_apps::DebianApp;
use crate::store::github::Found;
use crate::store::formats::{self, SearchIn, Show};
use crate::store::{browse, debian, hub, Store, View, PAGE};
use crate::toolkit::widget::Tone;
use crate::toolkit::t;

pub(crate) enum Tile<'a> {
    Flat(&'a App),
    Image(&'a Found),
    Debian(&'a DebianApp),
}

impl Tile<'_> {
    fn name(&self) -> &str {
        match self {
            Tile::Flat(a) => &a.name,
            Tile::Image(f) => &f.name,
            Tile::Debian(d) => &d.name,
        }
    }
}

pub(super) fn words_of(text: &str) -> Vec<String> {
    text.to_lowercase().split_whitespace().map(String::from).collect()
}

pub(crate) fn tiles(s: &Store) -> Vec<Tile<'_>> {
    let listed: &[Found] = s.appimagehub.list.as_deref().map_or(&[], |v| &v[..]);
    let debs: &[DebianApp] = &s.deb_apps.apps;
    let (flat, images, debs): (Vec<&App>, Vec<&Found>, Vec<&DebianApp>) = match &s.view {
        View::Home => (POPULAR.iter().filter_map(|i| s.apps.get(*i)).collect(), hub::popular(listed),
                       debian::POPULAR.iter().filter_map(|p| debs.iter().find(|d| d.package == *p)).collect()),
        View::Category(code) => (s.apps.values().filter(|a| a.categories.contains(code)).collect(),
                                 listed.iter().filter(|f| hub::in_kind(f, code)).collect(),
                                 debs.iter().filter(|d| d.categories.contains(code)).collect()),
        View::Search(text) => {
            let words = words_of(text);
            (s.apps.values().filter(|a| a.matches(&words)).collect(), hub::matching(listed, &words),
             debs.iter().filter(|d| d.matches(&words)).collect())
        }
        _ => return Vec::new(),
    };
    let show = s.kinds_shown();
    let flat: Vec<Tile> = if show.flatpaks { flat.into_iter().map(Tile::Flat).collect() } else { Vec::new() };
    let images: Vec<Tile> = if show.appimages { images.into_iter().map(Tile::Image).collect() } else { Vec::new() };
    let debs: Vec<Tile> = if show.debian { debs.into_iter().map(Tile::Debian).collect() } else { Vec::new() };
    let mut all: Vec<Tile> = if s.view == View::Home { take_turns(vec![flat, images, debs]) } else { [flat, images, debs].into_iter().flatten().collect() };
    match &s.view {
        View::Category(_) => all.sort_by_cached_key(|t| t.name().to_lowercase()),
        View::Search(text) => {
            let first = words_of(text).into_iter().next().unwrap_or_default();
            all.sort_by_cached_key(|t| { let n = t.name().to_lowercase(); (!n.starts_with(&first), n) });
        }
        _ => {}
    }
    all
}

fn take_turns(kinds: Vec<Vec<Tile<'_>>>) -> Vec<Tile<'_>> {
    let mut kinds: Vec<_> = kinds.into_iter().map(Vec::into_iter).collect();
    let mut all = Vec::new();
    loop {
        let round: Vec<Tile> = kinds.iter_mut().filter_map(Iterator::next).collect();
        if round.is_empty() {
            return all;
        }
        all.extend(round);
    }
}

pub(crate) fn offered(s: &Store) -> (usize, usize, usize) {
    let (show, listed) = (s.kinds_shown(), s.appimagehub.list.as_deref().map_or(0, Vec::len));
    (if show.flatpaks { s.apps.len() } else { 0 }, if show.appimages { listed } else { 0 },
     if show.debian { s.deb_apps.apps.len() } else { 0 })
}

pub(crate) fn icons(s: &Store) -> Vec<String> {
    tiles(s).into_iter().take(s.shown).filter_map(|t| match t {
        Tile::Image(f) if !f.icon.is_empty() => Some(f.icon.clone()),
        _ => None,
    }).take(ICONS_AT_ONCE).collect()
}

const ICONS_AT_ONCE: usize = 60;

pub(crate) fn why_none(s: &Store) -> Option<&'static str> {
    if !s.kinds_shown().appimages {
        return None;
    }
    match s.appimagehub.list.as_deref().map(Vec::as_slice) {
        Some([]) if !s.online => Some(t!("store-browse-offline")),
        Some([]) => Some(t!("store-browse-failed")),
        _ => None,
    }
}

pub(crate) fn mix(s: &Store) -> Vec<SearchIn> {
    let places = if matches!(s.view, View::Search(_)) { s.search_chosen() } else { Vec::new() };
    if places.len() > 1 { places } else { Vec::new() }
}

pub(crate) fn pending(s: &Store) -> bool {
    let places = mix(s);
    (places.contains(&SearchIn::Flatpak) && s.apps.is_empty() && s.failed.is_none())
        || (places.contains(&SearchIn::AppImage) && s.appimagehub.list.is_none())
        || (places.contains(&SearchIn::Debian) && s.deb_apps.apps.is_empty() && (s.deb_apps.reading || s.deb_apps.fetching()))
}

pub(crate) fn list_on_its_way(s: &Store) -> bool {
    let kinds = s.kinds_shown();
    matches!(s.view, View::Home | View::Category(_))
        && ((kinds.appimages && s.appimagehub.list.is_none())
            || (kinds.debian && s.deb_apps.apps.is_empty() && (s.deb_apps.reading || s.deb_apps.fetching())))
}

pub(crate) fn set_show(s: &mut Store, show: Show) {
    s.prefs.show = show;
    s.shown = PAGE;
    if let Err(e) = formats::set_show_in(&s.prefs.conf, show) {
        s.top = Some((e.to_string(), Tone::Problem));
    }
    if show.appimages() {
        browse::want_hub(s);
    }
    if show.debian() {
        debian::look_again(s);
    }
    browse::fetch_icons(s);
}
