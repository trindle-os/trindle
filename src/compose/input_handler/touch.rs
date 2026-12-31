// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! Fingers on a touch screen, and the dropping of one whose lift never came.

use crate::{input_counts::Count, state::Backend, Compose};

use smithay::{
    backend::input::TouchSlot,
    input::touch::{DownEvent, MotionEvent, UpEvent},
    utils::{Logical, Point, SERIAL_COUNTER as SCOUNTER},
    wayland::seat::WaylandFocus,
};
use tracing::info;

const STALE_TOUCH_MS: u32 = 5000;

#[derive(Debug)]
pub struct Finger {
    slot: TouchSlot,
    screen: String,
    at: Point<f64, Logical>,
    heard: u32,
}

impl<BackendData: Backend> Compose<BackendData> {
    pub(crate) fn finger_down(&mut self, slot: TouchSlot, screen: String, at: Point<f64, Logical>, time: u32) {
        self.expander.clear();
        self.counts.heard(time);
        self.counts.add(Count::TouchDown, 1);
        let Some(handle) = self.seat.get_touch() else { return };
        if self.fingers.iter().any(|f| f.slot == slot) {
            self.drop_touches(Some(Count::StaleSlotAgain));
        }
        if self.modal_keeps_back(at) {
            return;
        }
        let under = [self.surface_under(at).map(|u| u.0)];
        if self.press_on_question(&under, false) == Some(false) {
            info!("a touch on root's question was kept back: no plugged-in screen made it");
            return;
        }
        let serial = SCOUNTER.next_serial();
        self.tap_desktop(at, time, handle.is_grabbed());
        if !handle.is_grabbed() {
            self.update_keyboard_focus(at, serial);
        }
        let under = self.surface_under(at);
        let to = under.as_ref().and_then(|(f, _)| f.wl_surface().map(|s| s.into_owned()));
        self.own_press(serial.into(), to.as_ref(), true, false);
        handle.down(self, under, &DownEvent { slot, location: at, serial, time });
        self.fingers.push(Finger { slot, screen, at, heard: time });
    }

    pub(crate) fn finger_moved(&mut self, slot: TouchSlot, at: Point<f64, Logical>, time: u32) {
        let Some(handle) = self.seat.get_touch() else { return };
        let Some(finger) = self.fingers.iter_mut().find(|f| f.slot == slot) else { return };
        (finger.at, finger.heard) = (at, time);
        let under = self.surface_under(at);
        handle.motion(self, under, &MotionEvent { slot, location: at, time });
    }

    pub(crate) fn finger_up(&mut self, slot: TouchSlot, time: u32) {
        self.counts.heard(time);
        self.counts.add(Count::TouchLift, 1);
        let Some(handle) = self.seat.get_touch() else { return };
        let Some(i) = self.fingers.iter().position(|f| f.slot == slot) else { return };
        self.fingers.swap_remove(i);
        handle.up(self, &UpEvent { slot, serial: SCOUNTER.next_serial(), time });
    }

    pub(crate) fn drop_touches(&mut self, stale: Option<Count>) {
        let Some(handle) = self.seat.get_touch() else { return };
        if let Some(why) = stale {
            self.counts.add(why, self.fingers.len());
        }
        for finger in std::mem::take(&mut self.fingers) {
            let under = self.surface_under(finger.at);
            handle.motion(self, under, &MotionEvent { slot: finger.slot, location: finger.at, time: finger.heard });
        }
        handle.cancel(self);
    }

    pub(crate) fn touchscreen_gone(&mut self, screen: &str) {
        if self.fingers.iter().any(|f| f.screen == screen) {
            self.drop_touches(Some(Count::StaleScreenGone));
        }
    }

    pub(super) fn drop_quiet_touches(&mut self, time: u32) {
        if self.fingers.iter().any(|f| time.wrapping_sub(f.heard) as i32 > STALE_TOUCH_MS as i32) {
            self.drop_touches(Some(Count::StaleQuiet));
        }
    }
}
