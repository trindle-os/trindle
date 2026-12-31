//! Super held with a button over a window.

#[cfg(test)]
use crate::rig::*;

use smithay::utils::{Logical, Point};

use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1::KeyboardInteractivity;
use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;
use super::older_move::{box_display, open, shown, started};
use crate::shell::WindowElement;

const SUPER: u32 = 125;
const BTN_RIGHT: u32 = 0x111;

fn with_shipped_shortcuts(rig: &mut Rig) {
    let mut shipped = crate::config::Config::default();
    shipped.read_rc(include_str!("../../../../config/desktop/shortcuts.xml"));
    rig.state.config.keybinds = shipped.keybinds;
    rig.state.config.window_drags = shipped.window_drags;
}

fn to_screen(at: Point<f64, Logical>) -> (f64, f64) {
    (at.x / 1280.0, at.y / 800.0)
}

fn super_drag(rig: &mut Rig, button: u32, from: Point<f64, Logical>) {
    let (x, y) = to_screen(from);
    rig.move_by_hand(x, y);
    rig.key_by_hand_only(SUPER, true);
    rig.button_by_hand_only(button, true);
    for step in 1..=10 {
        let f = step as f64 / 10.0;
        let (x, y) = to_screen(from + Point::from((150.0 * f, 100.0 * f)));
        rig.move_by_hand(x, y);
    }
    rig.button_by_hand_only(button, false);
    rig.key_by_hand_only(SUPER, false);
    rig.pump();
}

fn placed(rig: &mut Rig, window: &WindowElement) -> (Point<i32, Logical>, Point<f64, Logical>) {
    rig.state.space.map_element(window.clone(), (200, 150), true);
    rig.pump();
    let at = rig.state.space.element_location(window).unwrap();
    (at, (at + window.deco_offset()).to_f64() + Point::from((60.0, 60.0)))
}

#[test]
fn super_and_the_left_button_move_a_wayland_window_and_open_no_ring() {
    alone("rig::tests::held_drag::super_and_the_left_button_move_a_wayland_window_and_open_no_ring", |dir| {
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        rig.key_by_hand(SUPER);
        assert_eq!(rig.ran(), 1, "a Super tap on its own did not open the ring");
        let who = rig.join(ClientState::default());
        let (surface, _top) = rig.window_and_top(who, (400, 300));
        let window = rig.state.window_for_surface(&rig.server_side(who, &surface)).expect("the window");
        let (from, grip) = placed(&mut rig, &window);
        super_drag(&mut rig, BTN_LEFT, grip);
        assert_eq!(rig.state.space.element_location(&window).unwrap() - from, Point::from((150, 100)), "Super and a drag did not move the window");
        assert!(rig.clicked(who).is_empty(), "the program was sent the press that took hold of its window");
        assert_eq!(rig.ran(), 1, "a Super held for a drag opened the ring as it came up");
        let moved = rig.state.space.element_location(&window);
        rig.state.lock_for_rig();
        super_drag(&mut rig, BTN_LEFT, grip + Point::from((150.0, 100.0)));
        assert_eq!(rig.state.space.element_location(&window), moved, "a window was moved at the lock screen");
    });
}

fn takes_hold(rig: &mut Rig, button: u32, at: Point<f64, Logical>) -> bool {
    let (x, y) = to_screen(at);
    rig.move_by_hand(x, y);
    rig.key_by_hand_only(SUPER, true);
    rig.button_by_hand_only(button, true);
    let held = rig.state.pointer.is_grabbed() && rig.state.pointer.current_focus().is_none();
    rig.button_by_hand_only(button, false);
    rig.key_by_hand_only(SUPER, false);
    rig.pump();
    held
}

fn window_at(rig: &mut Rig, who: usize, at: (i32, i32)) -> (WlSurface, XdgToplevel, WindowElement, Point<f64, Logical>) {
    let (surface, top) = rig.window_and_top(who, (400, 300));
    let window = rig.state.window_for_surface(&rig.server_side(who, &surface)).expect("the window");
    rig.state.space.map_element(window.clone(), at, true);
    rig.pump();
    let inside = (at.0 as f64 + 60.0, at.1 as f64 + 60.0).into();
    (surface, top, window, inside)
}

#[test]
fn super_and_a_drag_leave_a_window_that_keeps_the_shortcuts_alone() {
    alone("rig::tests::held_drag::super_and_a_drag_leave_a_window_that_keeps_the_shortcuts_alone", |dir| {
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        let who = rig.join(ClientState::default());
        let (surface, _top, window, inside) = window_at(&mut rig, who, (200, 150));
        assert!(takes_hold(&mut rig, BTN_LEFT, inside), "the control: an ordinary window was not taken hold of, so the rest proves nothing");
        rig.state.focus_window(&window);
        rig.keep_shortcuts(who, &surface);
        assert!(rig.state.shortcuts_kept(), "the window did not keep its shortcuts");
        assert!(!takes_hold(&mut rig, BTN_LEFT, inside), "a window that keeps the shortcuts was taken hold of");
        assert!(!takes_hold(&mut rig, BTN_RIGHT, inside), "a window that keeps the shortcuts was resized");
        assert!(!rig.clicked(who).is_empty(), "the program was not given its press");
    });
}

#[test]
fn super_and_a_drag_take_nothing_under_a_panel() {
    alone("rig::tests::held_drag::super_and_a_drag_take_nothing_under_a_panel", |dir| {
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        let who = rig.join(ClientState::default());
        let (_surface, _top, _window, _) = window_at(&mut rig, who, (400, 350));
        let (above, under) = (Point::from((420.0, 600.0)), Point::from((640.0, 450.0)));
        let panel = rig.join(ClientState::default());
        // 300 by 200 in the middle of the screen, over the top of the window.
        let _ = rig.panel_sized(panel, "rig-panel", On::Top, 300, 200, KeyboardInteractivity::None);
        assert!(rig.state.space.element_under(under).is_some(), "no window is under the panel, so the test proves nothing");
        assert!(!takes_hold(&mut rig, BTN_LEFT, under), "a window under a panel was taken hold of");
        assert!(takes_hold(&mut rig, BTN_LEFT, above), "the control: the window beside the panel was not taken hold of");
        let overlay = rig.join(ClientState::default());
        let _ = rig.panel_sized(overlay, "rig-overlay", On::Overlay, 300, 200, KeyboardInteractivity::None);
        assert!(!takes_hold(&mut rig, BTN_RIGHT, under), "a window under an overlay was resized");
    });
}

#[test]
fn super_and_the_right_button_resize_only_a_window_that_can_be_resized() {
    alone("rig::tests::held_drag::super_and_the_right_button_resize_only_a_window_that_can_be_resized", |dir| {
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        let who = rig.join(ClientState::default());
        let (surface, top, window, inside) = window_at(&mut rig, who, (200, 150));
        let corner = inside + Point::from((250.0, 150.0));
        assert!(takes_hold(&mut rig, BTN_RIGHT, corner), "the control: an ordinary window was not resized");
        top.set_min_size(400, 300);
        top.set_max_size(400, 300);
        surface.commit();
        rig.pump();
        assert!(!takes_hold(&mut rig, BTN_RIGHT, corner), "a window fixed in size was resized");
        assert!(rig.clicked(who).contains(&BTN_RIGHT), "the program was not given the press of the window it could not resize");
        top.set_min_size(0, 0);
        top.set_max_size(0, 0);
        surface.commit();
        top.set_maximized();
        rig.pump();
        assert!(window.is_maximized(), "the window was not maximised, so the rest proves nothing");
        let middle = (200.0, 200.0).into();
        assert!(!takes_hold(&mut rig, BTN_RIGHT, middle), "a maximised window was resized");
    });
}

#[test]
fn super_and_a_drag_take_nothing_at_the_ring_edge() {
    alone("rig::tests::held_drag::super_and_a_drag_take_nothing_at_the_ring_edge", |dir| {
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        let who = rig.join(ClientState::default());
        let (_surface, _top, _window, inside) = window_at(&mut rig, who, (0, 150));
        let edge = Point::from((0.0, inside.y));
        assert!(rig.state.at_ring_edge(edge), "the point is not at the ring's edge, so the rest proves nothing");
        assert!(!takes_hold(&mut rig, BTN_LEFT, edge), "a window was taken hold of at the ring's edge");
        assert!(takes_hold(&mut rig, BTN_LEFT, inside), "the control: the window was not taken hold of away from the edge");
    });
}

#[test]
fn the_wheel_in_the_middle_of_a_super_drag_steps_no_desktop() {
    alone("rig::tests::held_drag::the_wheel_in_the_middle_of_a_super_drag_steps_no_desktop", |dir| {
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        rig.state.set_workspace_count(3);
        let who = rig.join(ClientState::default());
        let (surface, _top) = rig.window_and_top(who, (400, 300));
        let window = rig.state.window_for_surface(&rig.server_side(who, &surface)).expect("the window");
        let (from, grip) = placed(&mut rig, &window);
        let (x, y) = to_screen(grip);
        rig.move_by_hand(x, y);
        rig.key_by_hand_only(SUPER, true);
        rig.button_by_hand_only(BTN_LEFT, true);
        let (x, y) = to_screen(grip + Point::from((50.0, 50.0)));
        rig.move_by_hand(x, y);
        rig.scroll_by_hand_toward(true);
        assert_eq!(rig.state.active_workspace, 0, "the wheel stepped the desktop while a window was held");
        assert!(rig.state.space.elements().any(|w| *w == window), "the window was taken off the screen while held");
        rig.button_by_hand_only(BTN_LEFT, false);
        rig.key_by_hand_only(SUPER, false);
        rig.pump();
        assert_eq!(rig.state.space.element_location(&window).unwrap() - from, Point::from((50, 50)));
    });
}

#[test]
fn a_resize_that_cannot_start_says_so() {
    alone("rig::tests::held_drag::a_resize_that_cannot_start_says_so", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let (surface, _top) = rig.window_and_top(who, (400, 300));
        let window = rig.state.window_for_surface(&rig.server_side(who, &surface)).expect("the window");
        let start = || smithay::input::pointer::GrabStartData { focus: None, button: BTN_RIGHT, location: (300.0, 300.0).into() };
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        rig.state.space.unmap_elem(&window);
        assert!(!rig.state.start_pointer_resize(window.clone(), crate::shell::ResizeEdge::RIGHT, start(), serial), "a window off the screen began a resize");
        assert!(!rig.state.pointer.is_grabbed(), "a resize that did not begin took hold of the pointer");
        rig.state.space.map_element(window.clone(), (200, 150), true);
        assert!(rig.state.start_pointer_resize(window, crate::shell::ResizeEdge::RIGHT, start(), serial));
        assert!(rig.state.pointer.is_grabbed());
    });
}

#[test]
fn the_nearest_corner_counts_the_title_bar() {
    alone("rig::tests::held_drag::the_nearest_corner_counts_the_title_bar", |dir| {
        use wayland_protocols::xdg::decoration::zv1::client::zxdg_toplevel_decoration_v1::Mode;
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        let who = rig.join(ClientState::default());
        let (_surface, _top, window) = super::moving::opened(&mut rig, who, None, Mode::ServerSide);
        let (at, _grip) = placed(&mut rig, &window);
        let frame = smithay::utils::Rectangle::new(at, smithay::desktop::space::SpaceElement::geometry(&window).size).to_f64();
        let mid = frame.loc + frame.size.downscale(2.0).to_point();
        for (dy, want) in [(-3.0, crate::shell::ResizeEdge::TOP), (3.0, crate::shell::ResizeEdge::BOTTOM)] {
            let (x, y) = to_screen(Point::from((mid.x + 60.0, mid.y + dy)));
            rig.move_by_hand(x, y);
            rig.key_by_hand_only(SUPER, true);
            rig.button_by_hand_only(BTN_RIGHT, true);
            let corner = want | crate::shell::ResizeEdge::RIGHT;
            assert_eq!(rig.state.cursor_status, smithay::input::pointer::CursorImageStatus::Named(corner.cursor()), "{dy}: the corner was not the nearest");
            rig.button_by_hand_only(BTN_RIGHT, false);
            rig.key_by_hand_only(SUPER, false);
        }
    });
}

#[test]
fn boxed_super_drags() {
    alone("rig::tests::held_drag::boxed_super_drags", |dir| {
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        started(&mut rig);
        let (_held, own) = box_display(&mut rig, dir);
        let (_conn, _root, id) = open(own);
        let window = shown(&mut rig, own, id);
        let (from, grip) = placed(&mut rig, &window);
        super_drag(&mut rig, BTN_LEFT, grip);
        let moved = rig.state.space.element_location(&window).unwrap();
        assert_eq!(moved - from, Point::from((150, 100)), "Super and a drag did not move the older window");
        let x11 = window.0.x11_surface().unwrap().clone();
        let size = x11.geometry().size;
        let content = (moved + window.deco_offset()).to_f64();
        let corner = content + Point::from((size.w as f64 - 30.0, size.h as f64 - 30.0));
        super_drag(&mut rig, BTN_RIGHT, corner);
        let grown = x11.geometry().size;
        assert_eq!((grown.w - size.w, grown.h - size.h), (150, 100), "Super and a right drag did not resize from the corner");
        assert_eq!(rig.state.space.element_location(&window), Some(moved), "a resize from the bottom right moved the window");
    });
}

#[test]
fn super_and_a_drag_leave_an_older_programs_menu_alone() {
    alone("rig::tests::held_drag::super_and_a_drag_leave_an_older_programs_menu_alone", |dir| {
        use x11rb::connection::Connection as _;
        use x11rb::protocol::xproto::{ConnectionExt as _, CreateWindowAux, WindowClass};
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        let display = started(&mut rig);
        let (conn, screen) = x11rb::connect(Some(&format!(":{display}"))).unwrap();
        let (root, id) = (conn.setup().roots[screen].root, conn.generate_id().unwrap());
        conn.create_window(x11rb::COPY_DEPTH_FROM_PARENT, id, root, 0, 0, 400, 300, 0, WindowClass::INPUT_OUTPUT, 0,
            &CreateWindowAux::new().override_redirect(1)).unwrap();
        conn.map_window(id).unwrap();
        let gc = conn.generate_id().unwrap();
        conn.create_gc(gc, id, &x11rb::protocol::xproto::CreateGCAux::new().foreground(0x00ff_00ff)).unwrap();
        conn.poly_fill_rectangle(id, gc, &[x11rb::protocol::xproto::Rectangle { x: 0, y: 0, width: 400, height: 300 }]).unwrap();
        conn.flush().unwrap();
        let menu = shown(&mut rig, display, id);
        assert!(menu.0.x11_surface().is_some_and(|x| x.is_override_redirect()), "the window is not a menu, so the test proves nothing");
        let (at, inside) = placed(&mut rig, &menu);
        assert!(rig.until(std::time::Duration::from_secs(10), |r| r.state.space.element_under(inside).is_some()), "the menu is not under the pointer, so the test proves nothing");
        let size = menu.0.x11_surface().unwrap().geometry().size;
        super_drag(&mut rig, BTN_LEFT, inside);
        assert_eq!(rig.state.space.element_location(&menu), Some(at), "a menu was moved");
        super_drag(&mut rig, BTN_RIGHT, inside + Point::from((250.0, 150.0)));
        assert_eq!(menu.0.x11_surface().unwrap().geometry().size, size, "a menu was resized");
    });
}

#[test]
fn super_and_a_drag_hold_nothing_over_full_screen() {
    alone("rig::tests::held_drag::super_and_a_drag_hold_nothing_over_full_screen", |dir| {
        let mut rig = Rig::new(dir);
        with_shipped_shortcuts(&mut rig);
        let who = rig.join(ClientState::default());
        let surface = rig.window(who, true);
        let window = rig.state.window_for_surface(&rig.server_side(who, &surface)).expect("the window");
        let at = rig.state.space.element_location(&window).unwrap();
        assert!(!takes_hold(&mut rig, BTN_LEFT, (640.0, 400.0).into()), "a full-screen window was taken hold of to move");
        assert!(!takes_hold(&mut rig, BTN_RIGHT, (640.0, 400.0).into()), "a full-screen window was taken hold of to resize");
        super_drag(&mut rig, BTN_LEFT, (640.0, 400.0).into());
        assert_eq!(rig.state.space.element_location(&window), Some(at), "a full-screen window was moved");
        assert!(window.is_fullscreen(), "the window left full screen");
        assert!(!rig.clicked(who).is_empty(), "the full-screen window was not given its click");
    });
}

#[test]
fn a_resize_that_cannot_start_does_not_bring_the_window_forward() {
    alone("rig::tests::held_drag::a_resize_that_cannot_start_does_not_bring_the_window_forward", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let (surface, _top) = rig.window_and_top(who, (400, 300));
        let server = rig.server_side(who, &surface);
        let window = rig.state.window_for_surface(&server).expect("the window");
        rig.state.space.map_element(window.clone(), (200, 150), true);
        rig.pump();
        rig.state.ask_attention(&server);
        assert!(crate::panel::asked_attention(&window), "the window did not ask, so the test proves nothing");
        let loc = rig.state.space.element_location(&window).unwrap();
        rig.state.space.unmap_elem(&window);
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        assert!(!rig.state.take_hold(window.clone(), loc, true, BTN_RIGHT, serial), "a window off the screen was resized");
        assert!(crate::panel::asked_attention(&window), "a resize that could not start still brought the window forward");
        rig.state.space.map_element(window.clone(), (200, 150), true);
        assert!(rig.state.take_hold(window.clone(), loc, true, BTN_RIGHT, serial));
        assert!(!crate::panel::asked_attention(&window), "a held window was not brought forward");
    });
}
