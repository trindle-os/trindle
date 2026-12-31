// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! Which surface the pointer is over and which window or panel a press gives the keyboard to.

use crate::{focus::PointerFocusTarget, shell::{FullscreenSurface, WindowElement}, state::Backend, Compose};

use smithay::{
    desktop::space::SpaceElement as _,
    desktop::{layer_map_for_output, LayerMap, LayerSurface, WindowSurfaceType},
    input::keyboard::KeyboardHandle, output::Output,
    utils::{Logical, Point, Rectangle, Serial},
    wayland::{input_method::InputMethodSeat, shell::wlr_layer::Layer as WlrLayer},
};

const ABOVE: [WlrLayer; 2] = [WlrLayer::Overlay, WlrLayer::Top];
const BELOW: [WlrLayer; 2] = [WlrLayer::Bottom, WlrLayer::Background];

type Under = (PointerFocusTarget, Point<i32, Logical>);

impl<BackendData: Backend> Compose<BackendData> {
    pub(super) fn update_keyboard_focus(&mut self, location: Point<f64, Logical>, serial: Serial) {
        if self.is_locked() {
            self.focus_lock_at(location);
            return;
        }
        let keyboard = self.seat.get_keyboard().unwrap();
        self.menu_loses_keys_to_a_press_elsewhere(&keyboard, location, serial);
        let input_method = self.seat.input_method();
        if !self.pointer.is_grabbed()
            && (!keyboard.is_grabbed() || input_method.keyboard_grabbed())
        {
            let output = self.space.output_under(location).next().cloned();
            if let Some(output) = output.as_ref() {
                if self.focus_above_windows(&keyboard, output, location, serial) {
                    return;
                }
            }

            if let Some((window, _)) = self.window_under(location).map(|(w, p)| (w.clone(), p)) {
                if self.at_ring_edge(location) {
                    return;
                }
                self.choose_window(&window);
                return;
            }

            if let Some(output) = output.as_ref() {
                self.focus_layer_at(&keyboard, output, &BELOW, location, serial);
            };
        }
    }

    fn menu_loses_keys_to_a_press_elsewhere(&mut self, keyboard: &KeyboardHandle<Self>, location: Point<f64, Logical>, serial: Serial) {
        let Some(crate::focus::KeyboardFocusTarget::LayerSurface(menu)) = keyboard.current_focus() else { return };
        if !crate::trusted::MENUS.contains(&menu.namespace()) {
            return;
        }
        let on_it = self.surface_under(location).is_some_and(|(under, _)| matches!(under, PointerFocusTarget::WlSurface(s) if &s == menu.wl_surface()));
        if !on_it {
            keyboard.set_focus(self, None, serial);
        }
    }

    fn focus_above_windows(&mut self, keyboard: &KeyboardHandle<Self>, output: &Output, location: Point<f64, Logical>, serial: Serial) -> bool {
        let Some(output_geo) = self.space.output_geometry(output) else { return false };
        let full = output.user_data().get::<FullscreenSurface>().and_then(|f| f.get()).is_some();
        let trusted = {
            let layers = layer_map_for_output(output);
            let at = location - output_geo.loc.to_f64();
            crate::trusted::over_full_screen_under(&layers, at, full)
                .filter(|l| {
                    l.can_receive_keyboard_focus()
                        && layers.layer_geometry(l).is_some_and(|geo| {
                            l.surface_under(at - geo.loc.to_f64(), WindowSurfaceType::ALL).is_some()
                        })
                })
                .cloned()
        };
        if let Some(layer) = trusted {
            keyboard.set_focus(self, Some(layer.into()), serial);
            return true;
        }
        if let Some(window) = output
            .user_data()
            .get::<FullscreenSurface>()
            .and_then(|f| f.get())
        {
            if self.menu_over_under(&window, location).is_some() {
                return true;
            }
            if let Some((_, _)) =
                window.surface_under(location - output_geo.loc.to_f64(), WindowSurfaceType::ALL)
            {
                if let Some(surface) = window.0.x11_surface() {
                    self.raise_x11(surface);
                }
                if self.ring.by_hand {
                    crate::panel::chosen_now(&window);
                }
                if crate::panel::chosen(&window) {
                    keyboard.set_focus(self, Some(window.into()), serial);
                }
                return true;
            }
        }
        self.focus_layer_at(keyboard, output, &ABOVE, location, serial)
    }

    fn menu_over_under(&self, window: &WindowElement, pos: Point<f64, Logical>) -> Option<Under> {
        crate::shell::menus_over(&self.space, window).find_map(|menu| {
            let loc = self.space.element_location(menu)? - menu.geometry().loc;
            menu.surface_under(pos - loc.to_f64(), WindowSurfaceType::ALL).map(|(surface, at)| (surface, at + loc))
        })
    }

    fn focus_layer_at(&mut self, keyboard: &KeyboardHandle<Self>, output: &Output, which: &[WlrLayer], location: Point<f64, Logical>, serial: Serial) -> bool {
        let Some(output_geo) = self.space.output_geometry(output) else { return false };
        let layers = layer_map_for_output(output);
        let Some(layer) = crate::shell::layer_taking_input(&layers, which, location - output_geo.loc.to_f64(), |_| true) else { return false };
        if !layer.can_receive_keyboard_focus() {
            return false;
        }
        let Some(layer_geo) = layers.layer_geometry(layer) else { return false };
        let at = location - output_geo.loc.to_f64() - layer_geo.loc.to_f64();
        if layer.surface_under(at, WindowSurfaceType::ALL).is_none() {
            return false;
        }
        keyboard.set_focus(self, Some(layer.clone().into()), serial);
        true
    }

    pub fn surface_under(
        &self,
        pos: Point<f64, Logical>,
    ) -> Option<(PointerFocusTarget, Point<f64, Logical>)> {
        if self.is_locked() {
            return self.lock_surface_under(pos);
        }
        if let Some(found) = self.modal_under(pos) {
            return found.and_then(|(layer, origin)| {
                layer.surface_under(pos - origin, WindowSurfaceType::ALL)
                    .map(|(surface, loc)| (PointerFocusTarget::from(surface), (loc.to_f64() + origin)))
            });
        }
        let output = self.space.outputs().find(|o| {
            self.space.output_geometry(o).is_some_and(|geometry| geometry.contains(pos.to_i32_floor()))
        })?;
        self.surface_under_output(output, pos).map(|(s, l)| (s, l.to_f64()))
    }

    fn surface_under_output(&self, output: &Output, pos: Point<f64, Logical>) -> Option<Under> {
        let output_geo = self.space.output_geometry(output)?;
        let layers = layer_map_for_output(output);

        let full = output.user_data().get::<FullscreenSurface>().and_then(|f| f.get()).is_some();
        if let Some(focus) =
            crate::trusted::over_full_screen_under(&layers, pos - output_geo.loc.to_f64(), full)
                .and_then(|layer| layer_focus(&layers, output_geo, pos, layer))
        {
            return Some(focus);
        }
        if let Some(window) = output.user_data().get::<FullscreenSurface>().and_then(|f| f.get()) {
            if let Some(menu) = self.menu_over_under(&window, pos) {
                return Some(menu);
            }
            if let Some((surface, loc)) = window.surface_under(pos - output_geo.loc.to_f64(), WindowSurfaceType::ALL) {
                return Some((surface, loc + output_geo.loc));
            }
        }
        if let Some(focus) = layer_on(&layers, &ABOVE, output_geo, pos) {
            return Some(focus);
        }
        if self.edge_under(pos).is_some() {
            return None;
        }
        if let Some((window, loc)) = self.window_under(pos) {
            let at = pos - loc.to_f64();
            if let Some((surface, surf_loc)) = window.surface_under(at, WindowSurfaceType::ALL) {
                return Some((surface, surf_loc + loc));
            }
            if window.undrawn_at(at) {
                return None;
            }
        }
        layer_on(&layers, &BELOW, output_geo, pos)
    }
}

fn layer_focus(layers: &LayerMap, output_geo: Rectangle<i32, Logical>, pos: Point<f64, Logical>, layer: &LayerSurface) -> Option<Under> {
    let layer_loc = layers.layer_geometry(layer)?.loc;
    layer
        .surface_under(pos - output_geo.loc.to_f64() - layer_loc.to_f64(), WindowSurfaceType::ALL)
        .map(|(surface, loc)| (PointerFocusTarget::from(surface), loc + layer_loc + output_geo.loc))
}

fn layer_on(layers: &LayerMap, which: &[WlrLayer], output_geo: Rectangle<i32, Logical>, pos: Point<f64, Logical>) -> Option<Under> {
    crate::shell::layer_taking_input(layers, which, pos - output_geo.loc.to_f64(), |_| true)
        .and_then(|layer| layer_focus(layers, output_geo, pos, layer))
}
