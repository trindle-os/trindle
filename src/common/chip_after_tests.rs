use super::super::tests::{cryptsetup, refuse_kills, SoftChip};
use super::super::way::{live, setup, signer_at, CAP};
use super::super::rule::tests::{setting, sha, World, IMAGE, KERNEL};
use super::super::grub::tests::WORDS;
use super::*;

const LINE: &str = "BOOT_IMAGE=/vmlinuz-6.12.9 root=/dev/mapper/trindle ro rootflags=subvol=@rootfs quiet";

fn approvable(s: &Start) -> bool {
    unapprovable(s).is_none()
}

fn seen<'a>(device: &'a str, pcrs: &'a Path, log: &'a [u8], w: &'a World, read: &'a dyn Fn(&str) -> Option<Vec<u8>>, record: Option<Record>) -> Start<'a> {
    Start { device, uuid: "u", opened: None, pcrs, log, record, now: w.record(), cmdline: &w.cmdline, read, secure_boot: Some(w.seven()), firmware: Vec::new() }
}

#[test]
fn only_the_recorded_start_may_be_approved_by_the_password() {
    let dir = crate::common::files::private_temp("by-password").unwrap();
    let w = World::clean();
    w.pcrs(&dir);
    let (log, read) = (w.log(), |p: &str| w.read(p));
    let s = seen("", &dir, &log, &w, &read, Some(w.record()));
    assert!(approvable(&s), "the recorded start");
    assert!(!approvable(&Start { record: None, ..seen("", &dir, &log, &w, &read, None) }), "nothing recorded");
    assert!(!approvable(&Start { secure_boot: None, ..seen("", &dir, &log, &w, &read, Some(w.record())) }), "no Secure Boot state kept");
    let mut edited = w.record();
    edited.insert("/boot/grub/grub.cfg".into(), "dd".repeat(32));
    assert!(!approvable(&Start { now: edited, ..seen("", &dir, &log, &w, &read, Some(w.record())) }), "grub.cfg changed on /boot since the record");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_hardware_clock_s_offset_follows_the_zone_where_it_keeps_local_time() {
    let london = std::fs::read("/usr/share/zoneinfo/Europe/London").unwrap_or_default();
    if london.is_empty() {
        return;
    }
    let july = 1_782_907_200;
    let october = 1_792_890_000;
    assert_eq!(zone_offsets(&london, july), Some((3600, Some((october, 0)))));
    assert_eq!(clock("0.0 0 0.0\n0\nUTC\n", &london, july), Clock::default(), "kept in UTC: nothing to add");
    let local = clock("0.0 0 0.0\n0\nLOCAL\n", &london, july);
    assert_eq!(local, Clock { ahead: 3600, until: Some(october as u64), after: 0 });
    assert_eq!(local.utc(july as u64 + 3600), july as u64);
    assert_eq!(local.utc(october as u64 + 10), october as u64 + 10, "after the change the clock is read as winter time");
    assert_eq!(zone_offsets(b"not a zone", july), None);
    assert_eq!(clock("x\n0\nLOCAL\n", b"TZif2", july), Clock::default(), "a spoilt zone is taken as UTC");
}

struct Bench {
    _chip: SoftChip,
    room: Room,
    disk: String,
    signer: Signer,
    pcrs: std::path::PathBuf,
}

fn bench(name: &str) -> Option<Bench> {
    let chip = SoftChip::start(name)?;
    let room = chip.room();
    let tool = cryptsetup()?;
    let disk = chip.dir.join("disk");
    std::fs::File::create(&disk).unwrap().set_len(32 << 20).unwrap();
    let disk = disk.to_str().unwrap().to_string();
    let cheap = ["--pbkdf-memory", "32", "--pbkdf-force-iterations", "4", "--pbkdf-parallel", "1"];
    room.tool(&[&[tool, "luksFormat", "--type", "luks2", "--batch-mode", "--key-file=-"][..], &cheap, &[&disk]].concat(), Some(b"pw")).unwrap();
    let signer = signer_at(&chip.dir.join("sign.key")).unwrap();
    setup(&room, &disk, b"pw", None, 0, &signer, &live(&room).unwrap()).unwrap();
    let pcrs = chip.dir.join("pcrs");
    std::fs::create_dir_all(&pcrs).unwrap();
    Some(Bench { _chip: chip, room, disk, signer, pcrs })
}

type Ev = (u32, u32, [u8; 32], Vec<u8>);
const LINUX: &str = "linux /vmlinuz-6.12.9 root=/dev/mapper/trindle ro rootflags=subvol=@rootfs quiet";
const INITRD: &str = "initrd /initrd.img-6.12.9";

fn cmd(c: &str) -> Ev {
    use sha2::{Digest, Sha256};
    (8, 13, Sha256::digest(c).into(), format!("grub_cmd: {c}\0").into_bytes())
}

fn file(d: [u8; 32]) -> Ev {
    (9, 13, d, b"(hd1)/f\0".to_vec())
}

fn as_written(read: &[[u8; 32]]) -> Vec<Ev> {
    let mut events = vec![cmd("load_video"), cmd(LINUX)];
    events.extend(read.iter().take(1).map(|d| file(*d)));
    events.push(cmd(INITRD));
    events.extend(read.iter().skip(1).map(|d| file(*d)));
    events
}

fn kernel_values(room: &Room, pcrs: &Path, events: &[Ev], seven: Option<Value>) -> Vec<u8> {
    let log = boot_measure::tests::log_with(events);
    let nine = boot_measure::replay(&boot_measure::parse(&log).unwrap(), 9).unwrap();
    let eight = boot_measure::replay(&boot_measure::parse(&log).unwrap(), 8).unwrap();
    let capped: Value = {
        use sha2::{Digest, Sha256};
        Sha256::new().chain_update(nine).chain_update(CAP).finalize().into()
    };
    std::fs::create_dir_all(pcrs).unwrap();
    for (p, v) in live(room).unwrap() {
        let v = match p {
            9 => capped,
            7 => seven.unwrap_or(v),
            8 => eight,
            _ => v,
        };
        std::fs::write(pcrs.join(p.to_string()), super::super::hex(&v)).unwrap();
    }
    log
}

impl Bench {
    fn start(&self, read: &[[u8; 32]], seven: Option<Value>) -> Vec<u8> {
        kernel_values(&self.room, &self.pcrs, &as_written(read), seven)
    }

    fn json(&self) -> String {
        crate::luks_chip::read_header(std::fs::File::open(&self.disk).unwrap()).unwrap().json
    }
}

#[test]
fn a_password_start_is_approved_afterwards_only_when_nothing_about_it_changed() {
    let Some(b) = bench("after") else { return };
    let w = World::clean();
    firmware_approved(&b, &w);
    let (log, read) = (at_start(&b.pcrs, &w), |p: &str| w.read(p));
    let was = w.record();
    let mut new_kernel = was.clone();
    new_kernel.insert(KERNEL.into(), "c".repeat(64));
    let recovery = "BOOT_IMAGE=/vmlinuz-6.12.9 root=/dev/mapper/trindle ro single";
    let cases = [
        (Start { now: new_kernel, ..seen(&b.disk, &b.pcrs, &log, &w, &read, Some(was.clone())) }, Started::Not(Why::Changed), "a kernel changed while the computer was off"),
        (seen(&b.disk, &b.pcrs, &log, &w, &read, None), Started::Not(Why::Changed), "no record"),
        (Start { cmdline: recovery, ..seen(&b.disk, &b.pcrs, &log, &w, &read, Some(was.clone())) }, Started::Not(Why::Unusual), "the recovery entry: the files are the recorded ones"),
        (Start { secure_boot: None, ..seen(&b.disk, &b.pcrs, &log, &w, &read, Some(was.clone())) }, Started::Not(Why::SecureBoot), "Secure Boot's state neither kept nor approved"),
        (seen(&b.disk, &b.pcrs, &log, &w, &read, Some(was.clone())), Started::Approved, "the same files, the start they make"),
        (seen(&b.disk, &b.pcrs, &log, &w, &read, Some(was.clone())), Started::Nothing, "already approved"),
    ];
    for (s, want, why) in cases {
        assert_eq!(started(&b.room, &b.signer, &s), Ok(want), "{why}");
    }
    let approved = approvals(&b.json());
    assert_eq!(approved[0].2.values.iter().find(|(p, _)| *p == 9).unwrap().1,
               boot_measure::replay(&boot_measure::parse(&log).unwrap(), 9).unwrap(), "PCR 9 as it was before the chip was closed");
    let other = World::with_words(&format!("{WORDS} vt.global_cursor_default=0"));
    let (log, read) = (at_start(&b.pcrs, &other), |p: &str| other.read(p));
    let s = Start { secure_boot: None, ..seen(&b.disk, &b.pcrs, &log, &other, &read, Some(other.record())) };
    assert_eq!(started(&b.room, &b.signer, &s), Ok(Started::Approved), "a disk from before Secure Boot's state was kept: the PCR 7 of its approvals");
    assert!(approvable(&s), "the PCR 7 of its approvals");
    let image = with(&other.record(), IMAGE, &[6; 32]);
    assert_eq!(after_update(&b.room, &b.disk, &b.signer, true, &other.record(), &image, &s, &b.room.file("unkept")), Ok(Next::Approved), "an update before any start kept the state");
    let off = World::clean().event(|e| e.0 == 7 && e.3.ends_with(&[1]), super::super::rule::tests::setting("SecureBoot", &[0]));
    let (log, read) = (at_start(&b.pcrs, &off), |p: &str| off.read(p));
    let s = Start { secure_boot: Some(w.seven()), ..seen(&b.disk, &b.pcrs, &log, &off, &read, Some(off.record())) };
    assert_eq!(started(&b.room, &b.signer, &s), Ok(Started::Not(Why::SecureBootOff)), "Secure Boot switched off since");
    assert!(!approvable(&Start { secure_boot: None, ..s }), "another PCR 7 and nothing kept: never approved");
}

#[test]
fn a_start_the_chip_opened_tidies_and_approves_nothing() {
    let Some(b) = bench("opened") else { return };
    let slot = way::keys(&b.json())[0].1.sealed.slot;
    let log = b.start(&[[1; 32]], None);
    let before = approvals(&b.json()).len();
    let s = Start { device: &b.disk, uuid: "u", opened: Some(("u".into(), slot)), pcrs: &b.pcrs, log: &log, record: None, now: Record::new(), cmdline: LINE, read: &|_| None, secure_boot: None, firmware: Vec::new() };
    assert_eq!(started(&b.room, &b.signer, &s), Ok(Started::Tidied));
    assert_eq!(approvals(&b.json()).len(), before);
    let s = Start { opened: Some(("another disk".into(), slot)), ..s };
    assert_eq!(started(&b.room, &b.signer, &s), Ok(Started::Not(Why::Changed)), "a note for another disk counts for nothing");
}

#[test]
fn a_key_the_approvals_are_not_signed_for_never_tidies_the_one_they_are() {
    let Some(b) = bench("lost-signer") else { return };
    let first = way::keys(&b.json())[0].1.sealed.slot;
    let other = Signer::make().unwrap();
    setup(&b.room, &b.disk, b"pw", None, 0, &other, &live(&b.room).unwrap()).unwrap();
    assert_eq!(way::keys(&b.json()).len(), 2);
    let log = b.start(&[[1; 32]], None);
    let s = Start { device: &b.disk, uuid: "u", opened: Some(("u".into(), first)), pcrs: &b.pcrs, log: &log, record: None, now: Record::new(), cmdline: LINE, read: &|_| None, secure_boot: None, firmware: Vec::new() };
    assert_eq!(started(&b.room, &other, &s), Ok(Started::Nothing));
    assert_eq!(way::keys(&b.json()).len(), 2, "both keys stay");
    assert!(way::open(&b.room, &b.json(), &live(&b.room).unwrap(), None).is_ok(), "the chip still opens the disk at the next start");
    let (_, second) = way::open(&b.room, &b.json(), &live(&b.room).unwrap(), None).unwrap();
    let s = Start { opened: Some(("u".into(), second)), ..s };
    assert_eq!(started(&b.room, &other, &s), Ok(Started::Tidied), "the key the approvals are signed for tidies the older one");
    assert_eq!(way::keys(&b.json()).len(), 1);
}

#[test]
fn an_update_approves_the_next_start_ahead_when_only_a_start_up_image_changed() {
    let Some(b) = bench("update") else { return };
    let w = World::clean();
    firmware_approved(&b, &w);
    let (log, read) = (at_start(&b.pcrs, &w), |p: &str| w.read(p));
    let was = w.record();
    let new_image = with(&was, IMAGE, &[9; 32]);
    let s = seen(&b.disk, &b.pcrs, &log, &w, &read, Some(was.clone()));
    let at = b.room.file("record");
    assert_eq!(after_update(&b.room, &b.disk, &b.signer, false, &was, &new_image, &s, &at), Ok(Next::Changed));
    assert_eq!(after_update(&b.room, &b.disk, &b.signer, true, &was, &was, &s, &at), Ok(Next::Same));
    let unkept = Start { secure_boot: None, ..seen(&b.disk, &b.pcrs, &log, &w, &read, Some(was.clone())) };
    assert_eq!(after_update(&b.room, &b.disk, &b.signer, true, &was, &new_image, &unkept, &at), Ok(Next::Asks), "no Secure Boot state kept");
    let new_kernel = with(&was, KERNEL, &[7; 32]);
    assert_eq!(after_update(&b.room, &b.disk, &b.signer, true, &new_kernel, &was, &unkept, &at), Ok(Next::Asks), "the files back as read, but this start is not an approved one");
    assert_eq!(after_update(&b.room, &b.disk, &b.signer, true, &was, &new_image, &s, &at), Ok(Next::Approved));
    assert_eq!(approvals(&b.json())[0].2.values.iter().find(|(p, _)| *p == 9).unwrap().1, foretold(&w, &[9; 32]));
    let other_image = with(&was, "/boot/initrd.img-6.1.0", &[8; 32]);
    assert_eq!(after_update(&b.room, &b.disk, &b.signer, true, &was, &other_image, &s, &at), Ok(Next::Same), "an image this start did not read");
    assert_eq!(after_update(&b.room, &b.disk, &b.signer, true, &was, &new_kernel, &s, &at), Ok(Next::Asks));
    assert_eq!(after_update(&b.room, &b.disk, &b.signer, true, &new_kernel, &new_kernel, &s, &at), Ok(Next::Changed),
               "a later update that changes nothing: this start is not the recorded one, so the next still asks");
    assert_eq!(after_update(&b.room, &b.disk, &b.signer, true, &new_kernel, &was, &s, &at), Ok(Next::Same), "changed back to what this start read: the chip opens the next");
    assert_eq!(after_update(&b.room, &b.disk, &b.signer, true, &was, &was, &s, &at), Ok(Next::Same));
}

#[test]
fn approvals_from_before_pcr_2_was_bound_are_moved_over_with_this_start_s_pcr_2() {
    let Some(b) = bench("two") else { return };
    let w = World::clean();
    let (log, read) = (at_start(&b.pcrs, &w), |p: &str| w.read(p));
    let s = seen(&b.disk, &b.pcrs, &log, &w, &read, Some(w.record()));
    let uuid = crate::luks_chip::read_header(std::fs::File::open(&b.disk).unwrap()).unwrap().uuid;
    let place = way::disk_counter(&b.json(), &uuid);
    let (name, counter) = way::counter(&b.room, place, false).unwrap();
    for (id, _, _) in approvals(&b.json()) {
        way::remove_token(&b.room, &b.disk, id).unwrap();
    }
    let five = w.values();
    let next: Vec<(u32, Value)> = five.iter().map(|(p, v)| (*p, if *p == 9 { [9; 32] } else { *v })).collect();
    for values in [&next, &five] {
        let older: Vec<(u32, Value)> = values.iter().filter(|(p, _)| *p != 2).copied().collect();
        way::import(&b.room, &b.disk, &crate::chip_pin::approve::token_json(&b.signer.approve(&older, (name.as_slice(), counter)).unwrap())).unwrap();
    }
    assert!(way::matching(&approvals(&b.json()), &five).is_empty(), "an older approval opens nothing");
    let driver = World::clean().with_driver_from_disk();
    let (driver_log, driver_read) = (at_start(&b.pcrs, &driver), |p: &str| driver.read(p));
    assert_eq!(bind_two(&b.room, &b.signer, &seen(&b.disk, &b.pcrs, &driver_log, &driver, &driver_read, None), Some(&driver.record())), Ok(false), "a driver from a disk");
    at_start(&b.pcrs, &w);
    std::fs::write(b.pcrs.join("2"), super::super::hex(&[2; 32])).unwrap();
    assert_eq!(bind_two(&b.room, &b.signer, &s, Some(&w.record())), Ok(false), "a log that does not come to the chip's own PCR 2");
    at_start(&b.pcrs, &w);
    assert_eq!(bind_two(&b.room, &b.signer, &s, None), Ok(false), "the files had changed before the update");
    let recovery = Start { cmdline: "BOOT_IMAGE=/vmlinuz-6.12.9 root=/dev/mapper/trindle ro single", ..seen(&b.disk, &b.pcrs, &log, &w, &read, Some(w.record())) };
    assert_eq!(bind_two(&b.room, &b.signer, &recovery, Some(&w.record())), Ok(false), "a start its files do not make");
    let edited = with(&w.record(), "/boot/grub/grub.cfg", &[3; 32]);
    assert_eq!(bind_two(&b.room, &b.signer, &s, Some(&edited)), Ok(false), "files other than the ones recorded");
    assert_eq!(way::counter(&b.room, place, false).unwrap().1, counter, "nothing written");
    assert_eq!(bind_two(&b.room, &b.signer, &s, Some(&w.record())), Ok(true));
    assert_eq!(way::counter(&b.room, place, false).unwrap().1, counter + 1, "every older approval is useless");
    let all = approvals(&b.json());
    let mut moved: Vec<Vec<(u32, Value)>> = all.iter().map(|(_, _, a)| a.values.clone()).collect();
    moved.sort();
    let mut want = vec![next.clone(), five.clone()];
    want.sort();
    assert_eq!(moved, want);
    assert!(all.iter().all(|(_, _, a)| a.complete() && a.counter == counter + 1));
    assert_eq!(way::matching(&all, &five).len(), 1, "this start opens again");
    assert_eq!(bind_two(&b.room, &b.signer, &s, Some(&w.record())), Ok(false), "nothing left to move");
}

#[test]
fn the_record_of_the_new_files_is_kept_before_any_approval_is_written() {
    let Some(b) = bench("recfirst") else { return };
    let w = World::clean();
    let (log, read) = (at_start(&b.pcrs, &w), |p: &str| w.read(p));
    let was = w.record();
    let new_image = with(&was, IMAGE, &[9; 32]);
    let s = seen(&b.disk, &b.pcrs, &log, &w, &read, Some(was.clone()));
    let at = b.room.file("record");
    assert!(after_update(&b.room, "/nonexistent/disk", &b.signer, true, &was, &new_image, &s, &at).is_err(), "the approvals cannot be written");
    assert_eq!(boot_record::load(&at), Some(new_image));
    let unchanged = b.room.file("unchanged");
    assert_eq!(after_update(&b.room, &b.disk, &b.signer, false, &was, &was, &s, &unchanged), Ok(Next::Changed));
    assert!(boot_record::load(&unchanged).is_none(), "files that had changed before the update are never recorded");
}

#[test]
fn a_changed_firmware_is_approved_only_with_the_disk_password() {
    let Some(b) = bench("firmware") else { return };
    firmware_approved(&b, &World::clean());
    let posing = World::clean().with_firmware_driver([5; 32]);
    let (log, read) = (at_start(&b.pcrs, &posing), |p: &str| posing.read(p));
    let s = seen(&b.disk, &b.pcrs, &log, &posing, &read, Some(posing.record()));
    assert_eq!(started(&b.room, &b.signer, &s), Ok(Started::Firmware), "a driver that says it is the firmware's own");
    let image = with(&posing.record(), IMAGE, &[6; 32]);
    let at = b.room.file("record");
    assert_eq!(after_update(&b.room, &b.disk, &b.signer, true, &posing.record(), &image, &s, &at), Ok(Next::Asks), "nor ahead at an update");
    assert!(approvable(&s), "Use the chip again approves it with the disk password");
    way::write_approvals(&b.room, &b.disk, &b.signer, &[now_after_cap(&b.pcrs, &log).unwrap()]).unwrap();
    let later = World::with_words(&format!("{WORDS} vt.global_cursor_default=0")).with_firmware_driver([5; 32]);
    let (log, read) = (at_start(&b.pcrs, &later), |p: &str| later.read(p));
    assert_eq!(started(&b.room, &b.signer, &seen(&b.disk, &b.pcrs, &log, &later, &read, Some(later.record()))), Ok(Started::Approved), "that firmware, approved");
    let menu = World::clean().with_program_before_handover([4; 32]);
    let (log, read) = (at_start(&b.pcrs, &menu), |p: &str| menu.read(p));
    let s = seen(&b.disk, &b.pcrs, &log, &menu, &read, Some(menu.record()));
    assert_eq!(started(&b.room, &b.signer, &s), Ok(Started::Firmware), "a program before the firmware handed over that none approved");
    assert_eq!(started(&b.room, &b.signer, &Start { firmware: vec![[4; 32]], ..s }), Ok(Started::Approved), "the one kept at the last approved start");
}

#[test]
fn a_secure_boot_key_change_is_told_apart_and_never_approved_by_itself() {
    let Some(b) = bench("keys") else { return };
    let clean = World::clean();
    firmware_approved(&b, &clean);
    let check = |w: &World, kept: Option<Seven>| {
        let (log, read) = (at_start(&b.pcrs, w), |p: &str| w.read(p));
        let s = Start { secure_boot: kept.clone(), ..seen(&b.disk, &b.pcrs, &log, w, &read, Some(w.record())) };
        (unapprovable(&s), started(&b.room, &b.signer, &s))
    };
    let db = World::clean().event(|e| e.0 == 7 && e.3.ends_with(b"db"), setting("db", b"db and the 2023 key"));
    let kek = World::clean().event(|e| e.0 == 7 && e.3.ends_with(b"kek"), setting("KEK", b"kek and the 2023 key"));
    let off = World::clean().event(|e| e.0 == 7 && e.3.ends_with(&[1]), setting("SecureBoot", &[0]));
    let on = Some(clean.seven());
    for (w, why) in [(&db, "db"), (&kek, "KEK")] {
        assert_eq!(check(w, on.clone()), (Some(Why::SecureBoot), Ok(Started::Not(Why::SecureBoot))), "another {why}");
    }
    assert_eq!(check(&off, on.clone()).0, Some(Why::SecureBootOff), "kept on, now off");
    assert_eq!(check(&off, None).0, Some(Why::SecureBootOff), "nothing kept, off");
    assert_eq!(check(&clean, Some(off.seven())).0, Some(Why::SecureBoot), "kept off, now on: a key change");
    let both = db.clone().with_firmware_driver([5; 32]);
    assert_eq!(check(&both, on).1, Ok(Started::KeysAndFirmware), "keys and firmware at the same start: one word");
}

#[test]
fn the_firmware_s_programs_are_kept_at_an_approved_start_and_read_back() {
    let dir = crate::common::files::private_temp("firmware-kept").unwrap();
    let w = World::clean().with_program_before_handover([4; 32]);
    let (log, read) = (at_start(&dir.join("pcrs"), &w), |p: &str| w.read(p));
    keep_approved(&seen("", &dir.join("pcrs"), &log, &w, &read, None), &dir.join("seven"), &dir.join("firmware")).unwrap();
    assert_eq!(firmware_from_text(&std::fs::read_to_string(dir.join("firmware")).unwrap()), vec![[4; 32]]);
    assert!(firmware_from_text("zz\n").is_empty() && firmware_from_text("").is_empty(), "nothing sound kept");
    let _ = std::fs::remove_dir_all(&dir);
}

fn firmware_approved(b: &Bench, w: &World) {
    let earlier: Vec<(u32, Value)> = w.values().into_iter().map(|(p, v)| (p, if p == 7 || p == 9 { [p as u8; 32] } else { v })).collect();
    way::write_approvals(&b.room, &b.disk, &b.signer, &[earlier]).unwrap();
}

fn at_start(pcrs: &Path, w: &World) -> Vec<u8> {
    w.pcrs(pcrs);
    w.log()
}

fn with(record: &Record, path: &str, hash: &[u8; 32]) -> Record {
    let mut changed = record.clone();
    changed.insert(path.into(), super::super::hex(hash));
    changed
}

fn foretold(w: &World, new: &[u8; 32]) -> Value {
    let old = w.events.iter().find(|e| e.0 == 9 && e.3.starts_with(b"/initrd")).unwrap().2;
    let events: Vec<_> = w.events.iter().map(|e| if e.0 == 9 && e.2 == old { (e.0, e.1, *new, e.3.clone()) } else { e.clone() }).collect();
    boot_measure::replay(&boot_measure::parse(&boot_measure::tests::log_with(&events)).unwrap(), 9).unwrap()
}

const UUID: &str = "0b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b";

fn key_token(slot: u32, pin: bool) -> serde_json::Value {
    let key = way::Key { sealed: crate::chip_pin::Token { slot, public: vec![1], private: vec![2], primary: vec![3] },
                         signer: "-----BEGIN PUBLIC KEY-----\nAA\n".into(), pin, keep: 0, counter: crate::chip_pin::approve::COUNTER };
    serde_json::from_str(&way::key_json(&key)).unwrap()
}

fn lost_token(pin: bool) -> serde_json::Value {
    let mut t = key_token(2, pin);
    t["keyslots"] = serde_json::json!([]);
    t
}

fn clevis_token() -> serde_json::Value {
    serde_json::json!({"type": "clevis", "keyslots": ["1"], "jwe": {"protected": "eyJjbGV2aXMiOnsicGluIjoidHBtMiJ9fQ"}})
}

fn pin_token() -> serde_json::Value {
    serde_json::from_str(&crate::chip_pin::token_json(&crate::chip_pin::Token { slot: 1, public: vec![1], private: vec![2], primary: vec![3] })).unwrap()
}

fn code_token() -> serde_json::Value {
    let clock = crate::chip_pin::code::Clock { ahead: 0, until: None, after: 0 };
    let sealed = crate::chip_pin::Token { slot: 0, public: vec![1], private: vec![2], primary: vec![3] };
    serde_json::from_str(&crate::chip_pin::code::code_json(&crate::chip_pin::code::Code { sealed, signer: "-----BEGIN PUBLIC KEY-----\nAA\n".into(), clock })).unwrap()
}

fn header(tokens: &[serde_json::Value]) -> crate::luks_chip::Header {
    let tokens: serde_json::Map<String, serde_json::Value> = tokens.iter().enumerate().map(|(i, t)| (i.to_string(), t.clone())).collect();
    crate::luks_chip::Header { uuid: UUID.into(), json: serde_json::json!({"tokens": tokens}).to_string() }
}

#[test]
fn the_kind_comes_from_the_tokens_the_disk_has() {
    let kind = |tokens: &[serde_json::Value]| Kind::of(&header(tokens).json);
    assert_eq!(kind(&[]), None);
    assert_eq!(kind(&[clevis_token()]), Some(Kind::Old));
    assert_eq!(kind(&[key_token(2, false)]), Some(Kind::New));
    assert_eq!(kind(&[key_token(2, true)]), Some(Kind::NewPin));
    assert_eq!(kind(&[pin_token()]), Some(Kind::OldPin));
    assert_eq!(kind(&[clevis_token(), key_token(2, false)]), Some(Kind::New), "once the new key is in, the old one is on its way out");
    assert!(Kind::OldPin.old() && Kind::OldPin.pin() && !Kind::New.old() && !Kind::New.pin());
}

#[test]
fn a_disk_left_with_no_chip_key_is_known_as_lost_with_or_without_a_pin() {
    let kind = |tokens: &[serde_json::Value]| Kind::of(&header(tokens).json);
    assert_eq!(kind(&[lost_token(false)]), Some(Kind::Lost));
    assert_eq!(kind(&[lost_token(true)]), Some(Kind::LostPin));
    assert_eq!(kind(&[lost_token(true), key_token(3, false)]), Some(Kind::New), "a key still there is the chip's way");
    assert_eq!(kind(&[lost_token(false), clevis_token()]), Some(Kind::Old), "the older way still opens it");
    let mut odd = lost_token(true);
    odd.as_object_mut().unwrap().remove("pin");
    assert_eq!(kind(&[odd]), None, "a token of no known kind says nothing");
    assert!(Kind::LostPin.pin() && Kind::LostPin.lost() && !Kind::Lost.pin() && !Kind::Lost.old() && !Kind::New.lost());
}

#[test]
fn a_disk_waits_only_on_the_older_way_with_its_key_alive_and_nothing_kept() {
    let state = |kind, moved, dead| State { uuid: UUID.into(), kind, code: false, moved, dead };
    for kind in [Kind::Old, Kind::OldPin] {
        assert!(state(kind, false, false).waits(), "{kind:?}");
        assert!(!state(kind, true, false).waits() && !state(kind, false, true).waits(), "{kind:?}");
    }
    for kind in [Kind::New, Kind::NewPin, Kind::Lost, Kind::LostPin] {
        assert!(!state(kind, false, false).waits(), "{kind:?}");
    }
}

#[test]
fn the_state_note_is_read_back_as_written_and_nothing_else() {
    let dir = std::env::temp_dir().join(format!("trindle-chip-state-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let note = dir.join("state");
    // SAFETY: reads this process's own user id; cannot fail.
    let me = unsafe { libc::geteuid() };
    for (kind, code, moved) in [(Kind::Old, false, false), (Kind::OldPin, false, true), (Kind::New, true, false), (Kind::NewPin, true, true), (Kind::Lost, false, true), (Kind::LostPin, false, false)] {
        let state = State { uuid: UUID.into(), kind, code, moved, dead: false };
        crate::luks_chip::leave(&note, &state.text());
        assert_eq!(State::read(&note, me), Some(state));
        assert_eq!(State::read(&note, me + 1), None, "another owner's note is not read");
    }
    std::fs::write(&note, format!("{UUID}\nnew-way\n")).unwrap();
    assert_eq!(State::read(&note, me), None, "an unknown kind");
    std::fs::write(&note, "../../etc\nold\n").unwrap();
    assert_eq!(State::read(&note, me), None, "not a UUID");
    std::fs::write(&note, format!("{UUID}\nold\n{}", "code\n".repeat(40))).unwrap();
    assert_eq!(State::read(&note, me), None, "too long");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_state_follows_the_disk_and_the_code_token() {
    let none = Path::new("/nonexistent/moved");
    let plain = State::of(&header(&[key_token(2, true)]), none, None).unwrap();
    assert_eq!(plain, State { uuid: UUID.into(), kind: Kind::NewPin, code: false, moved: false, dead: false });
    assert_eq!(State::of(&header(&[]), none, None), None);
    let coded = State::of(&header(&[key_token(2, true), code_token()]), none, None).unwrap();
    assert!(coded.code && !coded.moved, "the code's token makes the note say so");
}

#[test]
fn the_note_is_left_for_a_disk_the_chip_opens_and_taken_away_for_any_other() {
    let dir = std::env::temp_dir().join(format!("trindle-chip-note-state-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (note, moved) = (dir.join("state"), dir.join("moved"));
    note_state(&note, &header(&[clevis_token()]), &moved, None);
    assert_eq!(std::fs::read_to_string(&note).unwrap(), format!("{UUID}\nold\n"));
    note_state(&note, &header(&[]), &moved, None);
    assert!(!note.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_note_says_an_older_key_is_dead_only_where_it_was_sealed_for_another_pcr_7() {
    let real: serde_json::Value = serde_json::from_str(include_str!("../../tools/test/fixtures/chip/older-clevis-token.json")).unwrap();
    let token = real["tokens"]["0"].clone();
    let sealed_for: Value = crate::chip_pin::from_hex("75677db6f14082d3bfec4d14bdd75c8d72612ef6914ca99cd5a5997b7a21309d").unwrap().try_into().unwrap();
    let none = Path::new("/nonexistent/moved");
    assert!(!State::of(&header(&[token.clone()]), none, Some(&sealed_for)).unwrap().dead, "sealed for PCR 7 as it is");
    let dead = State::of(&header(&[token.clone()]), none, Some(&[9; 32])).unwrap();
    assert!(dead.dead && dead.kind == Kind::Old, "PCR 7 changed since");
    assert_eq!(dead.text(), format!("{UUID}\nold\ndead\n"));
    assert!(!State::of(&header(&[token]), none, None).unwrap().dead, "no PCR 7 to compare");
    assert!(!State::of(&header(&[clevis_token()]), none, Some(&[9; 32])).unwrap().dead, "a policy that cannot be read");
}

#[test]
fn a_moved_disk_with_no_chip_key_left_is_lost() {
    let dir = std::env::temp_dir().join(format!("trindle-chip-moved-lost-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (note, moved) = (dir.join("state"), dir.join("moved"));
    assert_eq!(kind_now(&header(&[]).json, &moved), None, "never moved");
    std::fs::write(&moved, b"").unwrap();
    assert_eq!(kind_now(&header(&[]).json, &moved), Some(Kind::Lost));
    note_state(&note, &header(&[]), &moved, None);
    assert_eq!(std::fs::read_to_string(&note).unwrap(), format!("{UUID}\nlost\n"));
    std::fs::write(&moved, b"pin").unwrap();
    assert_eq!(kind_now(&header(&[]).json, &moved), Some(Kind::LostPin));
    assert_eq!(kind_now(&header(&[key_token(2, false)]).json, &moved), Some(Kind::New));
    let _ = std::fs::remove_dir_all(&dir);
}

fn older(name: &str) -> Option<(SoftChip, Room, String)> {
    let chip = SoftChip::start(name)?;
    let room = chip.room();
    let tool = cryptsetup()?;
    let disk = chip.dir.join("disk");
    std::fs::File::create(&disk).unwrap().set_len(32 << 20).unwrap();
    let disk = disk.to_str().unwrap().to_string();
    let cheap = ["--pbkdf-memory", "32", "--pbkdf-force-iterations", "4", "--pbkdf-parallel", "1"];
    room.tool(&[&[tool, "luksFormat", "--type", "luks2", "--batch-mode", "--key-file=-"][..], &cheap, &[&disk]].concat(), Some(b"pw")).unwrap();
    let (public, private, _) = super::super::seal(&room, b"older key", "2468").unwrap();
    room.put("older", b"older key").unwrap();
    room.tool(&["cryptsetup", "luksAddKey", "--batch-mode", "--key-file=-", "--new-key-slot", "1", "--pbkdf", "pbkdf2",
                "--pbkdf-force-iterations", "1000", &disk, "older"], Some(b"pw")).unwrap();
    let nameless = super::super::token_json(&super::super::Token { slot: 1, public, private, primary: Vec::new() });
    way::import(&room, &disk, &nameless).unwrap();
    Some((chip, room, disk))
}

fn pin_names(disk: &str) -> Vec<Option<Vec<u8>>> {
    let json = crate::luks_chip::read_header(std::fs::File::open(disk).unwrap()).unwrap().json;
    pin_tokens(&json).iter().map(|(_, t)| name_of(t)).collect()
}

fn header_uuid(disk: &str) -> String {
    crate::luks_chip::read_header(std::fs::File::open(disk).unwrap()).unwrap().uuid
}

fn older_opens(room: &Room, disk: &str) -> bool {
    let json = crate::luks_chip::read_header(std::fs::File::open(disk).unwrap()).unwrap().json;
    super::super::token(&json).is_some_and(|t| super::super::unseal(room, &header_uuid(disk), &t, "2468").is_ok_and(|k| k.as_slice() == b"older key"))
}

#[test]
fn the_first_start_records_the_storage_key_and_the_older_way_still_opens() {
    let Some((chip, room, disk)) = older("old-rec") else { return };
    let named = chip.dir.join("boot/storage-key");
    assert_eq!(guard_older(&room, &disk, &named), Ok(Older::Recorded));
    let live = room.primary().unwrap();
    assert_eq!(pin_names(&disk), [Some(live.clone())], "one token, now naming the storage key");
    assert_eq!(recorded(&named), Some(live));
    assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&named).unwrap().permissions()) & 0o777, 0o600);
    assert_eq!(guard_older(&room, &disk, &named), Ok(Older::Same));
    assert!(older_opens(&room, &disk));
    assert_eq!(super::super::counter_name(&room, crate::chip_pin::approve::counter_at(&header_uuid(&disk))), None);
}

#[test]
fn a_token_without_the_recorded_name_ends_the_older_way() {
    let Some((chip, room, disk)) = older("old-cut2") else { return };
    let named = chip.dir.join("boot/storage-key");
    let header = crate::luks_chip::read_header(std::fs::File::open(&disk).unwrap()).unwrap().json;
    let stripped = pin_tokens(&header)[0].1.to_string();
    assert_eq!(guard_older(&room, &disk, &named), Ok(Older::Recorded));
    let (id, _) = pin_tokens(&crate::luks_chip::read_header(std::fs::File::open(&disk).unwrap()).unwrap().json)[0].clone();
    way::remove_token(&room, &disk, id).unwrap();
    way::import(&room, &disk, &stripped).unwrap();
    assert!(older_opens(&room, &disk), "before this start's check the stripped token still opened");
    assert_eq!(guard_older(&room, &disk, &named), Ok(Older::Refused));
    assert!(!older_opens(&room, &disk), "the next start: the password alone");
    assert_eq!(guard_older(&room, &disk, &named), Ok(Older::Refused), "said again at each start until the disk moves");
}

#[test]
fn a_token_naming_another_storage_key_when_first_seen_ends_the_older_way() {
    let Some((chip, room, disk)) = older("old-foreign") else { return };
    let named = chip.dir.join("boot/storage-key");
    let header = crate::luks_chip::read_header(std::fs::File::open(&disk).unwrap()).unwrap().json;
    let (id, mut other) = pin_tokens(&header)[0].clone();
    other["tpm2-primary"] = "000b00ff".into();
    way::remove_token(&room, &disk, id).unwrap();
    way::import(&room, &disk, &other.to_string()).unwrap();
    assert_eq!(guard_older(&room, &disk, &named), Ok(Older::Refused));
    assert!(super::super::moved(&room, &header_uuid(&disk)), "the chip is told the older way is over");
    assert_eq!(recorded(&named), None, "nothing recorded for a name Trindle did not write");
}

#[test]
fn a_power_cut_while_recording_is_finished_by_the_next_start() {
    let Some((chip, room, disk)) = older("old-cut") else { return };
    let named = chip.dir.join("boot/storage-key");
    let live = room.primary().unwrap();
    let header = crate::luks_chip::read_header(std::fs::File::open(&disk).unwrap()).unwrap().json;
    let (_, mut copy) = pin_tokens(&header)[0].clone();
    copy["tpm2-primary"] = super::super::approve::hex(&live).into();
    way::import(&room, &disk, &copy.to_string()).unwrap();
    assert_eq!(pin_names(&disk).len(), 2, "cut after the named copy went in");
    assert_eq!(guard_older(&room, &disk, &named), Ok(Older::Recorded));
    assert_eq!(pin_names(&disk), [Some(live.clone())]);
    std::fs::remove_file(&named).unwrap();
    assert_eq!(guard_older(&room, &disk, &named), Ok(Older::Recorded), "cut after the token, before the record");
    assert_eq!(pin_names(&disk), [Some(live.clone())]);
    assert_eq!(recorded(&named), Some(live));
    assert!(older_opens(&room, &disk));
}

#[test]
fn the_first_start_the_new_key_opened_keeps_the_record_of_the_start_up_files() {
    let dir = crate::common::files::private_temp("chip-first-record").unwrap();
    let at = dir.join("trindle-boot/record");
    let now: Record = [("/boot/vmlinuz".to_string(), "a".repeat(64))].into_iter().collect();
    let start = |record: Option<Record>| Start { device: "", uuid: "", opened: None, pcrs: &dir, log: &[], record, now: now.clone(), cmdline: "", read: &|_| None, secure_boot: None, firmware: Vec::new() };
    first_record(&Started::Approved, &start(None), &at).unwrap();
    assert!(!at.exists(), "a password start is not trusted for it");
    first_record(&Started::Tidied, &start(None), &at).unwrap();
    assert_eq!(boot_record::load(&at), Some(now.clone()));
    let other: Record = [("/boot/vmlinuz".to_string(), "b".repeat(64))].into_iter().collect();
    first_record(&Started::Tidied, &start(Some(other)), &dir.join("second")).unwrap();
    assert!(!dir.join("second").exists(), "a record already kept is never written over here");
}

#[test]
fn a_start_on_the_older_way_makes_the_approving_key_for_the_move() {
    let Some((chip, room, disk)) = older("old-key") else { return };
    let boot = chip.dir.join("boot");
    let (named, expected, record) = (boot.join("storage-key"), boot.join("expected"), boot.join("record"));
    let (key, other) = (boot.join("sign.key"), chip.dir.join("other/sign.key"));
    let moved = boot.join("moved");
    let kept = Kept { named: &named, sign_key: &key, expected: &expected, record: &record, moved: &moved };
    let pcrs = chip.dir.join("pcrs");
    let log = kernel_values(&room, &pcrs, &as_written(&[[1; 32]]), None);
    let plain = chip.dir.join("plain").to_str().unwrap().to_string();
    let on = |device: &str| -> Result<Older, String> {
        let s = Start { device, uuid: "u", opened: None, pcrs: &pcrs, log: &log, record: None, now: Record::new(), cmdline: LINE, read: &|_| None, secure_boot: None, firmware: Vec::new() };
        let k = if device == plain { Kept { sign_key: &other, ..kept } } else { Kept { ..kept } };
        before_move(&room, &s, &k)
    };
    assert_eq!(on(&disk), Ok(Older::Recorded));
    assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&key).unwrap().permissions()) & 0o777, 0o600);
    let made = std::fs::read(&key).unwrap();
    assert_eq!(on(&disk), Ok(Older::Same));
    assert_eq!(std::fs::read(&key).unwrap(), made, "kept, never made again");
    std::fs::File::create(&plain).unwrap().set_len(32 << 20).unwrap();
    room.tool(&["cryptsetup", "luksFormat", "--type", "luks2", "--batch-mode", "--pbkdf", "pbkdf2", "--pbkdf-force-iterations", "1000", "--key-file=-", &plain], Some(b"pw")).unwrap();
    assert_eq!(on(&plain), Ok(Older::Same));
    assert!(!other.exists(), "no chip key: nothing to move");
}

#[test]
fn the_move_may_approve_only_the_start_its_files_make_or_the_one_an_update_worked_out() {
    let Some((chip, room, disk)) = older("old-expect") else { return };
    let boot = chip.dir.join("boot");
    let (named, key, at, record) = (boot.join("storage-key"), boot.join("sign.key"), boot.join("expected"), boot.join("record"));
    let moved = boot.join("moved");
    let kept = Kept { named: &named, sign_key: &key, expected: &at, record: &record, moved: &moved };
    let pcrs = chip.dir.join("pcrs");
    let w = World::clean();
    let (log, read) = (at_start(&pcrs, &w), |p: &str| w.read(p));
    let files = w.record();
    let start = |record: Option<Record>| Start { secure_boot: None, ..seen(&disk, &pcrs, &log, &w, &read, record) };
    let kept_start = || std::fs::read_to_string(&at).ok().and_then(|t| expected(&t));
    before_move(&room, &Start { cmdline: "BOOT_IMAGE=/vmlinuz-6.12.9 root=x ro single", ..start(None) }, &kept).unwrap();
    assert_eq!((kept_start(), boot_record::load(&record)), (None, None), "an edited start line keeps nothing");
    before_move(&room, &start(None), &kept).unwrap();
    let now = now_after_cap(&pcrs, &log).unwrap();
    assert_eq!(kept_start(), Some(now.clone()), "the start its files make, the first seen");
    assert_eq!(boot_record::load(&record), Some(files.clone()));
    let new_kernel = with(&files, KERNEL, &[7; 32]);
    before_move(&room, &Start { now: new_kernel.clone(), ..start(Some(files.clone())) }, &kept).unwrap();
    assert_eq!(kept_start(), None, "files changed outside an update");
    let new_image = with(&files, IMAGE, &[9; 32]);
    let s = start(Some(files.clone()));
    assert_eq!(after_update_older(true, &files, &new_image, &s, &kept), Ok(true));
    assert_eq!(kept_start().unwrap().iter().find(|(p, _)| *p == 9).unwrap().1, foretold(&w, &[9; 32]), "the next start, worked out");
    assert_eq!(boot_record::load(&record), Some(new_image.clone()));
    let foretold_start = kept_start();
    before_move(&room, &Start { now: new_image.clone(), ..start(Some(new_image.clone())) }, &kept).unwrap();
    assert_eq!(kept_start(), foretold_start, "Move pressed before the restart: the start the update worked out stays");
    assert_eq!(after_update_older(true, &new_image, &new_kernel, &s, &kept), Ok(false));
    assert_eq!(kept_start(), None, "a new kernel: the move waits for the start its files make");
    before_move(&room, &start(Some(files.clone())), &kept).unwrap();
    assert_eq!(after_update_older(false, &files, &new_image, &s, &kept), Ok(false));
    assert_eq!(kept_start(), None, "files that had changed before the update");
    assert_eq!(expected("7 00\n"), None);
}

#[test]
fn a_dead_older_key_is_replaced_only_on_the_state_kept_or_the_installer_s_own_trust() {
    let Some((chip, room, disk)) = older("old-dead") else { return };
    let boot = chip.dir.join("boot");
    std::fs::create_dir_all(&boot).unwrap();
    let (named, key, at, record, moved) = (boot.join("storage-key"), boot.join("sign.key"), boot.join("expected"), boot.join("record"), boot.join("moved"));
    let kept = Kept { named: &named, sign_key: &key, expected: &at, record: &record, moved: &moved };
    let pcrs = chip.dir.join("pcrs");
    let clean = World::clean();
    let files = clean.record();
    let check = |w: &World, record: Option<Record>, secure_boot: Option<Seven>| {
        let (log, read) = (at_start(&pcrs, w), |p: &str| w.read(p));
        dead_older(&room, &Start { secure_boot, ..seen(&disk, &pcrs, &log, w, &read, record) }, &kept)
    };
    let mut newer_level = World::clean();
    newer_level.events.push((7, 0x8000_00e0, sha(b"SbatLevel, newer"), b"SbatLevel, newer".to_vec()));
    let dbx = World::clean().event(|e| e.0 == 7 && e.3.ends_with(b"dbx"), setting("dbx", b"dbx with one more revoked"));
    let db = World::clean().event(|e| e.0 == 7 && e.3.ends_with(b"db"), setting("db", b"db and a key of one's own"));
    let off = World::clean().event(|e| e.0 == 7 && e.3.ends_with(&[1]), setting("SecureBoot", &[0]));
    let was = Some(clean.seven());
    assert_eq!(check(&clean, Some(files.clone()), was.clone()), Dead::Approvable, "kept: the state as kept");
    assert_eq!(check(&newer_level, Some(files.clone()), was.clone()), Dead::Approvable, "kept: a newer SBAT level");
    assert_eq!(check(&dbx, Some(files.clone()), was.clone()), Dead::Approvable, "kept: dbx updated");
    assert_eq!(check(&db, Some(files.clone()), was.clone()), Dead::Not(Why::SecureBoot), "kept: another key in db");
    assert_eq!(check(&off, Some(files.clone()), was.clone()), Dead::Not(Why::SecureBootOff), "kept on, now off");
    assert_eq!(check(&clean, Some(files.clone()), None), Dead::Approvable, "nothing kept: the installer's trust");
    assert_eq!(check(&clean, None, None), Dead::Not(Why::Changed), "nothing recorded");
    assert_eq!(check(&clean, Some(with(&files, KERNEL, &[7; 32])), None), Dead::Not(Why::Changed), "files changed");
    let edited = World::with_words(&format!("{WORDS} init=/bin/sh"));
    assert_eq!(check(&edited, Some(edited.record()), None), Dead::Not(Why::Unusual), "another start than the files make");
    assert_eq!(check(&off, Some(files.clone()), None), Dead::Not(Why::SecureBootOff), "nothing kept, Secure Boot off");
    std::fs::write(&moved, b"").unwrap();
    assert_eq!(check(&clean, Some(files.clone()), None), Dead::Moved, "the move noted");
    assert_eq!(check(&clean, Some(files.clone()), was.clone()), Dead::Moved, "the move noted, a state kept");
    std::fs::remove_file(&moved).unwrap();
    way::import(&room, &disk, &key_token(1, false).to_string()).unwrap();
    assert_eq!(check(&clean, Some(files.clone()), None), Dead::Moved, "a key of the chip's way");
    let Some((chip, room, disk)) = older("dead-mark") else { return };
    way::mark_moved(&room, "u").unwrap();
    let pcrs = chip.dir.join("pcrs");
    let (log, read) = (at_start(&pcrs, &clean), |p: &str| clean.read(p));
    let s = Start { secure_boot: None, ..seen(&disk, &pcrs, &log, &clean, &read, Some(files.clone())) };
    assert_eq!(dead_older(&room, &s, &kept), Dead::Moved, "the chip holds the disk's mark");
}

#[test]
fn secure_boot_s_state_is_kept_for_the_older_way_only_while_its_key_is_proven() {
    let dir = crate::common::files::private_temp("older-state").unwrap();
    let (pcrs, seven) = (dir.join("pcrs"), dir.join("secure-boot"));
    std::fs::create_dir_all(&pcrs).unwrap();
    let kept_now = || Seven::from_text(&std::fs::read_to_string(&seven).ok()?);
    let w = World::clean();
    let off = World::clean().event(|e| e.0 == 7 && e.3.ends_with(&[1]), setting("SecureBoot", &[0]));
    let db = World::clean().event(|e| e.0 == 7 && e.3.ends_with(b"db"), setting("db", b"db and a key of one's own"));
    let keep = |w: &World, kept: Option<Seven>, proof: Proof| {
        let (log, read) = (at_start(&pcrs, w), |p: &str| w.read(p));
        let s = Start { secure_boot: kept, ..seen("/nonexistent/disk", &pcrs, &log, w, &read, Some(w.record())) };
        keep_older_state(&s, &seven, || proof).unwrap();
    };
    keep(&w, None, Proof::None);
    assert!(!seven.exists(), "not proven");
    keep(&off, None, Proof::Pin);
    assert!(!seven.exists(), "a PIN proof with Secure Boot off");
    keep(&w, None, Proof::Pin);
    assert_eq!(kept_now(), Some(w.seven()), "a PIN proof, nothing kept, Secure Boot on");
    std::fs::remove_file(&seven).unwrap();
    let (log, read) = (at_start(&pcrs, &w), |p: &str| w.read(p));
    std::fs::write(pcrs.join("9"), super::super::hex(&[0x99; 32])).unwrap();
    let uncapped = Start { secure_boot: None, ..seen("/nonexistent/disk", &pcrs, &log, &w, &read, Some(w.record())) };
    keep_older_state(&uncapped, &seven, || Proof::Key).unwrap();
    assert_eq!(kept_now(), Some(w.seven()), "an older Trindle's start-up image never capped PCR 9: PCR 7 is kept all the same");
    std::fs::write(pcrs.join("7"), super::super::hex(&[0x77; 32])).unwrap();
    std::fs::remove_file(&seven).unwrap();
    keep_older_state(&uncapped, &seven, || Proof::Key).unwrap();
    assert!(!seven.exists(), "a PCR 7 the log does not come to");
    keep(&w, None, Proof::Pin);
    for (other, proof) in [(&off, Proof::Pin), (&db, Proof::Pin), (&off, Proof::None)] {
        keep(other, kept_now(), proof);
        assert_eq!(kept_now(), Some(w.seven()), "a kept state is never replaced by {proof:?}");
    }
    keep(&db, kept_now(), Proof::Key);
    assert_eq!(kept_now(), Some(db.seven()), "the older key itself proves the state it opens under");
    let (log, read) = (at_start(&pcrs, &db), |p: &str| db.read(p));
    let s = Start { secure_boot: kept_now(), ..seen("/nonexistent/disk", &pcrs, &log, &db, &read, Some(db.record())) };
    keep_older_state(&s, &seven, || panic!("proved again for a state already kept")).unwrap();
}

#[test]
fn updates_before_one_restart_keep_the_next_start_for_the_move() {
    let Some((chip, room, disk)) = older("old-twice") else { return };
    let boot = chip.dir.join("boot");
    let (named, key, at, record, moved) = (boot.join("storage-key"), boot.join("sign.key"), boot.join("expected"), boot.join("record"), boot.join("moved"));
    let kept = Kept { named: &named, sign_key: &key, expected: &at, record: &record, moved: &moved };
    let pcrs = chip.dir.join("pcrs");
    let w = World::clean();
    let (log, read) = (at_start(&pcrs, &w), |p: &str| w.read(p));
    let files = w.record();
    let start = |record: Option<Record>| Start { secure_boot: None, ..seen(&disk, &pcrs, &log, &w, &read, record) };
    let kept_start = || std::fs::read_to_string(&at).ok().and_then(|t| expected(&t));
    before_move(&room, &start(Some(files.clone())), &kept).unwrap();
    let first = with(&files, IMAGE, &[9; 32]);
    assert_eq!(after_update_older(true, &files, &first, &start(Some(files.clone())), &kept), Ok(true));
    let foretold_start = kept_start();
    assert_eq!(after_update_older(true, &first, &first, &start(Some(first.clone())), &kept), Ok(true), "an update changing no start-up file");
    assert_eq!(kept_start(), foretold_start, "leaves the start the first worked out");
    let edited = with(&first, "/boot/grub/grub.cfg", &[3; 32]);
    before_move(&room, &Start { now: edited, ..start(Some(first.clone())) }, &kept).unwrap();
    assert_eq!(kept_start(), None, "files changed since the update: the start it worked out is not the next");
    after_update_older(true, &files, &first, &start(Some(files.clone())), &kept).unwrap();
    let second = with(&first, KERNEL, &[7; 32]);
    before_move(&room, &Start { now: first.clone(), ..start(Some(first.clone())) }, &kept).unwrap();
    assert_eq!(after_update_older(true, &first, &second, &start(Some(first.clone())), &kept), Ok(false), "this start is not the first update's to work out from");
    assert_eq!(boot_record::load(&record), Some(second.clone()), "but its files are recorded");
    let w2 = World::clean();
    let (log2, read2) = (at_start(&pcrs, &w2), |p: &str| w2.read(p));
    let restarted = Start { secure_boot: None, ..seen(&disk, &pcrs, &log2, &w2, &read2, Some(w2.record())) };
    before_move(&room, &restarted, &kept).unwrap();
    assert!(kept_start().is_some(), "the start after the restart is kept, so the one after it moves");
    let recovery = "BOOT_IMAGE=/vmlinuz-6.12.9 root=x ro single";
    std::fs::remove_file(&at).unwrap();
    boot_record::save(&files, &record).unwrap();
    let unusual = Start { cmdline: recovery, ..start(Some(files.clone())) };
    assert_eq!(after_update_older(true, &files, &first, &unusual, &kept), Ok(false), "an update during an unusual start");
    assert_eq!(boot_record::load(&record), Some(first.clone()), "recorded all the same");
    let copies = first_beside(&at);
    std::fs::create_dir_all(&copies).unwrap();
    std::fs::write(copies.join("signed"), "").unwrap();
    assert_eq!(after_update_older(false, &first, &first, &start(Some(first.clone())), &kept), Ok(false));
    assert!(!copies.exists(), "files changed before the update: the copies an earlier build left beside the start kept go with it");
}

#[test]
fn an_apt_run_right_behind_does_the_owed_step_first_and_keeps_the_move() {
    let Some((chip, room, disk)) = older("old-behind") else { return };
    let boot = chip.dir.join("boot");
    let (named, key, at, record, moved) = (boot.join("storage-key"), boot.join("sign.key"), boot.join("expected"), boot.join("record"), boot.join("moved"));
    let kept = Kept { named: &named, sign_key: &key, expected: &at, record: &record, moved: &moved };
    let pcrs = chip.dir.join("pcrs");
    let w = World::clean();
    let (log, read) = (at_start(&pcrs, &w), |p: &str| w.read(p));
    let files = w.record();
    let start = |record: Option<Record>, now: Record| Start { secure_boot: None, now, ..seen(&disk, &pcrs, &log, &w, &read, record) };
    let kept_start = || std::fs::read_to_string(&at).ok().and_then(|t| expected(&t));
    let same = |now: &Record| boot_record::load(&record).is_some_and(|was| boot_record::changed(&was, now).is_empty());
    before_move(&room, &start(None, files.clone()), &kept).unwrap();
    let first_same = same(&files);
    assert!(first_same && kept_start().is_some());
    let image = with(&files, IMAGE, &[9; 32]);
    assert!(!same(&image), "the move would be lost");
    assert_eq!(after_update_older(first_same, &files, &image, &start(Some(files.clone()), image.clone()), &kept), Ok(true), "the next start foretold");
    let foretold = kept_start();
    before_move(&room, &start(Some(image.clone()), image.clone()), &kept).unwrap();
    let second_same = same(&image);
    assert!(second_same, "its own step before finds nothing changed");
    assert_eq!(after_update_older(second_same, &image, &image, &start(Some(image.clone()), image.clone()), &kept), Ok(true));
    assert_eq!(boot_record::load(&record), Some(image), "the new image recorded");
    assert_eq!(kept_start(), foretold, "the start foretold is kept");
}

#[test]
fn the_next_start_asking_for_the_password_is_read_from_its_own_note() {
    let dir = crate::common::files::private_temp("password-next").unwrap();
    let note = dir.join("password-next");
    // SAFETY: reads this process's own user id; cannot fail.
    let me = unsafe { libc::geteuid() };
    std::fs::write(&note, "yes\n").unwrap();
    assert!(password_next(&note, me));
    assert!(!password_next(&note, me + 1), "a note someone else left");
    std::fs::remove_file(&note).unwrap();
    assert!(!password_next(&note, me), "nothing said");
}

#[test]
fn an_older_trindle_s_uncapped_start_is_kept_for_the_move() {
    let Some((chip, room, disk)) = older("uncapped") else { return };
    let boot = chip.dir.join("boot");
    let (named, key, at, record, moved) = (boot.join("storage-key"), boot.join("sign.key"), boot.join("expected"), boot.join("record"), boot.join("moved"));
    let kept = Kept { named: &named, sign_key: &key, expected: &at, record: &record, moved: &moved };
    let pcrs = chip.dir.join("pcrs");
    let w = World::clean();
    let log = at_start(&pcrs, &w);
    let raw_nine = w.values().into_iter().find(|(p, _)| *p == 9).unwrap().1;
    std::fs::write(pcrs.join("9"), super::super::hex(&raw_nine)).unwrap();
    let read = |p: &str| w.read(p);
    let start = |record: Option<Record>| Start { secure_boot: None, ..seen(&disk, &pcrs, &log, &w, &read, record) };
    assert_eq!(fits(&start(None), &w.record()), None, "the chip's way holds to the cap");
    before_move(&room, &start(None), &kept).unwrap();
    assert_eq!(boot_record::load(&record), Some(w.record()), "recorded");
    let kept_start = || std::fs::read_to_string(&at).ok().and_then(|t| expected(&t));
    assert_eq!(kept_start().unwrap().iter().find(|(p, _)| *p == 9).unwrap().1, raw_nine, "the start screen's own values");
    let image = with(&w.record(), IMAGE, &[9; 32]);
    assert_eq!(after_update_older(true, &w.record(), &image, &start(Some(w.record())), &kept), Ok(true), "a new start-up image, foretold");
    std::fs::write(pcrs.join("9"), super::super::hex(&[0x99; 32])).unwrap();
    std::fs::remove_file(&at).unwrap();
    boot_record::save(&w.record(), &record).unwrap();
    before_move(&room, &start(Some(w.record())), &kept).unwrap();
    assert_eq!(kept_start(), None, "a PCR 9 neither capped nor the log's own");
}

fn with_older(b: &Bench) {
    b.room.put("old", b"old chip key").unwrap();
    b.room.tool(&["cryptsetup", "luksAddKey", "--batch-mode", "--key-file=-", "--new-key-slot", "5",
                  "--pbkdf", "pbkdf2", "--pbkdf-force-iterations", "1000", &b.disk, "old"], Some(b"pw")).unwrap();
    let _ = std::fs::remove_file(b.room.0.join("old"));
    let mut clevis = clevis_token();
    clevis["keyslots"] = serde_json::json!(["5"]);
    way::import(&b.room, &b.disk, &clevis.to_string()).unwrap();
}

fn older_there(b: &Bench) -> (bool, bool) {
    let json: serde_json::Value = serde_json::from_str(&b.json()).unwrap();
    let slot = json["keyslots"].as_object().unwrap().contains_key("5");
    let token = json["tokens"].as_object().unwrap().values().any(|t| t["type"] == "clevis");
    (slot, token)
}

#[test]
fn a_wipe_that_fails_twice_is_said_and_done_at_the_next_start() {
    let Some(b) = bench("wipe-again") else { return };
    with_older(&b);
    refuse_kills(&b.disk, 2);
    let log = b.start(&[[1; 32]], None);
    let s = Start { device: &b.disk, uuid: "u", opened: None, pcrs: &b.pcrs, log: &log, record: None, now: Record::new(), cmdline: LINE, read: &|_| None, secure_boot: None, firmware: Vec::new() };
    for start in 1..=2 {
        assert_eq!(started(&b.room, &b.signer, &s), Ok(Started::OlderLeft), "start {start}");
        assert_eq!(older_there(&b), (true, true));
    }
    started(&b.room, &b.signer, &s).unwrap();
    assert_eq!(older_there(&b), (false, false), "slot and token both gone");
}

#[test]
fn a_token_left_by_a_wipe_cut_short_goes_at_the_next_start() {
    let Some(b) = bench("wipe-token") else { return };
    with_older(&b);
    b.room.tool(&["cryptsetup", "luksKillSlot", "--batch-mode", &b.disk, "5"], None).unwrap();
    assert_eq!(older_there(&b), (false, true));
    let slot = way::keys(&b.json())[0].1.sealed.slot;
    let log = b.start(&[[1; 32]], None);
    let s = Start { device: &b.disk, uuid: "u", opened: Some(("u".into(), slot)), pcrs: &b.pcrs, log: &log, record: None, now: Record::new(), cmdline: LINE, read: &|_| None, secure_boot: None, firmware: Vec::new() };
    assert_eq!(started(&b.room, &b.signer, &s), Ok(Started::Tidied));
    assert_eq!(older_there(&b), (false, false));
}

fn edited_starts() -> Vec<(World, &'static str)> {
    use super::super::rule::tests::{cmd, read, tagged};
    let w = World::clean();
    let initrd = |e: &Ev| e.3 == b"grub_cmd: initrd /initrd.img-6.12.9\0";
    let mut extra = w.clone().event(initrd, cmd("grub_cmd: initrd /initrd.img-6.12.9 /extra.img"));
    extra.files.insert("/boot/extra.img".into(), b"extra".to_vec());
    extra.events.push(read("/extra.img", b"extra"));
    let mut devicetree = w.clone();
    devicetree.events.push(cmd("grub_cmd: devicetree /dtb"));
    let mut no_image = w.clone();
    no_image.events.retain(|e| !initrd(e) && e.3 != b"/initrd.img-6.12.9\0" && e.1 != 6);
    let mut more = w.clone();
    more.events.push(tagged(0x1234, [0xdd; 32]));
    vec![
        (extra, "the initrd line edited at the menu"),
        (w.clone().event(|e| e.3 == b"/initrd.img-6.12.9\0", read("/initrd.img-6.12.9", b"from elsewhere")), "a start-up image of the same name from elsewhere"),
        (devicetree, "a command added that hands the kernel more"),
        (no_image, "no start-up image measured"),
        (more, "something else measured with the files"),
    ]
}

#[test]
fn only_the_start_trindle_s_files_make_is_approved() {
    let Some(b) = bench("entry") else { return };
    for (w, why) in edited_starts() {
        let (log, read) = (at_start(&b.pcrs, &w), |p: &str| w.read(p));
        let files = World::clean().record();
        let s = Start { now: files.clone(), ..seen(&b.disk, &b.pcrs, &log, &w, &read, Some(files.clone())) };
        assert_eq!(started(&b.room, &b.signer, &s), Ok(Started::Not(Why::Unusual)), "{why}: the files are the recorded ones, so never said to have changed");
        let new_image = with(&files, IMAGE, &[0xee; 32]);
        assert_eq!(after_update(&b.room, &b.disk, &b.signer, true, &files, &new_image, &s, &b.room.file("r")), Ok(Next::Asks), "{why}: nothing approved ahead");
    }
    assert!(approvals(&b.json()).len() == 1, "only the setup's own approval");
    let w = World::clean();
    firmware_approved(&b, &w);
    let (log, read) = (at_start(&b.pcrs, &w), |p: &str| w.read(p));
    std::fs::write(b.pcrs.join("8"), super::super::hex(&[8; 32])).unwrap();
    assert_eq!(started(&b.room, &b.signer, &seen(&b.disk, &b.pcrs, &log, &w, &read, Some(w.record()))), Ok(Started::Not(Why::Unusual)), "a log that does not come to the chip's PCR 8");
    let log = at_start(&b.pcrs, &w);
    assert_eq!(started(&b.room, &b.signer, &seen(&b.disk, &b.pcrs, &log, &w, &read, Some(w.record()))), Ok(Started::Approved), "the start as made, with the kernel's own measures");
}

#[test]
fn the_move_never_keeps_an_edited_start() {
    let Some((chip, room, disk)) = older("old-entry") else { return };
    let boot = chip.dir.join("boot");
    let (named, key, at, record) = (boot.join("storage-key"), boot.join("sign.key"), boot.join("expected"), boot.join("record"));
    let moved = boot.join("moved");
    let kept = Kept { named: &named, sign_key: &key, expected: &at, record: &record, moved: &moved };
    let pcrs = chip.dir.join("pcrs");
    let files = World::clean().record();
    let new_image = with(&files, IMAGE, &[9; 32]);
    for (w, why) in edited_starts() {
        let (log, read) = (at_start(&pcrs, &w), |p: &str| w.read(p));
        let s = Start { now: files.clone(), ..seen(&disk, &pcrs, &log, &w, &read, Some(files.clone())) };
        before_move(&room, &s, &kept).unwrap();
        assert!(!at.exists(), "{why}");
        assert_eq!(after_update_older(true, &files, &new_image, &s, &kept), Ok(false), "{why}: nothing worked out at an update");
        assert!(!at.exists(), "{why}");
    }
}

fn put_back_older(room: &Room, disk: &str) {
    let (public, private, _) = super::super::seal(room, b"older key", "2468").unwrap();
    let _ = std::fs::remove_file(room.0.join("older"));
    room.put("older", b"older key").unwrap();
    room.tool(&["cryptsetup", "luksAddKey", "--batch-mode", "--key-file=-", "--new-key-slot", "1", "--pbkdf", "pbkdf2",
                "--pbkdf-force-iterations", "1000", disk, "older"], Some(b"pw")).unwrap();
    way::import(room, disk, &super::super::token_json(&super::super::Token { slot: 1, public, private, primary: Vec::new() })).unwrap();
}

fn older_keys_there(disk: &str) -> (bool, bool) {
    let json: serde_json::Value = serde_json::from_str(&crate::luks_chip::read_header(std::fs::File::open(disk).unwrap()).unwrap().json).unwrap();
    (json["keyslots"].as_object().unwrap().contains_key("1"), !json["tokens"].as_object().unwrap().is_empty())
}

#[test]
fn a_header_put_back_after_the_move_keeps_nothing_and_loses_its_older_keys() {
    let Some((chip, room, disk)) = older("put-back") else { return };
    let boot = chip.dir.join("boot");
    let (named, key, at, record, note) = (boot.join("storage-key"), boot.join("sign.key"), boot.join("expected"), boot.join("record"), boot.join("moved"));
    let kept = Kept { named: &named, sign_key: &key, expected: &at, record: &record, moved: &note };
    let pcrs = chip.dir.join("pcrs");
    let w = World::clean();
    let (log, read) = (at_start(&pcrs, &w), |p: &str| w.read(p));
    let files = w.record();
    let s = seen(&disk, &pcrs, &log, &w, &read, None);
    before_move(&room, &s, &kept).unwrap();
    assert!(at.exists() && named.exists(), "on the older way this start is kept for the move");
    let uuid = header_uuid(&disk);
    way::mark_moved(&room, &uuid).unwrap();
    before_move(&room, &s, &kept).unwrap();
    assert!(!at.exists() && !named.exists(), "nothing kept once the chip has the mark");
    assert!(note.exists(), "the move is noted in the disk");
    assert_eq!(older_keys_there(&disk), (false, false));
    assert!(room.tool(&["cryptsetup", "open", "--test-passphrase", "--key-file=-", &disk], Some(b"pw")).is_ok(), "the password opens it");
    room.tool(&["tpm2_nvundefine", "-C", "o", &format!("{:#x}", super::super::approve::mark_at(&uuid))], None).unwrap();
    put_back_older(&room, &disk);
    std::fs::write(&at, "stale").unwrap();
    assert!(!super::super::moved(&room, &uuid), "the mark taken away");
    assert_eq!(after_update_older(true, &files, &files, &s, &kept), Ok(false), "nothing worked out at an update");
    assert!(!at.exists());
    std::fs::write(&at, "stale").unwrap();
    before_move(&room, &s, &kept).unwrap();
    assert!(super::super::moved(&room, &uuid), "made again, from the note in the disk");
    assert!(!at.exists());
    assert_eq!(older_keys_there(&disk), (false, false));
    let json = crate::luks_chip::read_header(std::fs::File::open(&disk).unwrap()).unwrap().json;
    assert!(kind_now(&json, &note).is_some_and(Kind::lost), "the chip is offered again");
}
