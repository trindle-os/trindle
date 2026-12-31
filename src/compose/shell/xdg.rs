// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! Windows and pop-ups that programs make through xdg-shell.

use std::cell::RefCell;

use smithay::{
    desktop::{
        find_popup_root_surface, get_popup_toplevel_coords, layer_map_for_output,
        PopupKeyboardGrab, PopupKind, PopupPointerGrab, PopupUngrabStrategy, Window,
        WindowSurfaceType,
    },
    input::{pointer::Focus, touch::TouchHandle, Seat},
    reexports::{
        wayland_protocols::xdg::{decoration as xdg_decoration, shell::server::xdg_toplevel},
        wayland_server::{
            protocol::{wl_output, wl_seat, wl_surface::WlSurface},
            Resource,
        },
    },
    utils::{Logical, Rectangle, Serial, SERIAL_COUNTER},
    wayland::{
        compositor::with_states,
        seat::WaylandFocus,
        shell::xdg::{
            Configure, PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
            XdgToplevelSurfaceData,
        },
    },
};
use tracing::warn;

use crate::{
    focus::KeyboardFocusTarget,
    shell::{TouchMoveSurfaceGrab, TouchResizeSurfaceGrab},
    state::{Compose, Backend},
};

use super::placement::place_new_window;
use super::{
    fullscreen_output_geometry, FullscreenSurface, PointerMoveSurfaceGrab,
    ResizeState, SurfaceData, WindowElement,
};

impl<BackendData: Backend> XdgShellHandler for Compose<BackendData> {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell_state
    }

    fn title_changed(&mut self, _: ToplevelSurface) {
        self.panel_stale = true;
        self.keep_on_top();
    }

    fn app_id_changed(&mut self, _: ToplevelSurface) {
        self.panel_stale = true;
    }

    fn parent_changed(&mut self, _: ToplevelSurface) {
        self.panel_stale = true;
    }

    fn toplevel_destroyed(&mut self, surface: ToplevelSurface) {
        if let Some(window) = self.window_for_surface(surface.wl_surface()) {
            crate::animate::closing(&window);
        }
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        let window = WindowElement(Window::new_wayland_window(surface.clone()));
        let greeter = crate::session::launch().greeter;
        let screen = self.space.outputs().next().and_then(|o| self.space.output_geometry(o));
        match (greeter, screen) {
            (true, Some(screen)) => {
                surface.with_pending_state(|state| {
                    state.states.set(xdg_toplevel::State::Fullscreen);
                    state.size = Some(screen.size);
                });
                self.space.map_element(window.clone(), screen.loc, true);
            }
            _ => {
                let anchor = self.new_window_anchor();
                place_new_window(&mut self.space, anchor, &window, true);
            }
        }
        self.place_on_active_workspace(&window);
    }

    fn new_popup(&mut self, surface: PopupSurface, _positioner: PositionerState) {

        self.unconstrain_popup(&surface);

        if let Err(err) = self.popups.track_popup(PopupKind::from(surface)) {
            warn!("Failed to track popup: {}", err);
        }
    }

    fn reposition_request(&mut self, surface: PopupSurface, positioner: PositionerState, token: u32) {
        surface.with_pending_state(|state| {
            let geometry = positioner.get_geometry();
            state.geometry = geometry;
            state.positioner = positioner;
        });
        self.unconstrain_popup(&surface);
        surface.send_repositioned(token);
    }

    fn move_request(&mut self, surface: ToplevelSurface, seat: wl_seat::WlSeat, serial: Serial) {
        let Some(seat) = known_seat(Seat::<Compose<BackendData>>::from_resource(&seat)) else {
            return;
        };
        self.move_request_xdg(&surface, &seat, serial)
    }

    fn resize_request(
        &mut self,
        surface: ToplevelSurface,
        seat: wl_seat::WlSeat,
        serial: Serial,
        edges: xdg_toplevel::ResizeEdge,
    ) {
        let Some(seat) = known_seat(Seat::<Compose<BackendData>>::from_resource(&seat)) else {
            return;
        };

        if let Some(touch) = seat.get_touch() {
            if self.resize_by_touch(&touch, &surface, serial, edges) {
                return;
            }
        }

        let Some(pointer) = seat.get_pointer() else { return };

        if !pointer.has_grab(serial) {
            return;
        }

        let Some(start_data) = pointer.grab_start_data() else { return };

        let Some(window) = self.window_for_surface(surface.wl_surface()) else { return };

        if !super::press_of_its_own(start_data.focus.as_ref(), surface.wl_surface()) {
            return;
        }

        self.start_pointer_resize(window, edges.into(), start_data, serial);
    }

    fn ack_configure(&mut self, surface: WlSurface, configure: Configure) {
        if let Configure::Toplevel(configure) = configure {
            resize_acknowledged(&surface, configure.serial);

            let window = self
                .space
                .elements()
                .find(|element| element.wl_surface().as_deref() == Some(&surface));
            if let Some(window) = window {
                use xdg_decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode;
                let is_ssd = configure
                    .state
                    .decoration_mode
                    .map(|mode| mode == Mode::ServerSide)
                    .unwrap_or(false);
                window.set_ssd(is_ssd);
            }
        }
    }

    fn fullscreen_request(&mut self, surface: ToplevelSurface, mut wl_output: Option<wl_output::WlOutput>) {
        if surface
            .current_state()
            .capabilities
            .contains(xdg_toplevel::WmCapabilities::Fullscreen)
        {
            let wl_surface = surface.wl_surface();

            let output_geometry = fullscreen_output_geometry(wl_surface, wl_output.as_ref(), &mut self.space);

            if let Some((output, geometry)) = output_geometry {
                let client = match self.display_handle.get_client(wl_surface.id()) {
                    Ok(client) => client,
                    Err(_) => return,
                };
                for output in output.client_outputs(&client) {
                    wl_output = Some(output);
                }
                let Some(window) = self
                    .space
                    .elements()
                    .find(|window| window.wl_surface().map(|s| &*s == wl_surface).unwrap_or(false))
                    .cloned()
                else {
                    return;
                };

                if !window.fullscreen_to_come() {
                    let had = window.client_size();
                    window.user_data().get_or_insert(SizeBeforeFullScreen::default).0.set((!had.is_empty()).then_some(had));
                    if let Some(frame) = self.frame_of(&window) {
                        crate::animate::reshaping(&window, frame, geometry);
                    }
                }
                surface.with_pending_state(|state| {
                    state.states.set(xdg_toplevel::State::Fullscreen);
                    state.size = Some(geometry.size);
                    state.fullscreen_output = wl_output;
                });
                self.leave_fullscreen_slots(&window, Some(&output));
                output.user_data().get_or_insert(FullscreenSurface::default).set(window.clone());
                tracing::info!(target: super::FULL_SCREEN_LOG, "a window goes full screen");
            }
        }

        if surface.is_initial_configure_sent() {
            surface.send_configure();
        }
    }

    fn unfullscreen_request(&mut self, surface: ToplevelSurface) {
        if !surface.with_pending_state(|state| state.states.contains(xdg_toplevel::State::Fullscreen)) {
            return;
        }

        let window = self.window_for_surface(surface.wl_surface());
        let was = window.as_ref().and_then(|w| w.user_data().get::<SizeBeforeFullScreen>()?.0.take());
        surface.with_pending_state(|state| {
            state.states.unset(xdg_toplevel::State::Fullscreen);
            state.size = was;
            state.fullscreen_output.take();
        });
        if let Some(window) = window {
            self.glide_from_full(&window, self.filled_by(&window), was);
            self.leave_fullscreen_slots(&window, None);
            if window.is_maximized() {
                self.maximize_keeping_order(&window);
            }
        }
        tracing::info!(target: super::FULL_SCREEN_LOG, "a window leaves full screen");

        surface.send_pending_configure();
    }

    fn maximize_request(&mut self, surface: ToplevelSurface) {
        if surface
            .current_state()
            .capabilities
            .contains(xdg_toplevel::WmCapabilities::Maximize)
        {
            if let Some(window) = self.window_for_surface(surface.wl_surface()) {
                self.maximize_keeping_order(&window);
            }
        }

        if surface.is_initial_configure_sent() {
            surface.send_configure();
        }
    }

    fn unmaximize_request(&mut self, surface: ToplevelSurface) {
        if let Some(window) = self.window_for_surface(surface.wl_surface()) {
            let order: Vec<_> = self.space.elements().cloned().collect();
            self.unmaximize(&window);
            for w in &order {
                self.space.raise_element(w, false);
            }
        }
    }

    fn minimize_request(&mut self, surface: ToplevelSurface) {
        self.set_window_minimized(surface.wl_surface(), true);
    }

    fn grab(&mut self, surface: PopupSurface, seat: wl_seat::WlSeat, serial: Serial) {
        let Some(seat) = known_seat(Seat::<Compose<BackendData>>::from_resource(&seat)) else {
            return;
        };
        if !self.popup_grab_serial_ok(&seat, &surface, serial) {
            surface.send_popup_done();
            return;
        }
        let kind = PopupKind::Xdg(surface);
        if let Some(root) = find_popup_root_surface(&kind).ok().and_then(|root| {
            self.space
                .elements()
                .find(|w| w.wl_surface().map(|s| *s == root).unwrap_or(false))
                .cloned()
                .map(KeyboardFocusTarget::from)
                .or_else(|| {
                    self.space
                        .outputs()
                        .find_map(|o| {
                            let map = layer_map_for_output(o);
                            map.layer_for_surface(&root, WindowSurfaceType::TOPLEVEL).cloned()
                        })
                        .map(KeyboardFocusTarget::LayerSurface)
                })
        }) {
            if !crate::panel::may_have_keys(&root) {
                if let PopupKind::Xdg(surface) = &kind {
                    surface.send_popup_done();
                }
                return;
            }
            let ret = self.popups.grab_popup(root, kind, &seat, serial);

            if let Ok(mut grab) = ret {
                if let Some(keyboard) = seat.get_keyboard() {
                    if keyboard.is_grabbed()
                        && !(keyboard.has_grab(serial)
                            || keyboard.has_grab(grab.previous_serial().unwrap_or(serial)))
                    {
                        grab.ungrab(PopupUngrabStrategy::All);
                        return;
                    }
                    keyboard.set_focus(self, grab.current_grab(), serial);
                    keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), serial);
                }
                if let Some(pointer) = seat.get_pointer() {
                    if pointer.is_grabbed()
                        && !(pointer.has_grab(serial)
                            || pointer.has_grab(grab.previous_serial().unwrap_or_else(|| grab.serial())))
                    {
                        grab.ungrab(PopupUngrabStrategy::All);
                        return;
                    }
                    pointer.set_grab(self, PopupPointerGrab::new(&grab), serial, Focus::Keep);
                }
            }
        }
    }
}

impl<BackendData: Backend> Compose<BackendData> {
    pub(super) fn maximize_keeping_order(&mut self, window: &WindowElement) {
        let order: Vec<_> = self.space.elements().cloned().collect();
        self.maximize(window);
        for w in &order {
            self.space.raise_element(w, false);
        }
    }

    fn popup_grab_serial_ok(&self, seat: &Seat<Self>, surface: &PopupSurface, serial: Serial) -> bool {
        let client = surface.wl_surface().client().map(|c| c.id());
        let ours = |focus: Option<WlSurface>| focus.and_then(|s| s.client()).map(|c| c.id()) == client && client.is_some();
        let keyboard = seat.get_keyboard();
        let pointer = seat.get_pointer();
        let held = keyboard.as_ref().is_some_and(|k| k.has_grab(serial))
            || pointer.as_ref().is_some_and(|p| p.has_grab(serial))
            || seat.get_touch().is_some_and(|t| t.has_grab(serial));
        let focused = keyboard
            .as_ref()
            .is_some_and(|k| ours(k.current_focus().and_then(|f| f.wl_surface().map(|s| s.into_owned()))));
        let keyboard_enter = keyboard.filter(|_| focused).and_then(|k| k.last_enter());
        let pointer_enter = pointer
            .filter(|p| ours(p.current_focus().and_then(|f| f.wl_surface().map(|s| s.into_owned()))))
            .and_then(|p| p.last_enter());
        popup_serial_allowed(serial, focused, held, [keyboard_enter, pointer_enter], SERIAL_COUNTER.next_serial())
    }

    pub fn refit_login_screen(&mut self) {
        if !crate::session::launch().greeter {
            return;
        }
        let Some(output) = self.space.outputs().next().cloned() else { return };
        let Some(screen) = self.space.output_geometry(&output) else { return };
        let zone = smithay::desktop::layer_map_for_output(&output).non_exclusive_zone();
        let room = Rectangle::new(screen.loc + zone.loc, zone.size);
        for window in self.space.elements().cloned().collect::<Vec<_>>() {
            if let Some(toplevel) = window.0.toplevel() {
                if toplevel.with_pending_state(|state| state.size) != Some(room.size) {
                    toplevel.with_pending_state(|state| state.size = Some(room.size));
                    toplevel.send_pending_configure();
                }
            }
            if self.space.element_location(&window) != Some(room.loc) {
                super::place_keeping_order(&mut self.space, window, room.loc);
            }
        }
    }

    pub fn move_request_xdg(&mut self, surface: &ToplevelSurface, seat: &Seat<Self>, serial: Serial) {
        if let Some(touch) = seat.get_touch() {
            if self.move_by_touch(&touch, surface, serial) {
                return;
            }
        }

        let Some(pointer) = seat.get_pointer() else { return };

        if !pointer.has_grab(serial) {
            return;
        }

        let Some(start_data) = pointer.grab_start_data() else { return };

        let Some(window) = self.window_for_surface(surface.wl_surface()) else {
            return;
        };

        if !super::press_of_its_own(start_data.focus.as_ref(), surface.wl_surface()) {
            return;
        }

        let Some(initial_window_location) = self.space.element_location(&window) else { return };

        let grab = PointerMoveSurfaceGrab {
            start_data,
            window,
            initial_window_location,
            restore_pending: true,
        };

        pointer.set_grab(self, grab, serial, Focus::Clear);
    }

    fn move_by_touch(&mut self, touch: &TouchHandle<Self>, surface: &ToplevelSurface, serial: Serial) -> bool {
        if !touch.has_grab(serial) {
            return false;
        }
        let Some(start_data) = touch.grab_start_data() else { return true };

        let Some(window) = self.window_for_surface(surface.wl_surface()) else {
            return true;
        };

        if !super::press_of_its_own(start_data.focus.as_ref(), surface.wl_surface()) {
            return true;
        }

        let Some(initial_window_location) = self.space.element_location(&window) else { return true };

        let grab = TouchMoveSurfaceGrab {
            start_data,
            window,
            initial_window_location,
            restore_pending: true,
        };

        touch.set_grab(self, grab, serial);
        true
    }

    fn resize_by_touch(&mut self, touch: &TouchHandle<Self>, surface: &ToplevelSurface, serial: Serial, edges: xdg_toplevel::ResizeEdge) -> bool {
        if !touch.has_grab(serial) {
            return false;
        }
        let Some(start_data) = touch.grab_start_data() else { return true };

        let Some(window) = self.window_for_surface(surface.wl_surface()) else {
            return true;
        };

        if !super::press_of_its_own(start_data.focus.as_ref(), surface.wl_surface()) {
            return true;
        }
        let Some(from) = self.begin_resize(&window, edges.into()) else { return true };
        let grab = TouchResizeSurfaceGrab { start_data, window, from, last_window_size: from.initial_window_size };

        touch.set_grab(self, grab, serial);
        true
    }

    pub(crate) fn unconstrain_popup(&self, popup: &PopupSurface) {
        let Ok(root) = find_popup_root_surface(&PopupKind::Xdg(popup.clone())) else {
            return;
        };
        let Some(window) = self.window_for_surface(&root) else {
            return self.unconstrain_layer_popup(popup, &root);
        };

        let screens = self.space.outputs_for_element(&window);
        let Some(outputs_geo) = screens.iter().filter_map(|o| self.space.output_geometry(o)).reduce(|a, b| a.merge(b)) else {
            return;
        };
        let Some(window_geo) = self.space.element_geometry(&window) else { return };

        let mut target = outputs_geo;
        target.loc -= get_popup_toplevel_coords(&PopupKind::Xdg(popup.clone()));
        target.loc -= window_geo.loc;

        popup.with_pending_state(|state| {
            state.geometry = state.positioner.get_unconstrained_geometry(target);
        });
    }

    fn unconstrain_layer_popup(&self, popup: &PopupSurface, root: &WlSurface) {
        let Some((output_size, layer_loc)) = self.space.outputs().find_map(|o| {
            let map = smithay::desktop::layer_map_for_output(o);
            let layer = map.layer_for_surface(root, smithay::desktop::WindowSurfaceType::TOPLEVEL)?;
            Some((self.space.output_geometry(o)?.size, map.layer_geometry(layer)?.loc))
        }) else {
            return;
        };
        let mut target = Rectangle::from_size(output_size);
        target.loc -= get_popup_toplevel_coords(&PopupKind::Xdg(popup.clone()));
        target.loc -= layer_loc;
        popup.with_pending_state(|state| {
            state.geometry = state.positioner.get_unconstrained_geometry(target);
        });
    }
}

#[derive(Default)]
struct SizeBeforeFullScreen(std::cell::Cell<Option<smithay::utils::Size<i32, Logical>>>);

fn resize_acknowledged(surface: &WlSurface, acked: Serial) {
    let was_resizing = with_states(surface, |states| {
        states.data_map.get::<XdgToplevelSurfaceData>()
            .and_then(|d| d.lock().ok().map(|d| d.current.states.contains(xdg_toplevel::State::Resizing)))
            .unwrap_or(false)
    });
    with_states(surface, |states| {
        let Some(data) = states.data_map.get::<RefCell<SurfaceData>>() else { return };
        let mut data = data.borrow_mut();
        if let ResizeState::WaitingForFinalAck(resize_data, serial) = data.resize_state {
            if acked >= serial && was_resizing {
                data.resize_state = ResizeState::WaitingForCommit(resize_data);
            }
        }
    });
}

fn known_seat<S>(found: Option<S>) -> Option<S> {
    if found.is_none() {
        tracing::debug!("request names a seat the compositor does not know; ignored");
    }
    found
}

fn popup_serial_allowed(serial: Serial, focused: bool, held: bool, enters: [Option<Serial>; 2], now: Serial) -> bool {
    focused && (held || (now.is_no_older_than(&serial) && enters.iter().flatten().any(|enter| serial.is_no_older_than(enter))))
}

#[cfg(test)]
mod popup_grab_tests {
    use super::popup_serial_allowed;
    use smithay::utils::Serial;

    #[test]
    fn a_popup_grab_with_a_made_up_serial_is_refused() {
        let (enter, press, now) = (Serial::from(10), Serial::from(12), Serial::from(20));
        assert!(popup_serial_allowed(press, true, true, [None, None], now));
        assert!(popup_serial_allowed(press, true, false, [Some(enter), None], now));
        assert!(popup_serial_allowed(press, true, false, [None, Some(enter)], now));
        assert!(!popup_serial_allowed(press, true, false, [None, None], now));
        assert!(!popup_serial_allowed(press, false, true, [Some(enter), Some(enter)], now));
        assert!(!popup_serial_allowed(Serial::from(5), true, false, [Some(enter), Some(enter)], now));
        assert!(!popup_serial_allowed(Serial::from(25), true, false, [Some(enter), None], now));
    }
}

#[cfg(test)]
mod seat_tests {
    use super::known_seat;

    #[test]
    fn a_request_naming_an_unknown_seat_is_ignored() {
        assert_eq!(known_seat::<u8>(None), None);
        assert_eq!(known_seat(Some(3u8)), Some(3));
    }
}
