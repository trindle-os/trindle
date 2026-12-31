//! Desktops.

#[cfg(test)]
use crate::rig::*;

const SUPER: u32 = 125;
const CTRL: u32 = 29;
const SHIFT: u32 = 42;
const ALT: u32 = 56;
const LEFT: u32 = 105;
const RIGHT: u32 = 106;

fn with_shipped_shortcuts(rig: &mut Rig) {
    let mut shipped = crate::config::Config::default();
    shipped.read_rc(include_str!("../../../../config/desktop/shortcuts.xml"));
    rig.state.config.keybinds = shipped.keybinds;
}

fn desktop_key(rig: &mut Rig, along: bool, arrow: u32) {
    let held: Vec<u32> = if along { vec![SUPER, CTRL, SHIFT] } else { vec![SUPER, CTRL] };
    for &k in &held {
        rig.key_by_hand_only(k, true);
    }
    rig.key_by_hand(arrow);
    for &k in held.iter().rev() {
        rig.key_by_hand_only(k, false);
    }
}

fn shown(rig: &Rig, surface: &ServerSurface) -> bool {
    rig.state.window_for_surface(surface).is_some()
}

#[test]
fn the_keys_step_through_the_desktops_and_stop_at_both_ends() {
    alone("rig::tests::desktops::the_keys_step_through_the_desktops_and_stop_at_both_ends", |dir| {
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        rig.state.set_workspace_count(3);
        let who = rig.join(ClientState::default());
        let (a, _ta) = rig.window_and_top(who, (300, 200));
        let a = rig.server_side(who, &a);
        for (arrow, want) in [(RIGHT, 1), (RIGHT, 2), (RIGHT, 2), (LEFT, 1), (LEFT, 0), (LEFT, 0)] {
            desktop_key(&mut rig, false, arrow);
            assert_eq!(rig.state.active_workspace, want);
            assert_eq!(shown(&rig, &a), want == 0, "the window shows only on its own desktop");
        }
    });
}

#[test]
fn shift_takes_the_window_in_front_along() {
    alone("rig::tests::desktops::shift_takes_the_window_in_front_along", |dir| {
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        rig.state.set_workspace_count(2);
        let who = rig.join(ClientState::default());
        let (a, _ta) = rig.window_and_top(who, (300, 200));
        let (b, _tb) = rig.window_and_top(who, (300, 200));
        let (a, b) = (rig.server_side(who, &a), rig.server_side(who, &b));
        desktop_key(&mut rig, true, RIGHT);
        assert_eq!(rig.state.active_workspace, 1);
        assert!(shown(&rig, &b) && !shown(&rig, &a), "the window in front came along, the other stayed");
        let front = rig.state.seat.get_keyboard().unwrap().current_focus();
        let b_window = rig.state.window_for_surface(&b).unwrap();
        assert_eq!(front, Some(crate::focus::KeyboardFocusTarget::Window(b_window.0.clone())), "it keeps the keyboard");
        rig.pump();
        rig.state.refresh_panel();
        assert!(rig.state.panel_told.iter().any(|w| w.surface == b && w.desktop == 1), "the list says where it went");
        desktop_key(&mut rig, true, RIGHT);
        assert_eq!(rig.state.active_workspace, 1);
        assert!(shown(&rig, &b));
    });
}

#[test]
fn the_window_taken_along_stays_put_while_the_desktops_slide_round_it() {
    alone("rig::tests::desktops::the_window_taken_along_stays_put_while_the_desktops_slide_round_it", |dir| {
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        rig.state.set_workspace_count(2);
        let who = rig.join(ClientState::default());
        let (a, _ta) = rig.window_and_top(who, (300, 200));
        let (b, _tb) = rig.window_and_top(who, (300, 200));
        let (a, b) = (rig.server_side(who, &a), rig.server_side(who, &b));
        let a_window = rig.state.window_for_surface(&a).unwrap();
        assert!(crate::animate::pace().moves(), "motion is on, so the desktops slide");
        desktop_key(&mut rig, true, RIGHT);
        let b_window = rig.state.window_for_surface(&b).unwrap();
        assert!(!crate::animate::is_moving(&b_window), "the window taken along neither slid out nor slid back in");
        assert!(crate::animate::is_moving(&a_window), "the one left behind slid away");
    });
}

#[test]
fn a_window_moved_away_leaves_the_screen_and_one_moved_here_comes_back() {
    alone("rig::tests::desktops::a_window_moved_away_leaves_the_screen_and_one_moved_here_comes_back", |dir| {
        let mut rig = Rig::new(dir);
        rig.state.set_workspace_count(3);
        let who = rig.join(ClientState::default());
        let (a, _ta) = rig.window_and_top(who, (300, 200));
        let (b, _tb) = rig.window_and_top(who, (300, 200));
        let (a, b) = (rig.server_side(who, &a), rig.server_side(who, &b));

        rig.state.move_to_desktop(&a, 2);
        assert!(!shown(&rig, &a) && shown(&rig, &b), "moved away, it left the screen; the desktop showing stayed");
        assert_eq!(rig.state.active_workspace, 0);
        rig.state.move_to_desktop(&a, 9);
        rig.state.go_to_workspace(2);
        assert!(shown(&rig, &a), "a desktop past the row moved nothing");
        rig.state.go_to_workspace(0);
        rig.state.move_to_desktop(&a, 0);
        assert!(shown(&rig, &a), "moved to the desktop showing, it came back");

        rig.state.set_window_minimized(&b, true);
        rig.state.move_to_desktop(&b, 1);
        assert!(rig.state.minimized.iter().any(|(w, _)| w.wl_surface().as_deref() == Some(&b)), "a minimised window stays minimised");
        rig.state.go_to_workspace(1);
        assert!(!shown(&rig, &b), "and does not show on its new desktop");
        rig.state.set_window_minimized(&b, false);
        assert!(shown(&rig, &b), "restored there, it shows");
    });
}

fn held_scroll(rig: &mut Rig, held: &[u32], down: bool) {
    for &k in held {
        rig.key_by_hand_only(k, true);
    }
    rig.scroll_by_hand_toward(down);
    for &k in held.iter().rev() {
        rig.key_by_hand_only(k, false);
    }
}

#[test]
fn super_and_the_wheel_step_through_the_desktops_and_shift_takes_the_window_along() {
    alone("rig::tests::desktops::super_and_the_wheel_step_through_the_desktops_and_shift_takes_the_window_along", |dir| {
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        rig.state.set_workspace_count(3);
        let who = rig.join(ClientState::default());
        let (a, _ta) = rig.window_and_top(who, (300, 200));
        let (b, _tb) = rig.window_and_top(who, (300, 200));
        let (a, b) = (rig.server_side(who, &a), rig.server_side(who, &b));
        let ran = rig.ran();
        for (down, want) in [(true, 1), (true, 2), (true, 2), (false, 1), (false, 0), (false, 0)] {
            held_scroll(&mut rig, &[SUPER], down);
            assert_eq!(rig.state.active_workspace, want);
        }
        assert_eq!(rig.ran(), ran, "letting Super go after a scroll ran the ring's command");
        for held in [[SUPER, CTRL], [SUPER, ALT]] {
            held_scroll(&mut rig, &held, true);
            assert_eq!(rig.state.active_workspace, 0, "{held:?}: the scroll stayed the program's");
        }
        rig.scroll_by_hand();
        assert_eq!(rig.state.active_workspace, 0, "the wheel alone stays the program's");
        held_scroll(&mut rig, &[SUPER, SHIFT], true);
        assert_eq!(rig.state.active_workspace, 1);
        assert!(shown(&rig, &b) && !shown(&rig, &a), "the window in front came along, the other stayed");
        rig.key_by_hand(SUPER);
        assert_eq!(rig.ran(), ran + 1, "Super alone did not run the ring's command, so the line above proves nothing");
    });
}

#[test]
fn super_and_a_sideways_scroll_or_the_end_of_a_stroke_stay_the_programs() {
    alone("rig::tests::desktops::super_and_a_sideways_scroll_or_the_end_of_a_stroke_stay_the_programs", |dir| {
        use wayland_client::protocol::wl_pointer::Axis;
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        rig.state.set_workspace_count(3);
        let who = rig.join(ClientState::default());
        let (a, _ta) = rig.window_and_top(who, (300, 200));
        let a = rig.server_side(who, &a);
        let window = rig.state.window_for_surface(&a).expect("the window");
        rig.state.space.map_element(window.clone(), (200, 150), true);
        rig.pump();
        rig.move_by_hand(300.0 / 1280.0, 250.0 / 800.0);
        rig.key_by_hand_only(SUPER, true);
        rig.touchpad_scroll_by_hand(30.0, false);
        assert_eq!(rig.scrolled(who).0, [Axis::HorizontalScroll], "a sideways scroll with Super held was kept from the program");
        rig.touchpad_scroll_by_hand(0.0, true);
        assert_eq!(rig.scrolled(who).1, 1, "the end of a stroke with Super held was kept from the program");
        assert_eq!(rig.state.active_workspace, 0, "a sideways scroll stepped the desktop");
        rig.scroll_by_hand_toward(true);
        assert_eq!(rig.state.active_workspace, 1, "an up or down scroll with Super held no longer steps");
        rig.key_by_hand_only(SUPER, false);
    });
}

#[test]
fn super_and_the_wheel_do_nothing_with_one_desktop_or_while_locked() {
    alone("rig::tests::desktops::super_and_the_wheel_do_nothing_with_one_desktop_or_while_locked", |dir| {
        use wayland_client::protocol::wl_pointer::Axis;
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        let who = rig.join(ClientState::default());
        let (a, _ta) = rig.window_and_top(who, (300, 200));
        let a = rig.server_side(who, &a);
        let window = rig.state.window_for_surface(&a).expect("the window");
        rig.state.space.map_element(window, (200, 150), true);
        rig.pump();
        rig.move_by_hand(300.0 / 1280.0, 250.0 / 800.0);
        rig.state.set_workspace_count(1);
        held_scroll(&mut rig, &[SUPER], true);
        assert_eq!(rig.scrolled(who).0, [Axis::VerticalScroll], "with one desktop the wheel was kept from the program");
        rig.state.set_workspace_count(3);
        rig.state.lock_for_rig();
        held_scroll(&mut rig, &[SUPER], true);
        assert_eq!(rig.state.active_workspace, 0, "the wheel stepped the desktop at the lock screen");
        assert_eq!(rig.scrolled(who).0.len(), 1, "the wheel reached a program under the lock");
        rig.state.unlock_for_rig();
        held_scroll(&mut rig, &[SUPER], true);
        assert_eq!(rig.state.active_workspace, 1, "the control: with three desktops and no lock the wheel did not step");
    });
}

#[test]
fn a_minimised_window_raised_comes_back_in_front_on_its_own_desktop() {
    alone("rig::tests::desktops::a_minimised_window_raised_comes_back_in_front_on_its_own_desktop", |dir| {
        let mut rig = Rig::new(dir);
        rig.state.set_workspace_count(2);
        let who = rig.join(ClientState::default());
        let (a, _ta) = rig.window_and_top(who, (300, 200));
        let (b, _tb) = rig.window_and_top(who, (300, 200));
        let (a, b) = (rig.server_side(who, &a), rig.server_side(who, &b));
        let in_front = |rig: &mut Rig, s: &ServerSurface| {
            rig.state.refresh_panel();
            rig.state.panel_told.iter().any(|w| w.surface == *s && w.active && !w.minimized)
        };

        rig.state.set_window_minimized(&a, true);
        assert!(!shown(&rig, &a) && in_front(&mut rig, &b), "the other window is in front while one is minimised");
        rig.state.bring_forward(&a, false);
        assert!(shown(&rig, &a) && in_front(&mut rig, &a), "the minimised one came back in front");
        assert!(shown(&rig, &b) && !in_front(&mut rig, &b), "the other stays open behind it");

        rig.state.move_to_desktop(&b, 1);
        rig.state.set_window_minimized(&b, true);
        rig.state.bring_forward(&b, false);
        assert_eq!(rig.state.active_workspace, 1, "raised, the desktop it is on shows");
        assert!(in_front(&mut rig, &b), "a lone minimised window on its desktop came back in front");
    });
}

#[test]
fn super_and_a_sideways_scroll_open_no_ring() {
    alone("rig::tests::desktops::super_and_a_sideways_scroll_open_no_ring", |dir| {
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        rig.state.set_workspace_count(3);
        rig.key_by_hand(SUPER);
        assert_eq!(rig.ran(), 1, "the control: Super alone did not open the ring");
        rig.key_by_hand_only(SUPER, true);
        rig.touchpad_scroll_by_hand(30.0, false);
        rig.key_by_hand_only(SUPER, false);
        assert_eq!(rig.ran(), 1, "Super held for a sideways scroll opened the ring as it came up");
    });
}
