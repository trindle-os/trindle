//! Where the pointer is as a session begins.

#[cfg(test)]
use crate::main_screen::Choice;
#[cfg(test)]
use crate::rig::*;
#[cfg(test)]
use crate::screen_edge::{near_corner, CORNER_GUARD};
#[cfg(test)]
use smithay::utils::Point;

#[test]
fn the_pointer_leaves_the_corner_once_as_the_first_screen_is_told() {
    alone("rig::tests::pointer_start::the_pointer_leaves_the_corner_once_as_the_first_screen_is_told", |dir| {
        let mut rig = Rig::new(dir);
        let before = rig.state.pointer.current_location();
        assert!(before == Point::from((0.0, 0.0)) && near_corner(&rig.state.screens(), before, CORNER_GUARD), "{before:?}");
        rig.state.refresh_screens();
        let at = rig.state.pointer.current_location();
        assert_eq!(at, Point::from((640.0, 400.0)));
        assert!(!near_corner(&rig.state.screens(), at, CORNER_GUARD));
        rig.state.pointer.set_location(Point::from((10.0, 20.0)));
        rig.second_screen("DP-1");
        assert_eq!(rig.state.pointer.current_location(), Point::from((10.0, 20.0)));
    });
}

#[test]
fn the_pointer_starts_on_the_screen_chosen_as_main() {
    alone("rig::tests::pointer_start::the_pointer_starts_on_the_screen_chosen_as_main", |dir| {
        let mut rig = Rig::new(dir);
        rig.state.config.main_screen = Choice::Screen(crate::main_screen::identity("test", "Dell", "S1"));
        rig.screen_made("HDMI-A-1", "Dell", "S1", 1280);
        assert_eq!(rig.state.pointer.current_location(), Point::from((1920.0, 400.0)));
    });
}
