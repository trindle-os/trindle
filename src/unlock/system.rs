//! The chip's way in the running system, run as root.

use std::path::Path;
use std::process::ExitCode;

use trindle_shared::boot_record::{self, RECORD};
use trindle_shared::boot_measure;
use trindle_shared::boot_menu;
use trindle_shared::chip_pin::after::{self, read_small, text, this_start, Kept, Next, Older, Proof, Start, Started, BEFORE, FIRMWARE, HEADER, MOVED_NOTE, AFTER_OWED, OLDER_LEFT, PASSWORD_NEXT, SAID, SECURE_BOOT_FIRMWARE, STATE};
use trindle_shared::chip_pin::rule;
use trindle_shared::chip_pin::way::{self, SIGN_KEY};
use trindle_shared::chip_pin::{self, first, older, Room};
use trindle_shared::luks_chip::{chip_slots, leave, read_header, valid_uuid, Header, WAITING_KEY, WAITING_PIN};

const ROOM: &str = "/run";
const CRYPTTAB: &str = "/etc/crypttab";

pub fn crypt_device(crypttab: &str) -> Option<String> {
    crypttab.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).find_map(|l| {
        let uuid = l.split_whitespace().nth(1)?.strip_prefix("UUID=")?;
        valid_uuid(uuid).then(|| format!("/dev/disk/by-uuid/{uuid}"))
    })
}

fn said(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("trindle-unlock: {why}");
            ExitCode::FAILURE
        }
    }
}

pub fn setup_first(device: Option<&str>) -> ExitCode {
    let Some(device) = device.filter(|d| d.strip_prefix("/dev/disk/by-uuid/").is_some_and(valid_uuid)) else {
        eprintln!("usage: trindle-unlock --chip-setup /dev/disk/by-uuid/UUID");
        return ExitCode::FAILURE;
    };
    let password = zeroize::Zeroizing::new(std::fs::read(WAITING_KEY).unwrap_or_default());
    let pin = zeroize::Zeroizing::new(std::fs::read_to_string(WAITING_PIN).unwrap_or_default());
    let pin = Some(pin.trim()).filter(|p| !p.is_empty());
    let uuid = device.trim_start_matches("/dev/disk/by-uuid/");
    said(this_start(device, uuid, |start| {
        let room = Room::new(Path::new(ROOM))?;
        first::set_up(&room, start, &password, pin, &first::here(), &mut || std::thread::sleep(first::WAIT), &mut |line| eprintln!("trindle-unlock: {line}"))
    }))
}

pub fn started() -> ExitCode {
    let Some(device) = crypt_device(&text(CRYPTTAB)) else { return ExitCode::SUCCESS };
    let result = after_start(&device);
    if let Some(header) = std::fs::File::open(&device).ok().and_then(read_header) {
        if let Some(word) = said_after(&result, &header.json) {
            leave(Path::new(SAID), &format!("{word}\n"));
        }
        let seven = boot_measure::read_pcr(Path::new(boot_measure::PCR_DIR), 7);
        after::note_state(Path::new(STATE), &header, Path::new(MOVED_NOTE), seven.as_ref());
    }
    said(result)
}

fn said_after(result: &Result<(), String>, json: &str) -> Option<&'static str> {
    let left = way::keys(json).iter().any(|(_, k)| way::older_left(json, k.sealed.slot));
    (result.is_err() && left).then_some(OLDER_LEFT)
}

fn before_move(room: &Room, device: &str, header: &Header) -> Result<(), String> {
    if this_start(device, &header.uuid, |start| after::before_move(room, start, &after::kept_here()))? == Older::Refused {
        leave(Path::new(SAID), &format!("{HEADER}\n"));
        return Ok(());
    }
    keep_older(room, device, header)
}

fn keep_older(room: &Room, device: &str, header: &Header) -> Result<(), String> {
    this_start(device, &header.uuid, |start| after::keep_older_state(start, Path::new(rule::SECURE_BOOT), || older_proof(room, device, header)))
}

fn older_proof(room: &Room, device: &str, header: &Header) -> Proof {
    let sealed_now = boot_measure::read_pcr(Path::new(boot_measure::PCR_DIR), 7).and_then(|seven| older::opens_now(&header.json, &seven)) == Some(true);
    match chip_pin::token(&header.json) {
        _ if !sealed_now => Proof::None,
        Some(token) if chip_pin::loads(room, &header.uuid, &token) => Proof::Pin,
        Some(_) => Proof::None,
        None if chip_slots(&header.json).into_iter().any(|slot| clevis_opens(device, slot)) => Proof::Key,
        None => Proof::None,
    }
}

fn clevis_opens(device: &str, slot: u32) -> bool {
    const TRY: &str = r#"timeout 60 clevis luks pass -d "$1" -s "$2" | timeout 60 cryptsetup open --test-passphrase --batch-mode --key-file=- --key-slot "$2" "$1""#;
    std::process::Command::new("sh").args(["-c", TRY, "sh", device, &slot.to_string()])
        .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
        .status().is_ok_and(|s| s.success())
}

#[derive(Debug, PartialEq)]
enum Disk {
    Waits,
    Older,
    Chip,
    Plain,
}

impl Disk {
    fn of(header: &Header, opens: Option<bool>) -> Disk {
        if way::on_older(&header.json) {
            if way::waits(header) && opens != Some(false) { Disk::Waits } else { Disk::Older }
        } else if way::keys(&header.json).is_empty() {
            Disk::Plain
        } else {
            Disk::Chip
        }
    }

    fn here(header: &Header) -> Disk {
        Disk::of(header, older_opens(header))
    }
}

fn older_opens(header: &Header) -> Option<bool> {
    boot_measure::read_pcr(Path::new(boot_measure::PCR_DIR), 7).and_then(|seven| older::opens_now(&header.json, &seven))
}

fn opens_next(kept: bool, older_opens: Option<bool>) -> bool {
    kept && older_opens != Some(false)
}

fn waiting_start(room: &Room, device: &str, header: &Header, kept: &Kept) -> Result<(), String> {
    after::forget_next(kept.expected)?;
    boot_record::forget(kept.record)?;
    keep_older(room, device, header)
}

fn after_start(device: &str) -> Result<(), String> {
    let header = read_header(std::fs::File::open(device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    let room = Room::new(Path::new(ROOM))?;
    match Disk::here(&header) {
        Disk::Waits => return waiting_start(&room, device, &header, &after::kept_here()),
        Disk::Older | Disk::Plain => return before_move(&room, device, &header),
        Disk::Chip => {}
    }
    this_start(device, &header.uuid, |start| started_with(&room, device, start, &after::kept_here()))
}

fn started_with(room: &Room, device: &str, start: &Start, kept: &Kept) -> Result<(), String> {
    after::after_move(room, device, start.uuid, kept)?;
    let signer = way::kept_signer(kept.sign_key)?;
    let started = after::started(room, &signer, start)?;
    match started {
        Started::Not(why) => leave(Path::new(SAID), &format!("{}\n", why.word())),
        Started::Firmware => leave(Path::new(SAID), &format!("{FIRMWARE}\n")),
        Started::KeysAndFirmware => leave(Path::new(SAID), &format!("{SECURE_BOOT_FIRMWARE}\n")),
        Started::OlderLeft => leave(Path::new(SAID), &format!("{OLDER_LEFT}\n")),
        _ => {}
    }
    after::first_record(&started, start, Path::new(RECORD))?;
    if matches!(started, Started::Approved | Started::Tidied) {
        after::keep_approved(start, Path::new(rule::SECURE_BOOT), Path::new(rule::FIRMWARE))?;
    }
    forget_refusal(&started, Path::new(trindle_shared::luks_chip::REFUSED));
    clock(room, device)
}

fn forget_refusal(started: &Started, refused: &Path) {
    if *started == Started::Approved {
        let _ = std::fs::remove_file(refused);
    }
}

fn clock(room: &Room, device: &str) -> Result<(), String> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    after::keep_clock(room, device, &text("/etc/adjtime"), &read_small("/etc/localtime", 1 << 20), now).map(drop)
}

pub fn keep_clock() -> ExitCode {
    let Some(device) = crypt_device(&text(CRYPTTAB)) else { return ExitCode::SUCCESS };
    said(Room::new(Path::new(ROOM)).and_then(|room| clock(&room, &device)))
}

pub fn before_update(menu_wait: Option<std::time::Duration>) -> ExitCode {
    if take_owed(Path::new(AFTER_OWED)) {
        after_update(menu_wait);
        if Path::new(AFTER_OWED).exists() {
            return ExitCode::SUCCESS;
        }
    }
    if let Some(device) = crypt_device(&text(CRYPTTAB)) {
        let header = std::fs::File::open(&device).ok().and_then(read_header).filter(|h| Disk::here(h) == Disk::Older);
        if let Some(header) = header {
            let _ = said(Room::new(Path::new(ROOM)).and_then(|room| before_move(&room, &device, &header)));
            leave(Path::new(PASSWORD_NEXT), "yes\n");
        }
    }
    let word = before_word(Path::new(RECORD), after::record_now());
    leave(Path::new(BEFORE), &format!("{word}\n"));
    ExitCode::SUCCESS
}

fn before_word(record: &Path, now: Result<boot_record::Record, String>) -> &'static str {
    match (boot_record::load(record), now) {
        (Some(was), Ok(now)) if boot_record::changed(&was, &now).is_empty() => "same",
        _ => "changed",
    }
}

pub fn after_update(menu_wait: Option<std::time::Duration>) -> ExitCode {
    let notes = [AFTER_OWED, BEFORE].map(Path::new);
    let Some(device) = crypt_device(&text(CRYPTTAB)) else {
        take_notes(&notes);
        return ExitCode::SUCCESS;
    };
    let Ok(_menu) = menu_for(Path::new(boot_menu::LOCK), menu_wait, DPKG_LOOK) else {
        eprintln!("trindle-unlock: the boot menu was still being made after {} seconds", menu_wait.unwrap_or_default().as_secs());
        let chip = std::fs::File::open(&device).ok().and_then(read_header).is_some_and(|h| matches!(Disk::here(&h), Disk::Older | Disk::Chip));
        menu_timed_out(menu_wait == Some(HOOK_WAIT), chip, Path::new(AFTER_OWED), Path::new(PASSWORD_NEXT), start_after_unit);
        return ExitCode::FAILURE;
    };
    let before = take_notes(&notes);
    let before_same = before.trim() == "same";
    said((|| {
        let header = read_header(std::fs::File::open(&device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
        let disk = Disk::here(&header);
        if disk == Disk::Waits {
            return said_next(Path::new(PASSWORD_NEXT), boot_record::note_since_start(Path::new(RECORD)).map(|()| true));
        }
        if disk == Disk::Older {
            if let Err(why) = Room::new(Path::new(ROOM)).and_then(|room| keep_older(&room, &device, &header)) {
                eprintln!("trindle-unlock: {why}");
            }
            let foretold = match boot_record::load(Path::new(RECORD)) {
                Some(was) => this_start(&device, &header.uuid, |s| after::after_update_older(before_same, &was, &after::record_now()?, s, &after::kept_here())),
                None => Ok(false),
            };
            return said_next(Path::new(PASSWORD_NEXT), foretold.map(|kept| opens_next(kept, older_opens(&header))));
        }
        if way::keys(&header.json).is_empty() {
            return Ok(());
        }
        let Some(was) = boot_record::load(Path::new(RECORD)) else { return Ok(()) };
        let now = after::record_now()?;
        let room = Room::new(Path::new(ROOM))?;
        let signer = way::kept_signer(Path::new(SIGN_KEY))?;
        let next = this_start(&device, &header.uuid, |start| {
            after::bind_two(&room, &signer, start, before_same.then_some(&was))?;
            after::after_update(&room, &device, &signer, before_same, &was, &now, start, Path::new(RECORD))
        })?;
        foretell(&next, Path::new(PASSWORD_NEXT));
        Ok(())
    })())
}

fn foretell(next: &Next, password_next: &Path) {
    match next {
        Next::Changed => {}
        Next::Asks => leave(password_next, "yes\n"),
        Next::Same | Next::Approved => {
            let _ = std::fs::remove_file(password_next);
        }
    }
}

fn menu_timed_out(from_apt: bool, chip: bool, owed: &Path, password_next: &Path, start_unit: impl FnOnce() -> bool) {
    leave(owed, "");
    if from_apt {
        start_unit();
    }
    if chip {
        leave(password_next, "yes\n");
    }
}

fn start_after_unit() -> bool {
    use std::process::{Command, Stdio};
    Command::new("systemctl").args(["start", "--no-block", "trindle-chip-after-update.service"])
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

fn take_notes(notes: &[&Path]) -> String {
    let word = notes.last().map(|n| String::from_utf8_lossy(&read_small(&n.to_string_lossy(), 64)).into_owned()).unwrap_or_default();
    for note in notes {
        let _ = std::fs::remove_file(note);
    }
    word
}

fn said_next(note: &Path, foretold: Result<bool, String>) -> Result<(), String> {
    match foretold {
        Ok(true) => match std::fs::remove_file(note) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        },
        Ok(false) => {
            leave(note, "yes\n");
            Ok(())
        }
        Err(why) => {
            leave(note, "yes\n");
            Err(why)
        }
    }
}

fn take_owed(owed: &Path) -> bool {
    std::fs::remove_file(owed).is_ok()
}

const DPKG_WAIT: std::time::Duration = std::time::Duration::from_secs(30 * 60);
const DPKG_LOOK: std::time::Duration = std::time::Duration::from_secs(2);
pub const HOOK_WAIT: std::time::Duration = std::time::Duration::from_secs(120);

pub fn after_apt() -> ExitCode {
    let locks = ["/var/lib/dpkg/lock-frontend", "/var/lib/dpkg/lock"].map(Path::new);
    match held_free(&locks, DPKG_WAIT, DPKG_LOOK) {
        Some(_held) if take_owed(Path::new(AFTER_OWED)) => after_update(Some(DPKG_WAIT)),
        Some(_held) => ExitCode::SUCCESS,
        None => {
            eprintln!("trindle-unlock: apt was still running after {} minutes", DPKG_WAIT.as_secs() / 60);
            ExitCode::FAILURE
        }
    }
}

fn menu_for(path: &Path, wait: Option<std::time::Duration>, look: std::time::Duration) -> Result<Option<std::fs::File>, ()> {
    match wait {
        Some(wait) => menu_held(path, wait, look).map(Some).ok_or(()),
        None => Ok(None),
    }
}

fn menu_held(path: &Path, wait: std::time::Duration, look: std::time::Duration) -> Option<std::fs::File> {
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::OpenOptionsExt;
    let file = std::fs::OpenOptions::new().read(true).write(true).create(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(path).ok()?;
    let start = std::time::Instant::now();
    // SAFETY: the descriptor is open while `file` lives.
    while unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        if start.elapsed() >= wait {
            return None;
        }
        std::thread::sleep(look);
    }
    Some(file)
}

fn held_free(locks: &[&Path], wait: std::time::Duration, look: std::time::Duration) -> Option<Vec<std::fs::File>> {
    use std::os::fd::AsRawFd;
    let start = std::time::Instant::now();
    loop {
        let held: Option<Vec<std::fs::File>> = locks.iter().map(|path| {
            let file = std::fs::File::open(path).ok()?;
            // SAFETY: an all-zero flock is valid; the fields that matter are set next.
            let mut ask: libc::flock = unsafe { std::mem::zeroed() };
            ask.l_type = libc::F_RDLCK as libc::c_short;
            ask.l_whence = libc::SEEK_SET as libc::c_short;
            // SAFETY: the descriptor is open while `file` lives, and `ask` outlives the call.
            (unsafe { libc::fcntl(file.as_raw_fd(), libc::F_OFD_SETLK, &ask) } == 0).then_some(file)
        }).collect();
        if held.is_some() {
            return held;
        }
        if start.elapsed() >= wait {
            return None;
        }
        std::thread::sleep(look);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UUID: &str = "0b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b";
    const CLEVIS: &str = r#""0":{"type":"clevis","keyslots":["1"],"jwe":{"protected":"eyJjbGV2aXMiOnsicGluIjoidHBtMiJ9fQ"}}"#;

    fn header(tokens: &[&str]) -> Header {
        Header { uuid: UUID.into(), json: format!(r#"{{"keyslots":{{"0":{{}},"1":{{}}}},"tokens":{{{}}}}}"#, tokens.join(",")) }
    }

    #[test]
    fn a_disk_on_the_older_way_waits_until_its_mark_is_there() {
        let mark = format!(r#""1":{{"type":"{}","keyslots":[],"uuid":"{UUID}"}}"#, way::KNOWN_TOKEN);
        let key = way::Key { sealed: chip_pin::Token { slot: 1, public: vec![1], private: vec![2], primary: vec![3] },
                             signer: "-----BEGIN PUBLIC KEY-----\nAA\n".into(), pin: false, keep: 0, counter: chip_pin::approve::COUNTER };
        let key = format!(r#""2":{}"#, way::key_json(&key));
        for opens in [Some(true), None] {
            assert_eq!(Disk::of(&header(&[CLEVIS]), opens), Disk::Waits, "{opens:?}");
            assert_eq!(Disk::of(&header(&[CLEVIS, &mark]), opens), Disk::Older, "{opens:?}");
        }
        let anothers = mark.replace(UUID, "1b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b");
        assert_eq!(Disk::of(&header(&[CLEVIS, &anothers]), Some(true)), Disk::Waits, "another disk's mark");
        assert_eq!(Disk::of(&header(&[CLEVIS]), Some(false)), Disk::Older, "a key that no longer opens the disk hands no start anything: nothing waits on it");
        for opens in [Some(true), Some(false), None] {
            assert_eq!(Disk::of(&header(&[CLEVIS, &key]), opens), Disk::Chip, "moved, the older key not yet taken away");
            assert_eq!(Disk::of(&header(&[&key]), opens), Disk::Chip);
            assert_eq!(Disk::of(&header(&[]), opens), Disk::Plain);
            assert_eq!(Disk::of(&header(&[&mark]), opens), Disk::Plain, "a mark alone makes no chip key");
        }
    }

    #[test]
    fn a_dead_older_key_opens_no_start_whatever_is_kept() {
        assert!(opens_next(true, Some(true)) && opens_next(true, None), "kept, and the key opens the disk as far as can be told");
        assert!(!opens_next(true, Some(false)), "the warning stands: the next start asks for the disk password");
        assert!(!opens_next(false, Some(true)) && !opens_next(false, None) && !opens_next(false, Some(false)), "nothing kept");
    }

    #[test]
    fn a_waiting_start_forgets_a_move_kept_before_and_keeps_none() {
        let dir = trindle_shared::files::private_temp("waiting-start").unwrap();
        let at = |name: &str| dir.join(name);
        std::fs::create_dir_all(at("kept/first")).unwrap();
        std::fs::write(at("kept/expected"), "7 00\n").unwrap();
        std::fs::write(at("kept/first/grub.cfg"), "menu").unwrap();
        std::fs::write(at("kept/record"), "").unwrap();
        std::fs::write(at("kept/recorded-since"), "an earlier start").unwrap();
        let (named, sign_key, expected, record, moved) = (at("kept/storage-key"), at("kept/sign.key"), at("kept/expected"), at("kept/record"), at("kept/moved"));
        let kept = Kept { named: &named, sign_key: &sign_key, expected: &expected, record: &record, moved: &moved };
        let room = Room::new(&dir).unwrap();
        // Secure Boot's state cannot be read of a disk that is not there: the forgetting comes first all the same.
        let _ = waiting_start(&room, "/nonexistent", &header(&[CLEVIS]), &kept);
        let left: Vec<_> = std::fs::read_dir(at("kept")).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert!(left.is_empty(), "{left:?}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_step_after_an_update_waits_for_the_boot_menu() {
        use std::os::fd::AsRawFd;
        let dir = trindle_shared::files::private_temp("menu-wait").unwrap();
        let lock = dir.join("grub.lock");
        let short = std::time::Duration::from_millis(200);
        let other = std::fs::File::create(&lock).unwrap();
        // SAFETY: the descriptor is open while `other` lives.
        assert_eq!(unsafe { libc::flock(other.as_raw_fd(), libc::LOCK_EX) }, 0);
        assert!(menu_held(&lock, short, short / 5).is_none(), "update-grub is running");
        assert!(menu_for(&lock, Some(short), short / 5).is_err(), "nor does it come to a step that asks for it");
        assert!(matches!(menu_for(&lock, None, short / 5), Ok(None)), "a step whose caller holds it does not ask");
        drop(other);
        assert!(matches!(menu_for(&lock, Some(short), short / 5), Ok(Some(_))), "free, it is held for the step");
        assert!(menu_held(&lock, short, short / 5).is_some(), "update-grub has finished");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_step_after_an_update_waits_for_apt_and_gives_up_at_its_limit() {
        use std::os::fd::AsRawFd;
        let dir = trindle_shared::files::private_temp("dpkg-wait").unwrap();
        let (front, lock) = (dir.join("lock-frontend"), dir.join("lock"));
        std::fs::write(&front, "").unwrap();
        std::fs::write(&lock, "").unwrap();
        let short = std::time::Duration::from_millis(50);
        assert!(held_free(&[&front, &lock], short, short).is_some(), "nothing holds them");
        let dpkg = std::fs::OpenOptions::new().write(true).open(&lock).unwrap();
        // SAFETY: an all-zero flock is valid; the type is set next.
        let mut ask: libc::flock = unsafe { std::mem::zeroed() };
        ask.l_type = libc::F_WRLCK as libc::c_short;
        // SAFETY: the descriptor is open while `dpkg` lives, and `ask` outlives the call.
        assert_eq!(unsafe { libc::fcntl(dpkg.as_raw_fd(), libc::F_OFD_SETLK, &ask) }, 0);
        assert!(held_free(&[&front, &lock], short, short / 5).is_none(), "dpkg is running");
        drop(dpkg);
        assert!(held_free(&[&front, &lock], short, short).is_some(), "dpkg has finished");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_password_warning_goes_only_where_the_next_start_was_foretold() {
        let dir = trindle_shared::files::private_temp("password-next").unwrap();
        let (note, said) = (dir.join("password-next"), dir.join("said"));
        std::fs::write(&said, "header\n").unwrap();
        assert!(said_next(&note, Err("no header".into())).is_err());
        assert!(note.exists(), "a failure leaves it");
        assert_eq!(said_next(&note, Ok(false)), Ok(()));
        assert!(note.exists(), "not foretold");
        assert_eq!(said_next(&note, Ok(true)), Ok(()));
        assert!(!note.exists(), "foretold");
        assert_eq!(said_next(&note, Ok(true)), Ok(()), "nothing to take away");
        assert_eq!(std::fs::read_to_string(&said).unwrap(), "header\n", "the tampering warning stays");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_menu_still_being_made_hands_the_step_on() {
        let dir = trindle_shared::files::private_temp("menu-timeout").unwrap();
        let (owed, next) = (dir.join("owed"), dir.join("next"));
        let mut started = false;
        menu_timed_out(true, true, &owed, &next, || { started = true; true });
        assert!(started && owed.exists() && next.exists(), "handed on, and warned at once");
        std::fs::remove_file(&next).unwrap();
        assert!(take_owed(&owed));
        menu_timed_out(false, true, &owed, &next, || unreachable!("the unit never starts itself"));
        assert!(owed.exists() && next.exists(), "the unit waited too long: the next apt run does it first");
        std::fs::remove_file(&next).unwrap();
        menu_timed_out(false, false, &owed, &next, || unreachable!());
        assert!(!next.exists(), "no chip key, no warning");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_refusal_is_forgotten_only_where_this_start_was_approved() {
        use trindle_shared::chip_pin::after::Why;
        let dir = trindle_shared::files::private_temp("refusal").unwrap();
        let refused = dir.join("refused");
        for (started, stays) in [(Started::Approved, false), (Started::Nothing, true), (Started::Tidied, true), (Started::Not(Why::Changed), true),
                                 (Started::Firmware, true), (Started::KeysAndFirmware, true), (Started::OlderLeft, true)] {
            std::fs::write(&refused, "a-disk\n").unwrap();
            forget_refusal(&started, &refused);
            assert_eq!(refused.exists(), stays, "{started:?}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_moved_disk_s_warning_goes_only_where_the_chip_opens_it() {
        let dir = trindle_shared::files::private_temp("foretell").unwrap();
        let next = dir.join("next");
        for (outcome, stays) in [(Next::Same, false), (Next::Approved, false), (Next::Asks, true), (Next::Changed, true)] {
            std::fs::write(&next, "yes\n").unwrap();
            foretell(&outcome, &next);
            assert_eq!(next.exists(), stays, "{outcome:?}");
        }
        std::fs::remove_file(&next).unwrap();
        foretell(&Next::Changed, &next);
        assert!(!next.exists(), "nothing new is said where nothing was approved or recorded");
        foretell(&Next::Asks, &next);
        assert!(next.exists(), "a new kernel, boot loader or boot menu: the next start asks, said beforehand");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "no other word is written over");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn only_the_files_recorded_are_said_to_be_the_same() {
        let dir = trindle_shared::files::private_temp("before-word").unwrap();
        let record = dir.join("record");
        let now = || Ok(boot_record::Record::from([("/boot/grub/grub.cfg".to_string(), "a".repeat(64))]));
        boot_record::save(&now().unwrap(), &record).unwrap();
        assert_eq!(before_word(&record, now()), "same");
        assert_eq!(before_word(&record, Ok(boot_record::Record::new())), "changed", "a file gone since");
        assert_eq!(before_word(&record, Err("not read".into())), "changed", "files that cannot be read");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_dead_older_key_with_nothing_recorded_still_asks_for_the_password() {
        let dir = trindle_shared::files::private_temp("dead-unrecorded").unwrap();
        let (record, note) = (dir.join("record"), dir.join("password-next"));
        let dead = Some(false);
        assert_eq!(Disk::of(&header(&[CLEVIS]), dead), Disk::Older);
        std::fs::write(&note, "yes\n").unwrap();
        let now = Ok(boot_record::Record::from([("/boot/grub/grub.cfg".to_string(), "a".repeat(64))]));
        assert_eq!(before_word(&record, now), "changed");
        assert!(!record.exists() && !boot_record::saved_since_start(&record), "no record is made");
        assert_eq!(said_next(&note, Ok(opens_next(false, dead))), Ok(()));
        assert!(note.exists(), "the next start asks for the disk password");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_step_after_takes_its_notes_so_the_unit_finds_it_done() {
        let dir = trindle_shared::files::private_temp("after-notes").unwrap();
        let (owed, before) = (dir.join("owed"), dir.join("before"));
        std::fs::write(&owed, "").unwrap();
        std::fs::write(&before, "same\n").unwrap();
        assert_eq!(take_notes(&[&owed, &before]).trim(), "same");
        assert!(!owed.exists() && !before.exists());
        assert!(!take_owed(&owed), "the unit finds the step done");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_owed_step_after_is_done_once() {
        let dir = trindle_shared::files::private_temp("after-owed").unwrap();
        let owed = dir.join("owed");
        assert!(!take_owed(&owed), "nothing owed");
        std::fs::write(&owed, "").unwrap();
        assert!(take_owed(&owed), "the first to come does it");
        assert!(!take_owed(&owed), "the other finds it done");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_start_that_failed_with_older_keys_left_says_so() {
        let key = way::Key { sealed: trindle_shared::chip_pin::Token { slot: 2, public: vec![1], private: vec![2], primary: vec![3] },
                             signer: "-----BEGIN PUBLIC KEY-----\nAA\n".into(), pin: false, keep: 0, counter: trindle_shared::chip_pin::approve::COUNTER };
        let pin = r#"{"type":"trindle-tpm2-pin","keyslots":["1"],"tpm2-public":"01","tpm2-private":"02"}"#;
        let header = |tokens: &str| format!(r#"{{"keyslots":{{}},"tokens":{{{tokens}}}}}"#);
        let both = header(&format!(r#""0":{},"1":{pin}"#, way::key_json(&key)));
        let failed: Result<(), String> = Err("no approving key".into());
        assert_eq!(said_after(&failed, &both), Some(OLDER_LEFT));
        assert_eq!(said_after(&Ok(()), &both), None, "a start that went on says it itself");
        assert_eq!(said_after(&failed, &header(&format!(r#""0":{}"#, way::key_json(&key)))), None, "nothing older left");
        assert_eq!(said_after(&failed, &header(&format!(r#""1":{pin}"#))), None, "not moved yet");
    }

    #[test]
    fn a_lost_approving_key_is_a_fault_and_never_made_again() {
        let dir = trindle_shared::files::private_temp("lost-sign-key").unwrap();
        let room = Room::new(&dir).unwrap();
        let start = Start { device: "/nonexistent/disk", uuid: "u", opened: None, pcrs: &dir, log: &[], record: None,
                            now: Default::default(), cmdline: "", read: &|_| None, secure_boot: None, firmware: Vec::new() };
        let [at, named, expected, record, moved] = ["sign.key", "storage-key", "expected", "record", "moved"].map(|n| dir.join(n));
        let kept = Kept { named: &named, sign_key: &at, expected: &expected, record: &record, moved: &moved };
        std::fs::write(&moved, b"").unwrap();
        std::fs::write(&expected, b"kept").unwrap();
        std::fs::create_dir_all(dir.join("first")).unwrap();
        assert!(started_with(&room, "/nonexistent/disk", &start, &kept).is_err());
        assert!(!at.exists(), "a lost key is not made again");
        assert!(!expected.exists() && !dir.join("first").exists(), "a header put back is cleaned all the same");
        std::fs::write(&at, b"spoilt").unwrap();
        assert!(started_with(&room, "/nonexistent/disk", &start, &kept).is_err());
        assert_eq!(std::fs::read(&at).unwrap(), b"spoilt", "a spoilt key is left for the fault to be seen");
    }

    #[test]
    fn the_disk_is_found_by_its_uuid_in_crypttab() {
        let uuid = "0b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b";
        assert_eq!(crypt_device(&format!("# a note\n\ntrindle UUID={uuid} none luks,discard\n")), Some(format!("/dev/disk/by-uuid/{uuid}")));
        assert_eq!(crypt_device("trindle /dev/sda3 none luks\n"), None, "only by UUID");
        assert_eq!(crypt_device("trindle UUID=../../x none luks\n"), None);
        assert_eq!(crypt_device(""), None);
    }
}
