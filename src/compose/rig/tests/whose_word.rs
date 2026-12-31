//! Whose word the compositor takes.

#[cfg(test)]
use crate::rig::*;
use crate::sandbox;
use smithay::wayland::security_context::SecurityContext;

fn kept_context(rig: &mut Rig, who: usize, engine: &str, id: &str) -> SecurityContext {
    let given = SecurityContext {
        sandbox_engine: Some(engine.into()),
        app_id: Some(id.into()),
        instance_id: None,
        creator_client_id: rig.programs[who].id.clone(),
    };
    rig.state.named_by_its_maker(given)
}

#[test]
fn only_trindles_launcher_names_a_box_trindles_own() {
    alone("rig::tests::whose_word::only_trindles_launcher_names_a_box_trindles_own", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let engines = [sandbox::BOXED, sandbox::CONTROL, sandbox::CAPTURE, sandbox::CONTROL_CAPTURE, sandbox::CONTROL_KEPT, sandbox::CAPTURE_KEPT,
                       sandbox::CONTROL_CAPTURE_KEPT];
        for engine in engines {
            let kept = kept_context(&mut rig, who, engine, crate::own_hands::FLOW);
            assert_eq!((kept.sandbox_engine, kept.app_id), (None, None), "{engine}: another program named a box Trindle's");
        }
        let kept = kept_context(&mut rig, who, "org.flatpak", "com.brave.Browser");
        assert_eq!((kept.sandbox_engine.as_deref(), kept.app_id.as_deref()), (Some("org.flatpak"), Some("com.brave.Browser")));
        assert_eq!(kept_context(&mut rig, who, "org.flatpak", crate::own_hands::FLOW).app_id, None);
        let program = dir.join("trindle");
        std::fs::remove_file(&program).unwrap();
        std::os::unix::fs::symlink(std::env::current_exe().unwrap(), &program).unwrap();
        for engine in engines {
            let kept = kept_context(&mut rig, who, engine, crate::own_hands::FLOW);
            assert_eq!((kept.sandbox_engine, kept.app_id), (None, None), "{engine}: Trindle's program file on a connection of its own named a box Trindle's");
        }
        let handed = rig.join(ClientState { handed: true, ..ClientState::default() });
        let ring = rig.join(ClientState { panel_program: true, ..ClientState::default() });
        for (launcher, engine) in [handed, ring].into_iter().flat_map(|l| engines.map(|e| (l, e))) {
            let kept = kept_context(&mut rig, launcher, engine, crate::own_hands::FLOW);
            assert_eq!((kept.sandbox_engine.as_deref(), kept.app_id.as_deref()), (Some(engine), Some(crate::own_hands::FLOW)), "{engine}: the launcher's name was lost");
        }
    });
}

#[test]
fn only_what_a_box_loses_is_said_in_the_log() {
    alone("rig::tests::whose_word::only_what_a_box_loses_is_said_in_the_log", |dir| {
        let log = dir.join("said");
        let written = std::fs::File::options().create(true).append(true).open(&log).unwrap();
        let logger = tracing_subscriber::fmt().with_max_level(tracing::Level::WARN).with_writer(std::sync::Arc::new(written)).with_ansi(false).finish();
        let _logging = tracing::subscriber::set_default(logger);
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let said = || {
            let all = std::fs::read_to_string(&log).unwrap();
            std::fs::write(&log, "").unwrap();
            all
        };
        said();
        let kept = kept_context(&mut rig, who, sandbox::BOXED, "appimage-probe");
        assert_eq!((kept.sandbox_engine.as_deref(), kept.app_id.as_deref()), (None, Some("appimage-probe")));
        assert_eq!(said(), "", "an ordinary start is spoken of");
        for (engine, id) in [(sandbox::CONTROL, "appimage-probe"), (sandbox::CAPTURE_KEPT, "appimage-probe"), (sandbox::BOXED, crate::own_hands::FLOW),
                             ("org.flatpak", crate::own_hands::FLOW)] {
            kept_context(&mut rig, who, engine, id);
            assert!(said().contains("is a plain box"), "{engine} {id}: taken away and not said");
        }
    });
}

#[test]
fn a_program_without_the_keyboard_is_given_no_token_to_come_forward_with() {
    alone("rig::tests::whose_word::a_program_without_the_keyboard_is_given_no_token_to_come_forward_with", |dir| {
        let mut rig = Rig::new(dir);
        let (back, front) = (rig.join(ClientState::default()), rig.join(ClientState::default()));
        let behind = rig.window(back, false);
        let in_use = rig.window(front, false);
        rig.onto_the_window_in_front();
        rig.numbered(front);
        rig.click_by_hand();
        let press = *rig.numbered(front).last().expect("the click reached the window in front");
        let top = |rig: &mut Rig| rig.state.space.elements().last().cloned().expect("a window");
        let of = |rig: &mut Rig, who, surface| rig.state.window_for_surface(&rig.server_side(who, surface)).expect("the window");
        let token = rig.ask_token(back, press);
        rig.come_forward(back, &behind, &token);
        let (now, want) = (top(&mut rig), of(&mut rig, front, &in_use));
        assert!(now == want, "a program behind came forward on another's press");
        let token = rig.ask_token(front, press);
        rig.come_forward(back, &behind, &token);
        let (now, want) = (top(&mut rig), of(&mut rig, back, &behind));
        assert!(now == want, "the program in use could not bring another forward");
        let panel = rig.join(ClientState::default());
        rig.panel_sized(panel, "a-bar", On::Top, 200, 100, KeyboardInteractivity::None);
        rig.move_by_hand(0.5, 0.5);
        rig.numbered(panel);
        rig.click_by_hand();
        let press = *rig.numbered(panel).last().expect("the click reached the panel");
        let token = rig.ask_token(panel, press);
        rig.come_forward(front, &in_use, &token);
        let (now, want) = (top(&mut rig), of(&mut rig, front, &in_use));
        assert!(now == want, "a panel the person pressed could not bring a window forward");
        let stranger = rig.join(ClientState::default());
        let strip = rig.panel_sized(stranger, "a-strip", On::Overlay, 200, 100, KeyboardInteractivity::None);
        rig.move_by_hand(0.45, 0.45);
        rig.move_by_hand(0.5, 0.5);
        let under = rig.server_side(stranger, &strip);
        assert!(rig.state.pointer.current_focus() == Some(crate::focus::PointerFocusTarget::WlSurface(under)), "the strip is not under the pointer");
        let newest: u32 = rig.state.seat.get_keyboard().and_then(|k| k.last_enter()).expect("the keyboard went somewhere").into();
        let token = rig.ask_token(stranger, newest);
        rig.come_forward(back, &behind, &token);
        let (now, want) = (top(&mut rig), of(&mut rig, front, &in_use));
        assert!(now == want, "a panel the person never pressed brought a window forward");
    });
}

#[test]
fn only_the_program_pressed_begins_a_drag() {
    alone("rig::tests::whose_word::only_the_program_pressed_begins_a_drag", |dir| {
        let mut rig = Rig::new(dir);
        let (back, front) = (rig.join(ClientState::default()), rig.join(ClientState::default()));
        let behind = rig.window(back, false);
        let in_use = rig.window(front, false);
        rig.onto_the_window_in_front();
        rig.numbered(front);
        rig.button_by_hand_only(BTN_LEFT, true);
        let press = rig.programs[front].program.numbered.clone();
        rig.programs[back].program.numbered = press;
        rig.drag_from(back, &behind, "text/plain", b"Letter to John Smith");
        assert!(!rig.dragging(), "a program that was not pressed began a drag");
        rig.drag_from(front, &in_use, "text/plain", b"Letter to John Smith");
        assert!(rig.dragging(), "the program pressed could not begin a drag");
    });
}

#[test]
fn a_key_that_only_adjusts_something_is_no_start_of_the_persons() {
    alone("rig::tests::whose_word::a_key_that_only_adjusts_something_is_no_start_of_the_persons", |dir| {
        let mut rig = Rig::new(dir);
        let mut shipped = crate::config::Config::default();
        shipped.read_rc(include_str!("../../../../config/desktop/shortcuts.xml"));
        rig.state.config.keybinds = shipped.keybinds;
        for code in [115, 114, 113, 248, 224, 225] {
            rig.key_by_hand(code);
            assert!(rig.state.person_started.is_none(), "key {code} counted as starting a program");
        }
        rig.bind_the_screen_reader();
        rig.key_by_hand(KEY_F7);
        assert!(rig.state.person_started.is_some(), "a key that starts a program no longer counts");
    });
}

#[test]
fn no_window_comes_forward_while_a_questions_window_has_the_keyboard() {
    alone("rig::tests::whose_word::no_window_comes_forward_while_a_questions_window_has_the_keyboard", |dir| {
        let mut rig = Rig::new(dir);
        let (other, front) = (rig.join(ClientState::default()), rig.join(ClientState::default()));
        let behind = rig.window(other, false);
        rig.window(front, false);
        rig.onto_the_window_in_front();
        rig.numbered(front);
        rig.click_by_hand();
        let press = *rig.numbered(front).last().expect("the click reached the window in front");
        let token = rig.ask_token(front, press);
        let keyring = rig.join(ClientState::default());
        rig.window_called(keyring, crate::person_only::KEYRING);
        assert!(rig.has_keyboard(keyring), "the keyring's box did not have the keyboard");
        rig.come_forward(other, &behind, &token);
        assert!(rig.has_keyboard(keyring), "a window came forward with a token while the keyring's box had the keyboard");
        rig.window(other, false);
        assert!(rig.has_keyboard(keyring), "a new window took the keyboard from the keyring's box");
    });
}

#[test]
fn a_plugin_takes_the_mouse_and_keyboard_only_when_the_person_just_asked() {
    alone("rig::tests::whose_word::a_plugin_takes_the_mouse_and_keyboard_only_when_the_person_just_asked", |dir| {
        let mut rig = Rig::new(dir);
        let plugin = rig.boxed_as(Some(crate::sandbox::CAPTURE), Some("org.example.Flow"));
        rig.move_by_hand(0.5, 0.5);
        assert!(!rig.try_lend(plugin), "a plugin took the mouse and keyboard unasked");
        rig.state.capture.grant("org.example.Flow", crate::instant::now());
        crate::instant::pass(std::time::Duration::from_secs(1));
        assert!(rig.try_lend(plugin), "a plugin the person just asked could not take the mouse and keyboard");
        rig.give_back(plugin);
        crate::instant::pass(std::time::Duration::from_secs(1));
        assert!(!rig.try_lend(plugin), "one ask let a plugin take twice");
        let own = rig.join(ClientState::default());
        assert!(rig.try_lend(own), "a program outside every box could not take the mouse and keyboard");
    });
}

#[test]
fn a_box_is_not_offered_the_idle_notifier() {
    alone("rig::tests::whose_word::a_box_is_not_offered_the_idle_notifier", |dir| {
        let mut rig = Rig::new(dir);
        let (outside, boxed) = (rig.join(ClientState::default()), rig.boxed());
        assert!(rig.offers(outside, "ext_idle_notifier_v1"));
        assert!(!rig.offers(boxed, "ext_idle_notifier_v1"), "a box was offered the idle notifier");
        assert!(rig.offers(boxed, "zwp_idle_inhibit_manager_v1"), "a box can no longer keep the screen awake");
    });
}
