//! trindle-brightness up | down | PERCENT.

use std::sync::OnceLock;

use zbus::blocking::Connection;
use zbus::zvariant::OwnedObjectPath;

const LOGIN: &str = "org.freedesktop.login1";

const STEP: f64 = 0.05;
const LEAST: f64 = 0.01;

pub use crate::common::levels::backlight;

fn bus() -> Option<&'static Connection> {
    static BUS: OnceLock<Option<Connection>> = OnceLock::new();
    BUS.get_or_init(|| Connection::system().ok()).as_ref()
}

fn session(bus: &Connection) -> String {
    std::env::var("XDG_SESSION_ID").ok().filter(|id| !id.is_empty())
        .and_then(|id| bus.call_method(Some(LOGIN), "/org/freedesktop/login1", Some("org.freedesktop.login1.Manager"),
                                       "GetSession", &(id,)).ok())
        .and_then(|m| m.body().deserialize::<OwnedObjectPath>().ok())
        .map(|p| p.to_string())
        .unwrap_or_else(|| "/org/freedesktop/login1/session/auto".into())
}

pub fn set(name: &str, value: u32) -> Result<(), String> {
    set_in("backlight", name, value)
}

fn set_in(class: &str, name: &str, value: u32) -> Result<(), String> {
    let bus = bus().ok_or("no system bus")?;
    bus.call_method(Some(LOGIN), session(bus).as_str(), Some("org.freedesktop.login1.Session"), "SetBrightness",
                    &(class, name, value))
        .map(|_| ()).map_err(|e| e.to_string())
}

fn target(word: &str, now: u32, max: u32) -> Option<u32> {
    let max_f = max as f64;
    let share = match word {
        "up" => now as f64 / max_f + STEP,
        "down" => now as f64 / max_f - STEP,
        n => n.trim_end_matches('%').parse::<f64>().ok()? / 100.0,
    };
    Some((share.clamp(LEAST, 1.0) * max_f).round() as u32)
}

fn light_target(word: &str, now: u32, max: u32) -> Option<u32> {
    match word {
        "up" => Some((now + 1).min(max)),
        "down" => Some(now.saturating_sub(1)),
        "toggle" => Some(if now > 0 { 0 } else { max }),
        _ => None,
    }
}

fn keyboard_light(word: Option<&String>) -> i32 {
    let Some(word) = word else {
        eprintln!("usage: trindle-brightness kbd up | down | toggle");
        return 2;
    };
    let Some((name, now, max)) = crate::common::levels::keyboard_light() else { return 0 };
    let Some(value) = light_target(word, now, max) else {
        eprintln!("trindle-brightness: {word} is not up, down or toggle");
        return 2;
    };
    done(set_in("leds", &name, value))
}

fn done(result: Result<(), String>) -> i32 {
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("trindle-brightness: {e}");
            1
        }
    }
}

fn externals(word: &str) {
    if !super::ddc::wanted(&crate::common::files::setting(super::ddc::SETTING)) {
        return;
    }
    for screen in super::ddc::externals() {
        let Some((now, max)) = super::ddc::read(&screen) else { continue };
        let Some(value) = target(word, now, max) else { return };
        if let Err(e) = super::ddc::set(&screen, value, max) {
            eprintln!("trindle-brightness: {}: {e}", screen.connector);
        }
    }
}

pub fn main(args: Vec<String>) -> i32 {
    let Some(word) = args.get(1) else {
        eprintln!("usage: trindle-brightness up | down | PERCENT | kbd up | down | toggle");
        return 2;
    };
    if word == "kbd" {
        return keyboard_light(args.get(2));
    }
    if target(word, 0, 100).is_none() {
        eprintln!("trindle-brightness: {word} is not up, down or a percentage");
        return 2;
    }
    let own = match backlight() {
        Some((name, now, max)) => set(&name, target(word, now, max).unwrap_or(now)),
        None => Ok(()),
    };
    externals(word);
    done(own)
}

#[cfg(test)]
mod tests {
    use super::{light_target, target};

    #[test]
    fn a_word_that_is_not_a_step_or_a_percentage_is_refused_whatever_screens_there_are() {
        assert_eq!(super::main(vec!["trindle-brightness".into(), "sideways".into()]), 2);
    }

    #[test]
    fn the_keyboard_light_steps_by_its_own_levels_and_toggles() {
        assert_eq!(light_target("up", 1, 2), Some(2));
        assert_eq!(light_target("up", 2, 2), Some(2));
        assert_eq!(light_target("down", 1, 2), Some(0));
        assert_eq!(light_target("down", 0, 2), Some(0));
        assert_eq!(light_target("toggle", 1, 3), Some(0));
        assert_eq!(light_target("toggle", 0, 3), Some(3));
        assert_eq!(light_target("sideways", 0, 3), None);
    }

    #[test]
    fn steps_stay_between_dim_and_full() {
        assert_eq!(target("up", 100, 100), Some(100));
        assert_eq!(target("down", 3, 100), Some(1));
        assert_eq!(target("up", 50, 100), Some(55));
        assert_eq!(target("40%", 0, 200), Some(80));
        assert_eq!(target("sideways", 0, 100), None);
    }
}
