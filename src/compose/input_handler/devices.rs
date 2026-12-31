// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! Devices read from the kernel: the libinput door, tablets, gestures and touch screens.

use super::{doors::{is_activity, moves_pointer, presses}, sender, KeyAction};
use crate::{focus::PointerFocusTarget, input_counts::{Count, Pad}, udev::UdevData, Compose};

use smithay::{
    backend::{
        input::{
            AbsolutePositionEvent, ButtonState, Device, DeviceCapability, Event, GestureBeginEvent,
            GestureEndEvent, GesturePinchUpdateEvent as _, GestureSwipeUpdateEvent as _,
            InputBackend, InputEvent, PointerButtonEvent, ProximityState, Switch, SwitchState, SwitchToggleEvent, TabletToolButtonEvent, TabletToolEvent,
            TabletToolProximityEvent, TabletToolTipEvent, TabletToolTipState, TouchEvent,
        },
        session::Session,
    },
    input::{
        pointer::{
            GestureHoldBeginEvent, GestureHoldEndEvent, GesturePinchBeginEvent,
            GesturePinchEndEvent, GesturePinchUpdateEvent, GestureSwipeBeginEvent,
            GestureSwipeEndEvent, GestureSwipeUpdateEvent, MotionEvent,
        },
    },
    reexports::wayland_server::DisplayHandle,
    utils::{Logical, Point, SERIAL_COUNTER as SCOUNTER},
    wayland::{seat::WaylandFocus, tablet_manager::{TabletDescriptor, TabletSeatTrait}},
};
use crate::touch_screen::{area_of_device, keep_shape, screen_for, Choice};
use smithay::reexports::input::{Device as LibinputDevice, ScrollMethod};
use tracing::{error, info};

fn kind_of(device: &LibinputDevice) -> Pad {
    if device.config_tap_finger_count() > 0 {
        Pad::Touchpad
    } else if device.config_scroll_default_method() == Some(ScrollMethod::OnButtonDown) {
        Pad::Stick
    } else if Device::has_capability(device, DeviceCapability::Pointer) {
        Pad::Mouse
    } else {
        Pad::Other
    }
}

impl Compose<UdevData> {
    pub fn process_input_event<B: InputBackend<Device = LibinputDevice>>(&mut self, dh: &DisplayHandle, event: InputEvent<B>) {
        let bluetooth = self.from_unmarked_bluetooth(&event);
        if self.from_a_program_not_allowed(&event) && !(bluetooth && self.screen_first()) {
            self.by_a_program_from(bluetooth, |state| state.device_event(dh, event));
            return;
        }
        let moves = moves_pointer(&event);
        let plugged = bluetooth || sender(&event).is_some_and(|d| self.keys_changed.plugged_in(&d.id()));
        let held = self.is_locked() && sender(&event).is_some_and(|d| self.backend_data.newcomers.is_held(&d.id()));
        let pressed = presses(&event) && !held;
        let ms = super::doors::input_ms(&event);
        self.through_door(plugged, moves, pressed, |state| state.by_hand(moves, ms, |state| state.device_event(dh, event)));
    }

    fn device_event<B: InputBackend<Device = LibinputDevice>>(&mut self, dh: &DisplayHandle, event: InputEvent<B>) {
        if self.is_locked() {
            if let Some(device) = sender::<B>(&event) {
                if self.backend_data.newcomers.is_held(&device.id()) {
                    return;
                }
            }
        }
        if is_activity(&event) {
            self.notify_activity();
        }
        if crate::capture::Taken::from_event(&event).is_some_and(|did| self.captured(did)) {
            return;
        }
        self.keys_device(&event);
        if self.kept_from_a_program(&event) {
            return;
        }
        if let Some(console) = self.through_table(&event) {
            if let Some(vt) = console {
                self.switch_console(vt);
            }
            return;
        }
        if let InputEvent::PointerAxis { .. } = event {
            self.keys_before_scroll();
        }
        self.dispatch_device_event(dh, event);
    }

    fn dispatch_device_event<B: InputBackend<Device = LibinputDevice>>(&mut self, dh: &DisplayHandle, event: InputEvent<B>) {
        match event {
            InputEvent::Keyboard { event, .. } => match self.keyboard_key_to_action::<B>(event) {
                KeyAction::VtSwitch(vt) => self.switch_console(vt),
                action => self.process_common_key_action(action),
            },
            InputEvent::PointerMotion { event, .. } => self.on_pointer_move::<B>(event),
            InputEvent::PointerMotionAbsolute { event, .. } => self.on_pointer_move_absolute::<B>(event),
            InputEvent::PointerButton { event, .. } => {
                let pressed = event.state() == ButtonState::Pressed;
                self.counts.button(kind_of(&event.device()), pressed, event.time_msec());
                self.on_pointer_button::<B>(event);
            }
            InputEvent::PointerAxis { event, .. } => self.on_pointer_axis::<B>(event),
            InputEvent::TabletToolAxis { event, .. } => self.on_tablet_tool_axis::<B>(event),
            InputEvent::TabletToolProximity { event, .. } => self.on_tablet_tool_proximity::<B>(dh, event),
            InputEvent::TabletToolTip { event, .. } => self.on_tablet_tool_tip::<B>(event),
            InputEvent::TabletToolButton { event, .. } => self.on_tablet_button::<B>(event),
            InputEvent::GestureSwipeBegin { event, .. } => self.on_gesture_swipe_begin::<B>(event),
            InputEvent::GestureSwipeUpdate { event, .. } => self.on_gesture_swipe_update::<B>(event),
            InputEvent::GestureSwipeEnd { event, .. } => self.on_gesture_swipe_end::<B>(event),
            InputEvent::GesturePinchBegin { event, .. } => self.on_gesture_pinch_begin::<B>(event),
            InputEvent::GesturePinchUpdate { event, .. } => self.on_gesture_pinch_update::<B>(event),
            InputEvent::GesturePinchEnd { event, .. } => self.on_gesture_pinch_end::<B>(event),
            InputEvent::GestureHoldBegin { event, .. } => self.on_gesture_hold_begin::<B>(event),
            InputEvent::GestureHoldEnd { event, .. } => self.on_gesture_hold_end::<B>(event),

            InputEvent::SwitchToggle { event } => {
                if event.switch() == Some(Switch::Lid) {
                    self.lid_changed(event.state() == SwitchState::On);
                }
            }

            InputEvent::TouchDown { event } => self.on_touch_down::<B>(event),
            InputEvent::TouchUp { event } => self.on_touch_up::<B>(event),
            InputEvent::TouchMotion { event } => self.on_touch_motion::<B>(event),
            InputEvent::TouchFrame { event } => self.on_touch_frame::<B>(event),
            InputEvent::TouchCancel { event } => self.on_touch_cancel::<B>(event),

            InputEvent::DeviceAdded { device } => self.add_input_device(dh, &device),
            InputEvent::DeviceRemoved { device } => self.remove_input_device(&device),
            _ => {}
        }
    }

    fn add_input_device<D: Device>(&mut self, dh: &DisplayHandle, device: &D) {
        if device.has_capability(DeviceCapability::TabletTool) {
            self.seat
                .tablet_seat()
                .add_tablet::<Self>(dh, &TabletDescriptor::from(device));
        }
        if device.has_capability(DeviceCapability::Touch) && self.seat.get_touch().is_none() {
            self.seat.add_touch();
        }
    }

    fn remove_input_device<D: Device>(&mut self, device: &D) {
        if device.has_capability(DeviceCapability::Touch) {
            self.touchscreen_gone(&device.id());
        }
        if !device.has_capability(DeviceCapability::TabletTool) {
            return;
        }
        let tablet_seat = self.seat.tablet_seat();

        tablet_seat.remove_tablet(&TabletDescriptor::from(device));

        if tablet_seat.count_tablets() == 0 {
            tablet_seat.clear_tools();
        }
    }

    fn switch_console(&mut self, vt: i32) {
        info!(to = vt, "Trying to switch vt");
        if let Err(err) = self.backend_data.session.change_vt(vt) {
            error!(vt, "Error switching vt: {}", err);
        }
    }

    fn pen_under(&self, location: Point<f64, Logical>) -> Option<(PointerFocusTarget, Point<f64, Logical>)> {
        if self.is_locked() {
            return self.lock_only_under(location);
        }
        self.surface_under(location)
    }

    fn on_tablet_tool_axis<B: InputBackend<Device = LibinputDevice>>(&mut self, evt: B::TabletToolAxisEvent) {
        let tablet_seat = self.seat.tablet_seat();

        if let Some(pointer_location) = self.touch_location_transformed(&evt) {
            let pointer = self.pointer.clone();
            let under = self.pen_under(pointer_location);
            let tablet = tablet_seat.get_tablet(&TabletDescriptor::from(&evt.device()));
            let tool = tablet_seat.get_tool(&evt.tool());

            pointer.motion(
                self,
                under.clone(),
                &MotionEvent {
                    location: pointer_location,
                    serial: SCOUNTER.next_serial(),
                    time: self.clock.now().as_millis(),
                },
            );

            if let (Some(tablet), Some(tool)) = (tablet, tool) {
                if evt.pressure_has_changed() {
                    tool.pressure(evt.pressure());
                }
                if evt.distance_has_changed() {
                    tool.distance(evt.distance());
                }
                if evt.tilt_has_changed() {
                    tool.tilt(evt.tilt());
                }
                if evt.slider_has_changed() {
                    tool.slider_position(evt.slider_position());
                }
                if evt.rotation_has_changed() {
                    tool.rotation(evt.rotation());
                }
                if evt.wheel_has_changed() {
                    tool.wheel(evt.wheel_delta(), evt.wheel_delta_discrete());
                }

                tool.motion(
                    pointer_location,
                    under.and_then(|(f, loc)| f.wl_surface().map(|s| (s.into_owned(), loc))),
                    &tablet,
                    SCOUNTER.next_serial(),
                    evt.time_msec(),
                );
            }

            pointer.frame(self);
        }
    }

    fn on_tablet_tool_proximity<B: InputBackend<Device = LibinputDevice>>(
        &mut self,
        dh: &DisplayHandle,
        evt: B::TabletToolProximityEvent,
    ) {
        let tablet_seat = self.seat.tablet_seat();

        if let Some(pointer_location) = self.touch_location_transformed(&evt) {
            let tool = evt.tool();
            tablet_seat.add_tool::<Self>(self, dh, &tool);

            let pointer = self.pointer.clone();
            let under = self.pen_under(pointer_location);
            let tablet = tablet_seat.get_tablet(&TabletDescriptor::from(&evt.device()));
            let tool = tablet_seat.get_tool(&tool);

            pointer.motion(
                self,
                under.clone(),
                &MotionEvent {
                    location: pointer_location,
                    serial: SCOUNTER.next_serial(),
                    time: evt.time_msec(),
                },
            );
            pointer.frame(self);

            if let (Some(under), Some(tablet), Some(tool)) = (
                under.and_then(|(f, loc)| f.wl_surface().map(|s| (s.into_owned(), loc))),
                tablet,
                tool,
            ) {
                match evt.state() {
                    ProximityState::In => tool.proximity_in(
                        pointer_location,
                        under,
                        &tablet,
                        SCOUNTER.next_serial(),
                        evt.time_msec(),
                    ),
                    ProximityState::Out => tool.proximity_out(evt.time_msec()),
                }
            }
        }
    }

    fn pen_kept_from_question(&mut self) -> bool {
        let targets = [self.surface_under(self.pointer.current_location()).map(|u| u.0), self.pointer.current_focus()];
        self.press_on_question(&targets, true) == Some(false)
    }

    fn on_tablet_tool_tip<B: InputBackend<Device = LibinputDevice>>(&mut self, evt: B::TabletToolTipEvent) {
        if evt.tip_state() == TabletToolTipState::Down && self.pen_kept_from_question() {
            return;
        }
        let tool = self.seat.tablet_seat().get_tool(&evt.tool());

        if let Some(tool) = tool {
            match evt.tip_state() {
                TabletToolTipState::Down => {
                    let serial = SCOUNTER.next_serial();
                    tool.tip_down(serial, evt.time_msec());

                    self.update_keyboard_focus(self.pointer.current_location(), serial);
                }
                TabletToolTipState::Up => {
                    tool.tip_up(evt.time_msec());
                }
            }
        }
    }

    fn on_tablet_button<B: InputBackend<Device = LibinputDevice>>(&mut self, evt: B::TabletToolButtonEvent) {
        if evt.button_state() == smithay::backend::input::ButtonState::Pressed && self.pen_kept_from_question() {
            return;
        }
        let tool = self.seat.tablet_seat().get_tool(&evt.tool());

        if let Some(tool) = tool {
            tool.button(
                evt.button(),
                evt.button_state(),
                SCOUNTER.next_serial(),
                evt.time_msec(),
            );
        }
    }

    fn on_gesture_swipe_begin<B: InputBackend<Device = LibinputDevice>>(&mut self, evt: B::GestureSwipeBeginEvent) {
        let serial = SCOUNTER.next_serial();
        let pointer = self.pointer.clone();
        pointer.gesture_swipe_begin(
            self,
            &GestureSwipeBeginEvent {
                serial,
                time: evt.time_msec(),
                fingers: evt.fingers(),
            },
        );
    }

    fn on_gesture_swipe_update<B: InputBackend<Device = LibinputDevice>>(&mut self, evt: B::GestureSwipeUpdateEvent) {
        let pointer = self.pointer.clone();
        pointer.gesture_swipe_update(
            self,
            &GestureSwipeUpdateEvent {
                time: evt.time_msec(),
                delta: evt.delta(),
            },
        );
    }

    fn on_gesture_swipe_end<B: InputBackend<Device = LibinputDevice>>(&mut self, evt: B::GestureSwipeEndEvent) {
        let serial = SCOUNTER.next_serial();
        let pointer = self.pointer.clone();
        pointer.gesture_swipe_end(
            self,
            &GestureSwipeEndEvent {
                serial,
                time: evt.time_msec(),
                cancelled: evt.cancelled(),
            },
        );
    }

    fn on_gesture_pinch_begin<B: InputBackend<Device = LibinputDevice>>(&mut self, evt: B::GesturePinchBeginEvent) {
        let serial = SCOUNTER.next_serial();
        let pointer = self.pointer.clone();
        pointer.gesture_pinch_begin(
            self,
            &GesturePinchBeginEvent {
                serial,
                time: evt.time_msec(),
                fingers: evt.fingers(),
            },
        );
    }

    fn on_gesture_pinch_update<B: InputBackend<Device = LibinputDevice>>(&mut self, evt: B::GesturePinchUpdateEvent) {
        let pointer = self.pointer.clone();
        pointer.gesture_pinch_update(
            self,
            &GesturePinchUpdateEvent {
                time: evt.time_msec(),
                delta: evt.delta(),
                scale: evt.scale(),
                rotation: evt.rotation(),
            },
        );
    }

    fn on_gesture_pinch_end<B: InputBackend<Device = LibinputDevice>>(&mut self, evt: B::GesturePinchEndEvent) {
        let serial = SCOUNTER.next_serial();
        let pointer = self.pointer.clone();
        pointer.gesture_pinch_end(
            self,
            &GesturePinchEndEvent {
                serial,
                time: evt.time_msec(),
                cancelled: evt.cancelled(),
            },
        );
    }

    fn on_gesture_hold_begin<B: InputBackend<Device = LibinputDevice>>(&mut self, evt: B::GestureHoldBeginEvent) {
        let serial = SCOUNTER.next_serial();
        let pointer = self.pointer.clone();
        pointer.gesture_hold_begin(
            self,
            &GestureHoldBeginEvent {
                serial,
                time: evt.time_msec(),
                fingers: evt.fingers(),
            },
        );
    }

    fn on_gesture_hold_end<B: InputBackend<Device = LibinputDevice>>(&mut self, evt: B::GestureHoldEndEvent) {
        let serial = SCOUNTER.next_serial();
        let pointer = self.pointer.clone();
        pointer.gesture_hold_end(
            self,
            &GestureHoldEndEvent {
                serial,
                time: evt.time_msec(),
                cancelled: evt.cancelled(),
            },
        );
    }

    fn touch_location_transformed<B: InputBackend<Device = LibinputDevice>, E: AbsolutePositionEvent<B>>(
        &self,
        evt: &E,
    ) -> Option<Point<f64, Logical>> {
        let area = area_of_device(&evt.device());
        let outputs: Vec<_> = self.space.outputs().collect();
        let names: Vec<String> = outputs.iter().map(|o| o.name()).collect();
        let choices: Vec<Choice> = outputs
            .iter()
            .zip(&names)
            .map(|(o, name)| {
                let mm = o.physical_properties().size;
                Choice { name, size_mm: (mm.w, mm.h) }
            })
            .collect();
        let found = screen_for(&choices, &area, self.config.touch_screens.get(&area.key).map(String::as_str))?;
        let output = *outputs.get(found.index)?;
        let output_geometry = self.space.output_geometry(output)?;

        let transform = output.current_transform();
        let size = transform.invert().transform_size(output_geometry.size);
        let mut at = evt.position_transformed(size);
        if !found.its_own {
            if let Some(tablet) = area.size_mm {
                let (w, h) = (f64::from(size.w), f64::from(size.h));
                let kept = keep_shape((at.x / w, at.y / h), tablet, (w, h));
                at = (kept.0 * w, kept.1 * h).into();
            }
        }
        Some(transform.transform_point_in(at, &size.to_f64()) + output_geometry.loc.to_f64())
    }

    fn on_touch_down<B: InputBackend<Device = LibinputDevice>>(&mut self, evt: B::TouchDownEvent) {
        let Some(at) = self.touch_location_transformed(&evt) else { return };
        self.finger_down(evt.slot(), evt.device().id(), at, evt.time_msec());
    }
    fn on_touch_up<B: InputBackend<Device = LibinputDevice>>(&mut self, evt: B::TouchUpEvent) {
        self.finger_up(evt.slot(), evt.time_msec());
    }
    fn on_touch_motion<B: InputBackend<Device = LibinputDevice>>(&mut self, evt: B::TouchMotionEvent) {
        let Some(at) = self.touch_location_transformed(&evt) else { return };
        self.finger_moved(evt.slot(), at, evt.time_msec());
    }
    fn on_touch_frame<B: InputBackend<Device = LibinputDevice>>(&mut self, _evt: B::TouchFrameEvent) {
        let Some(handle) = self.seat.get_touch() else {
            return;
        };
        handle.frame(self);
    }
    fn on_touch_cancel<B: InputBackend<Device = LibinputDevice>>(&mut self, _evt: B::TouchCancelEvent) {
        self.counts.add(Count::TouchCancel, 1);
        self.drop_touches(None);
    }

}
