//! trindle-display switch.

use crate::common::outputs::{self, Head, Mode, Resolution, Setting, Turn};
use crate::common::screen_scale::built_in_connector as built_in;
use crate::session::{mirror, scale};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Beside,
    Same,
    BuiltIn,
    Others,
}

fn anchor(heads: &[Head]) -> Option<&Head> {
    heads.iter().find(|h| built_in(&h.name)).or(heads.first())
}

fn way_of(heads: &[Head], anchor: &str) -> Way {
    let on: Vec<&Head> = heads.iter().filter(|h| h.enabled).collect();
    let inside = |h: &&Head| h.name == anchor;
    if on.len() > 1 && on.iter().any(|a| on.iter().any(|b| a.name != b.name && a.position == b.position)) {
        Way::Same
    } else if !on.is_empty() && on.iter().all(inside) {
        Way::BuiltIn
    } else if !on.is_empty() && !on.iter().any(inside) {
        Way::Others
    } else {
        Way::Beside
    }
}

fn preferred(h: &Head) -> Option<Mode> {
    h.current_mode().or_else(|| h.modes.iter().find(|m| m.preferred)).or(h.modes.first()).copied()
}

fn beside(heads: &[Head]) -> Vec<Setting> {
    let mut x = 0;
    heads.iter().filter_map(|h| {
        let m = preferred(h)?;
        let turn = if h.enabled { h.turn } else { Turn::Normal };
        let shown = Head { current: h.modes.iter().position(|k| *k == m), turn, ..h.clone() };
        let s = if h.enabled && h.scale > 0.0 { h.scale } else { scale::choose(&shown).unwrap_or(1.0) };
        let wide = (m.width as f64 / s).round() as i32;
        let wide = if turn.sideways() { (m.height as f64 / s).round() as i32 } else { wide };
        let set = Setting {
            mode: Some(Resolution { width: m.width, height: m.height, refresh: m.refresh }),
            position: Some((x, 0)), turn: Some(turn), scale: Some(s), ..Setting::on(&h.name)
        };
        x += wide;
        Some(set)
    }).collect()
}

fn only(heads: &[Head], keep: impl Fn(&Head) -> bool) -> Vec<Setting> {
    let mut sets = beside(&heads.iter().filter(|h| keep(h)).cloned().collect::<Vec<_>>());
    sets.extend(heads.iter().filter(|h| !keep(h)).map(|h| Setting::off(&h.name)));
    sets
}

pub fn next(heads: &[Head]) -> Option<Vec<Setting>> {
    if heads.len() < 2 {
        return None;
    }
    let anchor = anchor(heads)?;
    let sets = match way_of(heads, &anchor.name) {
        Way::Beside => {
            let other = heads.iter().find(|h| h.name != anchor.name)?;
            let mut sets = mirror::settings(other, anchor);
            sets.extend(heads.iter().filter(|h| h.name != anchor.name && h.name != other.name).map(|h| Setting::off(&h.name)));
            sets
        }
        Way::Same => only(heads, |h| h.name == anchor.name),
        Way::BuiltIn => only(heads, |h| h.name != anchor.name),
        Way::Others => beside(heads),
    };
    sets.iter().any(|s| s.enabled).then_some(sets)
}

pub fn main(args: Vec<String>) -> i32 {
    if args.get(1).map(String::as_str) != Some("switch") {
        eprintln!("usage: trindle-display switch");
        return 2;
    }
    let result = outputs::heads().map(|h| next(&h)).and_then(|sets| match sets {
        Some(sets) => outputs::apply(&sets),
        _ => Ok(()),
    });
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("trindle-display: {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head(name: &str, on: bool, at: (i32, i32)) -> Head {
        let modes = vec![Mode { width: 1920, height: 1080, refresh: 60000, preferred: true }];
        Head { name: name.into(), description: String::new(), make: String::new(), model: String::new(), serial: String::new(),
               physical_size: (0, 0), modes, current: on.then_some(0), enabled: on, position: at, turn: Turn::Normal, scale: 1.0, varies_rate: false }
    }

    fn after(heads: &[Head], sets: &[Setting]) -> Vec<Head> {
        heads.iter().map(|h| match sets.iter().find(|s| s.name == h.name) {
            Some(s) if s.enabled => Head { enabled: true, current: Some(0), position: s.position.unwrap_or(h.position), ..h.clone() },
            Some(_) => Head { enabled: false, ..h.clone() },
            None => h.clone(),
        }).collect()
    }

    #[test]
    fn each_press_goes_one_step_round_and_comes_back() {
        let mut heads = vec![head("eDP-1", true, (0, 0)), head("HDMI-A-1", true, (1920, 0))];
        let mut seen = Vec::new();
        for _ in 0..4 {
            seen.push(way_of(&heads, "eDP-1"));
            let sets = next(&heads).expect("a step");
            heads = after(&heads, &sets);
        }
        assert_eq!(seen, [Way::Beside, Way::Same, Way::BuiltIn, Way::Others]);
        assert_eq!(way_of(&heads, "eDP-1"), Way::Beside, "the fifth press is back where it started");
    }

    #[test]
    fn two_screens_and_no_built_in_one_go_round_from_the_first() {
        let mut heads = vec![head("DP-1", true, (0, 0)), head("HDMI-A-1", true, (1920, 0))];
        let mut seen = Vec::new();
        for _ in 0..4 {
            seen.push(way_of(&heads, "DP-1"));
            let sets = next(&heads).expect("a step: the key did nothing with no built-in screen");
            assert!(sets.iter().any(|s| s.enabled));
            heads = after(&heads, &sets);
        }
        assert_eq!(seen, [Way::Beside, Way::Same, Way::BuiltIn, Way::Others]);
        assert_eq!(way_of(&heads, "DP-1"), Way::Beside);
    }

    #[test]
    fn screens_already_mirrored_with_no_built_in_one_do_not_all_go_off() {
        let heads = vec![head("DP-1", true, (0, 0)), head("HDMI-A-1", true, (0, 0))];
        let sets = next(&heads).expect("a step");
        assert_eq!(sets.iter().find(|s| s.name == "DP-1").map(|s| s.enabled), Some(true));
        assert_eq!(sets.iter().find(|s| s.name == "HDMI-A-1").map(|s| s.enabled), Some(false));
    }

    #[test]
    fn a_press_that_would_leave_no_screen_on_is_not_made() {
        let mut bare = head("DP-1", true, (0, 0));
        bare.modes.clear();
        bare.current = None;
        let mut other = head("HDMI-A-1", false, (0, 0));
        other.modes.clear();
        assert!(next(&[bare, other]).is_none());
    }

    #[test]
    fn the_built_in_screen_alone_puts_the_others_off_and_the_others_alone_puts_it_off() {
        let heads = vec![head("eDP-1", true, (0, 0)), head("HDMI-A-1", true, (0, 0))];
        let sets = next(&heads).unwrap();
        assert_eq!(sets.iter().find(|s| s.name == "HDMI-A-1").map(|s| s.enabled), Some(false));
        let alone = vec![head("eDP-1", true, (0, 0)), head("HDMI-A-1", false, (0, 0))];
        let sets = next(&alone).unwrap();
        assert_eq!(sets.iter().find(|s| s.name == "eDP-1").map(|s| s.enabled), Some(false));
        assert_eq!(sets.iter().find(|s| s.name == "HDMI-A-1").and_then(|s| s.mode).map(|m| m.width), Some(1920), "a screen put back on gets a mode");
    }

    #[test]
    fn with_one_screen_the_key_does_nothing() {
        assert!(next(&[head("eDP-1", true, (0, 0))]).is_none());
        assert!(next(&[]).is_none());
    }

    #[test]
    fn screens_put_side_by_side_do_not_overlap() {
        let heads = vec![head("eDP-1", true, (0, 0)), head("HDMI-A-1", false, (0, 0)), head("DP-1", false, (0, 0))];
        let sets = beside(&heads);
        let xs: Vec<i32> = sets.iter().map(|s| s.position.unwrap().0).collect();
        assert_eq!(xs, [0, 1920, 3840]);
    }
}
