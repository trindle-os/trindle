//! A window gets frame callbacks at the rate of the screen it is mostly on, not of every screen drawing.

#[cfg(test)]
use crate::rig::*;
#[cfg(test)]
use smithay::{
    backend::renderer::element::{Id, RenderElementPresentationState, RenderElementState, RenderElementStates},
    output::{Mode, Output},
    utils::Point,
};
#[cfg(test)]
use std::time::Duration;

#[cfg(test)]
const LOOKS: u64 = 240;
#[cfg(test)]
const LOOK: Duration = Duration::from_micros(8333);

#[cfg(test)]
fn drew(rig: &Rig, who: usize, surface: &wayland_client::protocol::wl_surface::WlSurface, area: usize) -> RenderElementStates {
    let mut states = RenderElementStates { states: Default::default() };
    if area > 0 {
        let id = Id::from_wayland_resource(&rig.server_side(who, surface));
        let presentation_state = RenderElementPresentationState::Rendering { reason: None };
        states.states.insert(id, RenderElementState { visible_area: area, presentation_state });
    }
    states
}

#[cfg(test)]
fn shown_on(rig: &Rig, who: usize, surface: &wayland_client::protocol::wl_surface::WlSurface, output: &Output) -> usize {
    let window = rig.state.window_for_surface(&rig.server_side(who, surface)).expect("the window");
    let (at, screen) = (rig.state.space.element_geometry(&window).expect("placed"), rig.state.space.output_geometry(output).expect("mapped"));
    at.intersection(screen).map_or(0, |r| (r.size.w * r.size.h) as usize)
}

#[cfg(test)]
fn callbacks_with_window_at(dir: &std::path::Path, x: i32) -> usize {
    let mut rig = Rig::new(dir);
    let who = rig.join(ClientState::default());
    let fast = rig.second_screen("DP-1");
    fast.change_current_state(Some(Mode { size: (1280, 800).into(), refresh: 120_000 }), None, None, None);
    rig.state.pointer.set_location(Point::from((100.0, 100.0)));
    let (surface, _) = rig.window_and_top(who, (400, 300));
    let window = rig.state.window_for_surface(&rig.server_side(who, &surface)).expect("the window");
    rig.state.space.map_element(window, (x, 100), false);
    let slow = rig.output.clone();
    let (on_slow, on_fast) = (shown_on(&rig, who, &surface, &slow), shown_on(&rig, who, &surface, &fast));
    assert!(on_slow > on_fast, "the window must be mostly on the 60 Hz screen");
    let start = rig.frames_done(who);
    let mut asked = start;
    for look in 0..LOOKS {
        if rig.frames_done(who) == asked {
            rig.ask_frame(who, &surface);
            asked += 1;
            rig.pump();
        }
        let time = Duration::from_secs(1000) + LOOK * look as u32;
        let draw = |rig: &mut Rig, output: &Output, area: usize| {
            let states = drew(rig, who, &surface, area);
            crate::state::update_primary_scanout_output(&rig.state.space, output, &rig.state.dnd_icon, &rig.state.cursor_status, &states);
            rig.state.post_repaint(output, time, None, &states);
        };
        draw(&mut rig, &fast, on_fast);
        if look % 2 == 0 {
            draw(&mut rig, &slow, on_slow);
        }
        rig.pump();
    }
    rig.frames_done(who) - start
}

#[cfg(test)]
fn assert_follows_the_slow_screen(told: usize) {
    let slow_frames = (LOOKS / 2) as usize;
    assert!((slow_frames..=slow_frames + 3).contains(&told), "{told} frame callbacks over {slow_frames} frames of the 60 Hz screen");
}

#[test]
fn a_window_wholly_on_the_60_hz_screen_is_told_its_frames_not_the_120_hz_screens() {
    alone("rig::tests::frame_rate::a_window_wholly_on_the_60_hz_screen_is_told_its_frames_not_the_120_hz_screens", |dir| {
        assert_follows_the_slow_screen(callbacks_with_window_at(dir, 100));
    });
}

#[test]
fn a_window_with_a_sliver_on_the_120_hz_screen_is_told_the_60_hz_screens_frames() {
    alone("rig::tests::frame_rate::a_window_with_a_sliver_on_the_120_hz_screen_is_told_the_60_hz_screens_frames", |dir| {
        assert_follows_the_slow_screen(callbacks_with_window_at(dir, 980));
    });
}
