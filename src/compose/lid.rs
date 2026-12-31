// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! The laptop's own panel while its lid is shut: with another screen on, it
//! is taken out of the arrangement, so no window or pointer goes onto a
//! screen nobody sees, and it is put back as it was when the lid opens or
//! the other screens go. What Settings saved is never touched. With no other
//! screen on, nothing is done: sleeping is the ring's (src/ring/lid.rs).

use trindle_shared::screen_scale::built_in_connector;
use smithay::{
    input::pointer::MotionEvent,
    utils::SERIAL_COUNTER,
};

use crate::{
    protocols::screens::{ScreenFacts, ScreenPlan},
    state::{Backend, Compose},
};

#[derive(Debug, PartialEq)]
pub enum Step {
    Nothing,
    Shelve { off: ScreenPlan, back: ScreenPlan },
    Restore(ScreenPlan),
    Forget,
}

#[derive(Debug, Default)]
pub struct Lid {
    closed: bool,
    known: bool,
    shelved: Option<ScreenPlan>,
}

impl Lid {
    pub fn set(&mut self, closed: bool) {
        self.closed = closed;
        self.known = true;
    }

    pub fn learn(&mut self, read: impl FnOnce() -> Option<bool>) {
        if !self.known {
            self.known = true;
            self.closed = read().unwrap_or(false);
        }
    }

    pub fn next(&self, heads: &[ScreenFacts]) -> Step {
        let other_on = |name: &str| heads.iter().any(|h| h.on && h.name != name);
        if let Some(back) = &self.shelved {
            return match heads.iter().any(|h| h.name == back.name) {
                false => Step::Forget,
                true if self.closed && other_on(&back.name) => Step::Nothing,
                true => Step::Restore(back.clone()),
            };
        }
        if !self.closed {
            return Step::Nothing;
        }
        let Some(panel) = heads.iter().find(|h| h.on && built_in_connector(&h.name)) else {
            return Step::Nothing;
        };
        if !other_on(&panel.name) {
            return Step::Nothing;
        }
        Step::Shelve { off: plan(panel, false), back: plan(panel, true) }
    }

    pub fn done(&mut self, step: Step) {
        match step {
            Step::Shelve { back, .. } => self.shelved = Some(back),
            Step::Restore(_) | Step::Forget => self.shelved = None,
            Step::Nothing => {}
        }
    }
}

fn plan(head: &ScreenFacts, on: bool) -> ScreenPlan {
    ScreenPlan {
        name: head.name.clone(),
        on,
        mode: None,
        position: head.position,
        turn: head.turn,
        scale: head.scale,
        varies_rate: head.varies_rate,
    }
}

impl<BackendData: Backend + 'static> Compose<BackendData> {
    pub fn lid_changed(&mut self, closed: bool) {
        self.lid.set(closed);
        self.lid_reconcile();
    }

    pub fn lid_reconcile(&mut self) {
        self.lid.learn(|| trindle_shared::lid_state::closed_in(trindle_shared::lid_state::LID_STATES));
        let step = self.lid.next(&BackendData::output_heads(self));
        let plan = match &step {
            Step::Shelve { off, .. } => off.clone(),
            Step::Restore(back) => back.clone(),
            Step::Forget => {
                self.lid.done(step);
                return;
            }
            Step::Nothing => return,
        };
        if let Err(err) = BackendData::apply_output_config(self, std::slice::from_ref(&plan), false) {
            tracing::warn!("the laptop's panel was not moved for the lid: {err}");
            return;
        }
        self.lid.done(step);
        self.pointer_onto_a_screen();
        self.refresh_screens();
    }

    fn pointer_onto_a_screen(&mut self) {
        let at = self.pointer.current_location();
        let to = self.clamp_coords(at);
        if to == at {
            return;
        }
        let pointer = self.pointer.clone();
        let under = self.surface_under(to);
        pointer.motion(
            self,
            under,
            &MotionEvent { location: to, serial: SERIAL_COUNTER.next_serial(), time: self.clock.now().as_millis() },
        );
        pointer.frame(self);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smithay::utils::Transform;

    fn head(name: &str, on: bool, x: i32) -> ScreenFacts {
        ScreenFacts {
            name: name.into(),
            description: String::new(),
            make: String::new(),
            model: String::new(),
            serial: None,
            size_mm: None,
            modes: Vec::new(),
            on,
            mode: Some(0),
            position: (x, 0),
            turn: Transform::_90,
            scale: 1.5,
            varies_rate: true,
        }
    }

    fn shut(heads: &[ScreenFacts]) -> (Lid, Step) {
        let mut lid = Lid::default();
        lid.set(true);
        let step = lid.next(heads);
        (lid, step)
    }

    #[test]
    fn a_shut_lid_with_another_screen_on_takes_the_panel_out() {
        let (_, step) = shut(&[head("DP-2", true, 0), head("eDP-1", true, 1920)]);
        let Step::Shelve { off, back } = step else { panic!("the panel stayed in: {step:?}") };
        assert_eq!((off.name.as_str(), off.on), ("eDP-1", false));
        assert_eq!((back.name.as_str(), back.on, back.position), ("eDP-1", true, (1920, 0)));
        assert_eq!((back.turn, back.scale, back.varies_rate), (Transform::_90, 1.5, true));
    }

    #[test]
    fn with_no_other_screen_on_nothing_is_done() {
        assert_eq!(shut(&[head("eDP-1", true, 0)]).1, Step::Nothing);
        assert_eq!(shut(&[head("eDP-1", true, 0), head("DP-2", false, 1920)]).1, Step::Nothing);
    }

    #[test]
    fn a_lid_already_shut_at_start_is_read_once_and_an_event_wins_over_it() {
        let mut lid = Lid::default();
        lid.learn(|| Some(true));
        let step = lid.next(&[head("DP-2", true, 0), head("eDP-1", true, 1920)]);
        assert!(matches!(step, Step::Shelve { .. }), "booting docked with the lid shut left the panel on: {step:?}");
        lid.set(false);
        lid.learn(|| panic!("read again after an event"));
        assert_eq!(lid.next(&[head("DP-2", true, 0), head("eDP-1", true, 1920)]), Step::Nothing);
    }

    #[test]
    fn an_open_lid_leaves_the_panel_alone() {
        let lid = Lid::default();
        assert_eq!(lid.next(&[head("DP-2", true, 0), head("eDP-1", true, 1920)]), Step::Nothing);
    }

    #[test]
    fn only_a_computers_own_panel_goes() {
        assert_eq!(shut(&[head("HDMI-A-1", true, 0), head("DP-2", true, 1920)]).1, Step::Nothing);
        assert!(matches!(shut(&[head("HDMI-A-1", true, 0), head("LVDS-1", true, 1920)]).1, Step::Shelve { .. }));
        assert!(matches!(shut(&[head("HDMI-A-1", true, 0), head("DSI-1", true, 1920)]).1, Step::Shelve { .. }));
    }

    #[test]
    fn opening_the_lid_puts_the_panel_back_as_it_was() {
        let (mut lid, step) = shut(&[head("DP-2", true, 0), head("eDP-1", true, 1920)]);
        let Step::Shelve { back, .. } = &step else { panic!() };
        let back = back.clone();
        lid.done(step);
        let now = [head("DP-2", true, 0), head("eDP-1", false, 1920)];
        assert_eq!(lid.next(&now), Step::Nothing);
        lid.set(false);
        let step = lid.next(&now);
        assert_eq!(step, Step::Restore(back));
        lid.done(step);
        assert_eq!(lid.next(&now), Step::Nothing);
    }

    #[test]
    fn the_panel_comes_back_when_the_other_screens_go() {
        let (mut lid, step) = shut(&[head("DP-2", true, 0), head("eDP-1", true, 1920)]);
        lid.done(step);
        let step = lid.next(&[head("eDP-1", false, 1920)]);
        assert!(matches!(step, Step::Restore(_)), "a closed laptop was left with no screen: {step:?}");
        assert!(matches!(lid.next(&[head("DP-2", false, 0), head("eDP-1", false, 1920)]), Step::Restore(_)));
    }

    #[test]
    fn a_step_that_failed_is_tried_again_and_a_vanished_panel_is_forgotten() {
        let (mut lid, step) = shut(&[head("DP-2", true, 0), head("eDP-1", true, 1920)]);
        lid.done(step);
        lid.set(false);
        let now = [head("DP-2", true, 0), head("eDP-1", false, 1920)];
        let first = lid.next(&now);
        assert_eq!(first, lid.next(&now), "a step not done must stay to do");
        assert_eq!(lid.next(&[head("DP-2", true, 0)]), Step::Forget);
        lid.done(Step::Forget);
        assert_eq!(lid.next(&[head("DP-2", true, 0)]), Step::Nothing);
    }
}
