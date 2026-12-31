//! A window that opened as big as its screen's room, maximised and then put back by its own title bar (a double click or its own button), visibly goes back to a smaller size, gliding, through Wayland and through Xwayland (29 November 2026, a desktop app).

#[cfg(test)]
use crate::rig::*;
use smithay::desktop::layer_map_for_output;
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State;
use smithay::utils::{Logical, Rectangle};
use std::time::Duration;
use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{AtomEnum, ClientMessageEvent, ConnectionExt as _, CreateWindowAux, EventMask, PropMode, WindowClass};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

fn free_room(rig: &Rig) -> Rectangle<i32, Logical> {
    let geo = rig.state.space.output_geometry(&rig.output).expect("on the space");
    let zone = layer_map_for_output(&rig.output).non_exclusive_zone();
    Rectangle::new(geo.loc + zone.loc, zone.size)
}

fn went_back(rig: &Rig, frame: Rectangle<i32, Logical>, window: &crate::shell::WindowElement) {
    let room = free_room(rig);
    assert!(frame.size.w < room.size.w && frame.size.h < room.size.h, "put back, it still fills the room: {frame:?} in {room:?}");
    assert!(room.contains_rect(frame), "put back, it left the room: {frame:?} in {room:?}");
    if crate::animate::pace().moves() {
        assert!(crate::animate::is_reshaping(window), "it jumped back instead of gliding");
    }
}

#[test]
fn a_window_that_opened_as_big_as_the_room_goes_back_smaller_when_it_asks() {
    alone("rig::tests::going_back::a_window_that_opened_as_big_as_the_room_goes_back_smaller_when_it_asks", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        rig.keyboard_panel(who, 48);
        let room = free_room(&rig);
        let (page, top) = rig.window_and_top(who, (room.size.w + 200, room.size.h + 100));
        let window = rig.state.window_for_surface(&rig.server_side(who, &page)).expect("the window");
        let toplevel = window.0.toplevel().expect("a toplevel").clone();
        let told = toplevel.with_pending_state(|s| s.size).expect("told to fit");
        rig.show(who, &page, told.w, told.h);
        top.set_maximized();
        rig.pump();
        let told = toplevel.with_pending_state(|s| s.size).expect("the maximised size");
        rig.show(who, &page, told.w, told.h);
        assert_eq!(rig.state.space.element_geometry(&window), Some(room), "maximised, it does not fill the room exactly");
        crate::animate::seen(&window);
        top.unset_maximized();
        rig.pump();
        assert!(!toplevel.with_pending_state(|s| s.states.contains(State::Maximized)), "it was not told it no longer fills the room");
        let told = toplevel.with_pending_state(|s| s.size).expect("a size to go back to");
        let at = rig.state.space.element_location(&window).expect("placed");
        went_back(&rig, Rectangle::new(at, told), &window);
        rig.show(who, &page, told.w, told.h);
        top.set_maximized();
        rig.pump();
        let told = toplevel.with_pending_state(|s| s.size).expect("the maximised size");
        assert_eq!((told.w, told.h), (room.size.w, room.size.h), "its own button does not fill the room again");
    });
}

fn atom(conn: &RustConnection, name: &str) -> u32 {
    conn.intern_atom(false, name.as_bytes()).unwrap().reply().unwrap().atom
}

#[test]
fn an_older_window_that_drew_its_own_title_bar_goes_back_smaller_when_it_asks() {
    alone("rig::tests::going_back::an_older_window_that_drew_its_own_title_bar_goes_back_smaller_when_it_asks", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        rig.keyboard_panel(who, 48);
        let room = free_room(&rig);
        let display = crate::games::older::start(&mut rig, dir);
        let (conn, screen) = x11rb::connect(Some(&format!(":{display}"))).unwrap();
        let root = conn.setup().roots[screen].root;
        let window = conn.generate_id().unwrap();
        conn.create_window(
            x11rb::COPY_DEPTH_FROM_PARENT, window, root, 0, 0, 1280, 800, 0, WindowClass::INPUT_OUTPUT, 0,
            &CreateWindowAux::new().background_pixel(0x0000_ff00).event_mask(EventMask::STRUCTURE_NOTIFY),
        )
        .unwrap();
        let motif = atom(&conn, "_MOTIF_WM_HINTS");
        conn.change_property32(PropMode::REPLACE, window, motif, motif, &[2, 0, 0, 0, 0]).unwrap();
        let (state, horz, vert) = (atom(&conn, "_NET_WM_STATE"), atom(&conn, "_NET_WM_STATE_MAXIMIZED_HORZ"), atom(&conn, "_NET_WM_STATE_MAXIMIZED_VERT"));
        conn.change_property32(PropMode::REPLACE, window, state, AtomEnum::ATOM, &[horz, vert]).unwrap();
        conn.map_window(window).unwrap();
        conn.flush().unwrap();
        let older = |r: &Rig| r.state.space.elements().find(|w| w.0.x11_surface().is_some_and(|x| x.window_id() == window)).cloned();
        assert!(crate::games::until_drawn(&mut rig, Duration::from_secs(10), |r| older(r).is_some_and(|w| w.is_maximized())), "it never opened maximised");
        let elem = older(&rig).unwrap();
        let x11 = elem.0.x11_surface().unwrap().clone();
        assert!(!elem.has_ssd(), "a window drawing its own title bar was given Trindle's too");
        assert_eq!(x11.geometry(), room, "maximised, it does not fill the room exactly");
        crate::animate::seen(&elem);
        let ask = ClientMessageEvent::new(32, window, state, [0, horz, vert, 1, 0]);
        conn.send_event(false, root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, ask).unwrap();
        conn.flush().unwrap();
        assert!(rig.until(Duration::from_secs(5), |_| !x11.is_maximized()), "its ask to go back was not heard");
        went_back(&rig, x11.geometry(), &elem);
    });
}
