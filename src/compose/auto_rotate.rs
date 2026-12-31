//! A tablet's own screen turns with the tablet: the accelerometer's side-up word (iio-sensor-proxy, common/rotation.rs) becomes a turn of the built-in screen, unless the switch in Display settings holds it.
// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.

use smithay::reexports::calloop::channel::{self, Event};
use smithay::utils::Transform;
use tracing::{info, warn};

use crate::files;
use trindle_shared::screen_scale::built_in_connector;
use crate::protocols::screens::{resolve, ScreenFacts, ScreenPlan, ScreensHandler, Wish};
use crate::rotation;
use crate::state::{Backend, Compose};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Held {
    screen: String,
    base: u8,
    given: Transform,
}

fn quarters_of(turn: Transform) -> Option<u8> {
    match turn {
        Transform::Normal => Some(0),
        Transform::_90 => Some(1),
        Transform::_180 => Some(2),
        Transform::_270 => Some(3),
        _ => None,
    }
}

fn turn_of(quarters: u8) -> Transform {
    [Transform::Normal, Transform::_90, Transform::_180, Transform::_270][usize::from(quarters % 4)]
}

pub(crate) fn plan_for(now: &[ScreenFacts], held: Option<&Held>, sensor: u8) -> Option<(Vec<ScreenPlan>, Held)> {
    let screen = now.iter().find(|f| f.on && built_in_connector(&f.name))?;
    let here = quarters_of(screen.turn)?;
    let base = match held {
        Some(h) if h.screen == screen.name && h.given == screen.turn => h.base,
        _ => here,
    };
    let to = turn_of(rotation::turned(base, sensor));
    let kept = Held { screen: screen.name.clone(), base, given: to };
    if to == screen.turn {
        return None;
    }
    let wishes: Vec<Wish> = now.iter().map(|f| {
        let keep = Wish::keeping(f);
        match (f.on, f.name == screen.name) {
            (false, _) => Wish { on: false, ..keep },
            (true, true) => Wish { turn: to as u32, ..keep },
            (true, false) => keep,
        }
    }).collect();
    Some((resolve(now, &wishes).ok()?, kept))
}

impl<B: Backend + 'static> Compose<B> {
    pub fn watch_rotation(&mut self) {
        let (tx, rx) = channel::channel::<u8>();
        let started = std::thread::Builder::new().name("auto-rotate".into()).spawn(move || {
            let Ok(bus) = zbus::blocking::Connection::system() else { return };
            if !rotation::has_sensor(&bus) {
                return;
            }
            info!("the screen turns with the tablet");
            if let Err(e) = rotation::follow(&bus, |q| tx.send(q).is_ok()) {
                warn!("the tablet's sensor stopped being followed: {e}");
            }
        });
        if let Err(e) = started {
            warn!("the screen does not turn with the tablet: {e}");
            return;
        }
        let mut held = None;
        if let Err(e) = self.handle.insert_source(rx, move |event, _, state| {
            if let Event::Msg(sensor) = event {
                state.turn_with_tablet(sensor, &mut held);
            }
        }) {
            warn!("the tablet's sensor could not be put on the loop: {e}");
        }
    }

    fn turn_with_tablet(&mut self, sensor: u8, held: &mut Option<Held>) {
        if !rotation::wanted(&files::setting(rotation::SETTING)) {
            return;
        }
        let Some((plan, kept)) = plan_for(&self.screens_now(), held.as_ref(), sensor) else { return };
        match self.arrange(&plan, false) {
            Ok(()) => {
                *held = Some(kept);
                self.refresh_screens();
            }
            Err(e) => warn!("the screen could not turn with the tablet: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocols::screens::ScreenMode;

    fn screen(name: &str, on: bool, turn: Transform) -> ScreenFacts {
        ScreenFacts {
            name: name.into(), description: String::new(), make: String::new(), model: String::new(), serial: None, size_mm: None,
            modes: vec![ScreenMode { width: 1920, height: 1200, millihertz: 60000, preferred: true }],
            on, mode: on.then_some(0), position: (0, 0), turn, scale: 1.0, varies_rate: false,
        }
    }

    #[test]
    fn the_built_in_screen_turns_for_the_side_that_is_up_and_no_other_does() {
        let now = [screen("HDMI-A-1", true, Transform::Normal), screen("eDP-1", true, Transform::Normal)];
        let (plan, held) = plan_for(&now, None, 1).expect("a turn");
        assert_eq!(plan.iter().map(|p| (p.name.as_str(), p.turn)).collect::<Vec<_>>(), [("HDMI-A-1", Transform::Normal), ("eDP-1", Transform::_90)]);
        assert_eq!(held.given, Transform::_90);
        assert!(plan_for(&now, None, 0).is_none(), "upright already");
    }

    #[test]
    fn a_panel_fitted_turned_keeps_its_own_turn_under_the_sensor() {
        let now = [screen("DSI-1", true, Transform::_90)];
        let (plan, held) = plan_for(&now, None, 2).unwrap();
        assert_eq!(plan[0].turn, Transform::_270);
        let back = [screen("DSI-1", true, plan[0].turn)];
        assert_eq!(plan_for(&back, Some(&held), 0).unwrap().0[0].turn, Transform::_90, "back to how it was fitted");
    }

    #[test]
    fn a_turn_chosen_in_settings_becomes_the_new_start() {
        let now = [screen("eDP-1", true, Transform::_90)];
        let (_, held) = plan_for(&now, None, 3).unwrap();
        let chosen = [screen("eDP-1", true, Transform::_180)];
        assert_eq!(plan_for(&chosen, Some(&held), 1).unwrap().0[0].turn, Transform::_270);
    }

    #[test]
    fn nothing_turns_without_a_built_in_screen_that_is_on() {
        assert!(plan_for(&[screen("HDMI-A-1", true, Transform::Normal)], None, 1).is_none());
        assert!(plan_for(&[screen("eDP-1", false, Transform::Normal), screen("HDMI-A-1", true, Transform::Normal)], None, 1).is_none());
        assert!(plan_for(&[screen("eDP-1", true, Transform::Flipped)], None, 1).is_none());
        assert!(plan_for(&[], None, 1).is_none());
    }
}
