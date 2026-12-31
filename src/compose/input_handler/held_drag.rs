// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! A window taken hold of anywhere in it, with Super held: the left button moves it as its title bar
//! does, the right resizes it from the nearest corner (`<context name="Frame">` in shortcuts.xml).

use crate::{
    config::Mods,
    shell::{FullscreenSurface, PointerMoveSurfaceGrab, ResizeEdge, WindowElement},
    state::Backend,
    Compose,
};

use smithay::{
    desktop::{layer_map_for_output, space::SpaceElement},
    input::pointer::{Focus, GrabStartData as PointerGrabStartData},
    utils::{Logical, Point, Rectangle, Serial},
    wayland::{keyboard_shortcuts_inhibit::KeyboardShortcutsInhibitorSeat, seat::WaylandFocus, shell::wlr_layer::Layer},
};

pub(super) fn nearest_corner(geo: Rectangle<f64, Logical>, pos: Point<f64, Logical>) -> ResizeEdge {
    let mid = geo.loc + geo.size.downscale(2.0).to_point();
    let across = if pos.x < mid.x { ResizeEdge::LEFT } else { ResizeEdge::RIGHT };
    let down = if pos.y < mid.y { ResizeEdge::TOP } else { ResizeEdge::BOTTOM };
    across | down
}

impl<BackendData: Backend> Compose<BackendData> {
    pub(super) fn press_holds_window(&mut self, button: u32, serial: Serial) -> bool {
        let Some(mods) = self.seat.get_keyboard().map(|k| Mods::held(&k.modifier_state())) else { return false };
        let Some(drag) = self.config.window_drag(mods, button) else { return false };
        if self.is_locked() || self.pointer.is_grabbed() || self.shortcuts_kept() {
            return false;
        }
        let pos = self.pointer.current_location();
        let Some(window) = self.window_to_hold(pos) else { return false };
        let Some(loc) = self.space.element_location(&window) else { return false };
        self.take_hold(window, loc, drag.resize, button, serial)
    }

    pub(crate) fn take_hold(&mut self, window: WindowElement, loc: Point<i32, Logical>, resize: bool, button: u32, serial: Serial) -> bool {
        if resize && !super::edges::resizable(&window) {
            return false;
        }
        let pos = self.pointer.current_location();
        let start_data = PointerGrabStartData { focus: None, button, location: pos };
        if resize {
            let edges = nearest_corner(Rectangle::new(loc, window.geometry().size).to_f64(), pos);
            if !self.start_pointer_resize(window.clone(), edges, start_data, serial) {
                return false;
            }
            self.choose_window(&window);
        } else {
            self.choose_window(&window);
            let grab = PointerMoveSurfaceGrab { start_data, window, initial_window_location: loc, restore_pending: true };
            let pointer = self.pointer.clone();
            pointer.set_grab(self, grab, serial, Focus::Clear);
        }
        true
    }

    fn window_to_hold(&self, pos: Point<f64, Logical>) -> Option<WindowElement> {
        let output = self.space.output_under(pos).next()?;
        if output.user_data().get::<FullscreenSurface>().and_then(|f| f.get()).is_some() || self.at_ring_edge(pos) {
            return None;
        }
        let geo = self.space.output_geometry(output)?;
        let layers = layer_map_for_output(output);
        if crate::shell::layer_taking_input(&layers, &[Layer::Overlay, Layer::Top], pos - geo.loc.to_f64(), |_| true).is_some() {
            return None;
        }
        let (window, _) = self.window_under(pos)?;
        let menu = window.0.x11_surface().is_some_and(|x| x.is_override_redirect());
        (!menu && !window.is_fullscreen()).then(|| window.clone())
    }

    pub(crate) fn shortcuts_kept(&self) -> bool {
        self.seat.get_keyboard()
            .and_then(|k| k.current_focus())
            .and_then(|f| f.wl_surface().map(|s| s.into_owned()))
            .and_then(|surface| self.seat.keyboard_shortcuts_inhibitor_for_surface(&surface))
            .is_some_and(|inhibitor| inhibitor.is_active())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resize_takes_the_corner_nearest_the_pointer() {
        let geo = Rectangle::new((100.0, 100.0).into(), (400.0, 300.0).into());
        assert_eq!(nearest_corner(geo, (120.0, 110.0).into()), ResizeEdge::TOP | ResizeEdge::LEFT);
        assert_eq!(nearest_corner(geo, (480.0, 110.0).into()), ResizeEdge::TOP | ResizeEdge::RIGHT);
        assert_eq!(nearest_corner(geo, (120.0, 390.0).into()), ResizeEdge::BOTTOM | ResizeEdge::LEFT);
        assert_eq!(nearest_corner(geo, (480.0, 390.0).into()), ResizeEdge::BOTTOM | ResizeEdge::RIGHT);
    }
}
