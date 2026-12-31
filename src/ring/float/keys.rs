//! What a key does to a floating button that has the keyboard, with no display in it.

use crate::common::float::STEP;
use crate::toolkit::input::{Keysym, Mods};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Press,
    Menu,
    Move(f64, f64),
    Leave,
}

pub fn act(held: bool, sym: Keysym, mods: Mods, repeat: bool) -> Option<Act> {
    if !held || mods.ctrl || mods.alt || mods.logo {
        return None;
    }
    let act = match sym {
        Keysym::Escape => Act::Leave,
        Keysym::Return | Keysym::KP_Enter | Keysym::space | Keysym::KP_Space => Act::Press,
        Keysym::Menu => Act::Menu,
        Keysym::F10 if mods.shift => Act::Menu,
        Keysym::Left | Keysym::KP_Left => Act::Move(-STEP, 0.0),
        Keysym::Right | Keysym::KP_Right => Act::Move(STEP, 0.0),
        Keysym::Up | Keysym::KP_Up => Act::Move(0.0, -STEP),
        Keysym::Down | Keysym::KP_Down => Act::Move(0.0, STEP),
        _ => return None,
    };
    (!repeat || matches!(act, Act::Move(..))).then_some(act)
}

pub fn next_holder(ids: &[String], held: Option<&str>) -> Option<String> {
    let at = held.and_then(|h| ids.iter().position(|i| i == h));
    ids.get(at.map_or(0, |a| a + 1)).cloned()
}

pub fn still_held(held: Option<String>, gone: &str) -> Option<String> {
    held.filter(|h| h != gone)
}
