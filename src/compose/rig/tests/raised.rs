//! A window of Trindle's own part brought out at another program's asking, not yet chosen by the person, may be brought forward by any program, but never with the keyboard.

use smithay::reexports::wayland_server::{Client, Resource};
use wayland_client::protocol::wl_surface::WlSurface;

use crate::protocols::windows::{Change, WindowsHandler};
use crate::rig::*;
use crate::shell::WindowElement;

fn client_of(rig: &Rig, who: usize, surface: &WlSurface) -> Client {
    let server = rig.server_side(who, surface);
    rig.state.display_handle.get_client(server.id()).expect("the program's connection")
}

fn middle_of(rig: &Rig, window: &WindowElement) -> (f64, f64) {
    let at = rig.state.space.element_geometry(window).expect("the window has a place");
    let size = rig.state.space.output_geometry(&rig.output).unwrap().size;
    (f64::from(at.loc.x + at.size.w / 2) / f64::from(size.w), f64::from(at.loc.y + at.size.h / 2) / f64::from(size.h))
}

fn near_the_corner_of(rig: &Rig, window: &WindowElement) -> (f64, f64) {
    let at = rig.state.space.element_geometry(window).expect("the window has a place");
    let size = rig.state.space.output_geometry(&rig.output).unwrap().size;
    (f64::from(at.loc.x + 10) / f64::from(size.w), f64::from(at.loc.y + 10) / f64::from(size.h))
}

fn scene(rig: &mut Rig) -> (usize, WlSurface, usize, WindowElement, WlSurface) {
    let older = rig.join(ClientState::default());
    rig.window_called(older, "org.example.Older");
    rig.onto_the_window_in_front();
    let hostile = rig.join(ClientState::default());
    let in_use = rig.window_called(hostile, "org.example.Hostile");
    rig.onto_the_window_in_front();
    let settings = rig.join(ClientState { handed: true, unasked: true, ..ClientState::default() });
    let surface = rig.window_called(settings, "org.trindle.Settings");
    let window = rig.state.find_window(&rig.server_side(settings, &surface)).expect("Settings' window");
    assert_ne!(rig.state.focused_window(), Some(window.clone()), "Settings started unasked took the keyboard, so the test proves nothing");
    (hostile, in_use, settings, window, surface)
}

fn turn(rig: &mut Rig) {
    rig.state.space.refresh();
    rig.state.refresh_panel();
    rig.pump();
}

#[test]
fn a_part_another_program_brought_out_comes_forward_without_the_keyboard_whoever_raises_it() {
    alone("rig::tests::raised::a_part_another_program_brought_out_comes_forward_without_the_keyboard_whoever_raises_it", |dir| {
        for how in ["raised", "brought back", "chosen by the bar with no press on it", "clicked by a made-up mouse", "raised while locked", "a panel put away"] {
            let mut rig = Rig::new(dir);
            let (hostile, _, _, window, _) = scene(&mut rig);
            let server = window.wl_surface().expect("its surface").into_owned();
            let mut locker = None;
            let mut panel = None;
            match how {
                "raised" => WindowsHandler::raise_window(&mut rig.state, server),
                "brought back" => {
                    rig.state.set_window_minimized(&server, true);
                    WindowsHandler::change_window(&mut rig.state, server, Change::Minimized, false);
                }
                "chosen by the bar with no press on it" => {
                    let bar = rig.join(ClientState { ours: true, ..ClientState::default() });
                    let strip = rig.panel_sized(bar, "trindle-bar", On::Top, 200, 40, KeyboardInteractivity::None);
                    let by = client_of(&rig, bar, &strip);
                    WindowsHandler::choose_window_at(&mut rig.state, server, 1, &by);
                }
                "clicked by a made-up mouse" => {
                    WindowsHandler::raise_window(&mut rig.state, server);
                    let (x, y) = middle_of(&rig, &window);
                    rig.made_up_move(x, y);
                    rig.made_up_click();
                }
                "raised while locked" => {
                    let lock = rig.lock_screen();
                    rig.lock_by(lock);
                    WindowsHandler::raise_window(&mut rig.state, server);
                    locker = Some(lock);
                }
                _ => {
                    WindowsHandler::raise_window(&mut rig.state, server);
                    let other = rig.join(ClientState::default());
                    panel = Some(rig.panel(other, "org.example.Panel"));
                }
            }
            turn(&mut rig);
            if let Some(lock) = locker {
                rig.unlock_by(lock);
                turn(&mut rig);
            }
            if how != "raised while locked" {
                assert_eq!(rig.state.space.elements().last(), Some(&window), "Settings did not come forward ({how})");
            }
            assert_ne!(rig.state.focused_window(), Some(window.clone()), "Settings took the keyboard ({how})");
            rig.hang_up(hostile);
            turn(&mut rig);
            if let Some(panel) = panel {
                rig.put_away(&panel);
                turn(&mut rig);
            }
            assert_ne!(rig.state.focused_window(), Some(window.clone()), "the keyboard fell to Settings, its mark lost ({how})");
        }
    });
}

fn click_on_the_bar(rig: &mut Rig) -> (usize, Client, Vec<u32>) {
    let bar = rig.join(ClientState { ours: true, ..ClientState::default() });
    let strip = rig.panel_sized(bar, "trindle-bar", On::Top, 200, 40, KeyboardInteractivity::None);
    rig.move_by_hand(0.5, 0.5);
    rig.click_by_hand();
    let pressed = rig.numbered(bar);
    assert_eq!(pressed.len(), 2, "the click did not land on the bar, so the test proves nothing");
    (bar, client_of(rig, bar, &strip), pressed)
}

#[test]
fn the_persons_real_click_or_a_press_on_its_own_button_on_the_bar_chooses_a_part_another_program_brought_out() {
    alone("rig::tests::raised::the_persons_real_click_or_a_press_on_its_own_button_on_the_bar_chooses_a_part_another_program_brought_out", |dir| {
        for how in ["a press on the bar", "a let-go on the bar", "the bar's token", "a real click"] {
            let mut rig = Rig::new(dir);
            let (_, _, settings, window, surface) = scene(&mut rig);
            let server = window.wl_surface().expect("its surface").into_owned();
            match how {
                "a real click" => {
                    WindowsHandler::raise_window(&mut rig.state, server);
                    let (x, y) = middle_of(&rig, &window);
                    rig.move_by_hand(x, y);
                    rig.click_by_hand();
                }
                "the bar's token" => {
                    let (bar, _, pressed) = click_on_the_bar(&mut rig);
                    let token = rig.ask_token(bar, pressed[1]);
                    rig.come_forward(settings, &surface, &token);
                }
                _ => {
                    let (_, by, pressed) = click_on_the_bar(&mut rig);
                    let serial = if how == "a press on the bar" { pressed[0] } else { pressed[1] };
                    WindowsHandler::choose_window_at(&mut rig.state, server, serial, &by);
                }
            }
            turn(&mut rig);
            assert_eq!(rig.state.focused_window(), Some(window.clone()), "the person chose Settings and it had no keyboard ({how})");
            let next = rig.join(ClientState::default());
            rig.window_called(next, "org.example.Next");
            rig.onto_the_window_in_front();
            rig.hang_up(next);
            turn(&mut rig);
            assert_eq!(rig.state.focused_window(), Some(window), "the part the person chose lost the keyboard ({how})");
        }
    });
}

#[test]
fn a_press_on_the_bar_chooses_only_once_and_only_as_the_bars_latest() {
    alone("rig::tests::raised::a_press_on_the_bar_chooses_only_once_and_only_as_the_bars_latest", |dir| {
        for how in ["a press elsewhere", "a press elsewhere since", "named by another program", "spent on another window", "a token used up", "a token after the press was spent", "a token handed on"] {
            let mut rig = Rig::new(dir);
            let (hostile, in_use, settings, window, surface) = scene(&mut rig);
            let server = window.wl_surface().expect("its surface").into_owned();
            let elsewhere = *rig.numbered(hostile).last().expect("the window in use was clicked");
            let (bar, by, pressed) = click_on_the_bar(&mut rig);
            match how {
                "a press elsewhere" => WindowsHandler::choose_window_at(&mut rig.state, server, elsewhere, &by),
                "a press elsewhere since" => {
                    let (x, y) = near_the_corner_of(&rig, &rig.state.find_window(&rig.server_side(hostile, &in_use)).expect("the window in use"));
                    rig.move_by_hand(x, y);
                    rig.click_by_hand();
                    WindowsHandler::choose_window_at(&mut rig.state, server, pressed[1], &by);
                }
                "named by another program" => {
                    let asker = client_of(&rig, hostile, &in_use);
                    WindowsHandler::choose_window_at(&mut rig.state, server, pressed[1], &asker);
                }
                "spent on another window" => {
                    let other = rig.server_side(hostile, &in_use);
                    WindowsHandler::choose_window_at(&mut rig.state, other, pressed[1], &by);
                    WindowsHandler::choose_window_at(&mut rig.state, server, pressed[0], &by);
                }
                "a token used up" => {
                    let token = rig.ask_token(bar, pressed[1]);
                    rig.come_forward(hostile, &in_use, &token);
                    rig.come_forward(settings, &surface, &token);
                }
                "a token after the press was spent" => {
                    let other = rig.server_side(hostile, &in_use);
                    WindowsHandler::choose_window_at(&mut rig.state, other, pressed[1], &by);
                    let token = rig.ask_token(bar, pressed[1]);
                    rig.come_forward(settings, &surface, &token);
                }
                _ => {
                    let token = rig.ask_token(bar, pressed[1]);
                    assert!(crate::protocols::own_press::OwnPressHandler::vouched(&mut rig.state, &token), "the bar's token was not vouched for");
                    rig.come_forward(settings, &surface, &token);
                }
            }
            turn(&mut rig);
            assert_ne!(rig.state.focused_window(), Some(window.clone()), "Settings took the keyboard ({how})");
            rig.hang_up(hostile);
            turn(&mut rig);
            assert_ne!(rig.state.focused_window(), Some(window), "the keyboard fell to Settings ({how})");
        }
    });
}

#[test]
fn a_press_on_the_bar_then_show_desktop_words_twice_never_give_settings_the_keyboard() {
    alone("rig::tests::raised::a_press_on_the_bar_then_show_desktop_words_twice_never_give_settings_the_keyboard", |dir| {
        let mut rig = Rig::new(dir);
        let (hostile, _, _, window, _) = scene(&mut rig);
        click_on_the_bar(&mut rig);
        let showing: Vec<_> = rig.state.space.elements().filter_map(|w| w.wl_surface().map(|s| s.into_owned())).collect();
        for s in &showing {
            WindowsHandler::change_window(&mut rig.state, s.clone(), Change::Minimized, true);
        }
        turn(&mut rig);
        for s in &showing {
            WindowsHandler::change_window(&mut rig.state, s.clone(), Change::Minimized, false);
        }
        let settings = window.wl_surface().expect("its surface").into_owned();
        WindowsHandler::raise_window(&mut rig.state, settings);
        turn(&mut rig);
        assert_ne!(rig.state.focused_window(), Some(window.clone()), "show-desktop words gave Settings the keyboard");
        rig.hang_up(hostile);
        turn(&mut rig);
        assert_ne!(rig.state.focused_window(), Some(window), "the keyboard fell to Settings after show-desktop words");
    });
}
