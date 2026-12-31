//! The security chip's steps (Settings, Hardware, Security chip), each behind the administrator's password.

use std::io::Read;
use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use trindle_shared::chip_pin::after::{self, Dead, Kept, Kind, Older, Start, State, Why, CHANGED, FIRMWARE, HEADER, PASSWORD_NEXT, SAID, SECURE_BOOT, SECURE_BOOT_FIRMWARE, SECURE_BOOT_OFF, STATE, UNUSUAL};
use trindle_shared::chip_pin::code::{self, Clock};
use trindle_shared::chip_pin::rule;
use trindle_shared::chip_pin::way::{self, SIGN_KEY};
use trindle_shared::chip_pin::{self, older, slot_opened, Room};
use trindle_shared::luks_chip::{chip_listed, chip_slots, free_slot, leave, password_slots, read_header, refused_disk, valid_uuid, Header, REFUSED, TPMS};
use trindle_shared::{boot_measure, boot_record, phone_code};
use zeroize::Zeroizing;

use super::{and_undone, at, gone, kept, replace, Outcome};
use crate::toolkit::t;

const LOCK: &str = "/run/trindle-chip.lock";
const TRIES: &str = "/run/trindle-chip-tries";
const CRYPTTAB: &str = "/etc/crypttab";
const CLEVIS: &str = "/usr/bin/clevis";
const FREE_TRIES: u32 = 3;
const WAIT: Duration = Duration::from_secs(60);
const HOLD_TRIES: u32 = 5;
const HOLD_WAIT: Duration = Duration::from_millis(20);
const MOST_PASSWORD: u64 = 1024;
const ADD_WITH_CLEVIS: &str = r#"clevis luks pass -d "$1" -s "$2" | cryptsetup luksAddKey --batch-mode --key-file=- --new-key-slot "$4" "$1" "$3""#;

pub(super) trait Chip {
    fn setup(&self, device: &str, password: &str, pin: Option<&str>, opened: u32) -> Outcome;
    fn approve(&self, device: &str) -> Outcome;
    fn approvable(&self, device: &str, uuid: &str) -> Keep;
    fn keep_for_move(&self, device: &str, uuid: &str) -> Result<Keep, String>;
    fn known(&self, device: &str) -> Outcome;
    fn older_opens(&self, json: &str) -> Option<bool>;
    fn approve_dead(&self, device: &str, uuid: &str) -> Result<Keep, String>;
    fn pin_key(&self, header: &Header, pin: &str) -> Result<Zeroizing<Vec<u8>>, String>;
    fn code(&self, device: &str, pem: &str, clock: Clock) -> Result<Zeroizing<Vec<u8>>, String>;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Keep {
    Kept,
    Restart,
    Loads,
    Unusual,
    Changed,
    Header,
    SecureBoot,
    SecureBootOff,
}

struct Real;

impl Chip for Real {
    fn setup(&self, device: &str, password: &str, pin: Option<&str>, opened: u32) -> Outcome {
        let room = Room::new(&at("/run"))?;
        let values = after::values_now()?;
        let signer = way::signer_at(Path::new(SIGN_KEY))?;
        let record = after::record_now()?;
        way::setup(&room, device, password.as_bytes(), pin, opened, &signer, &values)?;
        boot_record::save(&record, Path::new(boot_record::RECORD))?;
        keep_approved(device)
    }

    fn approve(&self, device: &str) -> Outcome {
        let room = Room::new(&at("/run"))?;
        let values = after::values_now()?;
        let signer = way::kept_signer(Path::new(SIGN_KEY))?;
        let record = after::record_now()?;
        way::write_approvals(&room, device, &signer, &[values])?;
        boot_record::save(&record, Path::new(boot_record::RECORD))?;
        keep_approved(device)
    }

    fn approvable(&self, device: &str, uuid: &str) -> Keep {
        after::this_start(device, uuid, |s| Ok(keep_why(s, &after::kept_here(), after::unapprovable(s)))).unwrap_or(Keep::Changed)
    }

    fn keep_for_move(&self, device: &str, uuid: &str) -> Result<Keep, String> {
        let room = Room::new(&at("/run"))?;
        let kept = after::kept_here();
        after::this_start(device, uuid, |s| {
            let older = after::before_move(&room, s, &kept)?;
            Ok(unkept(s, &kept, older == Older::Refused, kept.expected.exists()))
        })
    }

    fn known(&self, device: &str) -> Outcome {
        way::mark_known(&Room::new(&at("/run"))?, device)
    }

    fn older_opens(&self, json: &str) -> Option<bool> {
        older::opens_now(json, &boot_measure::read_pcr(&at(boot_measure::PCR_DIR), 7)?)
    }

    fn approve_dead(&self, device: &str, uuid: &str) -> Result<Keep, String> {
        let room = Room::new(&at("/run"))?;
        let kept = after::kept_here();
        after::this_start(device, uuid, |s| Ok(match after::dead_older(&room, s, &kept) {
            Dead::Approvable => Keep::Kept,
            Dead::Moved => Keep::Header,
            Dead::Not(why) => keep_why(s, &kept, Some(why)),
        }))
    }

    fn pin_key(&self, header: &Header, pin: &str) -> Result<Zeroizing<Vec<u8>>, String> {
        let token = chip_pin::token(&header.json).ok_or_else(|| t!("admin-chip-changed"))?;
        chip_pin::unseal(&Room::new(&at("/run"))?, &header.uuid, &token, pin)
            .map_err(|f| if f == chip_pin::Fault::Wrong { t!("admin-chip-wrong-pin") } else { t!("admin-chip-not-sealed") }.to_string())
    }

    fn code(&self, device: &str, pem: &str, clock: Clock) -> Result<Zeroizing<Vec<u8>>, String> {
        code::make(&Room::new(&at("/run"))?, device, pem, clock)
    }
}

fn keep_why(s: &Start, kept: &Kept, why: Option<Why>) -> Keep {
    match why {
        None => Keep::Kept,
        Some(Why::SecureBoot) => Keep::SecureBoot,
        Some(Why::SecureBootOff) => Keep::SecureBootOff,
        Some(Why::Changed | Why::Unusual) => unkept(s, kept, false, false),
    }
}

fn unkept(s: &Start, kept: &Kept, refused: bool, done: bool) -> Keep {
    let unchanged = s.record.as_ref().is_none_or(|r| boot_record::changed(r, &s.now).is_empty());
    let loads = boot_measure::parse(s.log).is_some_and(|e| !boot_measure::firmwares_own(&e));
    keep_of(refused, done, unchanged, boot_record::saved_since_start(kept.record), loads)
}

pub(super) fn keep_of(refused: bool, kept: bool, unchanged: bool, since: bool, loads: bool) -> Keep {
    match () {
        _ if refused => Keep::Header,
        _ if kept => Keep::Kept,
        _ if !unchanged => Keep::Changed,
        _ if since => Keep::Restart,
        _ if loads => Keep::Loads,
        _ => Keep::Unusual,
    }
}

fn keep_approved(device: &str) -> Outcome {
    after::this_start(device, "", |s| after::keep_approved(s, Path::new(rule::SECURE_BOOT), Path::new(rule::FIRMWARE)))
}

fn usage(verb: &str) -> String {
    format!("usage: trindle-admin {verb} UUID")
}

fn uuid_of<'a>(verb: &str, args: &'a [String]) -> Result<&'a str, String> {
    match args {
        [uuid] if valid_uuid(uuid) => Ok(uuid),
        _ => Err(usage(verb)),
    }
}

pub(super) fn move_to(args: &[String]) -> Outcome {
    moving(&Real, uuid_of("chip-move", args)?, &mut std::io::stdin())
}

pub(super) fn new_password(args: &[String]) -> Outcome {
    password_set(&Real, uuid_of("chip-new-password", args)?, &mut std::io::stdin())
}

pub(super) fn reseal(args: &[String]) -> Outcome {
    resealing(&Real, uuid_of("chip-reseal", args)?, &mut std::io::stdin())
}

pub(super) fn code_show(args: &[String]) -> Outcome {
    println!("{}", *code_link(&Real, uuid_of("chip-code", args)?)?);
    Ok(())
}

fn moving(chip: &dyn Chip, uuid: &str, input: &mut impl Read) -> Outcome {
    let _held = hold()?;
    let (password, pin) = password_and_pin(input)?;
    let (device, header, kind) = noted_disk(uuid, &[Kind::Old, Kind::OldPin, Kind::Lost, Kind::LostPin])?;
    let dead = kind.old() && chip.older_opens(&header.json) == Some(false);
    if (kind == Kind::LostPin || kind == Kind::OldPin && dead) != pin.is_some() {
        return Err(t!("admin-chip-pin").into());
    }
    let opened = checked(&device, &password)?;
    move_on(chip, &device, &header, (kind, dead), &password, pin.as_ref().map(|p| p.as_str()), opened)
}

fn move_on(chip: &dyn Chip, device: &str, header: &Header, (kind, dead): (Kind, bool), password: &str, pin: Option<&str>, opened: u32) -> Outcome {
    if kind.old() && !dead {
        return kept_for_move(chip, device, header, kind);
    }
    let keep = second_press(if kind.old() { chip.approve_dead(device, &header.uuid)? } else { chip.approvable(device, &header.uuid) });
    if keep != Keep::Kept {
        return said_unkept(keep);
    }
    chip.setup(device, password, pin, opened).map_err(|_| t!("admin-chip-not-sealed"))?;
    leave(&at(STATE), &State { uuid: header.uuid.clone(), kind, code: false, moved: true, dead: false }.text());
    gone(&at(REFUSED))
}

fn kept_for_move(chip: &dyn Chip, device: &str, header: &Header, kind: Kind) -> Outcome {
    match chip.keep_for_move(device, &header.uuid)? {
        Keep::Kept => {
            chip.known(device).map_err(|why| {
                eprintln!("trindle-admin: the disk's mark could not be written: {why}");
                t!("admin-chip-not-sealed")
            })?;
            leave(&at(STATE), &State { uuid: header.uuid.clone(), kind, code: false, moved: true, dead: false }.text());
            gone(&at(PASSWORD_NEXT))?;
            gone(&at(REFUSED))
        }
        keep => said_unkept(keep),
    }
}

fn after_repair() -> Outcome {
    if said_is(&[CHANGED, UNUSUAL]) {
        gone(&at(SAID))?;
    }
    let Some(noted) = State::read(&at(STATE), owner()) else { return Ok(()) };
    if noted_disk(&noted.uuid, &[Kind::New, Kind::NewPin, Kind::Old, Kind::OldPin]).is_ok_and(|(_, header, kind)| asks_after_repair(&header, kind)) {
        leave(&at(PASSWORD_NEXT), "yes\n");
        gone(&at(REFUSED))?;
    }
    Ok(())
}

fn asks_after_repair(header: &Header, kind: Kind) -> bool {
    !kind.old() || !way::waits(header) && Real.older_opens(&header.json) != Some(false)
}

fn second_press(keep: Keep) -> Keep {
    match keep {
        Keep::SecureBoot if said_is(&[SECURE_BOOT, SECURE_BOOT_FIRMWARE]) => Keep::Kept,
        keep => keep,
    }
}

fn said_is(words: &[&str]) -> bool {
    trindle_shared::luks_chip::root_note(&at(SAID), owner()).is_some_and(|t| words.contains(&t.trim()))
}

fn said_unkept(keep: Keep) -> Outcome {
    match keep {
        Keep::Kept => Ok(()),
        Keep::SecureBoot => {
            leave(&at(SAID), &format!("{SECURE_BOOT}\n"));
            Err(t!("admin-chip-secure-boot").into())
        }
        Keep::SecureBootOff => {
            leave(&at(SAID), &format!("{SECURE_BOOT_OFF}\n"));
            Err(t!("admin-chip-secure-boot-off").into())
        }
        Keep::Restart => Err(t!("admin-chip-restart").into()),
        Keep::Loads => Err(t!("admin-chip-firmware-loads").into()),
        Keep::Changed => {
            leave(&at(SAID), &format!("{CHANGED}\n"));
            Err(t!("admin-chip-start-changed").into())
        }
        Keep::Unusual => {
            leave(&at(SAID), &format!("{UNUSUAL}\n"));
            Err(t!("admin-chip-unusual-start").into())
        }
        Keep::Header => {
            leave(&at(SAID), &format!("{HEADER}\n"));
            Err(t!("admin-chip-not-sealed").into())
        }
    }
}

fn password_set(chip: &dyn Chip, uuid: &str, input: &mut impl Read) -> Outcome {
    let _held = hold()?;
    let bytes = lines(input)?;
    let (device, header, kind) = noted_disk(uuid, &[Kind::Old, Kind::OldPin])?;
    if chip.older_opens(&header.json) == Some(false) {
        return Err(t!("admin-chip-dead-password").into());
    }
    let (pin, new) = match (kind.pin(), bytes.iter().position(|&b| b == b'\n')) {
        (true, Some(cut)) => {
            let pin = std::str::from_utf8(&bytes[..cut]).ok().filter(|p| chip_pin::pin_shaped(p)).ok_or_else(|| t!("admin-chip-pin"))?;
            (Some(Zeroizing::new(pin.to_string())), password(&mut &bytes[cut + 1..])?)
        }
        (false, _) => (None, password(&mut &bytes[..])?),
        (true, None) => return Err(t!("admin-chip-pin").into()),
    };
    let slot = free_slot(&header.json).ok_or_else(|| t!("admin-chip-no-slot"))?;
    let room = Room::new(&at("/run"))?;
    room.put("new-password", new.as_bytes())?;
    let added = add_password(chip, &device, &header, &room, pin.as_ref().map(|p| p.as_str()), slot);
    // Only tidying: the folder it is in is removed with the room, and only root can enter it.
    let _ = std::fs::remove_file(room.file("new-password"));
    added?;
    prove_password(&device, &new, slot)?;
    match password_slots(&header.json)[..] {
        [old] => super::run(&["cryptsetup", "luksKillSlot", "--batch-mode", &device, &old.to_string()], None)?,
        _ => return Err(t!("admin-chip-old-password").into()),
    }
    // The new password is set whatever this start is: where it cannot be kept, the disk waits on, and Move with the new password keeps a later one.
    let _ = kept_for_move(chip, &device, &header, kind);
    Ok(())
}

fn add_password(chip: &dyn Chip, device: &str, header: &Header, room: &Room, pin: Option<&str>, slot: u32) -> Outcome {
    let file = room.file("new-password");
    let file = file.to_string_lossy();
    let new_slot = slot.to_string();
    if let Some(pin) = pin {
        let key = chip.pin_key(header, pin)?;
        let key = std::str::from_utf8(&key).map_err(|_| t!("admin-chip-not-sealed"))?;
        return super::run(&["cryptsetup", "luksAddKey", "--batch-mode", "--key-file=-", "--new-key-slot", &new_slot, device, &file], Some(key));
    }
    if !at(CLEVIS).exists() {
        return Err(t!("admin-chip-no-clevis").into());
    }
    let added = chip_slots(&header.json).into_iter()
        .any(|old| super::run(&["sh", "-c", ADD_WITH_CLEVIS, "sh", device, &old.to_string(), &file, &new_slot], None).is_ok());
    added.then_some(()).ok_or_else(|| t!("admin-chip-not-sealed").into())
}

fn prove_password(device: &str, new: &str, slot: u32) -> Outcome {
    let proved = answered(&["cryptsetup", "open", "--test-passphrase", "-v", "--key-file=-", device], new).ok().and_then(|s| slot_opened(&s));
    if proved == Some(slot) {
        return Ok(());
    }
    let undone = super::run(&["cryptsetup", "luksKillSlot", "--batch-mode", device, &slot.to_string()], None);
    Err(and_undone(t!("admin-chip-not-sealed").into(), undone))
}

fn resealing(chip: &dyn Chip, uuid: &str, input: &mut impl Read) -> Outcome {
    let _held = hold()?;
    let (password, pin) = password_and_pin(input)?;
    if pin.is_some() {
        return Err(t!("admin-chip-pin").into());
    }
    let (device, header, _) = noted_disk(uuid, &[Kind::New, Kind::NewPin])?;
    let said = said_is(&[CHANGED, UNUSUAL, FIRMWARE, SECURE_BOOT, SECURE_BOOT_FIRMWARE]);
    if refused_disk(&at(REFUSED), owner()).as_deref() != Some(uuid) && !said {
        return Err(t!("admin-chip-not-needed").into());
    }
    checked(&device, &password)?;
    let keep = second_press(chip.approvable(&device, &header.uuid));
    if keep != Keep::Kept {
        return said_unkept(keep);
    }
    chip.approve(&device).map_err(|_| t!("admin-chip-not-sealed"))?;
    gone(&at(REFUSED))?;
    gone(&at(SAID))
}

fn code_link(chip: &dyn Chip, uuid: &str) -> Result<Zeroizing<String>, String> {
    let _held = hold()?;
    let (device, header, _) = noted_disk(uuid, &[Kind::NewPin])?;
    let pem = way::keys(&header.json).into_iter().next().map(|(_, k)| k.signer).ok_or_else(|| t!("admin-chip-changed"))?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let clock = after::clock(&kept(&at("/etc/adjtime"))?, &std::fs::read(at("/etc/localtime")).unwrap_or_default(), now);
    let secret = chip.code(&device, &pem, clock).map_err(|_| t!("admin-chip-not-sealed"))?;
    let name = kept(&at("/etc/hostname"))?;
    leave(&at(STATE), &State { uuid: header.uuid, kind: Kind::NewPin, code: true, moved: false, dead: false }.text());
    Ok(Zeroizing::new(phone_code::link(&secret, name.trim())))
}

fn owner() -> u32 {
    // SAFETY: reads this process's own user id; cannot fail.
    unsafe { libc::geteuid() }
}

fn lines(input: &mut impl Read) -> Result<Zeroizing<Vec<u8>>, String> {
    let mut bytes = Zeroizing::new(Vec::new());
    input.take(MOST_PASSWORD + 32).read_to_end(&mut bytes).map_err(|_| t!("admin-password-none"))?;
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    Ok(bytes)
}

fn password_and_pin(input: &mut impl Read) -> Result<(Zeroizing<String>, Option<Zeroizing<String>>), String> {
    let bytes = lines(input)?;
    let Some(cut) = bytes.iter().rposition(|&b| b == b'\n') else { return Ok((password(&mut &bytes[..])?, None)) };
    let pin = std::str::from_utf8(&bytes[cut + 1..]).ok().filter(|p| way::new_pin_shaped(p)).ok_or_else(|| t!("admin-chip-pin"))?;
    let pin = Zeroizing::new(pin.to_string());
    Ok((password(&mut &bytes[..cut])?, Some(pin)))
}

fn hold() -> Result<std::fs::File, String> {
    use std::os::unix::io::AsRawFd;
    let file = std::fs::OpenOptions::new().write(true).create(true).truncate(false).mode(0o600)
        .custom_flags(libc::O_NOFOLLOW).open(at(LOCK)).map_err(|e| e.to_string())?;
    for _ in 0..HOLD_TRIES {
        // SAFETY: flock on a descriptor this function owns.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(file);
        }
        std::thread::sleep(HOLD_WAIT);
    }
    Err(t!("admin-chip-busy").into())
}

fn password(input: &mut impl Read) -> Result<Zeroizing<String>, String> {
    let mut bytes = Zeroizing::new(Vec::new());
    input.take(MOST_PASSWORD + 2).read_to_end(&mut bytes).map_err(|_| t!("admin-password-none"))?;
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    if bytes.is_empty() {
        return Err(t!("admin-password-none").into());
    }
    if bytes.len() as u64 > MOST_PASSWORD || bytes.contains(&b'\n') || bytes.contains(&0) {
        return Err(t!("admin-chip-wrong-password").into());
    }
    let text = std::str::from_utf8(&bytes).map_err(|_| t!("admin-chip-wrong-password"))?;
    Ok(Zeroizing::new(text.to_string()))
}

fn noted_disk(uuid: &str, kinds: &[Kind]) -> Result<(String, Header, Kind), String> {
    let noted = State::read(&at(STATE), owner()).ok_or_else(|| if at(STATE).exists() { t!("admin-chip-not-needed") } else { t!("admin-chip-restart") })?;
    let listed = kept(&at(CRYPTTAB))?.lines()
        .any(|l| l.split_whitespace().nth(1).is_some_and(|s| s.eq_ignore_ascii_case(&format!("UUID={uuid}"))));
    let device = format!("/dev/disk/by-uuid/{uuid}");
    let disk = std::fs::File::open(at(&device)).map_err(|_| t!("admin-chip-changed"))?;
    let meta = disk.metadata().map_err(|e| e.to_string())?;
    let is_disk = meta.file_type().is_block_device() || cfg!(test) && meta.is_file();
    let header = read_header(disk).filter(|h| is_disk && h.uuid == uuid).ok_or_else(|| t!("admin-chip-changed"))?;
    if noted.uuid != uuid || !listed {
        return Err(t!("admin-chip-changed").into());
    }
    let kind = after::kind_now(&header.json, &at(after::MOVED_NOTE)).filter(|k| kinds.contains(k)).ok_or_else(|| t!("admin-chip-not-needed"))?;
    if !chip_listed(&at(TPMS)) {
        return Err(t!("admin-chip-none").into());
    }
    Ok((device, header, kind))
}

fn checked(device: &str, password: &str) -> Result<u32, String> {
    let tries = at(TRIES);
    let (count, last) = std::fs::symlink_metadata(&tries).ok().filter(|m| m.is_file() && m.len() < 16)
        .map(|m| (std::fs::read_to_string(&tries).ok().and_then(|s| s.trim().parse::<u32>().ok()).unwrap_or(FREE_TRIES), m.modified().ok()))
        .unwrap_or((0, None));
    let waited = last.and_then(|l| l.elapsed().ok()).is_none_or(|e| e >= WAIT);
    if count >= FREE_TRIES && !waited {
        return Err(t!("admin-chip-wait").into());
    }
    match answered(&["cryptsetup", "open", "--test-passphrase", "-v", "--key-file=-", device], password) {
        Ok(said) => {
            gone(&tries)?;
            slot_opened(&said).ok_or_else(|| t!("admin-chip-not-sealed").into())
        }
        Err((Some(2), _)) => {
            replace(&tries, format!("{}\n", count.saturating_add(1)).as_bytes(), 0o600)?;
            Err(t!("admin-chip-wrong-password").into())
        }
        Err((_, why)) => Err(why),
    }
}

fn answered(argv: &[&str], input: &str) -> Result<String, (Option<i32>, String)> {
    #[cfg(test)]
    if let Some(answer) = super::stand_in::run(argv) {
        return match answer {
            Ok(()) => Ok(super::stand_in::said(argv).and_then(Result::ok).unwrap_or_default()),
            Err(e) => Err((e.strip_prefix("exit ").and_then(|c| c.parse().ok()), e)),
        };
    }
    let mut child = Command::new(argv[0]).args(&argv[1..]).env("LC_ALL", "C")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().map_err(|e| (None, t!("admin-tool-error", tool = argv[0], why = e.to_string())))?;
    if let Some(mut pipe) = child.stdin.take() {
        // A tool that stopped early ends badly and is said below.
        let _ = std::io::Write::write_all(&mut pipe, input.as_bytes());
    }
    let out = child.wait_with_output().map_err(|e| (None, e.to_string()))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
    Err((out.status.code(), if err.is_empty() { t!("admin-tool-failed", tool = argv[0]) } else { err }))
}

#[path = "chip_repair.rs"]
mod repair;
pub(super) use repair::repair;

#[path = "chip_tests.rs"]
#[cfg(test)]
mod chip_tests;
