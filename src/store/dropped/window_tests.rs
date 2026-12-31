//! Files let go on the window itself, through its own tree as the compositor's words arrive.

use std::path::{Path, PathBuf};

use super::{elf_here, only, GIVEN};
use crate::store::draw::{SEARCH_BOX, SEARCH_IN};
use crate::store::opts::{Opts, MOST_INSTALLS};
use crate::store::pages::{self, add_file::DEBS};
use crate::store::{formats::SearchIn, Do, Store, View};
use crate::toolkit::dnd::{Given, Kind, Offered, Way, Ways};
use crate::toolkit::input::{Button, Input, Keysym, Mods};
use crate::toolkit::t;
use crate::toolkit::theme::Theme;
use crate::toolkit::ui::{App as Shows, Ui};
use crate::toolkit::widget::{Rect, Tone};

const WIDE: u32 = 1400;
const TALL: u32 = 900;
const REF: &str = "[Flatpak Ref]\nName=org.example.App\nUrl=https://x.example.com/\n";

fn store() -> Store {
    let events = crate::toolkit::event::Loop::new();
    let asks = events.post(|_: Do| {});
    Store::new(&events, asks, None)
}

fn scratch(name: &str, bytes: &[u8]) -> PathBuf {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    let dir = DIR.get_or_init(|| crate::common::files::private_temp("dropped-window").unwrap());
    let file = dir.join(name);
    std::fs::write(&file, bytes).unwrap();
    file
}

fn window(s: &Store) -> (Ui<crate::store::Msg>, Vec<(String, (f32, f32))>) {
    let mut ui = Ui::new(Shows::view(s), Theme::new(true, "#fbc711"));
    ui.lay_at(WIDE, TALL);
    let shown = |r: Rect| r.w >= 1.0 && r.h >= 1.0;
    let middles = ui.boxes().into_iter().filter_map(|(id, r, clip)| {
        let r = clip.map_or(r, |c| c.intersect(&r));
        let at = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        (shown(r) && at.0 < WIDE as f32 && at.1 < TALL as f32).then_some((id, at))
    }).collect();
    (ui, middles)
}

fn let_go(s: &mut Store, at: (f32, f32), files: &[PathBuf], words: Option<&str>) {
    let (mut ui, _) = window(s);
    let ways = Ways::from_bits(Way::Copy.bits());
    let offered = Offered { files: !files.is_empty(), text: words.is_some(), ways };
    let now = crate::common::test_clock::origin();
    let reply = ui.input(&Input::DragIn { x: at.0, y: at.1, offered, kinds: Vec::new() }, now);
    let Some(Some((way, kind))) = reply.wanted else { return };
    let given = match kind {
        Kind::Files => Given::Files(files.to_vec()),
        _ => Given::Text(words.unwrap_or_default().to_string()),
    };
    let reply = ui.input(&Input::Dropped { x: at.0, y: at.1, given, way, id: 1 }, now);
    for message in reply.messages {
        Shows::update(s, message);
    }
}

fn given() -> Vec<PathBuf> {
    GIVEN.with_borrow_mut(std::mem::take)
}

fn pages_of(s: &Store) -> Vec<String> {
    let mut all: Vec<String> = s.groups(s.settings_places()).into_iter().flat_map(|(_, places)| places).map(|(key, _, _)| key).collect();
    assert!(all.iter().any(|k| k.starts_with("set:")) && all.iter().any(|k| k.starts_with("cat:")) && all.len() > 12, "{all:?}");
    all.extend(["search".into(), "browse".into()]);
    all
}

fn hosted(s: &mut Store) {
    let events = crate::toolkit::event::Loop::new();
    let asks = events.post(|_: crate::settings::ui::Do| {});
    s.hosted = Some(crate::settings::Hosted::new(&events, asks, None, None));
}

fn go_to(s: &mut Store, page: &str) {
    match page {
        "search" => s.view = View::Search("paint".into()),
        "browse" => s.view = View::Browse,
        _ => s.select_nav(page),
    }
}

#[test]
fn a_file_let_go_anywhere_on_any_page_reaches_apps() {
    let mut s = store();
    hosted(&mut s);
    let file = scratch("anywhere.txt", b"x");
    for page in pages_of(&s) {
        go_to(&mut s, &page);
        let (_, middles) = window(&s);
        for named in ["side", SEARCH_BOX] {
            assert!(middles.iter().any(|(id, _)| id.ends_with(named)), "{page}: no {named} among {middles:?}");
        }
        assert!(middles.len() > 8, "{page}");
        for (id, at) in middles {
            s.top = None;
            let_go(&mut s, at, std::slice::from_ref(&file), Some("/a/path"));
            assert_eq!(given(), [file.clone()], "{page}: let go over {id}");
            assert!(s.search.is_empty() || page == "search", "{page}: the path was typed over {id}");
        }
    }
}

fn search_box(s: &Store) -> (f32, f32) {
    window(s).1.into_iter().find(|(id, _)| id.ends_with(SEARCH_BOX)).expect("the search box").1
}

#[test]
fn the_search_box_takes_words_and_leaves_files_to_apps() {
    let mut s = store();
    let file = scratch("searched.txt", b"x");
    let at = search_box(&s);
    let_go(&mut s, at, std::slice::from_ref(&file), None);
    assert_eq!((given(), s.search.as_str()), (vec![file.clone()], ""), "a file");
    let at = search_box(&s);
    let_go(&mut s, at, std::slice::from_ref(&file), Some("/a/path"));
    assert_eq!((given(), s.search.as_str()), (vec![file], ""), "a file and its path as words");
    let at = search_box(&s);
    let_go(&mut s, at, &[], Some("paint"));
    assert_eq!((given(), s.search.as_str()), (Vec::new(), "paint"), "words");
}

#[test]
fn a_drop_while_a_box_is_over_the_page_does_nothing_under_it() {
    let at = Rect { x: 600.0, y: 300.0, w: 30.0, h: 30.0 };
    let file = scratch("under.txt", b"x");
    let mut warned = store();
    pages::appimage_warning::before_arriving(&mut warned, |_| panic!("added without OK"));
    let mut keyed = store();
    keyed.prefs.search_in = vec![SearchIn::GitHub];
    keyed.view = View::Search("paint".into());
    keyed.github.key_at = Some(at);
    assert!(pages::github_key::key_box_open(&keyed));
    let mut told = store();
    hosted(&mut told);
    told.hosted.as_mut().unwrap().show("startup");
    told.hosted.as_mut().unwrap().open_info(at);
    told.view = View::Hosted("startup".into());
    for (what, s) in [("the AppImage card", &mut warned), ("the key's box", &mut keyed), ("an i", &mut told)] {
        for (id, at) in window(s).1 {
            let_go(s, at, std::slice::from_ref(&file), None);
            assert_eq!(given(), Vec::<PathBuf>::new(), "{what}: let go over {id}");
        }
    }
}

#[test]
fn a_dropped_appimage_waits_on_the_card_though_the_card_was_ticked_away() {
    let mut s = store();
    s.prefs.warning_off = true;
    s.dropped(Given::Files(vec![scratch("dropped.AppImage", &elf_here())]));
    assert!(pages::appimage_warning::showing(&s), "added at once");
    assert_eq!(s.working, 0, "nothing was started");
}

#[test]
fn an_appimage_given_by_a_command_waits_on_the_card_though_the_card_was_ticked_away() {
    let mut s = store();
    s.prefs.warning_off = true;
    s.apply(Opts { appimage: Some(scratch("given.AppImage", &elf_here())), ..Default::default() });
    assert!(pages::appimage_warning::showing(&s), "added at once");
    assert_eq!((s.working, s.owned.adding.is_none()), (0, true), "nothing was added");
}

#[test]
fn drops_past_the_most_that_may_wait_are_refused_and_said() {
    let mut s = store();
    crate::common::flatpak_on::with(false, || {
        for n in 0..MOST_INSTALLS + 4 {
            let body = format!("[Flatpak Ref]\nName=org.example.App{n}\nUrl=https://x.example.com/\n");
            s.dropped(Given::Files(vec![scratch(&format!("most-{n}.flatpakref"), body.as_bytes())]));
        }
        assert_eq!(s.flatpaks.len(), MOST_INSTALLS, "more waited than the most");
        s.dropped(Given::Files(vec![scratch("most.AppImage", &elf_here())]));
    });
    assert!(!pages::appimage_warning::showing(&s), "a file past the most was taken");
    let most = t!("store-too-many-installs", most = &MOST_INSTALLS.to_string()).to_string();
    assert_eq!(s.top, Some((most, Tone::Problem)));
}

fn started(how: &str, file: &Path) -> (usize, usize, usize, Option<(String, Tone)>) {
    DEBS.with_borrow_mut(Vec::clear);
    let mut s = store();
    crate::common::flatpak_on::with(false, || s.apply(Opts::read(&["trindle-apps".into(), format!("--{how}={}", file.display())])));
    (DEBS.with_borrow(Vec::len), s.flatpaks.len(), pages::appimage_warning::waiting(&s), s.top)
}

#[test]
fn a_file_given_by_the_wrong_option_is_taken_for_what_it_is_or_refused_in_words() {
    let deb = scratch("given.deb", b"x");
    let reference = scratch("given.flatpakref", REF.as_bytes());
    let app = scratch("wrong-option.AppImage", &elf_here());
    for how in ["appimage", "flatpakref"] {
        assert_eq!(started(how, &deb), (1, 0, 0, None), "--{how} a package");
        assert_eq!(started(how, &reference), (0, 1, 0, None), "--{how} a reference");
        assert_eq!(started(how, &app), (0, 0, 1, None), "--{how} an AppImage");
        let only = Some((super::only().to_string(), Tone::Plain));
        for (name, bytes) in [("notes.txt", &b"x"[..]), ("junk.flatpakref", b"echo hi"), ("program", &elf_here())] {
            assert_eq!(started(how, &scratch(name, bytes)), (0, 0, 0, only.clone()), "--{how} {name}");
        }
        let script = scratch("script.AppImage", b"#!/bin/sh\nexit 0\n");
        assert_eq!(started(how, &script), (0, 0, 0, Some((t!("store-add-not-appimage").into(), Tone::Problem))), "--{how} a script");
        let link = app.with_file_name(format!("link-{how}.AppImage"));
        std::os::unix::fs::symlink(&app, &link).unwrap();
        assert_eq!(started(how, &link), (0, 0, 0, Some((t!("store-add-link").into(), Tone::Problem))), "--{how} a link");
    }
}

fn boxes_at(s: &Store, wide: u32) -> Vec<(String, Rect)> {
    let mut ui = Ui::new(Shows::view(s), Theme::new(true, "#fbc711"));
    ui.lay_at(wide, TALL);
    ui.boxes().into_iter().map(|(id, r, _)| (id, r)).collect()
}

fn search_row(boxes: &[(String, Rect)]) -> Vec<Rect> {
    let in_row = |id: &str| id.ends_with(SEARCH_BOX) || id.ends_with(crate::store::draw::SEARCH_BUTTON) || id.contains(&format!("{SEARCH_IN}:"));
    boxes.iter().filter(|(id, _)| in_row(id)).map(|(_, r)| *r).collect()
}

#[test]
fn the_words_under_the_search_box_leave_the_row_as_it_was() {
    let mut s = store();
    for wide in [760, 1090] {
        s.top = None;
        let bare = boxes_at(&s, wide);
        let row = search_row(&bare);
        assert!(row.len() > 3, "{bare:?}");
        let under = row.iter().map(|r| r.y + r.h).fold(0.0, f32::max);
        for tone in [Tone::Plain, Tone::Problem] {
            s.top = Some((t!("store-dropped-only").into(), tone));
            let said = boxes_at(&s, wide);
            assert_eq!(search_row(&said), row, "at {wide}, {tone:?}: the search row moved");
            if tone == Tone::Problem {
                let line = said.iter().any(|(_, r)| r.y >= under && r.y < under + 60.0 && (r.x + r.w - (wide as f32 - 12.0)).abs() < 2.0 && r.w < 60.0);
                assert!(line, "at {wide}: no More on a line under the row: {said:?}");
            }
        }
    }
}

fn done(s: &mut Store, ui: &mut Ui<crate::store::Msg>, input: Input) {
    for message in ui.input(&input, crate::common::test_clock::origin()).messages {
        Shows::update(s, message);
    }
}

fn type_in_search(s: &mut Store, letter: char) {
    let (x, y) = search_box(s);
    let (mut ui, _) = window(s);
    done(s, &mut ui, Input::Press { button: Button::Left, x, y });
    done(s, &mut ui, Input::Release { button: Button::Left, x, y });
    done(s, &mut ui, Input::Key { sym: Keysym::from_char(letter), text: Some(letter.into()), mods: Mods::default(), repeat: false });
}

fn refusal_said(s: &mut Store) {
    s.top = Some((only().into(), Tone::Plain));
}

#[test]
fn typing_in_the_search_box_takes_the_words_away() {
    for letter in [' ', 'p'] {
        let mut s = store();
        refusal_said(&mut s);
        type_in_search(&mut s, letter);
        assert_eq!(s.search, letter.to_string(), "nothing was typed");
        assert_eq!(s.top, None, "{letter:?}");
    }
}

#[test]
fn a_change_of_page_takes_the_words_away() {
    let mut s = store();
    refusal_said(&mut s);
    Shows::update(&mut s, crate::store::go(|s| s.select_nav("installed")));
    assert_eq!(s.top, None, "a press on the side bar");
    refusal_said(&mut s);
    s.handle(Do::Open(vec!["trindle-apps".into(), "--page=updates".into()]));
    assert!(s.view == View::Updates && s.top.is_none(), "a page asked for by a command: {:?}", s.top);
    Shows::update(&mut s, crate::store::go(|s| {
        s.select_nav("installed");
        refusal_said(s);
    }));
    assert!(s.top.is_some());
}

#[test]
fn the_catalogue_arriving_keeps_the_words() {
    let mut s = store();
    s.flatpak = true;
    s.view = View::Home;
    assert_eq!(s.page_key(), "loading");
    refusal_said(&mut s);
    Shows::update(&mut s, crate::store::go(|s| s.flatpak = false));
    assert_ne!(s.page_key(), "loading");
    assert!(s.top.is_some());
}

#[test]
fn a_good_drop_takes_the_words_away() {
    let mut s = store();
    refusal_said(&mut s);
    s.dropped(Given::Files(vec![scratch("good.AppImage", &elf_here())]));
    assert_eq!(s.top, None);
}

#[test]
fn the_words_of_an_install_under_way_stay() {
    let mut s = store();
    let adding = Some((t!("store-add-adding").to_string(), Tone::Plain));
    s.top = adding.clone();
    type_in_search(&mut s, 'p');
    assert_eq!(s.top, adding, "typing");
    Shows::update(&mut s, crate::store::go(|s| s.select_nav("installed")));
    assert_eq!(s.top, adding, "another page");
}
