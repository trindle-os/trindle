//! However a window came to be maximised, and whatever its screens did since, it meets its edges pixel for pixel.

#[cfg(test)]
use super::flush::*;
use crate::rig::drawn::Kept;
use crate::rig::*;
use crate::shell::WindowElement;
use smithay::desktop::layer_map_for_output;
use smithay::output::{Output, Scale};
use smithay::utils::Point;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols::xdg::decoration::zv1::client::zxdg_toplevel_decoration_v1::Mode;
use wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface;

const LAPTOP_SCALE: f64 = 1.75;

struct Desk {
    rig: Rig,
    d: Drawer,
    screens: [(Output, Kept); 2],
    surface: WlSurface,
    xdg: XdgSurface,
    window: WindowElement,
    barred: [bool; 2],
    wrong: Vec<String>,
}

impl Desk {
    fn new(dir: &std::path::Path, on: usize) -> Desk {
        let mut rig = Rig::new(dir);
        let (laptop, monitor) = screens(&mut rig, LAPTOP_SCALE, false);
        let mut d = Drawer::join(&mut rig);
        d.panel(&mut rig, 0, &monitor, None, WALLPAPER);
        d.panel(&mut rig, 1, &laptop, None, WALLPAPER);
        let outputs = [monitor, laptop];
        let (surface, xdg, window) = opened(&mut rig, &mut d, Kind::Framed, &outputs[on]);
        let screens = outputs.map(|o| { let kept = Kept::new(&o); (o, kept) });
        Desk { rig, d, screens, surface, xdg, window, barred: [false; 2], wrong: Vec::new() }
    }

    fn bar(&mut self, on: usize) -> impl FnOnce(&mut Desk) {
        let output = self.screens[on].0.clone();
        let (surface, layer) = self.d.panel(&mut self.rig, on, &output, Some(BAR), BAR_COLOUR);
        self.barred[on] = true;
        self.rig.pump();
        move |desk: &mut Desk| {
            layer.destroy();
            surface.destroy();
            desk.barred[on] = false;
            desk.rig.pump();
        }
    }

    fn check(&mut self, on: usize, what: &str) {
        self.rig.pump();
        let output = self.screens[on].0.clone();
        let scale = output.current_scale().fractional_scale();
        answers(&mut self.rig, &mut self.d, Kind::Framed, &self.surface, &self.xdg, &self.window, scale);
        for (i, (output, kept)) in self.screens.iter_mut().enumerate() {
            if self.rig.state.space.output_geometry(output).is_none() {
                continue;
            }
            let (afresh, again) = (self.rig.shot(output), kept.shot(&self.rig, output));
            if afresh != again {
                self.wrong.push(format!("{what}: screen {i} drawn again is not as it is drawn afresh"));
            }
            if i == on {
                let seen = strips(&again, to_cover(&self.rig, output, Fill::Maximised, self.barred[i]));
                if seen != [0; 4] {
                    self.wrong.push(format!("{what}: wallpaper at left, top, right, bottom {seen:?}"));
                }
            }
        }
    }

    fn scale(&mut self, on: usize, scale: f64) {
        self.screens[on].0.change_current_state(None, None, Some(Scale::Fractional(scale)), None);
        layer_map_for_output(&self.screens[on].0).arrange();
        self.rig.state.refresh_screens();
        self.repaper(on);
    }

    fn repaper(&mut self, on: usize) {
        self.rig.pump();
        let output = self.screens[on].0.clone();
        self.d.panel(&mut self.rig, on, &output, None, WALLPAPER);
    }

    fn done(self) {
        assert!(self.wrong.is_empty(), "{}", self.wrong.join("\n"));
    }
}

#[test]
fn maximised_by_its_button_or_a_double_click_and_back_and_again() {
    alone("rig::tests::flush_ways::maximised_by_its_button_or_a_double_click_and_back_and_again", |dir| {
        crate::animate::disable();
        for on in [0, 1] {
            let mut desk = Desk::new(dir, on);
            for round in 0..2 {
                let window = desk.window.clone();
                desk.rig.state.toggle_maximize(&window);
                desk.check(on, &format!("the button, time {round}, on screen {on}"));
                desk.rig.state.toggle_maximize(&window);
                let scale = desk.screens[on].0.current_scale().fractional_scale();
                answers(&mut desk.rig, &mut desk.d, Kind::Framed, &desk.surface, &desk.xdg, &desk.window, scale);
            }
            desk.done();
        }
    });
}

#[test]
fn a_window_that_opens_maximised_fills_its_room() {
    alone("rig::tests::flush_ways::a_window_that_opens_maximised_fills_its_room", |dir| {
        crate::animate::disable();
        for on in [0, 1] {
            let mut desk = Desk::new(dir, on);
            let at = desk.rig.state.space.output_geometry(&desk.screens[on].0).expect("mapped").loc.to_f64();
            desk.rig.state.pointer.set_location(at + Point::from((300.0, 300.0)));
            let p = desk.rig.program(desk.d.who).0;
            let qh = desk.rig.program(desk.d.who).1;
            let surface = p.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
            let xdg = p.wm.as_ref().expect("the windows' global").get_xdg_surface(&surface, &qh, ());
            let top = xdg.get_toplevel(&qh, ());
            p.decorations.as_ref().expect("title bars are offered").get_toplevel_decoration(&top, &qh, ()).set_mode(Mode::ServerSide);
            top.set_maximized();
            surface.commit();
            desk.rig.pump();
            let window = desk.rig.state.window_for_surface(&desk.rig.server_side(desk.d.who, &surface)).expect("the window");
            (desk.surface, desk.xdg, desk.window) = (surface, xdg, window);
            let opened_on = usize::from(desk.rig.state.screen_shown_on(&desk.window).as_ref() != Some(&desk.screens[0].0));
            desk.check(opened_on, &format!("opened maximised on screen {opened_on}"));
            desk.check(opened_on, "and its second picture");
            desk.done();
        }
    });
}

#[test]
fn a_maximised_window_taken_to_the_other_screen_and_back() {
    alone("rig::tests::flush_ways::a_maximised_window_taken_to_the_other_screen_and_back", |dir| {
        crate::animate::disable();
        let mut desk = Desk::new(dir, 0);
        let window = desk.window.clone();
        desk.rig.state.maximize(&window);
        desk.check(0, "on the monitor");
        for on in [1, 0, 1] {
            desk.rig.state.unmaximize(&window);
            let at = desk.rig.state.space.output_geometry(&desk.screens[on].0).expect("mapped").loc;
            desk.rig.state.space.map_element(window.clone(), at + Point::from((50, 50)), true);
            desk.rig.state.maximize(&window);
            desk.check(on, &format!("dragged to screen {on}"));
        }
        for on in [0, 1] {
            let at = desk.rig.state.space.output_geometry(&desk.screens[on].0).expect("mapped").loc;
            desk.rig.state.space.map_element(window.clone(), at, true);
            desk.rig.state.fit_windows_to_room();
            desk.check(on, &format!("put on screen {on} while maximised"));
        }
        desk.done();
    });
}

#[test]
fn a_maximised_window_whose_screen_is_unplugged_and_plugged_in() {
    alone("rig::tests::flush_ways::a_maximised_window_whose_screen_is_unplugged_and_plugged_in", |dir| {
        crate::animate::disable();
        for (gone, stays) in [(0, 1), (1, 0)] {
            for on in [0, 1] {
                let mut desk = Desk::new(dir, on);
                let window = desk.window.clone();
                desk.rig.state.maximize(&window);
                desk.check(on, "before");
                let output = desk.screens[gone].0.clone();
                let at = output.current_location();
                desk.rig.state.space.unmap_output(&output);
                desk.rig.state.refresh_screens();
                let left = desk.rig.state.space.output_geometry(&desk.screens[stays].0).expect("mapped").loc;
                desk.rig.state.space.map_element(window.clone(), left, true);
                desk.rig.state.fit_windows_to_room();
                desk.check(stays, &format!("screen {gone} unplugged, from {on}"));
                desk.rig.state.space.map_output(&output, at);
                desk.rig.state.refresh_screens();
                desk.check(stays, &format!("screen {gone} back, from {on}"));
                desk.done();
            }
        }
    });
}

#[test]
fn a_bar_that_starts_after_the_window_or_goes_leaves_no_strip() {
    alone("rig::tests::flush_ways::a_bar_that_starts_after_the_window_or_goes_leaves_no_strip", |dir| {
        crate::animate::disable();
        for on in [0, 1] {
            let mut desk = Desk::new(dir, on);
            let window = desk.window.clone();
            desk.rig.state.maximize(&window);
            desk.check(on, &format!("the ring, screen {on}"));
            for _ in 0..2 {
                let away = desk.bar(on);
                desk.check(on, &format!("the bar after the window, screen {on}"));
                away(&mut desk);
                desk.check(on, &format!("the bar gone, screen {on}"));
            }
            desk.done();
        }
    });
}

#[test]
fn a_maximised_window_put_away_made_full_screen_or_rescaled_comes_back_flush() {
    alone("rig::tests::flush_ways::a_maximised_window_put_away_made_full_screen_or_rescaled_comes_back_flush", |dir| {
        crate::animate::disable();
        for on in [0, 1] {
            let mut desk = Desk::new(dir, on);
            let _stays = desk.bar(on);
            let window = desk.window.clone();
            desk.rig.state.maximize(&window);
            desk.check(on, "maximised");
            let theirs = desk.rig.server_side(desk.d.who, &desk.surface);
            desk.rig.state.set_window_minimized(&theirs, true);
            desk.rig.pump();
            desk.rig.state.set_window_minimized(&theirs, false);
            desk.check(on, &format!("put away and back, screen {on}"));
            desk.rig.state.toggle_fullscreen(&window);
            desk.rig.pump();
            let scale = desk.screens[on].0.current_scale().fractional_scale();
            answers(&mut desk.rig, &mut desk.d, Kind::Framed, &desk.surface, &desk.xdg, &desk.window, scale);
            desk.rig.state.toggle_fullscreen(&window);
            desk.check(on, &format!("full screen and back, screen {on}"));
            desk.done();
            let mut desk = Desk::new(dir, on);
            let window = desk.window.clone();
            desk.rig.state.maximize(&window);
            desk.check(on, "maximised, no bar");
            for scale in [1.0, 1.75, 1.25, 1.5, 2.0, 1.75] {
                desk.scale(on, scale);
                desk.check(on, &format!("screen {on} at {scale}"));
            }
            desk.done();
        }
    });
}
