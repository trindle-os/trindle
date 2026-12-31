//! Counts of touches and button presses for the session log.

use crate::input_counted::{MARK, NAMES};

pub(crate) const LOG: &str = "trindle_compose::input_counts";
const EVERY_MS: u32 = 60_000;
const NEAR_MS: u32 = 10;

pub(crate) fn say(line: Option<String>) {
    if let Some(line) = line {
        tracing::info!(target: LOG, "{line}");
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Count {
    TouchDown,
    TouchLift,
    TouchCancel,
    StaleSlotAgain,
    StaleQuiet,
    StaleScreenGone,
    PressTouchpad,
    PressMouse,
    PressStick,
    PressOther,
    PadTogether,
    PadNear,
    PadApart,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Pad {
    Touchpad,
    Mouse,
    Stick,
    Other,
}

#[derive(Default, Debug)]
pub struct Counts {
    n: [u64; NAMES.len()],
    changed: bool,
    now: u32,
    written: Option<u32>,
    pad_press: Option<(u32, bool)>,
}

impl Counts {
    pub(crate) fn heard(&mut self, time: u32) {
        self.now = time;
    }

    pub(crate) fn add(&mut self, count: Count, by: usize) {
        self.n[count as usize] += by as u64;
        self.changed |= by > 0;
    }

    pub(crate) fn button(&mut self, kind: Pad, pressed: bool, time: u32) {
        self.heard(time);
        if pressed {
            let count = match kind {
                Pad::Touchpad => Count::PressTouchpad,
                Pad::Mouse => Count::PressMouse,
                Pad::Stick => Count::PressStick,
                Pad::Other => Count::PressOther,
            };
            self.add(count, 1);
        }
        if kind != Pad::Touchpad {
            return;
        }
        if pressed {
            self.pad_press = Some((time, true));
        } else if let Some((then, same_turn)) = self.pad_press.take() {
            self.add(if time.wrapping_sub(then) <= NEAR_MS { Count::PadNear } else { Count::PadApart }, 1);
            self.add(Count::PadTogether, usize::from(same_turn));
        }
    }

    pub(crate) fn turn_over(&mut self) -> Option<String> {
        if let Some((_, same_turn)) = &mut self.pad_press {
            *same_turn = false;
        }
        if self.written.is_some_and(|then| self.now.wrapping_sub(then) < EVERY_MS) {
            return None;
        }
        self.line()
    }

    pub(crate) fn line(&mut self) -> Option<String> {
        if !std::mem::take(&mut self.changed) {
            return None;
        }
        self.written = Some(self.now);
        let counts: Vec<String> = NAMES.iter().zip(self.n).map(|(name, n)| format!("{name}={n}")).collect();
        Some(format!("{MARK} {}", counts.join(" ")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scripted_run_of_input_adds_up_and_the_line_holds_only_numbers_and_fixed_words() {
        let mut counts = Counts::default();
        for count in [Count::TouchDown, Count::TouchDown, Count::TouchLift, Count::TouchCancel, Count::StaleSlotAgain, Count::StaleScreenGone] {
            counts.add(count, 1);
        }
        counts.add(Count::StaleQuiet, 2);
        for (kind, time, held) in [(Pad::Touchpad, 100, 0), (Pad::Touchpad, 200, 1), (Pad::Touchpad, 300, 90), (Pad::Mouse, 500, 0), (Pad::Stick, 600, 5), (Pad::Other, 700, 5)] {
            counts.button(kind, true, time);
            counts.button(kind, false, time + held);
        }
        counts.button(Pad::Touchpad, true, 800);
        assert!(counts.turn_over().is_some());
        counts.button(Pad::Touchpad, false, 800);
        assert_eq!(
            counts.line().unwrap(),
            "input counts: touch_down=2 touch_lift=1 touch_cancel=1 stale_slot_again=1 stale_quiet=2 stale_screen_gone=1 \
             press_touchpad=4 press_mouse=1 press_stick=1 press_other=1 pad_together=3 pad_near=3 pad_apart=1"
        );
    }

    #[test]
    fn a_line_is_written_only_after_a_change_and_no_more_than_one_in_each_interval() {
        let mut counts = Counts::default();
        assert_eq!(counts.turn_over(), None, "nothing has happened");
        let mut lines = 0;
        for time in (0..=3 * EVERY_MS).step_by(1000) {
            counts.button(Pad::Mouse, true, 5 + time);
            lines += usize::from(counts.turn_over().is_some());
        }
        assert_eq!(lines, 4, "one at once, then one as each interval passes");
        counts.heard(20 * EVERY_MS);
        assert_eq!(counts.turn_over(), None, "no change since the last line");
        assert_eq!(counts.line(), None, "nor anything left to say at the end");
    }
}
