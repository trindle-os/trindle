//! A window filling half its room, resized by an edge, is an ordinary window again from the first moment.

#[cfg(test)]
use crate::rig::*;
use crate::shell::{ssd, ResizeEdge, WindowElement};
use smithay::utils::{Logical, Rectangle};
use wayland_protocols::xdg::decoration::zv1::client::zxdg_toplevel_decoration_v1::Mode;

const SCREEN_WIDE: i32 = 1280;
const HALF: i32 = SCREEN_WIDE / 2;
const PAST: i32 = 3;
const BY: i32 = 100;

fn point_at(rig: &mut Rig, x: i32) {
    rig.move_by_hand(f64::from(x) / f64::from(SCREEN_WIDE), 0.5);
}

fn frame(rig: &Rig, window: &WindowElement) -> Rectangle<i32, Logical> {
    rig.state.frame_of(window).expect("the window has a place")
}

fn dragged(rig: &mut Rig, window: &WindowElement, left: bool, what: &str, mut answer: impl FnMut(&mut Rig)) {
    rig.state.snap(window, left);
    rig.pump();
    answer(rig);
    assert_eq!((frame(rig, window).size.w, window.border()), (HALF, 0), "{what}: not half the screen to start with");
    let (grip, way) = if left { (HALF + PAST, -1) } else { (HALF - PAST, 1) };
    let outer = |r: &Rig| {
        let f = frame(r, window);
        if left { f.loc.x } else { f.loc.x + f.size.w }
    };
    let stays = outer(rig);
    point_at(rig, grip);
    rig.button_by_hand_only(BTN_LEFT, true);
    for step in 1..=4 {
        point_at(rig, grip + way * BY * step / 4);
        assert_eq!(outer(rig), stays, "{what}: the far edge moved as it was dragged");
        answer(rig);
        assert_eq!(outer(rig), stays, "{what}: the far edge moved as the program drew");
    }
    rig.button_by_hand_only(BTN_LEFT, false);
    answer(rig);
    assert!(!window.half_to_come() && !window.fills_its_room(), "{what}: still marked as filling half the screen");
    assert_eq!(window.border(), ssd::border(false), "{what}: no line came back round it");
    assert_eq!((frame(rig, window).size.w, outer(rig)), (HALF - BY, stays), "{what}: not the size it was dragged to");
    rig.state.toggle_maximize(window);
    rig.pump();
    assert!(window.is_maximized(), "{what}: its maximise button put it back as it was before the half");
}

#[test]
fn a_wayland_half_screen_window_resized_by_its_edge_is_ordinary_again() {
    alone("rig::tests::half_resized::a_wayland_half_screen_window_resized_by_its_edge_is_ordinary_again", |dir| {
        for left in [true, false] {
            let mut rig = Rig::new(dir);
            let who = rig.join(ClientState::default());
            let (surface, _top, window) = super::moving::opened(&mut rig, who, None, Mode::ServerSide);
            let toplevel = window.0.toplevel().expect("a toplevel").clone();
            dragged(&mut rig, &window, left, &format!("Wayland, left {left}"), |r| {
                let told = toplevel.with_pending_state(|s| s.size).expect("a size told");
                r.show(who, &surface, told.w, told.h);
            });
        }
    });
}

#[test]
fn an_older_half_screen_window_resized_by_its_edge_is_ordinary_again() {
    alone("rig::tests::half_resized::an_older_half_screen_window_resized_by_its_edge_is_ordinary_again", |dir| {
        let mut rig = Rig::new(dir);
        let display = super::older_move::started(&mut rig);
        for left in [true, false] {
            let (_conn, _root, id) = super::older_move::open(display);
            let window = super::older_move::shown(&mut rig, display, id);
            dragged(&mut rig, &window, left, &format!("X11, left {left}"), |r| r.pump());
        }
    });
}

#[test]
fn a_half_screen_windows_edge_is_past_what_its_program_left_undrawn() {
    alone("rig::tests::half_resized::a_half_screen_windows_edge_is_past_what_its_program_left_undrawn", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let (surface, _top, window) = super::moving::opened(&mut rig, who, None, Mode::ServerSide);
        rig.state.snap(&window, true);
        rig.pump();
        let told = window.0.toplevel().expect("a toplevel").with_pending_state(|s| s.size).expect("a size told");
        rig.show(who, &surface, told.w - 12, told.h);
        let edge = |x: i32| rig.state.edge_under((f64::from(x), 400.0).into()).map(|(_, e)| e);
        assert_eq!(edge(HALF + PAST), Some(ResizeEdge::RIGHT), "the edge cannot be taken hold of where it is seen");
        assert_eq!(edge(HALF - PAST), None, "what its program left undrawn is taken for the edge");
    });
}
