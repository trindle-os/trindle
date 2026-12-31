// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! Older (X11) programs' windows.

use std::os::unix::io::OwnedFd;

use smithay::{
    desktop::Window,
    input::pointer::Focus,
    utils::{Logical, Point, Rectangle, SERIAL_COUNTER},
    wayland::{
        selection::{
            data_device::{
                clear_data_device_selection, current_data_device_selection_userdata,
                request_data_device_client_selection, set_data_device_selection,
            },
            primary_selection::{
                clear_primary_selection, current_primary_selection_userdata,
                request_primary_client_selection, set_primary_selection,
            },
            SelectionTarget,
        },
        xwayland_shell::{XWaylandShellHandler, XWaylandShellState},
    },
    xwayland::{
        xwm::{Reorder, ResizeEdge as X11ResizeEdge, WmWindowProperty, XwmId},
        X11Surface, X11Wm, XwmHandler,
    },
};
use tracing::{error, trace, warn};

use crate::{focus::{KeyboardFocusTarget, PointerFocusTarget}, state::Backend, Compose};

use super::placement::place_new_window;
use super::{
    FullscreenSurface, PointerMoveSurfaceGrab, TouchMoveSurfaceGrab, WindowElement,
};

impl<BackendData: Backend> XWaylandShellHandler for Compose<BackendData> {
    fn xwayland_shell_state(&mut self) -> &mut XWaylandShellState {
        &mut self.xwayland_shell_state
    }
}

impl<BackendData: Backend> XwmHandler for Compose<BackendData> {
    fn xwm_state(&mut self, xwm: XwmId) -> &mut X11Wm {
        self.rooms.wm(xwm).expect("an Xwayland window manager Trindle knows")
    }

    fn xdnd_event(&mut self, xwm: XwmId, event: smithay::xwayland::xwm::XdndEvent) {
        Compose::xdnd_event(self, xwm, event);
    }

    fn send_xdnd(&mut self, xwm: XwmId, mime_type: String, fd: OwnedFd) {
        self.xdnd_send_to_old(xwm, mime_type, fd);
    }

    fn disconnected(&mut self, xwm: XwmId) {
        self.fresh.retain(|(of, _), _| *of != Some(xwm));
        self.older_programs.forget(xwm);
        self.xdnd_lost(xwm);
        self.room_lost(xwm);
    }

    fn new_window(&mut self, _xwm: XwmId, window: X11Surface) {
        self.older_programs.made(&window);
    }
    fn new_override_redirect_window(&mut self, _xwm: XwmId, window: X11Surface) {
        self.older_programs.made(&window);
    }

    fn map_window_request(&mut self, _xwm: XwmId, window: X11Surface) {
        let _ = window.set_mapped(true);
        let decorated = window.is_decorated();
        let to_front = self.older_window_may_take_front(&window);
        let window = WindowElement(Window::new_x11_window(window));
        window.set_ssd(!decorated);
        let anchor = self.new_window_anchor();
        place_new_window(&mut self.space, anchor, &window, to_front);
        self.place_on_active_workspace(&window);
        let Some(xsurface) = window.0.x11_surface() else { return };
        let Some(loc) = self.space.element_location(&window) else {
            let _ = xsurface.configure(None);
            return;
        };
        let _ = xsurface.configure(Some(Rectangle::new(loc + window.deco_offset(), xsurface.geometry().size)));
        if !to_front {
            self.open_behind(&window);
            return;
        }
        self.fresh.insert((xsurface.xwm_id(), xsurface.window_id()), std::time::Instant::now());
        if self.question_window_has_keys(&window) {
            self.open_behind(&window);
            self.ask_attention_of(&window);
        } else if !self.opens_behind(&window) {
            self.focus_window(&window);
        }
    }

    fn map_window_notify(&mut self, _xwm: XwmId, window: X11Surface) {
        let _ = window.configure(None);
    }

    fn mapped_override_redirect_window(&mut self, _xwm: XwmId, window: X11Surface) {
        let location = window.geometry().loc;
        let window = WindowElement(Window::new_x11_window(window));
        if window.0.x11_surface().and_then(|x| x.xwm_id()).is_some_and(|id| self.rooms.is_box(id)) {
            window.0.user_data().insert_if_missing(|| super::OfABox);
        }
        self.space.map_element(window, location, false);
    }

    fn unmapped_window(&mut self, _xwm: XwmId, window: X11Surface) {
        let maybe = self
            .space
            .elements()
            .find(|e| matches!(e.0.x11_surface(), Some(w) if w == &window))
            .cloned();
        if let Some(elem) = maybe {
            crate::animate::closing(&elem);
            self.space.unmap_elem(&elem);
            self.hand_keyboard_on_from(&elem);
        }
        self.minimized.retain(|(e, _)| e.0.x11_surface() != Some(&window));
        self.hidden.retain(|(e, _)| e.0.x11_surface() != Some(&window));
        self.fresh.remove(&(window.xwm_id(), window.window_id()));
        if !window.is_override_redirect() {
            let _ = window.set_mapped(false);
        }
    }

    fn destroyed_window(&mut self, _xwm: XwmId, window: X11Surface) {
        self.older_programs.gone(&window);
    }

    fn configure_request(
        &mut self,
        _xwm: XwmId,
        window: X11Surface,
        _x: Option<i32>,
        _y: Option<i32>,
        w: Option<u32>,
        h: Option<u32>,
        _reorder: Option<Reorder>,
    ) {
        let mut geo = window.geometry();
        if self.x11_element(&window).is_some_and(|e| e.held_to_its_room()) {
            let _ = window.configure(geo);
            return;
        }
        if let Some(w) = w {
            geo.size.w = i32::try_from(w).unwrap_or(i32::MAX);
        }
        if let Some(h) = h {
            geo.size.h = i32::try_from(h).unwrap_or(i32::MAX);
        }
        let _ = window.configure(geo);
    }

    fn configure_notify(
        &mut self,
        _xwm: XwmId,
        window: X11Surface,
        geometry: Rectangle<i32, Logical>,
        _above: Option<u32>,
    ) {
        let Some(elem) = self
            .space
            .elements()
            .find(|e| matches!(e.0.x11_surface(), Some(w) if w == &window))
            .cloned()
        else {
            return;
        };
        if geometry.loc != window.geometry().loc {
            return;
        }
        let loc = geometry.loc - elem.deco_offset();
        super::place_keeping_order(&mut self.space, elem, loc);
    }

    fn maximize_request(&mut self, _xwm: XwmId, window: X11Surface) {
        self.maximize_request_x11(&window);
    }

    fn unmaximize_request(&mut self, _xwm: XwmId, window: X11Surface) {
        if let Some(elem) = self.x11_element(&window) {
            self.unmaximize(&elem);
        }
    }

    fn fullscreen_request(&mut self, _xwm: XwmId, window: X11Surface) {
        if let Some(elem) = self.x11_element(&window) {
            let elem = &elem;
            let Some(output) = self.screen_of(elem) else {
                return;
            };
            let Some(area) = self.space.output_geometry(&output) else {
                return;
            };
            let geometry = full_screen_size(&window, area);
            let output = &output;
            if !window.is_fullscreen() {
                if let Some(loc) = self.space.element_location(elem) {
                    *elem.0.user_data().get_or_insert(BeforeFullScreen::default).0.borrow_mut() = Some((loc, elem.client_size()));
                }
                if let Some(frame) = self.frame_of(elem) {
                    crate::animate::reshaping(elem, frame, area);
                }
            }
            self.leave_fullscreen_slots(elem, Some(output));

            let _ = window.set_fullscreen(true);
            self.panel_stale = true;
            elem.set_ssd(false);
            let _ = window.configure(geometry);
            output.user_data().get_or_insert(FullscreenSurface::default).set(elem.clone());
            tracing::info!(target: super::FULL_SCREEN_LOG, "an X11 window goes full screen");
        }
    }

    fn unfullscreen_request(&mut self, _xwm: XwmId, window: X11Surface) {
        if let Some(elem) = self.x11_element(&window) {
            let elem = &elem;
            let _ = window.set_fullscreen(false);
            self.panel_stale = true;
            elem.set_ssd(!window.is_decorated());
            let held_on = self.space.outputs().find(|o| {
                o.user_data()
                    .get::<FullscreenSurface>()
                    .and_then(|f| f.get())
                    .map(|w| &w == elem)
                    .unwrap_or(false)
            }).cloned();
            if let Some(output) = held_on {
                let output = &output;
                tracing::info!(target: super::FULL_SCREEN_LOG, "an X11 window leaves full screen");
                output.user_data().get::<FullscreenSurface>().unwrap().clear();
                let was = elem.0.user_data().get::<BeforeFullScreen>().and_then(|b| b.0.take());
                self.glide_from_full(elem, self.space.output_geometry(output), was.map(|(_, size)| size));
                match was {
                    _ if window.is_maximized() => self.maximize_keeping_order(elem),
                    Some((loc, size)) => {
                        let _ = window.configure(Rectangle::new(loc + elem.deco_offset(), size));
                        super::place_keeping_order(&mut self.space, elem.clone(), loc);
                    }
                    None => {
                        let _ = window.configure(self.space.element_bbox(elem));
                    }
                }
                self.backend_data.reset_buffers(output);
            }
        }
    }

    fn property_notify(&mut self, _xwm: XwmId, window: X11Surface, property: WmWindowProperty) {
        self.panel_stale = true;
        if property == WmWindowProperty::Title {
            self.keep_on_top();
        }
        if property != WmWindowProperty::EmulatedScreens || !window.is_fullscreen() {
            return;
        }
        let Some(elem) = self.x11_element(&window) else { return };
        let Some(output) = self.screen_shown_on(&elem) else { return };
        if let Some(screen) = self.space.output_geometry(&output) {
            let _ = window.configure(full_screen_size(&window, screen));
        }
    }

    fn minimize_request(&mut self, _xwm: XwmId, window: X11Surface) {
        let Some(elem) = self.x11_element(&window) else {
            let _ = window.set_iconic(true);
            return;
        };
        if self.fresh.get(&(window.xwm_id(), window.window_id())).is_some_and(|at| at.elapsed() < self.fresh_for) && !self.question_window_has_keys(&elem) {
            let _ = window.set_iconic(false);
            self.focus_window(&elem);
            return;
        }
        let _ = window.set_iconic(true);
        let has_keys = self.seat.get_keyboard().and_then(|k| k.current_focus()) == Some(KeyboardFocusTarget::Window(elem.0.clone()));
        if window.is_fullscreen() && !has_keys {
            return;
        }
        if let Some(surface) = elem.wl_surface() {
            self.set_window_minimized(&surface, true);
        }
    }

    fn unminimize_request(&mut self, _xwm: XwmId, window: X11Surface) {
        let put_away = self.minimized.iter().map(|(w, _)| w).find(|w| w.0.x11_surface() == Some(&window)).cloned();
        if let Some(elem) = put_away.filter(|_| !self.older_window_may_take_front(&window)) {
            self.ask_attention_of(&elem);
            return;
        }
        let _ = window.set_iconic(false);
        if let Some(surface) = window.wl_surface() {
            self.set_window_minimized(&surface, false);
        }
    }

    fn resize_request(&mut self, _xwm: XwmId, window: X11Surface, _button: u32, edges: X11ResizeEdge) {
        let Some(start_data) = self.pointer.grab_start_data() else { return };
        if !press_began_on(start_data.focus.as_ref(), &window) {
            return;
        }
        let Some(element) = self.x11_element(&window) else { return };
        self.start_pointer_resize(element, edges.into(), start_data, SERIAL_COUNTER.next_serial());
    }

    fn move_request(&mut self, _xwm: XwmId, window: X11Surface, _button: u32) {
        self.move_request_x11(&window)
    }

    fn allow_selection_access(&mut self, xwm: XwmId, _selection: SelectionTarget) -> bool {
        self.older_may_use_the_clipboard(xwm)
    }

    fn send_selection(&mut self, xwm: XwmId, selection: SelectionTarget, mime_type: String, fd: OwnedFd) {
        let held = self.clipboard_kinds(selection);
        if !self.older_may_use_the_clipboard(xwm) || (held.is_some() && self.rooms.offer_for(xwm, held).is_none()) {
            return;
        }
        let from = self.rooms.selection_from[crate::state::selection_slot(selection)].as_ref().map(|(id, _)| *id);
        if let Some(from) = from.filter(|f| *f != xwm) {
            let handle = self.handle.clone();
            match self.rooms.wm(from) {
                Some(other) => {
                    if let Err(err) = other.send_selection(selection, mime_type, fd, handle) {
                        warn!(?err, "could not pass a copy between two Xwayland servers");
                    }
                }
                None => warn!(?selection, "a copy was asked for, and the Xwayland that held it is gone"),
            }
            return;
        }
        match selection {
            SelectionTarget::Clipboard => {
                if let Err(err) = request_data_device_client_selection(&self.seat, mime_type, fd) {
                    error!(?err, "Failed to request current wayland clipboard for Xwayland",);
                }
            }
            SelectionTarget::Primary => {
                if let Err(err) = request_primary_client_selection(&self.seat, mime_type, fd) {
                    error!(
                        ?err,
                        "Failed to request current wayland primary selection for Xwayland",
                    );
                }
            }
        }
    }

    fn new_selection(&mut self, xwm: XwmId, selection: SelectionTarget, mime_types: Vec<String>) {
        trace!(?selection, ?mime_types, "Got Selection from X11",);
        if !self.older_may_use_the_clipboard(xwm) {
            let offer = self.rooms.offer_for(xwm, self.clipboard_kinds(selection)).or_else(|| Some(Vec::new()));
            if let Some(wm) = self.rooms.wm(xwm) {
                let _ = wm.new_selection(selection, offer);
            }
            return;
        }
        if selection == SelectionTarget::Clipboard {
            crate::state::clipboard::clipboard_from(self.rooms.is_box(xwm));
        }
        let slot = crate::state::selection_slot(selection);
        self.wayland_selection[slot] = None;
        self.rooms.selection_from[slot] = Some((xwm, mime_types.clone()));
        for (id, offer) in self.rooms.offers(&Some(mime_types.clone())).into_iter().filter(|(id, _)| *id != xwm) {
            let Some(other) = self.rooms.wm(id) else { continue };
            if let Err(err) = other.new_selection(selection, offer) {
                warn!(?err, ?selection, "Failed to set Xwayland selection");
            }
        }
        match selection {
            SelectionTarget::Clipboard => {
                set_data_device_selection(&self.display_handle, &self.seat, mime_types, ())
            }
            SelectionTarget::Primary => {
                set_primary_selection(&self.display_handle, &self.seat, mime_types, ())
            }
        }
    }

    fn cleared_selection(&mut self, xwm: XwmId, selection: SelectionTarget) {
        self.selection_cleared(xwm, selection);
    }
}

impl<BackendData: Backend> Compose<BackendData> {
    fn clipboard_kinds(&self, selection: SelectionTarget) -> Option<Vec<String>> {
        let slot = crate::state::selection_slot(selection);
        self.wayland_selection[slot].clone().or_else(|| self.rooms.selection_from[slot].as_ref().map(|(_, m)| m.clone()))
    }

    fn older_may_use_the_clipboard(&self, xwm: XwmId) -> bool {
        !self.rooms.is_box(xwm) || self.focused_window().and_then(|w| w.0.x11_surface().and_then(|x| x.xwm_id())) == Some(xwm)
    }

    pub fn selection_cleared(&mut self, xwm: XwmId, selection: SelectionTarget) {
        let slot = crate::state::selection_slot(selection);
        if self.rooms.selection_from[slot].as_ref().is_none_or(|(from, _)| *from != xwm) {
            return;
        }
        self.rooms.selection_from[slot] = None;
        for other in self.rooms.running().filter(|w| w.id() != xwm) {
            let _ = other.new_selection(selection, None);
        }
        match selection {
            SelectionTarget::Clipboard => {
                crate::state::clipboard::clipboard_from(false);
                if current_data_device_selection_userdata(&self.seat).is_some() {
                    clear_data_device_selection(&self.display_handle, &self.seat)
                }
            }
            SelectionTarget::Primary => {
                if current_primary_selection_userdata(&self.seat).is_some() {
                    clear_primary_selection(&self.display_handle, &self.seat)
                }
            }
        }
    }

    pub(crate) fn x11_element(&self, window: &X11Surface) -> Option<WindowElement> {
        self.space
            .elements()
            .find(|e| matches!(e.0.x11_surface(), Some(w) if w == window))
            .cloned()
    }

    pub fn maximize_request_x11(&mut self, window: &X11Surface) {
        if let Some(elem) = self.x11_element(window) {
            self.maximize(&elem);
        }
    }

    pub fn move_request_x11(&mut self, window: &X11Surface) {
        let by_button = self.pointer.grab_start_data().is_some_and(|s| press_began_on(s.focus.as_ref(), window));
        if let Some(touch) = self.seat.get_touch().filter(|_| !by_button) {
            if let Some(start_data) = touch.grab_start_data().filter(|s| press_began_on(s.focus.as_ref(), window)) {
                if let Some(element) = self.x11_element(window) {
                    let Some(initial_window_location) = self.space.element_location(&element) else {
                        return;
                    };

                    let grab = TouchMoveSurfaceGrab {
                        start_data,
                        window: element.clone(),
                        initial_window_location,
                        restore_pending: true,
                    };

                    touch.set_grab(self, grab, SERIAL_COUNTER.next_serial());
                    return;
                }
            }
        }

        let Some(start_data) = self.pointer.grab_start_data() else {
            return;
        };
        if !press_began_on(start_data.focus.as_ref(), window) {
            return;
        }

        let Some(element) = self.x11_element(window) else { return };
        let Some(initial_window_location) = self.space.element_location(&element) else { return };

        let grab = PointerMoveSurfaceGrab {
            start_data,
            window: element.clone(),
            initial_window_location,
            restore_pending: true,
        };

        let pointer = self.pointer.clone();
        pointer.set_grab(self, grab, SERIAL_COUNTER.next_serial(), Focus::Clear);
    }
}

#[derive(Default)]
struct BeforeFullScreen(std::cell::RefCell<Option<(Point<i32, Logical>, smithay::utils::Size<i32, Logical>)>>);

fn press_began_on(focus: Option<&(PointerFocusTarget, Point<f64, Logical>)>, window: &X11Surface) -> bool {
    match focus {
        Some((PointerFocusTarget::Ssd(bar), _)) => bar.is_of(window),
        _ => super::press_began_on(focus, window.wl_surface().as_ref()),
    }
}

pub fn full_screen_size(window: &X11Surface, screen: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
    window
        .emulated_screens()
        .into_iter()
        .find(|e| e.loc == screen.loc && e.size.w > 0 && e.size.h > 0)
        .map_or(screen, |e| Rectangle::new(screen.loc, e.size))
}
