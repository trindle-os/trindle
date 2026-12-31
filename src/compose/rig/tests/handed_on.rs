//! A second start of Trindle's own part hands its words to the one running through the compositor, over the connection the desktop handed it.

use crate::rig::kept_ring::{beat, KeptRing};
use crate::rig::*;

#[test]
fn a_second_starts_words_reach_the_one_running_only_from_the_desktops_own() {
    alone("rig::tests::handed_on::a_second_starts_words_reach_the_one_running_only_from_the_desktops_own", |dir| {
        use crate::desktop_word::Word;
        let mut rig = Rig::new(dir);
        let handed = || ClientState { handed: true, ..ClientState::default() };
        let settings = rig.join(handed());
        rig.hear(settings, "trindle-settings");
        let second = rig.join(handed());
        let w = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(rig.hand_on(second, "trindle-settings", &["--page", "about"]), Some(true));
        assert_eq!(rig.handed(settings), [(w(&["--page", "about"]), false)]);
        let stranger = rig.join(ClientState::default());
        rig.hear(stranger, "trindle-settings");
        assert_eq!(rig.hand_on(stranger, "trindle-settings", &["--panel", "keyboard"]), Some(false), "another program handed words on");
        assert_eq!(rig.hand_on(second, "trindle-settings", &[]), Some(true));
        assert_eq!(rig.handed(settings), [(w(&[]), false)], "another program took the place of the one running");
        assert!(rig.handed(stranger).is_empty());
        let unasked = rig.join(ClientState { handed: true, unasked: true, ..ClientState::default() });
        assert_eq!(rig.hand_on(unasked, "trindle-settings", &["--page", "updates"]), Some(true));
        assert_eq!(rig.handed(settings), [(w(&["--page", "updates"]), true)]);
        assert_eq!(rig.hand_on(second, "trindle-apps", &[]), Some(false));
        let keyring = rig.join(handed());
        rig.hear(keyring, "trindle-keyring");
        assert_eq!(rig.hand_on(second, "trindle-keyring", &[]), Some(false), "a part that hands nothing on was heard");
        for part in ["trindle-activity", "trindle-drives", "trindle-text", "trindle-report", "trindle-eye-dropper"] {
            let running = rig.join(handed());
            rig.hear(running, part);
            assert_eq!(rig.hand_on(second, part, &["--take"]), Some(true), "{part} was not told");
            assert_eq!(rig.handed(running), [(w(&["--take"]), false)], "{part}");
        }
        let _ring = rig.kept_ring();
        rig.told_words();
        let before = rig.words.len();
        assert_eq!(rig.hand_on(stranger, "trindle-ring", &["--power"]), Some(false), "another program handed the ring words");
        assert_eq!(rig.hand_on(second, "trindle-ring", &["--restyle"]), Some(true));
        assert_eq!(rig.told_words()[before..], [Word::Ring { words: w(&["--restyle"]), own: false }]);
        rig.hang_up(settings);
        assert_eq!(rig.hand_on(second, "trindle-settings", &[]), Some(false));
    });
}

#[test]
fn the_ring_out_for_words_handed_on_takes_no_press_until_it_has_settled() {
    alone("rig::tests::handed_on::the_ring_out_for_words_handed_on_takes_no_press_until_it_has_settled", |dir| {
        let mut rig = Rig::new(dir);
        let mut ring = rig.kept_ring();
        // SAFETY: fcntl only sets a flag on a file the test owns.
        assert_eq!(unsafe { libc::fcntl(std::os::fd::AsRawFd::as_raw_fd(&ring.hand), libc::F_SETFL, libc::O_NONBLOCK) }, 0);
        let mut seen = crate::own_press::Seen::default();
        let mut own = |rig: &mut Rig, ring: &mut KeptRing| -> Vec<bool> {
            seen.read(&mut ring.hand);
            rig.numbered(ring.who).into_iter().map(|n| seen.has(n)).collect()
        };
        beat(&mut ring.pulse);
        let panel = rig.panel(ring.who, "trindle-ring");
        rig.move_by_hand(0.5, 0.5);
        rig.click_by_hand();
        assert_eq!(own(&mut rig, &mut ring), [true, true], "the ring the person opened took no press at once");
        rig.put_away(&panel);
        let second = rig.join(ClientState { handed: true, ..ClientState::default() });
        assert_eq!(rig.hand_on(second, "trindle-ring", &["--power"]), Some(true));
        let _page = rig.panel(ring.who, "trindle-ring");
        rig.move_by_hand(0.5, 0.5);
        rig.click_by_hand();
        assert_eq!(own(&mut rig, &mut ring), [false, false], "the ring out for words handed on took a press before it settled");
        rig.rest_by_hand(0.5, 0.5);
        rig.click_by_hand();
        assert_eq!(own(&mut rig, &mut ring), [true, true], "the person's press on the settled ring did not count");
    });
}

fn running_as_it_is(rig: &mut Rig, part: &str, app_id: &str) -> (usize, usize, wayland_client::protocol::wl_surface::WlSurface) {
    let hearer = rig.join(ClientState { handed: true, ..ClientState::default() });
    rig.hear(hearer, part);
    let handed_window = crate::desktop_word::handed_to(part, None) == Some(true);
    let window_program = if handed_window { hearer } else { rig.join(ClientState::default()) };
    let surface = rig.window_called(window_program, app_id);
    (hearer, window_program, surface)
}

const PARTS: [(&str, &str); 7] = [("trindle-settings", "org.trindle.Settings"), ("trindle-apps", "org.trindle.Store"), ("trindle-text", "org.trindle.Text"),
    ("trindle-activity", "org.trindle.Activity"), ("trindle-drives", "org.trindle.Drives"), ("trindle-report", "org.trindle.report"),
    ("trindle-eye-dropper", "org.trindle.EyeDropperList")];

#[test]
fn a_part_handed_words_unasked_shows_it_wants_attention() {
    alone("rig::tests::handed_on::a_part_handed_words_unasked_shows_it_wants_attention", |dir| {
        let mut rig = Rig::new(dir);
        let unasked = rig.join(ClientState { handed: true, unasked: true, ..ClientState::default() });
        for (part, app_id) in PARTS {
            let (_, running, surface) = running_as_it_is(&mut rig, part, app_id);
            let other = rig.join(ClientState::default());
            rig.window_called(other, "org.example.Editor");
            rig.onto_the_window_in_front();
            assert_eq!(rig.hand_on(unasked, part, &[]), Some(true), "{part}");
            let window = rig.state.window_for_surface(&rig.server_side(running, &surface)).expect("the window");
            assert!(crate::panel::asked_attention(&window), "{part}'s window, handed words unasked, showed nothing");
        }
    });
}

#[test]
fn a_part_handed_words_at_a_vouched_press_comes_forward_without_the_keyboard() {
    alone("rig::tests::handed_on::a_part_handed_words_at_a_vouched_press_comes_forward_without_the_keyboard", |dir| {
        let mut rig = Rig::new(dir);
        let forward = rig.join(ClientState { handed: true, forward: true, ..ClientState::default() });
        for (part, app_id) in PARTS {
            let (_, running, surface) = running_as_it_is(&mut rig, part, app_id);
            let other = rig.join(ClientState::default());
            rig.window_called(other, "org.example.Editor");
            rig.onto_the_window_in_front();
            let in_use = rig.state.focused_window();
            assert_eq!(rig.hand_on(forward, part, &[]), Some(true), "{part}");
            let window = rig.state.window_for_surface(&rig.server_side(running, &surface)).expect("the window");
            assert_eq!(rig.state.space.elements().last(), Some(&window), "{part}'s window did not come forward");
            assert_eq!(rig.state.focused_window(), in_use, "{part}'s window took the keyboard");
        }
    });
}

fn turn(rig: &mut Rig) {
    rig.state.space.refresh();
    rig.state.refresh_panel();
    rig.pump();
}

#[test]
fn the_keyboard_never_falls_to_a_part_another_program_brought_out() {
    alone("rig::tests::handed_on::the_keyboard_never_falls_to_a_part_another_program_brought_out", |dir| {
        for (how, minimise) in [("opened unasked", false), ("opened at a vouched press", false), ("handed words", false), ("opened unasked", true)] {
            let mut rig = Rig::new(dir);
            let older = rig.join(ClientState::default());
            let chosen = rig.window_called(older, "org.example.Older");
            rig.onto_the_window_in_front();
            let hostile = rig.join(ClientState::default());
            let in_use = rig.window_called(hostile, "org.example.Hostile");
            rig.onto_the_window_in_front();
            let (part, surface) = match how {
                "handed words" => {
                    let (_, running, surface) = running_as_it_is(&mut rig, "trindle-text", "org.trindle.Text");
                    rig.choose(hostile, &in_use);
                    let unasked = rig.join(ClientState { handed: true, unasked: true, ..ClientState::default() });
                    assert_eq!(rig.hand_on(unasked, "trindle-text", &[]), Some(true));
                    (running, surface)
                }
                _ => {
                    let (unasked, forward) = (how == "opened unasked", how != "opened unasked");
                    let settings = rig.join(ClientState { handed: true, unasked, forward, ..ClientState::default() });
                    (settings, rig.window_called(settings, "org.trindle.Settings"))
                }
            };
            let window = rig.state.find_window(&rig.server_side(part, &surface)).expect("the part's window");
            if minimise {
                let gone = rig.server_side(hostile, &in_use);
                rig.state.set_window_minimized(&gone, true);
                rig.pump();
            } else {
                rig.hang_up(hostile);
                turn(&mut rig);
            }
            assert_ne!(rig.state.focused_window(), Some(window.clone()), "the part {how} took the keyboard as the window in use went");
            let before = rig.state.find_window(&rig.server_side(older, &chosen));
            assert_eq!(rig.state.focused_window(), before, "the keyboard did not go back to the window chosen before ({how})");
            rig.choose(part, &surface);
            let next = rig.join(ClientState::default());
            rig.window_called(next, "org.example.Next");
            rig.onto_the_window_in_front();
            rig.hang_up(next);
            turn(&mut rig);
            assert_eq!(rig.state.focused_window(), Some(window), "the part the person chose lost the keyboard ({how})");
        }
    });
}

#[test]
fn each_part_started_unasked_opens_behind_without_the_keyboard() {
    alone("rig::tests::handed_on::each_part_started_unasked_opens_behind_without_the_keyboard", |dir| {
        for (part, app_id) in PARTS {
            let mut rig = Rig::new(dir);
            let older = rig.join(ClientState::default());
            let chosen = rig.window_called(older, "org.example.Older");
            rig.onto_the_window_in_front();
            let hostile = rig.join(ClientState::default());
            rig.window_called(hostile, "org.example.Hostile");
            rig.onto_the_window_in_front();
            let in_use = rig.state.focused_window();
            let started = rig.join(ClientState { handed: true, unasked: true, ..ClientState::default() });
            let window_handed = crate::desktop_word::handed_to(part, None) == Some(true);
            let on = if window_handed { started } else { rig.join(ClientState::default()) };
            let surface = rig.window_called(on, app_id);
            let window = rig.state.find_window(&rig.server_side(on, &surface)).expect("the part's window");
            assert_eq!(rig.state.focused_window(), in_use, "{part}, started unasked, took the keyboard");
            assert_ne!(rig.state.space.elements().last(), Some(&window), "{part}, started unasked, came out in front");
            assert!(crate::panel::asked_attention(&window), "{part}, started unasked, showed nothing");
            rig.hang_up(hostile);
            turn(&mut rig);
            let before = rig.state.find_window(&rig.server_side(older, &chosen));
            assert_eq!(rig.state.focused_window(), before, "the keyboard fell to {part}, started unasked");
        }
    });
}

#[test]
fn a_part_opened_again_by_the_persons_own_key_chooses_the_window_another_program_brought_out() {
    alone("rig::tests::handed_on::a_part_opened_again_by_the_persons_own_key_chooses_the_window_another_program_brought_out", |dir| {
        for (how, by_hand) in [("the person's own key", true), ("a made-up key", false)] {
            let mut rig = Rig::new(dir);
            let (_, running, surface) = running_as_it_is(&mut rig, "trindle-settings", "org.trindle.Settings");
            let window = rig.state.find_window(&rig.server_side(running, &surface)).expect("Settings' window");
            let unasked = rig.join(ClientState { handed: true, unasked: true, ..ClientState::default() });
            let bring_out = |rig: &mut Rig| {
                let other = rig.join(ClientState::default());
                rig.window_called(other, "org.example.Editor");
                rig.onto_the_window_in_front();
                assert_eq!(rig.hand_on(unasked, "trindle-settings", &[]), Some(true));
                assert!(!crate::panel::chosen(&window), "Settings was not marked as another program's, so the test proves nothing");
            };
            bring_out(&mut rig);
            let again = rig.join_by_key(by_hand);
            assert_eq!(rig.hand_on(again, "trindle-settings", &["--page", "about"]), Some(true));
            turn(&mut rig);
            let had = rig.state.focused_window() == Some(window.clone());
            assert_eq!(had, by_hand, "Settings opened again by {how}: keyboard {had}");
            if by_hand {
                bring_out(&mut rig);
                assert_eq!(rig.hand_on(again, "trindle-settings", &[]), Some(true));
                turn(&mut rig);
                assert_ne!(rig.state.focused_window(), Some(window), "one key of the person's chose Settings twice");
            }
        }
    });
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Apps {
    Closed,
    Open,
    Minimised,
    Hidden,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Press {
    Good,
    None,
    Old,
}

const APPS: &str = "org.trindle.Store";

fn package_window(rig: &mut Rig, apps: usize, token: Option<&str>) -> wayland_client::protocol::wl_surface::WlSurface {
    match token {
        Some(token) => rig.window_passed(apps, APPS, token),
        None => rig.window_called(apps, APPS),
    }
}

fn old_token(rig: &mut Rig, files: usize) -> String {
    let data = smithay::wayland::xdg_activation::XdgActivationTokenData {
        client_id: Some(rig.programs[files].id.clone()),
        timestamp: crate::instant::now() - crate::wm::TOKEN_LIFE,
        ..Default::default()
    };
    rig.state.xdg_activation_state.create_external_token(data).0.as_str().to_string()
}

fn double_press(rig: &mut Rig, how: Apps, press: Press, known: ClientState) -> (bool, bool) {
    let ring = rig.join(ClientState { ours: true, ..ClientState::default() });
    let running = (how != Apps::Closed).then(|| {
        let apps = rig.join(known);
        rig.hear(apps, "trindle-apps");
        let surface = rig.window_called(apps, APPS);
        (apps, surface)
    });
    let files = rig.join(ClientState::default());
    rig.window_called(files, "org.example.Files");
    rig.onto_the_window_in_front();
    let in_use = rig.state.focused_window();
    if let (Apps::Minimised, Some((apps, surface))) = (how, &running) {
        let gone = rig.server_side(*apps, surface);
        rig.state.set_window_minimized(&gone, true);
        rig.pump();
    }
    if let (Apps::Hidden, Some((_, surface))) = (how, &running) {
        rig.put_away(surface);
        turn(rig);
    }
    let serial = *rig.programs[files].program.numbered.last().expect("the press");
    let token = match press {
        Press::Old => old_token(rig, files),
        _ => rig.ask_token(files, serial),
    };
    let start = match press {
        Press::None => rig.join(ClientState { handed: true, unasked: true, ..ClientState::default() }),
        _ => rig.join_vouched(ring, &token),
    };
    let (apps, package) = match &running {
        Some((apps, _)) => {
            assert_eq!(rig.hand_on(start, "trindle-apps", &["--deb", "/home/john/a.deb"]), Some(true));
            let told = rig.press_tokens(*apps).pop();
            assert_eq!(told.is_some(), press == Press::Good, "Apps {how:?}, press {press:?}: told {told:?}");
            (*apps, package_window(rig, *apps, told.as_deref()))
        }
        None => (start, package_window(rig, start, (press != Press::None).then_some(token.as_str()))),
    };
    let window = rig.state.find_window(&rig.server_side(apps, &package)).expect("the package window");
    (rig.state.space.elements().last() == Some(&window), rig.state.focused_window() != in_use)
}

fn handed_by_the_person() -> ClientState {
    ClientState { handed: true, ..ClientState::default() }
}

#[test]
fn a_file_double_pressed_opens_in_front_without_the_keyboard() {
    alone("rig::tests::handed_on::a_file_double_pressed_opens_in_front_without_the_keyboard", |dir| {
        for how in [Apps::Closed, Apps::Open, Apps::Minimised] {
            let mut rig = Rig::new(dir);
            let got = double_press(&mut rig, how, Press::Good, handed_by_the_person());
            assert_eq!(got, (true, false), "Apps {how:?}: (in front, keyboard moved)");
        }
    });
}

#[test]
fn a_file_asked_for_with_no_good_press_opens_behind() {
    alone("rig::tests::handed_on::a_file_asked_for_with_no_good_press_opens_behind", |dir| {
        for press in [Press::None, Press::Old] {
            let mut rig = Rig::new(dir);
            let got = double_press(&mut rig, Apps::Closed, press, handed_by_the_person());
            assert_eq!(got, (false, false), "press {press:?}: (in front, keyboard moved)");
        }
    });
}

fn a_command_while_the_person_types(rig: &mut Rig) -> (usize, wayland_client::protocol::wl_surface::WlSurface, usize) {
    let (_, apps, main) = running_as_it_is(rig, "trindle-apps", APPS);
    let text = rig.join(ClientState::default());
    rig.window_called(text, "org.example.Text");
    rig.onto_the_window_in_front();
    let command = rig.join(ClientState { handed: true, unasked: true, ..ClientState::default() });
    assert_eq!(rig.hand_on(command, "trindle-apps", &["--deb", "/home/john/a.deb"]), Some(true));
    (apps, main, text)
}

#[test]
fn a_file_asked_for_by_a_command_never_takes_the_keyboard() {
    alone("rig::tests::handed_on::a_file_asked_for_by_a_command_never_takes_the_keyboard", |dir| {
        let mut rig = Rig::new(dir);
        let (apps, _, text) = a_command_while_the_person_types(&mut rig);
        let in_use = rig.state.focused_window();
        rig.key_by_hand(KEY_A);
        assert_eq!(rig.pressed(text), [KEY_A], "a key typed as the command came was lost");
        rig.window_called(apps, APPS);
        assert_eq!(rig.state.focused_window(), in_use, "the package window took the keyboard");
        rig.key_by_hand(KEY_A);
        assert_eq!(rig.pressed(text), [KEY_A, KEY_A], "a key typed as the package window opened was lost");
    });
}

#[test]
fn a_command_never_moves_the_keyboard_to_apps_put_away() {
    alone("rig::tests::handed_on::a_command_never_moves_the_keyboard_to_apps_put_away", |dir| {
        for how in [Apps::Minimised, Apps::Hidden] {
            let mut rig = Rig::new(dir);
            let (_, keys_moved) = double_press(&mut rig, how, Press::None, handed_by_the_person());
            assert!(!keys_moved, "Apps {how:?}: the package window took the keyboard");
        }
    });
}

#[test]
fn a_file_opened_in_apps_after_the_person_clicks_it_takes_the_keyboard() {
    alone("rig::tests::handed_on::a_file_opened_in_apps_after_the_person_clicks_it_takes_the_keyboard", |dir| {
        let mut rig = Rig::new(dir);
        let (apps, main, _) = a_command_while_the_person_types(&mut rig);
        rig.window_called(apps, APPS);
        rig.choose(apps, &main);
        let opened = rig.window_called(apps, APPS);
        let window = rig.state.find_window(&rig.server_side(apps, &opened)).expect("the window opened");
        assert_eq!(rig.state.focused_window(), Some(window), "the file the person opened in Apps took no keyboard");
    });
}

#[test]
fn a_question_belonging_to_a_package_window_still_takes_the_keyboard() {
    alone("rig::tests::handed_on::a_question_belonging_to_a_package_window_still_takes_the_keyboard", |dir| {
        let mut rig = Rig::new(dir);
        let (apps, _, _) = a_command_while_the_person_types(&mut rig);
        let (package, top) = rig.toplevel_called(apps, APPS, None);
        rig.choose(apps, &package);
        let (confirm, _) = rig.toplevel_called(apps, APPS, Some(&top));
        let window = rig.state.find_window(&rig.server_side(apps, &confirm)).expect("the confirm window");
        assert_eq!(rig.state.space.elements().last(), Some(&window), "the confirm window is not in front");
        assert_eq!(rig.state.focused_window(), Some(window), "the confirm window took no keyboard");

        let mut rig = Rig::new(dir);
        let (apps, _, _) = a_command_while_the_person_types(&mut rig);
        rig.window_called(apps, APPS);
        let asker = rig.join(ClientState { ours: true, ..ClientState::default() });
        rig.panel(asker, crate::trusted::QUESTION);
        assert_eq!(rig.keys_with().as_deref(), Some(crate::trusted::QUESTION), "the password box took no keyboard");
    });
}

#[test]
fn settings_and_text_are_still_handed_their_words_at_a_press_and_without() {
    alone("rig::tests::handed_on::settings_and_text_are_still_handed_their_words_at_a_press_and_without", |dir| {
        let mut rig = Rig::new(dir);
        let ring = rig.join(ClientState { ours: true, ..ClientState::default() });
        for (part, app_id) in [("trindle-settings", "org.trindle.Settings"), ("trindle-text", "org.trindle.Text")] {
            let (hearer, _, _) = running_as_it_is(&mut rig, part, app_id);
            let files = rig.join(ClientState::default());
            rig.window_called(files, "org.example.Files");
            rig.onto_the_window_in_front();
            let serial = *rig.programs[files].program.numbered.last().expect("the press");
            let w = vec!["a".to_string()];
            let token = rig.ask_token(files, serial);
            let pressed = rig.join_vouched(ring, &token);
            assert_eq!(rig.hand_on(pressed, part, &["a"]), Some(true), "{part} was not told");
            assert_eq!((rig.handed(hearer), rig.press_tokens(hearer).len()), (vec![(w.clone(), true)], 1), "{part}");
            let command = rig.join(ClientState { handed: true, unasked: true, ..ClientState::default() });
            assert_eq!(rig.hand_on(command, part, &["a"]), Some(true), "{part} was not told");
            assert_eq!((rig.handed(hearer), rig.press_tokens(hearer).len()), (vec![(w, true)], 0), "{part}");
        }
    });
}
