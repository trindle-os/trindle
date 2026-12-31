//! What an older (X11) program shows over its window, on the desktop's Xwayland and on a box's own, as Audacity from Flathub does.

#[cfg(test)]
use crate::rig::*;
use std::time::Duration;

use smithay::backend::renderer::element::{Element as _, Id};
use smithay::backend::renderer::pixman::PixmanRenderer;
use smithay::wayland::seat::WaylandFocus as _;
use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{AtomEnum, ChangeWindowAttributesAux, ConnectionExt as _, CreateGCAux, CreateWindowAux, EventMask, PropMode, Rectangle, Window, WindowClass};
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use super::older_move::{box_display, open, shown, started};
use crate::focus::KeyboardFocusTarget;
use smithay::utils::Rectangle as Area;
use crate::shell::WindowElement;

const SCREEN: (f64, f64) = (1280.0, 800.0);

fn atom(c: &RustConnection, name: &str) -> u32 {
    c.intern_atom(false, name.as_bytes()).unwrap().reply().unwrap().atom
}

fn child(c: &RustConnection, menu: bool, owner: Option<Window>, kind: Option<&str>, at: (i16, i16), size: (u16, u16)) -> Window {
    let id = c.generate_id().unwrap();
    let mut aux = CreateWindowAux::new();
    if menu {
        aux = aux.override_redirect(1);
    }
    c.create_window(x11rb::COPY_DEPTH_FROM_PARENT, id, c.setup().roots[0].root, at.0, at.1, size.0, size.1, 0, WindowClass::INPUT_OUTPUT, 0, &aux).unwrap();
    if let Some(owner) = owner {
        c.change_property32(PropMode::REPLACE, id, AtomEnum::WM_TRANSIENT_FOR, AtomEnum::WINDOW, &[owner]).unwrap();
    }
    if let Some(kind) = kind {
        c.change_property32(PropMode::REPLACE, id, atom(c, "_NET_WM_WINDOW_TYPE"), AtomEnum::ATOM, &[atom(c, kind)]).unwrap();
    }
    c.map_window(id).unwrap();
    paint(c, id, size);
    id
}

fn paint(c: &RustConnection, id: Window, size: (u16, u16)) {
    paint_in(c, id, size, 0x00ff_00ff);
}

fn paint_in(c: &RustConnection, id: Window, (width, height): (u16, u16), colour: u32) {
    let gc = c.generate_id().unwrap();
    c.create_gc(gc, id, &CreateGCAux::new().foreground(colour)).unwrap();
    c.poly_fill_rectangle(id, gc, &[Rectangle { x: 0, y: 0, width, height }]).unwrap();
    c.flush().unwrap();
}

fn has_keys(rig: &Rig, window: &WindowElement) -> bool {
    rig.state.seat.get_keyboard().and_then(|k| k.current_focus()) == Some(KeyboardFocusTarget::Window(window.0.clone()))
}

fn order(rig: &Rig, window: &WindowElement) -> usize {
    rig.state.space.elements().position(|e| e == window).expect("the window is shown")
}

fn takes_presses(rig: &Rig, window: &WindowElement) -> bool {
    let (Some(at), size) = (rig.state.space.element_location(window), window.0.geometry().size) else { return false };
    let middle = (f64::from(at.x) + f64::from(size.w) / 2.0, f64::from(at.y) + f64::from(size.h) / 2.0);
    rig.state.surface_under(middle.into()).is_some_and(|(t, _)| t.wl_surface().is_some_and(|s| window.wl_surface().is_some_and(|w| *w == *s)))
}

fn in_use(rig: &mut Rig, display: u32) -> (RustConnection, Window, WindowElement) {
    let (conn, _root, id) = open(display);
    paint(&conn, id, (400, 300));
    let window = shown(rig, display, id);
    rig.state.space.map_element(window.clone(), (200, 150), true);
    let other = rig.join(ClientState::default());
    let theirs = rig.window(other, false);
    let theirs = rig.state.window_for_surface(&rig.server_side(other, &theirs)).unwrap();
    rig.state.space.map_element(theirs.clone(), (800, 400), true);
    rig.state.focus_window(&theirs);
    rig.pump();
    assert!(rig.until(Duration::from_secs(5), |r| takes_presses(r, &window)), "the window never took presses, so the test proves nothing");
    let at = rig.state.space.element_geometry(&window).unwrap();
    rig.move_by_hand(f64::from(at.loc.x + at.size.w / 2) / SCREEN.0, f64::from(at.loc.y + at.size.h / 2) / SCREEN.1);
    rig.click_by_hand();
    assert!(has_keys(rig, &window), "a press on the program's window did not give it the keyboard");
    (conn, id, window)
}

fn shows_everything(rig: &mut Rig, display: u32) {
    let (conn, id, window) = in_use(rig, display);
    let menu = child(&conn, true, Some(id), None, (260, 200), (120, 150));
    let menu = shown(rig, display, menu);
    assert!(rig.until(Duration::from_secs(5), |r| takes_presses(r, &menu)), "a menu on Xwayland :{display} took no presses");
    assert!(order(rig, &menu) > order(rig, &window), "a menu on Xwayland :{display} is behind its window");
    for kind in [Some("_NET_WM_WINDOW_TYPE_DIALOG"), Some("_NET_WM_WINDOW_TYPE_POPUP_MENU"), Some("_NET_WM_WINDOW_TYPE_UTILITY"), None] {
        rig.state.focus_window(&window);
        let dialog = shown(rig, display, child(&conn, false, Some(id), kind, (260, 200), (120, 150)));
        assert!(rig.until(Duration::from_secs(5), |r| takes_presses(r, &dialog)), "a dialog {kind:?} on Xwayland :{display} took no presses");
        assert!(order(rig, &dialog) > order(rig, &window), "a dialog {kind:?} on Xwayland :{display} is behind its window");
        assert!(has_keys(rig, &dialog), "a dialog {kind:?} on Xwayland :{display} did not get the keyboard");
    }
}

#[test]
fn an_older_programs_menus_and_dialogs_show_above_it_and_take_presses() {
    alone("rig::tests::older_popups::an_older_programs_menus_and_dialogs_show_above_it_and_take_presses", |dir| {
        let mut rig = Rig::new(dir);
        let desktop = started(&mut rig);
        let (_held, own) = box_display(&mut rig, dir);
        shows_everything(&mut rig, desktop);
        shows_everything(&mut rig, own);
    });
}

#[test]
fn a_dialog_on_the_programs_other_connection_gets_the_keyboard() {
    alone("rig::tests::older_popups::a_dialog_on_the_programs_other_connection_gets_the_keyboard", |dir| {
        let mut rig = Rig::new(dir);
        started(&mut rig);
        let (_held, own) = box_display(&mut rig, dir);
        let (_conn, id, window) = in_use(&mut rig, own);
        let (second, _) = x11rb::connect(Some(&format!(":{own}"))).unwrap();
        let first = child(&second, false, Some(id), Some("_NET_WM_WINDOW_TYPE_DIALOG"), (260, 200), (120, 150));
        shown(&mut rig, own, first);
        second.unmap_window(first).unwrap();
        second.flush().unwrap();
        rig.state.focus_window(&window);
        rig.pump();
        let later = shown(&mut rig, own, child(&second, false, Some(id), Some("_NET_WM_WINDOW_TYPE_DIALOG"), (260, 200), (120, 150)));
        assert!(has_keys(&rig, &later), "a later dialog of the program in use, on its other connection, did not get the keyboard");
        assert!(order(&rig, &later) > order(&rig, &window), "a later dialog on the program's other connection is behind its window");
    });
}

fn told(conn: &RustConnection, id: Window) -> (i32, i32) {
    let root = conn.setup().roots[0].root;
    let at = conn.translate_coordinates(id, root, 0, 0).unwrap().reply().unwrap();
    (i32::from(at.dst_x), i32::from(at.dst_y))
}

fn told_after_the_screens_move(rig: &mut Rig, display: u32) {
    let (conn, id, window) = in_use(rig, display);
    let output = rig.state.space.outputs().next().unwrap().clone();
    output.change_current_state(None, None, None, Some((3210, 0).into()));
    rig.state.space.map_output(&output, (3210, 0));
    crate::shell::fixup_windows(&mut rig.state.space, rig.state.pointer.current_location());
    rig.pump();
    let at = rig.state.space.element_location(&window).unwrap();
    assert!(at.x >= 3210, "the window was not brought onto the screen: {at:?}");
    let want = (at.x + window.deco_offset().x, at.y + window.deco_offset().y);
    assert!(rig.until(Duration::from_secs(10), |_| told(&conn, id) == want), "Xwayland :{display}: the program believes its window is at {:?}, not at {want:?}", told(&conn, id));
    let (x, y) = told(&conn, id);
    let menu = child(&conn, true, Some(id), None, (x as i16 + 10, y as i16 + 30), (120, 150));
    let menu = shown(rig, display, menu);
    let shown_at = rig.state.space.element_location(&menu).unwrap();
    let screen = rig.state.space.output_geometry(&output).unwrap();
    assert!(screen.contains(shown_at), "Xwayland :{display}: a menu put under its window is at {shown_at:?}, off the screen {screen:?}");
}

#[test]
fn an_older_program_on_the_desktops_xwayland_is_told_where_its_window_is_when_the_screens_move() {
    alone("rig::tests::older_popups::an_older_program_on_the_desktops_xwayland_is_told_where_its_window_is_when_the_screens_move", |dir| {
        let mut rig = Rig::new(dir);
        let desktop = started(&mut rig);
        told_after_the_screens_move(&mut rig, desktop);
    });
}

#[test]
fn an_older_program_in_a_box_is_told_where_its_window_is_when_the_screens_move() {
    alone("rig::tests::older_popups::an_older_program_in_a_box_is_told_where_its_window_is_when_the_screens_move", |dir| {
        let mut rig = Rig::new(dir);
        started(&mut rig);
        let (_held, own) = box_display(&mut rig, dir);
        told_after_the_screens_move(&mut rig, own);
    });
}

fn takes_a_press_after_the_screens_move(rig: &mut Rig, display: u32) {
    let (conn, _root, id) = open(display);
    conn.change_window_attributes(id, &ChangeWindowAttributesAux::new().event_mask(EventMask::BUTTON_PRESS)).unwrap();
    paint(&conn, id, (400, 300));
    let window = shown(rig, display, id);
    super::flush::screens(rig, 1.75, true);
    crate::shell::fixup_positions(&mut rig.state.space, rig.state.pointer.current_location());
    crate::shell::fixup_windows(&mut rig.state.space, rig.state.pointer.current_location());
    rig.pump();
    let frame = rig.state.space.element_geometry(&window).unwrap();
    let middle = (frame.loc.x + frame.size.w / 2, frame.loc.y + frame.size.h / 2);
    let (output, screen) = rig.state.space.outputs()
        .filter_map(|o| rig.state.space.output_geometry(o).map(|g| (o.clone(), g)))
        .find(|(_, g)| g.contains(smithay::utils::Point::from(middle)))
        .expect("the window is on a screen");
    assert!(rig.until(Duration::from_secs(5), |r| takes_presses(r, &window)), "the window never took presses, so the test proves nothing");
    rig.move_by_hand_on(&output.name(), f64::from(middle.0 - screen.loc.x) / f64::from(screen.size.w), f64::from(middle.1 - screen.loc.y) / f64::from(screen.size.h));
    rig.click_by_hand();
    let pressed = rig.until(Duration::from_secs(10), |_| {
        while let Some(event) = conn.poll_for_event().unwrap() {
            if matches!(event, Event::ButtonPress(_)) {
                return true;
            }
        }
        false
    });
    assert!(pressed, "Xwayland :{display}: a press on the program's window, on the screens laid out again, never reached it");
}

#[test]
fn an_older_program_on_the_desktops_xwayland_gets_a_press_when_the_screens_move() {
    alone("rig::tests::older_popups::an_older_program_on_the_desktops_xwayland_gets_a_press_when_the_screens_move", |dir| {
        let mut rig = Rig::new(dir);
        let desktop = started(&mut rig);
        takes_a_press_after_the_screens_move(&mut rig, desktop);
    });
}

#[test]
fn an_older_program_in_a_box_gets_a_press_when_the_screens_move() {
    alone("rig::tests::older_popups::an_older_program_in_a_box_gets_a_press_when_the_screens_move", |dir| {
        let mut rig = Rig::new(dir);
        started(&mut rig);
        let (_held, own) = box_display(&mut rig, dir);
        takes_a_press_after_the_screens_move(&mut rig, own);
    });
}

fn heard(conn: &RustConnection, owner: Window, menu: Window, seen: &mut (bool, u32, u32)) {
    while let Some(event) = conn.poll_for_event().unwrap() {
        match event {
            Event::FocusOut(e) if e.event == owner => seen.0 = true,
            Event::ButtonPress(e) if e.event == menu => seen.1 += 1,
            Event::ButtonRelease(e) if e.event == menu => seen.2 += 1,
            _ => {}
        }
    }
}

fn menu_press_keeps_the_keyboard(rig: &mut Rig, display: u32, other_connection: bool) {
    let (conn, id, window) = in_use(rig, display);
    let second = other_connection.then(|| x11rb::connect(Some(&format!(":{display}"))).unwrap().0);
    let on = second.as_ref().unwrap_or(&conn);
    conn.change_window_attributes(id, &ChangeWindowAttributesAux::new().event_mask(EventMask::FOCUS_CHANGE)).unwrap();
    conn.flush().unwrap();
    let menu_id = child(on, true, Some(id), None, (260, 200), (120, 150));
    on.change_window_attributes(menu_id, &ChangeWindowAttributesAux::new().event_mask(EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE)).unwrap();
    on.flush().unwrap();
    let menu = shown(rig, display, menu_id);
    assert!(rig.until(Duration::from_secs(5), |r| takes_presses(r, &menu)), "the menu never took presses, so the test proves nothing");
    assert!(window.0.x11_surface().unwrap().is_activated(), "Xwayland :{display}: showing a menu took the look of the keyboard from its window");
    let at = rig.state.space.element_geometry(&menu).unwrap();
    rig.move_by_hand(f64::from(at.loc.x + at.size.w / 2) / SCREEN.0, f64::from(at.loc.y + at.size.h / 2) / SCREEN.1);
    let mut seen = (false, 0, 0);
    heard(&conn, id, menu_id, &mut seen);
    seen = (false, 0, 0);
    rig.click_by_hand();
    let clicked = rig.until(Duration::from_secs(10), |_| {
        heard(&conn, id, menu_id, &mut seen);
        if let Some(second) = &second {
            heard(second, id, menu_id, &mut seen);
        }
        seen.1 == 1 && seen.2 == 1
    });
    assert!(clicked, "Xwayland :{display}: the press and release never both reached the menu: {seen:?}");
    assert!(!seen.0, "Xwayland :{display}: a press on a menu took the keyboard from the program's window");
    assert!(has_keys(rig, &window), "Xwayland :{display}: the keyboard moved to the menu");
    assert!(window.0.x11_surface().unwrap().is_activated(), "Xwayland :{display}: the window looks as if it lost the keyboard");
}

#[test]
fn a_press_on_an_older_programs_menu_leaves_the_keyboard_on_its_window() {
    alone("rig::tests::older_popups::a_press_on_an_older_programs_menu_leaves_the_keyboard_on_its_window", |dir| {
        let mut rig = Rig::new(dir);
        let desktop = started(&mut rig);
        let (_held, own) = box_display(&mut rig, dir);
        menu_press_keeps_the_keyboard(&mut rig, desktop, false);
        menu_press_keeps_the_keyboard(&mut rig, own, false);
        menu_press_keeps_the_keyboard(&mut rig, own, true);
    });
}

const GREEN: u32 = 0x0000_ff00;

fn green_child(c: &RustConnection, menu: bool, owner: Option<Window>, at: (i16, i16)) -> Window {
    let id = child(c, menu, owner, (!menu).then_some("_NET_WM_WINDOW_TYPE_DIALOG"), at, (120, 150));
    c.change_window_attributes(id, &ChangeWindowAttributesAux::new().event_mask(EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE)).unwrap();
    paint_in(c, id, (120, 150), GREEN);
    id
}

fn seen_on_screen(rig: &Rig, window: &WindowElement) -> bool {
    let at = rig.state.space.element_geometry(window).unwrap();
    rig.shot(&rig.output).at(at.loc.x + at.size.w / 2, at.loc.y + at.size.h / 2) == [0, 255, 0]
}

fn shows_and_is_pressed(rig: &mut Rig, on: &RustConnection, id: Window, window: &WindowElement, what: &str) {
    paint_in(on, id, (120, 150), GREEN);
    let ready = crate::games::until_drawn(rig, Duration::from_secs(5), |r| seen_on_screen(r, window) && takes_presses(r, window));
    assert!(ready, "{what}: shown {}, takes presses {}", seen_on_screen(rig, window), takes_presses(rig, window));
    let at = rig.state.space.element_geometry(window).unwrap();
    rig.move_by_hand(f64::from(at.loc.x + at.size.w / 2) / SCREEN.0, f64::from(at.loc.y + at.size.h / 2) / SCREEN.1);
    rig.click_by_hand();
    let mut seen = (false, 0, 0);
    let pressed = rig.until(Duration::from_secs(10), |_| {
        heard(on, 0, id, &mut seen);
        seen.1 == 1 && seen.2 == 1
    });
    assert!(pressed, "{what}: the press and release never reached it: {seen:?}");
}

fn times_drawn(rig: &Rig, window: &WindowElement) -> usize {
    let its = Id::from_wayland_resource(&*window.wl_surface().unwrap());
    let mut renderer = PixmanRenderer::new().unwrap();
    let (elements, _) = crate::render::output_elements(&rig.output, &rig.state.space, Vec::new(), &mut renderer, &rig.state.session_lock);
    elements.iter().filter(|e| *e.id() == its).count()
}

fn drawn_once_in_the_glide(rig: &Rig, window: &WindowElement, menu: &WindowElement) {
    let screen = rig.state.space.output_geometry(&rig.output).unwrap();
    crate::animate::reshaping(window, Area::new((200, 150).into(), (400, 300).into()), screen);
    let times = times_drawn(rig, menu);
    assert!(crate::animate::is_reshaping(window), "the window was not gliding, so the test proves nothing");
    assert_eq!(times, 1, "a menu was drawn {times} times while its window glided");
}

fn over_full_screen(rig: &mut Rig, display: u32, boxed: bool) {
    let (conn, id, window) = in_use(rig, display);
    let surface = window.wl_surface().unwrap().into_owned();
    rig.state.fullscreen_window(&surface, true);
    let filling = |r: &Rig| crate::shell::screen_filled_by(&r.state.space, &window).is_some();
    assert!(crate::games::until_drawn(rig, Duration::from_secs(10), |r| filling(r) && r.state.space.element_location(&window) == Some((0, 0).into()) && takes_presses(r, &window)), "the window never filled the screen");

    let menu_id = green_child(&conn, true, Some(id), (600, 400));
    let menu = shown(rig, display, menu_id);
    shows_and_is_pressed(rig, &conn, menu_id, &menu, &format!("a menu over a full screen on :{display}"));
    assert!(filling(rig) && has_keys(rig, &window), "a press on a menu ended the full screen or took the keyboard");
    drawn_once_in_the_glide(rig, &window, &menu);

    let (second, _) = x11rb::connect(Some(&format!(":{display}"))).unwrap();
    conn.unmap_window(menu_id).unwrap();
    conn.flush().unwrap();
    let other_id = green_child(&second, true, Some(id), (600, 400));
    let other = shown(rig, display, other_id);
    shows_and_is_pressed(rig, &second, other_id, &other, &format!("a second connection's menu on :{display}"));
    second.unmap_window(other_id).unwrap();
    second.flush().unwrap();

    let stray_id = green_child(&second, true, None, (600, 400));
    let stray = shown(rig, display, stray_id);
    crate::games::until_drawn(rig, Duration::from_secs(1), |r| seen_on_screen(r, &stray));
    assert_eq!(seen_on_screen(rig, &stray), boxed, "Xwayland :{display}: a window of no named owner over a full screen");
    second.unmap_window(stray_id).unwrap();
    second.flush().unwrap();

    let dialog_id = green_child(&conn, false, Some(id), (600, 400));
    let dialog = shown(rig, display, dialog_id);
    shows_and_is_pressed(rig, &conn, dialog_id, &dialog, &format!("a Save window over a full screen on :{display}"));
    assert!(has_keys(rig, &dialog), "the Save window did not get the keyboard");
    conn.unmap_window(dialog_id).unwrap();
    conn.flush().unwrap();
    assert!(rig.until(Duration::from_secs(10), |r| filling(r) && has_keys(r, &window)), "the window did not fill the screen again once its Save window closed");
}

#[test]
fn an_older_full_screen_programs_menus_and_save_window_show_and_take_presses_on_the_desktops_xwayland() {
    alone("rig::tests::older_popups::an_older_full_screen_programs_menus_and_save_window_show_and_take_presses_on_the_desktops_xwayland", |dir| {
        let mut rig = Rig::new(dir);
        let desktop = started(&mut rig);
        over_full_screen(&mut rig, desktop, false);
    });
}

#[test]
fn an_older_full_screen_programs_menus_and_save_window_show_and_take_presses_in_a_box() {
    alone("rig::tests::older_popups::an_older_full_screen_programs_menus_and_save_window_show_and_take_presses_in_a_box", |dir| {
        let mut rig = Rig::new(dir);
        started(&mut rig);
        let (_held, own) = box_display(&mut rig, dir);
        over_full_screen(&mut rig, own, true);
    });
}
