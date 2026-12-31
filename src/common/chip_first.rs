//! The first start's setting up of the chip's way, and what it leaves where the chip will not take it.

use std::path::Path;
use std::time::Duration;

use super::after::{self, Kind, Start, State};
use super::{one_line, password_slot, rule, way, Room};
use crate::boot_record;
use crate::luks_chip::{leave, password_slots, read_header};

const TRIES: u32 = 3;
pub const WAIT: Duration = Duration::from_secs(2);

pub struct At<'a> {
    pub chip: &'a Path,
    pub sign_key: &'a Path,
    pub record: &'a Path,
    pub secure_boot: &'a Path,
    pub firmware: &'a Path,
    pub state: &'a Path,
}

pub fn here() -> At<'static> {
    At { chip: Path::new(super::TCTI.trim_start_matches("device:")), sign_key: Path::new(way::SIGN_KEY), record: Path::new(boot_record::RECORD),
         secure_boot: Path::new(rule::SECURE_BOOT), firmware: Path::new(rule::FIRMWARE), state: Path::new(after::STATE) }
}

pub fn set_up(room: &Room, s: &Start, password: &[u8], pin: Option<&str>, at: &At, wait: &mut dyn FnMut(), say: &mut dyn FnMut(&str))
              -> Result<(), String> {
    if !at.chip.exists() {
        return Err("the chip was not set up: no security chip was found".into());
    }
    let before = held(s.device);
    let done = sealed(room, s, password, pin, at, wait, say);
    if done.is_err() {
        room.failures().iter().for_each(|line| say(line));
        offer_again(room, s, pin.is_some(), before, at, say);
    }
    done.map_err(|why| format!("the chip was not set up: {}", one_line(&why)))
}

fn sealed(room: &Room, s: &Start, password: &[u8], pin: Option<&str>, at: &At, wait: &mut dyn FnMut(), say: &mut dyn FnMut(&str))
          -> Result<(), String> {
    after::first_start(s)?;
    let values = way::now_after_cap(s.pcrs, s.log).ok_or("no start to approve")?;
    let signer = way::signer_at(at.sign_key)?;
    let opened = password_slot(room, s.device, password)?;
    let found = held(s.device);
    let mut tries = 1;
    while let Err(why) = way::setup(room, s.device, password, pin, opened, &signer, &values) {
        if tries == TRIES || !as_found(&found, &held(s.device)) {
            return Err(why);
        }
        room.failures().iter().for_each(|line| say(line));
        say(&format!("try {tries} of {TRIES} failed: {}", one_line(&why)));
        tries += 1;
        wait();
    }
    boot_record::save(&s.now, at.record)?;
    after::keep_approved(s, at.secure_boot, at.firmware)
}

type Held = Option<(usize, Vec<u32>)>;

fn held(device: &str) -> Held {
    let header = std::fs::File::open(device).ok().and_then(read_header)?;
    Some((way::keys(&header.json).len(), password_slots(&header.json)))
}

fn as_found(before: &Held, now: &Held) -> bool {
    matches!((before, now), (Some(was), Some(is)) if is.0 <= was.0 && is.1.iter().all(|slot| was.1.contains(slot)))
}

fn offer_again(room: &Room, s: &Start, pin: bool, before: Held, at: &At, say: &mut dyn FnMut(&str)) {
    let now = held(s.device);
    if !(matches!(now, Some((0, _))) && as_found(&before, &now)) {
        say("the disk's header holds a chip key or a slot not wiped, so nothing more is written");
        return;
    }
    if after::first_start(s).is_ok() {
        let kept = boot_record::save(&s.now, at.record).and_then(|()| after::keep_approved(s, at.secure_boot, at.firmware));
        if let Err(why) = kept {
            say(&format!("this start could not be recorded: {why}"));
        }
    }
    if let Some(header) = std::fs::File::open(s.device).ok().and_then(read_header) {
        for (id, _, _) in way::approvals(&header.json) {
            if let Err(why) = way::remove_token(room, s.device, id) {
                say(&format!("an approval was left in the disk's header: {why}"));
            }
        }
    }
    if let Err(why) = way::keep_lost(room, s.device, pin) {
        say(&format!("the disk's header did not take the note for Settings: {why}"));
    }
    let kind = if pin { Kind::LostPin } else { Kind::Lost };
    leave(at.state, &State { uuid: s.uuid.to_string(), kind, code: false, moved: false, dead: false }.text());
}

#[cfg(test)]
#[path = "chip_first_tests.rs"]
mod tests;
