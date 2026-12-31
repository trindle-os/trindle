//! What the person lets count as their own hands, held in the compositor's own memory.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use trindle_shared::hands_record::{carry_pending, path_in, plain_id, read_kept, Record, CAPTURE, CARRIED, CONTROL, FOLDER};

struct Kept {
    record: Record,
    carried: bool,
    at: Option<(PathBuf, u32)>,
}

static KEPT: Mutex<Kept> = Mutex::new(Kept { record: Record::new(), carried: false, at: None });

fn kept() -> MutexGuard<'static, Kept> {
    KEPT.lock().unwrap_or_else(|held| held.into_inner())
}

pub fn start() {
    // SAFETY: asks the kernel for this process's own user id. It reads
    // nothing and cannot fail.
    let uid = unsafe { libc::getuid() };
    start_in(Path::new(FOLDER), Path::new(CARRIED), uid, 0);
}

pub fn start_in(records: &Path, carried: &Path, uid: u32, root: u32) {
    let at = path_in(records, uid);
    let record = read_kept(&at, root);
    let carried = !record.clicker && carry_pending(carried, uid, root);
    *kept() = Kept { record, carried, at: Some((at, root)) };
}

pub fn clicker() -> bool {
    kept().record.clicker
}

pub fn carried() -> bool {
    kept().carried
}

pub fn set_clicker(on: bool) {
    let mut kept = kept();
    kept.record.clicker = on;
    kept.carried = false;
}

pub fn confirmed_by_root() -> bool {
    carried() && root_holds_clicker()
}

pub fn root_holds_clicker() -> bool {
    let at = kept().at.clone();
    at.is_some_and(|(at, root)| read_kept(&at, root).clicker)
}

pub fn steers(id: &str) -> (bool, bool) {
    kept().record.steers(id)
}

pub fn set_steering(id: &str, control: Option<bool>, capture: Option<bool>) -> bool {
    if !plain_id(id) {
        return false;
    }
    let mut kept = kept();
    let mut done = true;
    for (what, on) in [(CONTROL, control), (CAPTURE, capture)] {
        if let Some(on) = on {
            done &= kept.record.set(what, Some(id), on);
        }
    }
    done
}

pub fn root_holds(id: &str, asked: (Option<bool>, Option<bool>)) -> bool {
    let Some((at, root)) = kept().at.clone() else { return false };
    let (control, capture) = read_kept(&at, root).steers(id);
    (asked.0 != Some(true) || control) && (asked.1 != Some(true) || capture)
}
