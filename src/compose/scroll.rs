//! How far a scroll goes in every program.

use smithay::backend::input::AxisSource;

use crate::config::Pointer;

const CLICK: f64 = 15.0;

pub fn factor(pointer: &Pointer, source: AxisSource) -> f64 {
    match source {
        AxisSource::Finger => pointer.touchpad_scroll,
        _ => pointer.scroll,
    }
}

#[derive(Debug, PartialEq)]
pub struct Scaled {
    pub value: f64,
    pub v120: Option<i32>,
}

#[derive(Debug, Default)]
pub struct Scaler {
    carry: [f64; 2],
}

impl Scaler {
    pub fn scale(&mut self, axis: usize, factor: f64, amount: Option<f64>, v120: Option<f64>) -> Scaled {
        let value = factor * amount.unwrap_or_else(|| v120.unwrap_or(0.0) * CLICK / 120.0);
        let v120 = v120.map(|v| {
            let carry = &mut self.carry[axis];
            if *carry * v < 0.0 {
                *carry = 0.0;
            }
            let total = v * factor + *carry;
            let whole = total.trunc();
            *carry = total - whole;
            whole as i32
        });
        Scaled { value, v120 }
    }
}

const DESKTOP_STEP: f64 = 4.0 * CLICK;

const NOTCH: f64 = 120.0;

#[derive(Debug, Default)]
pub struct DesktopWheel {
    held: f64,
    spent: bool,
}

impl DesktopWheel {
    pub fn turn(&mut self, source: AxisSource, amount: Option<f64>, v120: Option<f64>) -> Option<bool> {
        let finger = source == AxisSource::Finger;
        if finger && amount == Some(0.0) {
            *self = Self::default();
            return None;
        }
        let (by, step) = match v120 {
            Some(v) if !finger => (v, NOTCH),
            _ => (amount.unwrap_or(0.0), DESKTOP_STEP),
        };
        if by * self.held < 0.0 {
            *self = Self::default();
        }
        if self.spent {
            return None;
        }
        self.held += by;
        if !self.held.is_finite() {
            self.held = 0.0;
        }
        if self.held.abs() < step {
            return None;
        }
        let forward = self.held > 0.0;
        self.held = 0.0;
        self.spent = finger;
        Some(forward)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pointer(scroll: f64, touchpad_scroll: f64) -> Pointer {
        let mut p = Pointer::load();
        p.scroll = scroll;
        p.touchpad_scroll = touchpad_scroll;
        p
    }

    #[test]
    fn each_kind_takes_its_own_speed() {
        let p = pointer(2.0, 1.5);
        assert_eq!(factor(&p, AxisSource::Wheel), 2.0);
        assert_eq!(factor(&p, AxisSource::WheelTilt), 2.0);
        assert_eq!(factor(&p, AxisSource::Continuous), 2.0);
        assert_eq!(factor(&p, AxisSource::Finger), 1.5);
    }

    #[test]
    fn a_wheel_click_moves_both_figures_alike() {
        let mut s = Scaler::default();
        assert_eq!(s.scale(1, 2.0, Some(15.0), Some(120.0)), Scaled { value: 30.0, v120: Some(240) });
        assert_eq!(s.scale(1, 2.0, Some(-15.0), Some(-120.0)), Scaled { value: -30.0, v120: Some(-240) });
        assert_eq!(s.scale(0, 1.0, Some(15.0), Some(120.0)), Scaled { value: 15.0, v120: Some(120) });
    }

    #[test]
    fn a_device_that_gives_only_clicks_is_worth_fifteen_degrees_a_click() {
        let mut s = Scaler::default();
        assert_eq!(s.scale(1, 2.0, None, Some(120.0)), Scaled { value: 30.0, v120: Some(240) });
    }

    #[test]
    fn a_fine_wheel_loses_nothing_at_an_odd_speed() {
        for factor in [0.25, 1.5, 2.0, 2.75] {
            let mut s = Scaler::default();
            let sent: i32 = (0..8).map(|_| s.scale(1, factor, Some(15.0 / 8.0), Some(15.0)).v120.unwrap()).sum();
            assert_eq!(sent, (120.0 * factor) as i32, "at {factor}");
        }
    }

    #[test]
    fn whole_clicks_stay_whole_for_programs_that_count_steps() {
        let mut s = Scaler::default();
        let sent: Vec<i32> = (0..2).map(|_| s.scale(1, 1.5, Some(15.0), Some(120.0)).v120.unwrap()).collect();
        assert_eq!(sent, vec![180, 180]);
        assert_eq!(sent.iter().sum::<i32>() / 120, 3);
    }

    #[test]
    fn turning_back_drops_what_was_left_over() {
        let mut s = Scaler::default();
        assert_eq!(s.scale(1, 0.25, Some(1.0), Some(15.0)).v120, Some(3));
        assert_eq!(s.scale(1, 0.25, Some(-1.0), Some(-15.0)).v120, Some(-3));
        assert_eq!(s.scale(0, 0.25, Some(1.0), Some(15.0)).v120, Some(3));
    }

    #[test]
    fn a_touchpad_moves_smoothly_with_no_clicks() {
        let mut s = Scaler::default();
        assert_eq!(s.scale(1, 1.5, Some(4.0), None), Scaled { value: 6.0, v120: None });
        assert_eq!(s.scale(1, 1.5, Some(0.0), None), Scaled { value: 0.0, v120: None });
    }

    #[test]
    fn a_notch_is_one_desktop_and_down_is_the_one_after() {
        let mut w = DesktopWheel::default();
        assert_eq!(w.turn(AxisSource::Wheel, Some(15.0), Some(120.0)), Some(true));
        assert_eq!(w.turn(AxisSource::Wheel, Some(-15.0), Some(-120.0)), Some(false));
        let steps: Vec<_> = (0..8).map(|_| w.turn(AxisSource::Wheel, Some(1.875), Some(15.0))).collect();
        assert_eq!(steps.iter().filter(|s| s.is_some()).count(), 1);
        assert_eq!(steps[7], Some(true));
    }

    #[test]
    fn a_long_stroke_of_the_fingers_steps_once_and_the_next_stroke_again() {
        let mut w = DesktopWheel::default();
        let stroke = |w: &mut DesktopWheel| (0..40).filter_map(|_| w.turn(AxisSource::Finger, Some(10.0), None)).collect::<Vec<_>>();
        assert_eq!(stroke(&mut w), vec![true]);
        assert_eq!(w.turn(AxisSource::Finger, Some(0.0), None), None);
        assert_eq!(stroke(&mut w), vec![true]);
        assert_eq!(w.turn(AxisSource::Finger, Some(f64::NAN), None), None);
    }

    #[test]
    fn a_trackpoint_steps_again_every_four_clicks_of_travel() {
        let mut w = DesktopWheel::default();
        let steps = (0..40).filter_map(|_| w.turn(AxisSource::Continuous, Some(10.0), None)).count();
        assert_eq!(steps, 40 * 10 / 60);
    }
}
