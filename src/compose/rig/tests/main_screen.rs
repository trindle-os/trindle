//! New windows open on the main screen chosen in Settings, kept by the screen's own identity.

#[cfg(test)]
use crate::rig::*;
#[cfg(test)]
use crate::main_screen::Choice;
#[cfg(test)]
use smithay::{output::Output, utils::Point};
use std::time::Duration;

#[cfg(test)]
fn screen_of(rig: &Rig, who: usize, surface: &wayland_client::protocol::wl_surface::WlSurface) -> String {
    let window = rig.state.window_for_surface(&rig.server_side(who, surface)).expect("the window");
    let at = rig.state.space.element_location(&window).expect("placed");
    let o = rig.state.space.output_under(Point::from((f64::from(at.x), f64::from(at.y)))).next().expect("on a screen");
    o.name()
}

#[cfg(test)]
fn with_dell_main(rig: &mut Rig) -> Output {
    let dell = rig.screen_made("HDMI-A-1", "Dell", "S1", 1280);
    rig.state.config.main_screen = Choice::Screen(crate::main_screen::identity("test", "Dell", "S1"));
    rig.state.tell_main_screen();
    dell
}

#[test]
fn a_new_window_opens_on_the_main_screen_wherever_the_pointer_is() {
    alone("rig::tests::main_screen::a_new_window_opens_on_the_main_screen_wherever_the_pointer_is", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        rig.second_screen("DP-1");
        rig.state.pointer.set_location(Point::from((1900.0, 300.0)));
        let (first, _) = rig.window_and_top(who, (400, 300));
        assert_eq!(screen_of(&rig, who, &first), "DP-1", "the shipped choice is where the pointer is");
        with_dell_main(&mut rig);
        rig.state.pointer.set_location(Point::from((100.0, 100.0)));
        let (page, _) = rig.window_and_top(who, (400, 300));
        assert_eq!(screen_of(&rig, who, &page), "HDMI-A-1");
        assert_eq!(crate::main_screen::now().as_deref(), Some("HDMI-A-1"), "the ring is told");
    });
}

#[test]
fn the_pointer_choice_opens_a_window_where_the_pointer_is() {
    alone("rig::tests::main_screen::the_pointer_choice_opens_a_window_where_the_pointer_is", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        rig.second_screen("DP-1");
        assert_eq!(rig.state.config.main_screen, Choice::Pointer, "the shipped choice");
        assert_eq!(crate::main_screen::now(), Some(rig.output.name()), "the ring is told the screen under the pointer");
        rig.state.pointer.set_location(Point::from((1900.0, 300.0)));
        let (right, _) = rig.window_and_top(who, (400, 300));
        rig.state.tell_main_screen();
        assert_eq!(crate::main_screen::now().as_deref(), Some("DP-1"), "the screen under the pointer at the time");
        rig.state.pointer.set_location(Point::from((100.0, 300.0)));
        let (left, _) = rig.window_and_top(who, (400, 300));
        assert_eq!((screen_of(&rig, who, &right), screen_of(&rig, who, &left)), ("DP-1".into(), rig.output.name()));
    });
}

#[test]
fn a_main_screen_unplugged_leaves_apps_on_what_is_left_and_is_main_again_when_back() {
    alone("rig::tests::main_screen::a_main_screen_unplugged_leaves_apps_on_what_is_left_and_is_main_again_when_back", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let dell = with_dell_main(&mut rig);
        rig.state.space.unmap_output(&dell);
        rig.state.refresh_screens();
        let (away, _) = rig.window_and_top(who, (400, 300));
        assert_eq!(screen_of(&rig, who, &away), rig.output.name());
        assert_eq!(crate::main_screen::now().as_deref(), Some(rig.output.name().as_str()));
        rig.screen_made("DP-3", "Dell", "S1", 1280);
        let (back, _) = rig.window_and_top(who, (400, 300));
        assert_eq!(screen_of(&rig, who, &back), "DP-3");
        assert_eq!(crate::main_screen::now().as_deref(), Some("DP-3"));
        rig.screen_made("DP-4", "Dell", "S2", 2560);
        let (still, _) = rig.window_and_top(who, (400, 300));
        assert_eq!(screen_of(&rig, who, &still), "DP-3");
    });
}

#[test]
fn a_window_asking_to_fill_a_screen_of_its_choice_keeps_that_screen() {
    alone("rig::tests::main_screen::a_window_asking_to_fill_a_screen_of_its_choice_keeps_that_screen", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let dell = with_dell_main(&mut rig);
        let (surface, top) = rig.window_and_top(who, (400, 300));
        assert_eq!(screen_of(&rig, who, &surface), "HDMI-A-1");
        let first = rig.program(who).0.outputs[0].clone();
        top.set_fullscreen(Some(&first));
        rig.pump();
        rig.show(who, &surface, 1280, 800);
        let fills = |o: &Output| o.user_data().get::<crate::shell::FullscreenSurface>().and_then(|f| f.get()).is_some();
        assert!(fills(&rig.output) && !fills(&dell), "it did not fill the screen it asked for");
    });
}

#[test]
fn an_older_programs_window_opens_on_the_main_screen() {
    alone("rig::tests::main_screen::an_older_programs_window_opens_on_the_main_screen", |dir| {
        use x11rb::connection::Connection as _;
        use x11rb::protocol::xproto::{ConnectionExt as _, CreateWindowAux, WindowClass};
        let mut rig = Rig::new(dir);
        with_dell_main(&mut rig);
        let display = crate::games::older::start(&mut rig, dir);
        let (conn, screen) = x11rb::connect(Some(&format!(":{display}"))).unwrap();
        let root = conn.setup().roots[screen].root;
        let window = conn.generate_id().unwrap();
        conn.create_window(x11rb::COPY_DEPTH_FROM_PARENT, window, root, 0, 0, 300, 200, 0, WindowClass::INPUT_OUTPUT, 0,
                           &CreateWindowAux::new().background_pixel(0x0000_00ff)).unwrap();
        conn.map_window(window).unwrap();
        conn.flush().unwrap();
        let old = |r: &Rig| r.state.space.elements().find(|w| w.0.x11_surface().is_some()).cloned();
        assert!(crate::games::until_drawn(&mut rig, Duration::from_secs(10), |r| old(r).is_some()), "the older program's window never showed");
        let at = rig.state.space.element_location(&old(&rig).unwrap()).expect("placed");
        assert!(at.x >= 1280, "an older program's window opened at {at:?}, off the main screen");
    });
}
