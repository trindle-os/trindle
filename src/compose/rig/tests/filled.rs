//! A maximised window fills exactly the room its screen's bar leaves, edge to edge, whatever happens later.

#[cfg(test)]
use crate::rig::*;
use crate::shell::WindowElement;
use smithay::desktop::layer_map_for_output;
use smithay::output::Scale;
use smithay::utils::{Logical, Point, Rectangle};
use std::time::Duration;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols::xdg::shell::client::xdg_toplevel::{ResizeEdge as XdgEdge, XdgToplevel};
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1::{Anchor, ZwlrLayerSurfaceV1};
use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{AtomEnum, ClientMessageEvent, ConfigureWindowAux, ConnectionExt as _, CreateWindowAux, EventMask, PropMode, WindowClass};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

const BAR: i32 = 40;
const TALLER: i32 = 64;
const SHADOW: i32 = 24;

pub(super) fn room(rig: &Rig) -> Rectangle<i32, Logical> {
    let geo = rig.state.space.output_geometry(&rig.output).expect("on the space");
    let zone = layer_map_for_output(&rig.output).non_exclusive_zone();
    Rectangle::new(geo.loc + zone.loc, zone.size)
}

pub(super) fn bar(rig: &mut Rig, who: usize, tall: i32) -> (WlSurface, ZwlrLayerSurfaceV1) {
    let p = &rig.programs[who];
    let qh = p.queue.handle();
    let surface = p.program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
    let layer = p.program.shell.as_ref().expect("the panels' global").get_layer_surface(&surface, None, On::Top, "trindle-bar".into(), &qh, ());
    layer.set_size(0, tall as u32);
    layer.set_anchor(Anchor::Bottom | Anchor::Left | Anchor::Right);
    layer.set_exclusive_zone(tall);
    surface.commit();
    rig.pump();
    let wide = rig.screen_size().0;
    rig.show(who, &surface, wide, tall);
    (surface, layer)
}

fn bar_to(rig: &mut Rig, who: usize, (surface, layer): &(WlSurface, ZwlrLayerSurfaceV1), tall: i32) {
    layer.set_size(0, tall as u32);
    layer.set_exclusive_zone(tall);
    let wide = rig.screen_size().0;
    rig.show(who, surface, wide, tall);
}

fn bar_gone(rig: &mut Rig, (surface, layer): (WlSurface, ZwlrLayerSurfaceV1)) {
    layer.destroy();
    surface.destroy();
    rig.pump();
}

fn maximised(rig: &mut Rig, who: usize) -> (WlSurface, XdgToplevel, WindowElement) {
    let (page, top) = rig.window_and_top(who, (600, 400));
    let window = rig.state.window_for_surface(&rig.server_side(who, &page)).expect("the window");
    top.set_maximized();
    rig.pump();
    redrawn(rig, who, &page, &window);
    (page, top, window)
}

fn redrawn(rig: &mut Rig, who: usize, page: &WlSurface, window: &WindowElement) {
    let told = window.0.toplevel().expect("a toplevel").with_pending_state(|s| s.size).expect("a size told");
    rig.show(who, page, told.w, told.h);
}

fn fills(rig: &Rig, window: &WindowElement, when: &str) {
    let room = room(rig);
    let told = window.0.toplevel().expect("a toplevel").with_pending_state(|s| s.size).expect("a size told");
    assert_eq!(told, room.size, "{when}: told a size that is not the room {room:?}");
    assert_eq!(rig.state.space.element_geometry(window), Some(room), "{when}: the maximised frame is not the room");
}

fn scaled(rig: &mut Rig, scale: f64) {
    let output = rig.output.clone();
    output.change_current_state(None, None, Some(Scale::Fractional(scale)), None);
    rig.state.space.map_output(&output, (0, 0));
    layer_map_for_output(&output).arrange();
    rig.state.refresh_screens();
    rig.pump();
}

#[test]
fn a_maximised_window_fills_the_room_whatever_the_bar_or_the_scale_does() {
    alone("rig::tests::filled::a_maximised_window_fills_the_room_whatever_the_bar_or_the_scale_does", |dir| {
        for with_bar in [true, false] {
            let mut rig = Rig::new(dir);
            let who = rig.join(ClientState::default());
            let shown = with_bar.then(|| bar(&mut rig, who, BAR));
            let (page, _top, window) = maximised(&mut rig, who);
            fills(&rig, &window, "maximised");
            if let Some(shown) = shown {
                bar_gone(&mut rig, shown);
                let again = bar(&mut rig, who, BAR);
                redrawn(&mut rig, who, &page, &window);
                fills(&rig, &window, "the bar made again");
                bar_to(&mut rig, who, &again, TALLER);
                redrawn(&mut rig, who, &page, &window);
                fills(&rig, &window, "the bar taller");
            } else {
                rig.panel(who, "trindle-ring");
                fills(&rig, &window, "the ring out");
            }
            for scale in [1.5, 2.0, 1.0] {
                scaled(&mut rig, scale);
                let room = room(&rig);
                let told = window.0.toplevel().expect("a toplevel").with_pending_state(|s| s.size);
                assert_eq!(told, Some(room.size), "at scale {scale} (bar {with_bar}) the window was not told the new room {room:?}");
                redrawn(&mut rig, who, &page, &window);
                fills(&rig, &window, &format!("at scale {scale}, bar {with_bar}"));
            }
            rig.crash(who);
        }
    });
}

#[test]
fn a_maximised_window_stays_in_its_room_when_its_program_moves_or_resizes_it() {
    alone("rig::tests::filled::a_maximised_window_stays_in_its_room_when_its_program_moves_or_resizes_it", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let _bar = bar(&mut rig, who, BAR);
        let (page, top, window) = maximised(&mut rig, who);
        let room = room(&rig);
        let picture = rig.picture(who, room.size.w, room.size.h);
        page.attach(Some(&picture), 40, 30);
        page.commit();
        rig.pump();
        fills(&rig, &window, "its picture moved by its program");
        let middle = room.loc + Point::from((room.size.w / 2, room.size.h / 2));
        let (w, h) = rig.screen_size();
        rig.move_by_hand(middle.x as f64 / w as f64, middle.y as f64 / h as f64);
        rig.button_by_hand_only(BTN_LEFT, true);
        let p = &rig.programs[who].program;
        top.resize(p.seat.as_ref().expect("the seat"), *p.numbered.last().expect("a press the program was sent"), XdgEdge::BottomRight);
        rig.pump();
        rig.move_by_hand((middle.x - 200) as f64 / w as f64, (middle.y - 150) as f64 / h as f64);
        rig.button_by_hand_only(BTN_LEFT, false);
        redrawn(&mut rig, who, &page, &window);
        fills(&rig, &window, "asked to resize by its own edge");
    });
}

#[test]
fn a_maximised_window_with_its_own_shadow_fills_the_room_edge_to_edge() {
    alone("rig::tests::filled::a_maximised_window_with_its_own_shadow_fills_the_room_edge_to_edge", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let _bar = bar(&mut rig, who, BAR);
        let (page, top) = rig.window_and_top(who, (600, 400));
        let window = rig.state.window_for_surface(&rig.server_side(who, &page)).expect("the window");
        top.set_maximized();
        rig.pump();
        let told = window.0.toplevel().expect("a toplevel").with_pending_state(|s| s.size).expect("a size told");
        let xdg = rig.programs[who].program.xdg_of.get(&wayland_client::Proxy::id(&page)).expect("its xdg surface").clone();
        xdg.set_window_geometry(SHADOW, SHADOW, told.w, told.h);
        rig.show(who, &page, told.w + 2 * SHADOW, told.h + 2 * SHADOW);
        fills(&rig, &window, "drawn with its own shadow");
        let at = rig.state.space.element_location(&window).expect("placed");
        assert_eq!(at - smithay::desktop::space::SpaceElement::geometry(&window).loc, room(&rig).loc - Point::from((SHADOW, SHADOW)),
                   "the picture is not drawn with its shadow outside the room");
    });
}

fn atom(conn: &RustConnection, name: &str) -> u32 {
    conn.intern_atom(false, name.as_bytes()).unwrap().reply().unwrap().atom
}

#[test]
fn an_older_maximised_window_fills_the_room_whatever_happens() {
    alone("rig::tests::filled::an_older_maximised_window_fills_the_room_whatever_happens", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let shown = bar(&mut rig, who, BAR);
        let display = crate::games::older::start(&mut rig, dir);
        let (conn, screen) = x11rb::connect(Some(&format!(":{display}"))).unwrap();
        let root = conn.setup().roots[screen].root;
        let window = conn.generate_id().unwrap();
        conn.create_window(
            x11rb::COPY_DEPTH_FROM_PARENT, window, root, 0, 0, 640, 480, 0, WindowClass::INPUT_OUTPUT, 0,
            &CreateWindowAux::new().background_pixel(0x0000_ff00).event_mask(EventMask::STRUCTURE_NOTIFY),
        )
        .unwrap();
        let motif = atom(&conn, "_MOTIF_WM_HINTS");
        conn.change_property32(PropMode::REPLACE, window, motif, motif, &[2, 0, 0, 0, 0]).unwrap();
        let (state, horz, vert, full) = (atom(&conn, "_NET_WM_STATE"), atom(&conn, "_NET_WM_STATE_MAXIMIZED_HORZ"),
                                         atom(&conn, "_NET_WM_STATE_MAXIMIZED_VERT"), atom(&conn, "_NET_WM_STATE_FULLSCREEN"));
        conn.change_property32(PropMode::REPLACE, window, state, AtomEnum::ATOM, &[horz, vert]).unwrap();
        conn.map_window(window).unwrap();
        conn.flush().unwrap();
        let older = |r: &Rig| r.state.space.elements().find(|w| w.0.x11_surface().is_some_and(|x| x.window_id() == window)).cloned();
        assert!(crate::games::until_drawn(&mut rig, Duration::from_secs(10), |r| older(r).is_some_and(|w| w.is_maximized())), "it never opened maximised");
        let x11 = older(&rig).unwrap().0.x11_surface().unwrap().clone();
        assert_eq!(x11.geometry(), room(&rig), "maximised, it does not fill the room");
        let first = Rectangle::new(((1280 - 640) / 2, (room(&rig).size.h - 480) / 2).into(), (640, 480).into());
        smithay::xwayland::XwmHandler::configure_notify(&mut rig.state, x11.xwm_id().unwrap(), x11.clone(), first, None);
        crate::shell::tell_x11_places(&rig.state.space);
        assert_eq!(x11.geometry(), room(&rig), "a late word on its first place took it out of the room");
        conn.configure_window(window, &ConfigureWindowAux::new().width(1400).height(900)).unwrap();
        conn.flush().unwrap();
        rig.until(Duration::from_millis(300), |_| false);
        assert_eq!(x11.geometry(), room(&rig), "maximised, it took the size it asked for and left the room");
        bar_to(&mut rig, who, &shown, TALLER);
        assert!(rig.until(Duration::from_secs(2), |r| x11.geometry() == room(r)), "the bar taller, it does not fill the room: {:?}", x11.geometry());
        let ask = |on: u32, what: u32| ClientMessageEvent::new(32, window, state, [on, what, 0, 1, 0]);
        conn.send_event(false, root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, ask(1, full)).unwrap();
        conn.flush().unwrap();
        assert!(rig.until(Duration::from_secs(5), |_| x11.is_fullscreen()), "it never went full screen");
        bar_to(&mut rig, who, &shown, BAR);
        conn.send_event(false, root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, ask(0, full)).unwrap();
        conn.flush().unwrap();
        assert!(rig.until(Duration::from_secs(5), |_| !x11.is_fullscreen()), "it never left full screen");
        assert_eq!(x11.geometry(), room(&rig), "back from full screen, it does not fill the room as it is now");
    });
}
