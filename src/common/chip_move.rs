//! The move to the chip's new way at the first start after the update, in the start-up image, while the older way's key is in hand.

use std::path::Path;

use zeroize::Zeroizing;

use super::approve::{Signer, Value};
use super::{after, way, Room};
use crate::luks_chip::{leave, valid_uuid, Header};

const MOST_READ: u64 = 4096;

pub struct Found {
    pub signer: Signer,
    pub named: Option<Vec<u8>>,
    pub expected: Option<Vec<(u32, Value)>>,
}

pub fn found_in(swap: &Path) -> Option<Found> {
    let at = |kept: &str| in_swap(swap, kept);
    let signer = Signer::read(&read_kept(&at(way::SIGN_KEY), MOST_READ)?).ok()?;
    let named = read_kept(&at(after::NAMED), MOST_READ).and_then(|t| super::from_hex(std::str::from_utf8(&t).ok()?.trim()));
    let expected = read_kept(&at(after::EXPECTED), MOST_READ).and_then(|t| after::expected(std::str::from_utf8(&t).ok()?));
    expected.is_some().then_some(Found { signer, named, expected })
}

fn in_swap(swap: &Path, kept: &str) -> std::path::PathBuf {
    swap.join(kept.strip_prefix("/swap/").unwrap_or(kept))
}

fn read_kept(path: &Path, most: u64) -> Option<Zeroizing<Vec<u8>>> {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW).open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.len() > most {
        return None;
    }
    let mut bytes = Zeroizing::new(Vec::with_capacity(meta.len() as usize + 1));
    file.take(most + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= most).then_some(bytes)
}

#[allow(clippy::too_many_arguments)]
pub fn move_with(room: &Room, device: &str, header: &Header, old_key: &[u8], pin: Option<&str>, found: &Found,
                 values: &[(u32, Value)], opened: &Path) -> bool {
    if found.named.as_ref().is_some_and(|kept| after::renamed(&header.json, kept)) {
        return false;
    }
    if pin.is_none() && super::token(&header.json).is_some() {
        return false;
    }
    let Ok(slot) = way::move_older(room, device, old_key, pin, &found.signer, values) else { return false };
    if valid_uuid(&header.uuid) {
        leave(opened, &format!("{}\n{slot}\n", header.uuid));
    }
    true
}

#[cfg(test)]
#[path = "chip_move_tests.rs"]
mod tests;
