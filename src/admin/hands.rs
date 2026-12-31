//! Keeps the record of what the person lets count as their own hands (hands_record.rs), for the compositor to read as it next starts.

use std::ffi::CString;
use std::path::{Path, PathBuf};

use super::flatpak::Person;
use super::home_room::{open_folder, open_in};
use super::{at, replace, Outcome};
use crate::toolkit::t;
use trindle_shared::hands_record::{carry_mark, path_in, read_to_change, reader_only, Record, CARRIED, RECORD_MODE, CARRY_TEXT, CAPTURE, CLICKING_HELPER, CONTROL, CONTROL_AND_CAPTURE, DROPPED_FREELY, FOLDER, HELD, KEPT, TAKEN};

pub(super) fn keep(args: &[String], on: bool) -> Outcome {
    let uid = asker()?;
    match args {
        [what, id, last] if on && last == HELD => keep_held(&kept_folder()?, uid, what, id, &mut std::io::stdout(), || answered(0, ANSWER_WITHIN_MS)),
        _ => keep_for(uid, args, on),
    }
}

const ANSWER_WITHIN_MS: libc::c_int = 10_000;

fn answered(pipe: std::os::fd::RawFd, within_ms: libc::c_int) -> bool {
    let want = format!("{TAKEN}\n");
    let mut got = vec![0u8; want.len()];
    let mut have = 0;
    while have < got.len() {
        let mut ready = libc::pollfd { fd: pipe, events: libc::POLLIN, revents: 0 };
        // SAFETY: one descriptor's entry, held for the call.
        if unsafe { libc::poll(&mut ready, 1, within_ms) } != 1 {
            return false;
        }
        let rest = &mut got[have..];
        // SAFETY: reads no more than `rest` has room for.
        let read = unsafe { libc::read(pipe, rest.as_mut_ptr().cast(), rest.len()) };
        if read <= 0 {
            return false;
        }
        have += read as usize;
    }
    got == want.as_bytes()
}

fn keep_held(folder: &Path, uid: u32, what: &str, id: &str, said: &mut dyn std::io::Write, taken: impl FnOnce() -> bool) -> Outcome {
    if ![CONTROL, CAPTURE, CONTROL_AND_CAPTURE].contains(&what) {
        return Err(USAGE.into());
    }
    let _held = held(folder)?;
    let mut before = Record::default();
    changed_locked(folder, uid, |record| {
        before = record.clone();
        record.set(what, Some(id), true)
    })?;
    if writeln!(said, "{KEPT}").and_then(|()| said.flush()).is_ok() && taken() {
        return Ok(());
    }
    changed_locked(folder, uid, |record| {
        record.take_back(what, id, &before);
        true
    })?;
    Err(String::new())
}

fn asker() -> Result<u32, String> {
    let uid = std::env::var("PKEXEC_UID").map_err(|e| format!("{} ({e})", t!("admin-pkexec-only")))?;
    uid.parse::<u32>().map_err(|e| e.to_string())
}

fn keep_for(uid: u32, args: &[String], on: bool) -> Outcome {
    let (what, id) = match args {
        [what] => (what.as_str(), None),
        [what, id] => (what.as_str(), Some(id.as_str())),
        _ => return Err(USAGE.into()),
    };
    if on && DROPPED_FREELY.contains(&what) {
        return Err(USAGE.into());
    }
    kept_for(uid, what, id, on)
}

const USAGE: &str = "usage: trindle-admin hands-keep|hands-drop clicking-helper|control ID|capture ID|control+capture ID";

pub(super) fn asked(args: &[String]) -> Outcome {
    asked_by(args, asker)
}

fn asked_by(args: &[String], who: impl FnOnce() -> Result<u32, String>) -> Outcome {
    use crate::common::password_ask::Guard;
    let thing = args.get(1).map_or("", String::as_str);
    match crate::common::password_ask::helper_step(args)? {
        Guard::Pair => super::bluetooth::pair(who()?, thing),
        Guard::Forget => super::bluetooth::forget(who()?, thing),
        Guard::Visible => super::bluetooth::visible(),
        g => match g.mark(thing) {
            Some((what, id)) => kept_for(who()?, what, id.as_deref(), true),
            None => Ok(()),
        },
    }
}

fn kept_for(uid: u32, what: &str, id: Option<&str>, on: bool) -> Outcome {
    changed_for(uid, |record| record.set(what, id, on))?;
    if what == CLICKING_HELPER {
        super::gone(&carry_mark(&at(CARRIED), uid))?;
    }
    Ok(())
}

pub(super) fn changed_for(uid: u32, change: impl FnOnce(&mut Record) -> bool) -> Outcome {
    changed_in(&kept_folder()?, uid, change)
}

pub(super) fn changed_in(folder: &Path, uid: u32, change: impl FnOnce(&mut Record) -> bool) -> Outcome {
    let _held = held(folder)?;
    changed_locked(folder, uid, change)
}

fn changed_locked(folder: &Path, uid: u32, change: impl FnOnce(&mut Record) -> bool) -> Outcome {
    let path = path_in(folder, uid);
    // SAFETY: asks the kernel for this process's own user id. It reads
    // nothing and cannot fail.
    let mut record = read_to_change(&path, unsafe { libc::geteuid() })?;
    if !change(&mut record) {
        return Err(USAGE.into());
    }
    group_of(uid).ok_or_else(|| t!("admin-user-none", name = uid.to_string()))?;
    super::replace_as(&path, record.text().as_bytes(), RECORD_MODE, Some(&reader_only(uid)))
}

fn held(folder: &Path) -> Result<std::fs::File, String> {
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::OpenOptionsExt;
    let dir = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(folder).map_err(|e| e.to_string())?;
    // SAFETY: a lock asked on a folder held open for the call.
    if unsafe { libc::flock(dir.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(dir)
}

pub(super) fn group_of(uid: u32) -> Option<u32> {
    let mut room = vec![0 as libc::c_char; 16 * 1024];
    // SAFETY: an all-zero passwd is a valid value to be filled in.
    let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
    let mut found: *mut libc::passwd = std::ptr::null_mut();
    // SAFETY: every pointer is to live room of the size given, for the call.
    let rc = unsafe { libc::getpwuid_r(uid, &mut entry, room.as_mut_ptr(), room.len(), &mut found) };
    (rc == 0 && !found.is_null()).then_some(entry.pw_gid)
}

fn kept_folder() -> Result<PathBuf, String> {
    use std::os::unix::fs::PermissionsExt;
    let folder = at(FOLDER);
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    Ok(folder)
}

const CARRIED_ONCE: &str = "/var/lib/trindle/hands-carried";
const OWN_HELPERS: [&str; 4] = [".local", "state", "trindle", "own-helpers"];
const MOST: u64 = 4096;

pub(super) fn carry() -> Outcome {
    let once = at(CARRIED_ONCE);
    if !absent(&once)? {
        return Ok(());
    }
    let marks = at(CARRIED);
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::create_dir_all(&marks).map_err(|e| e.to_string())?;
        std::fs::set_permissions(&marks, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    }
    replace(&once, b"", 0o644)?;
    for person in super::flatpak::people()? {
        if !absent(&path_in(&at(FOLDER), person.uid))? || !clicker_was_on(&person) {
            continue;
        }
        mark_carried(&marks, person.uid)?;
    }
    Ok(())
}

fn mark_carried(marks: &Path, uid: u32) -> Outcome {
    use std::os::unix::fs::DirBuilderExt;
    let own = path_in(marks, uid);
    match std::fs::DirBuilder::new().mode(0o755).create(&own) {
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => return Ok(()),
        made => made.map_err(|e| e.to_string())?,
    }
    replace(&carry_mark(marks, uid), CARRY_TEXT, 0o644)?;
    std::os::unix::fs::chown(&own, Some(uid), None).map_err(|e| e.to_string())
}

fn absent(path: &Path) -> Result<bool, String> {
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(e) => Err(e.to_string()),
        Ok(_) => Ok(false),
    }
}

fn clicker_was_on(person: &Person) -> bool {
    let text = read_under(&at(&person.home), &OWN_HELPERS, person.uid).unwrap_or_default();
    String::from_utf8_lossy(&text).lines().any(|l| l.trim() == CLICKING_HELPER)
}

fn read_under(home: &Path, names: &[&str], owner: u32) -> Option<Vec<u8>> {
    use std::io::Read;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::MetadataExt;
    let (last, folders) = names.split_last()?;
    let mut dir = open_folder(home)?;
    for name in folders {
        dir = open_in(dir.as_raw_fd(), &CString::new(*name).ok()?, libc::O_RDONLY | libc::O_DIRECTORY)?;
    }
    let file = open_in(dir.as_raw_fd(), &CString::new(*last).ok()?, libc::O_RDONLY | libc::O_NONBLOCK)?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.uid() != owner || meta.mode() & 0o022 != 0 || meta.len() > MOST {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(MOST + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= MOST).then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::super::stand_in::StandIn;
    use super::*;
    use trindle_shared::hands_record::{read_kept, CAPTURE, CONTROL};

    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn each_change_is_kept_in_the_askers_own_record() {
        let s = StandIn::new("hands", |_| Ok(()));
        // SAFETY: as above.
        let me = unsafe { libc::geteuid() };
        keep_for(1000, &args(&[CLICKING_HELPER]), true).unwrap();
        keep_for(1000, &args(&[CONTROL, "org.example.Steer"]), true).unwrap();
        keep_for(1000, &args(&[CAPTURE, "org.example.Steer"]), true).unwrap();
        keep_for(1000, &args(&[CAPTURE, "org.example.Steer"]), false).unwrap();
        let record = read_kept(&path_in(&s.path(FOLDER), 1000), me);
        assert!(record.clicker);
        assert_eq!(record.steers("org.example.Steer"), (true, false));
        assert!(!path_in(&s.path(FOLDER), 1001).exists());
        {
            use std::os::unix::fs::PermissionsExt;
            let path = path_in(&s.path(FOLDER), 1000);
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666)).unwrap();
            assert!(keep_for(1000, &args(&[CLICKING_HELPER]), false).is_err(), "a record anyone may write was written over");
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        }
        for wrong in [&[CLICKING_HELPER, "on"][..], &[CONTROL], &[CONTROL, "../x"], &["summon", "org.x"], &[], &[CONTROL, "org.x", "on"]] {
            assert!(keep_for(1000, &args(wrong), true).is_err(), "{wrong:?} was taken");
        }
    }

    #[test]
    fn a_held_mark_stays_only_when_told_it_was_taken() {
        let _s = StandIn::new("hands-taken", |_| Ok(()));
        // SAFETY: as above.
        let me = unsafe { libc::geteuid() };
        let (folder, id) = (kept_folder().unwrap(), "org.example.Steer");
        let steers = || read_kept(&path_in(&folder, me), me).steers(id);
        let held = |what: &str, taken: bool| {
            let mut said = Vec::new();
            let ended = keep_held(&folder, me, what, id, &mut said, || taken);
            assert_eq!(said, b"kept\n");
            assert_eq!(ended.is_ok(), taken, "a step that took back did not end as a failure");
        };
        held(CONTROL_AND_CAPTURE, false);
        assert_eq!(steers(), (false, false), "what was not taken was kept");
        held(CONTROL, true);
        held(CONTROL_AND_CAPTURE, false);
        assert_eq!(steers(), (true, false), "what was kept before the step was lost, or what was not taken kept");
        held(CAPTURE, true);
        assert_eq!(steers(), (true, true));
        assert!(keep_held(&folder, me, CLICKING_HELPER, id, &mut Vec::new(), || true).is_err());
    }

    #[test]
    fn only_a_whole_yes_in_time_is_a_yes() {
        use std::io::Write;
        use std::os::fd::AsRawFd;
        let heard = |wrote: &[u8], gone: bool| {
            let (read, mut write) = std::os::unix::net::UnixStream::pair().unwrap();
            write.write_all(wrote).unwrap();
            let kept = (!gone).then_some(write);
            let yes = answered(read.as_raw_fd(), 0);
            drop(kept);
            yes
        };
        assert!(heard(b"taken\n", false) && heard(b"taken\n", true));
        for (wrote, gone) in [(&b""[..], true), (b"", false), (b"take", true), (b"take", false), (b"other\n", false)] {
            assert!(!heard(wrote, gone), "{wrote:?} {gone}");
        }
        const { assert!(ANSWER_WITHIN_MS > 0, "no wait at all") };
    }

    #[test]
    fn a_held_mark_is_taken_back_when_nobody_can_be_told() {
        struct Gone;
        impl std::io::Write for Gone {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::ErrorKind::BrokenPipe.into())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let _s = StandIn::new("hands-gone", |_| Ok(()));
        // SAFETY: as above.
        let me = unsafe { libc::geteuid() };
        let folder = kept_folder().unwrap();
        assert!(keep_held(&folder, me, CONTROL, "org.example.Steer", &mut Gone, || panic!("asked though nobody heard")).is_err());
        assert_eq!(read_kept(&path_in(&folder, me), me).steers("org.example.Steer"), (false, false));
    }

    #[test]
    fn two_asks_at_once_cannot_undo_each_other() {
        let _s = StandIn::new("hands-two", |_| Ok(()));
        // SAFETY: as above.
        let me = unsafe { libc::geteuid() };
        let folder = kept_folder().unwrap();
        let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (at, them) = (folder.clone(), done.clone());
        let finished = move || done.load(std::sync::atomic::Ordering::SeqCst);
        let mut second = None;
        keep_held(&folder, me, CONTROL, "org.example.Steer", &mut Vec::new(), || {
            second = Some(std::thread::spawn(move || {
                keep_held(&at, me, CONTROL, "org.example.Steer", &mut Vec::new(), || true).unwrap();
                them.store(true, std::sync::atomic::Ordering::SeqCst);
            }));
            assert!(!crate::common::test_clock::until(200, &finished), "a second ask went ahead of the first's answer");
            false
        })
        .unwrap_err();
        second.unwrap().join().unwrap();
        assert!(read_kept(&path_in(&folder, me), me).steers("org.example.Steer").0, "the first ask's no undid the second's yes");
    }

    #[test]
    fn a_record_is_read_by_the_person_alone_and_changed_one_step_at_a_time() {
        use std::os::fd::AsRawFd;
        let s = StandIn::new("hands-held", |_| Ok(()));
        // SAFETY: as above.
        let me = unsafe { libc::geteuid() };
        keep_for(me, &args(&[CLICKING_HELPER]), true).unwrap();
        let record = path_in(&s.path(FOLDER), me);
        assert!(trindle_shared::hands_record::settled(&record, me), "the record is not root's, read by the person alone");
        assert!(!trindle_shared::hands_record::settled(&record, me + 1));
        let folder = s.path(FOLDER);
        let other = std::fs::File::open(&folder).unwrap();
        // SAFETY: a lock asked on a folder held open for the call.
        assert_eq!(unsafe { libc::flock(other.as_raw_fd(), libc::LOCK_EX) }, 0);
        let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (them, at) = (done.clone(), folder.clone());
        let step = std::thread::spawn(move || {
            changed_in(&at, me, |r| r.set(CONTROL, Some("org.example.Steer"), true)).unwrap();
            them.store(true, std::sync::atomic::Ordering::SeqCst);
        });
        let finished = || done.load(std::sync::atomic::Ordering::SeqCst);
        assert!(!crate::common::test_clock::until(200, finished), "a change went ahead while another step held the folder");
        drop(other);
        assert!(crate::common::test_clock::until(crate::common::test_clock::TURNS, finished));
        step.join().unwrap();
        let kept = read_kept(&path_in(&folder, me), me);
        assert!(kept.clicker && kept.steers("org.example.Steer").0, "a change was lost");
    }

    #[test]
    fn the_password_asks_own_step_keeps_the_mark_and_nothing_else_writes_it() {
        let s = StandIn::new("hands-ask", |_| Ok(()));
        // SAFETY: as above.
        let me = unsafe { libc::geteuid() };
        let ask = |words: &[&str]| asked_by(&args(words), || Ok(1000));
        let record = || read_kept(&path_in(&s.path(FOLDER), 1000), me);
        ask(&["control", "org.example.Steer"]).unwrap();
        assert!(!path_in(&s.path(FOLDER), 1000).exists(), "an act that keeps nothing wrote a record");
        ask(&["screen-reader"]).unwrap();
        ask(&["keyboard"]).unwrap();
        ask(&["made-input", "0fac:0ade keyd virtual keyboard"]).unwrap();
        let kept = record();
        assert!(kept.reader && kept.keyboard, "read aloud or the on-screen keyboard was not kept by root's step");
        assert_eq!(kept.devices(), ["0FAC:0ADE"]);
        for words in [&["made-input", "keyd virtual keyboard"][..], &["made-input", "two\nlines"], &["pair", "Keyboard"], &["forget", "Keyboard"]] {
            assert!(ask(words).is_err(), "{words:?} was let through");
        }
        changed_for(1000, |r| r.keep_bond(trindle_shared::hands_record::Bond {
            address: "AA:BB:CC:DD:EE:FF".into(), kind: "public".into(), digest: "0".repeat(64), keys: true })).unwrap();
        assert!(record().paired("AA:BB:CC:DD:EE:FF"));
        for words in [&["screen-reader"][..], &["on-screen-keyboard"], &["device", "1234:5678"], &["bluetooth", "AA:BB:CC:DD:EE:00"]] {
            assert!(keep_for(1000, &args(words), true).is_err(), "hands-keep wrote {words:?}, which only the ask may");
        }
        keep_for(1000, &args(&["screen-reader"]), false).unwrap();
        keep_for(1000, &args(&["bluetooth", "aa:bb:cc:dd:ee:ff"]), false).unwrap();
        keep_for(1000, &args(&["device", "0FAC:0ADE"]), false).unwrap();
        let kept = record();
        assert!(!kept.reader && kept.keyboard && kept.devices().is_empty() && !kept.paired("AA:BB:CC:DD:EE:FF"));
    }

    const OWN_HELPERS: &str = ".local/state/trindle/own-helpers";
    const ALLOWED: &str = ".local/share/trindle/plugins/org.example.Steer/allowed";

    fn older_files(s: &StandIn, home: &str) {
        use std::os::unix::fs::PermissionsExt;
        s.write(&format!("{home}/{OWN_HELPERS}"), b"reader\nclicking-helper\n");
        std::fs::set_permissions(s.path(&format!("{home}/{OWN_HELPERS}")), std::fs::Permissions::from_mode(0o644)).unwrap();
        s.write(&format!("{home}/{ALLOWED}"), b"control\ncapture\n");
    }

    fn record(s: &StandIn, uid: u32) -> Option<String> {
        std::fs::read_to_string(path_in(&s.path(FOLDER), uid)).ok()
    }

    fn pending(s: &StandIn, uid: u32) -> bool {
        // SAFETY: as above.
        trindle_shared::hands_record::carry_pending(&s.path(CARRIED), uid, unsafe { libc::geteuid() })
    }

    #[test]
    fn only_the_clicking_helper_is_carried_once_from_the_persons_own_plain_file() {
        // SAFETY: as above.
        let me = unsafe { libc::geteuid() };
        let s = StandIn::new("hands-carry", |_| Ok(()));
        s.write("/etc/passwd", format!("john:x:{me}:{me}::/home/john:/bin/sh\njane:x:{}:{me}::/home/jane:/bin/sh\n", me + 1).as_bytes());
        older_files(&s, "/home/john");
        older_files(&s, "/home/jane");
        carry().unwrap();
        assert_eq!(record(&s, me), None, "the home's word became root's record");
        assert!(pending(&s, me), "root left no mark of the carry");
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(std::fs::metadata(path_in(&s.path(CARRIED), me)).unwrap().uid(), me, "the person cannot take the mark away");
        }
        assert_eq!((record(&s, me + 1), pending(&s, me + 1)), (None, false), "files of another owner were believed");
        keep_for(me, &args(&[CLICKING_HELPER]), true).unwrap();
        assert_eq!(record(&s, me).as_deref(), Some("clicking-helper\n"), "kept with the password, it was not recorded");
        assert!(!carry_mark(&s.path(CARRIED), me).exists(), "the carry outlived the choice");
        std::fs::remove_file(path_in(&s.path(FOLDER), me)).unwrap();
        std::fs::remove_dir(path_in(&s.path(CARRIED), me)).unwrap();
        carry().unwrap();
        assert_eq!((record(&s, me), pending(&s, me)), (None, false), "a second run read the home again");

        let s = StandIn::new("hands-carry-drop", |_| Ok(()));
        s.write("/etc/passwd", format!("john:x:{me}:{me}::/home/john:/bin/sh\n").as_bytes());
        older_files(&s, "/home/john");
        carry().unwrap();
        assert!(pending(&s, me));
        keep_for(me, &args(&[CLICKING_HELPER]), false).unwrap();
        assert_eq!((record(&s, me).as_deref(), pending(&s, me)), (Some(""), false), "dropped, the carry stood");

        let s = StandIn::new("hands-carry-links", |_| Ok(()));
        s.write("/etc/passwd", format!("john:x:{me}:{me}::/home/john:/bin/sh\n").as_bytes());
        older_files(&s, "/elsewhere");
        std::fs::create_dir_all(s.path("/home/john")).unwrap();
        std::os::unix::fs::symlink(s.path("/elsewhere/.local"), s.path("/home/john/.local")).unwrap();
        carry().unwrap();
        assert_eq!((record(&s, me), pending(&s, me)), (None, false), "a file reached through a link was believed");

        let s = StandIn::new("hands-carry-open", |_| Ok(()));
        s.write("/etc/passwd", format!("john:x:{me}:{me}::/home/john:/bin/sh\n").as_bytes());
        older_files(&s, "/home/john");
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(s.path(&format!("/home/john/{OWN_HELPERS}")), std::fs::Permissions::from_mode(0o664)).unwrap();
        }
        carry().unwrap();
        assert_eq!((record(&s, me), pending(&s, me)), (None, false), "a file others may write was believed");

        let s = StandIn::new("hands-carry-off", |_| Ok(()));
        s.write("/etc/passwd", format!("john:x:{me}:{me}::/home/john:/bin/sh\n").as_bytes());
        s.write(&format!("/home/john/{ALLOWED}"), b"control\ncapture\n");
        carry().unwrap();
        assert_eq!((record(&s, me), pending(&s, me)), (None, false), "something was carried with the clicking helper off");
    }
}
