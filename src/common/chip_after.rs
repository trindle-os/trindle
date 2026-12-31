//! The chip's way in the running system.

use std::path::Path;

use super::approve::{Approval, Signer, Value};
use super::code::{self, Clock};
use super::rule::{self, Seven};
use super::way::{self, approvals, now_after_cap};
use super::Room;
use crate::boot_measure;
use crate::boot_record::{self, Record};

pub const SAID: &str = "/run/trindle-chip-said";
pub const CHANGED: &str = "changed";
pub const FIRMWARE: &str = "firmware";
pub const PASSWORD_NEXT: &str = "/run/trindle-chip-password-next";
pub const AFTER_OWED: &str = "/run/trindle-chip-after-owed";
pub const UNUSUAL: &str = "unusual";
pub const SECURE_BOOT: &str = "secure-boot";
pub const SECURE_BOOT_FIRMWARE: &str = "secure-boot-firmware";
pub const SECURE_BOOT_OFF: &str = "secure-boot-off";
pub const STATE: &str = "/run/trindle-chip-state";
pub const MOVED: &str = "moved";
pub const CODE: &str = "code";
pub const DEAD: &str = "dead";
pub const BEFORE: &str = "/run/trindle-chip-update";
pub const HEADER: &str = "header";
pub const OLDER_LEFT: &str = "older-left";
pub const NAMED: &str = "/swap/trindle-boot/storage-key";
pub const EXPECTED: &str = "/swap/trindle-boot/expected";
pub const MOVED_NOTE: &str = "/swap/trindle-boot/moved";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Old,
    OldPin,
    New,
    NewPin,
    Lost,
    LostPin,
}

impl Kind {
    const WORDS: [(Kind, &'static str); 6] = [(Kind::Old, "old"), (Kind::OldPin, "old-pin"), (Kind::New, "new"), (Kind::NewPin, "new-pin"),
                                              (Kind::Lost, "lost"), (Kind::LostPin, "lost-pin")];

    fn word(self) -> &'static str {
        Kind::WORDS.iter().find(|(k, _)| *k == self).map_or("", |(_, w)| w)
    }

    pub fn of(json: &str) -> Option<Kind> {
        let keys = way::keys(json);
        if !keys.is_empty() {
            return Some(if keys.iter().any(|(_, k)| k.pin) { Kind::NewPin } else { Kind::New });
        }
        if super::token(json).is_some() {
            return Some(Kind::OldPin);
        }
        if crate::luks_chip::has_chip_key(json) {
            return Some(Kind::Old);
        }
        way::lost(json).map(|pin| if pin { Kind::LostPin } else { Kind::Lost })
    }

    pub fn pin(self) -> bool {
        matches!(self, Kind::OldPin | Kind::NewPin | Kind::LostPin)
    }

    pub fn lost(self) -> bool {
        matches!(self, Kind::Lost | Kind::LostPin)
    }

    pub fn old(self) -> bool {
        matches!(self, Kind::Old | Kind::OldPin)
    }
}

#[derive(Debug, PartialEq)]
pub struct State {
    pub uuid: String,
    pub kind: Kind,
    pub code: bool,
    pub moved: bool,
    pub dead: bool,
}

impl State {
    pub fn text(&self) -> String {
        let more: String = [(self.code, CODE), (self.moved, MOVED), (self.dead, DEAD)].into_iter().filter(|(on, _)| *on).flat_map(|(_, w)| [w, "\n"]).collect();
        format!("{}\n{}\n{more}", self.uuid, self.kind.word())
    }

    pub fn waits(&self) -> bool {
        self.kind.old() && !self.moved && !self.dead
    }

    pub fn read(path: &Path, owner: u32) -> Option<State> {
        let text = crate::luks_chip::root_note(path, owner)?;
        let mut lines = text.lines().map(str::trim);
        let uuid = lines.next().filter(|u| crate::luks_chip::valid_uuid(u))?.to_string();
        let word = lines.next()?;
        let kind = Kind::WORDS.iter().find(|(_, w)| *w == word)?.0;
        let rest: Vec<&str> = lines.collect();
        Some(State { uuid, kind, code: rest.contains(&CODE), moved: rest.contains(&MOVED), dead: rest.contains(&DEAD) })
    }

    pub fn of(header: &crate::luks_chip::Header, moved: &Path, seven: Option<&Value>) -> Option<State> {
        let kind = kind_now(&header.json, moved)?;
        let dead = kind.old() && seven.and_then(|v| super::older::opens_now(&header.json, v)) == Some(false);
        Some(State { uuid: header.uuid.clone(), kind, code: code::code(&header.json).is_some(), moved: false, dead })
    }
}

const NOTED_PIN: &str = "pin";

pub fn kind_now(json: &str, moved: &Path) -> Option<Kind> {
    Kind::of(json).or_else(|| {
        let note = std::fs::symlink_metadata(moved).ok().filter(|m| m.is_file() && m.len() < 64).and_then(|_| std::fs::read_to_string(moved).ok())?;
        Some(if note.trim() == NOTED_PIN { Kind::LostPin } else { Kind::Lost })
    })
}

pub fn note_state(path: &Path, header: &crate::luks_chip::Header, moved: &Path, seven: Option<&Value>) {
    match State::of(header, moved, seven) {
        Some(state) => crate::luks_chip::leave(path, &state.text()),
        None => {
            let _ = std::fs::remove_file(path);
        }
    }
}

pub fn password_next(note: &Path, owner: u32) -> bool {
    crate::luks_chip::root_note(note, owner).is_some()
}

#[derive(Clone, Copy)]
pub struct Kept<'a> {
    pub named: &'a Path,
    pub sign_key: &'a Path,
    pub expected: &'a Path,
    pub record: &'a Path,
    pub moved: &'a Path,
}

pub fn kept_here() -> Kept<'static> {
    Kept { named: Path::new(NAMED), sign_key: Path::new(way::SIGN_KEY), expected: Path::new(EXPECTED), record: Path::new(boot_record::RECORD), moved: Path::new(MOVED_NOTE) }
}

pub fn before_move(room: &Room, s: &Start, kept: &Kept) -> Result<Older, String> {
    let header = crate::luks_chip::read_header(std::fs::File::open(s.device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    if after_move(room, s.device, &header.uuid, kept)? {
        return Ok(Older::Same);
    }
    if crate::luks_chip::has_chip_key(&header.json) || super::token(&header.json).is_some() {
        way::signer_at(kept.sign_key)?;
    }
    let older = guard_older(room, s.device, kept.named)?;
    let normal = older != Older::Refused && keepable(s);
    match values_older(s.pcrs, s.log).filter(|_| normal) {
        Some(values) => {
            if s.record.is_none() {
                boot_record::save(&s.now, kept.record)?;
            }
            expect(&values, kept.expected)?;
        }
        None if boot_record::saved_since_start(kept.record) && unchanged(s) => {}
        None => forget_next(kept.expected)?,
    }
    Ok(older)
}

pub fn after_update_older(before_same: bool, was: &Record, now: &Record, s: &Start, kept: &Kept) -> Result<bool, String> {
    if !before_same || noted(kept.moved) {
        return forget_next(kept.expected).map(|()| false);
    }
    let changed = boot_record::changed(was, now);
    if changed.is_empty() && boot_record::saved_since_start(kept.record) {
        return Ok(kept.expected.exists());
    }
    if !changed.is_empty() {
        boot_record::save_after_start(now, kept.record)?;
    }
    let next = fits_older(s, was).and_then(|_| match changed.is_empty() {
        true => values_older(s.pcrs, s.log),
        false => foretold_nine(was, now, s, &changed).zip(values_older(s.pcrs, s.log)).map(|(nine, mut values)| {
            values.iter_mut().filter(|(p, _)| *p == 9).for_each(|(_, v)| *v = nine);
            values
        }),
    });
    match next {
        Some(values) => expect(&values, kept.expected).map(|()| true),
        None => forget_next(kept.expected).map(|()| false),
    }
}

pub fn after_move(room: &Room, device: &str, uuid: &str, kept: &Kept) -> Result<bool, String> {
    let noted = noted(kept.moved);
    if !noted && super::mark(room, uuid) != Some(true) {
        return Ok(false);
    }
    forget_next(kept.expected)?;
    forget_expected(kept.named)?;
    if !noted {
        let header = crate::luks_chip::read_header(std::fs::File::open(device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
        let pin = Kind::of(&header.json).is_some_and(Kind::pin);
        boot_record::keep(if pin { NOTED_PIN.as_bytes() } else { b"" }, kept.moved)?;
    }
    way::mark_moved(room, uuid)?;
    way::clear_older(room, device)?;
    Ok(true)
}

fn noted(at: &Path) -> bool {
    std::fs::symlink_metadata(at).is_ok()
}

pub fn forget_next(expected: &Path) -> Result<(), String> {
    forget_expected(expected)?;
    match std::fs::remove_dir_all(first_beside(expected)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

pub fn first_beside(expected: &Path) -> std::path::PathBuf {
    expected.with_file_name("first")
}

pub fn forget_expected(at: &Path) -> Result<(), String> {
    match std::fs::remove_file(at) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

pub fn expect(values: &[(u32, Value)], at: &Path) -> Result<(), String> {
    let text = values.iter().fold(String::new(), |mut text, (p, v)| {
        use std::fmt::Write;
        let _ = writeln!(text, "{p} {}", super::approve::hex(v));
        text
    });
    boot_record::keep(text.as_bytes(), at)
}

pub fn expected(text: &str) -> Option<Vec<(u32, Value)>> {
    let mut values: Vec<(u32, Value)> = text.lines().map(|l| {
        let (p, v) = l.split_once(' ')?;
        Some((p.parse().ok()?, super::from_hex(v)?.try_into().ok()?))
    }).collect::<Option<_>>()?;
    values.sort_by_key(|(p, _)| *p);
    values.iter().map(|(p, _)| *p).eq(super::approve::PCRS).then_some(values)
}

#[derive(Debug, PartialEq)]
pub enum Older {
    Recorded,
    Same,
    Refused,
}

pub fn guard_older(room: &Room, device: &str, named: &Path) -> Result<Older, String> {
    let header = crate::luks_chip::read_header(std::fs::File::open(device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    let pins = pin_tokens(&header.json);
    if pins.is_empty() {
        return Ok(Older::Same);
    }
    if let Some(kept) = recorded(named) {
        let changed: Vec<u32> = pins.iter().filter(|(_, t)| other_name(t, &kept)).map(|(id, _)| *id).collect();
        if changed.is_empty() {
            return Ok(Older::Same);
        }
        return end_older(room, device, &header.uuid, &changed);
    }
    let live = room.primary()?;
    let foreign: Vec<u32> = pins.iter().filter(|(_, t)| name_of(t).is_some_and(|n| n != live)).map(|(id, _)| *id).collect();
    if !foreign.is_empty() {
        return end_older(room, device, &header.uuid, &foreign);
    }
    for (id, t) in pins.iter().filter(|(_, t)| name_of(t).is_none()) {
        let mut with = t.clone();
        with["tpm2-primary"] = super::approve::hex(&live).into();
        if !pins.iter().any(|(_, o)| *o == with) {
            way::import(room, device, &with.to_string())?;
        }
        way::remove_token(room, device, *id)?;
    }
    boot_record::keep(format!("{}\n", super::approve::hex(&live)).as_bytes(), named)?;
    Ok(Older::Recorded)
}

fn end_older(room: &Room, device: &str, uuid: &str, changed: &[u32]) -> Result<Older, String> {
    if way::mark_moved(room, uuid).is_err() {
        for id in changed {
            way::remove_token(room, device, *id)?;
        }
    }
    Ok(Older::Refused)
}

pub fn renamed(json: &str, kept: &[u8]) -> bool {
    pin_tokens(json).iter().any(|(_, t)| other_name(t, kept))
}

fn other_name(token: &serde_json::Value, kept: &[u8]) -> bool {
    name_of(token).as_deref() != Some(kept)
}

fn pin_tokens(json: &str) -> Vec<(u32, serde_json::Value)> {
    let Ok(header) = serde_json::from_str::<serde_json::Value>(json) else { return Vec::new() };
    let Some(tokens) = header.get("tokens").and_then(|t| t.as_object()) else { return Vec::new() };
    tokens.iter().filter(|(_, t)| t.get("type").and_then(|v| v.as_str()) == Some(super::TOKEN))
        .filter_map(|(id, t)| Some((id.parse().ok()?, t.clone()))).collect()
}

fn name_of(token: &serde_json::Value) -> Option<Vec<u8>> {
    token.get("tpm2-primary")?.as_str().and_then(super::from_hex)
}

fn recorded(named: &Path) -> Option<Vec<u8>> {
    let meta = std::fs::symlink_metadata(named).ok()?;
    if !meta.is_file() || meta.len() > 256 {
        return None;
    }
    super::from_hex(std::fs::read_to_string(named).ok()?.trim()).filter(|n| !n.is_empty())
}

pub fn values_now() -> Result<Vec<(u32, Value)>, String> {
    let log = read_small(boot_measure::LOG, boot_measure::MOST_LOG as u64);
    now_after_cap(Path::new(boot_measure::PCR_DIR), &log).ok_or_else(|| "no start to approve".to_string())
}

pub fn record_now() -> Result<Record, String> {
    let roots: Vec<&Path> = boot_record::ROOTS.iter().map(Path::new).collect();
    boot_record::take(&roots)
}

pub fn fits(s: &Start, record: &Record) -> Option<Seven> {
    fits_with(s, record, &now_after_cap(s.pcrs, s.log)?)
}

fn fits_with(s: &Start, record: &Record, values: &[(u32, Value)]) -> Option<Seven> {
    rule::fits(&rule::Facts { log: s.log, values, record, read: s.read, cmdline: s.cmdline })
}

fn fits_older(s: &Start, record: &Record) -> Option<Seven> {
    fits_with(s, record, &values_older(s.pcrs, s.log)?)
}

fn values_older(pcrs: &Path, log: &[u8]) -> Option<Vec<(u32, Value)>> {
    now_after_cap(pcrs, log).or_else(|| {
        let values = way::now_at_start(pcrs)?;
        let nine = boot_measure::replay(&boot_measure::parse(log)?, 9)?;
        values.iter().any(|(p, v)| *p == 9 && *v == nine).then_some(values)
    })
}

pub fn first_start(s: &Start) -> Result<Seven, String> {
    fits(s, &s.now).ok_or_else(|| "this start is not the one its start-up files make".to_string())
}

pub fn unapprovable(s: &Start) -> Option<Why> {
    let header = std::fs::File::open(s.device).ok().and_then(crate::luks_chip::read_header);
    why_not(s, &header.map(|h| approvals(&h.json)).unwrap_or_default())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    Changed,
    Unusual,
    SecureBoot,
    SecureBootOff,
}

impl Why {
    pub fn word(self) -> &'static str {
        match self {
            Why::Changed => CHANGED,
            Why::Unusual => UNUSUAL,
            Why::SecureBoot => SECURE_BOOT,
            Why::SecureBootOff => SECURE_BOOT_OFF,
        }
    }
}

fn why_not(s: &Start, all: &[(u32, u64, Approval)]) -> Option<Why> {
    let Some(record) = s.record.as_ref().filter(|r| boot_record::changed(r, &s.now).is_empty()) else { return Some(Why::Changed) };
    let Some(now) = fits(s, record) else { return Some(Why::Unusual) };
    if known_seven(s, &now, all) {
        return None;
    }
    let kept_off = s.secure_boot.as_ref().is_some_and(|kept| !kept.state.on);
    Some(if !now.state.on && !kept_off { Why::SecureBootOff } else { Why::SecureBoot })
}

fn known_seven(s: &Start, now: &Seven, all: &[(u32, u64, Approval)]) -> bool {
    s.secure_boot.as_ref().is_some_and(|kept| now.as_recorded(kept)) || all.iter().any(|(_, _, a)| a.values.iter().any(|(p, v)| *p == 7 && *v == now.value))
}

#[derive(Debug, PartialEq)]
pub enum Dead {
    Approvable,
    Moved,
    Not(Why),
}

pub fn dead_older(room: &Room, s: &Start, kept: &Kept) -> Dead {
    let header = std::fs::File::open(s.device).ok().and_then(crate::luks_chip::read_header);
    let new_key = header.is_none_or(|h| !way::keys(&h.json).is_empty());
    if new_key || noted(kept.moved) || crate::chip_pin::moved(room, s.uuid) {
        return Dead::Moved;
    }
    if s.secure_boot.is_some() {
        return unapprovable(s).map_or(Dead::Approvable, Dead::Not);
    }
    let Some(record) = s.record.as_ref().filter(|r| boot_record::changed(r, &s.now).is_empty()) else { return Dead::Not(Why::Changed) };
    match fits_older(s, record) {
        None => Dead::Not(Why::Unusual),
        Some(seven) if !seven.state.on => Dead::Not(Why::SecureBootOff),
        Some(_) => Dead::Approvable,
    }
}

fn unchanged(s: &Start) -> bool {
    s.record.as_ref().is_some_and(|r| boot_record::changed(r, &s.now).is_empty())
}

fn keepable(s: &Start) -> bool {
    match &s.record {
        Some(r) => boot_record::changed(r, &s.now).is_empty() && fits_older(s, r).is_some(),
        None => fits_older(s, &s.now).is_some(),
    }
}

pub fn keep_older_state(s: &Start, seven: &Path, prove: impl FnOnce() -> Proof) -> Result<(), String> {
    let Some(now) = seven_of(s.pcrs, s.log) else { return Ok(()) };
    if s.secure_boot.as_ref() == Some(&now) {
        return Ok(());
    }
    let keep = match prove() {
        Proof::Key => true,
        Proof::Pin => s.secure_boot.is_none() && now.state.on,
        Proof::None => false,
    };
    if keep { boot_record::keep(now.text().as_bytes(), seven) } else { Ok(()) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Proof {
    Key,
    Pin,
    None,
}

pub fn seven_of(pcrs: &Path, log: &[u8]) -> Option<Seven> {
    let value = boot_measure::read_pcr(pcrs, 7)?;
    let events = boot_measure::parse(log)?;
    (boot_measure::replay(&events, 7)? == value).then_some(())?;
    Some(Seven { value, state: boot_measure::secure_boot(&events)? })
}

pub fn keep_approved(s: &Start, seven: &Path, firmware: &Path) -> Result<(), String> {
    match seven_of(s.pcrs, s.log) {
        Some(now) if s.secure_boot.as_ref() != Some(&now) => boot_record::keep(now.text().as_bytes(), seven)?,
        _ => {}
    }
    match boot_measure::parse(s.log).and_then(|e| boot_measure::before_handover(&e)) {
        Some(now) if now != s.firmware => boot_record::keep(firmware_text(&now).as_bytes(), firmware),
        _ => Ok(()),
    }
}

fn firmware_text(programs: &[Value]) -> String {
    use std::fmt::Write;
    programs.iter().fold(String::new(), |mut s, p| {
        let _ = writeln!(s, "{}", super::approve::hex(p));
        s
    })
}

pub fn firmware_from_text(text: &str) -> Vec<Value> {
    let programs: Option<Vec<Value>> = text.lines().map(|l| super::approve::from_hex(l.trim())?.try_into().ok()).collect();
    programs.unwrap_or_default()
}

fn known_firmware(s: &Start, values: &[(u32, Value)], all: &[(u32, u64, Approval)]) -> bool {
    let two = values.iter().find(|(p, _)| *p == 2).map(|(_, v)| *v);
    let known_two = two.is_some_and(|two| all.iter().any(|(_, _, a)| a.complete() && a.values.contains(&(2, two))));
    known_two && boot_measure::parse(s.log).and_then(|e| boot_measure::before_handover(&e)).is_some_and(|p| p == s.firmware)
}

#[derive(Debug, PartialEq)]
pub enum Started {
    Tidied,
    Approved,
    Not(Why),
    Firmware,
    KeysAndFirmware,
    Nothing,
    OlderLeft,
}

pub struct Start<'a> {
    pub device: &'a str,
    pub uuid: &'a str,
    pub opened: Option<(String, u32)>,
    pub pcrs: &'a Path,
    pub log: &'a [u8],
    pub record: Option<Record>,
    pub now: Record,
    pub cmdline: &'a str,
    pub read: &'a dyn Fn(&str) -> Option<Vec<u8>>,
    pub secure_boot: Option<Seven>,
    pub firmware: Vec<Value>,
}

const MOST_SMALL: u64 = 1 << 20;

pub fn read_small(path: &str, most: u64) -> Vec<u8> {
    use std::io::Read;
    let mut bytes = Vec::new();
    if let Ok(f) = std::fs::File::open(path) {
        let _ = f.take(most).read_to_end(&mut bytes);
    }
    bytes
}

pub fn text(path: &str) -> String {
    String::from_utf8_lossy(&read_small(path, MOST_SMALL)).into_owned()
}

pub fn this_start<T>(device: &str, uuid: &str, f: impl FnOnce(&Start) -> Result<T, String>) -> Result<T, String> {
    let note = text(way::OPENED);
    let mut lines = note.lines();
    let opened = lines.next().zip(lines.next().and_then(|s| s.trim().parse().ok())).map(|(u, s)| (u.trim().to_string(), s));
    let log = read_small(boot_measure::LOG, boot_measure::MOST_LOG as u64);
    let cmdline = text("/proc/cmdline");
    let secure_boot = Seven::from_text(&text(rule::SECURE_BOOT));
    let firmware = firmware_from_text(&text(rule::FIRMWARE));
    f(&Start { device, uuid, opened, pcrs: Path::new(boot_measure::PCR_DIR), log: &log, record: boot_record::load(Path::new(boot_record::RECORD)),
               now: record_now()?, cmdline: &cmdline, read: &start_up_file, secure_boot, firmware })
}

fn start_up_file(path: &str) -> Option<Vec<u8>> {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW).open(path).ok()?;
    let meta = file.metadata().ok()?;
    (meta.is_file() && meta.len() <= rule::MOST_FILE).then_some(())?;
    let mut bytes = Vec::new();
    file.take(rule::MOST_FILE + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= rule::MOST_FILE).then_some(bytes)
}

pub fn bind_two(room: &Room, signer: &Signer, s: &Start, was: Option<&Record>) -> Result<bool, String> {
    let header = crate::luks_chip::read_header(std::fs::File::open(s.device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    let all = approvals(&header.json);
    if all.iter().all(|(_, _, a)| a.complete()) {
        return Ok(false);
    }
    if !was.and_then(|was| fits(s, was)).is_some_and(|now| known_seven(s, &now, &all)) {
        return Ok(false);
    }
    let Some(two) = now_after_cap(s.pcrs, s.log).and_then(|v| v.into_iter().find(|(p, _)| *p == 2)).map(|(_, v)| v) else {
        return Ok(false);
    };
    let starts: Vec<Vec<(u32, Value)>> = all.into_iter().map(|(_, _, a)| match a.complete() {
        true => a.values,
        false => a.values.into_iter().filter(|(p, _)| *p != 2).chain([(2, two)]).collect(),
    }).collect();
    way::write_approvals(room, s.device, signer, &starts)?;
    Ok(true)
}

pub fn started(room: &Room, signer: &Signer, s: &Start) -> Result<Started, String> {
    let header = crate::luks_chip::read_header(std::fs::File::open(s.device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    if way::keys(&header.json).is_empty() {
        return Ok(Started::Nothing);
    }
    let pem = signer.public_pem()?;
    if let Some((uuid, slot)) = &s.opened {
        if uuid == s.uuid {
            if !way::keys(&header.json).iter().any(|(_, k)| k.sealed.slot == *slot && k.signer == pem) {
                return Ok(Started::Nothing);
            }
            return Ok(if way::tidy(room, s.device, *slot).is_ok() { Started::Tidied } else { Started::OlderLeft });
        }
    }
    if let Some((_, k)) = way::keys(&header.json).into_iter().find(|(_, k)| k.signer == pem) {
        let slot = k.sealed.slot;
        if way::older_left(&header.json, slot) && !approvals(&header.json).is_empty() && way::tidy(room, s.device, slot).is_err() {
            return Ok(Started::OlderLeft);
        }
    }
    let Some(values) = now_after_cap(s.pcrs, s.log) else { return Ok(Started::Nothing) };
    let all = approvals(&header.json);
    if !way::matching(&all, &values).is_empty() {
        return Ok(Started::Nothing);
    }
    match why_not(s, &all) {
        Some(Why::SecureBoot) if !known_firmware(s, &values, &all) => return Ok(Started::KeysAndFirmware),
        Some(why) => return Ok(Started::Not(why)),
        None => {}
    }
    if !known_firmware(s, &values, &all) {
        return Ok(Started::Firmware);
    }
    way::write_approvals(room, s.device, signer, &[values])?;
    Ok(Started::Approved)
}

pub fn first_record(started: &Started, s: &Start, at: &Path) -> Result<(), String> {
    if *started == Started::Tidied && s.record.is_none() {
        boot_record::save(&s.now, at)?;
    }
    Ok(())
}

#[derive(Debug, PartialEq)]
pub enum Next {
    Same,
    Approved,
    Asks,
    Changed,
}

pub fn after_update(room: &Room, device: &str, signer: &Signer, before_same: bool, was: &Record, now: &Record, s: &Start, record_at: &Path) -> Result<Next, String> {
    if !before_same {
        return Ok(Next::Changed);
    }
    let changed = boot_record::changed(was, now);
    if changed.is_empty() {
        return Ok(if fits(s, was).is_some() { Next::Same } else { Next::Changed });
    }
    boot_record::save_after_start(now, record_at)?;
    let all = approvals(&crate::luks_chip::read_header(std::fs::File::open(device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?.json);
    let approved = |files: &Record| fits(s, files).is_some_and(|seven| known_seven(s, &seven, &all)) && now_after_cap(s.pcrs, s.log).is_some_and(|v| known_firmware(s, &v, &all));
    if approved(now) {
        return Ok(Next::Same);
    }
    if !approved(was) {
        return Ok(Next::Asks);
    }
    let images = only_images(&changed);
    let next = match (foretold_nine(was, now, s, &changed), now_after_cap(s.pcrs, s.log)) {
        (Some(nine), Some(mut values)) => {
            values.iter_mut().filter(|(p, _)| *p == 9).for_each(|(_, v)| *v = nine);
            way::write_approvals(room, device, signer, &[values])?;
            Next::Approved
        }
        _ if images => Next::Same,
        _ => Next::Asks,
    };
    Ok(next)
}

fn only_images(changed: &[String]) -> bool {
    changed.iter().all(|p| Path::new(p).file_name().is_some_and(|n| n.to_string_lossy().starts_with("initrd.img-")))
}

fn foretold_nine(was: &Record, now: &Record, s: &Start, changed: &[String]) -> Option<Value> {
    let events = boot_measure::parse(s.log).filter(|_| only_images(changed))?;
    changed.iter().find_map(|p| {
        let old: Value = crate::chip_pin::approve::from_hex(was.get(p)?)?.try_into().ok()?;
        let new: Value = crate::chip_pin::approve::from_hex(now.get(p)?)?.try_into().ok()?;
        boot_measure::foretell(&events, 9, &old, &new)
    })
}

pub fn clock(adjtime: &str, zone: &[u8], now: i64) -> Clock {
    if adjtime.lines().nth(2).map(str::trim) != Some("LOCAL") {
        return Clock::default();
    }
    zone_offsets(zone, now).map_or(Clock::default(), |(ahead, next)| Clock {
        ahead,
        until: next.map(|(at, _)| at.max(0) as u64),
        after: next.map_or(ahead, |(_, after)| after),
    })
}

pub fn zone_offsets(tz: &[u8], now: i64) -> Option<(i64, Option<(i64, i64)>)> {
    let counts = |at: usize| -> Option<[usize; 6]> {
        if tz.get(at..at + 4)? != b"TZif" {
            return None;
        }
        let mut c = [0usize; 6];
        for (i, n) in c.iter_mut().enumerate() {
            *n = u32::from_be_bytes(tz.get(at + 20 + 4 * i..at + 24 + 4 * i)?.try_into().ok()?) as usize;
        }
        Some(c)
    };
    let [ut, std, leap, times, types, chars] = counts(0)?;
    let second = 44 + times * 5 + types * 6 + chars + leap * 8 + std + ut;
    let [_, _, _, times, types, _] = counts(second)?;
    if times > 4096 || types == 0 || types > 256 {
        return None;
    }
    let at = second + 44;
    let when = |i: usize| -> Option<i64> { Some(i64::from_be_bytes(tz.get(at + 8 * i..at + 8 * i + 8)?.try_into().ok()?)) };
    let kind = |i: usize| -> Option<usize> { tz.get(at + 8 * times + i).map(|k| *k as usize) };
    let offset = |k: usize| -> Option<i64> {
        let o = at + 9 * times + 6 * k;
        Some(i32::from_be_bytes(tz.get(o..o + 4)?.try_into().ok()?) as i64)
    };
    let mut current = offset(0)?;
    let mut next = None;
    for i in 0..times {
        let t = when(i)?;
        let o = offset(kind(i)?)?;
        if t <= now {
            current = o;
        } else {
            next = Some((t, o));
            break;
        }
    }
    Some((current, next))
}

pub fn keep_clock(room: &Room, device: &str, adjtime: &str, zone: &[u8], now: i64) -> Result<bool, String> {
    code::set_clock(room, device, clock(adjtime, zone, now))
}

#[cfg(test)]
#[path = "chip_after_tests.rs"]
mod tests;
