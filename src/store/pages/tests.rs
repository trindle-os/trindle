//! Tests of the Apps pages.

use super::github_page::github_page;
use super::install::pressed_install;
use super::installed::{installed_sentence, remove_installed, tabs, under_tab};
use super::backup_page::choose_backup;
use super::grid::{asks_for_chatgpt, grid};
use super::job_rows::pictured_row;
use crate::store::{github, plugin_page, updates, Store, View};
use super::GitHubPage;
use crate::toolkit::t;
use crate::toolkit::widget::Tone;

#[test]
fn install_runs_only_for_the_persons_own_press() {
    use crate::toolkit::window::{with_named, with_press};
    let events = crate::toolkit::event::Loop::new();
    let asks = events.post(|_: crate::store::Do| {});
    let mut s = Store::new(&events, asks, None);
    let mut started = 0;
    with_named(true, Some(7), || with_press(Some(8), || pressed_install(&mut s, |_| started += 1)));
    with_named(true, None, || with_press(Some(7), || pressed_install(&mut s, |_| started += 1)));
    with_named(true, Some(7), || pressed_install(&mut s, |_| started += 1));
    assert_eq!(started, 0, "Install ran for a press that was not the person's own");
    with_named(true, Some(7), || with_press(Some(7), || pressed_install(&mut s, |_| started += 1)));
    assert_eq!(started, 1, "Install was refused the person's own press");
}

#[test]
fn searching_for_chatgpt_shows_why_it_is_not_there() {
    let events = crate::toolkit::event::Loop::new();
    let asks = events.post(|_: crate::store::Do| {});
    let mut s = Store::new(&events, asks, None);
    let line = t!("store-chatgpt-returns").to_string();
    assert_eq!(line, "ChatGPT is unavailable until OpenAI signs its download.");
    for text in ["chatgpt", "ChatGPT", "OPENAI", "codex", "open ai codex cli"] {
        assert!(asks_for_chatgpt(text), "{text}");
        s.view = View::Search(text.to_string());
        assert!(grid(&s, "Results").said().contains(&line), "{text}: no line");
    }
    for text in ["firefox", "chat", "gpt"] {
        assert!(!asks_for_chatgpt(text), "{text}");
        s.view = View::Search(text.to_string());
        assert!(!grid(&s, "Results").said().contains(&line), "{text}: a line for another search");
    }
}

fn more() -> String {
    format!("button: {}", t!("common-more"))
}

#[test]
fn red_words_under_a_row_have_a_more_that_opens_their_page() {
    use crate::store::help::{self, opened};
    let events = crate::toolkit::event::Loop::new();
    let asks = events.post(|_: crate::store::Do| {});
    let mut s = Store::new(&events, asks, None);
    let row = |s: &Store, key: &str| pictured_row(s, None, key, "Name".into(), "Detail".into(), Vec::new()).said();
    for (key, page) in [("org.example.Paint", help::INSTALL), ("up:app:org.example.Paint", help::UPDATE), ("up:system", help::UPDATE), ("fw:abc", help::FIRMWARE),
                        ("gh:owner/repo", help::GITHUB), ("bk:back", help::BACKUP_PUT), ("bk:make", help::BACKUP_MAKE), ("src:custom", help::SOURCES), ("pl:a.b", help::PLUGIN)] {
        assert!(!row(&s, key).contains(&more()), "{key}: a More with nothing to explain");
        s.say(key, "Not done.", Tone::Problem);
        assert!(row(&s, key).contains(&more()), "{key}: red words with no More");
        let before = opened().len();
        (s.more(key).0)(&mut s);
        assert_eq!(opened().get(before), Some(&page), "{key}");
        assert_eq!(crate::store::help::texts().last().map(String::as_str), Some("Not done."), "{key}: Help is given the real words");
        s.say(key, "Done.", Tone::Plain);
        assert!(!row(&s, key).contains(&more()), "{key}: a More beside words that are not red");
    }
    s.say_on("up:app:org.example.Paint", "Not held back.", help::HELD);
    assert_eq!(s.page_of("up:app:org.example.Paint"), help::HELD);
    s.say("up:app:org.example.Paint", "Not updated.", Tone::Problem);
    assert_eq!(s.page_of("up:app:org.example.Paint"), help::UPDATE);
}

#[test]
fn github_words_go_to_the_key_page_only_for_the_key() {
    assert_eq!(github_page(t!("store-gh-key-refused")), crate::store::help::GITHUB_KEY);
    assert_eq!(github_page(t!("store-gh-unreached")), crate::store::help::GITHUB);
}

#[test]
fn backup_put_back_plugin_off_and_plugin_removal_are_the_persons_own_press() {
    use crate::toolkit::window::{refused_act, with_named, with_press};
    use updates::{Installed, Removal, Source};
    let events = crate::toolkit::event::Loop::new();
    let asks = events.post(|_: crate::store::Do| {});
    let item = Installed { id: "org.example.Plug".into(), name: "Plug".into(), version: String::new(), size: String::new(),
                           source: Source::Plugin { icon: None } };
    let made_up = |act: &mut dyn FnMut()| {
        let _ = refused_act();
        with_named(true, Some(7), || with_press(Some(8), act));
        assert!(refused_act(), "a refused press asked for no words");
    };
    let mut s = Store::new(&events, asks, None);
    made_up(&mut || choose_backup(&mut s));
    assert!(!s.words.said.contains_key("bk:back"), "a made-up press started putting a backup back");
    with_named(true, Some(7), || with_press(Some(7), || choose_backup(&mut s)));
    assert!(s.words.said.contains_key("bk:back"), "the person's own press was refused");

    let noted = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    s.owned.removals = Some(noted.clone());
    made_up(&mut || remove_installed(&mut s, &item, false));
    assert!(noted.borrow().is_empty(), "a made-up press removed a plugin");
    with_named(true, Some(7), || with_press(Some(7), || remove_installed(&mut s, &item, false)));
    assert_eq!(*noted.borrow(), [(Removal::Plugin, item.id.clone(), false)]);

    let boxed = Installed { id: "zoom".into(), name: "Zoom".into(), version: String::new(), size: String::new(), source: Source::Deb { launcher: None, icon: None } };
    noted.borrow_mut().clear();
    made_up(&mut || remove_installed(&mut s, &boxed, false));
    assert!(noted.borrow().is_empty(), "a made-up press removed a program and what it saved");
    with_named(true, Some(7), || with_press(Some(7), || remove_installed(&mut s, &boxed, false)));
    assert_eq!(*noted.borrow(), [(Removal::Deb, boxed.id.clone(), false)]);

    made_up(&mut || assert!(!plugin_page::may_remove()));
    with_named(true, Some(7), || with_press(Some(7), || {
        assert!(plugin_page::may_remove());
    }));
}

#[test]
fn no_project_drops_out_of_a_github_search_without_a_word() {
    let mut g = GitHubPage::default();
    assert!(g.problems().is_empty());
    g.release_failed(github::no_files().into());
    g.release_failed(github::no_releases().into());
    assert!(g.problems().is_empty() && g.unread == 0);
    g.release_failed("GitHub could not be reached.".into());
    assert_eq!(g.problems(), vec!["Trindle couldn't look at 1 project it found, so it isn't listed: GitHub could not be reached.".to_string()]);
    g.release_failed("GitHub blocked this: Repository access blocked.".into());
    assert_eq!(g.problems(), vec!["Trindle couldn't look at 2 projects it found, so they aren't listed: GitHub blocked this: Repository access blocked.".to_string()]);
    let limit = "GitHub is not accepting requests for now, because it allows 60 requests an hour from one address without a key. Try again later.";
    g.release_failed(limit.into());
    assert_eq!(g.problems().len(), 2);
    assert!(g.problems()[0].starts_with("GitHub is not accepting requests") && g.unread == 2);
    g.half = Some(limit.into());
    let said = g.problems();
    assert_eq!(said.len(), 3);
    assert!(said[0].starts_with("Projects that mention AppImage weren't searched for, because GitHub didn't respond."), "{}", said[0]);
    for words in &said {
        assert!(words.ends_with('.') && !words.contains('\u{2014}'), "{words}");
    }
}

#[test]
fn the_installed_sentence_counts_every_kind() {
    let says = |counts: [usize; updates::KINDS], waiting| installed_sentence(counts.iter().sum(), counts, waiting);
    assert_eq!(says([0, 0, 0, 0, 0], 0), "Nothing installed yet. Find apps in Discover.");
    assert_eq!(says([9, 0, 0, 0, 0], 0), "9 programs are installed, all from Flathub. All are up to date.");
    assert_eq!(says([1, 0, 0, 0, 0], 0), "1 program is installed, from Flathub. It is up to date.");
    assert_eq!(says([6, 2, 1, 0, 0], 2), "9 programs are installed, 6 from Flathub, 2 from Flatpak files and 1 AppImage. 2 have updates waiting.");
    assert_eq!(says([0, 0, 2, 0, 0], 0), "2 programs are installed, all AppImages. All are up to date.");
    assert_eq!(says([6, 2, 1, 2, 3], 1), "14 items are installed: 9 apps, 2 from .deb files and 3 plugins. 1 has an update waiting.");
    assert_eq!(says([6, 2, 1, 1, 0], 0), "10 programs are installed: 9 apps and 1 from a .deb file. All are up to date.");
    assert_eq!(says([1, 0, 0, 0, 1], 0), "2 items are installed: 1 app and 1 plugin. All are up to date.");
    assert_eq!(says([0, 0, 0, 2, 0], 0), "2 programs are installed, all from .deb files. All are up to date.");
    assert_eq!(says([0, 0, 0, 1, 0], 0), "1 program is installed, from a .deb file. It is up to date.");
    assert_eq!(says([0, 0, 0, 0, 3], 1), "3 plugins are installed. 1 has an update waiting.");
    assert_eq!(says([0, 0, 0, 0, 1], 0), "1 plugin is installed. It is up to date.");
    assert_eq!(says([0, 0, 0, 1, 2], 0), "3 items are installed: 1 from a .deb file and 2 plugins. All are up to date.");
}

#[test]
fn every_kind_has_its_tab_and_its_own_removal() {
    use updates::{Installed, Removal, Source};
    let thing = |source: Source| Installed { id: "org.example.Thing".into(), name: "Thing".into(), version: String::new(), size: String::new(), source };
    let kinds = [
        (thing(Source::Flatpak { origin: "flathub".into(), installation: "system".into() }), "Flathub", Removal::Flatpak { system: true }, "org.example.Thing"),
        (thing(Source::Flatpak { origin: "example-origin".into(), installation: "user".into() }), "Flatpak files", Removal::Flatpak { system: false }, "org.example.Thing"),
        (thing(Source::AppImage("/nonexistent/thing.AppImage".into())), "AppImages", Removal::AppImage("/nonexistent/thing.AppImage".into()), "org.example.Thing"),
        (thing(Source::Deb { launcher: None, icon: None }), "Deb files", Removal::Deb, "deb:org.example.Thing"),
        (thing(Source::Plugin { icon: None }), "Plugins", Removal::Plugin, "plugin:org.example.Thing"),
    ];
    assert_eq!(kinds.len(), updates::KINDS);
    for (i, (item, tab, way, key)) in kinds.iter().enumerate() {
        assert_eq!((item.kind(), tabs()[item.kind() + 1]), (i, *tab));
        assert_eq!((item.removal(), item.key()), (way.clone(), key.to_string()));
        assert!(under_tab(0, item) && under_tab(i + 1, item) && !under_tab((i + 1) % updates::KINDS + 1, item), "{tab}");
    }
}

#[test]
fn no_flatpak_is_uninstalled_except_through_the_one_command() {
    fn walk(dir: &std::path::Path, hits: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, hits);
            } else if p.extension().is_some_and(|x| x == "rs") && !p.ends_with("common/removal.rs") && !p.ends_with("store/pages/tests.rs") {
                let text = std::fs::read_to_string(&p).unwrap();
                if text.contains("\"flatpak\", \"uninstall\"") || text.contains("\"uninstall\", \"-y\"") {
                    hits.push(p.display().to_string());
                }
            }
        }
    }
    let mut hits = Vec::new();
    for (src, _) in crate::common::source::trees() {
        walk(&src, &mut hits);
    }
    assert!(hits.is_empty(), "these build their own flatpak uninstall: {hits:?}");
}

#[test]
fn every_way_to_install_an_appimage_shows_the_warning_first() {
    use super::appimage_warning::{cancel, showing};
    use super::github_search::{install_file, warns};
    use crate::store::came_from::CameFrom;
    use crate::toolkit::window::{with_named, with_press};
    let events = crate::toolkit::event::Loop::new();
    let asks = events.post(|_: crate::store::Do| {});
    let mut s = Store::new(&events, asks, None);
    s.prefs.conf = std::env::temp_dir().join(format!("trindle-gate-{}", std::process::id())).join("trindle.conf");
    s.prefs.warning_off = false;
    let nothing_started = |s: &Store| s.dials.is_empty() && s.working == 0 && s.owned.adding.is_none();
    let found = github::Found { repo: "john-smith/thing".into(), name: "Thing".into(), listed: true, ..Default::default() };
    let file = |name: &str, kind| github::Download { name: name.into(), url: format!("https://example.org/{name}"), size: 1, kind, sha256: None };

    let tile = super::image_tile::image_tile(&s, &found);
    let press = tile.presses().into_iter().find(|(tip, _, _)| tip == "Install Thing").map(|(_, _, m)| m.clone()).expect("the tile has Install");
    with_named(true, Some(7), || with_press(Some(7), || (press.0)(&mut s)));
    assert!(showing(&s) && nothing_started(&s), "tile");
    cancel(&mut s);
    install_file(&mut s, "gh:john-smith/thing/Thing.AppImage", &file("Thing.AppImage", github::Kind::AppImage), CameFrom::GitHub("john-smith/thing".into()));
    assert!(showing(&s) && nothing_started(&s), "file");
    cancel(&mut s);
    super::github_search::install_repo(&mut s, &found);
    assert!(showing(&s) && nothing_started(&s), "project");
    cancel(&mut s);
    let release = |files: Vec<github::Download>| github::Release { tag: "v1".into(), files, published: None };
    let (app, flat) = (file("A.AppImage", github::Kind::AppImage), file("A.flatpak", github::Kind::Flatpak));
    assert!(warns(None, true) && warns(None, false), "not looked at yet");
    assert!(warns(Some(&release(vec![app.clone()])), false) && warns(Some(&release(vec![flat.clone(), app.clone()])), true));
    assert!(!warns(Some(&release(vec![app, flat.clone()])), false), "a Flatpak is installed first, so no warning");
    assert!(!warns(Some(&release(vec![flat])), true));
    let page = super::installed::installed(&s);
    let add = page.presses().into_iter().find(|(tip, _, _)| tip == t!("store-installed-add-appimage")).map(|(_, _, m)| m.clone()).expect("Installed has Add");
    (add.0)(&mut s);
    assert!(showing(&s) && nothing_started(&s), "Add");
    cancel(&mut s);
    let dir = std::env::temp_dir().join(format!("trindle-gate-files-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let elf = dir.join("Thing.AppImage");
    std::fs::write(&elf, crate::store::dropped::elf_here()).unwrap();
    s.dropped(crate::toolkit::dnd::Given::Files(vec![elf.clone()]));
    assert!(showing(&s) && nothing_started(&s), "dropped");
    cancel(&mut s);
    s.apply(crate::store::opts::Opts { appimage: Some(elf), ..Default::default() });
    assert!(showing(&s) && nothing_started(&s), "Folders");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_installed_row_s_update_button_follows_the_job() {
    use updates::{Installed, Source};
    let events = crate::toolkit::event::Loop::new();
    let mut s = Store::new(&events, events.post(|_: crate::store::Do| {}), None);
    let item = Installed { id: "org.example.Thing".into(), name: "Thing".into(), version: String::new(), size: String::new(),
                           source: Source::Flatpak { origin: "flathub".into(), installation: "system".into() } };
    s.dials.insert(crate::store::update_page::app_key(&item.id), crate::common::filling::Dial::default());
    let shown = crate::common::filling::following_buttons(&super::installed_row::installed_row(&s, &item));
    let ring = crate::store::update_page::app_ring(&s, &item.id).expect("it is going in");
    assert_eq!(shown.into_iter().map(|(_, r)| r).collect::<Vec<_>>(), vec![ring]);
}

fn crowded(count: usize) -> Store {
    let events = crate::toolkit::event::Loop::new();
    let asks = events.post(|_: crate::store::Do| {});
    let mut s = Store::new(&events, asks, None);
    let list = (0..count).map(|i| flatpak(&format!("org.example.App{i:02}"), &format!("App {i:02}"))).collect();
    s.view = View::Installed;
    s.owned = super::made_up::installed(Some(list), 0, "");
    s.owned.drivers = vec![crate::common::driver::record::Installed { package: "printer-x".into(), name: "Zed Printer".into(), version: "1.0".into(),
        holds: crate::common::driver::Holds { driver: true, service: true, ..Default::default() }, done: true, ..Default::default() }];
    (s.size.across, s.size.tall) = (900.0, 500.0);
    s
}

fn flatpak(id: &str, name: &str) -> updates::Installed {
    updates::Installed { id: id.into(), name: name.into(), version: "1.0".into(), size: "12 MB".into(),
                         source: updates::Source::Flatpak { origin: "flathub".into(), installation: "user".into() } }
}

fn after_asking(s: &mut Store, key: &str, ask: impl FnOnce(&mut Store)) -> crate::toolkit::widget::Rect {
    let theme = crate::toolkit::theme::Theme::new(false, crate::common::style::DEFAULT_ACCENT);
    let mut ui = crate::toolkit::ui::Ui::new(s.whole(Vec::new()), theme);
    ui.lay_at(900, 500);
    ask(s);
    ui.set_view(s.whole(Vec::new()));
    let places = ui.places_at((900, 500));
    let found = places.iter().find(|(id, _)| id.ends_with(key));
    found.unwrap_or_else(|| panic!("no {key} in {:?}", places.iter().map(|p| &p.0).collect::<Vec<_>>())).1
}

#[test]
fn the_uninstall_question_comes_into_view_as_it_opens() {
    let mut s = crowded(30);
    let key = updates::Installed::of_driver(&s.owned.drivers[0]).key();
    let at = after_asking(&mut s, "driver-uninstall", |s| {
        super::installed::uninstall_leaving(s, key, crate::common::driver::plan::Leaving::default());
    });
    assert!(at.y >= 0.0 && at.y + at.h <= 500.0, "Uninstall is out of sight: {at:?}");
}

#[test]
fn the_remove_question_comes_into_view_as_it_opens_on_a_row_or_above_the_list() {
    for (row, find) in [("org.example.App29", ""), ("org.example.Elsewhere", "")] {
        let mut s = crowded(30);
        s.owned = { let mut p = s.owned; p.find = find.into(); p };
        let item = flatpak(row, row);
        let at = after_asking(&mut s, "remove-keep", |s| super::remove_ask::ask_removing(s, None, Some(item)));
        assert!(at.y >= 0.0 && at.y + at.h <= 500.0, "{row}: the choices are out of sight: {at:?}");
    }
}

fn buttons_of(item: updates::Installed) -> Vec<String> {
    let mut s = crowded(0);
    s.owned.drivers = Vec::new();
    s.owned.list = Some(vec![item.clone()]);
    super::installed_row::installed_row(&s, &item).said().iter()
        .filter_map(|w| w.strip_prefix("button: ").map(String::from)).collect()
}

#[test]
fn a_row_has_no_button_that_can_do_nothing() {
    let driver = updates::Installed::of_driver(&crate::common::driver::record::Installed { package: "printer-x".into(), name: "Printer".into(),
        holds: crate::common::driver::Holds { driver: true, ..Default::default() }, done: true, ..Default::default() });
    assert_eq!(buttons_of(driver), ["Uninstall"]);
    let deb = updates::Installed { id: "tool".into(), name: "Tool".into(), version: "1".into(), size: String::new(),
                                   source: updates::Source::Deb { launcher: None, icon: None } };
    assert_eq!(buttons_of(deb), ["Uninstall"]);
    assert_eq!(buttons_of(flatpak("org.example.Unknown", "Unknown")), ["Uninstall", "Open"]);
}

#[test]
fn a_row_with_a_driver_and_a_service_names_both() {
    let s = crowded(0);
    let both = updates::Installed::of_driver(&s.owned.drivers[0]);
    assert_eq!(both.came_from(), "Driver and service, for the whole computer");
}
