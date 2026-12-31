//! A window resized by any edge or corner moves that edge only, for an older (X11) program asking by _NET_WM_MOVERESIZE on the desktop's Xwayland and on a box's own, and for a Wayland program.

#[cfg(test)]
use crate::rig::*;
use std::time::Duration;

use smithay::utils::{Logical, Point, Rectangle};
use wayland_protocols::xdg::shell::client::xdg_toplevel::ResizeEdge as XdgEdge;
use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{ClientMessageEvent, ConnectionExt as _, EventMask};

use super::older_move::{box_display, open, shown, started};
use crate::shell::{ResizeEdge, WindowElement};

fn start() -> Rectangle<i32, Logical> {
    Rectangle::new((300, 250).into(), (400, 300).into())
}
const BY: (i32, i32) = (40, 30);

const X11_DIRECTIONS: [(u32, ResizeEdge); 8] = [
    (0, ResizeEdge::TOP_LEFT),
    (1, ResizeEdge::TOP),
    (2, ResizeEdge::TOP_RIGHT),
    (3, ResizeEdge::RIGHT),
    (4, ResizeEdge::BOTTOM_RIGHT),
    (5, ResizeEdge::BOTTOM),
    (6, ResizeEdge::BOTTOM_LEFT),
    (7, ResizeEdge::LEFT),
];

const XDG_EDGES: [XdgEdge; 8] = [
    XdgEdge::TopLeft, XdgEdge::Top, XdgEdge::TopRight, XdgEdge::Right,
    XdgEdge::BottomRight, XdgEdge::Bottom, XdgEdge::BottomLeft, XdgEdge::Left,
];

fn expected(edges: ResizeEdge) -> Rectangle<i32, Logical> {
    let mut r = start();
    if edges.contains(ResizeEdge::LEFT) {
        r.loc.x += BY.0;
        r.size.w -= BY.0;
    }
    if edges.contains(ResizeEdge::RIGHT) {
        r.size.w += BY.0;
    }
    if edges.contains(ResizeEdge::TOP) {
        r.loc.y += BY.1;
        r.size.h -= BY.1;
    }
    if edges.contains(ResizeEdge::BOTTOM) {
        r.size.h += BY.1;
    }
    r
}

fn drawn(rig: &Rig, window: &WindowElement) -> Rectangle<i32, Logical> {
    let at = rig.state.space.element_location(window).expect("the window has a place");
    Rectangle::new(at + window.deco_offset(), window.client_size())
}

fn point_at(rig: &mut Rig, at: Point<i32, Logical>) {
    rig.move_by_hand(at.x as f64 / 1280.0, at.y as f64 / 800.0);
}

fn dragged(rig: &mut Rig, grip: Point<i32, Logical>, mut each: impl FnMut(&mut Rig, bool)) {
    for step in 1..=5 {
        point_at(rig, grip + Point::from((BY.0 * step / 5, BY.1 * step / 5)));
        each(rig, step == 5);
    }
    rig.button_by_hand_only(BTN_LEFT, false);
    rig.pump();
}

fn x11_edges(rig: &mut Rig, display: u32) {
    for (direction, edges) in X11_DIRECTIONS {
        let (conn, root, id) = open(display);
        let window = shown(rig, display, id);
        let x11 = window.0.x11_surface().expect("an older window").clone();
        rig.state.space.map_element(window.clone(), start().loc - window.deco_offset(), true);
        let _ = x11.configure(start());
        rig.pump();
        let grip = start().loc + Point::from((start().size.w / 2, start().size.h / 2));
        point_at(rig, grip);
        rig.button_by_hand_only(BTN_LEFT, true);
        let name = conn.intern_atom(false, b"_NET_WM_MOVERESIZE").unwrap().reply().unwrap().atom;
        let event = ClientMessageEvent::new(32, id, name, [grip.x as u32, grip.y as u32, direction, 1, 1]);
        conn.send_event(false, root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, event).unwrap();
        conn.flush().unwrap();
        assert!(rig.until(Duration::from_secs(5), |r| r.state.pointer.current_focus().is_none()),
            "direction {direction} on Xwayland :{display} started no resize");
        let want = expected(edges);
        let server = |r: &mut Rig| {
            r.pump();
            let at = conn.translate_coordinates(id, root, 0, 0).unwrap().reply().unwrap();
            let size = conn.get_geometry(id).unwrap().reply().unwrap();
            Rectangle::new((at.dst_x as i32, at.dst_y as i32).into(), (size.width as i32, size.height as i32).into())
        };
        let check = |r: &mut Rig, when: &str| {
            assert_eq!(drawn(r, &window), want, "direction {direction} ({edges:?}) on Xwayland :{display} {when}: drawn");
            assert_eq!(x11.geometry(), want, "direction {direction} ({edges:?}) on Xwayland :{display} {when}: told");
            let ok = r.until(Duration::from_secs(5), |r| server(r) == want);
            assert!(ok, "direction {direction} ({edges:?}) on Xwayland :{display} {when}: the X server has {:?}, not {want:?}", server(r));
        };
        dragged(rig, grip, |r, last| if last { check(r, "while dragged") });
        check(rig, "once let go");
        conn.destroy_window(id).unwrap();
        conn.flush().unwrap();
        rig.pump();
    }
}

#[test]
fn desktop_older_windows_resize_by_the_dragged_edge() {
    alone("rig::tests::older_resize::desktop_older_windows_resize_by_the_dragged_edge", |dir| {
        let mut rig = Rig::new(dir);
        let desktop = started(&mut rig);
        x11_edges(&mut rig, desktop);
    });
}

#[test]
fn boxed_older_windows_resize_by_the_dragged_edge() {
    alone("rig::tests::older_resize::boxed_older_windows_resize_by_the_dragged_edge", |dir| {
        let mut rig = Rig::new(dir);
        started(&mut rig);
        let (_held, own) = box_display(&mut rig, dir);
        x11_edges(&mut rig, own);
    });
}

#[test]
fn wayland_windows_resize_by_the_dragged_edge() {
    alone("rig::tests::older_resize::wayland_windows_resize_by_the_dragged_edge", |dir| {
        let mut rig = Rig::new(dir);
        for edge in XDG_EDGES {
            let edges = ResizeEdge::from_bits(edge as u32).expect("an edge");
            let who = rig.join(ClientState::default());
            let (surface, top) = rig.window_and_top(who, (start().size.w, start().size.h));
            let window = rig.state.window_for_surface(&rig.server_side(who, &surface)).expect("the window");
            rig.state.space.map_element(window.clone(), start().loc - window.deco_offset(), true);
            rig.pump();
            let grip = start().loc + Point::from((start().size.w / 2, start().size.h / 2));
            point_at(&mut rig, grip);
            rig.button_by_hand_only(BTN_LEFT, true);
            let p = &rig.programs[who].program;
            top.resize(p.seat.as_ref().expect("the seat"), *p.numbered.last().expect("a press the program was sent"), edge);
            rig.pump();
            let toplevel = window.0.toplevel().expect("a Wayland window").clone();
            let redraw = |r: &mut Rig| {
                let size = toplevel.with_pending_state(|s| s.size).expect("a size asked for");
                r.show(who, &surface, size.w, size.h);
            };
            dragged(&mut rig, grip, |r, _| redraw(r));
            redraw(&mut rig);
            assert_eq!(drawn(&rig, &window), expected(edges), "the Wayland window's {edges:?}");
            rig.put_away(&surface);
        }
    });
}
