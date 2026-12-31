use super::*;
use crate::toolkit::theme::sheet;

fn lines(keys: &[&str]) -> Vec<Line> {
    keys.iter().map(|k| Line { key: k.to_string(), words: k.to_string(), on: true, changed: false, failed: false }).collect()
}

#[test]
fn what_an_app_is_allowed_draws_only_pairs_the_table_holds() {
    use crate::toolkit::theme::{drawn, Theme};
    drawn::none(drawn::in_every_look("what an app is allowed", 8, || {
        let mut off = lines(&["network", "sound", "files"]);
        off[0] = Line { on: false, changed: true, failed: true, ..off[0].clone() };
        for (state, l) in [("first", lines(&["network", "sound", "files"])), ("one off", off)] {
            drawn::window(state, view_of("Editor", &[], &l), Theme::chosen(), (over_screen::window_width(WIDTH), 520), true);
        }
    }));
}

#[test]
fn it_is_shown_once_and_again_only_for_something_new() {
    let v = |k: &[&str]| k.iter().map(|k| k.to_string()).collect::<Vec<_>>();
    assert_eq!(due(v(&["network", "files"]), &[]), ["network", "files"]);
    assert!(due(v(&["network", "files"]), &v(&["files", "network"])).is_empty());
    assert!(due(v(&["files"]), &v(&["files", "network"])).is_empty(), "one switched off by the person");
    assert_eq!(due(v(&["files", "sound"]), &v(&["files", "network"])), ["files", "sound"]);
}

fn runs_until(events: &Loop, met: impl Fn() -> bool + 'static) -> bool {
    let (was, quit, left) = (Rc::new(Cell::new(false)), events.clone(), Cell::new(crate::common::test_clock::TURNS / 4));
    let seen = was.clone();
    events.every(std::time::Duration::from_millis(1), move || {
        was.set(met());
        left.set(left.get() - 1);
        if !was.get() && left.get() > 0 {
            return Flow::Continue;
        }
        quit.quit();
        Flow::Stop
    });
    events.run();
    seen.get()
}

fn stands(id: &str, keys: &[&str]) -> (Rc<Beside>, File) {
    let at = Kind::Deb.place(id);
    std::fs::create_dir_all(&at).unwrap();
    boxed::write_lines(&at.join("allowed"), &keys.iter().map(|k| k.to_string()).collect::<Vec<_>>()).unwrap();
    let events = Loop::new();
    let display = crate::common::screen::connect(&events, || {}).expect("the stand-in desktop");
    let beside = Beside::new(Kind::Deb, id, &events, display);
    let app = runs_at(&at.join("runs")).unwrap();
    stand(&beside, &at.join("runs"), &at.join("turn")).unwrap();
    (beside, app)
}

fn solid(beside: &Rc<Beside>, how: f32) -> bool {
    let of = beside.clone();
    runs_until(&beside.events, move || of.fader.seen() == how)
}

#[test]
fn what_was_on_the_list_is_told_and_only_an_update_brings_it_again() {
    crate::ring::stand::alone(module_path!(), "what_was_on_the_list_is_told_and_only_an_update_brings_it_again", &[], |_desk| {
        let (id, kind) = ("example-call", Kind::Deb);
        let (beside, _app) = stands(id, &["network", "sound"]);
        assert!(told(kind, id).is_empty(), "told before it was shown");
        assert!(solid(&beside, 1.0));
        let next = || due(kind.allowed(id), &told(kind, id));
        assert!(next().is_empty());
        beside.shown.borrow().as_ref().unwrap().change(|a| {
            let camera = a.lines.iter().position(|l| l.key == CAMERA && !l.on).expect("the camera, off");
            a.update(Msg::Set(camera, true));
            a.update(Msg::Set(0, false));
        });
        assert_eq!(kind.allowed(id), ["sound", CAMERA]);
        assert!(next().is_empty(), "the person's own switch is told of again");
        kind.allow(id, "files", true).unwrap();
        assert_eq!(next(), ["sound", CAMERA, "files"], "an update brought it more");
    });
}

#[test]
fn the_list_goes_with_its_app() {
    crate::ring::stand::alone(module_path!(), "the_list_goes_with_its_app", &[], |_desk| {
        let (beside, app) = stands("example-call", &["network", "sound"]);
        assert!(solid(&beside, 1.0));
        drop(app);
        assert!(!runs_until(&beside.events, || false) && beside.ending.get(), "it stayed");
        assert_eq!(beside.fader.seen(), 0.0, "it went at once");
        assert!(told(Kind::Deb, "example-call").contains(&CAMERA.to_string()));
    });
}

#[test]
fn the_list_steps_aside_for_a_question() {
    crate::ring::stand::alone(module_path!(), "the_list_steps_aside_for_a_question", &[], |_desk| {
        let id = "example-call";
        std::fs::create_dir_all(Kind::Deb.place(id)).unwrap();
        let turn = Kind::Deb.place(id).join("turn");
        let ask = || question_turn::take(&turn, question_turn::NOT_ANOTHERS).expect("the list kept a question from being asked");
        let first = ask();
        let (beside, app) = stands(id, &["network", "sound"]);
        let looks = Cell::new(0);
        assert!(runs_until(&beside.events, move || looks.replace(looks.get() + 1) == 300));
        assert!(beside.shown.borrow().is_none() && told(Kind::Deb, id).is_empty(), "it came over the question");
        drop(first);
        assert!(solid(&beside, 1.0), "it did not come once the question was answered");
        beside.shown.borrow().as_ref().unwrap().change(|a| a.update(Msg::Set(0, false)));
        let second = ask();
        assert!(solid(&beside, 0.0), "it stayed under the question");
        drop(second);
        assert!(solid(&beside, 1.0), "it did not come back");
        let mut now = Vec::new();
        beside.shown.borrow().as_ref().unwrap().change(|a| now = a.lines.iter().map(|l| (l.on, l.changed)).collect());
        assert_eq!(now, [(false, true), (true, false), (false, false)]);
        let third = ask();
        assert!(solid(&beside, 0.0));
        drop(app);
        assert!(!runs_until(&beside.events, || false) && beside.ending.get(), "it waits for an answer though its app has ended");
        drop(third);
        assert_eq!(beside.fader.seen(), 0.0);
    });
}

#[test]
fn the_list_stays_while_any_run_of_its_app_lasts() {
    crate::ring::stand::alone(module_path!(), "the_list_stays_while_any_run_of_its_app_lasts", &[], |_desk| {
        let id = "example-call";
        let (beside, first) = stands(id, &["network", "sound"]);
        assert!(solid(&beside, 1.0));
        let second = runs_at(&Kind::Deb.place(id).join("runs")).expect("the list keeps a run from beginning");
        let mut child = std::process::Command::new("/bin/sleep").arg("1000").spawn().unwrap();
        drop(first);
        let looks = Cell::new(0);
        let stays = runs_until(&beside.events, move || looks.replace(looks.get() + 1) == 300) && !beside.ending.get();
        drop(second);
        let went = !runs_until(&beside.events, || false) && beside.ending.get();
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(stays, "it went with the first");
        assert!(went, "what the app started holds it");
    });
}

#[test]
fn no_line_moves_when_the_microphones_answer_changes() {
    use crate::store::pulse_guard::{answers_file, set, Standing};
    crate::ring::stand::alone(module_path!(), "no_line_moves_when_the_microphones_answer_changes", &[], |_desk| {
        let id = "example-call";
        let at = Kind::Deb.place(id);
        std::fs::create_dir_all(&at).unwrap();
        boxed::unboxed::keep_source(&at, &boxed::unboxed::Source::Debian).unwrap();
        let key = boxed::mic::key(&at).unwrap();
        set(&answers_file(), &key, Standing::Always).unwrap();
        let (beside, _app) = stands(id, &["network", "sound"]);
        assert!(solid(&beside, 1.0));
        let places = || {
            let mut found: Vec<f64> = Vec::new();
            beside.shown.borrow().as_ref().unwrap().change(|a| {
                let mut ui = crate::toolkit::ui::Ui::new(a.view(), crate::toolkit::theme::Theme::chosen());
                let wide = over_screen::window_width(WIDTH);
                let tall = over_screen::list_tall(&ui, wide, 5);
                ui.lay_at(wide, tall);
                let names = ["network", "sound", CAMERA, "microphone"].map(access::title);
                let said = ui.access("The list").nodes;
                let middle = |name: &str| said.iter().find(|(_, n)| n.label() == Some(name) || n.value() == Some(name)).and_then(|(_, n)| n.bounds()).map(|b| (b.y0 + b.y1) / 2.0);
                found = names.map(|name| middle(name).unwrap_or_else(|| panic!("{name} is not on the list"))).to_vec();
            });
            found
        };
        let at_first = places();
        assert!(at_first.is_sorted(), "{at_first:?}");
        let microphone = |a: &Allowed| a.lines.iter().position(|l| l.key == "microphone");
        beside.shown.borrow().as_ref().unwrap().change(|a| a.update(Msg::Set(microphone(a).unwrap(), false)));
        for answer in [None, Some(Standing::Always), Some(Standing::Never), Some(Standing::Off), Some(Standing::Never)] {
            if let Some(answer) = answer {
                set(&answers_file(), &key, answer).unwrap();
            }
            beside.look();
            assert_eq!(places(), at_first, "after {answer:?}");
        }
    });
}

#[test]
fn switches_turned_at_one_moment_are_both_kept() {
    const KEYS: [&str; 3] = ["network", "sound", "files"];
    let ways: [fn(&Path, &str, bool) -> std::io::Result<()>; 2] = [boxed::allow_of, |at, key, on| boxed::allow_at(at, &KEYS, key, on)];
    for (way, allow) in ways.into_iter().enumerate() {
        let d = crate::common::files::private_temp("one-moment").unwrap();
        let turns = KEYS.map(|key| {
            let d = d.clone();
            std::thread::spawn(move || (0..200).filter(|i| {
                let on = i % 2 == 1;
                allow(&d, key, on).unwrap();
                boxed::allowed_at(&d, &KEYS).iter().any(|k| k == key) != on
            }).count())
        });
        for t in turns {
            assert_eq!(t.join().unwrap(), 0, "way {way}: one was taken back by another's");
        }
        let mut now = boxed::allowed_at(&d, &KEYS);
        now.sort();
        assert_eq!(now, ["files", "network", "sound"]);
        std::fs::remove_dir_all(d).unwrap();
    }
}

#[test]
fn a_switch_turned_in_permissions_is_turned_in_the_list() {
    crate::ring::stand::alone(module_path!(), "a_switch_turned_in_permissions_is_turned_in_the_list", &[], |_desk| {
        let id = "example-call";
        let (beside, _app) = stands(id, &["network", "sound"]);
        assert!(solid(&beside, 1.0));
        beside.shown.borrow().as_ref().unwrap().change(|a| a.update(Msg::Set(0, false)));
        boxed::allow(id, "network", true).unwrap();
        boxed::allow(id, "sound", false).unwrap();
        boxed::allow(id, CAMERA, true).unwrap();
        let of = beside.clone();
        assert!(runs_until(&beside.events, move || {
            let mut on = Vec::new();
            of.shown.borrow().as_ref().unwrap().change(|a| on = a.lines.iter().map(|l| l.on).collect());
            on == [true, false, true]
        }));
    });
}

#[test]
fn a_yes_to_the_microphone_is_no_news() {
    let v = |k: &[&str]| k.iter().map(|k| k.to_string()).collect::<Vec<_>>();
    assert!(due(v(&["sound", "microphone"]), &v(&["sound"])).is_empty());
    assert_eq!(due(v(&["sound", "microphone", "files"]), &v(&["sound"])), ["sound", "microphone", "files"]);
}

#[test]
fn a_switch_is_kept_as_it_is_pressed() {
    let id = format!("first-switch-test-{}", std::process::id());
    let at = Kind::Deb.place(&id);
    std::fs::create_dir_all(&at).unwrap();
    Kind::Deb.allow(&id, "network", true).unwrap();
    let mut a = Allowed { kind: Kind::Deb, id: id.clone(), name: "Editor".into(), icons: Vec::new(), lines: lines(&["network", "files"]), close: Rc::new(|| ()) };
    let (next, not_saved) = (t!("store-first-next").to_string(), t!("store-sandbox-not-saved").to_string());
    let says = |a: &Allowed| a.view().said().into_iter().filter(|w| *w == next || *w == not_saved).collect::<Vec<_>>();
    assert!(says(&a).is_empty());
    a.update(Msg::Set(0, false));
    assert!(Kind::Deb.allowed(&id).is_empty());
    assert_eq!(says(&a), [next.clone()]);
    std::fs::remove_dir_all(&at).unwrap();
    std::fs::write(&at, "").unwrap();
    a.update(Msg::Set(1, false));
    assert!(a.lines[1].on && !a.lines[0].on);
    assert_eq!(says(&a), [not_saved.clone()], "one was turned and another failed");
    std::fs::remove_file(&at).unwrap();
    a.update(Msg::Set(1, false));
    assert_eq!(says(&a), [next.clone()]);
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn sound_is_not_said_to_wait_for_the_next_opening() {
    let id = format!("first-sound-test-{}", std::process::id());
    let at = Kind::Deb.place(&id);
    std::fs::create_dir_all(&at).unwrap();
    for key in ["network", "sound"] {
        Kind::Deb.allow(&id, key, true).unwrap();
    }
    let mut a = Allowed { kind: Kind::Deb, id: id.clone(), name: "Editor".into(), icons: Vec::new(), lines: lines(&["network", "sound"]), close: Rc::new(|| ()) };
    let waits = |a: &Allowed| a.view().said().iter().any(|w| w == t!("store-first-next"));
    a.update(Msg::Set(1, false));
    assert!(!a.lines[1].on && !waits(&a));
    Kind::Deb.allow(&id, "sound", true).unwrap();
    heard_of_the_rest(Kind::Deb, &id, &mut a.lines);
    assert!(a.lines[1].on && !waits(&a));
    a.update(Msg::Set(0, false));
    assert!(waits(&a), "the network's does wait");
    assert!(from_next(Kind::Flathub, "sound") && !from_next(Kind::AppImage, "sound"));
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn a_list_that_comes_back_says_what_was_answered_about_the_microphone() {
    use crate::store::pulse_guard::{answers_file, set, Standing};
    crate::ring::stand::alone(module_path!(), "a_list_that_comes_back_says_what_was_answered_about_the_microphone", &[], |_desk| {
        let (id, asks) = ("example-call", t!("store-first-asks"));
        let (beside, _app) = stands(id, &["network", "sound"]);
        assert!(solid(&beside, 1.0));
        let at = Kind::Deb.place(id);
        boxed::unboxed::keep_source(&at, &boxed::unboxed::Source::Debian).unwrap();
        let key = boxed::mic::key(&at).expect("what an answer is tied to");
        let now = || {
            let (mut said, mut on) = (false, None);
            beside.shown.borrow().as_ref().unwrap().change(|a| {
                said = a.view().said().iter().any(|w| w == asks);
                on = a.lines.iter().find(|l| l.key == "microphone").map(|l| l.on);
            });
            (said, on)
        };
        assert_eq!(now(), (true, None));
        for (answer, wanted) in [(None, (true, None)), (Some(Standing::Always), (false, Some(true))), (Some(Standing::Never), (false, Some(false))), (Some(Standing::Off), (true, None))] {
            let question = question_turn::take(&at.join("turn"), question_turn::NOT_ANOTHERS).unwrap();
            assert!(solid(&beside, 0.0));
            if let Some(answer) = answer {
                set(&answers_file(), &key, answer).unwrap();
            }
            drop(question);
            assert!(solid(&beside, 1.0));
            assert_eq!(now(), wanted, "after {answer:?}");
        }
        set(&answers_file(), &key, Standing::Always).unwrap();
        let mut said = Vec::new();
        beside.shown.borrow().as_ref().unwrap().change(|a| {
            heard_of_the_microphone(a.kind, &a.id, &mut a.lines);
            let at = a.lines.iter().position(|l| l.key == "microphone").unwrap();
            a.update(Msg::Set(at, false));
            said = a.view().said();
        });
        assert_eq!(boxed::mic::settled(&at), None);
        assert!(!said.iter().any(|w| w == t!("store-first-next")), "{said:?}");
    });
}

#[test]
fn the_camera_is_offered_off_to_an_app_that_may_call() {
    let now = |keys: &[&str]| keys.iter().map(|k| k.to_string()).collect::<Vec<_>>();
    assert!(may_call(Kind::Deb, &now(&["network", "sound"])) && may_call(Kind::AppImage, &now(&["sound", "files", "network"])));
    assert!(!may_call(Kind::Deb, &now(&["sound"])) && !may_call(Kind::Deb, &now(&["network", "sound", "camera"])));
    assert!(!may_call(Kind::Flathub, &now(&["network", "sound"])));
}

#[test]
fn the_microphone_is_said_to_ask_first_where_there_is_sound() {
    let asks = |keys: &[&str]| view_of("Editor", &[], &lines(keys)).said().iter().any(|w| w == t!("store-first-asks"));
    assert!(asks(&["network", "sound"]) && !asks(&["network"]) && !asks(&["sound", "microphone"]));
    assert_eq!(Kind::Flathub.words("sound"), "sound-and-microphone", "Flatpak gives both or neither");
    assert!(!asks(&["sound-and-microphone"]));
    let may = view_of("Editor", &[], &lines(&["devices", MAY_RECORD]));
    assert!(may.said().iter().any(|w| w == t!("store-first-may-record")) && !asks(&["devices", MAY_RECORD]));
}

fn taller(before: impl Fn() -> Node<Msg>, after: impl Fn() -> Node<Msg>, wide: u32) -> Option<String> {
    let tall = |view: Node<Msg>| crate::toolkit::ui::Ui::new(view, crate::toolkit::theme::Theme::chosen()).natural_height(wide as f32);
    let (was, is) = (tall(before()), tall(after()));
    (was != is).then(|| format!("{was} tall is now {is}"))
}

#[test]
fn it_is_one_floating_card_and_nothing_said_of_a_switch_moves_anything() {
    use crate::common::{cut_window::{moved, needless_bar, not_beside, unframed}, shipped_languages::{in_language, tags}};
    let mut wrong = Vec::new();
    for tag in tags() {
        in_language(&tag, || {
            for keys in [boxed::ALLOWED.to_vec(), access::FLATPAK.iter().map(|p| p.words).collect(), vec!["network", "sound", "files", CAMERA]] {
                let at_first = lines(&keys);
                let off: Vec<Line> = at_first.iter().map(|l| Line { on: false, changed: true, ..l.clone() }).collect();
                let failed: Vec<Line> = at_first.iter().map(|l| Line { failed: true, ..l.clone() }).collect();
                let view = |l: &[Line]| view_of("Editor", &[], l);
                let wide = over_screen::window_width(WIDTH);
                let close = t!("store-first-close");
                let answered: Vec<Line> = at_first.iter().cloned().chain(lines(&["microphone"])).collect();
                if keys.contains(&"sound") && !keys.contains(&"microphone") {
                    wrong.extend(taller(|| view(&at_first), || view(&answered), wide).map(|w| format!("{tag}: {w}")));
                }
                wrong.extend(unframed(|| view(&at_first), wide).into_iter().chain(moved(|| view(&at_first), || view(&off), wide))
                    .chain(not_beside(|| view(&off), t!("store-first-next"), close, wide)).chain(not_beside(|| view(&failed), t!("store-sandbox-not-saved"), close, wide))
                    .chain(moved(|| view(&at_first), || view(&failed), wide))
                    .chain(needless_bar(|| view(&at_first), wide, at_first.len() + 1)).map(|w| format!("{tag}: {w}")));
            }
        });
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const SHORT_OF: f32 = 48.0;

#[test]
fn it_stands_beside_the_app_and_whole_on_a_small_screen() {
    use crate::common::shipped_languages::{in_language, tags};
    use crate::toolkit::{theme::Theme, ui::Ui};
    assert_eq!((beside(false), beside(true)), (Edges::RIGHT, Edges::LEFT));
    let (wide, margin) = (over_screen::window_width(WIDTH), over_screen::margin());
    for tag in tags() {
        in_language(&tag, || for (across, down) in [(1504.0, 1003.0), (1280.0, 800.0)] {
            let mut ui = Ui::new(view_of("Editor", &[], &lines(boxed::ALLOWED)), Theme::chosen());
            let tall = ui.natural_height(wide as f32).ceil().min(down - SHORT_OF);
            assert!((WIDTH as f32) < across / 2.0, "{tag}: the card takes half of a screen {across} wide");
            ui.lay_at(wide, tall as u32);
            let close = ui.boxes().last().unwrap().1;
            assert!(close.y + close.h <= tall - margin && close.x + close.w <= wide as f32 - margin, "{tag}: {close:?} in {wide} by {tall}");
        });
    }
}

fn ill_set(name: &str, room: f32) -> Option<String> {
    use crate::toolkit::text::{Fonts, Style};
    thread_local! {
        static FONTS: Fonts = Fonts::new();
    }
    let (size, weight) = sheet().form_label;
    let style = Style { weight, ..Style::new(size) };
    let whole = over_screen::room(WIDTH, sheet().badge + sheet().switch.0 + 2.0 * (GAP + sheet().line_padding));
    FONTS.with(|fonts| {
        let l = fonts.layout(name, &style, Some(room));
        let stood: Vec<&str> = l.lines.iter().map(|l| name[l.range.clone()].trim()).collect();
        let alone = stood.windows(2).any(|two| !two[0].contains(' ') && two[1].split(' ').next()
            .is_some_and(|next| fonts.layout(&format!("{} {next}", two[0]), &style, None).widest() <= whole));
        (stood.len() > 2 || name.contains(' ') && alone).then(|| format!("in {room} points: {stood:?}"))
    })
}

#[test]
fn a_name_takes_two_lines_at_most_and_never_one_word_to_a_line() {
    use crate::common::shipped_languages::{in_language, tags};
    use crate::toolkit::{theme::Theme, ui::Ui};
    let mut wrong = Vec::new();
    for tag in tags() {
        in_language(&tag, || for keys in [boxed::ALLOWED.to_vec(), vec!["network", "sound", "files", CAMERA], access::FLATPAK.iter().map(|p| p.words).chain([MAY_RECORD]).collect()] {
            let shown = lines(&keys);
            let asks = keys.contains(&"sound") && !keys.contains(&"microphone");
            let names: Vec<&str> = keys.iter().map(|k| access::title(if *k == MAY_RECORD { "microphone" } else { k })).chain(asks.then(|| access::title("microphone"))).collect();
            for (down, scale) in [(1003.0, 1.5), (800.0, 1.0), (800.0, 1.25), (800.0, 1.75), (800.0, 2.0)] {
                let mut ui = Ui::new(view_of("Editor", &[], &shown), Theme::chosen());
                let across = over_screen::window_width(WIDTH);
                let tall = (over_screen::list_tall(&ui, across, shown.len() + 1) as f32).min(down - SHORT_OF);
                ui.paint(&mut tiny_skia::Pixmap::new(1, 1).unwrap().as_mut(), scale);
                ui.lay_at((across as f32 * scale) as u32, (tall * scale) as u32);
                let boxes = ui.boxes();
                let badge = (sheet().badge * scale).round();
                let middle = |r: &crate::toolkit::widget::Rect| r.y + r.h / 2.0;
                wrong.extend(boxes.windows(2).filter(|b| (b[0].1.w, b[0].1.h) == (badge, badge) && (middle(&b[0].1) - middle(&b[1].1)).abs() > 1.0)
                    .map(|b| format!("{tag} at {scale}: a name is not level with its icon: {b:?}")));
                let rooms: Vec<f32> = boxes.windows(2).filter(|b| (b[0].1.w, b[0].1.h) == (badge, badge)).map(|b| b[1].1.w / scale).collect();
                assert_eq!(rooms.len(), names.len(), "{tag}: {boxes:?}");
                wrong.extend(names.iter().zip(rooms).filter_map(|(name, room)| ill_set(name, room + 0.5)).map(|w| format!("{tag} at {scale}: {w}")));
            }
        });
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
