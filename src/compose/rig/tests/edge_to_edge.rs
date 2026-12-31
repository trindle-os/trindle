//! A window with Trindle's own title bar meets the edges of its room when maximised.

#[cfg(test)]
use crate::rig::*;
use crate::shell::ssd::TITLE_HEIGHT;
use crate::shell::WindowElement;
use smithay::utils::{Logical, Point, Rectangle, Size};
use std::time::Duration;
use wayland_protocols::xdg::decoration::zv1::client::zxdg_toplevel_decoration_v1::Mode;
use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{AtomEnum, ClientMessageEvent, ConnectionExt as _, CreateWindowAux, EventMask, PropMode, WindowClass};
use x11rb::wrapper::ConnectionExt as _;

use super::filled::{bar, room};

const BAR: i32 = 40;
const LINE: i32 = 2;

fn content_of(room: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
    Rectangle::new(room.loc + Point::from((0, TITLE_HEIGHT)), (room.size.w, room.size.h - TITLE_HEIGHT).into())
}

fn content_now(rig: &Rig, window: &WindowElement) -> Rectangle<i32, Logical> {
    let at = rig.state.space.element_location(window).expect("placed");
    Rectangle::new(at + window.deco_offset(), window.client_size())
}

fn click(rig: &mut Rig, at: Point<i32, Logical>) {
    let (w, h) = rig.screen_size();
    rig.move_by_hand((at.x as f64 + 0.5) / w as f64, (at.y as f64 + 0.5) / h as f64);
    rig.button_by_hand_only(BTN_LEFT, true);
    rig.button_by_hand_only(BTN_LEFT, false);
}

fn maximise_button_right_edge(room: Rectangle<i32, Logical>) -> Point<i32, Logical> {
    room.loc + Point::from((room.size.w - 32 - 6 - 1, TITLE_HEIGHT / 2))
}

#[test]
fn a_maximised_title_bar_window_meets_its_rooms_edges_and_gets_its_border_back() {
    alone("rig::tests::edge_to_edge::a_maximised_title_bar_window_meets_its_rooms_edges_and_gets_its_border_back", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let _bar = bar(&mut rig, who, BAR);
        let (page, top, window) = super::moving::opened(&mut rig, who, None, Mode::ServerSide);
        let before = rig.state.space.element_geometry(&window).expect("placed");
        assert_eq!(before.size, Size::from((400 + 2 * LINE, 300 + TITLE_HEIGHT + 2 * LINE)), "not framed with its border to start with");
        let toplevel = window.0.toplevel().expect("a toplevel").clone();

        top.set_maximized();
        rig.pump();
        let room = room(&rig);
        let told = toplevel.with_pending_state(|s| s.size).expect("a size told");
        assert_eq!(told, content_of(room).size, "maximised, told a size that leaves a border inside the room {room:?}");
        rig.show(who, &page, told.w, told.h);
        assert_eq!(rig.state.space.element_geometry(&window), Some(room), "the maximised frame is not the room");
        assert_eq!(content_now(&rig, &window), content_of(room), "the content does not meet the room's sides under the title bar");

        click(&mut rig, maximise_button_right_edge(room));
        assert!(!window.is_maximized(), "the maximise button was not where it is drawn");
        let told = toplevel.with_pending_state(|s| s.size).expect("a size told");
        rig.show(who, &page, told.w, told.h);
        assert_eq!(window.deco_offset(), Point::from((LINE, LINE + TITLE_HEIGHT)), "restored, the border did not come back");
        assert_eq!(rig.state.space.element_geometry(&window).map(|g| g.size), Some(before.size), "restored, not its old size");
    });
}

#[test]
fn a_window_halved_before_it_is_first_told_its_size_is_offered_room_with_no_line() {
    alone("rig::tests::edge_to_edge::a_window_halved_before_it_is_first_told_its_size_is_offered_room_with_no_line", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let room = room(&rig);
        for (half, line) in [(false, LINE), (true, 0)] {
            let (program, qh) = rig.program(who);
            let surface = program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
            let xdg = program.wm.as_ref().expect("the windows' global").get_xdg_surface(&surface, &qh, ());
            let top = xdg.get_toplevel(&qh, ());
            program.decorations.as_ref().expect("title bars are offered").get_toplevel_decoration(&top, &qh, ()).set_mode(Mode::ServerSide);
            rig.pump();
            let window = rig.state.window_for_surface(&rig.server_side(who, &surface)).expect("the window");
            if half {
                rig.state.snap(&window, true);
            }
            surface.commit();
            rig.pump();
            let offered = window.0.toplevel().expect("a toplevel").with_pending_state(|s| s.bounds);
            let want = Size::from((room.size.w - 2 * line, room.size.h - TITLE_HEIGHT - 2 * line));
            assert_eq!(offered, Some(want), "half {half}: the room offered");
        }
    });
}

fn atom(conn: &impl x11rb::connection::Connection, name: &str) -> u32 {
    conn.intern_atom(false, name.as_bytes()).unwrap().reply().unwrap().atom
}

#[test]
fn an_older_maximised_title_bar_window_meets_its_rooms_edges_and_gets_its_border_back() {
    alone("rig::tests::edge_to_edge::an_older_maximised_title_bar_window_meets_its_rooms_edges_and_gets_its_border_back", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let _bar = bar(&mut rig, who, BAR);
        let display = crate::games::older::start(&mut rig, dir);
        let (conn, screen) = x11rb::connect(Some(&format!(":{display}"))).unwrap();
        let root = conn.setup().roots[screen].root;
        let window = conn.generate_id().unwrap();
        conn.create_window(
            x11rb::COPY_DEPTH_FROM_PARENT, window, root, 0, 0, 640, 480, 0, WindowClass::INPUT_OUTPUT, 0,
            &CreateWindowAux::new().background_pixel(0x0000_ff00).event_mask(EventMask::STRUCTURE_NOTIFY),
        )
        .unwrap();
        let (state, horz, vert) = (atom(&conn, "_NET_WM_STATE"), atom(&conn, "_NET_WM_STATE_MAXIMIZED_HORZ"), atom(&conn, "_NET_WM_STATE_MAXIMIZED_VERT"));
        conn.change_property32(PropMode::REPLACE, window, state, AtomEnum::ATOM, &[horz, vert]).unwrap();
        conn.map_window(window).unwrap();
        conn.flush().unwrap();
        let older = |r: &Rig| r.state.space.elements().find(|w| w.0.x11_surface().is_some_and(|x| x.window_id() == window)).cloned();
        assert!(crate::games::until_drawn(&mut rig, Duration::from_secs(10), |r| older(r).is_some_and(|w| w.is_maximized())), "it never opened maximised");
        let elem = older(&rig).unwrap();
        assert!(elem.has_ssd(), "the older window was not given Trindle's title bar");
        let x11 = elem.0.x11_surface().unwrap().clone();
        let room = room(&rig);
        assert!(rig.until(Duration::from_secs(2), |r| x11.geometry() == content_of(room) && r.state.space.element_geometry(&elem) == Some(room)),
                "maximised, its content {:?} and frame {:?} do not meet the room {room:?}", x11.geometry(), rig.state.space.element_geometry(&elem));
        assert_eq!(content_now(&rig, &elem), content_of(room), "the frame and the content disagree");

        let ask = ClientMessageEvent::new(32, window, state, [0, horz, vert, 1, 0]);
        conn.send_event(false, root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, ask).unwrap();
        conn.flush().unwrap();
        assert!(rig.until(Duration::from_secs(5), |_| !x11.is_maximized()), "it never left maximised");
        rig.until(Duration::from_millis(200), |_| false);
        assert_eq!(elem.deco_offset(), Point::from((LINE, LINE + TITLE_HEIGHT)), "restored, the border did not come back");
        let frame = rig.state.space.element_geometry(&elem).expect("placed");
        assert_eq!(frame.size, x11.geometry().size + Size::from((2 * LINE, TITLE_HEIGHT + 2 * LINE)), "restored, the frame is not its content and border");
        assert_eq!(x11.geometry().loc, frame.loc + Point::from((LINE, LINE + TITLE_HEIGHT)), "restored, the content is not inside the border");
    });
}
