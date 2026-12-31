//! A finger, held, lifted or lost, never changes where or whether a mouse press acts, and one whose lift never came is dropped.

use smithay::backend::input::TouchSlot;
use smithay::utils::{Logical, Point};
use wayland_client::protocol::wl_surface::WlSurface;

use super::moving::{dragged, older_asks_to_move};
use super::older_move::{box_display, open, shown, started};
use crate::rig::*;
use crate::shell::WindowElement;

fn slot() -> TouchSlot {
    TouchSlot::from(Some(0))
}

fn finger_on(rig: &mut Rig, x: f64, y: f64) {
    let time = rig.next_time();
    rig.state.finger_down(slot(), "screen".into(), (x, y).into(), time);
    frame(rig);
}

fn finger_off(rig: &mut Rig) {
    let time = rig.next_time();
    rig.state.finger_up(slot(), time);
    frame(rig);
}

fn frame(rig: &mut Rig) {
    let touch = rig.state.seat.get_touch().expect("a touch screen");
    touch.frame(&mut rig.state);
    rig.pump();
}

fn held(rig: &Rig) -> bool {
    rig.state.seat.get_touch().expect("a touch screen").is_grabbed()
}

fn point_at(rig: &mut Rig, x: f64, y: f64) {
    rig.move_by_hand(x / 1280.0, y / 800.0);
}

fn standing(rig: &mut Rig, id: &str, at: (i32, i32)) -> (usize, WlSurface, WindowElement) {
    let who = rig.join(ClientState::default());
    let surface = rig.window_called(who, id);
    let window = rig.state.find_window(&rig.server_side(who, &surface)).expect("the window");
    rig.state.space.map_element(window.clone(), at, true);
    rig.pump();
    (who, surface, window)
}

fn two_apart(rig: &mut Rig) -> ((usize, WindowElement), (usize, WindowElement)) {
    rig.state.seat.add_touch();
    let (a, _, first) = standing(rig, "org.example.First", (100, 100));
    let (b, _, second) = standing(rig, "org.example.Second", (600, 100));
    ((a, first), (b, second))
}

fn in_front(rig: &Rig, window: &WindowElement) -> bool {
    rig.state.space.elements().last() == Some(window)
}

#[test]
fn a_mouse_press_takes_the_keyboard_and_raises_while_a_finger_is_held() {
    alone("rig::tests::touch::a_mouse_press_takes_the_keyboard_and_raises_while_a_finger_is_held", |dir| {
        let mut rig = Rig::new(dir);
        let ((a, _), (b, second)) = two_apart(&mut rig);
        finger_on(&mut rig, 250.0, 200.0);
        assert!(rig.has_keyboard(a), "the finger did not give its window the keyboard");
        point_at(&mut rig, 750.0, 200.0);
        rig.click_by_hand();
        assert!(rig.has_keyboard(b) && in_front(&rig, &second), "a held finger kept the press from its window");
        assert!(held(&rig) && rig.program(a).0.cancelled == 0, "a finger just put down was dropped");
    });
}

#[test]
fn a_mouse_press_drops_a_finger_long_unheard_of() {
    alone("rig::tests::touch::a_mouse_press_drops_a_finger_long_unheard_of", |dir| {
        let mut rig = Rig::new(dir);
        let ((a, _), _) = two_apart(&mut rig);
        finger_on(&mut rig, 250.0, 200.0);
        rig.time += 6000;
        point_at(&mut rig, 750.0, 200.0);
        rig.click_by_hand();
        assert!(!held(&rig), "the lost finger is still held");
        assert_eq!(rig.program(a).0.cancelled, 1, "its program was not told the touch was cancelled");
    });
}

#[test]
fn a_slot_put_down_again_cancels_the_finger_it_held() {
    alone("rig::tests::touch::a_slot_put_down_again_cancels_the_finger_it_held", |dir| {
        let mut rig = Rig::new(dir);
        let ((a, _), (b, _)) = two_apart(&mut rig);
        finger_on(&mut rig, 250.0, 200.0);
        finger_on(&mut rig, 750.0, 200.0);
        assert_eq!(rig.program(a).0.cancelled, 1, "the old touch was not cancelled");
        assert_eq!(rig.program(b).0.touched.len(), 1, "the new finger did not reach its own window");
        finger_off(&mut rig);
        assert!(!held(&rig), "a finger is still counted after the only one was lifted");
    });
}

#[test]
fn taking_the_touch_screen_away_cancels_its_fingers() {
    alone("rig::tests::touch::taking_the_touch_screen_away_cancels_its_fingers", |dir| {
        let mut rig = Rig::new(dir);
        let ((a, _), _) = two_apart(&mut rig);
        finger_on(&mut rig, 250.0, 200.0);
        rig.state.touchscreen_gone("another");
        assert!(held(&rig), "another screen's going dropped the finger");
        rig.state.touchscreen_gone("screen");
        rig.pump();
        assert!(!held(&rig), "the finger outlived its screen");
        assert_eq!(rig.program(a).0.cancelled, 1);
    });
}

#[test]
fn mouse_and_finger_pairs_on_the_desktop_are_counted_apart() {
    alone("rig::tests::touch::mouse_and_finger_pairs_on_the_desktop_are_counted_apart", |dir| {
        let mut rig = Rig::new(dir);
        rig.bind_the_ring();
        rig.state.config.desktop_double_click = Some("trindle-ring".into());
        rig.state.seat.add_touch();
        rig.kept_ring();
        point_at(&mut rig, 640.0, 400.0);
        rig.click_by_hand();
        finger_on(&mut rig, 640.0, 400.0);
        finger_off(&mut rig);
        assert_eq!(rig.ran(), 0, "one click and one tap made a pair");
        rig.time += 1000;
        rig.click_by_hand();
        finger_on(&mut rig, 200.0, 200.0);
        finger_off(&mut rig);
        rig.click_by_hand();
        assert_eq!(rig.ran(), 1, "a touch broke the mouse's pair");
        rig.time += 1000;
        finger_on(&mut rig, 200.0, 200.0);
        finger_off(&mut rig);
        rig.click_by_hand();
        finger_on(&mut rig, 200.0, 200.0);
        finger_off(&mut rig);
        assert_eq!(rig.ran(), 2, "a click broke the finger's pair");
    });
}

#[test]
fn after_a_finger_the_pointer_acts_where_the_pointer_is() {
    alone("rig::tests::touch::after_a_finger_the_pointer_acts_where_the_pointer_is", |dir| {
        let mut rig = Rig::new(dir);
        rig.state.seat.add_touch();
        let (a, _, _) = standing(&mut rig, "org.example.List", (100, 100));
        finger_on(&mut rig, 150.0, 130.0);
        finger_off(&mut rig);
        for row in [160.0, 190.0, 220.0, 250.0] {
            point_at(&mut rig, 300.0, row);
            rig.click_by_hand();
            let (x, y) = rig.program(a).0.pointed;
            assert!((x - 200.0).abs() < 1.0 && (y - (row - 100.0)).abs() < 1.0, "row {row}: told {x},{y}");
        }
        assert_eq!(rig.program(a).0.clicked.len(), 4);
    });
}

#[test]
fn touches_and_each_reason_a_finger_is_dropped_are_counted() {
    alone("rig::tests::touch::touches_and_each_reason_a_finger_is_dropped_are_counted", |dir| {
        let mut rig = Rig::new(dir);
        two_apart(&mut rig);
        finger_on(&mut rig, 250.0, 200.0);
        finger_off(&mut rig);
        finger_on(&mut rig, 250.0, 200.0);
        finger_on(&mut rig, 750.0, 200.0);
        rig.state.touchscreen_gone("screen");
        finger_on(&mut rig, 250.0, 200.0);
        rig.time += 6000;
        point_at(&mut rig, 750.0, 200.0);
        rig.click_by_hand();
        let line = rig.state.counts.line().expect("the counts changed");
        assert!(line.starts_with("input counts: touch_down=4 touch_lift=1 touch_cancel=0 stale_slot_again=1 stale_quiet=1 stale_screen_gone=1 press_"), "{line}");
    });
}

fn every_row_takes_a_tap(rig: &mut Rig, who: usize) {
    for (n, row) in [160.0, 190.0, 220.0, 250.0].into_iter().enumerate() {
        rig.tap_by_hand(300.0 / 1280.0, row / 800.0);
        let program = rig.program(who).0;
        let (x, y) = program.pointed;
        assert!((x - 200.0).abs() < 1.0 && (y - (row - 100.0)).abs() < 1.0, "row {row}: told {x},{y}");
        assert_eq!((program.clicked.len(), program.numbered.len()), (n + 1, 2 * (n + 1)), "row {row} did not fire first time");
    }
}

#[test]
fn every_row_takes_a_pointer_tap_after_a_finger_tap_on_one() {
    alone("rig::tests::touch::every_row_takes_a_pointer_tap_after_a_finger_tap_on_one", |dir| {
        let mut rig = Rig::new(dir);
        rig.state.seat.add_touch();
        let (a, _, _) = standing(&mut rig, "org.example.List", (100, 100));
        finger_on(&mut rig, 300.0, 130.0);
        finger_off(&mut rig);
        every_row_takes_a_tap(&mut rig, a);
    });
}

#[test]
fn every_row_takes_a_pointer_tap_with_no_finger_before_it() {
    alone("rig::tests::touch::every_row_takes_a_pointer_tap_with_no_finger_before_it", |dir| {
        let mut rig = Rig::new(dir);
        let (a, _, _) = standing(&mut rig, "org.example.List", (100, 100));
        every_row_takes_a_tap(&mut rig, a);
    });
}

#[test]
fn an_older_window_moves_with_the_mouse_while_a_finger_is_held_on_it() {
    alone("rig::tests::touch::an_older_window_moves_with_the_mouse_while_a_finger_is_held_on_it", |dir| {
        let mut rig = Rig::new(dir);
        started(&mut rig);
        let (_held, own) = box_display(&mut rig, dir);
        let (conn, root, id) = open(own);
        let window = shown(&mut rig, own, id);
        rig.state.seat.add_touch();
        rig.state.space.map_element(window.clone(), (200, 150), true);
        rig.pump();
        let from = rig.state.space.element_location(&window).expect("placed");
        let grip: Point<f64, Logical> = from.to_f64() + Point::from((100.0, 100.0));
        finger_on(&mut rig, grip.x, grip.y);
        let by = Point::from((150.0, 100.0));
        dragged(&mut rig, &window, grip, by, |rig| {
            older_asks_to_move(&conn, root, id, grip);
            assert!(rig.until(std::time::Duration::from_secs(5), |r| r.state.pointer.current_focus().is_none()), "the ask started no move with the mouse");
        });
        let to = from + by.to_i32_round();
        assert!(rig.until(std::time::Duration::from_secs(5), |r| r.state.space.element_location(&window) == Some(to)), "the window did not follow the mouse");
    });
}
