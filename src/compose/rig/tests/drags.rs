//! A drag between two programs.

#[cfg(test)]
use crate::rig::*;

#[cfg(test)]
const KIND: &str = "text/plain;charset=utf-8";
#[cfg(test)]
const WORDS: &[u8] = b"Letter to John Smith";

#[cfg(test)]
fn drag_begun(rig: &mut Rig) -> (usize, usize, wayland_client::protocol::wl_surface::WlSurface) {
    let (from, to) = (rig.join(ClientState::default()), rig.join(ClientState::default()));
    let (dragged, taken) = (rig.window(from, false), rig.window(to, false));
    rig.take_drops(to, KIND);
    for (who, surface, at) in [(from, &dragged, (0, 0)), (to, &taken, (700, 400))] {
        let window = rig.state.window_for_surface(&rig.server_side(who, surface)).expect("the window");
        rig.state.space.map_element(window, at, false);
    }
    rig.pump();
    rig.move_by_hand(100.0 / 1280.0, 100.0 / 800.0);
    rig.button_by_hand_only(BTN_LEFT, true);
    rig.drag_from(from, &dragged, KIND, WORDS);
    (from, to, dragged)
}

#[cfg(test)]
fn carried_over(rig: &mut Rig, to: usize) {
    rig.move_by_hand(850.0 / 1280.0, 500.0 / 800.0);
    assert!(rig.until(std::time::Duration::from_secs(2), |r| r.programs[to].program.offer.is_some()), "the drag never reached the program");
}

#[test]
fn a_drag_taken_back_is_never_a_drop() {
    alone("rig::tests::drags::a_drag_taken_back_is_never_a_drop", |dir| {
        let mut rig = Rig::new(dir);
        let (from, to, dragged) = drag_begun(&mut rig);
        carried_over(&mut rig, to);
        rig.button_by_hand_only(BTN_LEFT, false);
        let mut got = Vec::new();
        assert!(rig.until(std::time::Duration::from_secs(5), |r| r.read_drop(to, &mut got)), "a drag let go was not dropped");
        assert_eq!(got, WORDS);
        rig.move_by_hand(100.0 / 1280.0, 100.0 / 800.0);
        rig.button_by_hand_only(BTN_LEFT, true);
        rig.drag_from(from, &dragged, KIND, WORDS);
        carried_over(&mut rig, to);
        rig.take_back(from);
        rig.button_by_hand_only(BTN_LEFT, false);
        rig.pump();
        assert!(!rig.dragging(), "a drag taken back was still under way");
        let mut got = Vec::new();
        assert!(!rig.until(std::time::Duration::from_millis(500), |r| r.read_drop(to, &mut got)), "a drag taken back was dropped");
    });
}
