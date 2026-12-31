//! Every window is picked up and moved by a plain left-button drag with no key held.

#[cfg(test)]
use crate::rig::*;

use std::time::Duration;

use smithay::backend::input::TouchSlot;
use smithay::input::touch::{DownEvent, MotionEvent, UpEvent};
use smithay::output::{Output, Scale};
use smithay::utils::{Logical, Point, SERIAL_COUNTER};
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols::xdg::decoration::zv1::client::zxdg_toplevel_decoration_v1::Mode;
use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;
use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{AtomEnum, ClientMessageEvent, ConnectionExt as _, CreateWindowAux, EventMask, PropMode, Window, WindowClass};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use super::older_move::{box_display, shown, started};
use crate::shell::WindowElement;

fn carry() -> Point<f64, Logical> {
    Point::from((150.0, 100.0))
}

pub(super) fn opened(rig: &mut Rig, who: usize, parent: Option<&XdgToplevel>, mode: Mode) -> (WlSurface, XdgToplevel, WindowElement) {
    let p = &rig.programs[who];
    let qh = p.queue.handle();
    let surface = p.program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
    let xdg = p.program.wm.as_ref().expect("the windows' global").get_xdg_surface(&surface, &qh, ());
    let top = xdg.get_toplevel(&qh, ());
    top.set_parent(parent);
    p.program.decorations.as_ref().expect("title bars are offered").get_toplevel_decoration(&top, &qh, ()).set_mode(mode);
    surface.commit();
    rig.pump();
    rig.show(who, &surface, 400, 300);
    let window = rig.state.window_for_surface(&rig.server_side(who, &surface)).expect("the window");
    assert_eq!(window.has_ssd(), mode == Mode::ServerSide, "the window was not given the title bar it asked for");
    (surface, top, window)
}

fn point_at(rig: &mut Rig, at: Point<f64, Logical>) {
    let (name, geo) = rig.state.space.outputs()
        .find_map(|o| rig.state.space.output_geometry(o).filter(|g| g.to_f64().contains(at)).map(|g| (o.name(), g.to_f64())))
        .expect("the point is on a screen");
    rig.move_by_hand_on(&name, (at.x - geo.loc.x) / geo.size.w, (at.y - geo.loc.y) / geo.size.h);
}

fn stood(rig: &mut Rig, window: &WindowElement, at: (i32, i32)) -> Point<i32, Logical> {
    rig.state.space.map_element(window.clone(), at, true);
    rig.pump();
    rig.state.space.element_location(window).expect("the window has a place")
}

fn on_title_bar(window: &WindowElement) -> Point<f64, Logical> {
    Point::from((window.bar().width as f64 / 2.0, window.deco_offset().y as f64 / 2.0))
}

pub(super) fn dragged(rig: &mut Rig, window: &WindowElement, start: Point<f64, Logical>, by: Point<f64, Logical>, ask: impl FnOnce(&mut Rig)) -> Point<i32, Logical> {
    point_at(rig, start);
    rig.button_by_hand_only(BTN_LEFT, true);
    ask(rig);
    for step in 1..=10 {
        let f = step as f64 / 10.0;
        point_at(rig, start + Point::from((by.x * f, by.y * f)));
    }
    rig.button_by_hand_only(BTN_LEFT, false);
    rig.state.space.element_location(window).expect("the window has a place")
}

fn asks_to_move(rig: &mut Rig, who: usize, top: &XdgToplevel, by_touch: bool) {
    let p = &rig.programs[who].program;
    let serial = if by_touch { p.touched.last() } else { p.numbered.last() };
    top._move(p.seat.as_ref().expect("the seat"), *serial.expect("a press the program was sent"));
    rig.pump();
}

fn finger_dragged(rig: &mut Rig, window: &WindowElement, start: Point<f64, Logical>, by: Point<f64, Logical>, ask: impl FnOnce(&mut Rig)) -> Point<i32, Logical> {
    let touch = rig.state.seat.get_touch().expect("a touch screen");
    let slot = TouchSlot::from(Some(0));
    let (serial, time) = (SERIAL_COUNTER.next_serial(), rig.next_time());
    let under = rig.state.surface_under(start);
    touch.down(&mut rig.state, under, &DownEvent { slot, location: start, serial, time });
    touch.frame(&mut rig.state);
    rig.pump();
    ask(rig);
    for step in 1..=10 {
        let f = step as f64 / 10.0;
        let location = start + Point::from((by.x * f, by.y * f));
        let (under, time) = (rig.state.surface_under(location), rig.next_time());
        touch.motion(&mut rig.state, under, &MotionEvent { slot, location, time });
        touch.frame(&mut rig.state);
        rig.pump();
    }
    let (serial, time) = (SERIAL_COUNTER.next_serial(), rig.next_time());
    touch.up(&mut rig.state, &UpEvent { slot, serial, time });
    touch.frame(&mut rig.state);
    rig.pump();
    rig.state.space.element_location(window).expect("the window has a place")
}

fn moved_by(from: Point<i32, Logical>, to: Point<i32, Logical>, by: Point<f64, Logical>, what: &str) {
    assert_eq!(to - from, by.to_i32_round(), "{what} did not carry the window with the drag");
}

#[test]
fn wayland_windows_move_by_either_title_bar_with_mouse_or_finger() {
    alone("rig::tests::moving::wayland_windows_move_by_either_title_bar_with_mouse_or_finger", |dir| {
        let mut rig = Rig::new(dir);
        rig.state.seat.add_touch();
        let who = rig.join(ClientState::default());
        let (_s, _t, framed) = opened(&mut rig, who, None, Mode::ServerSide);
        let from = stood(&mut rig, &framed, (200, 150));
        let to = dragged(&mut rig, &framed, from.to_f64() + on_title_bar(&framed), carry(), |_| {});
        moved_by(from, to, carry(), "Trindle's title bar");
        let to2 = finger_dragged(&mut rig, &framed, to.to_f64() + on_title_bar(&framed), carry(), |_| {});
        moved_by(to, to2, carry(), "a finger on Trindle's title bar");

        let (_s, top, own) = opened(&mut rig, who, None, Mode::ClientSide);
        let from = stood(&mut rig, &own, (200, 150));
        let grip = from.to_f64() + Point::from((200.0, 15.0));
        let to = dragged(&mut rig, &own, grip, carry(), |rig| asks_to_move(rig, who, &top, false));
        moved_by(from, to, carry(), "the program's own title bar");
        let grip = to.to_f64() + Point::from((200.0, 15.0));
        let to2 = finger_dragged(&mut rig, &own, grip, carry(), |rig| asks_to_move(rig, who, &top, true));
        moved_by(to, to2, carry(), "a finger on the program's own title bar");
    });
}

fn both_kinds_move(rig: &mut Rig, who: usize, what: &str) {
    let (_s, parent, framed) = opened(rig, who, None, Mode::ServerSide);
    let (_d, _dt, dialog) = opened(rig, who, Some(&parent), Mode::ServerSide);
    for window in [&framed, &dialog] {
        let from = stood(rig, window, (200, 150));
        let to = dragged(rig, window, from.to_f64() + on_title_bar(window), carry(), |_| {});
        moved_by(from, to, carry(), &format!("Trindle's title bar on {what}"));
    }
    let (_o, own_parent, _own) = opened(rig, who, None, Mode::ClientSide);
    let (_d, top, dialog) = opened(rig, who, Some(&own_parent), Mode::ClientSide);
    let from = stood(rig, &dialog, (200, 150));
    let to = dragged(rig, &dialog, from.to_f64() + Point::from((200.0, 15.0)), carry(), |rig| asks_to_move(rig, who, &top, false));
    moved_by(from, to, carry(), &format!("a dialog's own title bar on {what}"));
}

#[test]
fn dialogs_and_boxed_apps_move_by_their_title_bars() {
    alone("rig::tests::moving::dialogs_and_boxed_apps_move_by_their_title_bars", |dir| {
        let mut rig = Rig::new(dir);
        let plain = rig.join(ClientState::default());
        both_kinds_move(&mut rig, plain, "a program");
        let boxed = rig.boxed();
        both_kinds_move(&mut rig, boxed, "a boxed app");
        let flatpak = rig.boxed_as(Some("org.flatpak"), Some("org.example.App"));
        both_kinds_move(&mut rig, flatpak, "a Flatpak app");
    });
}

fn filled(rig: &mut Rig, who: usize, surface: &WlSurface, window: &WindowElement, half: bool) {
    if half {
        rig.state.snap(window, true);
    } else {
        rig.state.maximize(window);
    }
    rig.pump();
    let told = window.0.toplevel().expect("a toplevel").with_pending_state(|s| s.size).expect("a size");
    rig.show(who, surface, told.w, told.h);
}

fn dragged_off(rig: &mut Rig, who: usize, surface: &WlSurface, window: &WindowElement, grip: Point<f64, Logical>, ask: impl FnOnce(&mut Rig), what: &str) {
    let from = rig.state.space.element_location(window).expect("placed");
    let start = from.to_f64() + grip;
    let to = dragged(rig, window, start, carry(), ask);
    let told = window.0.toplevel().expect("a toplevel").with_pending_state(|s| s.size).expect("a size");
    rig.show(who, surface, told.w, told.h);
    assert!(!window.is_maximized(), "{what} stayed filling the screen");
    assert_eq!((told.w, told.h), (400, 300), "{what} did not go back to its own size");
    let frame = rig.state.space.element_geometry(window).expect("placed");
    let end = start + carry();
    assert_eq!(to.y - from.y, 100, "{what} did not follow the pointer down");
    assert!(frame.to_f64().contains(end), "{what} is not under the pointer: {frame:?}, pointer at {end:?}");
}

#[test]
fn a_filled_window_is_dragged_off_its_place() {
    alone("rig::tests::moving::a_filled_window_is_dragged_off_its_place", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        for half in [false, true] {
            let what = if half { "a snapped window" } else { "a maximised window" };
            let (surface, _t, framed) = opened(&mut rig, who, None, Mode::ServerSide);
            stood(&mut rig, &framed, (200, 150));
            filled(&mut rig, who, &surface, &framed, half);
            let grip = Point::from((300.0, framed.deco_offset().y as f64 / 2.0));
            dragged_off(&mut rig, who, &surface, &framed, grip, |_| {}, &format!("{what} by Trindle's title bar"));

            let (surface, top, own) = opened(&mut rig, who, None, Mode::ClientSide);
            stood(&mut rig, &own, (200, 150));
            filled(&mut rig, who, &surface, &own, half);
            let ask = |rig: &mut Rig| asks_to_move(rig, who, &top, false);
            dragged_off(&mut rig, who, &surface, &own, Point::from((300.0, 15.0)), ask, &format!("{what} by its own title bar"));
        }
    });
}

fn scaled(rig: &mut Rig, output: &Output, scale: f64, x: i32) {
    output.change_current_state(None, None, Some(Scale::Fractional(scale)), Some((x, 0).into()));
    rig.state.space.map_output(output, (x, 0));
    rig.state.refresh_screens();
    rig.pump();
}

#[test]
fn windows_move_on_and_between_screens_at_any_scale() {
    alone("rig::tests::moving::windows_move_on_and_between_screens_at_any_scale", |dir| {
        let mut rig = Rig::new(dir);
        let first = rig.output.clone();
        scaled(&mut rig, &first, 2.0, 0);
        let second = rig.second_screen("rig2");
        scaled(&mut rig, &second, 1.5, 640);
        let who = rig.join(ClientState::default());
        let (_s, _t, framed) = opened(&mut rig, who, None, Mode::ServerSide);
        let from = stood(&mut rig, &framed, (40, 40));
        let to = dragged(&mut rig, &framed, from.to_f64() + on_title_bar(&framed), carry(), |_| {});
        moved_by(from, to, carry(), "Trindle's title bar at scale 2");
        let across = Point::from((700.0, 20.0));
        let there = dragged(&mut rig, &framed, to.to_f64() + on_title_bar(&framed), across, |_| {});
        moved_by(to, there, across, "Trindle's title bar onto the second screen");
        assert!(rig.state.space.outputs_for_element(&framed).contains(&second), "the window did not reach the second screen");
        let back = dragged(&mut rig, &framed, there.to_f64() + on_title_bar(&framed), carry(), |_| {});
        moved_by(there, back, carry(), "Trindle's title bar at scale 1.5");

        let (_s, top, own) = opened(&mut rig, who, None, Mode::ClientSide);
        let from = stood(&mut rig, &own, (700, 40));
        let to = dragged(&mut rig, &own, from.to_f64() + Point::from((100.0, 10.0)), carry(), |rig| asks_to_move(rig, who, &top, false));
        moved_by(from, to, carry(), "its own title bar at scale 1.5");
    });
}

fn older_dialog(display: u32, parent: Window) -> (RustConnection, Window, Window) {
    let (conn, screen) = x11rb::connect(Some(&format!(":{display}"))).unwrap();
    let root = conn.setup().roots[screen].root;
    let window = conn.generate_id().unwrap();
    conn.create_window(
        x11rb::COPY_DEPTH_FROM_PARENT, window, root, 0, 0, 300, 200, 0, WindowClass::INPUT_OUTPUT, 0,
        &CreateWindowAux::new().background_pixel(0x0000_ff00),
    )
    .unwrap();
    let atom = |name: &[u8]| conn.intern_atom(false, name).unwrap().reply().unwrap().atom;
    let (kind, dialog) = (atom(b"_NET_WM_WINDOW_TYPE"), atom(b"_NET_WM_WINDOW_TYPE_DIALOG"));
    conn.change_property32(PropMode::REPLACE, window, kind, AtomEnum::ATOM, &[dialog]).unwrap();
    conn.change_property32(PropMode::REPLACE, window, AtomEnum::WM_TRANSIENT_FOR, AtomEnum::WINDOW, &[parent]).unwrap();
    conn.map_window(window).unwrap();
    conn.flush().unwrap();
    (conn, root, window)
}

pub(super) fn older_asks_to_move(conn: &RustConnection, root: Window, id: Window, at: Point<f64, Logical>) {
    let name = conn.intern_atom(false, b"_NET_WM_MOVERESIZE").unwrap().reply().unwrap().atom;
    let event = ClientMessageEvent::new(32, id, name, [at.x as u32, at.y as u32, 8, 1, 1]);
    conn.send_event(false, root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, event).unwrap();
    conn.flush().unwrap();
}

fn settled(rig: &mut Rig, window: &WindowElement, to: Point<i32, Logical>) -> Point<i32, Logical> {
    assert!(rig.until(Duration::from_secs(5), |r| r.state.space.element_location(window) == Some(to)), "the older window never reached {to:?}");
    rig.state.space.element_location(window).expect("the window has a place")
}

fn older_dialog_moves(rig: &mut Rig, display: u32, main_id: Window) {
    let (conn, root, id) = older_dialog(display, main_id);
    let dialog = shown(rig, display, id);
    assert!(dialog.has_ssd(), "an older dialog with no frame of its own was given no title bar");
    let from = stood(rig, &dialog, (200, 150));
    dragged(rig, &dialog, from.to_f64() + on_title_bar(&dialog), carry(), |_| {});
    let to = settled(rig, &dialog, from + carry().to_i32_round());
    moved_by(from, to, carry(), "Trindle's title bar on an older dialog");
    let grip = to.to_f64() + Point::from((100.0, dialog.deco_offset().y as f64 + 20.0));
    let ask = |rig: &mut Rig| {
        older_asks_to_move(&conn, root, id, grip);
        assert!(rig.until(Duration::from_secs(5), |r| r.state.pointer.current_focus().is_none()), "the dialog's ask started no move");
    };
    dragged(rig, &dialog, grip, carry(), ask);
    let asked = settled(rig, &dialog, to + carry().to_i32_round());
    moved_by(to, asked, carry(), "an older dialog's own ask");
    rig.state.seat.add_touch();
    finger_dragged(rig, &dialog, asked.to_f64() + on_title_bar(&dialog), carry(), |_| {});
    let fingered = settled(rig, &dialog, asked + carry().to_i32_round());
    moved_by(asked, fingered, carry(), "a finger on an older dialog's title bar");
    let second = rig.second_screen("rig2");
    scaled(rig, &second, 1.5, 1280);
    let across = Point::from((900.0, -100.0));
    dragged(rig, &dialog, fingered.to_f64() + on_title_bar(&dialog), across, |_| {});
    moved_by(fingered, settled(rig, &dialog, fingered + across.to_i32_round()), across, "an older dialog's title bar onto a second screen");
    assert!(rig.state.space.outputs_for_element(&dialog).contains(&second), "the older dialog did not reach the second screen");
}

#[test]
fn older_dialogs_and_filled_windows() {
    alone("rig::tests::moving::older_dialogs_and_filled_windows", |dir| {
        let mut rig = Rig::new(dir);
        started(&mut rig);
        let (_held, own) = box_display(&mut rig, dir);
        let (_main_conn, _root, main_id) = super::older_move::open(own);
        let main = shown(&mut rig, own, main_id);
        older_dialog_moves(&mut rig, own, main_id);

        stood(&mut rig, &main, (200, 150));
        rig.state.maximize(&main);
        rig.pump();
        assert!(main.is_maximized(), "the older window did not fill the screen");
        let from = rig.state.space.element_location(&main).expect("placed");
        let start = from.to_f64() + Point::from((300.0, main.deco_offset().y as f64 / 2.0));
        dragged(&mut rig, &main, start, carry(), |_| {});
        assert!(!main.is_maximized(), "the older window stayed filling the screen");
        let under = |r: &Rig| r.state.space.element_geometry(&main).is_some_and(|f| f.to_f64().contains(start + carry()));
        assert!(rig.until(Duration::from_secs(5), |r| under(r)), "the older window is not under the pointer: {:?}", rig.state.space.element_geometry(&main));
    });
}
