//! The move to the chip's new way, at the first start after the update, once the older way's key is in hand.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use trindle_shared::boot_measure;
use trindle_shared::chip_pin::approve::Value;
use trindle_shared::chip_pin::{self, moving, way, Room};
use trindle_shared::luks_chip::{chip_seen, read_header, Header};

use crate::keys::Secret;

const ROOM: &str = "/run";
const LOOK: &str = "/run/trindle-look";
const LOOK_NAME: &str = "trindle-look";
const LOOKED: &str = "/run/trindle-unlock-looked";
const OPTIONS: &str = "ro,nodev,nosuid,noexec,rescue=nologreplay,subvol=@swap";

const STEP: std::time::Duration = std::time::Duration::from_secs(60);

const CLOSE_TRIES: u32 = 5;
const CLOSE_GAP: std::time::Duration = std::time::Duration::from_millis(200);

static LOCKED: AtomicBool = AtomicBool::new(false);
pub static STOPPED: AtomicBool = AtomicBool::new(false);

extern "C" fn on_stop(_: libc::c_int) {
    STOPPED.store(true, Ordering::SeqCst);
}

pub fn stopped() -> bool {
    STOPPED.load(Ordering::SeqCst)
}

pub fn note_stops() {
    for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
        // SAFETY: a handler that only sets an atomic.
        unsafe { libc::signal(signal, on_stop as *const () as libc::sighandler_t) };
    }
}

pub fn none_left() -> bool {
    none_left_at(&Path::new("/dev/mapper").join(LOOK_NAME), Path::new(LOOK))
}

fn none_left_at(mapper: &Path, dir: &Path) -> bool {
    let there = || std::fs::symlink_metadata(mapper).is_ok();
    if !there() {
        return true;
    }
    let _ = run(&["umount", &dir.to_string_lossy()], None);
    let _ = std::fs::remove_dir(dir);
    close();
    !there()
}

fn close() -> bool {
    (0..CLOSE_TRIES).any(|n| {
        if n > 0 {
            std::thread::sleep(CLOSE_GAP);
        }
        run(&["cryptsetup", "close", LOOK_NAME], None).is_some()
    })
}

pub fn lock_memory() {
    // SAFETY: mlockall takes only flags and changes nothing but how this process's pages are kept.
    let done = unsafe { libc::mlockall(libc::MCL_CURRENT | libc::MCL_FUTURE) } == 0;
    LOCKED.store(done, Ordering::SeqCst);
}

pub struct Ready {
    device: String,
    header: Header,
    found: moving::Found,
    values: Vec<(u32, Value)>,
}

pub fn prepare(device: Option<&str>, old_key: &[u8]) -> Option<Ready> {
    let device = device?;
    if !LOCKED.load(Ordering::SeqCst) || !chip_seen() {
        return None;
    }
    let values = way::now_at_start(Path::new(boot_measure::PCR_DIR))?;
    let header = read_header(std::fs::File::open(device).ok()?)?;
    if !first_look(Path::new(LOOKED)) {
        return None;
    }
    let found = {
        let look = Look::open(Path::new(LOOK), device, old_key, &STOPPED)?;
        moving::found_in(&look.dir)?
    };
    (found.expected.as_ref() == Some(&values)).then(|| Ready { device: device.to_string(), header, found, values })
}

fn first_look(note: &Path) -> bool {
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(note).is_ok()
}

impl Ready {
    pub fn finish(self, old_key: &[u8], pin: Option<&str>) -> bool {
        if !LOCKED.load(Ordering::SeqCst) || stopped() {
            return false;
        }
        let Ok(room) = Room::new(Path::new(ROOM)) else { return false };
        moving::move_with(&room, &self.device, &self.header, old_key, pin, &self.found, &self.values, Path::new(way::OPENED))
    }

    #[cfg(test)]
    pub fn made_up() -> Ready {
        let found = moving::Found { signer: trindle_shared::chip_pin::approve::Signer::make().unwrap(), named: None, expected: None };
        Ready { device: "/nonexistent".into(), header: Header { uuid: String::new(), json: String::new() }, found, values: Vec::new() }
    }
}

pub fn waiting(device: Option<&str>) -> bool {
    device.and_then(|d| read_header(std::fs::File::open(d).ok()?)).is_some_and(|h| way::waits(&h))
}

pub fn moved(device: Option<&str>, old_key: Secret, pin: Option<&str>) -> Option<Secret> {
    if waiting(device) {
        return Some(old_key);
    }
    opens(prepare(device, &old_key), old_key, pin)
}

fn opens(ready: Option<Ready>, old_key: Secret, pin: Option<&str>) -> Option<Secret> {
    ready?.finish(&old_key, pin);
    Some(old_key)
}

struct Look {
    dir: PathBuf,
    mounted: bool,
    opened: bool,
}

impl Look {
    fn open(at: &Path, device: &str, old_key: &[u8], stopped: &AtomicBool) -> Option<Look> {
        let mut look = Look { dir: at.to_path_buf(), mounted: false, opened: false };
        let mapper = match open_already() {
            Some(m) => m,
            None => {
                if step(&["cryptsetup", "open", "--readonly", "--key-file=-", device, LOOK_NAME], Some(old_key), stopped).is_none() {
                    none_left();
                    return None;
                }
                look.opened = true;
                Path::new("/dev/mapper").join(LOOK_NAME)
            }
        };
        let _ = std::fs::remove_dir(&look.dir);
        std::os::unix::fs::DirBuilderExt::mode(&mut std::fs::DirBuilder::new(), 0o700).create(&look.dir).ok()?;
        let _ = step(&["modprobe", "-q", "btrfs"], None, stopped);
        look.mounted = true;
        step(&["mount", "-t", "btrfs", "-o", OPTIONS, &mapper.to_string_lossy(), &look.dir.to_string_lossy()], None, stopped)?;
        Some(look)
    }
}

impl Drop for Look {
    fn drop(&mut self) {
        if self.mounted {
            let _ = run(&["umount", &self.dir.to_string_lossy()], None);
        }
        let _ = std::fs::remove_dir(&self.dir);
        if self.opened {
            close();
        }
    }
}

fn open_already() -> Option<PathBuf> {
    let name = std::env::var("CRYPTTAB_NAME").ok()?;
    let sound = !name.is_empty() && name.len() < 128 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)) && !name.starts_with('.');
    let path = Path::new("/dev/mapper").join(name);
    (sound && path.exists()).then_some(path)
}

fn run(args: &[&str], input: Option<&[u8]>) -> Option<()> {
    step(args, input, &AtomicBool::new(false))
}

fn step(args: &[&str], input: Option<&[u8]>, stopped: &AtomicBool) -> Option<()> {
    let mut cmd = Command::new(args[0]);
    cmd.args(&args[1..]).stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::null()).stderr(Stdio::null());
    chip_pin::run_until(&mut cmd, input, STEP, stopped).ok()?.status.success().then_some(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn stand_ins(dir: &Path, failing: &[&str]) {
        std::fs::create_dir_all(dir).unwrap();
        for step in ["cryptsetup", "mount", "umount", "modprobe"] {
            let end = if failing.contains(&step) { "exit 1" } else { "exit 0" };
            std::fs::write(dir.join(step), format!("#!/bin/sh\necho \"{step} $*\" >> {}/asked\ncat > /dev/null\n{end}\n", dir.display())).unwrap();
            Command::new("chmod").arg("755").arg(dir.join(step)).status().unwrap();
        }
    }

    pub fn header_file(at: &Path, tokens: &[&str]) {
        const UUID: &str = "0b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b";
        let json = format!(r#"{{"keyslots":{{"0":{{}},"1":{{}}}},"tokens":{{{}}}}}"#, tokens.join(",").replace("UUID", UUID));
        let mut disk = vec![0u8; 16384];
        disk[..6].copy_from_slice(b"LUKS\xba\xbe");
        disk[6..8].copy_from_slice(&2u16.to_be_bytes());
        disk[8..16].copy_from_slice(&16384u64.to_be_bytes());
        disk[168..204].copy_from_slice(UUID.as_bytes());
        disk[4096..4096 + json.len()].copy_from_slice(json.as_bytes());
        std::fs::write(at, disk).unwrap();
    }

    pub const CLEVIS: &str = r#""0":{"type":"clevis","keyslots":["1"],"jwe":{"protected":"eyJjbGV2aXMiOnsicGluIjoidHBtMiJ9fQ"}}"#;
    pub const MARK: &str = r#""1":{"type":"trindle-password-known","keyslots":[],"uuid":"UUID"}"#;

    #[test]
    fn a_waiting_disk_is_given_its_older_key_and_nothing_is_done_to_it() {
        let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        let dir = trindle_shared::files::private_temp("waiting-disk").unwrap();
        let path = std::env::var("PATH").unwrap_or_default();
        stand_ins(&dir.join("bin"), &[]);
        std::env::set_var("PATH", format!("{}:{path}", dir.join("bin").display()));
        let disk = dir.join("disk");
        let at = disk.to_str();
        let key = || Secret::new(b"older key".to_vec());
        header_file(&disk, &[CLEVIS]);
        assert!(waiting(at));
        assert_eq!(moved(at, key(), None).as_deref().map(|k| k.to_vec()), Some(b"older key".to_vec()));
        assert_eq!(moved(at, key(), Some("2468")).as_deref().map(|k| k.to_vec()), Some(b"older key".to_vec()), "with the older way's PIN too");
        assert!(asked(&dir.join("bin")).is_empty(), "nothing run against the disk: {:?}", asked(&dir.join("bin")));
        header_file(&disk, &[CLEVIS, MARK]);
        assert!(!waiting(at) && moved(at, key(), None).is_none(), "marked, and not the start kept for the move");
        header_file(&disk, &[CLEVIS, &MARK.replace("UUID", "1b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b")]);
        assert!(waiting(at), "another disk's mark is none");
        std::fs::write(&disk, b"not a header").unwrap();
        assert!(!waiting(at) && !waiting(None) && !waiting(dir.join("none").to_str()), "a header that cannot be read waits for nothing");
        std::env::set_var("PATH", path);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn asked(dir: &Path) -> Vec<String> {
        std::fs::read_to_string(dir.join("asked")).unwrap_or_default().lines()
            .map(|l| l.split_whitespace().take(2).map(|w| if w.starts_with('/') { "/" } else { w }).collect::<Vec<_>>().join(" ")).collect()
    }

    #[test]
    fn the_look_is_unmounted_and_closed_however_it_ends() {
        let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        std::env::remove_var("CRYPTTAB_NAME");
        let base = std::env::temp_dir().join(format!("trindle-look-{}", std::process::id()));
        let path = std::env::var("PATH").unwrap_or_default();
        for (case, failing, want) in [
            ("whole", &[][..], &["cryptsetup open", "modprobe -q", "mount -t", "umount /", "cryptsetup close"][..]),
            ("no-mount", &["mount"][..], &["cryptsetup open", "modprobe -q", "mount -t", "umount /", "cryptsetup close"][..]),
            ("no-open", &["cryptsetup"][..], &["cryptsetup open"][..]),
        ] {
            let bin = base.join(case).join("bin");
            stand_ins(&bin, failing);
            std::env::set_var("PATH", format!("{}:{path}", bin.display()));
            let at = base.join(case).join("look");
            let look = Look::open(&at, "/dev/null", b"older key", &AtomicBool::new(false));
            assert_eq!(look.is_some(), failing.is_empty(), "{case}");
            drop(look);
            assert_eq!(asked(&bin), want, "{case}");
            assert!(!at.exists(), "{case}: the folder goes");
        }
        let bin = base.join("stopped").join("bin");
        stand_ins(&bin, &[]);
        std::env::set_var("PATH", format!("{}:{path}", bin.display()));
        assert!(Look::open(&base.join("stopped").join("look"), "/dev/null", b"older key", &AtomicBool::new(true)).is_none());
        assert!(asked(&bin).is_empty(), "no step begun: {:?}", asked(&bin));
        let slow = std::fs::read_to_string(bin.join("mount")).unwrap().replace("exit 0", "sleep 30");
        std::fs::write(bin.join("mount"), slow).unwrap();
        let stopped = std::sync::Arc::new(AtomicBool::new(false));
        let signal = stopped.clone();
        let log = bin.join("asked");
        let soon = std::thread::spawn(move || {
            crate::test_clock::until(crate::test_clock::TURNS, || std::fs::read_to_string(&log).unwrap_or_default().contains("mount -t"));
            signal.store(true, Ordering::SeqCst);
        });
        let at = base.join("stopped").join("look");
        let ended = crate::test_clock::prompt(crate::test_clock::TURNS, move || Look::open(&at, "/dev/null", b"older key", &stopped).is_none());
        assert_eq!(ended, Some(true), "the step was ended, not waited for");
        soon.join().unwrap();
        assert_eq!(asked(&bin), ["cryptsetup open", "modprobe -q", "mount -t", "umount /", "cryptsetup close"], "closed all the same");
        std::env::set_var("PATH", path);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_look_left_open_is_closed() {
        let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        let base = std::env::temp_dir().join(format!("trindle-look-left-{}", std::process::id()));
        let path = std::env::var("PATH").unwrap_or_default();
        for (case, closes, want) in [("none", true, 0), ("closes", true, 2), ("stuck", false, 1 + CLOSE_TRIES as usize)] {
            let bin = base.join(case).join("bin");
            stand_ins(&bin, if closes { &[] } else { &["cryptsetup"] });
            let mapper = base.join(case).join("mapper");
            if case != "none" {
                std::fs::write(&mapper, "").unwrap();
            }
            if closes {
                let step = std::fs::read_to_string(bin.join("cryptsetup")).unwrap().replace("exit 0", &format!("rm -f {}\nexit 0", mapper.display()));
                std::fs::write(bin.join("cryptsetup"), step).unwrap();
            }
            std::env::set_var("PATH", format!("{}:{path}", bin.display()));
            assert_eq!(none_left_at(&mapper, &base.join(case).join("look")), closes, "{case}");
            let asked = asked(&bin);
            assert_eq!(asked.len(), want, "{case}: {asked:?}");
            assert!(asked.iter().skip(1).all(|a| a == "cryptsetup close") && asked.first().is_none_or(|a| a == "umount /"), "{case}: {asked:?}");
        }
        std::env::set_var("PATH", path);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_signal_to_end_is_only_noted() {
        let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        note_stops();
        STOPPED.store(false, Ordering::SeqCst);
        // SAFETY: a signal to this process, whose handler only sets an atomic.
        unsafe { libc::raise(libc::SIGTERM) };
        assert!(STOPPED.swap(false, Ordering::SeqCst));
    }

    #[test]
    fn no_move_unless_memory_is_locked() {
        LOCKED.store(false, Ordering::SeqCst);
        assert!(!Ready::made_up().finish(b"older key", None));
        assert!(prepare(Some("/nonexistent"), b"older key").is_none(), "nor is a start looked at for it");
    }

    #[test]
    fn the_disk_is_looked_at_once_a_start() {
        let dir = std::env::temp_dir().join(format!("trindle-looked-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let note = dir.join("looked");
        assert!(first_look(&note));
        assert!(!first_look(&note) && !first_look(&note), "no second look");
        assert!(!first_look(&dir.join("no-such-folder").join("looked")), "nor one whose note cannot be left");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_move_that_fails_still_gives_the_key_that_opens_this_start() {
        LOCKED.store(false, Ordering::SeqCst);
        let key = || Secret::new(b"older key".to_vec());
        assert_eq!(opens(Some(Ready::made_up()), key(), None).as_deref().map(|k| &k[..]), Some(&b"older key"[..]));
        assert!(opens(None, key(), None).is_none());
    }
}
