//! What a filling window's program left undrawn is drawn black, and a press there is the window's.

#[cfg(test)]
use crate::rig::*;
use wayland_protocols::xdg::decoration::zv1::client::zxdg_toplevel_decoration_v1::Mode;
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1::KeyboardInteractivity;

const SHORT: i32 = 20;

#[test]
fn a_press_on_the_black_a_program_left_undrawn_never_reaches_what_is_behind() {
    alone("rig::tests::undrawn_press::a_press_on_the_black_a_program_left_undrawn_never_reaches_what_is_behind", |dir| {
        for mode in [Mode::ServerSide, Mode::ClientSide] {
            let mut rig = Rig::new(dir);
            let (wide, tall) = rig.screen_size();
            let (desktop, back, front) = (rig.join(ClientState::default()), rig.join(ClientState::default()), rig.join(ClientState::default()));
            rig.panel_sized(desktop, "wallpaper", On::Background, wide, tall, KeyboardInteractivity::None);
            let behind = rig.window_first_drawn(back, false, (wide, tall));
            let behind = rig.state.window_for_surface(&rig.server_side(back, &behind)).expect("the window behind");
            rig.state.space.map_element(behind.clone(), (0, 0), true);
            let (surface, _top, window) = super::moving::opened(&mut rig, front, None, mode);
            rig.state.maximize(&window);
            rig.pump();
            let told = window.0.toplevel().expect("a toplevel").with_pending_state(|s| s.size).expect("a size told");
            rig.show(front, &surface, told.w - SHORT, told.h - SHORT);
            rig.state.focus_window(&window);
            rig.pump();
            let inset = f64::from(SHORT / 2);
            let press = |rig: &mut Rig, when: &str| {
                for (x, y) in [(f64::from(wide) - inset, 400.0), (600.0, f64::from(tall) - inset)] {
                    rig.move_by_hand(x / f64::from(wide), y / f64::from(tall));
                    rig.click_by_hand();
                    assert!(rig.clicked(back).is_empty() && rig.clicked(desktop).is_empty(), "{mode:?}, {when}: a press on the black at ({x}, {y}) went through the window");
                    assert_eq!(rig.state.focused_window().as_ref(), Some(&window), "{mode:?}, {when}: a press on the black at ({x}, {y}) took the keyboard from its window");
                }
            };
            press(&mut rig, "over a window");
            rig.state.space.unmap_elem(&behind);
            press(&mut rig, "over the desktop");
            rig.move_by_hand(0.5, 0.5);
            rig.click_by_hand();
            assert_eq!(rig.clicked(front).len(), 1, "{mode:?}: a press on what the program drew did not reach it");
        }
    });
}
