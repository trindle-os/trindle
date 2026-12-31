//! Discover, a kind, or what a search found, as a grid of apps.

use crate::store::formats::{SearchIn, Show};
use crate::store::{go, listing, update_page, Msg, Store, View, PAGE};
use crate::toolkit::t;
use crate::toolkit::widget::{button, card, choice, column, main_action, note, row, section, spinner, Length, Node};
use crate::toolkit::theme;
use crate::store::screen::{screen, title_row};
use crate::store::look::{self};
use super::links::{red_about};
use super::mixed;

pub fn grid(s: &Store, head: &str) -> Node<Msg> {
    let home = s.view == View::Home;
    let searching = matches!(s.view, View::Search(_));
    let end = if searching { if mixed::pending(s) { vec![spinner()] } else { Vec::new() } } else { vec![selector(s)] };
    let title = title_row(if home { t!("store-grid-discover") } else { head }, end);
    let tiles = mixed::tiles(s);
    let (why, only) = (mixed::why_none(s), s.kinds_shown().only_appimages());
    let mix = !mixed::mix(s).is_empty();
    let mut foot: Vec<Node<Msg>> = why.filter(|_| !only && !mix).map(note).into_iter().collect();
    foot.extend(source_failures(s));
    let github = if s.searching_github() { crate::store::pages::github_page::github_cards(s) } else { Vec::new() };
    if tiles.is_empty() && github.is_empty() {
        return none_page(s, title, foot);
    }
    let words = if tiles.is_empty() { github_words(s) } else { sentence(s, tiles.len()) };
    let all = tiles.len();
    let shown: Vec<mixed::Tile> = tiles.into_iter().take(s.shown).collect();
    let mut body = Vec::new();
    if home {
        body.push(section(t!("store-grid-popular")));
    }
    if !shown.is_empty() {
        body.push(listing::app_grid(s, &shown));
    }
    if all > shown.len() {
        let next = PAGE.min(all - shown.len());
        body.push(row(vec![note(t!("store-grid-showing", shown = shown.len(), apps = count(all))).width(Length::Fill),
                           look::link(&t!("store-grid-show-more", next = next), go(|s| { s.shown += PAGE; crate::store::browse::fetch_icons(s); }))])
                  .gap(theme::sheet().gap).centred());
    }
    body.extend(github);
    body.extend(foot);
    body.extend(chatgpt_line(s));
    screen(title, words, body)
}

fn github_words(s: &Store) -> String {
    if s.online { String::new() } else { crate::store::pages::github_page::github_offline().to_string() }
}

fn source_failures(s: &Store) -> Vec<Node<Msg>> {
    let chosen = mixed::mix(s);
    let mut said = Vec::new();
    let line = |place: SearchIn| t!("store-source-failed", source = place.name());
    if chosen.contains(&SearchIn::Flatpak) && s.apps.is_empty() && s.failed.is_some() {
        if s.online {
            let again = button(crate::common::icons::REFRESH_ICON, t!("store-wait-try-again")).on_press(go(|s| s.load_catalogue()));
            said.push(row(vec![red_about(line(SearchIn::Flatpak), crate::store::help::OFFLINE).width(Length::Fill), again]).gap(theme::sheet().gap).centred());
        } else {
            said.push(note(line(SearchIn::Flatpak)));
        }
    }
    if chosen.contains(&SearchIn::AppImage) && mixed::why_none(s).is_some() {
        said.push(if s.online { red_about(line(SearchIn::AppImage), crate::store::help::OFFLINE) } else { note(line(SearchIn::AppImage)) });
    }
    if chosen.contains(&SearchIn::Debian) && s.deb_apps.apps.is_empty() && !s.deb_apps.reading && !s.deb_apps.fetching() {
        said.push(match &s.deb_apps.fetch {
            crate::store::debian::Fetch::Failed(why) => red_about(why.clone(), crate::store::help::UPDATE),
            _ => note(line(SearchIn::Debian)),
        });
    }
    said
}

fn count(n: usize) -> String {
    t!("store-grid-apps-count", n = n, count = crate::common::thousands(n as u64))
}

fn sentence(s: &Store, listed: usize) -> String {
    if s.view != View::Home {
        return count(listed);
    }
    let (flat, images, debs) = mixed::offered(s);
    if flat == 0 && debs == 0 {
        return t!("store-grid-home-images", apps = count(images));
    }
    if flat == 0 && images == 0 {
        return t!("store-grid-home-debian", apps = count(debs));
    }
    let more = match s.waiting_updates() {
        0 if update_page::unchecked(s) => t!("store-grid-home-unchecked").to_string(),
        0 => t!("store-grid-home-uptodate").to_string(),
        n => t!("store-grid-updates-waiting", n = n, count = crate::common::thousands(n as u64)),
    };
    let apps = count(flat + images + debs);
    match (images, debs) {
        _ if flat == 0 => t!("store-grid-home-images-debian", apps = apps, more = more),
        (0, 0) => t!("store-grid-home-line", apps = apps, more = more),
        (_, 0) => t!("store-grid-home-both", apps = apps, more = more),
        (0, _) => t!("store-grid-home-flathub-debian", apps = apps, more = more),
        _ => t!("store-grid-home-all", apps = apps, more = more),
    }
}

fn none_page(s: &Store, title: Node<Msg>, foot: Vec<Node<Msg>>) -> Node<Msg> {
    let words = match &s.view {
        View::Search(text) => t!("store-grid-none-found", text = text),
        _ => t!("store-grid-none-here").to_string(),
    };
    let only = s.kinds_shown().only_appimages();
    let words = match (only, mixed::why_none(s)) {
        _ if mixed::pending(s) => t!("store-source-fetching").to_string(),
        (true, Some(why)) => why.to_string(),
        (true, None) if s.appimagehub.list.is_none() => t!("store-browse-fetching").to_string(),
        _ if s.kinds_shown().only_debian() && s.deb_apps.fetching() => t!("store-source-fetching").to_string(),
        _ if mixed::list_on_its_way(s) => t!("store-source-fetching").to_string(),
        _ if s.kinds_shown().only_debian() && s.deb_apps.apps.is_empty() => t!("store-debian-no-list").to_string(),
        _ => words,
    };
    let mut body: Vec<Node<Msg>> = Vec::new();
    body.extend(foot);
    body.extend(chatgpt_line(s));
    screen(title, words, body)
}

fn selector(s: &Store) -> Node<Msg> {
    let offered = Show::offered(s.flatpak);
    let names = offered.iter().map(|x| x.name().to_string()).collect();
    let at = offered.iter().position(|x| *x == s.show_chosen()).unwrap_or(0);
    choice(names, at, t!("store-tabs-show"), move |i| { let show = offered[i]; go(move |s| mixed::set_show(s, show)) }).hushed().width(Length::Shrink).key(SELECTOR)
}

pub(crate) const SELECTOR: &str = "apps-show";

pub(crate) fn asks_for_chatgpt(text: &str) -> bool {
    let text = text.to_lowercase();
    ["chatgpt", "openai", "codex"].iter().any(|w| text.contains(w))
}

fn chatgpt_line(s: &Store) -> Option<Node<Msg>> {
    asks_for_chatgpt(search_text(s)).then(|| note(t!("store-chatgpt-returns")))
}

fn search_text(s: &Store) -> &str {
    match &s.view {
        View::Search(text) => text,
        _ => "",
    }
}

pub fn waiting_for_flathub(title: &str, failed: Option<&str>, online: bool) -> Node<Msg> {
    let Some(err) = failed else {
        let ring = crate::toolkit::tiles::loading_state(theme::apps_list().tile_icon * 2.0);
        return screen(title_row(title, Vec::new()), t!("store-wait-fetching"),
                      vec![card(column(vec![ring]).gap(theme::sheet().gap))]);
    };
    let again = main_action(crate::common::icons::REFRESH_ICON, t!("store-wait-try-again")).on_press(go(|s| s.load_catalogue()));
    let (words, why) = if online {
        (t!("store-wait-no-reach"), vec![card(column(vec![red_about(err.to_string(), crate::store::help::OFFLINE)]).gap(theme::sheet().gap))])
    } else {
        (t!("store-wait-offline"), Vec::new())
    };
    screen(title_row(title, vec![again]), words, why)
}
