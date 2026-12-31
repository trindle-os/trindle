//! "Same on both".

use crate::common::outputs::{Head, Mode, Resolution, Setting, Turn};
use crate::session::scale;

fn common_size(a: &Head, b: &Head) -> Option<(Mode, Mode)> {
    let best = |h: &Head, w: i32, ht: i32| h.modes.iter().filter(|m| (m.width, m.height) == (w, ht)).max_by_key(|m| m.refresh).copied();
    a.modes.iter().filter_map(|m| Some((best(a, m.width, m.height)?, best(b, m.width, m.height)?)))
        .max_by_key(|(m, _)| m.width as i64 * m.height as i64)
}

pub fn settings(out: &Head, anchor: &Head) -> Vec<Setting> {
    let at = anchor.position;
    let set = |h: &Head, m: Mode, scale: f64| Setting {
        mode: Some(Resolution { width: m.width, height: m.height, refresh: m.refresh }),
        position: Some(at), turn: Some(Turn::Normal), scale: Some(scale), ..Setting::on(&h.name)
    };
    let shown = |m: Mode| Head { current: anchor.modes.iter().position(|x| *x == m), turn: Turn::Normal, ..anchor.clone() };
    if let Some((mo, ma)) = common_size(out, anchor) {
        let s = scale::choose(&shown(ma)).unwrap_or(1.0);
        return vec![set(out, mo, s), set(anchor, ma, s)];
    }
    let own = |h: &Head| h.modes.iter().find(|m| m.preferred).or(h.modes.first()).copied();
    let (Some(mo), Some(ma)) = (own(out), own(anchor)) else { return Vec::new() };
    let s = scale::choose(&shown(ma)).unwrap_or(1.0);
    let across = ma.width as f64 / s;
    vec![set(out, mo, mo.width as f64 / across), set(anchor, ma, s)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head(name: &str, modes: &[(i32, i32, i32)], at: (i32, i32)) -> Head {
        let modes: Vec<Mode> = modes.iter().enumerate().map(|(i, &(width, height, refresh))| Mode { width, height, refresh, preferred: i == 0 }).collect();
        Head { name: name.into(), description: String::new(), make: String::new(), model: String::new(), serial: String::new(),
               physical_size: (0, 0), modes, current: Some(0), enabled: true, position: at, turn: Turn::R90, scale: 1.0, varies_rate: false }
    }

    #[test]
    fn both_screens_get_the_biggest_size_they_share_and_one_place() {
        let laptop = head("eDP-1", &[(2256, 1504, 60000), (1920, 1080, 60000), (1920, 1080, 48000), (1280, 720, 60000)], (0, 0));
        let tv = head("HDMI-A-1", &[(3840, 2160, 30000), (1920, 1080, 50000), (1920, 1080, 60000), (1280, 720, 60000)], (2256, 0));
        let got = settings(&tv, &laptop);
        assert_eq!(got.len(), 2);
        for s in &got {
            assert_eq!(s.position, Some((0, 0)));
            assert_eq!(s.turn, Some(Turn::Normal));
            assert_eq!(s.mode.map(|m| (m.width, m.height, m.refresh)), Some((1920, 1080, 60000)));
        }
        assert_eq!(got[0].scale, got[1].scale, "one size, so one picture");
        assert_eq!((got[0].name.as_str(), got[1].name.as_str()), ("HDMI-A-1", "eDP-1"));
    }

    #[test]
    fn with_no_size_in_common_the_second_is_scaled_to_the_first_s_width() {
        let a = head("eDP-1", &[(1366, 768, 60000)], (10, 20));
        let b = head("DP-1", &[(2560, 1440, 60000)], (1366, 0));
        let got = settings(&b, &a);
        let (sb, sa) = (got[0].scale.unwrap(), got[1].scale.unwrap());
        assert!((2560.0 / sb - 1366.0 / sa).abs() < 0.01);
        assert!(got.iter().all(|s| s.position == Some((10, 20))));
    }

    #[test]
    fn a_screen_with_no_sizes_gives_nothing_to_set() {
        assert!(settings(&head("A", &[], (0, 0)), &head("B", &[(800, 600, 60000)], (0, 0))).is_empty());
    }
}
