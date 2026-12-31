// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! Resizing a window by its edges with the pointer: the edges, the state of a resize and the grab.

use std::cell::RefCell;

use smithay::{
    desktop::{space::SpaceElement, WindowSurface},
    input::pointer::{
        AxisFrame, ButtonEvent, CursorIcon, CursorImageStatus, Focus, GestureHoldBeginEvent,
        GestureHoldEndEvent, GesturePinchBeginEvent, GesturePinchEndEvent,
        GesturePinchUpdateEvent, GestureSwipeBeginEvent, GestureSwipeEndEvent,
        GestureSwipeUpdateEvent, GrabStartData as PointerGrabStartData, MotionEvent,
        PointerGrab, PointerInnerHandle, RelativeMotionEvent,
    },
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel,
        wayland_server::protocol::wl_surface::WlSurface,
    },
    utils::{IsAlive, Logical, Point, Serial, Size},
    wayland::{compositor::with_states, shell::xdg::SurfaceCachedState},
};
use smithay::{utils::Rectangle, xwayland::xwm::ResizeEdge as X11ResizeEdge};

use crate::shell::{SurfaceData, WindowElement};
use crate::{focus::PointerFocusTarget, state::{Compose, Backend}};

impl<BackendData: Backend> Compose<BackendData> {
    pub fn start_pointer_resize(
        &mut self,
        window: WindowElement,
        edges: ResizeEdge,
        start_data: PointerGrabStartData<Compose<BackendData>>,
        serial: Serial,
    ) -> bool {
        let Some(from) = self.begin_resize(&window, edges) else { return false };
        let grab = PointerResizeSurfaceGrab { start_data, window, from, last_window_size: from.initial_window_size };
        let pointer = self.pointer.clone();
        pointer.set_grab(self, grab, serial, Focus::Clear);
        self.cursor_status = CursorImageStatus::Named(edges.cursor());
        true
    }

    pub(in crate::shell) fn begin_resize(&mut self, window: &WindowElement, edges: ResizeEdge) -> Option<ResizeData> {
        if window.held_to_its_room() {
            return None;
        }
        let initial_window_location = self.space.element_location(window)?;
        let surface = window.wl_surface()?.into_owned();
        let initial_frame = window.whole_size();
        let initial_window_size = self.let_go_of_half(window).unwrap_or_else(|| window.client_size());
        let from = ResizeData { edges, initial_window_location, initial_frame, initial_window_size };
        with_states(&surface, |states| {
            let data = states.data_map.get_or_insert(|| RefCell::new(SurfaceData::default()));
            data.borrow_mut().resize_state = ResizeState::Resizing(from);
        });
        Some(from)
    }

    pub(in crate::shell) fn keep_far_edges(&mut self, window: &WindowElement) -> Option<()> {
        let stands = self.space.element_location(window)?;
        let frame = SpaceElement::geometry(window).size;
        let goes = with_states(window.wl_surface().as_deref()?, |states| {
            match states.data_map.get::<RefCell<SurfaceData>>()?.borrow().resize_state {
                ResizeState::Resizing(from) if from.edges.intersects(ResizeEdge::TOP_LEFT) => Some(from.anchored(stands, frame)),
                _ => None,
            }
        })?;
        crate::shell::place_keeping_order(&mut self.space, window.clone(), goes);
        Some(())
    }
}

impl ResizeEdge {
    pub fn cursor(self) -> CursorIcon {
        match self {
            ResizeEdge::TOP => CursorIcon::NResize,
            ResizeEdge::BOTTOM => CursorIcon::SResize,
            ResizeEdge::LEFT => CursorIcon::WResize,
            ResizeEdge::RIGHT => CursorIcon::EResize,
            ResizeEdge::TOP_LEFT => CursorIcon::NwResize,
            ResizeEdge::TOP_RIGHT => CursorIcon::NeResize,
            ResizeEdge::BOTTOM_LEFT => CursorIcon::SwResize,
            ResizeEdge::BOTTOM_RIGHT => CursorIcon::SeResize,
            _ => CursorIcon::Default,
        }
    }
}

bitflags::bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct ResizeEdge: u32 {
        const NONE = 0;
        const TOP = 1;
        const BOTTOM = 2;
        const LEFT = 4;
        const TOP_LEFT = 5;
        const BOTTOM_LEFT = 6;
        const RIGHT = 8;
        const TOP_RIGHT = 9;
        const BOTTOM_RIGHT = 10;
    }
}

impl From<xdg_toplevel::ResizeEdge> for ResizeEdge {
    #[inline]
    fn from(x: xdg_toplevel::ResizeEdge) -> Self {
        Self::from_bits(x as u32).unwrap()
    }
}

impl From<X11ResizeEdge> for ResizeEdge {
    #[inline]
    fn from(edge: X11ResizeEdge) -> Self {
        match edge {
            X11ResizeEdge::Bottom => ResizeEdge::BOTTOM,
            X11ResizeEdge::BottomLeft => ResizeEdge::BOTTOM_LEFT,
            X11ResizeEdge::BottomRight => ResizeEdge::BOTTOM_RIGHT,
            X11ResizeEdge::Left => ResizeEdge::LEFT,
            X11ResizeEdge::Right => ResizeEdge::RIGHT,
            X11ResizeEdge::Top => ResizeEdge::TOP,
            X11ResizeEdge::TopLeft => ResizeEdge::TOP_LEFT,
            X11ResizeEdge::TopRight => ResizeEdge::TOP_RIGHT,
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct ResizeData {
    pub edges: ResizeEdge,
    pub initial_window_location: Point<i32, Logical>,
    pub initial_frame: Size<i32, Logical>,
    pub initial_window_size: Size<i32, Logical>,
}

impl ResizeData {
    pub fn anchored(&self, mut at: Point<i32, Logical>, frame: Size<i32, Logical>) -> Point<i32, Logical> {
        if self.edges.intersects(ResizeEdge::LEFT) {
            at.x = self.initial_window_location.x.saturating_add(self.initial_frame.w.saturating_sub(frame.w));
        }
        if self.edges.intersects(ResizeEdge::TOP) {
            at.y = self.initial_window_location.y.saturating_add(self.initial_frame.h.saturating_sub(frame.h));
        }
        at
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Default)]
pub enum ResizeState {
    #[default]
    NotResizing,
    Resizing(ResizeData),
    WaitingForFinalAck(ResizeData, Serial),
    WaitingForCommit(ResizeData),
}

pub struct PointerResizeSurfaceGrab<BackendData: Backend + 'static> {
    pub start_data: PointerGrabStartData<Compose<BackendData>>,
    pub window: WindowElement,
    pub from: ResizeData,
    pub last_window_size: Size<i32, Logical>,
}

impl<BackendData: Backend> PointerResizeSurfaceGrab<BackendData> {
    fn resizing(&self) -> Resizing<'_> {
        Resizing { window: &self.window, from: self.from, last_window_size: self.last_window_size }
    }
}

pub(super) struct Resizing<'a> {
    pub(super) window: &'a WindowElement,
    pub(super) from: ResizeData,
    pub(super) last_window_size: Size<i32, Logical>,
}

impl Resizing<'_> {
    pub(super) fn size_for(&self, delta: Point<f64, Logical>) -> Size<i32, Logical> {
        let (mut dx, mut dy): (f64, f64) = delta.into();

        let mut new_window_width = self.from.initial_window_size.w;
        let mut new_window_height = self.from.initial_window_size.h;

        let left_right = ResizeEdge::LEFT | ResizeEdge::RIGHT;
        let top_bottom = ResizeEdge::TOP | ResizeEdge::BOTTOM;

        if self.from.edges.intersects(left_right) {
            if self.from.edges.intersects(ResizeEdge::LEFT) {
                dx = -dx;
            }

            new_window_width = (self.from.initial_window_size.w as f64 + dx) as i32;
        }

        if self.from.edges.intersects(top_bottom) {
            if self.from.edges.intersects(ResizeEdge::TOP) {
                dy = -dy;
            }

            new_window_height = (self.from.initial_window_size.h as f64 + dy) as i32;
        }

        let (min_size, max_size) = if let Some(surface) = self.window.wl_surface() {
            with_states(&surface, |states| {
                let mut guard = states.cached_state.get::<SurfaceCachedState>();
                let data = guard.current();
                (data.min_size, data.max_size)
            })
        } else {
            ((0, 0).into(), (0, 0).into())
        };

        let min_width = min_size.w.max(1);
        let min_height = min_size.h.max(1);
        let max_width = if max_size.w == 0 { i32::MAX } else { max_size.w };
        let max_height = if max_size.h == 0 { i32::MAX } else { max_size.h };

        new_window_width = new_window_width.max(min_width).min(max_width);
        new_window_height = new_window_height.max(min_height).min(max_height);

        (new_window_width, new_window_height).into()
    }

    pub(super) fn ask<BackendData: Backend>(&self, data: &mut Compose<BackendData>, size: Size<i32, Logical>) {
        match &self.window.0.underlying_surface() {
            WindowSurface::Wayland(xdg) => {
                xdg.with_pending_state(|state| {
                    state.states.set(xdg_toplevel::State::Resizing);
                    state.size = Some(size);
                });
                xdg.send_pending_configure();
            }
            WindowSurface::X11(x11) => {
                let location = self.anchor_far_edges(data, size);
                let _ = x11.configure(Rectangle::new(location + self.window.deco_offset(), size));
            }
        }
    }

    pub(super) fn finish<BackendData: Backend>(&self, data: &mut Compose<BackendData>, serial: Serial) {
        match &self.window.0.underlying_surface() {
            WindowSurface::Wayland(xdg) => {
                xdg.with_pending_state(|state| {
                    state.states.unset(xdg_toplevel::State::Resizing);
                    state.size = Some(self.last_window_size);
                });
                xdg.send_pending_configure();
                self.anchor_far_edges(data, self.window.client_size());

                let Some(live) = self.window.wl_surface() else {
                    return;
                };
                Self::next_state(&live, |resize_data| ResizeState::WaitingForFinalAck(resize_data, serial));
            }
            WindowSurface::X11(x11) => {
                let location = self.anchor_far_edges(data, self.last_window_size);
                let _ = x11.configure(Rectangle::new(location + self.window.deco_offset(), self.last_window_size));

                let Some(surface) = self.window.wl_surface() else {
                    return;
                };
                Self::next_state(&surface, ResizeState::WaitingForCommit);
            }
        }
    }

    fn anchor_far_edges<BackendData: Backend>(&self, data: &mut Compose<BackendData>, size: Size<i32, Logical>) -> Point<i32, Logical> {
        let at = data.space.element_location(self.window).unwrap_or_default();
        let location = self.from.anchored(at, size + self.window.deco_extra());
        if self.from.edges.intersects(ResizeEdge::TOP_LEFT) {
            data.space.map_element(self.window.clone(), location, true);
        }
        location
    }

    fn next_state(surface: &WlSurface, next: impl FnOnce(ResizeData) -> ResizeState) {
        with_states(surface, |states| {
            let mut data = states
                .data_map
                .get::<RefCell<SurfaceData>>()
                .unwrap()
                .borrow_mut();
            if let ResizeState::Resizing(resize_data) = data.resize_state {
                data.resize_state = next(resize_data);
            }
        });
    }
}

impl<BackendData: Backend> PointerGrab<Compose<BackendData>> for PointerResizeSurfaceGrab<BackendData> {
    fn motion(
        &mut self,
        data: &mut Compose<BackendData>,
        handle: &mut PointerInnerHandle<'_, Compose<BackendData>>,
        _focus: Option<(PointerFocusTarget, Point<f64, Logical>)>,
        event: &MotionEvent,
    ) {
        handle.motion(data, None, event);

        if !self.window.alive() {
            handle.unset_grab(self, data, event.serial, event.time, true);
            return;
        }

        let size = self.resizing().size_for(event.location - self.start_data.location);
        self.last_window_size = size;
        self.resizing().ask(data, size);
    }

    fn relative_motion(
        &mut self,
        data: &mut Compose<BackendData>,
        handle: &mut PointerInnerHandle<'_, Compose<BackendData>>,
        focus: Option<(PointerFocusTarget, Point<f64, Logical>)>,
        event: &RelativeMotionEvent,
    ) {
        handle.relative_motion(data, focus, event);
    }

    fn button(
        &mut self,
        data: &mut Compose<BackendData>,
        handle: &mut PointerInnerHandle<'_, Compose<BackendData>>,
        event: &ButtonEvent,
    ) {
        handle.button(data, event);
        if handle.current_pressed().is_empty() {
            handle.unset_grab(self, data, event.serial, event.time, true);

            if !self.window.alive() {
                return;
            }

            self.resizing().finish(data, event.serial);
        }
    }

    fn axis(
        &mut self,
        data: &mut Compose<BackendData>,
        handle: &mut PointerInnerHandle<'_, Compose<BackendData>>,
        details: AxisFrame,
    ) {
        handle.axis(data, details)
    }

    fn frame(
        &mut self,
        data: &mut Compose<BackendData>,
        handle: &mut PointerInnerHandle<'_, Compose<BackendData>>,
    ) {
        handle.frame(data);
    }

    fn gesture_swipe_begin(
        &mut self,
        data: &mut Compose<BackendData>,
        handle: &mut PointerInnerHandle<'_, Compose<BackendData>>,
        event: &GestureSwipeBeginEvent,
    ) {
        handle.gesture_swipe_begin(data, event);
    }

    fn gesture_swipe_update(
        &mut self,
        data: &mut Compose<BackendData>,
        handle: &mut PointerInnerHandle<'_, Compose<BackendData>>,
        event: &GestureSwipeUpdateEvent,
    ) {
        handle.gesture_swipe_update(data, event);
    }

    fn gesture_swipe_end(
        &mut self,
        data: &mut Compose<BackendData>,
        handle: &mut PointerInnerHandle<'_, Compose<BackendData>>,
        event: &GestureSwipeEndEvent,
    ) {
        handle.gesture_swipe_end(data, event);
    }

    fn gesture_pinch_begin(
        &mut self,
        data: &mut Compose<BackendData>,
        handle: &mut PointerInnerHandle<'_, Compose<BackendData>>,
        event: &GesturePinchBeginEvent,
    ) {
        handle.gesture_pinch_begin(data, event);
    }

    fn gesture_pinch_update(
        &mut self,
        data: &mut Compose<BackendData>,
        handle: &mut PointerInnerHandle<'_, Compose<BackendData>>,
        event: &GesturePinchUpdateEvent,
    ) {
        handle.gesture_pinch_update(data, event);
    }

    fn gesture_pinch_end(
        &mut self,
        data: &mut Compose<BackendData>,
        handle: &mut PointerInnerHandle<'_, Compose<BackendData>>,
        event: &GesturePinchEndEvent,
    ) {
        handle.gesture_pinch_end(data, event);
    }

    fn gesture_hold_begin(
        &mut self,
        data: &mut Compose<BackendData>,
        handle: &mut PointerInnerHandle<'_, Compose<BackendData>>,
        event: &GestureHoldBeginEvent,
    ) {
        handle.gesture_hold_begin(data, event);
    }

    fn gesture_hold_end(
        &mut self,
        data: &mut Compose<BackendData>,
        handle: &mut PointerInnerHandle<'_, Compose<BackendData>>,
        event: &GestureHoldEndEvent,
    ) {
        handle.gesture_hold_end(data, event);
    }

    fn start_data(&self) -> &PointerGrabStartData<Compose<BackendData>> {
        &self.start_data
    }

    fn unset(&mut self, _data: &mut Compose<BackendData>) {}
}
