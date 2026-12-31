//! An older (X11) program's window is moved by its title bar and by its own ask, on the desktop's Xwayland and on a box's own.

#[cfg(test)]
use crate::rig::*;
use std::time::Duration;

use smithay::utils::{Logical, Point};
use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{ClientMessageEvent, ConnectionExt as _, CreateWindowAux, EventMask, Window, WindowClass};
use x11rb::rust_connection::RustConnection;

use crate::shell::WindowElement;

pub(super) fn open(display: u32) -> (RustConnection, Window, Window) {
    let (conn, screen) = x11rb::connect(Some(&format!(":{display}"))).unwrap();
    let root = conn.setup().roots[screen].root;
    let window = conn.generate_id().unwrap();
    conn.create_window(
        x11rb::COPY_DEPTH_FROM_PARENT, window, root, 0, 0, 400, 300, 0, WindowClass::INPUT_OUTPUT, 0,
        &CreateWindowAux::new().background_pixel(0x00ff_0000),
    )
    .unwrap();
    conn.map_window(window).unwrap();
    conn.flush().unwrap();
    (conn, root, window)
}

pub(super) fn shown(rig: &mut Rig, display: u32, id: Window) -> WindowElement {
    let find = |r: &Rig| {
        r.state.space.elements().find(|w| {
            w.wl_surface().is_some()
                && w.0.x11_surface().is_some_and(|x| x.window_id() == id && x.xwm_id().and_then(|m| r.state.rooms.display_of(m)) == Some(display))
        }).cloned()
    };
    assert!(rig.until(Duration::from_secs(10), |r| find(r).is_some()), "the older program's window never showed");
    find(rig).unwrap()
}

fn to_screen(at: Point<f64, Logical>) -> (f64, f64) {
    (at.x / 1280.0, at.y / 800.0)
}

fn ready(rig: &mut Rig, window: &WindowElement, grip: Point<f64, Logical>) -> Point<i32, Logical> {
    rig.state.space.map_element(window.clone(), (200, 150), true);
    rig.pump();
    let at = rig.state.space.element_location(window).unwrap();
    let (x, y) = to_screen(at.to_f64() + grip);
    rig.move_by_hand(x, y);
    at
}

fn carried(rig: &mut Rig, window: &WindowElement, grip: Point<f64, Logical>, from: Point<i32, Logical>) -> Point<i32, Logical> {
    for step in 1..=10 {
        let f = step as f64 / 10.0;
        let (x, y) = to_screen(from.to_f64() + grip + Point::from((150.0 * f, 100.0 * f)));
        rig.move_by_hand(x, y);
    }
    rig.button_by_hand_only(BTN_LEFT, false);
    rig.pump();
    rig.state.space.element_location(window).unwrap()
}

fn by_title_bar(rig: &mut Rig, display: u32) {
    let (_conn, _root, id) = open(display);
    let window = shown(rig, display, id);
    assert!(window.has_ssd(), "an older window with no frame of its own was given no title bar");
    let grip = Point::from((window.bar().width as f64 / 2.0, window.deco_offset().y as f64 / 2.0));
    let from = ready(rig, &window, grip);
    rig.button_by_hand_only(BTN_LEFT, true);
    let to = carried(rig, &window, grip, from);
    assert_eq!(to - from, Point::from((150, 100)), "the title bar did not carry the window on Xwayland :{display}");
}

fn by_its_own_ask(rig: &mut Rig, display: u32) {
    let (conn, root, id) = open(display);
    let window = shown(rig, display, id);
    let grip = Point::from((window.bar().width as f64 / 2.0, window.deco_offset().y as f64 + 40.0));
    let from = ready(rig, &window, grip);
    rig.button_by_hand_only(BTN_LEFT, true);
    let name = conn.intern_atom(false, b"_NET_WM_MOVERESIZE").unwrap().reply().unwrap().atom;
    let (x, y) = (from.x + grip.x as i32, from.y + grip.y as i32);
    let event = ClientMessageEvent::new(32, id, name, [x as u32, y as u32, 8, 1, 1]);
    conn.send_event(false, root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, event).unwrap();
    conn.flush().unwrap();
    assert!(rig.until(Duration::from_secs(5), |r| r.state.pointer.current_focus().is_none()),
        "the program's ask to be moved on Xwayland :{display} started no move");
    let to = carried(rig, &window, grip, from);
    assert_eq!(to - from, Point::from((150, 100)), "the program's ask did not move the window on Xwayland :{display}");
}

pub(super) fn box_display(rig: &mut Rig, dir: &std::path::Path) -> (std::os::unix::net::UnixStream, u32) {
    let asked = std::thread::spawn(|| crate::x11_rooms::ask("rig-box"));
    assert!(rig.until(Duration::from_secs(10), |_| asked.is_finished()), "the compositor never answered the box");
    let (held, answer) = asked.join().unwrap().expect("the compositor answers");
    let crate::x11_rooms::Answer::Display(own) = answer else { panic!("no display for the box: {answer:?} ({})", dir.display()) };
    assert!(rig.until(Duration::from_secs(30), |r| r.state.rooms.list.iter().any(|room| room.display == own && room.wm.is_some())), "the box's Xwayland did not start");
    (held, own)
}

fn dir_has_xwayland() -> bool {
    std::env::var_os("TRINDLE_XWAYLAND_LATER").is_some_and(|room| std::path::Path::new(&room).join("Xwayland").exists())
}

pub(super) fn started(rig: &mut Rig) -> u32 {
    assert!(dir_has_xwayland(), "no Xwayland is installed for the older programs' tests");
    rig.state.start_xwayland();
    assert!(rig.until(Duration::from_secs(30), |r| r.state.rooms.list.iter().any(|room| room.wm.is_some())), "Xwayland did not start");
    let display = rig.state.xdisplay.unwrap();
    rig.state.rooms.hold_for_the_rig(display);
    display
}

#[test]
fn a_boxs_xwayland_is_offered_only_what_a_box_is() {
    alone("rig::tests::older_move::a_boxs_xwayland_is_offered_only_what_a_box_is", |dir| {
        let mut rig = Rig::new(dir);
        let desktop = started(&mut rig);
        let (_held, own) = box_display(&mut rig, dir);
        let client = |d| rig.state.rooms.client_of(d).expect("the Xwayland's connection");
        assert!(crate::state::unsandboxed(&client(desktop)), "the desktop's Xwayland was taken for a box's");
        assert!(!crate::state::unsandboxed(&client(own)), "a box's Xwayland was offered what only the desktop is");
    });
}

#[test]
fn desktop_older_windows_move() {
    alone("rig::tests::older_move::desktop_older_windows_move", |dir| {
        let mut rig = Rig::new(dir);
        let desktop = started(&mut rig);
        by_title_bar(&mut rig, desktop);
        by_its_own_ask(&mut rig, desktop);
    });
}

#[test]
fn boxed_older_windows_move() {
    alone("rig::tests::older_move::boxed_older_windows_move", |dir| {
        let mut rig = Rig::new(dir);
        started(&mut rig);
        let (_held, own) = box_display(&mut rig, dir);
        by_title_bar(&mut rig, own);
        by_its_own_ask(&mut rig, own);
    });
}
