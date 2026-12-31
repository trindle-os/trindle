//! Tests and pictures.

#[cfg(test)]
use super::*;
use crate::store::formats::{SearchIn, Show};
use crate::store::github::Found;
use crate::store::came_from::CameFrom;
use crate::toolkit::t;
use crate::toolkit::widget::Node;
use crate::store::pages::{appimage_warning, grid::SELECTOR, mixed::{self, Tile}};

fn found(name: &str, categories: &[&str]) -> Found {
    Found { name: name.into(), repo: format!("john-smith/{}", name.to_lowercase().replace(' ', "-")), summary: format!("{name} does a great deal"),
            categories: categories.iter().map(|c| c.to_string()).collect(), listed: true, ..Found::default() }
}

fn feed() -> Vec<Found> {
    let code = categories()[0].0;
    vec![found("Zebra Notes", &[code]), found("Photos Plus", &[code]), found("VLC", &[code]), found("Obsidian", &["Office"]),
         found("KeePassXC", &["Utility"]), found("Alpha Paint", &["Graphics"])]
}

fn mixed_store(name: &str) -> Store {
    let mut s = stocked();
    s.appimagehub.list = Some(Rc::new(feed()));
    s.appimagehub.asked = true;
    s.prefs.show = Show::All;
    s.prefs.warning_off = false;
    s.prefs.conf = std::env::temp_dir().join(format!("trindle-mixed-{}-{name}", std::process::id())).join("trindle.conf");
    s
}

fn kinds(s: &Store) -> Vec<(bool, String)> {
    mixed::tiles(s).into_iter().map(|t| match t {
        Tile::Flat(a) => (true, a.name.clone()),
        Tile::Image(f) => (false, f.name.clone()),
        Tile::Debian(_) => panic!("no Debian apps in this store"),
    }).collect()
}

fn views() -> [View; 2] {
    [View::Home, View::Category(categories()[0].0.to_string())]
}

fn results_in(s: &mut Store, place: SearchIn, words: &str) {
    s.flatpak = true;
    s.prefs.search_in = vec![place];
    s.view = View::Search(words.into());
}

#[test]
fn the_selector_filters_the_one_grid_on_discover_a_kind_and_results() {
    let mut s = mixed_store("filter");
    for view in views() {
        s.view = view.clone();
        for (show, flat, image) in [(Show::All, true, true), (Show::Flatpaks, true, false), (Show::AppImages, false, true)] {
            s.prefs.show = show;
            let tiles = kinds(&s);
            let name = view.nav_key();
            assert_eq!(tiles.iter().any(|t| t.0), flat, "{name} {show:?}: Flatpaks");
            assert_eq!(tiles.iter().any(|t| !t.0), image, "{name} {show:?}: AppImages");
            assert_eq!(named(&places(&mut s, 1278), &[SELECTOR]).len(), 1, "{name} {show:?}: the selector is by the title");
        }
    }
    for (place, flat) in [(SearchIn::Flatpak, true), (SearchIn::AppImage, false)] {
        results_in(&mut s, place, "photos");
        assert!(named(&places(&mut s, 1278), &[SELECTOR]).is_empty(), "{place:?}: no selector on results");
        assert!(!kinds(&s).is_empty() && kinds(&s).iter().all(|t| t.0 == flat), "{place:?}");
    }
    s.view = View::Installed;
    assert!(named(&places(&mut s, 1278), &[SELECTOR]).is_empty());
}

#[test]
fn both_kinds_share_one_order() {
    let mut s = mixed_store("order");
    s.view = View::Home;
    let home = kinds(&s);
    assert!(home[..2].iter().any(|t| t.0) && home[..2].iter().any(|t| !t.0), "Discover: both kinds from the start");
    s.view = views()[1].clone();
    let names: Vec<String> = kinds(&s).into_iter().map(|t| t.1.to_lowercase()).collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted, "a kind: one order by name");
    assert!(kinds(&s).iter().any(|t| t.0) && kinds(&s).iter().any(|t| !t.0));
    results_in(&mut s, SearchIn::Flatpak, "photos");
    let found = kinds(&s);
    let starts: Vec<bool> = found.iter().map(|t| t.1.to_lowercase().starts_with("photos")).collect();
    assert!(starts.iter().any(|b| *b) && starts.windows(2).all(|w| w[0] || !w[1]), "results: names that start with the word come first: {found:?}");
    results_in(&mut s, SearchIn::AppImage, "photos");
    assert!(kinds(&s).iter().any(|t| !t.0 && t.1 == "Photos Plus"), "an AppImage among them");
}

#[test]
fn discover_has_the_popular_appimages_and_the_rest_the_whole_feed() {
    let mut s = mixed_store("popular");
    s.prefs.show = Show::AppImages;
    s.view = View::Home;
    let home: Vec<String> = kinds(&s).into_iter().map(|t| t.1).collect();
    assert_eq!(home, ["Obsidian", "VLC", "KeePassXC"], "the popular list's order; names the feed lacks are left out");
    s.view = View::Category(categories()[0].0.to_string());
    let kind: Vec<String> = kinds(&s).into_iter().map(|t| t.1).collect();
    assert_eq!(kind, ["Photos Plus", "VLC", "Zebra Notes"], "the whole feed, in the kind");
    results_in(&mut s, SearchIn::AppImage, "zebra");
    assert_eq!(kinds(&s).len(), 1, "and in a search");
    s.appimagehub.list = None;
    s.view = View::Home;
    assert!(kinds(&s).is_empty());
}

#[test]
fn the_choice_is_one_setting_for_all_three_pages_and_is_kept() {
    let mut s = mixed_store("kept");
    assert_eq!(crate::store::formats::show_in(&s.prefs.conf), Show::All, "starts on All");
    s.view = View::Home;
    mixed::set_show(&mut s, Show::AppImages);
    assert_eq!(crate::store::formats::show_in(&s.prefs.conf), Show::AppImages, "kept in the file");
    for view in views() {
        s.view = view.clone();
        assert!(!kinds(&s).is_empty() && kinds(&s).iter().all(|t| !t.0), "{}: the choice made on Discover holds", view.nav_key());
    }
    mixed::set_show(&mut s, Show::Flatpaks);
    for view in views() {
        s.view = view.clone();
        assert!(kinds(&s).iter().all(|t| t.0), "{}: and a change of it", view.nav_key());
    }
    assert_eq!(crate::store::formats::show_in(&s.prefs.conf), Show::Flatpaks);
}

#[test]
fn offline_the_flatpaks_show_with_one_line_saying_why_no_appimages_are() {
    let offline = t!("store-browse-offline");
    let silent = t!("store-browse-failed");
    for (online, line) in [(false, offline), (true, silent)] {
        for view in views() {
            let mut s = mixed_store("offline");
            (s.appimagehub.list, s.online, s.view) = (Some(Rc::new(Vec::new())), online, view.clone());
            let said = words(&mut s);
            assert_eq!(said.iter().filter(|w| w.as_str() == line).count(), 1, "{} online {online}: one line", view.nav_key());
            assert!(!kinds(&s).is_empty() && kinds(&s).iter().all(|t| t.0), "the Flatpaks show as they do");
            s.prefs.show = Show::Flatpaks;
            assert!(!words(&mut s).iter().any(|w| w == line), "Flatpaks only: nothing said of AppImages");
            s.prefs.show = Show::AppImages;
            let said = words(&mut s);
            assert_eq!(said.iter().filter(|w| w.as_str() == line).count(), 1, "AppImages only: the page's sentence, once");
            assert!(kinds(&s).is_empty());
        }
    }
    let mut s = mixed_store("fetching");
    (s.appimagehub.list, s.prefs.show) = (None, Show::AppImages);
    assert!(words(&mut s).iter().any(|w| w.as_str() == t!("store-browse-fetching")));
}

#[test]
fn the_warning_comes_every_time_until_its_tick_is_set() {
    use crate::toolkit::window::{with_named, with_press};
    use std::cell::Cell;
    let mut s = mixed_store("warning");
    let installed = Rc::new(Cell::new(0));
    let try_install = |s: &mut Store| { let n = installed.clone(); appimage_warning::before(s, move |_| n.set(n.get() + 1)); };
    let press = |s: &mut Store, tip: &str| {
        let over = appimage_warning::over(s);
        let msg = over.iter().flat_map(|n| n.presses()).find(|(t, _, _)| t == tip).map(|(_, _, m)| m.clone()).unwrap_or_else(|| panic!("no {tip} on the card"));
        with_named(true, Some(7), || with_press(Some(7), || (msg.0)(s)));
    };
    try_install(&mut s);
    assert!(appimage_warning::showing(&s) && installed.get() == 0, "the card first, nothing yet");
    let said: Vec<String> = appimage_warning::over(&s).iter().flat_map(|n| n.said()).collect();
    for part in [t!("store-appimage-warn-head"), t!("store-appimage-warn-box"), "tick: Don't show again", "button: Continue", "button: Cancel"] {
        assert!(said.iter().any(|w| w == part), "the card says {part:?}: {said:?}");
    }
    press(&mut s, "Cancel");
    assert!(!appimage_warning::showing(&s) && installed.get() == 0, "Cancel installs nothing");
    try_install(&mut s);
    assert!(appimage_warning::showing(&s), "and it comes again");
    press(&mut s, "Continue");
    assert!(!appimage_warning::showing(&s) && installed.get() == 1, "Continue installs");
    assert!(!s.prefs.warning_off && !crate::store::formats::warning_off_in(&s.prefs.conf), "not ticked: still wanted");
    try_install(&mut s);
    assert!(appimage_warning::showing(&s), "so it comes again");
    appimage_warning::ticked(&mut s, true);
    press(&mut s, "Continue");
    assert_eq!(installed.get(), 2);
    assert!(s.prefs.warning_off && crate::store::formats::warning_off_in(&s.prefs.conf), "the tick is kept");
    try_install(&mut s);
    assert!(!appimage_warning::showing(&s) && installed.get() == 3, "ticked: installs at once, no card");
    let arrived = Rc::new(std::cell::Cell::new(0));
    let count = arrived.clone();
    appimage_warning::before_arriving(&mut s, move |_| count.set(count.get() + 1));
    assert!(appimage_warning::showing(&s) && arrived.get() == 0, "a ticked-away warning still asks for a file that arrives");
    press(&mut s, "Continue");
    assert_eq!(arrived.get(), 0, "one press added a file that arrived");
    s.warn_ok.ripen(1);
    crate::toolkit::window::with_named(true, Some(8), || crate::toolkit::window::with_press(Some(8), || {
        let msg = appimage_warning::over(&s).iter().flat_map(|n| n.presses()).find(|(t, _, _)| t == "Continue").map(|(_, _, m)| m.clone()).unwrap();
        (msg.0)(&mut s);
    }));
    assert_eq!(arrived.get(), 1);
    let mut other = mixed_store("warning-cancel");
    try_install(&mut other);
    appimage_warning::ticked(&mut other, true);
    press(&mut other, "Cancel");
    assert!(!other.prefs.warning_off && !crate::store::formats::warning_off_in(&other.prefs.conf));
}

#[test]
fn a_file_that_arrived_is_added_only_on_a_second_separate_press() {
    let mut s = mixed_store("arrived-twice");
    let added = Rc::new(std::cell::Cell::new(0));
    let file = |s: &mut Store| { let n = added.clone(); appimage_warning::before_arriving(s, move |_| n.set(n.get() + 1)); };
    let press = |s: &mut Store, number: u32| {
        let msg = appimage_warning::over(s).iter().flat_map(|n| n.presses()).find(|(t, _, _)| t == "Continue").map(|(_, _, m)| m.clone()).expect("no card");
        crate::toolkit::window::with_press(Some(number), || (msg.0)(s));
    };
    file(&mut s);
    press(&mut s, 1);
    assert_eq!(added.get(), 0, "one press added it");
    assert!(s.warn_ok.armed());
    press(&mut s, 2);
    assert_eq!(added.get(), 0, "a double click added it");
    s.warn_ok.ripen(1);
    press(&mut s, 1);
    assert_eq!(added.get(), 0, "a held Enter added it");
    file(&mut s);
    assert!(!s.warn_ok.armed(), "another file joins an armed card");
    press(&mut s, 3);
    assert_eq!(added.get(), 0, "one press after a file joined added both");
    s.warn_ok.ripen(2);
    press(&mut s, 4);
    assert_eq!(added.get(), 2, "the second press adds what is on the card");
    let walked = |s: &mut Store| { let n = added.clone(); appimage_warning::before(s, move |_| n.set(n.get() + 10)); };
    walked(&mut s);
    press(&mut s, 5);
    assert_eq!(added.get(), 12, "the person's own walk takes one press");
    walked(&mut s);
    file(&mut s);
    press(&mut s, 6);
    assert_eq!(added.get(), 12, "a file joined the person's own card, and one press added it");
}

#[test]
fn the_card_is_over_the_page_and_nothing_touches() {
    let mut s = mixed_store("layer");
    s.view = View::Home;
    let before = words(&mut s).len();
    appimage_warning::before(&mut s, |_| {});
    for w in [760, 1278, 1920] {
        s.size.across = w as f32;
        let mut ui = Ui::new(s.whole(settings()), Theme::new(false, "#fbc711"));
        ui.lay_at(w, 692);
        let wrong = ui.squeezed_or_touching();
        assert!(wrong.is_empty(), "at {w}: {wrong:?}");
    }
    assert!(words(&mut s).len() > before, "the card is added to the page");
}

fn installed_image(name: &str, file: &str, from: CameFrom) -> (Installed, CameFrom) {
    let path = std::path::PathBuf::from(format!("/home/test/.appimage/{file}"));
    (Installed { id: name.to_lowercase(), name: name.into(), version: String::new(), size: "120 MB".into(), source: Source::AppImage(path) }, from)
}

fn with_installed(s: &mut Store, items: Vec<(Installed, CameFrom)>) {
    let origins = items.iter().filter_map(|(i, f)| match &i.source {
        Source::AppImage(p) => Some((p.clone(), f.clone())),
        _ => None,
    }).collect();
    s.owned = pages::made_up::from(pages::made_up::installed(Some(items.into_iter().map(|i| i.0).collect()), 0, ""), origins);
}

fn tile_key(name: &str) -> String {
    format!("{}:gh:john-smith/{}", listing::TILE, name.to_lowercase().replace(' ', "-"))
}

fn card_press(s: &mut Store, find: impl Fn(&Node<Msg>) -> bool) -> Msg {
    use crate::toolkit::widget::What;
    fn walk(n: &Node<Msg>, find: &dyn Fn(&Node<Msg>) -> bool) -> Option<Msg> {
        if let What::Card(_, Some(m)) = &n.what {
            if find(n) {
                return Some(m.clone());
            }
        }
        n.items().iter().find_map(|i| walk(i, find))
    }
    walk(&s.whole(settings()), &find).expect("the card is on the page")
}

fn press(s: &mut Store, msg: &Msg) {
    use crate::toolkit::window::{with_named, with_press};
    with_named(true, Some(7), || with_press(Some(7), || (msg.0)(s)));
}

fn button_press(s: &mut Store, tip: &str) -> Option<Msg> {
    s.whole(settings()).presses().into_iter().find(|(t, off, _)| t == tip && !off).map(|(_, _, m)| m.clone())
}

fn pixels(s: &mut Store, w: u32, h: u32) -> tiny_skia::Pixmap {
    s.size.across = w as f32;
    let mut ui = Ui::new(s.whole(settings()), Theme::new(false, "#fbc711"));
    let mut pix = tiny_skia::Pixmap::new(w, h).unwrap();
    ui.paint(&mut pix.as_mut(), 1.0);
    pix
}

#[test]
fn discover_takes_one_of_each_in_turn() {
    let mut s = mixed_store("turns");
    s.view = View::Home;
    let all = kinds(&s);
    let images = all.iter().filter(|t| !t.0).count();
    assert_eq!(images, 3);
    assert!(all.iter().filter(|t| t.0).count() > images, "more Flatpaks than AppImages");
    for (n, t) in all.iter().take(2 * images).enumerate() {
        assert_eq!(t.0, n % 2 == 0, "place {n} of {all:?}");
    }
    assert!(all[2 * images..].iter().all(|t| t.0), "the Flatpaks go on alone");
    let mut few = (*s.apps).clone();
    few.retain(|id, _| !POPULAR.contains(&id.as_str()) || id == POPULAR[0]);
    s.apps = Rc::new(few);
    let all = kinds(&s);
    assert_eq!(all.iter().map(|t| t.0).collect::<Vec<_>>(), [true, false, false, false], "one Flatpak, then the AppImages on alone");
    s.prefs.show = Show::AppImages;
    assert_eq!(kinds(&s).len(), 3);
}

#[test]
fn the_headline_counts_what_is_chosen_and_names_where() {
    let count = |n: usize| t!("store-grid-apps-count", n = n, count = crate::common::thousands(n as u64));
    let said = |s: &mut Store, starts: &str| words(s).iter().filter(|w| w.starts_with(starts)).count();
    let mut s = mixed_store("headline");
    let (flat, listed) = (s.apps.len(), s.appimagehub.list.as_ref().unwrap().len());
    s.view = View::Home;
    for (show, want) in [(Show::All, format!("{} to choose from on Flathub and AppImageHub; ", count(flat + listed))),
                         (Show::Flatpaks, format!("{} to choose from on Flathub; ", count(flat))),
                         (Show::AppImages, format!("{} to choose from on AppImageHub.", count(listed)))] {
        s.prefs.show = show;
        assert_eq!(said(&mut s, &want), 1, "{show:?}: {want}");
        assert_eq!(words(&mut s).iter().filter(|w| w.contains(" to choose from")).count(), 1, "{show:?}: one headline");
    }
    s.prefs.show = Show::All;
    s.appimagehub.list = None;
    assert_eq!(said(&mut s, &format!("{} to choose from on Flathub; ", count(flat))), 1);
    s.appimagehub.list = Some(Rc::new(feed()));
    for view in [views()[1].clone()] {
        s.view = view.clone();
        for show in [Show::All, Show::Flatpaks, Show::AppImages] {
            s.prefs.show = show;
            let n = kinds(&s).len();
            assert!(n > 0, "{} {show:?}", view.nav_key());
            assert_eq!(said(&mut s, &count(n)), 1, "{} {show:?}: {n}", view.nav_key());
        }
    }
    s.view = views()[1].clone();
    let by = |s: &mut Store, show| { s.prefs.show = show; kinds(s).len() };
    let (both, flatpaks, appimages) = (by(&mut s, Show::All), by(&mut s, Show::Flatpaks), by(&mut s, Show::AppImages));
    assert!(flatpaks > 0 && appimages > 0 && both == flatpaks + appimages);
}

#[test]
fn an_appimage_tile_opens_its_page_and_back_returns_to_where_it_was() {
    for view in views().into_iter().chain([View::Search("photos".into())]) {
        let mut s = mixed_store("opens");
        s.prefs.search_in = vec![SearchIn::AppImage];
        s.view = view.clone();
        crate::store::github::asked_so_far();
        let grid = pixels(&mut s, 1278, 692);
        assert!(crate::store::github::asked_so_far().is_empty(), "{}: drawing a grid asks GitHub nothing", view.nav_key());
        let name = kinds(&s).into_iter().find(|t| !t.0).expect("an AppImage on the page").1;
        let press_tile = card_press(&mut s, |n| n.key.as_deref() == Some(&tile_key(&name)));
        press(&mut s, &press_tile);
        let mut asked = crate::store::github::asked_so_far();
        asked.sort();
        let repo = format!("/repos/john-smith/{}", name.to_lowercase().replace(' ', "-"));
        assert_eq!(asked, [repo.clone(), format!("{repo}/releases?per_page=5")], "{}: two questions, on opening", view.nav_key());
        assert_eq!(s.image.as_ref().map(|f| f.name.as_str()), Some(name.as_str()));
        assert!(s.view == view, "the place it was opened from is still the view");
        let said = words(&mut s);
        assert!(said.contains(&name) && said.iter().any(|w| w == "Facts") && said.iter().any(|w| w == "About"), "{said:?}");
        assert!(said.iter().any(|w| w == &t!("store-back-results").to_string() || w == &pages::links::back_name(&view)), "the way back names the place");
        let (page, side) = (pixels(&mut s, 1278, 692), crate::store::side::side_width() as u32);
        assert!(page.data().chunks(1278 * 4).zip(grid.data().chunks(1278 * 4)).all(|(a, b)| a[..side as usize * 4] == b[..side as usize * 4]),
                "{}: the side bar looks as it did", view.nav_key());
        let back = pages::links::back_name(&view);
        let leave = card_press(&mut s, |n| n.said() == [back.clone()]);
        press(&mut s, &leave);
        assert!(s.image.is_none() && s.view == view);
        assert!(words(&mut s).iter().all(|w| w != "Facts"));
    }
    let mut s = mixed_store("leaves");
    s.view = View::Home;
    pages::image_page::open(&mut s, found("Photos Plus", &[]));
    s.select_nav("installed");
    assert!(s.image.is_none() && s.view == View::Installed);
    pages::image_page::open(&mut s, found("Photos Plus", &[]));
    s.typed("zebra".into());
    assert!(s.image.is_none() && matches!(s.view, View::Search(_)));
    crate::store::github::asked_so_far();
    pages::image_page::open(&mut s, Found { name: "Elsewhere".into(), site: "https://example.org/get".into(), listed: true, ..Found::default() });
    assert!(crate::store::github::asked_so_far().is_empty());
}

fn answered(s: &mut Store, f: &Found) {
    let release = github::Release { tag: "v1.2".into(), published: Some(1_780_000_000), files: vec![
        github::Download { name: format!("{}-1.2-x86_64.AppImage", f.name), url: "https://example.org/a".into(), size: 123_000_000, kind: github::Kind::AppImage, sha256: None },
        github::Download { name: format!("{}.flatpak", f.name), url: "https://example.org/f".into(), size: 98_000_000, kind: github::Kind::Flatpak, sha256: None }] };
    let project = github::Project { stars: Some(4210), pushed: Some(1_780_100_000), created: Some(1_500_000_000) };
    s.github = pages::made_up::looked_at(pages::GitHubPage::default(), &f.repo, project, Some(release));
}

#[test]
fn an_appimage_page_keeps_its_places_in_every_state() {
    use crate::store::app_page::{ACTION_PLACE, FACTS_PLACE, MAIN_ACTION};
    use crate::store::pages::image_page::MAIN_LINK;
    let f = found("Photos Plus", &[]);
    let site = Found { name: "Elsewhere".into(), site: "https://example.org/get".into(), listed: true, ..Found::default() };
    for across in [820u32, 1278, 1720] {
        let mut s = mixed_store("places");
        s.image = Some(f.clone());
        let held = [ACTION_PLACE, FACTS_PLACE];
        let first = places(&mut s, across);
        let want: Vec<Spot> = held.iter().map(|k| first.iter().find(|(id, _)| id == k).unwrap_or_else(|| panic!("{k}")).1).collect();
        let mut states: Vec<Store> = Vec::new();
        for step in 0..5 {
            let mut t = mixed_store("places");
            t.image = Some(f.clone());
            match step {
                0 => answered(&mut t, &f),
                1 => {
                    answered(&mut t, &f);
                    t.dials.insert("gh:john-smith/photos-plus".into(), Dial::default());
                }
                2 => {
                    answered(&mut t, &f);
                    let mut d = Dial::default();
                    d.finish(true, "");
                    t.dials.insert("gh:john-smith/photos-plus".into(), d);
                }
                3 => {
                    answered(&mut t, &f);
                    with_installed(&mut t, vec![installed_image("Photos Plus", "Photos_Plus-1.2.AppImage", CameFrom::GitHub("john-smith/photos-plus".into()))]);
                }
                _ => {
                    t.words.said.insert("gh:john-smith/photos-plus".into(), ("The release could not be fetched. ".repeat(5), Tone::Problem));
                }
            }
            states.push(t);
        }
        for (n, t) in states.iter_mut().enumerate() {
            let all = places(t, across);
            for (k, w) in held.iter().zip(&want) {
                assert_eq!(all.iter().find(|(id, _)| id == k).unwrap().1, *w, "{across} wide, state {n}: {k}");
            }
            let pill = all.iter().find(|(id, _)| id == MAIN_ACTION).map(|(_, r)| *r);
            if n == 1 || n == 2 {
                assert!(pill.is_none(), "{n}: the ring or the spinner stands in the pill's room");
            } else {
                assert_eq!(pill, Some(want[0]), "{across} wide, state {n}: the pill fills the room");
            }
        }
        let mut t = mixed_store("places");
        t.image = Some(site.clone());
        let all = places(&mut t, across);
        assert!(all.iter().all(|(id, _)| id != MAIN_ACTION), "no pill without GitHub");
        let tips: Vec<String> = t.whole(settings()).presses().into_iter().map(|(tip, _, _)| tip).collect();
        assert!(tips.contains(&t!("store-from-site-open").to_string()) && !tips.iter().any(|tip| tip.starts_with("Install")), "{tips:?}");
        let link = all.iter().find(|(id, _)| id == MAIN_LINK).map(|(_, r)| *r).expect("the link is in the main room");
        assert!(link.x >= want[0].x && link.x + link.w <= want[0].x + want[0].w + 0.5 && link.y >= want[0].y, "{across}: inside the main room");
    }
}

#[test]
fn an_installed_appimage_shows_open_on_its_tile_and_its_page() {
    use crate::store::pages::image_tile::{standing, started_so_far, Standing};
    let mut s = mixed_store("installed");
    s.view = View::Home;
    let obsidian = found("Obsidian", &[]);
    let file = std::path::PathBuf::from("/home/test/.appimage/Obsidian-1.5-x86_64.AppImage");
    assert_eq!(standing(&s, &obsidian), Standing::Absent);
    assert!(button_press(&mut s, "Install Obsidian").is_some() && button_press(&mut s, "Open Obsidian").is_none());
    with_installed(&mut s, vec![
        installed_image("Obsidian", "Obsidian-1.5-x86_64.AppImage", CameFrom::GitHub("John-Smith/obsidian".into())),
        installed_image("VLC", "VLC-3.0.AppImage", CameFrom::GitHub("somebody-else/vlc".into())),
        installed_image("Keepassxc", "KeePassXC-2.7.AppImage", CameFrom::NotKnown),
    ]);
    assert_eq!(standing(&s, &obsidian), Standing::Here(file.clone()), "the same project, in any case");
    assert_eq!(standing(&s, &found("VLC", &[])), Standing::Absent, "another project of the same name is not it");
    assert!(matches!(standing(&s, &found("KeePassXC", &[])), Standing::Here(_)), "one added by hand, by its name");
    assert_eq!(standing(&s, &Found { name: "Elsewhere".into(), site: "https://example.org/get".into(), ..Found::default() }), Standing::Absent);
    assert!(button_press(&mut s, "Open Obsidian").is_some() && button_press(&mut s, "Install Obsidian").is_none());
    assert!(button_press(&mut s, "Install VLC").is_some() && button_press(&mut s, "Open VLC").is_none());
    let boxed_start = |f: &std::path::Path| vec!["trindle-boxed".to_string(), "--appimage".to_string(), f.display().to_string()];
    started_so_far();
    let open = button_press(&mut s, "Open Obsidian").unwrap();
    (open.0)(&mut s);
    assert_eq!(started_so_far(), [boxed_start(&file)], "the tile's Open starts the file Installed lists, in its box");
    answered(&mut s, &obsidian);
    s.image = Some(obsidian.clone());
    let tips: Vec<String> = s.whole(settings()).presses().into_iter().map(|(tip, _, _)| tip).collect();
    assert!(tips.iter().any(|t| t == "Open") && !tips.iter().any(|t| t == "Install"), "{tips:?}");
    assert!(words(&mut s).iter().any(|w| w == "Installed"), "and says it is installed");
    (button_press(&mut s, "Open").unwrap().0)(&mut s);
    assert_eq!(started_so_far(), [boxed_start(&file)], "the page's Open too");
    s.image = None;
    s.view = View::Installed;
    let opens: Vec<Msg> = s.whole(settings()).presses().into_iter().filter(|(t, off, _)| t == t!("store-app-open-round") && !off).map(|(_, _, m)| m.clone()).collect();
    assert!(!opens.is_empty(), "Installed has Open");
    for m in opens {
        (m.0)(&mut s);
    }
    assert!(started_so_far().contains(&boxed_start(&file)), "Installed starts it the same way");
}

#[test]
fn the_page_s_install_shows_the_warning_first() {
    let mut s = mixed_store("page-warning");
    let f = found("Photos Plus", &[]);
    answered(&mut s, &f);
    s.image = Some(f);
    let install = button_press(&mut s, "Install").expect("the page has Install");
    press(&mut s, &install);
    assert!(appimage_warning::showing(&s), "the card comes first");
    assert!(s.dials.is_empty() && s.working == 0, "nothing started");
}

#[test]
fn a_tile_in_the_middle_of_a_mixed_grid_behaves_while_it_goes_in() {
    let key = "gh:john-smith/vlc";
    let action = format!("{}:{key}", listing::TILE_ACTION);
    let mut s = mixed_store("going");
    s.view = View::Home;
    let before = places(&mut s, 1278);
    let tiles = |all: &[(String, Spot)]| -> Vec<(String, Spot)> { all.iter().filter(|(id, _)| id.starts_with("apps-tile")).cloned().collect() };
    assert!(tiles(&before).iter().any(|(id, _)| *id == action), "the tile's action is keyed for its place");
    let order: Vec<bool> = kinds(&s).iter().map(|t| t.0).collect();
    let at = kinds(&s).iter().position(|t| t.1 == "VLC").unwrap();
    assert!(order[..at].iter().any(|f| *f) && order[at..].iter().any(|f| *f), "VLC is in the middle of the Flatpaks");
    s.dials.insert(key.into(), Dial::default());
    assert!(s.moving(), "the window keeps moving the ring");
    assert!(button_press(&mut s, "Install VLC").is_none(), "no second Install while it goes in");
    assert!(button_press(&mut s, "Install Obsidian").is_some(), "the others are as they were");
    let during = places(&mut s, 1278);
    for (id, r) in tiles(&before) {
        assert_eq!(during.iter().find(|(i, _)| *i == id).map(|(_, r)| *r), Some(r), "{id} has not moved");
    }
    assert!(during.iter().any(|(id, _)| *id == action), "and its button is where it was");
    s.dials.get_mut(key).unwrap().finish(true, "");
    assert!(!s.moving());
    assert!(button_press(&mut s, "Install VLC").is_none());
    with_installed(&mut s, vec![installed_image("VLC", "VLC-3.0.AppImage", CameFrom::GitHub("john-smith/vlc".into()))]);
    assert!(button_press(&mut s, "Open VLC").is_some() && button_press(&mut s, "Install VLC").is_none());
    let mut t = mixed_store("failed");
    t.view = View::Home;
    let mut d = Dial::default();
    d.finish(false, "");
    t.dials.insert(key.into(), d);
    assert!(button_press(&mut t, "Install VLC").is_some());
    let f = found("VLC", &[]);
    s.owned = Default::default();
    s.dials.insert(key.into(), Dial::default());
    s.image = Some(f);
    assert!(words(&mut s).iter().any(|w| w == &t!("store-app-state-downloading").to_string()));
}

fn iconed(s: &mut Store, rows: &mut [Found]) {
    for (n, f) in rows.iter_mut().enumerate() {
        f.icon = format!("https://example.org/icons/{n}.png");
        s.heard.shots.insert(f.icon.clone(), Some(Rc::new(image::open(icon(n)).unwrap())));
    }
}

pub(super) fn mixed_and_image_pages() {
    const LONG: &str = "A private and flexible note-taking app that works on top of a folder of plain files, with links between notes and a graph of them";
    let mut rows: Vec<Found> = ["Obsidian", "VLC", "Audacity", "Bitwarden", "Joplin"].iter().map(|n| Found { summary: LONG.into(), stars: Some(4210), ..found(n, &[]) }).collect();
    let mut s = mixed_store("pages");
    iconed(&mut s, &mut rows);
    s.appimagehub.list = Some(Rc::new(rows.clone()));
    s.view = View::Home;
    shoot("discover-mixed", &mut s);
    let f = rows[0].clone();
    let key = "gh:john-smith/obsidian";
    s.image = Some(f.clone());
    shoot("image-page-looking", &mut s);
    answered(&mut s, &f);
    shoot("image-page-not-installed", &mut s);
    s.dials.insert(key.into(), { let mut d = Dial::default(); d.within(0.42); d });
    shoot("image-page-installing", &mut s);
    s.dials.clear();
    with_installed(&mut s, vec![installed_image("Obsidian", "Obsidian-1.5-x86_64.AppImage", CameFrom::GitHub("john-smith/obsidian".into()))]);
    shoot("image-page-installed", &mut s);
    s.view = View::Search("o".into());
    shoot("image-page-from-results", &mut s);
    s.view = View::Home;
    s.owned = Default::default();
    s.words.said.insert(key.into(), ("The release could not be fetched: GitHub did not answer.".into(), Tone::Problem));
    shoot("image-page-failed", &mut s);
    s.words.said.clear();
    s.github = pages::made_up::unreleased(pages::GitHubPage::default(), "john-smith/obsidian");
    shoot("image-page-nothing-to-install", &mut s);
    s.image = Some(Found { name: "Elsewhere".into(), site: "https://example.org/get".into(), summary: LONG.into(), listed: true, ..Found::default() });
    shoot("image-page-not-on-github", &mut s);
    s.view = View::Home;
    s.image = None;
    s.dials.insert("gh:john-smith/vlc".into(), { let mut d = Dial::default(); d.within(0.42); d });
    with_installed(&mut s, vec![installed_image("Joplin", "Joplin-2.9.AppImage", CameFrom::GitHub("john-smith/joplin".into()))]);
    shoot("discover-mixed-going-in", &mut s);
}

#[test]
#[ignore = "makes the pictures of the Flatpaks and AppImages side by side"]
fn shoot_flatpaks_and_appimages_side_by_side() {
    mixed_and_image_pages();
    let mut named_feed: Vec<Found> = ["Obsidian", "VLC", "Audacity", "Bitwarden", "Joplin", "Cura", "KeePassXC", "Darktable"].iter().enumerate()
        .map(|(n, name)| Found { summary: LINES[n % LINES.len()].into(), ..found(name, &[categories()[0].0]) }).collect();
    let shot = |name: &str, s: &mut Store, full: bool| {
        let w = 1278u32;
        s.size.across = w as f32;
        s.size.tall = 692.0;
        let mut ui = Ui::new(s.whole(settings()), Theme::new(false, "#fbc711"));
        let h = (ui.natural_height(w as f32).ceil() as u32).clamp(692, if full { 2600 } else { 692 });
        let mut pix = tiny_skia::Pixmap::new(w, h).unwrap();
        ui.paint(&mut pix.as_mut(), 1.0);
        std::fs::create_dir_all(folder()).unwrap();
        pix.save_png(folder().join(format!("apps-{name}.png"))).unwrap();
    };
    let mut s = mixed_store("shots");
    iconed(&mut s, &mut named_feed);
    s.appimagehub.list = Some(Rc::new(named_feed));
    for (name, show) in [("discover-both", Show::All), ("discover-flatpaks", Show::Flatpaks), ("discover-appimages", Show::AppImages)] {
        s.prefs.show = show;
        s.view = View::Home;
        shot(name, &mut s, true);
    }
    for (name, place) in [("results-flatpak", SearchIn::Flatpak), ("results-appimage", SearchIn::AppImage)] {
        results_in(&mut s, place, "o");
        shot(name, &mut s, true);
    }
    s.view = View::Home;
    appimage_warning::before(&mut s, |_| {});
    shot("discover-warning", &mut s, false);
    appimage_warning::ticked(&mut s, true);
    shot("discover-warning-ticked", &mut s, false);
    appimage_warning::cancel(&mut s);
    (s.appimagehub.list, s.online) = (Some(Rc::new(Vec::new())), false);
    shot("discover-offline-both", &mut s, true);
    s.prefs.show = Show::AppImages;
    shot("discover-offline-appimages", &mut s, false);
}

fn with_debian(name: &str) -> Store {
    use crate::store::debian_apps::DebianApp;
    let mut s = mixed_store(name);
    let code = categories()[0].0;
    let mut gimp = DebianApp::made_up("gimp", "GIMP", &[code]);
    gimp.desktop = "gimp".into();
    s.deb_apps = crate::store::debian::Kept::with(vec![gimp, DebianApp::made_up("krita", "Krita Photos", &[code])], &["gimp"]);
    s
}

fn debian_names(s: &Store) -> Vec<String> {
    mixed::tiles(s).into_iter().filter_map(|t| match t {
        Tile::Debian(d) => Some(d.name.clone()),
        _ => None,
    }).collect()
}

#[test]
fn debian_apps_are_listed_as_the_selector_chooses() {
    let mut s = with_debian("debian-filter");
    for view in views() {
        s.view = view.clone();
        for (show, want) in [(Show::All, true), (Show::Debian, true), (Show::Flatpaks, false), (Show::AppImages, false)] {
            s.prefs.show = show;
            assert_eq!(!debian_names(&s).is_empty(), want, "{} {show:?}", view.nav_key());
        }
    }
    results_in(&mut s, SearchIn::Debian, "photos");
    assert_eq!(debian_names(&s), ["Krita Photos"], "a search looks in Debian's names");
    s.view = View::Home;
    let count = |n: usize| t!("store-grid-apps-count", n = n, count = crate::common::thousands(n as u64));
    let (flat, listed) = (s.apps.len(), s.appimagehub.list.as_ref().unwrap().len());
    s.prefs.show = Show::All;
    let all = format!("{} to choose from on Flathub, AppImageHub and in Debian; ", count(flat + listed + 2));
    assert!(words(&mut s).iter().any(|w| w.starts_with(&all)), "{all}");
    s.prefs.show = Show::Debian;
    assert!(words(&mut s).iter().any(|w| *w == t!("store-grid-home-debian", apps = count(2))));
    assert_eq!(debian_names(&s), ["GIMP", "Krita Photos"], "Discover shows the popular ones, in their order");
}

#[test]
fn debian_alone_needs_no_flathub() {
    let mut s = with_debian("debian-alone");
    s.apps = Rc::new(Default::default());
    s.prefs.show = Show::Debian;
    s.view = View::Category(categories()[0].0.to_string());
    assert!(!s.awaiting());
    assert!(button_press(&mut s, &t!("store-debian-install", name = "Krita Photos")).is_some());
    s.deb_apps = Default::default();
    assert!(words(&mut s).iter().any(|w| w == t!("store-debian-no-list")));
    s.prefs.show = Show::All;
    assert!(s.awaiting(), "the others still wait for Flathub");
}

#[test]
fn without_flatpak_discover_waits_for_no_flathub_and_names_none() {
    let mut s = with_debian("no-flatpak-discover");
    s.flatpak = false;
    s.apps = Rc::new(Default::default());
    for show in [Show::All, Show::Flatpaks, Show::AppImages, Show::Debian] {
        s.prefs.show = show;
        for view in [View::Home, View::Category(categories()[0].0.to_string())] {
            s.view = view.clone();
            assert!(!s.awaiting(), "{show:?} {}", view.nav_key());
            let said = words(&mut s);
            assert!(!said.iter().any(|w| w.contains("Flathub") || w.contains("Flatpak")), "{show:?} {}: {said:?}", view.nav_key());
        }
    }
    assert_eq!(Show::offered(false), [Show::All, Show::AppImages, Show::Debian]);
    assert_eq!(Show::offered(true), Show::ALL);
    (s.prefs.show, s.view) = (Show::All, View::Home);
    let n = s.appimagehub.list.as_ref().unwrap().len() + 2;
    let line = format!("{} to choose from on AppImageHub and in Debian; ", t!("store-grid-apps-count", n = n, count = crate::common::thousands(n as u64)));
    assert!(words(&mut s).iter().any(|w| w.starts_with(&line)), "{line}");
    (s.appimagehub.list, s.deb_apps) = (None, Default::default());
    assert!(words(&mut s).contains(&t!("store-source-fetching").to_string()));
}

#[test]
fn a_debian_tile_offers_what_can_be_done_with_it() {
    let mut s = with_debian("debian-tile");
    s.prefs.show = Show::Debian;
    s.view = View::Category(categories()[0].0.to_string());
    let tips = |s: &mut Store| -> Vec<(String, bool)> { s.whole(settings()).presses().into_iter().map(|(t, off, _)| (t, off)).collect() };
    let now = tips(&mut s);
    for (tip, off) in [(t!("store-debian-install", name = "Krita Photos"), false), (t!("store-debian-remove-all", name = "GIMP"), false),
                       (t!("store-list-open", name = "GIMP"), false)] {
        assert!(now.contains(&(tip.clone(), off)), "{tip}: {now:?}");
    }
    assert!(!now.iter().any(|(t, _)| *t == t!("store-debian-install", name = "GIMP")), "no Install for one already in");
    assert!(!now.iter().any(|(t, _)| t.contains("everyone") && t.contains("Krita")), "for everyone only where it is");
    let apps = s.deb_apps.apps.clone();
    s.deb_apps = crate::store::debian::Kept::with((*apps).clone(), &[]).with_boxed(&["gimp"]);
    let boxed = tips(&mut s);
    for tip in [t!("store-debian-remove", name = "GIMP"), t!("store-list-open", name = "GIMP")] {
        assert!(boxed.contains(&(tip.clone(), false)), "{tip}: {boxed:?}");
    }
    assert!(!boxed.iter().any(|(t, _)| *t == t!("store-debian-remove-all", name = "GIMP") || *t == t!("store-debian-install", name = "GIMP")));
    s.deb_apps = crate::store::debian::Kept::with((*apps).clone(), &["gimp"]).with_boxed(&["gimp"]);
    assert!(tips(&mut s).iter().any(|(t, _)| *t == t!("store-debian-remove-all", name = "GIMP")));
    s.deb_apps = crate::store::debian::Kept::with((*apps).clone(), &["gimp"]);
    s.other = Some(crate::common::updating::Who::System);
    let waiting = tips(&mut s);
    assert!(waiting.contains(&(t!("store-debian-install", name = "Krita Photos"), true)));
    assert!(waiting.contains(&(t!("store-debian-remove-all", name = "GIMP"), true)));
    assert!(waiting.contains(&(t!("store-list-open", name = "GIMP"), false)));
    s.other = None;
    s.dials.insert(crate::store::debian::key_of("krita"), Dial::default());
    s.busy.insert(crate::store::debian::key_of("krita"), "install");
    let going = tips(&mut s);
    assert!(!going.iter().any(|(t, _)| *t == t!("store-debian-install", name = "Krita Photos")));
    assert!(s.moving());
}

fn named_store(name: &str) -> Store {
    let mut s = with_debian(name);
    s.flatpak = true;
    let _ = std::fs::remove_dir_all(s.prefs.conf.parent().unwrap());
    s
}

fn reopened(name: &str) -> Store {
    let mut s = with_debian(name);
    s.flatpak = true;
    s
}

fn debian_only_store() -> Store {
    let mut s = with_debian("search-places");
    s.flatpak = true;
    s
}

#[test]
fn each_place_of_the_search_box_shows_its_own_results() {
    let mut s = debian_only_store();
    let kind_of = |s: &Store| -> (bool, bool, bool) {
        let t = mixed::tiles(s);
        (t.iter().any(|t| matches!(t, Tile::Flat(_))), t.iter().any(|t| matches!(t, Tile::Image(_))), t.iter().any(|t| matches!(t, Tile::Debian(_))))
    };
    for (place, want) in [(SearchIn::Flatpak, (true, false, false)), (SearchIn::AppImage, (false, true, false)),
                          (SearchIn::Debian, (false, false, true)), (SearchIn::GitHub, (false, false, false))] {
        s.typed("photos".into());
        s.search_in(vec![place]);
        assert!(matches!(s.view, View::Search(_)), "{place:?}");
        assert_eq!(kind_of(&s), want, "{place:?}");
        assert!(named(&places(&mut s, 1278), &[SELECTOR]).is_empty(), "{place:?}: no selector");
        assert_eq!(s.github_results(), place == SearchIn::GitHub, "{place:?}");
        assert_eq!(crate::store::formats::search_in_of(&s.prefs.conf, true), [place], "{place:?}: kept");
    }
    crate::store::github::asked_so_far();
    s.typed("zebra".into());
    assert!(crate::store::github::asked_so_far().is_empty(), "typing asks GitHub nothing");
    assert_eq!(s.github.text, "zebra");
    s.apps = Rc::new(Default::default());
    for (place, awaits) in [(SearchIn::Flatpak, true), (SearchIn::AppImage, false), (SearchIn::Debian, false), (SearchIn::GitHub, false)] {
        s.prefs.search_in = vec![place];
        assert_eq!(s.awaiting(), awaits, "{place:?}");
    }
}

fn tile_lines(s: &mut Store) -> Vec<String> {
    words(s).into_iter().filter(|w| ["Flatpak: ", "AppImage: ", "Debian: "].iter().any(|p| w.starts_with(p))).collect()
}

#[test]
fn two_places_give_one_list_and_each_result_names_its_place() {
    let mut s = debian_only_store();
    s.typed("photos".into());
    s.search_in(vec![SearchIn::Flatpak, SearchIn::Debian]);
    assert_eq!(s.search_chosen(), [SearchIn::Flatpak, SearchIn::Debian]);
    let tiles = mixed::tiles(&s);
    assert!(tiles.iter().any(|t| matches!(t, Tile::Flat(_))) && tiles.iter().any(|t| matches!(t, Tile::Debian(_))), "both places' tiles are in the one list");
    assert!(!tiles.iter().any(|t| matches!(t, Tile::Image(_))), "a place not picked has none");
    let lines = tile_lines(&mut s);
    assert!(lines.iter().any(|l| l.starts_with("Flatpak: ")) && lines.iter().any(|l| l.starts_with("Debian: ")), "{lines:?}");
    s.search_in(vec![SearchIn::AppImage, SearchIn::Debian, SearchIn::Flatpak]);
    assert!(tile_lines(&mut s).iter().any(|l| l.starts_with("AppImage: ")), "a third place joins the list");
    s.search_in(vec![SearchIn::Debian, SearchIn::GitHub]);
    let said = words(&mut s);
    assert!(said.iter().any(|w| *w == t!("store-gh-search-card")) && said.iter().any(|w| w.starts_with("Debian: ")), "{said:?}");
    assert!(!mixed::tiles(&s).is_empty() && s.github_results() && s.search_chosen().len() == 2);
}

#[test]
fn a_place_that_fails_leaves_the_others_results() {
    let mut s = debian_only_store();
    s.typed("photos".into());
    s.search_in(vec![SearchIn::Flatpak, SearchIn::Debian]);
    s.apps = Rc::new(Default::default());
    s.failed = Some("no answer".into());
    assert!(!s.awaiting(), "Flathub failing does not hold the page up");
    assert_eq!(debian_names(&s), ["Krita Photos"], "Debian's results show");
    let said = words(&mut s);
    assert!(said.contains(&t!("store-source-failed", source = "Flatpak")), "{said:?}");
    assert!(said.iter().any(|w| w.starts_with("Debian: ")), "{said:?}");
    s.search_in(vec![SearchIn::Flatpak]);
    assert!(s.awaiting());
    s.failed = None;
    s.search_in(vec![SearchIn::AppImage, SearchIn::Debian]);
    s.appimagehub.list = Some(Rc::new(Vec::new()));
    let said = words(&mut s);
    assert!(said.contains(&t!("store-source-failed", source = "AppImage")) && said.iter().any(|w| w.starts_with("Debian: ")), "{said:?}");
    assert!(!said.contains(&t!("store-browse-failed").to_string()), "the long line is for AppImages alone: {said:?}");
    s.apps = stocked().apps;
    s.deb_apps = Default::default();
    s.search_in(vec![SearchIn::Flatpak, SearchIn::Debian]);
    s.typed("app".into());
    let said = words(&mut s);
    assert!(said.contains(&t!("store-source-failed", source = "Debian")), "{said:?}");
    assert!(!said.contains(&t!("store-debian-no-list").to_string()), "{said:?}");
    assert!(mixed::tiles(&s).iter().any(|t| matches!(t, Tile::Flat(_))));
}

fn spinners(n: &Node<Msg>) -> usize {
    usize::from(matches!(n.what, crate::toolkit::widget::What::Spinner { .. })) + n.items().iter().map(spinners).sum::<usize>()
}

#[test]
fn a_list_on_its_way_is_never_said_to_have_no_match() {
    let mut s = debian_only_store();
    s.search_in(vec![SearchIn::Flatpak, SearchIn::Debian]);
    s.apps = Rc::new(Default::default());
    s.failed = None;
    s.typed("zzzz".into());
    let said = words(&mut s);
    assert!(said.contains(&t!("store-source-fetching").to_string()), "{said:?}");
    assert!(!said.iter().any(|w| w.starts_with("No apps match")), "{said:?}");
    assert_eq!(spinners(&s.whole(settings())), 1);
    s.typed("photos".into());
    assert!(!mixed::tiles(&s).is_empty());
    assert_eq!(spinners(&s.whole(settings())), 1, "a quiet spinner while Flathub's list comes");
    s.apps = stocked().apps;
    s.search_in(vec![SearchIn::AppImage, SearchIn::Flatpak]);
    s.appimagehub.list = None;
    s.typed("zzzz".into());
    assert!(words(&mut s).contains(&t!("store-source-fetching").to_string()));
    s.appimagehub.list = Some(Rc::new(Vec::new()));
    let said = words(&mut s);
    assert!(said.iter().any(|w| w.starts_with("No apps match")), "{said:?}");
    assert_eq!(spinners(&s.whole(settings())), 0);
}

#[test]
fn a_flathub_that_did_not_answer_in_a_mix_can_be_tried_again() {
    let mut s = debian_only_store();
    s.search_in(vec![SearchIn::Flatpak, SearchIn::Debian]);
    s.apps = Rc::new(Default::default());
    s.failed = Some("no answer".into());
    s.typed("photos".into());
    s.online = true;
    assert!(button_press(&mut s, t!("store-wait-try-again")).is_some());
    assert_eq!(spinners(&s.whole(settings())), 0, "a failure is not a wait");
    s.online = false;
    assert!(button_press(&mut s, t!("store-wait-try-again")).is_none());
}

#[test]
fn debian_s_first_read_is_a_list_on_its_way() {
    let mut s = debian_only_store();
    s.search_in(vec![SearchIn::Flatpak, SearchIn::Debian]);
    s.deb_apps = Default::default();
    s.deb_apps.reading = true;
    s.typed("zzzz".into());
    let said = words(&mut s);
    assert!(said.contains(&t!("store-source-fetching").to_string()), "{said:?}");
    assert!(!said.contains(&t!("store-source-failed", source = "Debian")) && !said.iter().any(|w| w.starts_with("No apps match")), "{said:?}");
    assert_eq!(spinners(&s.whole(settings())), 1);
    s.deb_apps.reading = false;
    let said = words(&mut s);
    assert!(said.contains(&t!("store-source-failed", source = "Debian")), "{said:?}");
    assert_eq!(spinners(&s.whole(settings())), 0);
}

fn lit(s: &Store, words: &str) -> Option<bool> {
    fn find(n: &Node<Msg>, words: &str) -> Option<bool> {
        if let crate::toolkit::widget::What::Button { words: Some(w), on, .. } = &n.what {
            if w == words { return Some(on.unwrap_or(false)); }
        }
        n.items().iter().find_map(|i| find(i, words))
    }
    find(&s.whole(settings()), words)
}

#[test]
fn a_place_switched_on_has_no_tick() {
    let mut s = named_store("no-tick");
    s.typed("photos".into());
    s.search_in(vec![SearchIn::Flatpak, SearchIn::Debian]);
    for (tip, on) in [("Flatpak", true), ("Debian", true), ("AppImage", false), ("GitHub", false), ("All", false)] {
        assert_eq!(lit(&s, tip), Some(on), "{tip}");
    }
    assert!(button_press(&mut s, "\u{2713} Flatpak").is_none());
}

#[test]
fn a_toggle_is_the_same_size_on_or_off() {
    use crate::toolkit::widget::{button, row, word_button};
    let mut s = named_store("same-size");
    s.typed("photos".into());
    let keys = [crate::store::draw::SEARCH_IN];
    s.search_in(vec![SearchIn::Debian]);
    let off = named(&places(&mut s, 1278), &keys);
    s.search_in(vec![SearchIn::Flatpak, SearchIn::AppImage, SearchIn::GitHub, SearchIn::Debian]);
    let on = named(&places(&mut s, 1278), &keys);
    assert_eq!(off.len(), 5);
    assert_eq!(off, on, "Apps' buttons and All are the same size, in the same place, on or off");
    let kinds: [fn(bool, &str) -> Node<Msg>; 2] = [
        |on, key| word_button("Photo editor").on(on).key(key),
        |on, key| button("view-list-symbolic", "List").on(on).key(key),
    ];
    for (i, make) in kinds.iter().enumerate() {
        let drawn = |on: bool| {
            let mut ui = Ui::new(row(vec![make(false, "t:a"), make(on, "t:b"), make(false, "t:c")]).gap(4.0), Theme::new(false, "#fbc711"));
            ui.places_at((600, 200))
        };
        assert_eq!(drawn(false), drawn(true), "kind {i}: on and off are drawn the same size");
    }
}

#[test]
fn the_mix_of_places_is_kept_and_the_last_one_stays_on() {
    let mut s = debian_only_store();
    s.typed("photos".into());
    s.search_in(vec![SearchIn::Flatpak]);
    s.toggle_search(SearchIn::GitHub);
    s.toggle_search(SearchIn::Debian);
    assert_eq!(s.search_chosen(), [SearchIn::Flatpak, SearchIn::GitHub, SearchIn::Debian]);
    assert_eq!(crate::store::formats::search_in_of(&s.prefs.conf, true), [SearchIn::Flatpak, SearchIn::GitHub, SearchIn::Debian], "kept");
    s.toggle_search(SearchIn::Flatpak);
    s.toggle_search(SearchIn::GitHub);
    s.toggle_search(SearchIn::Debian);
    assert_eq!(s.search_chosen(), [SearchIn::Debian], "the last place on cannot be switched off");
    s.toggle_search(SearchIn::AppImage);
    let github = button_press(&mut s, "GitHub").expect("a button for GitHub");
    press(&mut s, &github);
    assert_eq!(s.search_chosen(), [SearchIn::AppImage, SearchIn::GitHub, SearchIn::Debian]);
    assert_eq!(crate::store::formats::search_in_of(&s.prefs.conf, true), s.search_chosen());
}

#[test]
fn all_switches_on_every_place_and_shows_as_chosen_when_every_one_is_on() {
    let mut s = named_store("all-places");
    s.typed("photos".into());
    s.search_in(vec![SearchIn::Debian]);
    assert_eq!(lit(&s, "All"), Some(false), "not chosen while one is off");
    let all = button_press(&mut s, "All").unwrap();
    press(&mut s, &all);
    assert_eq!(s.search_chosen(), [SearchIn::Flatpak, SearchIn::AppImage, SearchIn::GitHub, SearchIn::Debian]);
    assert_eq!(lit(&s, "All"), Some(true), "chosen while every one is on");
    assert_eq!(crate::store::formats::search_in_of(&s.prefs.conf, true), s.search_chosen(), "kept");
    s.search_all();
    assert_eq!(s.search_chosen().len(), 4, "pressed with every one on: nothing changes");
    s.toggle_search(SearchIn::GitHub);
    assert_eq!(lit(&s, "All"), Some(false), "one switched off: not chosen");
    s.flatpak = false;
    s.search_in(vec![SearchIn::Debian]);
    s.search_all();
    assert_eq!(s.search_chosen(), [SearchIn::AppImage, SearchIn::GitHub, SearchIn::Debian], "Flatpak is not switched on");
    assert_eq!(lit(&s, "All"), Some(true));
    assert!(!s.prefs.search_in.contains(&SearchIn::Flatpak));
}

#[test]
fn the_last_mix_comes_back_at_the_next_start() {
    use crate::store::Prefs;
    let mut s = named_store("last-mix");
    s.typed("photos".into());
    s.search_in(vec![SearchIn::AppImage, SearchIn::Debian]);
    let conf = s.prefs.conf.clone();
    drop(s);
    let fresh = Prefs::read(conf.clone(), true);
    assert_eq!(fresh.search_in, [SearchIn::AppImage, SearchIn::Debian], "the mix");
    let mut again = reopened("last-mix");
    again.prefs = fresh;
    assert_eq!(again.search_chosen(), [SearchIn::AppImage, SearchIn::Debian]);
    assert_eq!((lit(&again, "AppImage"), lit(&again, "Debian"), lit(&again, "GitHub")), (Some(true), Some(true), Some(false)), "shown as kept");
    again.search_all();
    drop(again);
    let mut back = reopened("last-mix");
    back.prefs = Prefs::read(conf.clone(), true);
    assert_eq!(lit(&back, "All"), Some(true));
    crate::store::formats::set_search_in_of(&conf, &[SearchIn::Flatpak, SearchIn::GitHub]).unwrap();
    let off = Prefs::read(conf.clone(), false);
    assert_eq!(off.search_in, [SearchIn::GitHub]);
    crate::store::formats::set_search_in_of(&conf, &[SearchIn::Flatpak]).unwrap();
    assert_eq!(Prefs::read(conf, false).search_in, [SearchIn::Debian]);
}

#[test]
fn flatpak_is_in_the_search_choice_only_while_it_is_on() {
    let mut s = debian_only_store();
    s.typed("photos".into());
    s.prefs.search_in = vec![SearchIn::Flatpak];
    assert_eq!(s.search_places(), [SearchIn::Flatpak, SearchIn::AppImage, SearchIn::GitHub, SearchIn::Debian], "on: Flatpak is offered");
    assert_eq!(s.search_chosen(), [SearchIn::Flatpak]);
    s.flatpak = false;
    assert_eq!(s.search_places(), [SearchIn::AppImage, SearchIn::GitHub, SearchIn::Debian], "off: Flatpak is not offered");
    assert_eq!(s.search_chosen(), [SearchIn::Debian], "off: Flatpak is not used");
    assert!(!mixed::tiles(&s).iter().any(|t| matches!(t, Tile::Flat(_))), "off: no Flatpaks in results");
    assert_eq!(named(&places(&mut s, 1278), &[crate::store::draw::SEARCH_IN]).len(), 4, "All and a button for each place on offer");
}

#[test]
fn searching_debian_shows_only_debian_apps_by_name_and_summary() {
    let mut s = debian_only_store();
    results_in(&mut s, SearchIn::Debian, "gimp");
    assert!(mixed::tiles(&s).iter().all(|t| matches!(t, Tile::Debian(_))));
    assert_eq!(debian_names(&s), ["GIMP"]);
}

#[test]
fn there_is_no_search_page_any_more() {
    let mut s = debian_only_store();
    let said = words(&mut s);
    assert!(!said.iter().any(|w| w == "Search"), "{said:?}");
    s.select_nav("github");
    assert!(!matches!(s.view, View::Search(_)) && s.github.text.is_empty(), "an old key opens no page of search");
    let dir = format!("{}/share/lang", env!("CARGO_MANIFEST_DIR"));
    for lang in std::fs::read_dir(dir).unwrap().flatten() {
        for f in std::fs::read_dir(lang.path()).unwrap().flatten().filter(|f| f.file_name().to_string_lossy().starts_with("store")) {
            let text = std::fs::read_to_string(f.path()).unwrap();
            for key in ["store-nav-github", "store-gh-search-placeholder", "store-gh-place-flathub", "store-gh-place-hub", "store-gh-place-github", "store-gh-hub", "store-gh-flathub"] {
                assert!(!text.lines().any(|l| l.starts_with(&format!("{key} ="))), "{key} is back in {}", f.path().display());
            }
        }
    }
    let code = crate::common::source::code(include_str!("opts.rs"));
    assert!(!code.contains("\"github\" =>"), "--github is gone");
}

#[test]
fn the_search_box_has_its_buttons_and_results_have_no_selector() {
    let mut s = debian_only_store();
    for view in [View::Home, View::Installed, View::Updates, View::Sources] {
        s.view = view.clone();
        assert_eq!(named(&places(&mut s, 1278), &[crate::store::draw::SEARCH_IN]).len(), 5, "{}", view.nav_key());
    }
}

#[test]
#[ignore = "makes the pictures of the search box and its places"]
fn shoot_the_search_places() {
    use crate::store::debian_apps::DebianApp;
    let w = 1278u32;
    let mut s = debian_only_store();
    let names = [("GNU Image Manipulation Program", "gimp", "Create images and edit photographs"), ("Krita", "krita", "Digital painting"),
                 ("Shotwell", "shotwell", "Organize your photos"), ("digiKam", "digikam", "Professional photo management with the power of open source"),
                 ("RawTherapee", "rawtherapee", "An advanced raw photo development program"), ("Rapid Photo Downloader", "rapid-photo-downloader", "Import photos and videos efficiently and reliably")];
    let code = categories()[0].0;
    let list: Vec<DebianApp> = names.iter().map(|(n, p, about)| DebianApp::made_up_about(p, n, &[code], about)).collect();
    s.deb_apps = crate::store::debian::Kept::with(list, &["gimp"]);
    let mut feed: Vec<Found> = ["Photos Plus", "Obsidian", "VLC"].iter().map(|n| found(n, &[code])).collect();
    iconed(&mut s, &mut feed);
    s.appimagehub.list = Some(Rc::new(feed));
    let shot = |name: &str, s: &mut Store| {
        s.size.across = w as f32;
        s.size.tall = 520.0;
        let mut ui = Ui::new(s.whole(settings()), Theme::new(false, "#fbc711"));
        let mut pix = tiny_skia::Pixmap::new(w, 520).unwrap();
        ui.paint(&mut pix.as_mut(), 1.0);
        std::fs::create_dir_all(folder()).unwrap();
        pix.save_png(folder().join(format!("apps-{name}.png"))).unwrap();
    };
    for (name, place, text) in [("search-debian", SearchIn::Debian, "photo"), ("search-flatpak", SearchIn::Flatpak, "photos"),
                                ("search-appimage", SearchIn::AppImage, "photos")] {
        s.typed(text.into());
        s.search_in(vec![place]);
        shot(name, &mut s);
    }
    s.typed("photos".into());
    s.search_in(vec![SearchIn::GitHub]);
    shot("search-github", &mut s);
    s.flatpak = false;
    s.search_in(vec![SearchIn::Debian]);
    shot("search-flatpak-off", &mut s);
    s.flatpak = true;
    let base = s.apps.values().next().unwrap().clone();
    let flat = |id: &str, name: &str, about: &str| (id.to_string(), crate::store::catalogue::App { id: id.into(), name: name.into(), summary: about.into(), ..base.clone() });
    s.apps = Rc::new([flat("org.example.Booth", "Photo Booth", "Take pictures with the webcam"), flat("org.example.Lab", "Photos Lab", "Develop and print photographs")].into_iter().collect());
    let mut mixed: Vec<Found> = ["Photo Studio", "Photos Plus"].iter().map(|n| found(n, &[code])).collect();
    iconed(&mut s, &mut mixed);
    s.appimagehub.list = Some(Rc::new(mixed));
    s.deb_apps = crate::store::debian::Kept::with(vec![DebianApp::made_up_about("photostack", "Photo Stack", &[code], "Sort photos into stacks")], &[]);
    s.typed("photo".into());
    s.search_in(vec![SearchIn::Flatpak, SearchIn::AppImage, SearchIn::Debian]);
    shot("search-several", &mut s);
    s.search_in(vec![SearchIn::Flatpak, SearchIn::AppImage, SearchIn::GitHub, SearchIn::Debian]);
    shot("search-all", &mut s);
    s.flatpak = false;
    s.search_all();
    shot("search-all-flatpak-off", &mut s);
}

#[test]
fn the_search_button_does_what_enter_does() {
    let mut s = debian_only_store();
    for view in [View::Home, View::Installed, View::Updates, View::Sources] {
        s.view = view.clone();
        assert_eq!(named(&places(&mut s, 1278), &[crate::store::draw::SEARCH_BUTTON]).len(), 1, "{}", view.nav_key());
    }
    s.search_in(vec![SearchIn::GitHub]);
    s.typed("unkept-words-for-a-test".into());
    crate::store::github::asked_so_far();
    let search = button_press(&mut s, "Search").expect("the search button");
    press(&mut s, &search);
    assert_eq!(crate::store::github::asked_so_far(), ["/search/repositories?q=unkept-words-for-a-test+fork:false&sort=stars&per_page=15"]);
}
