// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! Window edges: the shapes and clicks that resize a window, and the empty desktop under the pointer.

use super::BTN_LEFT;
use crate::{
    screen_edge,
    shell::{FullscreenSurface, ResizeEdge, WindowElement},
    state::Backend, Compose,
};

use smithay::{
    desktop::{layer_map_for_output, space::SpaceElement},
    input::pointer::{CursorImageStatus, GrabStartData as PointerGrabStartData},
    utils::{Logical, Point, Rectangle, Serial, Size},
    wayland::{
        compositor::with_states,
        shell::{wlr_layer::Layer as WlrLayer, xdg::SurfaceCachedState},
    },
};

const EDGE_MARGIN: i32 = 8;
const EDGE_CORNER: i32 = 20;

pub(super) fn resizable(window: &WindowElement) -> bool {
    if window.held_to_its_room() {
        return false;
    }
    if let Some(x11) = window.0.x11_surface() {
        if x11.is_override_redirect() {
            return false;
        }
        return match (x11.min_size(), x11.max_size()) {
            (Some(min), Some(max)) => min != max,
            _ => true,
        };
    }
    let Some(surface) = window.wl_surface() else { return false };
    let (min, max) = with_states(&surface, |states| {
        let mut cached = states.cached_state.get::<SurfaceCachedState>();
        let current = cached.current();
        (current.min_size, current.max_size)
    });
    min.w == 0 || min != max
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Hand {
    Mouse,
    Finger,
}

#[derive(Default, Debug)]
pub struct DesktopTaps {
    pub(super) mouse: Option<(u32, Point<f64, Logical>)>,
    finger: Option<(u32, Point<f64, Logical>)>,
}

impl DesktopTaps {
    fn of(&mut self, by: Hand) -> &mut Option<(u32, Point<f64, Logical>)> {
        match by {
            Hand::Mouse => &mut self.mouse,
            Hand::Finger => &mut self.finger,
        }
    }
}

impl<BackendData: Backend> Compose<BackendData> {
    fn nothing_under(&self, location: Point<f64, Logical>, windows_ok: bool) -> bool {
        if !windows_ok && (self.window_under(location).is_some() || self.edge_under(location).is_some()) {
            return false;
        }
        let Some(output) = self.space.output_under(location).next() else { return true };
        let Some(geo) = self.space.output_geometry(output) else { return true };
        let layers = layer_map_for_output(output);
        let here = location - geo.loc.to_f64();
        crate::shell::layer_taking_input(&layers, &[WlrLayer::Overlay, WlrLayer::Top, WlrLayer::Bottom], here, |_| true)
            .is_none()
    }

    pub fn edge_under(&self, pos: Point<f64, Logical>) -> Option<(WindowElement, ResizeEdge)> {
        for window in self.space.elements().rev() {
            let Some(loc) = self.space.element_location(window) else { continue };
            if crate::shell::screen_filled_by(&self.space, window).is_some() {
                continue;
            }
            let geo = Rectangle::new(loc, window.whole_size()).to_f64();
            let render_loc = (loc - window.geometry().loc).to_f64();
            if window.is_in_input_region(&(pos - render_loc)) {
                return None;
            }
            let outside = EDGE_MARGIN as f64;
            let grown = Rectangle::new(
                geo.loc - Point::from((outside, outside)),
                geo.size + Size::from((2.0 * outside, 2.0 * outside)),
            );
            if !grown.contains(pos) {
                continue;
            }
            if !resizable(window) {
                return None;
            }
            let border = if window.has_ssd() { window.border() as f64 } else { 0.0 };
            let (x0, x1) = (geo.loc.x + border, geo.loc.x + geo.size.w - border);
            let (y0, y1) = (geo.loc.y + border, geo.loc.y + geo.size.h - border);
            let mut edges = ResizeEdge::NONE;
            if pos.x < x0 {
                edges |= ResizeEdge::LEFT;
            } else if pos.x >= x1 {
                edges |= ResizeEdge::RIGHT;
            }
            if pos.y < y0 {
                edges |= ResizeEdge::TOP;
            } else if pos.y >= y1 {
                edges |= ResizeEdge::BOTTOM;
            }
            let corner = EDGE_CORNER as f64;
            if edges.intersects(ResizeEdge::LEFT | ResizeEdge::RIGHT) {
                if pos.y < geo.loc.y + corner {
                    edges |= ResizeEdge::TOP;
                } else if pos.y >= geo.loc.y + geo.size.h - corner {
                    edges |= ResizeEdge::BOTTOM;
                }
            }
            if edges.intersects(ResizeEdge::TOP | ResizeEdge::BOTTOM) {
                if pos.x < geo.loc.x + corner {
                    edges |= ResizeEdge::LEFT;
                } else if pos.x >= geo.loc.x + geo.size.w - corner {
                    edges |= ResizeEdge::RIGHT;
                }
            }
            return (edges != ResizeEdge::NONE).then(|| (window.clone(), edges));
        }
        None
    }

    pub(crate) fn screens(&self) -> Vec<Rectangle<i32, Logical>> {
        self.space.outputs().filter_map(|o| self.space.output_geometry(o)).collect()
    }

    pub(super) fn desktop_double(&mut self, pos: Point<f64, Logical>, time: u32, grabbed: bool, by: Hand) -> bool {
        let first = self.desktop_taps.of(by).take();
        if self.is_locked() || grabbed {
            return false;
        }
        let Some(output) = self.space.output_under(pos).next() else { return false };
        if output.user_data().get::<FullscreenSurface>().and_then(|f| f.get()).is_some() {
            return false;
        }
        let at_edge = self.at_screen_edge(pos);
        if !self.nothing_under(pos, at_edge) {
            return false;
        }
        if at_edge && by == Hand::Mouse && self.at_ring_edge(pos) && self.config.edge_clicks <= 1 {
            return true;
        }
        let slop = match by {
            Hand::Mouse => crate::pointer::DOUBLE_CLICK_SLOP,
            Hand::Finger => crate::pointer::DOUBLE_TAP_SLOP,
        };
        let double = first.is_some_and(|(then, at)| {
            time.wrapping_sub(then) <= crate::pointer::DOUBLE_CLICK_MS && (pos - at).to_f64().x.hypot((pos - at).to_f64().y) <= slop
        });
        if !double {
            *self.desktop_taps.of(by) = Some((time, pos));
        }
        double
    }

    pub(crate) fn at_screen_edge(&self, pos: Point<f64, Logical>) -> bool {
        screen_edge::at_outer_edge(&self.screens(), pos, self.config.edge)
    }

    pub(crate) fn at_ring_edge(&self, pos: Point<f64, Logical>) -> bool {
        !trindle_shared::ring_or_bar::bar_chosen() && self.at_screen_edge(pos)
    }

    pub(super) fn say_double(&self, pos: Point<f64, Logical>, how: &str) {
        let edge = self.at_screen_edge(pos);
        tracing::info!(target: crate::capture::LOG, "a double {how} at ({:.0}, {:.0}) asks for the ring; at the screen's edge: {edge}", pos.x, pos.y);
    }

    pub(crate) fn tap_desktop(&mut self, pos: Point<f64, Logical>, time: u32, grabbed: bool) {
        if self.desktop_double(pos, time, grabbed, Hand::Finger) {
            self.say_double(pos, "tap");
            if let Some(cmd) = self.config.desktop_double_click.clone() {
                self.spawn(&cmd);
            }
        }
    }

    pub(super) fn update_edge_cursor(&mut self, pos: Point<f64, Logical>, over_surface: bool) {
        if self.pointer.is_grabbed() {
            return;
        }
        let edge = if over_surface { None } else { self.edge_under(pos) };
        match edge {
            Some((_, edges)) => {
                self.cursor_status = CursorImageStatus::Named(edges.cursor());
                self.edge_cursor = true;
            }
            None if self.edge_cursor => {
                self.edge_cursor = false;
                if matches!(self.cursor_status, CursorImageStatus::Named(_)) {
                    self.cursor_status = CursorImageStatus::default_named();
                }
            }
            None => {}
        }
    }

    pub(super) fn press_on_edge(&mut self, button: u32, serial: Serial) -> bool {
        let pos = self.pointer.current_location();
        if button != BTN_LEFT || self.pointer.is_grabbed() || self.surface_under(pos).is_some() {
            return false;
        }
        if self.at_ring_edge(pos) {
            return false;
        }
        let Some((window, edges)) = self.edge_under(pos) else { return false };
        self.choose_window(&window);
        let start_data = PointerGrabStartData { focus: None, button, location: pos };
        self.start_pointer_resize(window, edges, start_data, serial);
        true
    }
}
