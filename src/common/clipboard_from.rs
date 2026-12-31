//! Whether what is on the clipboard now was put there by a program in a box.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

const FILE: &str = "trindle-clipboard-from";
const MOST: u64 = 64;

pub fn path() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").map(|d| PathBuf::from(d).join(FILE))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    pub by: u32,
    pub number: u32,
    pub boxed: bool,
}

fn text(c: Change) -> String {
    format!("{} {} {}\n", c.by, c.number, if c.boxed { "box" } else { "desktop" })
}

fn parse(text: &str) -> Option<Change> {
    let mut words = text.strip_suffix('\n')?.split(' ');
    let (by, number, from) = (words.next()?.parse().ok()?, words.next()?.parse().ok()?, words.next()?);
    let boxed = match from {
        "box" => true,
        "desktop" => false,
        _ => return None,
    };
    words.next().is_none().then_some(Change { by, number, boxed })
}

pub fn say(at: &Path, boxed: bool) {
    static NUMBER: AtomicU32 = AtomicU32::new(0);
    let change = Change { by: std::process::id(), number: NUMBER.fetch_add(1, Ordering::Relaxed).wrapping_add(1), boxed };
    if crate::files::write_whole_private(at, text(change).as_bytes()).is_err() {
        let _ = std::fs::remove_file(at);
    }
}

pub fn read(at: &Path) -> Option<Change> {
    parse(&crate::files::read_within(at, MOST).ok()?)
}

pub fn unboxed<T>(said: impl Fn() -> Option<Change>, read_clipboard: impl FnOnce() -> T) -> (T, bool) {
    let before = said();
    let read = read_clipboard();
    let after = said();
    let sure = before.is_some_and(|b| !b.boxed && Some(b) == after);
    (read, sure)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_reads_back_as_it_was_said_and_nothing_else_reads_at_all() {
        for c in [Change { by: 7, number: 1, boxed: true }, Change { by: 7, number: u32::MAX, boxed: false }] {
            assert_eq!(parse(&text(c)), Some(c));
        }
        for bad in ["", "7 1 box", "7 1 boxes\n", "7 1 box extra\n", "x 1 box\n", "7 -1 desktop\n", "7 1 desktop\n\n"] {
            assert_eq!(parse(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn only_a_copy_said_to_be_the_desktops_before_and_after_is_sure() {
        let dir = crate::files::private_temp("clipboard-from").unwrap();
        let at = dir.join(FILE);
        assert!(!unboxed(|| read(&at), || ()).1, "nothing said is no word that a box did not copy it");
        say(&at, false);
        assert!(unboxed(|| read(&at), || ()).1);
        say(&at, true);
        assert!(!unboxed(|| read(&at), || ()).1, "a box's copy was taken as the desktop's");
        say(&at, false);
        assert!(!unboxed(|| read(&at), || say(&at, false)).1, "a copy that came in while the clipboard was read was taken");
        assert!(unboxed(|| read(&at), || ()).1);
        std::fs::write(&at, "a box wrote this\n").unwrap();
        assert!(!unboxed(|| read(&at), || ()).1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
