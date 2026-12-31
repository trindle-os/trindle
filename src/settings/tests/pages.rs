//! Tests.

#[cfg(test)]
use super::*;

#[test]
fn the_wallpaper_page_is_laid_out_as_asked() {
    for across in [NARROWEST, 560, 700, 900, 1100, 1280, 1600, 1920] {
        let s = showing(Box::new(panels::wallpaper::Wallpaper::made_up()), 900.0);
        let mut ui = Ui::new(s.view(), Theme::new(false, "#fbc711"));
        ui.lay_at(across, 900);
        let cards = ui.puzzle_cards_named();
        let card = |name: &str| cards.iter().find(|c| c.0.as_deref() == Some(crate::settings::ui::card_key(name).as_str()))
            .unwrap_or_else(|| panic!("{across}: no card called {name}")).1;
        let shown = cards.iter().find(|c| c.0.is_none()).unwrap_or_else(|| panic!("{across}: no picture")).1;
        let (paper, changing, pictures) = (card("Wallpaper"), card("Changing pictures"), card("Pictures"));
        let (left, right) = (cards.iter().map(|c| c.1.x).fold(f32::MAX, f32::min), cards.iter().map(|c| c.1.x + c.1.w).fold(0.0, f32::max));
        let whole = |r: crate::toolkit::widget::Rect| (r.x - left).abs() < 1.0 && (r.x + r.w - right).abs() < 1.0;
        assert!(whole(changing), "{across}: Changing pictures does not cross the page: {changing:?} in {left}..{right}");
        assert!(whole(pictures), "{across}: Pictures does not cross the page: {pictures:?}");
        assert!(changing.y >= shown.y + shown.h && changing.y >= paper.y + paper.h && pictures.y >= changing.y + changing.h, "{across}: the cards are out of order");
        if (shown.y - paper.y).abs() < 1.0 {
            assert!((shown.h - paper.h).abs() < 1.0, "{across}: {} and {} tall", shown.h, paper.h);
            assert!((shown.x - left).abs() < 1.0 && (paper.x + paper.w - right).abs() < 1.0, "{across}: a gap beside the top row: {shown:?} {paper:?}");
            assert!(across >= 700, "{across}: the top two are side by side in a window too narrow for it");
        } else {
            assert!(whole(shown) && whole(paper), "{across}: {shown:?} {paper:?}");
            assert!(across < 1100, "{across}: the top two are not side by side");
        }
        let boxes = ui.boxes();
        let control = |key: &str| boxes.iter().find(|b| b.0.ends_with(key)).unwrap_or_else(|| panic!("{across}: no control {key}")).1;
        let (every, order, next) = (control("dropdown:every"), control("dropdown:order"), control(panels::wallpaper::NEXT));
        if order.y < every.y {
            assert!(order.x > every.x && next.x > every.x, "{across}: Order and Next picture are the right-hand column: {every:?} {order:?} {next:?}");
            assert!(next.y > order.y, "{across}: Next picture is under Order, in its column");
            assert!(every.x + every.w <= changing.x + changing.w / 2.0 + 1.0 && order.x >= changing.x + changing.w / 2.0 - 1.0 && next.x >= changing.x + changing.w / 2.0 - 1.0,
                    "{across}: each column keeps to its half: {every:?} {order:?} {next:?}");
        } else {
            assert!(every.y < order.y && order.y < next.y, "{across}: one column, in order: {every:?} {order:?} {next:?}");
        }
        for inside in [every, order, next] {
            assert!(inside.x >= changing.x && inside.x + inside.w <= changing.x + changing.w + 0.5, "{across}: a control leaves its card");
            assert!(inside.y >= changing.y && inside.y + inside.h <= changing.y + changing.h + 0.5, "{across}: a control leaves its card");
        }
        let foot = [every, order, next].iter().map(|r| r.y + r.h).fold(0.0, f32::max);
        assert!(changing.y + changing.h - foot < 60.0, "{across}: empty room at the foot of Changing pictures: {}", changing.y + changing.h - foot);
    }
    let said = showing(Box::new(panels::wallpaper::Wallpaper::made_up()), 900.0).view().said();
    for words in ["Change pictures", "Change every", "Order", "Next picture", "Wallpaper", "Picture", "Fit", "Colour"] {
        assert!(said.iter().any(|s| s == words), "{words:?} is gone from the page");
    }
    for words in ["Each picture in a folder, in turn.", "How long each picture stays.", "Shuffled, or by file name.", "Changes it straight away.", "How it fits the screen."] {
        assert!(!said.iter().any(|s| s == words), "{words:?} explains a control by its name");
    }
}

#[test]
fn the_notes_about_memory_sit_with_the_picture() {
    for across in [NARROWEST, 900, 1280, 1920] {
        let s = showing(Box::new(panels::wallpaper::Wallpaper::with_memory()), 900.0);
        let said = s.view().said();
        for words in [crate::toolkit::t!("session-wallpaper-bigger-than-screen"), crate::toolkit::t!("session-wallpaper-moving-costs")] {
            assert!(said.iter().any(|w| w == words), "{across}: {words:?} is not on the page");
        }
        let mut ui = Ui::new(s.view(), Theme::new(false, "#fbc711"));
        ui.lay_at(across, 900);
        let cards = ui.puzzle_cards_named();
        let shown = cards.iter().find(|c| c.0.is_none()).unwrap_or_else(|| panic!("{across}: no picture")).1;
        let paper = cards.iter().find(|c| c.0.as_deref() == Some(crate::settings::ui::card_key("Wallpaper").as_str())).unwrap().1;
        if (shown.y - paper.y).abs() < 1.0 {
            assert!((shown.h - paper.h).abs() < 1.0, "{across}: {} and {} tall", shown.h, paper.h);
        }
    }
}

#[test]
fn the_pictures_fill_their_card_at_wide_windows() {
    for across in [900, 1280, 1600, 1920, 2560, 3200, 3840] {
        let s = showing(Box::new(panels::wallpaper::Wallpaper::made_up()), 900.0);
        let mut ui = Ui::new(s.view(), Theme::new(false, "#fbc711"));
        ui.lay_at(across, 1200);
        let cards = ui.puzzle_cards_named();
        let card = cards.iter().find(|c| c.0.as_deref() == Some(crate::settings::ui::card_key("Pictures").as_str())).unwrap().1;
        let boxes = ui.boxes();
        let tiles: Vec<_> = boxes.iter().filter(|b| b.0.contains("tile:") && !b.0.ends_with("/0")).map(|b| b.1).collect();
        assert_eq!(tiles.len(), 8, "{across}: every picture has a tile");
        let foot = tiles.iter().map(|t| t.y + t.h).fold(0.0, f32::max);
        let wide = tiles.iter().map(|t| t.x + t.w).fold(0.0, f32::max);
        assert!(foot <= card.y + card.h && wide <= card.x + card.w, "{across}: the tiles leave their card");
        let spare = card.y + card.h - foot;
        assert!(spare <= card.h / 5.0, "{across}: {spare} of {} left empty under the pictures", card.h);
    }
}

#[test]
fn every_page_has_the_house_shape() {
    let events = Loop::new();
    let asks = events.post(|_: Do| {});
    let mut pages = panels::all();
    pages.extend([
        Box::new(panels::plugins::Plugins::default()) as Box<dyn Page>,
    ]);
    let mut s = Settings { kit: Kit::new(events.clone(), asks, None, None), pages, current: 0, search: String::new(), wide: 1180.0, tall: 800.0 };
    let fonts = crate::toolkit::text::Fonts::new();
    let mut wrong = Vec::new();
    for i in 0..s.pages.len() {
        s.current = i;
        let tree = s.view();
        let id = s.pages[i].id();
        for w in [1280.0, 1920.0] {
            let found = by_choice(id, crate::toolkit::widget::shape::check(&fonts, &tree, w, 800.0), w);
            if found.wide > 1 {
                wrong.push(format!("{id} at {w}: {} cards wider than three quarters of the page", found.wide));
            }
            for b in &found.bars {
                wrong.push(format!("{id} at {w}: a card thinner than 3:1, {b}"));
            }
            for l in &found.long {
                wrong.push(format!("{id} at {w}: a long line: {l}"));
            }
            if found.cards > 3 && !found.puzzle {
                wrong.push(format!("{id} at {w}: {} cards not in a puzzle", found.cards));
            }
        }
    }
    wrong.dedup();
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_band_never_moves_a_rows_words_or_buttons_sideways() {
    use crate::toolkit::widget::{button, card, column, label, row, space, Length, Node};
    type Banding = fn(Vec<Node<Msg>>) -> Vec<Node<Msg>>;
    let ways: [(&str, Banding); 2] = [
        ("the toolkit's banded_list", crate::toolkit::widget::banded_list),
        ("the store's lists", crate::store::listing::rows),
    ];
    for (name, way) in ways {
        let rows: Vec<Node<Msg>> = (0..9).map(|i| {
            row(vec![label(format!("Row {i}")).key(format!("t{i}")), space(),
                     button(crate::common::icons::DELETE_ICON, "Delete").key(format!("b{i}"))]).gap(8.0).width(Length::Fill)
        }).collect();
        let mut ui = Ui::new(card(column(way(rows)).gap(0.0)).width(Length::Fixed(600.0)), Theme::new(false, "#fbc711"));
        ui.lay_at(700, 900);
        let boxes = ui.boxes();
        for part in ["t", "b"] {
            let xs: Vec<f32> = (0..9).map(|i| {
                let id = format!("{part}{i}");
                boxes.iter().find(|b| b.0 == id).unwrap_or_else(|| panic!("{name}: no {id}")).1.x
            }).collect();
            assert!(xs.iter().all(|x| (x - xs[0]).abs() < 0.5), "{name}: the {part} column is not straight: {xs:?}");
        }
    }
}

#[test]
fn the_snapshots_columns_are_straight() {
    let s = showing(Box::new(panels::snapshots::Snapshots::made_up()), 900.0);
    let mut ui = Ui::new(s.view(), Theme::new(false, "#fbc711"));
    ui.lay_at(1280, 900);
    let boxes = ui.boxes();
    let xs = |part: &str| -> Vec<f32> {
        boxes.iter().filter(|b| if part.starts_with("twice:") { b.0.starts_with(part) }
                                else { b.0.starts_with("card:Snapshots/0.") && b.0.ends_with(part) && !b.0.ends_with("/0.0.0") })
            .map(|b| b.1.x).collect()
    };
    for part in [".0.0.0", ".0.0.1", "twice:restore:", "twice:delete:"] {
        let found = xs(part);
        assert!(found.len() >= 5, "{part}: only {} found", found.len());
        assert!(found.iter().all(|x| (x - found[0]).abs() < 0.5), "{part} is not straight: {found:?}");
    }
}

#[test]
fn the_updates_switch_is_there_on_and_off_and_moves_nothing() {
    let said = |page: Box<dyn Page>| showing(page, 900.0).view().said();
    let on = said(Box::new(panels::about::About::made_up()));
    let off = said(Box::new(panels::about::About::made_up_not_looking()));
    for words in [&on, &off] {
        assert!(words.iter().any(|w| w == "Updates"), "the card");
        assert!(words.iter().any(|w| w == "Check for updates"), "the switch");
        assert!(words.iter().any(|w| w == "Security updates"), "the security switch");
    }
    assert_eq!(on, off);
}

#[test]
fn the_security_switch_warns_when_off() {
    let said = |page: Box<dyn Page>| showing(page, 900.0).view().said();
    let on = said(Box::new(panels::about::About::made_up()));
    let off = said(Box::new(panels::about::About::made_up_not_secure()));
    assert!(!on.iter().any(|w| w.contains("no longer install")));
    assert!(off.iter().any(|w| w.contains("no longer installed automatically")));
}

#[test]
#[ignore = "writes pictures to TRINDLE_SHOTS and asserts nothing; run it by hand with --ignored"]
fn shoot_the_snapshots_bands() {
    let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/bands-h496".into()));
    let tag = std::env::var("TRINDLE_TAG").unwrap_or_else(|_| "after".into());
    std::fs::create_dir_all(&out).unwrap();
    for light in [false, true] {
        let s = showing(Box::new(panels::snapshots::Snapshots::made_up()), 700.0);
        let mut ui = Ui::new(s.view(), Theme::new(light, "#fbc711"));
        let mut pix = tiny_skia::Pixmap::new(1280, 700).unwrap();
        ui.paint(&mut pix.as_mut(), 1.0);
        pix.save_png(out.join(format!("{tag}-snapshots-{}.png", if light { "light" } else { "dark" }))).unwrap();
    }
}

#[test]
#[ignore = "writes pictures to TRINDLE_SHOTS and asserts nothing; run it by hand with --ignored"]
fn shoot_help_topics_open() {
    let Some(dir) = std::env::var_os("TRINDLE_SHOTS") else { return };
    let name = std::env::var("TRINDLE_SHOT_NAME").unwrap_or_else(|_| "help".into());
    let help = panels::help::Help::flipped().remove(2);
    let s = showing(Box::new(help), 692.0);
    let mut ui = Ui::new(s.view(), Theme::new(false, "#fbc711"));
    let mut pix = tiny_skia::Pixmap::new(1278, 692).unwrap();
    ui.paint(&mut pix.as_mut(), 1.0);
    pix.save_png(std::path::Path::new(&dir).join(format!("{name}-help.png"))).unwrap();
}

#[test]
fn the_lid_choices_keep_the_room_their_words_need() {
    for can_hibernate in [false, true] {
        let wide = lid_widths(panels::power::Power::made_up_with(can_hibernate), 1920, 1.0);
        assert!(wide.len() >= 10, "the lid and every timer, for the battery and the charger");
        for scale in [1.0, 1.5, 2.0] {
            for across in (NARROWEST..=1920).step_by(40) {
                let got = lid_widths(panels::power::Power::made_up_with(can_hibernate), across, scale);
                for ((key, w), (_, full)) in got.iter().zip(&wide) {
                    let w = *w / scale;
                    assert!(w + 1.0 >= *full || w >= 150.0, "{key} at {across} x{scale}: {w:.0} wide, {full:.0} when roomy (hibernate {can_hibernate})");
                }
            }
        }
    }
}

fn lid_widths(page: panels::power::Power, across: u32, scale: f32) -> Vec<(String, f32)> {
    let s = showing(Box::new(page), 900.0);
    let mut ui = Ui::new(s.view(), Theme::new(false, "#fbc711"));
    ui.lay_at(across, 1600);
    let mut pix = tiny_skia::Pixmap::new((across as f32 * scale) as u32, 1600).unwrap();
    ui.paint(&mut pix.as_mut(), scale);
    let boxes = ui.boxes();
    ui.pressables().into_iter().filter(|p| p.0.contains("power:dd:")).filter(|p| p.1 == "choice" || p.1 == "dropdown")
        .filter_map(|(key, _)| boxes.iter().find(|b| b.0 == key).map(|b| (key, b.1.w))).collect()
}

#[test]
fn the_window_cannot_be_made_narrower_than_its_pages_are_tested_at() {
    let code = crate::common::source::code(include_str!("../window.rs"));
    assert!(code.contains("shown.window.limit(Some(LEAST), None)"), "the least size is given to the window");
    assert_eq!(NARROWEST, super::super::LEAST.0);
}

#[test]
fn the_settings_window_is_never_made_narrower_than_560_by_480() {
    assert_eq!(super::super::LEAST, (560, 480));
    assert!(super::super::SIZE.0 >= 560 && super::super::SIZE.1 >= 480, "it opens no smaller than its least");
}

#[test]
fn only_the_pages_asked_for_are_made() {
    let ids = |pages: Vec<Box<dyn Page>>| pages.iter().map(|p| p.id()).collect::<Vec<_>>();
    let all = ids(panels::all());
    assert!(all.len() >= 26, "{all:?}");
    assert_eq!(ids(panels::made(|id| id == "about")), ["about"]);
    let mut apps = ids(panels::made(|id| IN_APPS.contains(&id)));
    apps.retain(|id| *id != "plugins");
    assert_eq!(apps, ["default-apps", "permissions", "startup"]);
    let own = ids(panels::made(|id| !IN_APPS.contains(&id)));
    assert_eq!(all.iter().copied().filter(|id| !IN_APPS.contains(id)).collect::<Vec<_>>(), own, "order is kept");
}

#[test]
#[ignore]
fn time_making_pages_on_this_computer() {
    let time = |what: &str, f: &dyn Fn() -> usize| {
        let (n, took) = crate::common::test_clock::timed(|| (0..20).map(|_| f()).last().unwrap_or(0));
        println!("{what}: {:?} each, {n} pages", took / 20);
    };
    time("every page (what Apps' side bar and Settings each paid)", &|| panels::all().len());
    time("only Apps' four", &|| panels::made(|id| IN_APPS.contains(&id)).len());
    time("one page's title (Apps' back link)", &|| panels::made(|id| id == "about").len());
}

#[test]
fn a_look_that_finds_nothing_is_never_painted() {
    let events = Loop::new();
    let asks = events.post(|_: Do| {});
    let mut s = Settings { kit: Kit::new(events.clone(), asks, None, None), pages: vec![Box::new(crate::settings::panels::sounds::Sounds::default())],
                           current: 0, search: String::new(), wide: 1180.0, tall: 692.0 };
    for second in 0..5 {
        assert!(!s.second(), "second {second}: a page with nothing to follow was painted");
    }
    let code = crate::common::source::code(include_str!("../window.rs"));
    let tick = &code[code.find("fn tick(").unwrap()..];
    let tick = &tick[..tick.find("\n}\n").unwrap()];
    assert!(tick.contains("shown.change_if(Settings::second)"), "the page's look is painted only when it found something");
    assert!(!tick.contains("shown.change(Settings::second)") && tick.contains("shown.with(Settings::moving)"), "only what moves is drawn on each turn");
    let mine = crate::common::source::code(include_str!("../mod.rs"));
    let second = &mine[mine.find("fn second(&mut self) -> bool").unwrap()..];
    assert!(second[..second.find("\n    }\n").unwrap()].contains("found || moves"), "painted only for what the page found or a move it asked for");
}

#[test]
fn a_control_is_named_for_what_it_sets_never_a_bare_word_shared_with_another() {
    let events = Loop::new();
    let asks = events.post(|_: Do| {});
    let mut s = Settings { kit: Kit::new(events.clone(), asks, None, None), pages: made_up_pages(), current: 0, search: String::new(), wide: 1180.0, tall: 692.0 };
    let mut shared = Vec::new();
    let mut checked = 0;
    for i in 0..s.pages.len() {
        let id = s.pages[i].id();
        if !["audio", "startup", "display", "power"].contains(&id) {
            continue;
        }
        s.current = i;
        let said = s.view().said();
        let kinds: &[&str] = if id == "audio" { &["switch: ", "dropdown: ", "entry: "] } else { &["dropdown: ", "entry: "] };
        let controls: Vec<&String> = said.iter().filter(|w| kinds.iter().any(|k| w.starts_with(k))).collect();
        checked += controls.len();
        for (at, name) in controls.iter().enumerate() {
            if controls[..at].contains(name) {
                shared.push(format!("{id}: {name}"));
            }
        }
    }
    assert!(checked >= 8, "the controls were found: {checked}");
    assert!(shared.is_empty(), "controls beside each other share a name:\n{}", shared.join("\n"));
    let audio = include_str!("../../../share/lang/en/settings-audio.ftl");
    let named = |key: &str| audio.lines().find_map(|l| l.strip_prefix(key).and_then(|r| r.strip_prefix(" = "))).unwrap_or_else(|| panic!("{key} is gone"));
    for (out, input) in [("settings-audio-out-device-name", "settings-audio-in-device-name"), ("settings-audio-out-volume-name", "settings-audio-in-volume-name"),
                         ("settings-audio-out-mute-name", "settings-audio-in-mute-name")] {
        let (out, input) = (named(out), named(input));
        assert_ne!(out, input, "the speakers' and the microphone's control share a name");
        assert!(!["Device", "Volume", "Mute"].contains(&out) && !["Device", "Volume", "Mute"].contains(&input), "{out} and {input} are bare words");
    }
}

struct Gated(std::rc::Rc<std::cell::Cell<bool>>);

impl Page for Gated {
    fn id(&self) -> &'static str { "gated" }
    fn title(&self) -> &'static str { "Gated" }
    fn icon(&self) -> &'static str { "dialog-information-symbolic" }
    fn listed(&self) -> bool { self.0.get() }
    fn view(&self, _kit: &Kit) -> crate::toolkit::widget::Node<Msg> { crate::toolkit::widget::label("Gated") }
}

#[test]
fn a_page_listed_only_while_something_is_on_is_always_a_page_and_reports_whether_it_is_listed() {
    let on = std::rc::Rc::new(std::cell::Cell::new(true));
    let events = Loop::new();
    let asks = events.post(|_: Do| {});
    let pages: Vec<Box<dyn Page>> = vec![Box::new(crate::settings::panels::sounds::Sounds::default()), Box::new(Gated(on.clone()))];
    let mut s = Settings { kit: Kit::new(events.clone(), asks, None, None), pages, current: 1, search: String::new(), wide: 1180.0, tall: 692.0 };
    s.kit.current = "gated".into();
    let listed = |s: &Settings| s.pages.iter().filter(|p| p.listed()).count();
    assert_eq!((s.pages.len(), listed(&s)), (2, 2));
    s.relist();
    assert_eq!(s.current, 1, "listed, it stays where it is");
    on.set(false);
    assert_eq!((s.pages.len(), listed(&s)), (2, 1), "still among the pages, and says it is not listed");
    s.relist();
    assert_eq!((s.current, s.kit.current.as_str()), (0, s.pages[0].id()), "the page showing became unlisted, so the window moves to the first");
}

#[test]
fn a_chooser_that_never_answers_says_so_in_red_on_every_page_that_chooses() {
    fn rust_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() && path.file_name().is_some_and(|n| n != "tests") {
                rust_files(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    let mut files = Vec::new();
    rust_files(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/settings"), &mut files);
    let (mut choosing, mut silent) = (0, Vec::new());
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        if ["chooser::open(", "chooser::open_many(", "chooser::open_folder(", "chooser::save("].iter().any(|c| text.contains(c)) {
            choosing += 1;
            if !text.contains("unanswered(") {
                silent.push(file.display().to_string());
            }
        }
    }
    assert!(choosing >= 6, "the pages that choose were found: {choosing}");
    assert!(silent.is_empty(), "a chooser that never answers is not said on: {silent:?}");
    let kit = crate::common::source::code(include_str!("../ui/kit.rs"));
    let says = &kit[kit.find("pub fn unanswered(").unwrap()..];
    let says = &says[..says.find("\n    }\n").unwrap()];
    assert!(says.contains("file_ask::failed()") && says.contains("self.say(key, crate::common::file_ask::did_not_answer(), false, false)"), "said in red, only when it never answered");
}
