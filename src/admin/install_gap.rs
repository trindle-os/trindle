//! Updates never back to back.

use crate::toolkit::t;
use std::path::Path;
use std::time::Duration;

const GAP_SECS: u64 = 180;
const STAMP: &str = "/run/trindle-installs/last-end";
pub const UPDATES: [(&str, usize); 4] = [("apt-upgrade", 2), ("apt-upgrade-debian", 2), ("apt-upgrade-trindle", 2), ("install-wait", 1)];
pub(super) const DPKG_LOCK: &str = "/var/lib/dpkg/lock-frontend";
const LOCK_LOOKS: u32 = 180;
const LOCK_PAUSE: Duration = Duration::from_secs(5);

fn since_boot() -> Option<u64> {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: fills the local timespec; CLOCK_BOOTTIME exists on every Linux Trindle runs on.
    (unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) } == 0).then_some(t.tv_sec.max(0) as u64)
}

fn left(ended: Option<u64>, now: u64) -> u64 {
    ended.map_or(0, |e| (e.saturating_add(GAP_SECS)).saturating_sub(now).min(GAP_SECS))
}

fn read_stamp(path: &Path) -> Option<u64> {
    let text = std::fs::read(path).ok()?;
    (text.len() <= 24).then(|| String::from_utf8_lossy(&text).trim().parse().ok()).flatten()
}

pub fn wait(steps: usize) {
    if let Some(now) = since_boot() {
        waited(&super::at(STAMP), now, steps, &mut |secs| std::thread::sleep(Duration::from_secs(secs)));
    }
}

fn waited(stamp: &Path, now: u64, steps: usize, pause: &mut dyn FnMut(u64)) {
    let secs = left(read_stamp(stamp), now);
    if secs > 0 {
        println!("{}", crate::common::filling::step_line(1, steps, t!("admin-step-waiting-last-update")));
        pause(secs);
    }
}

pub fn ended() {
    if let Some(now) = since_boot() {
        note(&super::at(STAMP), now);
    }
}

fn note(stamp: &Path, now: u64) {
    let dir = stamp.parent().expect("the stamp is in a folder");
    // A note that cannot be written only means the next update does not wait.
    let _ = std::fs::create_dir_all(dir).and_then(|()| crate::common::files::write_whole(stamp, now.to_string().as_bytes()));
}

fn lock_free(path: &Path) -> bool {
    std::fs::File::open(path).map_or(true, |file| {
        // SAFETY: an all-zero flock is a valid one to fill in.
        let mut ask: libc::flock = unsafe { std::mem::zeroed() };
        ask.l_type = libc::F_WRLCK as _;
        ask.l_whence = libc::SEEK_SET as _;
        // SAFETY: F_GETLK reads and fills the local struct for a descriptor this File owns.
        unsafe { libc::fcntl(std::os::fd::AsRawFd::as_raw_fd(&file), libc::F_GETLK, &mut ask) != 0 || ask.l_type == libc::F_UNLCK as libc::c_short }
    })
}

pub(super) fn dpkg_lock() -> Option<std::fs::File> {
    taken(&super::at(DPKG_LOCK), &mut || std::thread::sleep(LOCK_PAUSE))
}

fn taken(lock: &Path, pause: &mut dyn FnMut()) -> Option<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    let file = std::fs::OpenOptions::new().read(true).write(true).custom_flags(libc::O_NOFOLLOW).open(lock).ok()?;
    // SAFETY: an all-zero flock is a valid one to fill in.
    let mut ask: libc::flock = unsafe { std::mem::zeroed() };
    ask.l_type = libc::F_WRLCK as _;
    ask.l_whence = libc::SEEK_SET as _;
    for _ in 0..LOCK_LOOKS {
        // SAFETY: reads the local struct for a descriptor this File owns.
        if unsafe { libc::fcntl(std::os::fd::AsRawFd::as_raw_fd(&file), libc::F_OFD_SETLK, &ask) } == 0 {
            return Some(file);
        }
        pause();
    }
    None
}

pub fn wait_for_dpkg() {
    waited_for(&super::at(DPKG_LOCK), &mut || std::thread::sleep(LOCK_PAUSE));
}

fn waited_for(lock: &Path, pause: &mut dyn FnMut()) {
    for _ in 0..LOCK_LOOKS {
        if lock_free(lock) {
            return;
        }
        pause();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::admin::stand_in::StandIn;

    #[test]
    fn waits_only_the_rest_of_the_gap() {
        assert_eq!(left(None, 1000), 0);
        assert_eq!(left(Some(1000), 1000), GAP_SECS);
        assert_eq!(left(Some(1000), 1060), GAP_SECS - 60);
        assert_eq!(left(Some(1000), 1000 + GAP_SECS), 0);
        assert_eq!(left(Some(1000), 5000), 0);
    }

    #[test]
    fn a_stamp_from_the_future_or_huge_never_waits_longer_than_the_gap() {
        assert_eq!(left(Some(9_000), 1000), GAP_SECS);
        assert_eq!(left(Some(u64::MAX), 1000), GAP_SECS);
    }

    #[test]
    fn a_bad_stamp_reads_as_none() {
        let dir = std::env::temp_dir().join(format!("trindle-gap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("s");
        for (text, want) in [("123\n", Some(123)), ("-5", None), ("abc", None), ("", None), (&"9".repeat(30)[..], None)] {
            std::fs::write(&f, text).unwrap();
            assert_eq!(read_stamp(&f), want, "{text:?}");
        }
        assert_eq!(read_stamp(&dir.join("none")), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn every_update_verb_is_a_helper_command() {
        let admin = include_str!("mod.rs");
        for (verb, steps) in UPDATES {
            assert!(admin.contains(&format!("\"{verb}\"")), "{verb}");
            assert!(steps >= 1, "{verb}");
        }
    }

    #[test]
    fn an_update_waits_for_the_gap_after_a_noted_install() {
        let s = StandIn::all_well("gap");
        let stamp = super::super::at(STAMP);
        let mut paused = Vec::new();
        waited(&stamp, 1000, 2, &mut |secs| paused.push(secs));
        assert!(paused.is_empty(), "no note, no wait");
        note(&stamp, 1000);
        assert!(stamp.starts_with(s.path("/")), "the note is kept in the stand-in computer");
        waited(&stamp, 1060, 2, &mut |secs| paused.push(secs));
        assert_eq!(paused, [GAP_SECS - 60]);
    }

    #[test]
    fn a_note_that_cannot_be_written_is_let_go() {
        let s = StandIn::all_well("gap-stuck");
        s.stuck("/run/trindle-installs/last-end");
        note(&super::super::at(STAMP), 5);
        assert_eq!(read_stamp(&super::super::at(STAMP)), None);
    }

    #[test]
    fn an_install_waits_while_dpkg_is_locked_and_goes_on_when_it_is_not() {
        let dir = std::env::temp_dir().join(format!("trindle-dpkg-lock-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("lock-frontend");
        let mut looks = 0;
        waited_for(&dir.join("missing"), &mut || looks += 1);
        assert_eq!(looks, 0, "no lock file, nothing to wait for");
        let held = std::fs::File::create(&file).unwrap();
        waited_for(&file, &mut || looks += 1);
        assert_eq!(looks, 0, "a file nobody holds");
        // SAFETY: flock is plain integers, for which all-zero is a valid value.
        let mut ask: libc::flock = unsafe { std::mem::zeroed() };
        ask.l_type = libc::F_WRLCK as _;
        ask.l_whence = libc::SEEK_SET as _;
        // SAFETY: an open file description lock on a file this test made, which conflicts with a look from another description.
        assert_eq!(unsafe { libc::fcntl(std::os::fd::AsRawFd::as_raw_fd(&held), libc::F_OFD_SETLK, &ask) }, 0);
        waited_for(&file, &mut || looks += 1);
        assert_eq!(looks, LOCK_LOOKS, "held to the end: it goes on after the last look");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn dpkgs_lock_is_waited_for_and_then_held() {
        let dir = std::env::temp_dir().join(format!("trindle-dpkg-take-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("lock-frontend");
        assert!(taken(&file, &mut || panic!("nothing to wait for")).is_none(), "no lock file");
        std::fs::write(&file, b"").unwrap();
        let mut other = taken(&file, &mut || panic!("a file nobody holds"));
        assert!(other.is_some());
        let mut looks = 0;
        let ours = taken(&file, &mut || {
            looks += 1;
            other = None;
        });
        assert!(ours.is_some() && looks == 1);
        looks = 0;
        assert!(taken(&file, &mut || looks += 1).is_none());
        assert_eq!(looks, LOCK_LOOKS, "never for ever");
        assert!(!lock_free(&file), "held until it is dropped");
        drop(ours);
        assert!(lock_free(&file));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
