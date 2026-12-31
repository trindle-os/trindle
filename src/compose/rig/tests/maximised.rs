// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! A maximised window fills the whole free room of its screen, at any scale and beside other screens.
// The source guards read what comes before this attribute as the live code.

#[cfg(test)]
use smithay::{desktop::layer_map_for_output, output::{Mode, Output, Scale}, utils::{Logical, Rectangle}};
use crate::rig::*;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;

const LAPTOP: (i32, i32) = (2256, 1504);

fn make_laptop(rig: &mut Rig, output: &Output, x: i32) {
    let mode = Mode { size: LAPTOP.into(), refresh: 60_000 };
    output.change_current_state(Some(mode), None, Some(Scale::Fractional(1.75)), Some((x, 0).into()));
    output.set_preferred(mode);
    rig.state.space.map_output(output, (x, 0));
}

fn free_room(rig: &Rig, output: &Output) -> Rectangle<i32, Logical> {
    let geo = rig.state.space.output_geometry(output).expect("on the space");
    let zone = layer_map_for_output(output).non_exclusive_zone();
    Rectangle::new(geo.loc + zone.loc, zone.size)
}

fn maximised(rig: &mut Rig, who: usize, page: &WlSurface, top: &XdgToplevel, drawn: Option<(i32, i32)>) -> ((i32, i32), Rectangle<i32, Logical>) {
    let window = rig.state.window_for_surface(&rig.server_side(who, page)).expect("the window");
    let toplevel = window.0.toplevel().expect("a toplevel").clone();
    top.set_maximized();
    rig.pump();
    let told = toplevel.with_pending_state(|s| s.size).expect("the maximised size");
    if let Some((w, h)) = drawn {
        rig.show(who, page, w, h);
    }
    rig.show(who, page, told.w, told.h);
    ((told.w, told.h), rig.state.space.element_geometry(&window).expect("placed"))
}

fn fills(rig: &Rig, output: &Output, told: (i32, i32), frame: Rectangle<i32, Logical>) {
    let zone = free_room(rig, output);
    assert_eq!(told, (zone.size.w, zone.size.h), "the maximise size is not the free room {zone:?}");
    assert_eq!(frame, zone, "the maximised frame does not fill the free room");
}

#[test]
fn a_fractional_screen_maximises_to_its_whole_free_room() {
    alone("rig::tests::maximised::a_fractional_screen_maximises_to_its_whole_free_room", |dir| {
        let mut rig = Rig::new(dir);
        let output = rig.output.clone();
        make_laptop(&mut rig, &output, 0);
        let who = rig.join(ClientState::default());
        let (page, top) = rig.window_and_top(who, (600, 400));
        rig.keyboard_panel(who, 48);
        let screen = rig.state.space.output_geometry(&output).expect("on the space");
        assert_eq!(screen.size.w, (LAPTOP.0 as f64 / 1.75).ceil() as i32, "the screen is not 2256 over 1.75 wide: {screen:?}");
        let (told, frame) = maximised(&mut rig, who, &page, &top, None);
        fills(&rig, &output, told, frame);
        assert!(told.1 >= screen.size.h - 49 && told.1 < screen.size.h - 47, "the bar did not take its height: {told:?} of {screen:?}");
    });
}

fn beside_a_monitor(name: &str, laptop_at: i32, window_at: i32, on_monitor: bool) {
    alone(name, |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let laptop = rig.output.clone();
        make_laptop(&mut rig, &laptop, laptop_at);
        let monitor = rig.screen_made("monitor", "test", "", 0);
        let mode = Mode { size: (1920, 1080).into(), refresh: 60_000 };
        monitor.change_current_state(Some(mode), None, Some(Scale::Integer(1)), Some((0, 0).into()));
        monitor.set_preferred(mode);
        rig.state.space.map_output(&monitor, (0, 0));
        rig.state.refresh_screens();
        rig.pump();
        let (page, top) = rig.window_and_top(who, (600, 400));
        let window = rig.state.window_for_surface(&rig.server_side(who, &page)).expect("the window");
        rig.state.space.map_element(window, (window_at, 100), true);
        rig.pump();
        rig.keyboard_panel(who, 48);
        let (told, frame) = maximised(&mut rig, who, &page, &top, None);
        fills(&rig, if on_monitor { &monitor } else { &laptop }, told, frame);
    });
}

fn on_the_laptop_beside_a_monitor(name: &str, laptop_at: i32, window_at: i32) {
    beside_a_monitor(name, laptop_at, window_at, false);
}

#[test]
fn a_window_mostly_on_the_monitor_maximises_there() {
    beside_a_monitor("rig::tests::maximised::a_window_mostly_on_the_monitor_maximises_there", 1920, 1500, true);
}

#[test]
fn a_window_split_evenly_between_screens_maximises_on_the_first() {
    on_the_laptop_beside_a_monitor("rig::tests::maximised::a_window_split_evenly_between_screens_maximises_on_the_first", 1920, 1620);
}

#[test]
fn a_laptop_screen_beside_a_monitor_maximises_to_its_whole_free_room() {
    on_the_laptop_beside_a_monitor("rig::tests::maximised::a_laptop_screen_beside_a_monitor_maximises_to_its_whole_free_room", 1920, 2020);
}

#[test]
fn a_window_half_off_the_laptop_screen_maximises_to_its_whole_free_room() {
    on_the_laptop_beside_a_monitor("rig::tests::maximised::a_window_half_off_the_laptop_screen_maximises_to_its_whole_free_room", 1920, 1800);
}

#[test]
fn a_slow_client_that_draws_small_first_still_fills_the_room() {
    alone("rig::tests::maximised::a_slow_client_that_draws_small_first_still_fills_the_room", |dir| {
        let mut rig = Rig::new(dir);
        let output = rig.output.clone();
        make_laptop(&mut rig, &output, 0);
        let who = rig.join(ClientState::default());
        let (page, top) = rig.window_and_top(who, (600, 400));
        rig.keyboard_panel(who, 48);
        let (told, frame) = maximised(&mut rig, who, &page, &top, Some((700, 500)));
        fills(&rig, &output, told, frame);
    });
}

#[test]
fn a_window_on_no_screen_has_no_screen_to_be_sized_to() {
    alone("rig::tests::maximised::a_window_on_no_screen_has_no_screen_to_be_sized_to", |dir| {
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let (page, _top) = rig.window_and_top(who, (600, 400));
        let window = rig.state.window_for_surface(&rig.server_side(who, &page)).expect("the window");
        assert!(rig.state.screen_shown_on(&window).is_some(), "a window on the screen has one");
        rig.state.space.map_element(window.clone(), (20_000, 20_000), false);
        rig.pump();
        assert!(rig.state.screen_shown_on(&window).is_none(), "a window on no screen was given the first one");
    });
}

fn on_the_smaller_screen(rig: &mut Rig) -> (usize, WlSurface, XdgToplevel, Output) {
    let wide = rig.second_screen("wide");
    let mode = Mode { size: WIDE.into(), refresh: 60_000 };
    wide.change_current_state(Some(mode), None, None, None);
    wide.set_preferred(mode);
    rig.state.refresh_screens();
    let who = rig.join(ClientState::default());
    let (page, top) = rig.window_and_top(who, (600, 400));
    let first = rig.output.clone();
    let (told, frame) = maximised(rig, who, &page, &top, None);
    fills(rig, &first, told, frame);
    (who, page, top, first)
}

const WIDE: (i32, i32) = (3840, 2160);

#[test]
fn a_maximised_window_too_wide_for_its_screen_stays_on_it() {
    alone("rig::tests::maximised::a_maximised_window_too_wide_for_its_screen_stays_on_it", |dir| {
        let mut rig = Rig::new(dir);
        let (who, page, _top, first) = on_the_smaller_screen(&mut rig);
        let window = rig.state.window_for_surface(&rig.server_side(who, &page)).expect("the window");
        rig.show(who, &page, 3500, 800);
        rig.show(who, &page, 3500, 800);
        let told = window.0.toplevel().expect("a toplevel").with_pending_state(|s| s.size).expect("a size told");
        let room = free_room(&rig, &first);
        assert_eq!((told, rig.state.space.element_location(&window)), (room.size, Some(room.loc)), "it jumped to the next screen");
    });
}

#[test]
fn a_maximised_window_leaving_full_screen_on_another_screen_comes_back_to_its_own() {
    alone("rig::tests::maximised::a_maximised_window_leaving_full_screen_on_another_screen_comes_back_to_its_own", |dir| {
        let mut rig = Rig::new(dir);
        let (who, page, top, first) = on_the_smaller_screen(&mut rig);
        let window = rig.state.window_for_surface(&rig.server_side(who, &page)).expect("the window");
        let wide = rig.sent(who).outputs[1].clone();
        top.set_fullscreen(Some(&wide));
        rig.pump();
        rig.show(who, &page, WIDE.0, WIDE.1);
        assert_eq!(window.client_size(), WIDE.into(), "it does not fill the wide screen, so the test proves nothing");
        top.unset_fullscreen();
        rig.pump();
        let room = free_room(&rig, &first);
        let stands = |r: &Rig| (window.0.toplevel().expect("a toplevel").with_pending_state(|s| s.size), r.state.space.element_location(&window));
        assert_eq!(stands(&rig), (Some(room.size), Some(room.loc)), "leaving full screen, it went to the other screen");
        rig.show(who, &page, WIDE.0, WIDE.1);
        assert_eq!(stands(&rig), (Some(room.size), Some(room.loc)), "still drawn at the old size, it jumped to the other screen");
        rig.show(who, &page, room.size.w, room.size.h);
        assert_eq!(stands(&rig), (Some(room.size), Some(room.loc)), "back at its size, it is on the other screen");
    });
}
