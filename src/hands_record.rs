//! The record of what the person lets count as their own hands.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub const FOLDER: &str = "/var/lib/trindle/hands";
pub const MOST: u64 = 64 * 1024;
const MOST_PLUGINS: usize = 256;
const LONGEST_ID: usize = 255;

pub const CARRIED: &str = "/var/lib/trindle/hands-unconfirmed";
pub const CARRY_MARK: &str = "clicking-helper";
pub const CARRY_TEXT: &[u8] = b"clicking-helper\n";

pub const CLICKING_HELPER: &str = "clicking-helper";
pub const CONTROL: &str = "control";
pub const CAPTURE: &str = "capture";
pub const CONTROL_AND_CAPTURE: &str = "control+capture";
pub const SCREEN_READER: &str = "screen-reader";
pub const ON_SCREEN_KEYBOARD: &str = "on-screen-keyboard";
pub const DEVICE: &str = "device";
pub const BLUETOOTH: &str = "bluetooth";
pub const CHECKED: &str = "/run/trindle/bluetooth-checked";
pub const BONDED: &str = "/var/lib/trindle/bluetooth-shown/bonded";
pub const HELD: &str = "held";
pub const KEPT: &str = "kept";
pub const TAKEN: &str = "taken";
pub const DROPPED_FREELY: [&str; 4] = [SCREEN_READER, ON_SCREEN_KEYBOARD, DEVICE, BLUETOOTH];
const MOST_NAMES: usize = 256;
pub const KEYS: &str = "keys";
pub const POINTER: &str = "pointer";

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Record {
    pub clicker: bool,
    pub reader: bool,
    pub keyboard: bool,
    control: BTreeSet<String>,
    capture: BTreeSet<String>,
    devices: BTreeSet<String>,
    paired: BTreeSet<Bond>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Bond {
    pub address: String,
    pub kind: String,
    pub digest: String,
    pub keys: bool,
}

const KINDS: [&str; 3] = ["public", "random", "br-edr"];
const DIGEST: usize = 64;

impl Bond {
    pub fn read(text: &str) -> Option<Bond> {
        let mut words = text.split(' ');
        let (Some(at), Some(kind), Some(digest), Some(hands), None) = (words.next(), words.next(), words.next(), words.next(), words.next()) else { return None };
        let plain = KINDS.contains(&kind) && digest.len() == DIGEST && digest.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        let keys = match hands { KEYS => true, POINTER => false, _ => return None };
        plain.then(|| Some(Bond { address: address(at)?, kind: kind.into(), digest: digest.into(), keys })).flatten()
    }

    pub fn text(&self) -> String {
        format!("{} {} {} {}", self.address, self.kind, self.digest, if self.keys { KEYS } else { POINTER })
    }
}

pub fn made_id(text: &str) -> Option<String> {
    let (maker, model) = text.split_once(':')?;
    let hex = |s: &str| s.len() == 4 && s.bytes().all(|b| b.is_ascii_hexdigit());
    (hex(maker) && hex(model)).then(|| text.to_ascii_uppercase())
}

pub fn plain_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= LONGEST_ID && !id.starts_with('.')
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

pub fn address(text: &str) -> Option<String> {
    let parts: Vec<&str> = text.split(':').collect();
    let plain = parts.len() == 6 && parts.iter().all(|p| p.len() == 2 && p.bytes().all(|b| b.is_ascii_hexdigit()));
    plain.then(|| text.to_ascii_uppercase())
}

impl Record {
    pub const fn new() -> Record {
        Record { clicker: false, reader: false, keyboard: false, control: BTreeSet::new(), capture: BTreeSet::new(), devices: BTreeSet::new(), paired: BTreeSet::new() }
    }

    pub fn read(text: &str) -> Record {
        let mut record = Record::new();
        for line in text.lines() {
            if let Some(bond) = line.strip_prefix(BLUETOOTH).and_then(|rest| rest.strip_prefix(' ')).and_then(Bond::read) {
                record.keep_bond(bond);
                continue;
            }
            let mut words = line.split_whitespace();
            let _ = match (words.next(), words.next(), words.next()) {
                (Some(what), None, None) => record.set(what, None, true),
                (Some(what), Some(id), None) => record.set(what, Some(id), true),
                _ => false,
            };
        }
        record
    }

    pub fn text(&self) -> String {
        let mut text = String::new();
        for (what, on) in [(CLICKING_HELPER, self.clicker), (SCREEN_READER, self.reader), (ON_SCREEN_KEYBOARD, self.keyboard)] {
            if on {
                text.push_str(what);
                text.push('\n');
            }
        }
        for (what, ids) in [(CONTROL, &self.control), (CAPTURE, &self.capture), (DEVICE, &self.devices)] {
            for id in ids {
                text.push_str(&format!("{what} {id}\n"));
            }
        }
        for bond in &self.paired {
            text.push_str(&format!("{BLUETOOTH} {}\n", bond.text()));
        }
        text
    }

    pub fn set(&mut self, what: &str, id: Option<&str>, on: bool) -> bool {
        if what == CONTROL_AND_CAPTURE {
            return self.set(CONTROL, id, on) && self.set(CAPTURE, id, on);
        }
        let (ids, id, most) = match (what, id) {
            (CLICKING_HELPER | SCREEN_READER | ON_SCREEN_KEYBOARD, None) => {
                *match what {
                    CLICKING_HELPER => &mut self.clicker,
                    SCREEN_READER => &mut self.reader,
                    _ => &mut self.keyboard,
                } = on;
                return true;
            }
            (CONTROL, Some(id)) if plain_id(id) => (&mut self.control, id.to_string(), MOST_PLUGINS),
            (CAPTURE, Some(id)) if plain_id(id) => (&mut self.capture, id.to_string(), MOST_PLUGINS),
            (DEVICE, Some(id)) => match made_id(id) {
                Some(id) => (&mut self.devices, id, MOST_NAMES),
                None => return false,
            },
            (BLUETOOTH, Some(at)) if !on => match address(at) {
                Some(at) => {
                    self.paired.retain(|b| b.address != at);
                    return true;
                }
                None => return false,
            },
            _ => return false,
        };
        if !on {
            ids.remove(&id);
            return true;
        }
        if ids.len() >= most && !ids.contains(&id) {
            return false;
        }
        ids.insert(id);
        true
    }

    pub fn take_back(&mut self, what: &str, id: &str, before: &Record) {
        let had = before.steers(id);
        for (one, had) in [(CONTROL, had.0), (CAPTURE, had.1)] {
            if !had && (what == one || what == CONTROL_AND_CAPTURE) {
                self.set(one, Some(id), false);
            }
        }
    }

    pub fn steers(&self, id: &str) -> (bool, bool) {
        (self.control.contains(id), self.capture.contains(id))
    }

    pub fn devices(&self) -> Vec<String> {
        self.devices.iter().cloned().collect()
    }

    pub fn keep_bond(&mut self, bond: Bond) -> bool {
        self.paired.retain(|b| b.address != bond.address);
        if self.paired.len() >= MOST_NAMES {
            return false;
        }
        self.paired.insert(bond);
        true
    }

    pub fn bond(&self, at: &str) -> Option<&Bond> {
        let at = address(at)?;
        self.paired.iter().find(|b| b.address == at)
    }

    pub fn paired(&self, at: &str) -> bool {
        self.bond(at).is_some()
    }

    pub fn bonds(&self) -> impl Iterator<Item = &Bond> {
        self.paired.iter()
    }
}

pub fn path_in(folder: &Path, uid: u32) -> PathBuf {
    folder.join(uid.to_string())
}

pub fn read_kept(path: &Path, owner: u32) -> Record {
    read_checked(path, owner).unwrap_or_default()
}

pub fn read_checked(path: &Path, owner: u32) -> Result<Record, String> {
    use std::os::unix::fs::MetadataExt;
    read_when(path, owner, |meta| meta.mode() & 0o777 == RECORD_MODE)
}

pub fn read_to_change(path: &Path, owner: u32) -> Result<Record, String> {
    use std::os::unix::fs::MetadataExt;
    read_when(path, owner, |meta| meta.mode() & 0o022 == 0)
}

pub fn settled(path: &Path, uid: u32) -> bool {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::MetadataExt;
    let want = reader_only(uid);
    let Ok(name) = std::ffi::CString::new(path.as_os_str().as_bytes()) else { return false };
    let mut got = vec![0u8; want.len() + 1];
    // SAFETY: a NUL-terminated name and a buffer of the length given, both live for the call.
    let n = unsafe { libc::lgetxattr(name.as_ptr(), ACCESS_LIST.as_ptr(), got.as_mut_ptr().cast(), got.len()) };
    std::fs::symlink_metadata(path).is_ok_and(|m| m.mode() & 0o777 == RECORD_MODE) && usize::try_from(n).ok() == Some(want.len()) && got[..want.len()] == want[..]
}

pub const RECORD_MODE: u32 = 0o640;

pub const ACCESS_LIST: &std::ffi::CStr = c"system.posix_acl_access";

pub fn reader_only(uid: u32) -> Vec<u8> {
    const ANY: u32 = u32::MAX;
    let entries: [(u16, u16, u32); 5] = [(0x01, 6, ANY), (0x02, 4, uid), (0x04, 0, ANY), (0x10, 4, ANY), (0x20, 0, ANY)];
    let mut out = 2u32.to_le_bytes().to_vec();
    for (tag, perm, id) in entries {
        out.extend(tag.to_le_bytes());
        out.extend(perm.to_le_bytes());
        out.extend(id.to_le_bytes());
    }
    out
}

pub fn checked(stamp: &Path, owner: u32) -> bool {
    use std::os::unix::fs::MetadataExt;
    stamp.symlink_metadata().is_ok_and(|m| m.is_file() && m.uid() == owner && m.mode() & 0o022 == 0)
}

pub fn bonded_in(path: &Path, owner: u32) -> Vec<String> {
    use std::io::Read;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let Ok(file) = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC).open(path) else { return Vec::new() };
    if !file.metadata().is_ok_and(|m| m.is_file() && m.uid() == owner && m.mode() & 0o022 == 0) {
        return Vec::new();
    }
    let mut text = String::new();
    if file.take(MOST).read_to_string(&mut text).is_err() {
        return Vec::new();
    }
    text.lines().filter_map(address).collect()
}

fn read_when(path: &Path, owner: u32, fits: impl Fn(&std::fs::Metadata) -> bool) -> Result<Record, String> {
    use std::io::Read;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let opened = std::fs::OpenOptions::new().read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC).open(path);
    let opened = match opened {
        Ok(opened) => opened,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Record::new()),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let meta = opened.metadata().map_err(|e| format!("{}: {e}", path.display()))?;
    if !meta.is_file() || meta.uid() != owner || !fits(&meta) || meta.len() > MOST {
        return Err(format!("{}: not a record kept by root", path.display()));
    }
    let mut text = String::new();
    opened.take(MOST).read_to_string(&mut text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Record::read(&text))
}

pub fn carry_mark(folder: &Path, person: u32) -> PathBuf {
    path_in(folder, person).join(CARRY_MARK)
}

pub fn carry_pending(folder: &Path, person: u32, root: u32) -> bool {
    use std::io::Read;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let Ok(dir) = std::fs::OpenOptions::new().read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC).open(path_in(folder, person)) else { return false };
    if !dir.metadata().is_ok_and(|m| m.uid() == person) {
        return false;
    }
    let Ok(name) = std::ffi::CString::new(CARRY_MARK) else { return false };
    // SAFETY: a NUL-terminated name that outlives the call, in a folder held open.
    let fd = unsafe { libc::openat(dir.as_raw_fd(), name.as_ptr(), libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC) };
    if fd < 0 {
        return false;
    }
    // SAFETY: a descriptor just opened, which nothing else owns.
    let file = unsafe { <std::fs::File as std::os::fd::FromRawFd>::from_raw_fd(fd) };
    let Ok(meta) = file.metadata() else { return false };
    if !meta.is_file() || meta.uid() != root || meta.nlink() != 1 || meta.mode() & 0o022 != 0 || meta.len() != CARRY_TEXT.len() as u64 {
        return false;
    }
    let mut text = Vec::new();
    file.take(CARRY_TEXT.len() as u64 + 1).read_to_end(&mut text).is_ok() && text == CARRY_TEXT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_carry_is_pending_only_by_roots_own_mark_in_the_persons_folder() {
        use std::os::unix::fs::PermissionsExt;
        let dir = crate::files::private_temp("hands-carry-mark").unwrap();
        // SAFETY: asks the kernel for this process's own user id. It reads
        // nothing and cannot fail.
        let me = unsafe { libc::geteuid() };
        let (root, person) = (me, me);
        assert!(!carry_pending(&dir, person, root), "pending with no mark");
        let mark = carry_mark(&dir, person);
        std::fs::create_dir_all(mark.parent().unwrap()).unwrap();
        std::fs::write(&mark, CARRY_TEXT).unwrap();
        std::fs::set_permissions(&mark, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(carry_pending(&dir, person, root), "root's own mark did not count");
        assert!(!carry_pending(&dir, person, root + 1), "a file of someone else's counted as root's");
        assert!(!carry_pending(&dir, person + 1, root), "another's folder counted");
        std::fs::set_permissions(&mark, std::fs::Permissions::from_mode(0o666)).unwrap();
        assert!(!carry_pending(&dir, person, root), "a mark anyone may write counted");
        std::fs::set_permissions(&mark, std::fs::Permissions::from_mode(0o644)).unwrap();
        let twin = dir.join("twin");
        std::fs::hard_link(&mark, &twin).unwrap();
        assert!(!carry_pending(&dir, person, root), "a file with a second name counted");
        std::fs::remove_file(&twin).unwrap();
        std::fs::write(&mark, b"clicking-helper\nmore\n").unwrap();
        assert!(!carry_pending(&dir, person, root), "other words counted");
        std::fs::remove_file(&mark).unwrap();
        std::os::unix::fs::symlink(&twin, &mark).unwrap();
        std::fs::write(&twin, CARRY_TEXT).unwrap();
        assert!(!carry_pending(&dir, person, root), "a link counted");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_record_reads_back_what_was_kept_and_nothing_else() {
        let mut record = Record::new();
        assert!(record.set(CLICKING_HELPER, None, true));
        assert!(record.set(CONTROL, Some("org.example.Steer"), true));
        assert!(record.set(CAPTURE, Some("org.example.Steer"), true));
        assert!(!record.set(CONTROL, Some("../x"), true), "an id that is no plain id was kept");
        assert!(!record.set(CONTROL, None, true));
        assert!(!record.set("summon", Some("org.example.Steer"), true));
        assert!(!record.set(CLICKING_HELPER, Some("org.example.Steer"), true));
        let again = Record::read(&record.text());
        assert_eq!(again, record);
        assert_eq!(again.steers("org.example.Steer"), (true, true));
        let mut both = Record::default();
        assert!(both.set(CONTROL_AND_CAPTURE, Some("org.example.Steer"), true));
        assert_eq!(both.steers("org.example.Steer"), (true, true), "one step did not keep both");
        assert!(!both.set(CONTROL_AND_CAPTURE, None, true) && !both.set(CONTROL_AND_CAPTURE, Some("../x"), true));
        assert_eq!(again.steers("org.example.Other"), (false, false));
        assert_eq!(Record::read("control\ncapture a b\nclicking-helper x\nsummon org.x\n"), Record::new());
        assert!(record.set(CAPTURE, Some("org.example.Steer"), false));
        assert_eq!(Record::read(&record.text()).steers("org.example.Steer"), (true, false));
    }

    const DIGEST_A: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test]
    fn a_record_keeps_the_helpers_made_devices_and_bonds_and_never_a_name() {
        let mut record = Record::new();
        assert!(record.set(SCREEN_READER, None, true) && record.set(ON_SCREEN_KEYBOARD, None, true));
        assert!(record.set(DEVICE, Some("0fac:0ade"), true));
        assert!(record.keep_bond(Bond::read(&format!("aa:bb:cc:dd:ee:ff public {DIGEST_A} keys")).unwrap()));
        for (what, id) in [(DEVICE, "keyd virtual keyboard"), (DEVICE, "0fac:0ade x"), (DEVICE, "fac:ade"), (DEVICE, ""), (BLUETOOTH, "AA:BB:CC:DD:EE:01"), (SCREEN_READER, "x")] {
            assert!(!record.set(what, Some(id), true), "{what} {id:?} was kept");
        }
        for wrong in ["AA:BB:CC:DD:EE:FF", "AA:BB:CC:DD:EE:FF public", &format!("AA:BB:CC:DD:EE:FF other {DIGEST_A} keys"), &format!("AA:BB:CC:DD:EE:FF public {} keys", &DIGEST_A[1..]),
                      &format!("AA:BB:CC:DD:EE:FF public {DIGEST_A} all"), &format!("AA:BB:CC:DD:EE:FF public {DIGEST_A} keys more")] {
            assert!(Bond::read(wrong).is_none(), "{wrong:?} read as a bond");
        }
        let again = Record::read(&record.text());
        assert_eq!(again, record);
        assert!(again.reader && again.keyboard && !again.clicker);
        assert_eq!(again.devices(), ["0FAC:0ADE"]);
        assert!(again.bond("aa:bb:cc:dd:ee:ff").is_some_and(|b| b.keys && b.kind == "public") && !again.paired("AA:BB:CC:DD:EE:00"));
        assert_eq!(Record::read("device keyd virtual keyboard\nbluetooth AA:BB:CC:DD:EE:FF\n"), Record::new(), "a name or a bare address was believed");
        assert!(record.set(BLUETOOTH, Some("AA:BB:CC:DD:EE:FF"), false) && record.set(SCREEN_READER, None, false));
        let again = Record::read(&record.text());
        assert!(!again.paired("AA:BB:CC:DD:EE:FF") && !again.reader && again.keyboard);
    }

    #[test]
    fn there_is_room_for_only_so_many_plugins() {
        let mut record = Record::new();
        for n in 0..MOST_PLUGINS {
            assert!(record.set(CONTROL, Some(&format!("org.example.p{n}")), true));
        }
        assert!(!record.set(CONTROL, Some("org.example.one-more"), true));
        assert!(record.set(CONTROL, Some("org.example.p0"), true), "one kept already was refused");
    }

    #[test]
    fn only_a_plain_file_of_its_owner_that_nobody_else_may_write_is_read() {
        use std::os::unix::fs::PermissionsExt;
        let dir = crate::files::private_temp("hands-record").unwrap();
        // SAFETY: asks the kernel for this process's own user id. It reads
        // nothing and cannot fail.
        let me = unsafe { libc::geteuid() };
        let file = path_in(&dir, me);
        std::fs::write(&file, "clicking-helper\n").unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(!read_kept(&file, me).clicker, "a record every account may read was taken as the person's");
        assert!(read_to_change(&file, me).unwrap().clicker, "root could not read an older record to put it right");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o640)).unwrap();
        assert!(read_kept(&file, me).clicker, "root's record, readable by the person alone, was not read");
        assert!(!settled(&file, me), "a record its group may read was taken as settled");
        let name = std::ffi::CString::new(file.as_os_str().as_encoded_bytes()).unwrap();
        let list = reader_only(me + 1);
        // SAFETY: a NUL-terminated name and a list of the length given, both live for the call.
        assert_eq!(unsafe { libc::setxattr(name.as_ptr(), ACCESS_LIST.as_ptr(), list.as_ptr().cast(), list.len(), 0) }, 0);
        assert!(settled(&file, me + 1) && !settled(&file, me), "a record readable by someone else was taken as settled");
        assert!(read_kept(&file, me).clicker, "a record whose access list holds a reader was not read by its owner");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o660)).unwrap();
        assert!(!read_kept(&file, me).clicker, "a file the group may write was read");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o640)).unwrap();
        assert!(!read_kept(&file, me + 1).clicker, "a file of someone else's was read");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o666)).unwrap();
        assert!(!read_kept(&file, me).clicker, "a file anyone may write was read");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o640)).unwrap();
        let link = dir.join("link");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        assert!(!read_kept(&link, me).clicker, "a link was followed");
        std::fs::write(&file, "x".repeat(MOST as usize + 1)).unwrap();
        assert!(!read_kept(&file, me).clicker);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_bonds_root_shows_are_read_only_from_its_own_file() {
        use std::os::unix::fs::PermissionsExt;
        let dir = crate::files::private_temp("bonded").unwrap();
        // SAFETY: asks the kernel for this process's own user id. It reads nothing and cannot fail.
        let me = unsafe { libc::geteuid() };
        let file = dir.join("bonded");
        std::fs::write(&file, "aa:bb:cc:dd:ee:ff\nnot an address\n11:22:33:44:55:66 extra\n").unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(bonded_in(&file, me), ["AA:BB:CC:DD:EE:FF"]);
        assert!(bonded_in(&file, me + 1).is_empty(), "a list of someone else's was read");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o664)).unwrap();
        assert!(bonded_in(&file, me).is_empty(), "a list its group may write was read");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        let link = dir.join("link");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        assert!(bonded_in(&link, me).is_empty(), "a link was followed");
        let stamp = dir.join("checked");
        assert!(!checked(&stamp, me), "a check that never ended counted");
        std::fs::write(&stamp, "").unwrap();
        std::fs::set_permissions(&stamp, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(checked(&stamp, me) && !checked(&stamp, me + 1), "a stamp of someone else's counted");
        std::fs::set_permissions(&stamp, std::fs::Permissions::from_mode(0o666)).unwrap();
        assert!(!checked(&stamp, me), "a stamp anyone may write counted");
        std::fs::remove_file(&stamp).unwrap();
        std::os::unix::fs::symlink(&file, &stamp).unwrap();
        assert!(!checked(&stamp, me), "a link counted as the stamp");
        let _ = std::fs::remove_dir_all(dir);
    }
}
