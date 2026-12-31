//! Tests.

use std::cell::RefCell;

use super::*;
use super::repair::repairing;
use crate::admin::stand_in::StandIn;

const UUID: &str = "0b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b";
const OTHER: &str = "11111111-2222-4333-8444-555555555555";

fn device() -> String {
    format!("/dev/disk/by-uuid/{UUID}")
}

const OLD: &str = r#"{"type":"clevis","keyslots":["1"],"jwe":{"protected":"eyJjbGV2aXMiOnsicGluIjoidHBtMiJ9fQ"}}"#;
const OLD_PIN: &str = r#"{"type":"trindle-tpm2-pin","keyslots":["1"],"tpm2-public":"01","tpm2-private":"02"}"#;

fn header(token: &str, more: &str) -> Vec<u8> {
    let json = format!(r#"{{"keyslots":{{"0":{{}},"1":{{}}{more}}},"tokens":{{"0":{token}}},"segments":{{}}}}"#);
    let size: u64 = 16384;
    let mut disk = vec![0u8; size as usize];
    disk[..6].copy_from_slice(b"LUKS\xba\xbe");
    disk[6..8].copy_from_slice(&2u16.to_be_bytes());
    disk[8..16].copy_from_slice(&size.to_be_bytes());
    disk[168..204].copy_from_slice(UUID.as_bytes());
    disk[4096..4096 + json.len()].copy_from_slice(json.as_bytes());
    disk
}

fn new_way(pin: bool) -> String {
    let key = way::Key { sealed: chip_pin::Token { slot: 1, public: vec![1], private: vec![2], primary: vec![3] },
                         signer: "-----BEGIN PUBLIC KEY-----\nAA\n".into(), pin, keep: 0, counter: chip_pin::approve::COUNTER };
    way::key_json(&key)
}

fn computer(stand: &StandIn, token: &str, kind: Kind) {
    computer_opening(stand, token, kind, 0);
}

fn computer_opening(stand: &StandIn, token: &str, kind: Kind, slot: u32) {
    stand.write(STATE, State { uuid: UUID.into(), kind, code: false, moved: false, dead: false }.text().as_bytes());
    stand.write(CRYPTTAB, format!("root_crypt UUID={UUID} none luks,discard\n").as_bytes());
    stand.write(&device(), &header(token, ""));
    stand.write(&format!("{TPMS}/tpm0/dev"), b"");
    stand.write(CLEVIS, b"");
    stand.prints("cryptsetup open", &format!("Key slot {slot} unlocked.\nCommand successful.\n"));
}

fn state(stand: &StandIn) -> String {
    std::fs::read_to_string(stand.path(STATE)).unwrap()
}

#[derive(Default)]
struct Fake {
    calls: RefCell<Vec<String>>,
    fails: bool,
    wrong_pin: bool,
    edited: bool,
    unkept: Option<Keep>,
    dead: bool,
    undead: Option<Keep>,
    unmarked: bool,
}

impl Fake {
    fn said(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
}

impl Chip for Fake {
    fn setup(&self, device: &str, password: &str, pin: Option<&str>, opened: u32) -> Outcome {
        self.calls.borrow_mut().push(format!("setup {device} {password} {pin:?} {opened}"));
        if self.fails { Err("no".into()) } else { Ok(()) }
    }

    fn approve(&self, device: &str) -> Outcome {
        self.calls.borrow_mut().push(format!("approve {device}"));
        if self.fails { Err("no".into()) } else { Ok(()) }
    }

    fn approvable(&self, _: &str, _: &str) -> Keep {
        match (self.edited, self.unkept) {
            (true, _) => Keep::Changed,
            (false, Some(unkept)) => unkept,
            (false, None) => Keep::Kept,
        }
    }

    fn known(&self, device: &str) -> Outcome {
        self.calls.borrow_mut().push(format!("known {device}"));
        if self.unmarked { Err("no mark".into()) } else { Ok(()) }
    }

    fn keep_for_move(&self, device: &str, _: &str) -> Result<Keep, String> {
        self.calls.borrow_mut().push(format!("keep {device}"));
        Ok(match self.unkept {
            Some(unkept) => unkept,
            None => Keep::Kept,
        })
    }

    fn older_opens(&self, _: &str) -> Option<bool> {
        Some(!self.dead)
    }

    fn approve_dead(&self, device: &str, _: &str) -> Result<Keep, String> {
        self.calls.borrow_mut().push(format!("dead {device}"));
        Ok(match self.undead {
            Some(undead) => undead,
            None => Keep::Kept,
        })
    }

    fn pin_key(&self, _: &Header, pin: &str) -> Result<Zeroizing<Vec<u8>>, String> {
        self.calls.borrow_mut().push(format!("pin_key {pin}"));
        if self.wrong_pin { Err("wrong".into()) } else { Ok(Zeroizing::new(b"abcd".to_vec())) }
    }

    fn code(&self, device: &str, pem: &str, clock: Clock) -> Result<Zeroizing<Vec<u8>>, String> {
        self.calls.borrow_mut().push(format!("code {device} {} {clock:?}", pem.lines().next().expect("a PEM")));
        Ok(Zeroizing::new(b"12345678901234567890".to_vec()))
    }
}

fn input(text: &str) -> &[u8] {
    text.as_bytes()
}

#[test]
fn the_move_of_the_older_way_keeps_this_start_for_the_start_up_image_and_says_so_in_the_note() {
    let stand = StandIn::new("chip-move", |_| Ok(()));
    computer(&stand, OLD, Kind::Old);
    stand.write(REFUSED, format!("{UUID}\n").as_bytes());
    let chip = Fake::default();
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Ok(()));
    assert_eq!(chip.said(), vec![format!("keep {}", device()), format!("known {}", device())], "this start kept, then the mark that the password is known: nothing sealed, no key slot added");
    assert_eq!(state(&stand), format!("{UUID}\nold\nmoved\n"));
    assert!(!stand.path(REFUSED).exists());
    assert!(!stand.ran().iter().any(|c| c.contains("clevis") || c.contains("KillSlot")), "the older way stays until the next start tidies it: {:?}", stand.ran());
}

#[test]
fn a_kept_move_takes_away_the_warning_that_the_next_start_asks_for_the_password() {
    let stand = StandIn::new("chip-move-password-next", |_| Ok(()));
    computer(&stand, OLD, Kind::Old);
    stand.write(PASSWORD_NEXT, b"yes\n");
    stand.write(SAID, b"changed\n");
    assert_eq!(moving(&Fake { unkept: Some(Keep::Restart), ..Fake::default() }, UUID, &mut input("right\n")), Err(t!("admin-chip-restart").to_string()));
    assert!(stand.path(PASSWORD_NEXT).exists(), "nothing kept, the warning stays");
    computer(&stand, OLD, Kind::Old);
    assert_eq!(moving(&Fake::default(), UUID, &mut input("right\n")), Ok(()));
    assert!(!stand.path(PASSWORD_NEXT).exists(), "kept for the next start");
    assert!(stand.path(SAID).exists(), "the other note stays");
}

#[test]
fn a_disk_opened_with_an_older_pin_moves_with_the_password_alone() {
    let stand = StandIn::new("chip-move-pin", |_| Ok(()));
    computer(&stand, OLD_PIN, Kind::OldPin);
    let chip = Fake::default();
    assert_eq!(moving(&chip, UUID, &mut input("right\n246810\n")), Err(t!("admin-chip-pin").to_string()), "its new PIN is asked at the start that moves it");
    assert!(chip.said().is_empty());
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Ok(()));
    assert_eq!(chip.said(), vec![format!("keep {}", device()), format!("known {}", device())]);
    assert_eq!(state(&stand), format!("{UUID}\nold-pin\nmoved\n"));
    computer(&stand, OLD, Kind::Old);
    assert_eq!(moving(&chip, UUID, &mut input("right\n246810\n")), Err(t!("admin-chip-pin").to_string()), "a PIN for a disk without one");
}

#[test]
fn a_dead_older_key_is_replaced_here_where_this_start_may_be_sealed_for() {
    let stand = StandIn::new("chip-move-dead", |_| Ok(()));
    computer(&stand, OLD, Kind::Old);
    let chip = Fake { dead: true, ..Fake::default() };
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Ok(()));
    let said = chip.said();
    assert_eq!(said[0], format!("dead {}", device()));
    assert!(said[1].starts_with(&format!("setup {} right None", device())), "{said:?}");
    assert_eq!(state(&stand), format!("{UUID}\nold\nmoved\n"));
    computer(&stand, OLD_PIN, Kind::OldPin);
    let chip = Fake { dead: true, ..Fake::default() };
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-pin").to_string()), "the new PIN is asked here");
    assert!(chip.said().is_empty());
    assert_eq!(moving(&chip, UUID, &mut input("right\n246810\n")), Ok(()));
    assert!(chip.said()[1].starts_with(&format!("setup {} right Some(\"246810\")", device())), "{:?}", chip.said());
    for (undead, why) in [(Keep::SecureBootOff, t!("admin-chip-secure-boot-off")), (Keep::Header, t!("admin-chip-not-sealed")),
                          (Keep::Changed, t!("admin-chip-start-changed")), (Keep::Unusual, t!("admin-chip-unusual-start"))] {
        computer(&stand, OLD, Kind::Old);
        let chip = Fake { dead: true, undead: Some(undead), ..Fake::default() };
        assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(why.to_string()), "{undead:?}");
        assert_eq!(chip.said(), vec![format!("dead {}", device())], "nothing sealed: {undead:?}");
        assert_eq!(state(&stand), format!("{UUID}\nold\n"), "the card stays as it was");
    }
}

#[test]
fn a_forgotten_password_is_refused_where_the_older_key_is_dead() {
    let stand = StandIn::new("chip-password-dead", |_| Ok(()));
    for (token, kind, typed) in [(OLD, Kind::Old, "brand new password\n"), (OLD_PIN, Kind::OldPin, "123456\nbrand new password\n")] {
        computer(&stand, token, kind);
        let chip = Fake { dead: true, ..Fake::default() };
        assert_eq!(password_set(&chip, UUID, &mut input(typed)), Err(t!("admin-chip-dead-password").to_string()));
        assert!(chip.said().is_empty(), "{kind:?}");
        assert!(stand.ran().is_empty(), "no key slot added or taken away: {:?}", stand.ran());
    }
}

#[test]
fn a_start_the_move_cannot_keep_is_said_with_what_to_do() {
    let stand = StandIn::new("chip-move-unkept", |_| Ok(()));
    for (unkept, why, said) in [(Keep::Restart, t!("admin-chip-restart"), None), (Keep::Changed, t!("admin-chip-start-changed"), Some("changed\n")),
                                (Keep::Header, t!("admin-chip-not-sealed"), Some("header\n")), (Keep::Loads, t!("admin-chip-firmware-loads"), None),
                                (Keep::Unusual, t!("admin-chip-unusual-start"), Some("unusual\n")),
                                (Keep::SecureBootOff, t!("admin-chip-secure-boot-off"), Some("secure-boot-off\n")),
                                (Keep::SecureBoot, t!("admin-chip-secure-boot"), Some("secure-boot\n"))] {
        for (token, kind) in [(OLD, Kind::Old), (OLD_PIN, Kind::OldPin)] {
            computer(&stand, token, kind);
            if stand.path(SAID).exists() {
                std::fs::remove_file(stand.path(SAID)).unwrap();
            }
            let chip = Fake { unkept: Some(unkept), ..Fake::default() };
            assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(why.to_string()), "{unkept:?} {kind:?}");
            let left = stand.path(SAID).exists().then(|| std::fs::read_to_string(stand.path(SAID)).unwrap());
            assert_eq!(left.as_deref(), said, "{unkept:?}");
            assert!(!state(&stand).contains("moved"), "the card stays as it was");
            assert_eq!(chip.said(), vec![format!("keep {}", device())], "nothing sealed, and the disk waits on");
        }
    }
}

#[test]
fn restart_is_said_only_for_a_record_newer_than_this_start() {
    assert_eq!(keep_of(false, false, true, true, false), Keep::Restart, "recorded after this start read its files");
    for _ in 0..2 {
        assert_eq!(keep_of(false, false, true, false, false), Keep::Unusual, "a start that never fits");
        assert_eq!(keep_of(false, false, true, false, true), Keep::Loads, "a driver loaded from a disk");
    }
    assert_eq!(keep_of(false, false, false, true, false), Keep::Changed, "files changed outside an update come first");
    assert_eq!(keep_of(false, true, true, true, true), Keep::Kept);
    assert_eq!(keep_of(true, true, true, true, true), Keep::Header);
}

#[test]
fn a_start_not_the_recorded_one_is_never_approved_by_the_password() {
    let stand = StandIn::new("chip-edited-start", |_| Ok(()));
    let chip = Fake { edited: true, ..Fake::default() };
    let refused = Err(t!("admin-chip-start-changed").to_string());
    computer(&stand, &lost_way(false), Kind::Lost);
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), refused);
    assert_eq!(state(&stand), format!("{UUID}\nlost\n"), "the card stays as it was");
    assert_eq!(std::fs::read_to_string(stand.path(SAID)).unwrap(), "changed\n", "the card offers Repair start-up files beside the move");
    std::fs::remove_file(stand.path(SAID)).unwrap();
    computer(&stand, &new_way(false), Kind::New);
    stand.write(REFUSED, format!("{UUID}\n").as_bytes());
    assert_eq!(resealing(&chip, UUID, &mut input("right\n")), refused);
    assert!(stand.path(REFUSED).exists(), "still refused");
    assert!(chip.said().is_empty(), "nothing sealed or approved: {:?}", chip.said());
}

fn booting(stand: &StandIn) {
    booting_with(stand, &["6.12.9"]);
}

fn booting_with(stand: &StandIn, kernels: &[&str]) {
    stand.write(SAID, b"changed\n");
    stand.write("/proc/cmdline", b"BOOT_IMAGE=/vmlinuz-6.12.9 root=/dev/mapper/trindle ro quiet\n");
    stand.write("/sys/firmware/efi/fw_platform_size", b"64\n");
    for k in kernels {
        stand.write(&format!("/boot/vmlinuz-{k}"), b"kernel");
        stand.write(&format!("/boot/initrd.img-{k}"), b"image");
    }
    stand.write("/boot/grub/grub.cfg", b"menu");
    stand.write("/boot/grub/x86_64-efi/normal.mod", b"module");
    stand.write("/usr/lib/grub/x86_64-efi/normal.mod", b"module");
    stand.write("/boot/efi/EFI/trindle/shimx64.efi", b"shim");
    stand.write("/usr/lib/shim/shimx64.efi.signed", b"shim");
    let packages: Vec<String> = kernels.iter().map(|k| format!("linux-image-{k}")).collect();
    stand.prints("dpkg -S /boot", &format!("{}, trindle: /boot\n", packages.join(", ")));
    stand.prints("dpkg-query -W", "ii  linux-image-6.12.9\nii  trindle\nii  initramfs-tools\nii  grub-common\nrc  grub-pc-bin\nii  shim-signed\nii  shim-helpers-amd64-signed\nii  shim-unsigned\n");
    let kernels: String = kernels.iter().map(|k| ["/boot/vmlinuz-", k, "\n"].concat()).collect();
    stand.prints("dpkg -L", &format!("/.\n/boot\n{kernels}/usr/sbin/update-grub\n/usr/lib/grub/x86_64-efi/normal.mod\n/usr/lib/shim/shimx64.efi.signed\n"));
    boot_entry(stand, 1, "\\EFI\\trindle\\shimx64.efi");
    boot_entry(stand, 2, "\\EFI\\other\\bootx64.efi");
    boot_order(stand, &[1, 2]);
}

const GLOBAL: &str = "8be4df61-93ca-11d2-aa0d-00e098032b8c";

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

fn file_path(path: &str) -> Vec<u8> {
    let file = utf16(path);
    [&[4u8, 4][..], &((4 + file.len()) as u16).to_le_bytes(), &file].concat()
}

fn load_option(stand: &StandIn, kind: &str, number: u16, device: &[u8]) {
    let device = [device, &[0x7f, 0xff, 4, 0]].concat();
    let option = [&[7u8, 0, 0, 0][..], &[1, 0, 0, 0], &(device.len() as u16).to_le_bytes(), &utf16("Trindle"), &device].concat();
    stand.write(&format!("/sys/firmware/efi/efivars/{kind}{number:04X}-{GLOBAL}"), &option);
}

fn load_order(stand: &StandIn, kind: &str, order: &[u16]) {
    let bytes = [&[7u8, 0, 0, 0][..], &order.iter().flat_map(|n| n.to_le_bytes()).collect::<Vec<u8>>()].concat();
    stand.write(&format!("/sys/firmware/efi/efivars/{kind}Order-{GLOBAL}"), &bytes);
}

fn boot_entry(stand: &StandIn, number: u16, path: &str) {
    load_option(stand, "Boot", number, &file_path(path));
}

fn boot_order(stand: &StandIn, order: &[u16]) {
    load_order(stand, "Boot", order);
}

fn remade(stand: &StandIn) -> Vec<String> {
    stand.ran().into_iter().filter(|c| ["update-initramfs", "grub-install", "update-grub"].iter().any(|t| c.contains(t))).collect()
}

#[test]
fn start_up_files_are_made_again_only_from_packages_the_database_vouches_for() {
    let stand = StandIn::new("chip-repair", |argv| {
        if argv.contains(&"grub-install") {
            for made in ["core.efi", "grub.efi", "load.cfg"] {
                std::fs::write(crate::admin::stand_in::at(&Path::new("/boot/grub/x86_64-efi").join(made)), b"made").unwrap();
            }
        }
        Ok(())
    });
    booting(&stand);
    stand.write(after::EXPECTED, b"9 00\n");
    let copies = after::first_beside(Path::new(after::EXPECTED));
    stand.write(&format!("{}/signed", copies.display()), b"");
    stand.prints("dpkg --verify linux-image-6.12.9 trindle initramfs-tools grub-common shim-signed shim-helpers-amd64-signed shim-unsigned",
                 "??5?????? c /etc/initramfs-tools/initramfs.conf\nmissing     /usr/share/man\nmissing     /usr/share/man/man8/update-grub.8.gz\n\
                  missing     /usr/share/doc/grub-common/changelog.gz\nmissing     /usr/share/lintian/overrides\n");
    stand.prints("dpkg --verify", "missing     /boot/vmlinuz-6.12.9\n");
    assert_eq!(repairing(), Ok(()));
    let made = remade(&stand);
    assert_eq!(made.len(), 3, "{made:?}");
    assert!(made[0].contains("update-initramfs -u -k all") && made[1].contains("grub-install --target=x86_64-efi") && made[2].contains("update-grub"), "{made:?}");
    assert!(made.iter().all(|c| c.starts_with("timeout ")), "each is limited in time: {made:?}");
    let record = boot_record::load(&stand.path(boot_record::RECORD)).expect("recorded as an update records");
    assert!(record.keys().any(|k| k.ends_with("/boot/vmlinuz-6.12.9")), "{record:?}");
    assert!(!stand.path(SAID).exists(), "the files are mended, so the word of them goes");
    assert!(!stand.path(after::EXPECTED).exists(), "a start an update worked out was for the files before");
    assert!(!stand.path(&copies.to_string_lossy()).exists(), "and so were the copies an earlier build kept beside it");
}

fn repairable(tag: &str, token: &str, kind: Kind) -> StandIn {
    let stand = StandIn::new(tag, |_| Ok(()));
    booting(&stand);
    computer(&stand, token, kind);
    stand.prints("dpkg --verify", "");
    stand
}

#[test]
fn a_repair_on_a_moved_disk_says_beforehand_that_the_next_start_asks() {
    for (pin, kind) in [(false, Kind::New), (true, Kind::NewPin)] {
        for word in [CHANGED, UNUSUAL] {
            let stand = repairable("chip-repair-next", &new_way(pin), kind);
            stand.write(SAID, format!("{word}\n").as_bytes());
            stand.write(REFUSED, format!("{UUID}\n").as_bytes());
            assert_eq!(repairing(), Ok(()));
            assert!(stand.path(PASSWORD_NEXT).exists(), "{kind:?} {word}: the next start asks");
            assert!(!stand.path(SAID).exists() && !stand.path(REFUSED).exists(), "{kind:?} {word}: mended");
        }
    }
}

#[test]
fn a_repair_that_did_not_work_says_nothing_of_the_next_start() {
    let fails = std::rc::Rc::new(std::cell::Cell::new(true));
    let failing = fails.clone();
    let stand = StandIn::new("chip-repair-failed", move |argv| if failing.get() && argv[0] == "timeout" { Err("no".into()) } else { Ok(()) });
    booting(&stand);
    computer(&stand, &new_way(false), Kind::New);
    stand.prints("dpkg --verify", "");
    stand.write(REFUSED, format!("{UUID}\n").as_bytes());
    let untold = || !stand.path(PASSWORD_NEXT).exists() && stand.path(SAID).exists() && stand.path(REFUSED).exists();
    stand.write("/proc/cmdline", b"BOOT_IMAGE=/vmlinuz-6.12.9 root=x ro trindle.snapshot=12\n");
    assert_eq!(repairing(), Err(t!("admin-chip-repair-snapshot").to_string()));
    assert!(untold(), "refused");
    stand.write("/proc/cmdline", b"BOOT_IMAGE=/vmlinuz-6.12.9 root=/dev/mapper/trindle ro quiet\n");
    assert_eq!(repairing(), Err("no".to_string()));
    assert!(untold(), "a tool failed");
    fails.set(false);
    assert_eq!(repairing(), Ok(()));
    assert!(stand.path(PASSWORD_NEXT).exists() && !stand.path(SAID).exists() && !stand.path(REFUSED).exists(), "worked");
}

fn older_repairable(tag: &str, marked: bool, live: bool) -> StandIn {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../tools/test/fixtures/chip/older-clevis-token.json")).unwrap();
    let mark = if marked { format!(r#","1":{{"type":"{}","keyslots":[],"uuid":"{UUID}"}}"#, way::KNOWN_TOKEN) } else { String::new() };
    let stand = repairable(tag, &format!("{}{mark}", fixture["tokens"]["0"]), Kind::Old);
    let sealed_for = "75677db6f14082d3bfec4d14bdd75c8d72612ef6914ca99cd5a5997b7a21309d";
    let seven = if live { sealed_for.to_string() } else { "00".repeat(32) };
    stand.write(&format!("{}/7", boot_measure::PCR_DIR), seven.as_bytes());
    stand
}

#[test]
fn a_repair_on_a_marked_older_disk_says_beforehand_that_the_next_start_asks() {
    let stand = older_repairable("chip-repair-marked", true, true);
    stand.write(REFUSED, format!("{UUID}\n").as_bytes());
    assert_eq!(repairing(), Ok(()));
    assert!(stand.path(PASSWORD_NEXT).exists(), "the next start asks");
    assert!(!stand.path(SAID).exists() && !stand.path(REFUSED).exists(), "mended");
    let notes = [STATE, REFUSED, SAID, PASSWORD_NEXT].map(|n| stand.path(n));
    let card = crate::settings::said_from_notes([&notes[0], &notes[1], &notes[2], &notes[3]], owner());
    assert!(card.contains(t!("settings-hardware-chip-password-next")) && !card.contains(t!("settings-hardware-chip-repair")), "{card}");
}

#[test]
fn a_repair_leaves_no_note_on_an_older_disk_that_waits_or_whose_key_is_dead() {
    for (marked, live) in [(false, true), (false, false), (true, false)] {
        let stand = older_repairable("chip-repair-older-quiet", marked, live);
        assert_eq!(repairing(), Ok(()));
        assert!(!stand.path(PASSWORD_NEXT).exists(), "marked {marked}, live {live}");
        assert!(!stand.path(SAID).exists(), "marked {marked}, live {live}");
    }
}

#[test]
fn a_repair_leaves_no_note_where_the_next_start_is_as_before() {
    let lost = lost_way(false);
    let none = r#"{"type":"other","keyslots":[]}"#;
    for (token, kind, encrypted) in [(OLD, Kind::Old, true), (OLD_PIN, Kind::OldPin, true), (lost.as_str(), Kind::Lost, true), (none, Kind::New, true), (none, Kind::New, false)] {
        let stand = repairable("chip-repair-older", token, kind);
        if token == none {
            std::fs::remove_file(stand.path(STATE)).unwrap();
        }
        if !encrypted {
            std::fs::remove_file(stand.path(CRYPTTAB)).unwrap();
        }
        assert_eq!(repairing(), Ok(()));
        assert!(!stand.path(PASSWORD_NEXT).exists(), "{token}");
        assert!(!stand.path(SAID).exists(), "{token}");
    }
}

#[test]
fn the_card_after_a_repair_says_the_next_start_asks_and_still_says_a_later_change() {
    let stand = repairable("chip-repair-card", &new_way(false), Kind::New);
    let notes = [STATE, REFUSED, SAID, PASSWORD_NEXT].map(|n| stand.path(n));
    let card = || crate::settings::said_from_notes([&notes[0], &notes[1], &notes[2], &notes[3]], owner());
    let has = |card: &str| [t!("settings-hardware-chip-password-next"), t!("settings-hardware-chip-changed"), t!("settings-hardware-chip-repair")].map(|w| card.contains(w));
    let ordinary = card();
    assert_eq!(has(&ordinary), [false, true, true], "no repair yet: {ordinary}");
    assert_eq!(repairing(), Ok(()));
    let repaired = card();
    assert_eq!(has(&repaired), [true, false, false], "{repaired}");
    assert!(!repaired.contains(t!("settings-hardware-chip-again")), "{repaired}");
    stand.write(SAID, format!("{CHANGED}\n").as_bytes());
    let again = card();
    assert_eq!(has(&again), [false, true, true], "changed again: {again}");
}

#[test]
fn each_installed_kernel_s_start_up_image_is_vouched_for() {
    let stand = StandIn::new("chip-repair-two", |_| Ok(()));
    booting_with(&stand, &["6.12.9", "6.12.10"]);
    stand.prints("dpkg --verify", "");
    assert_eq!(repairing(), Ok(()));
}

#[test]
fn without_uefi_the_boot_loader_goes_to_the_disk_holding_boot() {
    let stand = StandIn::new("chip-repair-bios", |_| Ok(()));
    booting(&stand);
    std::fs::remove_dir_all(stand.path("/sys/firmware/efi")).unwrap();
    std::fs::rename(stand.path("/boot/grub/x86_64-efi"), stand.path("/boot/grub/i386-pc")).unwrap();
    stand.prints("dpkg --verify", "");
    stand.prints("findmnt -no SOURCE /boot", "/dev/vda2\n");
    stand.prints("lsblk -ndo PKNAME /dev/vda2", "vda\n");
    assert_eq!(repairing(), Ok(()));
    assert!(remade(&stand)[1].ends_with("grub-install --target=i386-pc --recheck /dev/vda"), "{:?}", remade(&stand));
}

#[test]
fn a_start_up_file_the_database_does_not_vouch_for_stops_the_repair() {
    let no_record = |s: &StandIn| s.write("/boot/initrd.img-6.6.6", b"image");
    let elsewhere = |s: &StandIn| s.write("/boot/vmlinuz-6.6.6", b"kernel");
    let unpackaged = |s: &StandIn| {
        s.write("/boot/vmlinuz-6.6.6", b"kernel");
        s.write("/boot/initrd.img-6.6.6", b"image");
    };
    let kernelless = |s: &StandIn| s.write("/boot/initrd.img-6.6.7", b"image");
    let linked = |s: &StandIn| {
        std::fs::remove_file(s.path("/boot/vmlinuz-6.12.9")).unwrap();
        std::os::unix::fs::symlink("/elsewhere", s.path("/boot/vmlinuz-6.12.9")).unwrap();
    };
    let none = |_: &StandIn| {};
    let cases: [(&str, &dyn Fn(&StandIn)); 10] = [("??5??????   /boot/vmlinuz-6.12.9\n", &none), ("missing  c /boot/grub/themes/trindle/theme.txt\n", &none),
                                                  ("missing     /usr/share/initramfs-tools/hooks/cryptroot\n", &none),
                                                  ("missing     /usr/share/manifest/grub.cfg\n", &none), ("??5??????   /usr/share/doc/grub-common/TODO\n", &none),
                                                  ("", &elsewhere), ("", &no_record), ("", &unpackaged), ("", &kernelless), ("", &linked)];
    for (verify, extra) in cases {
        let stand = StandIn::new("chip-repair-unsafe", |_| Ok(()));
        booting(&stand);
        stand.prints("dpkg --verify", verify);
        extra(&stand);
        assert_eq!(repairing(), Err(t!("admin-chip-repair-unsafe").to_string()), "{verify}");
        assert!(remade(&stand).is_empty(), "{verify}");
        assert!(!stand.path(boot_record::RECORD).exists(), "{verify}");
    }
    let stand = StandIn::new("chip-repair-snapshot", |_| Ok(()));
    booting(&stand);
    stand.write("/proc/cmdline", b"BOOT_IMAGE=/vmlinuz-6.12.9 root=x ro trindle.snapshot=12\n");
    assert_eq!(repairing(), Err(t!("admin-chip-repair-snapshot").to_string()));
    assert!(remade(&stand).is_empty());
}

#[test]
fn files_nothing_makes_are_removed_before_the_start_up_files_are_made() {
    let stand = StandIn::new("chip-repair-planted", |argv| {
        if argv.last() == Some(&"create") {
            let mut empty = b"# GRUB Environment Block\n# WARNING: Do not edit this file by tools other than grub-editenv!!!\n".to_vec();
            empty.resize(1024, b'#');
            std::fs::write(crate::admin::stand_in::at(Path::new("/boot/grub/grubenv")), empty).unwrap();
        }
        Ok(())
    });
    booting(&stand);
    stand.prints("dpkg --verify", "");
    let planted = ["/boot/grub/grubenv", "/boot/grub/x86_64-efi/x/x86_64-efi/normal.mod", "/boot/grub/custom.cfg", "/boot/grub/unicode.pf2",
                   "/boot/grub/x86_64-efi/x86_64-efi", "/boot/efi/EFI/trindle/grubx64.efi.old", "/boot/grub/locale/x/y.mo"];
    for file in planted {
        stand.write(file, b"of one's own");
    }
    assert_eq!(repairing(), Ok(()));
    for file in &planted[1..] {
        assert!(!stand.path(file).exists(), "{file}");
    }
    assert!(std::fs::read(stand.path("/boot/grub/grubenv")).unwrap().starts_with(b"# GRUB Environment Block\n# WARNING"), "made again empty");
    assert!(stand.path("/boot/grub/x86_64-efi/normal.mod").exists() && stand.path("/boot/efi/EFI/trindle/shimx64.efi").exists(), "the packages' own stay");
    let ran = stand.ran();
    let made = ran.iter().position(|c| c.contains("grub-editenv") && c.ends_with("/boot/grub/grubenv create")).expect("the settings file made again empty");
    assert!(made < ran.iter().position(|c| c.contains("grub-install")).unwrap(), "{ran:?}");
}

#[test]
fn a_module_that_is_not_the_package_s_after_making_stops_the_repair() {
    let stand = StandIn::new("chip-repair-module", |_| Ok(()));
    booting(&stand);
    stand.prints("dpkg --verify", "");
    stand.write("/boot/grub/x86_64-efi/normal.mod", b"another module");
    assert_eq!(repairing(), Err(t!("admin-chip-repair-unsafe").to_string()));
    assert!(!stand.path(boot_record::RECORD).exists());
}

#[test]
fn a_fallback_loader_not_trindle_s_stops_the_repair() {
    let stand = StandIn::new("chip-repair-fallback", |argv| {
        if argv.contains(&"--removable") {
            std::fs::write(crate::admin::stand_in::at(Path::new("/boot/efi/EFI/BOOT/BOOTX64.EFI")), b"shim").unwrap();
        }
        Ok(())
    });
    booting(&stand);
    stand.prints("dpkg --verify", "");
    stand.write("/boot/efi/EFI/Microsoft/Boot/bootmgfw.efi", b"theirs");
    stand.write("/boot/efi/EFI/BOOT/BOOTX64.EFI", b"theirs");
    stand.write("/boot/grub/grubenv", b"of one's own");
    assert_eq!(repairing(), Err(t!("admin-chip-repair-fallback").to_string()));
    assert!(stand.ran().is_empty() && stand.path("/boot/grub/grubenv").exists(), "nothing done");
    stand.write("/boot/efi/EFI/BOOT/BOOTX64.EFI", b"shim");
    assert_eq!(repairing(), Ok(()), "a copy of the installed shim is kept");
    std::fs::remove_dir_all(stand.path("/boot/efi/EFI/Microsoft")).unwrap();
    stand.write("/boot/efi/EFI/BOOT/BOOTX64.EFI", b"theirs");
    stand.write("/boot/efi/EFI/BOOT/extra.efi", b"theirs");
    assert_eq!(repairing(), Ok(()), "the fallback folder is Trindle's own: made again");
    assert!(!stand.path("/boot/efi/EFI/BOOT/extra.efi").exists());
    assert!(stand.ran().iter().any(|c| c.contains("grub-install") && c.contains("--removable")));
}

#[test]
fn a_firmware_starting_another_system_first_stops_the_repair() {
    let other = t!("admin-chip-repair-other-first").to_string();
    let cases: [(&str, &dyn Fn(&StandIn)); 4] = [
        ("another first", &|s| boot_order(s, &[2, 1])),
        ("no order", &|s| std::fs::remove_file(s.path(&format!("/sys/firmware/efi/efivars/BootOrder-{GLOBAL}"))).unwrap()),
        ("Trindle's folder, another file", &|s| boot_entry(s, 1, "\\EFI\\trindle\\mmx64.efi")),
        ("the fallback, not Trindle's", &|s| boot_entry(s, 1, "\\EFI\\BOOT\\BOOTX64.EFI")),
    ];
    for (why, change) in cases {
        let stand = StandIn::new("chip-repair-order", |_| Ok(()));
        booting(&stand);
        stand.prints("dpkg --verify", "");
        change(&stand);
        assert_eq!(repairing(), Err(other.clone()), "{why}");
        assert!(stand.ran().is_empty(), "{why}");
    }
}

#[test]
fn a_firmware_loading_anything_from_a_disk_first_stops_the_repair() {
    let loads = t!("admin-chip-repair-firmware-loads").to_string();
    let in_firmware = [&[4u8, 7, 20, 0][..], &[7; 16], &[4, 6, 20, 0], &[6; 16]].concat();
    for kind in ["Driver", "SysPrep"] {
        let stand = StandIn::new("chip-repair-loads", |_| Ok(()));
        booting(&stand);
        stand.prints("dpkg --verify", "");
        load_order(&stand, kind, &[3, 5]);
        assert_eq!(repairing(), Ok(()), "{kind}: named but not there");
        load_option(&stand, kind, 5, &in_firmware);
        assert_eq!(repairing(), Ok(()), "{kind}: inside the firmware");
        for path in ["\\EFI\\other\\driver.efi", "\\EFI\\trindle\\grubx64.efi"] {
            load_option(&stand, kind, 3, &file_path(path));
            let ran = stand.ran().len();
            assert_eq!(repairing(), Err(loads.clone()), "{kind}: {path}");
            assert_eq!(stand.ran().len(), ran, "{kind}: nothing done");
        }
        load_option(&stand, kind, 3, &[1, 2, 3]);
        assert_eq!(repairing(), Err(loads.clone()), "{kind}: a setting that cannot be read");
        stand.write(&format!("/sys/firmware/efi/efivars/{kind}Order-{GLOBAL}"), &[7, 0, 0, 0, 3]);
        assert_eq!(repairing(), Err(loads.clone()), "{kind}: an order that cannot be read");
    }
}

#[test]
fn other_systems_folders_are_left_out_of_the_record() {
    let stand = StandIn::new("chip-repair-others", |_| Ok(()));
    booting(&stand);
    stand.prints("dpkg --verify", "");
    stand.write("/boot/efi/EFI/Microsoft/Boot/bootmgfw.efi", b"theirs");
    stand.write("/boot/efi/EFI/other/driver.efi", b"an old signed driver");
    assert_eq!(repairing(), Ok(()));
    let record = boot_record::load(&stand.path(boot_record::RECORD)).unwrap();
    assert!(record.keys().all(|k| !k.contains("/Microsoft/") && !k.contains("/other/")), "{record:?}");
    assert!(record.keys().any(|k| k.contains("/EFI/trindle/")));
}

fn lost_way(pin: bool) -> String {
    new_way(pin).replace(r#""keyslots":["1"]"#, r#""keyslots":[]"#)
}

#[test]
fn a_disk_with_no_chip_key_left_takes_the_chip_again_with_a_new_pin_where_it_had_one() {
    let stand = StandIn::new("chip-again-lost", |_| Ok(()));
    computer(&stand, &lost_way(false), Kind::Lost);
    let chip = Fake::default();
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Ok(()));
    assert_eq!(chip.said(), vec![format!("setup {} right None 0", device())]);
    assert_eq!(state(&stand), format!("{UUID}\nlost\nmoved\n"));
    computer(&stand, &lost_way(true), Kind::LostPin);
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-pin").to_string()), "a PIN disk takes a new PIN");
    assert_eq!(moving(&chip, UUID, &mut input("right\n246810\n")), Ok(()));
    assert_eq!(chip.said().last().unwrap(), &format!("setup {} right Some(\"246810\") 0", device()));
    assert_eq!(state(&stand), format!("{UUID}\nlost-pin\nmoved\n"));
    computer(&stand, &lost_way(false), Kind::Lost);
    assert_eq!(password_set(&chip, UUID, &mut input("new-one\nnew-one\n")), Err(t!("admin-chip-not-needed").to_string()), "no chip key to set a password with");
}

#[test]
fn a_cleaned_header_of_a_moved_disk_takes_the_chip_again() {
    let stand = StandIn::new("chip-again-cleaned", |_| Ok(()));
    computer(&stand, r#"{"type":"other","keyslots":[]}"#, Kind::LostPin);
    let chip = Fake::default();
    assert_eq!(moving(&chip, UUID, &mut input("right\n246810\n")), Err(t!("admin-chip-not-needed").to_string()), "never moved");
    stand.write(after::MOVED_NOTE, b"pin");
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-pin").to_string()));
    assert_eq!(moving(&chip, UUID, &mut input("right\n246810\n")), Ok(()));
    assert_eq!(state(&stand), format!("{UUID}\nlost-pin\nmoved\n"));
}

#[test]
fn a_move_that_failed_leaves_the_note_and_says_the_chip_was_not_set_up() {
    let stand = StandIn::new("chip-move-fails", |_| Ok(()));
    computer(&stand, &lost_way(false), Kind::Lost);
    let chip = Fake { fails: true, ..Fake::default() };
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-not-sealed").to_string()));
    assert_eq!(state(&stand), format!("{UUID}\nlost\n"));
}

#[test]
fn wrong_passwords_are_counted_and_then_made_to_wait() {
    let stand = StandIn::new("chip-wrong", |argv| if argv[0] == "cryptsetup" { Err("exit 2".into()) } else { Ok(()) });
    computer(&stand, OLD, Kind::Old);
    let chip = Fake::default();
    for _ in 0..FREE_TRIES {
        assert_eq!(moving(&chip, UUID, &mut input("wrong\n")), Err(t!("admin-chip-wrong-password").to_string()));
    }
    assert_eq!(moving(&chip, UUID, &mut input("wrong\n")), Err(t!("admin-chip-wait").to_string()));
    assert!(chip.said().is_empty(), "nothing is sealed on a wrong password");
}

#[test]
fn a_right_password_clears_the_count_of_wrong_ones() {
    let wrong = std::rc::Rc::new(std::cell::Cell::new(true));
    let said = wrong.clone();
    let stand = StandIn::new("chip-wrong-cleared", move |argv| if argv[0] == "cryptsetup" && said.get() { Err("exit 2".into()) } else { Ok(()) });
    computer(&stand, OLD, Kind::Old);
    let chip = Fake::default();
    for _ in 0..FREE_TRIES - 1 {
        assert_eq!(moving(&chip, UUID, &mut input("wrong\n")), Err(t!("admin-chip-wrong-password").to_string()));
    }
    wrong.set(false);
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Ok(()));
    computer(&stand, OLD, Kind::Old);
    wrong.set(true);
    for _ in 0..FREE_TRIES {
        assert_eq!(moving(&chip, UUID, &mut input("wrong\n")), Err(t!("admin-chip-wrong-password").to_string()), "the earlier wrong ones are forgotten");
    }
}

#[test]
fn a_second_press_while_the_first_works_is_told_so() {
    let stand = StandIn::new("chip-busy", |_| Ok(()));
    computer(&stand, OLD, Kind::Old);
    let chip = Fake::default();
    let _first = hold().unwrap();
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-busy").to_string()));
    assert!(chip.said().is_empty());
}

#[test]
fn only_the_disk_the_state_names_and_crypttab_lists_is_touched() {
    let stand = StandIn::new("chip-which", |_| Ok(()));
    let chip = Fake::default();
    stand.write("/run/other", b"");
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-restart").to_string()), "no note at all: no start of this version yet");
    stand.write(STATE, b"not a note\n");
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-not-needed").to_string()), "a note that names no disk");
    computer(&stand, OLD, Kind::Old);
    assert_eq!(moving(&chip, OTHER, &mut input("right\n")), Err(t!("admin-chip-changed").to_string()), "not the noted disk");
    stand.write(CRYPTTAB, format!("root_crypt UUID={OTHER} none luks\n").as_bytes());
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-changed").to_string()), "not in crypttab");
    computer(&stand, &new_way(false), Kind::New);
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-not-needed").to_string()), "already on the chip's way");
    computer(&stand, OLD, Kind::Old);
    stand.write(STATE, State { uuid: OTHER.into(), kind: Kind::Old, code: false, moved: false, dead: false }.text().as_bytes());
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-changed").to_string()), "the note names another disk");
    computer(&stand, OLD, Kind::Old);
    let mut other = header(OLD, "");
    other[168..204].copy_from_slice(OTHER.as_bytes());
    stand.write(&device(), &other);
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-changed").to_string()), "the disk there is another one");
    computer(&stand, OLD, Kind::Old);
    std::fs::remove_dir_all(stand.path(TPMS)).unwrap();
    assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-none").to_string()));
    assert!(stand.ran().is_empty() && chip.said().is_empty(), "{:?}", stand.ran());
}

#[test]
fn a_new_password_is_proved_before_the_old_one_goes_and_the_move_follows() {
    let stand = StandIn::new("chip-new-password", |_| Ok(()));
    computer_opening(&stand, OLD, Kind::Old, 2);
    let chip = Fake::default();
    assert_eq!(password_set(&chip, UUID, &mut input("fresh start\n")), Ok(()));
    let ran = stand.ran();
    let at = |what: &str| ran.iter().position(|c| c.contains(what)).expect("the step ran");
    assert!(at("clevis luks pass") < at("--test-passphrase") && at("--test-passphrase") < at("luksKillSlot"), "{ran:?}");
    assert!(ran[at("luksKillSlot")].ends_with(" 0"), "the old password's slot, never the chip's: {ran:?}");
    assert_eq!(chip.said(), vec![format!("keep {}", device()), format!("known {}", device())], "kept for the move, then known, nothing sealed");
    assert_eq!(state(&stand), format!("{UUID}\nold\nmoved\n"));
    computer_opening(&stand, OLD, Kind::Old, 2);
    let unkept = Fake { unkept: Some(Keep::Restart), ..Fake::default() };
    assert_eq!(password_set(&unkept, UUID, &mut input("fresh start\n")), Ok(()), "the new password is set and said as set");
    assert_eq!(state(&stand), format!("{UUID}\nold\n"), "the move left to a later start");
}

#[test]
fn the_mark_is_asked_for_only_once_the_password_has_opened_a_slot_and_the_start_is_kept() {
    let stand = StandIn::new("chip-known", |_| Ok(()));
    computer(&stand, OLD, Kind::Old);
    let unmarked = Fake { unmarked: true, ..Fake::default() };
    assert_eq!(moving(&unmarked, UUID, &mut input("right\n")), Err(t!("admin-chip-not-sealed").to_string()), "said in the card's own words");
    assert_eq!(unmarked.said(), vec![format!("keep {}", device()), format!("known {}", device())]);
    assert_eq!(state(&stand), format!("{UUID}\nold\n"), "the card stays as it was");
    let again = Fake::default();
    assert_eq!(moving(&again, UUID, &mut input("right\n")), Ok(()), "Move pressed again works once the header takes the mark");
    assert_eq!(again.said(), vec![format!("keep {}", device()), format!("known {}", device())]);
    assert_eq!(state(&stand), format!("{UUID}\nold\nmoved\n"));
    computer(&stand, OLD, Kind::Old);
    let unkept = Fake { unkept: Some(Keep::Changed), ..Fake::default() };
    assert_eq!(moving(&unkept, UUID, &mut input("right\n")), Err(t!("admin-chip-start-changed").to_string()));
    assert_eq!(unkept.said(), vec![format!("keep {}", device())], "a start that cannot be kept leaves the disk waiting");
    let stand = StandIn::new("chip-known-sealed", |_| Ok(()));
    for (token, kind, chip) in [(lost_way(false), Kind::Lost, Fake::default()), (OLD.to_string(), Kind::Old, Fake { dead: true, ..Fake::default() })] {
        computer(&stand, &token, kind);
        assert_eq!(moving(&chip, UUID, &mut input("right\n")), Ok(()), "{kind:?}");
        assert!(!chip.said().iter().any(|c| c.starts_with("known")), "{kind:?}: {:?}", chip.said());
    }
    let wrong = StandIn::new("chip-known-wrong", |argv| if argv[0] == "cryptsetup" { Err("exit 2".into()) } else { Ok(()) });
    computer(&wrong, OLD, Kind::Old);
    let before = std::fs::read(wrong.path(&device())).unwrap();
    let chip = Fake::default();
    assert_eq!(moving(&chip, UUID, &mut input("wrong\n")), Err(t!("admin-chip-wrong-password").to_string()));
    assert!(chip.said().is_empty(), "no start kept and no mark on a wrong password");
    assert!(wrong.ran().iter().all(|c| c.contains("--test-passphrase")), "only the try of the password is run: {:?}", wrong.ran());
    assert_eq!(std::fs::read(wrong.path(&device())).unwrap(), before, "the disk is as it was");
}

#[test]
fn a_new_password_set_at_a_start_that_cannot_be_kept_leaves_the_disk_waiting() {
    let stand = StandIn::new("chip-new-password-unkept", |_| Ok(()));
    for chip in [Fake { unkept: Some(Keep::Changed), ..Fake::default() }, Fake { unmarked: true, ..Fake::default() }] {
        computer_opening(&stand, OLD, Kind::Old, 2);
        assert_eq!(password_set(&chip, UUID, &mut input("fresh start\n")), Ok(()));
        assert!(stand.ran().iter().any(|c| c.contains("luksKillSlot") && c.ends_with(" 0")), "the old password's slot goes: {:?}", stand.ran());
        assert!(!chip.said().iter().any(|c| c.starts_with("known")) || chip.unmarked, "{:?}", chip.said());
        assert_eq!(state(&stand), format!("{UUID}\nold\n"), "not kept for the move");
    }
}

#[test]
fn a_new_password_that_does_not_open_is_taken_away_and_the_old_one_kept() {
    let stand = StandIn::new("chip-new-password-unproved", |_| Ok(()));
    computer(&stand, OLD, Kind::Old);
    let chip = Fake::default();
    assert_eq!(password_set(&chip, UUID, &mut input("fresh start\n")), Err(t!("admin-chip-not-sealed").to_string()));
    let ran = stand.ran();
    assert!(ran.iter().any(|c| c.contains("luksKillSlot") && c.ends_with(" 2")), "the new slot goes: {ran:?}");
    assert!(!ran.iter().any(|c| c.contains("luksKillSlot") && c.ends_with(" 0")), "{ran:?}");
    assert!(chip.said().is_empty());
}

#[test]
fn an_old_password_is_removed_only_where_it_is_the_one_slot_no_chip_token_names() {
    let stand = StandIn::new("chip-new-password-two", |_| Ok(()));
    computer_opening(&stand, OLD, Kind::Old, 2);
    stand.write(&device(), &header(OLD, r#","3":{}"#));
    let chip = Fake::default();
    assert_eq!(password_set(&chip, UUID, &mut input("fresh start\n")), Err(t!("admin-chip-old-password").to_string()));
    assert!(!stand.ran().iter().any(|c| c.contains("luksKillSlot")), "{:?}", stand.ran());
    assert!(chip.said().is_empty(), "no move while an old password may still open the disk");
}

#[test]
fn a_new_password_for_a_disk_with_a_pin_is_set_with_the_pin_and_kept_for_the_move() {
    let stand = StandIn::new("chip-new-password-pin", |_| Ok(()));
    computer_opening(&stand, OLD_PIN, Kind::OldPin, 2);
    let chip = Fake::default();
    assert_eq!(password_set(&chip, UUID, &mut input("246810\nfresh start\n")), Ok(()));
    assert_eq!(chip.said(), vec!["pin_key 246810".to_string(), format!("keep {}", device()), format!("known {}", device())]);
    assert!(stand.ran().iter().any(|c| c.starts_with("cryptsetup luksAddKey") && c.contains("--key-file=-")));
    computer_opening(&stand, OLD_PIN, Kind::OldPin, 2);
    let short = Fake::default();
    assert_eq!(password_set(&short, UUID, &mut input("2468\nfresh start\n")), Ok(()));
    assert_eq!(short.said(), vec!["pin_key 2468".to_string(), format!("keep {}", device()), format!("known {}", device())]);
    assert_eq!(state(&stand), format!("{UUID}\nold-pin\nmoved\n"));
    let wrong = Fake { wrong_pin: true, ..Fake::default() };
    stand.write(STATE, format!("{UUID}\nold-pin\n").as_bytes());
    assert_eq!(password_set(&wrong, UUID, &mut input("111111\nfresh start\n")), Err("wrong".to_string()), "the chip's refusal is said");
    assert_eq!(password_set(&wrong, UUID, &mut input("fresh start\n")), Err(t!("admin-chip-pin").to_string()), "no PIN line");
}

#[test]
fn this_start_is_approved_again_after_a_refusal_or_a_change_outside_an_update() {
    let stand = StandIn::new("chip-reseal", |_| Ok(()));
    computer(&stand, &new_way(false), Kind::New);
    let chip = Fake::default();
    assert_eq!(resealing(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-not-needed").to_string()), "nothing refused or changed");
    stand.write(REFUSED, format!("{UUID}\n").as_bytes());
    stand.write(SAID, b"changed\n");
    assert_eq!(resealing(&chip, UUID, &mut input("right\n")), Ok(()));
    assert_eq!(chip.said(), vec![format!("approve {}", device())]);
    assert!(!stand.path(REFUSED).exists() && !stand.path(SAID).exists());
    stand.write(SAID, b"changed\n");
    assert_eq!(resealing(&chip, UUID, &mut input("right\n")), Ok(()), "a change outside an update alone");
    stand.write(SAID, b"firmware\n");
    assert_eq!(resealing(&chip, UUID, &mut input("right\n")), Ok(()), "a firmware change, which is never approved by itself");
    assert!(!stand.path(SAID).exists());
    stand.write(SAID, b"unusual\n");
    assert_eq!(resealing(&chip, UUID, &mut input("right\n")), Ok(()), "an unusual start, Use the chip again pressed after the next");
    assert!(!stand.path(SAID).exists());
    stand.write(REFUSED, format!("{UUID}\n").as_bytes());
    assert_eq!(resealing(&chip, UUID, &mut input("right\n246810\n")), Err(t!("admin-chip-pin").to_string()), "no new PIN for the chip's way");
    computer(&stand, OLD, Kind::Old);
    stand.write(REFUSED, format!("{UUID}\n").as_bytes());
    assert_eq!(resealing(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-not-needed").to_string()), "the older way moves instead");
}

#[test]
fn a_start_that_may_not_be_approved_is_said_with_its_own_reason() {
    let stand = StandIn::new("chip-reseal-why", |_| Ok(()));
    for (unkept, why, said) in [(Keep::Unusual, t!("admin-chip-unusual-start"), "unusual\n"), (Keep::SecureBoot, t!("admin-chip-secure-boot"), "secure-boot\n"),
                                (Keep::SecureBootOff, t!("admin-chip-secure-boot-off"), "secure-boot-off\n"), (Keep::Changed, t!("admin-chip-start-changed"), "changed\n")] {
        let chip = Fake { unkept: Some(unkept), ..Fake::default() };
        computer(&stand, &new_way(false), Kind::New);
        stand.write(REFUSED, format!("{UUID}\n").as_bytes());
        assert_eq!(resealing(&chip, UUID, &mut input("right\n")), Err(why.to_string()), "{unkept:?}");
        assert_eq!(std::fs::read_to_string(stand.path(SAID)).unwrap(), said, "{unkept:?}");
        computer(&stand, &lost_way(false), Kind::Lost);
        std::fs::remove_file(stand.path(SAID)).unwrap();
        assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(why.to_string()), "{unkept:?}");
        assert!(chip.said().is_empty(), "nothing sealed: {unkept:?}");
    }
}

#[test]
fn a_secure_boot_key_change_is_sealed_for_only_on_a_second_press() {
    let stand = StandIn::new("chip-keys", |_| Ok(()));
    let keys = Fake { unkept: Some(Keep::SecureBoot), ..Fake::default() };
    computer(&stand, &new_way(false), Kind::New);
    stand.write(REFUSED, format!("{UUID}\n").as_bytes());
    assert_eq!(resealing(&keys, UUID, &mut input("right\n")), Err(t!("admin-chip-secure-boot").to_string()), "the first press");
    assert!(keys.said().is_empty(), "nothing approved by the first press");
    assert_eq!(std::fs::read_to_string(stand.path(SAID)).unwrap(), "secure-boot\n");
    assert_eq!(resealing(&keys, UUID, &mut input("right\n")), Ok(()), "the second, the card told");
    assert_eq!(keys.said(), vec![format!("approve {}", device())]);
    stand.write(REFUSED, format!("{UUID}\n").as_bytes());
    stand.write(SAID, b"secure-boot-firmware\n");
    let both = Fake { unkept: Some(Keep::SecureBoot), ..Fake::default() };
    assert_eq!(resealing(&both, UUID, &mut input("right\n")), Ok(()), "keys and firmware said at the start: one press after it");
    for (token, kind, chip) in [(lost_way(false), Kind::Lost, Fake { unkept: Some(Keep::SecureBoot), ..Fake::default() }),
                                (OLD.to_string(), Kind::Old, Fake { dead: true, undead: Some(Keep::SecureBoot), ..Fake::default() })] {
        computer(&stand, &token, kind);
        stand.write(SAID, b"another-word\n");
        assert_eq!(moving(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-secure-boot").to_string()), "{kind:?}: the first press");
        assert!(!chip.said().iter().any(|c| c.starts_with("setup")), "{kind:?}: nothing sealed");
        assert_eq!(moving(&chip, UUID, &mut input("right\n")), Ok(()), "{kind:?}: the second");
        assert!(chip.said().last().unwrap().starts_with("setup"), "{kind:?}: {:?}", chip.said());
    }
    let off = Fake { unkept: Some(Keep::SecureBootOff), ..Fake::default() };
    computer(&stand, &new_way(false), Kind::New);
    stand.write(REFUSED, format!("{UUID}\n").as_bytes());
    stand.write(SAID, b"secure-boot\n");
    assert_eq!(resealing(&off, UUID, &mut input("right\n")), Err(t!("admin-chip-secure-boot-off").to_string()), "off is never approved");
    assert!(off.said().is_empty());
}

#[test]
fn this_start_is_not_approved_again_on_a_wrong_password() {
    let stand = StandIn::new("chip-reseal-wrong", |argv| if argv[0] == "cryptsetup" { Err("exit 2".into()) } else { Ok(()) });
    computer(&stand, &new_way(false), Kind::New);
    stand.write(REFUSED, format!("{UUID}\n").as_bytes());
    let chip = Fake::default();
    assert_eq!(resealing(&chip, UUID, &mut input("wrong\n")), Err(t!("admin-chip-wrong-password").to_string()));
    assert!(chip.said().is_empty() && stand.path(REFUSED).exists(), "nothing approved, the refusal kept");
}

#[test]
fn a_new_password_is_set_only_on_the_older_way_and_with_a_pin_of_digits() {
    let stand = StandIn::new("chip-new-password-gates", |_| Ok(()));
    computer_opening(&stand, &new_way(false), Kind::New, 2);
    let chip = Fake::default();
    assert_eq!(password_set(&chip, UUID, &mut input("fresh start\n")), Err(t!("admin-chip-not-needed").to_string()), "the chip's way has its own steps");
    computer_opening(&stand, OLD_PIN, Kind::OldPin, 2);
    for pin in ["12ab56", "123"] {
        assert_eq!(password_set(&chip, UUID, &mut input(&format!("{pin}\nfresh start\n"))), Err(t!("admin-chip-pin").to_string()), "{pin}");
    }
    assert!(chip.said().is_empty() && !stand.ran().iter().any(|c| c.contains("luksAddKey")), "nothing is asked of the chip or the disk");
}

#[test]
fn this_start_is_approved_again_only_for_the_disk_that_was_refused_or_a_change_said_so() {
    let stand = StandIn::new("chip-reseal-gates", |_| Ok(()));
    computer(&stand, &new_way(false), Kind::New);
    let chip = Fake::default();
    stand.write(REFUSED, format!("{OTHER}\n").as_bytes());
    assert_eq!(resealing(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-not-needed").to_string()), "another disk was refused");
    stand.write(SAID, b"another-word\n");
    assert_eq!(resealing(&chip, UUID, &mut input("right\n")), Err(t!("admin-chip-not-needed").to_string()), "another reason said");
    assert!(chip.said().is_empty());
}

#[test]
fn a_new_phone_code_is_made_for_a_disk_with_a_pin_and_the_note_says_so() {
    let stand = StandIn::new("chip-code", |_| Ok(()));
    computer(&stand, &new_way(true), Kind::NewPin);
    stand.write("/etc/hostname", b"john-laptop\n");
    let chip = Fake::default();
    let link = code_link(&chip, UUID).unwrap();
    assert_eq!(*link, "otpauth://totp/Trindle:john-laptop?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Trindle&digits=6&period=30");
    assert_eq!(chip.said(), vec![format!("code {} -----BEGIN PUBLIC KEY----- {:?}", device(), Clock::default())]);
    assert_eq!(state(&stand), format!("{UUID}\nnew-pin\ncode\n"));
    computer(&stand, &new_way(false), Kind::New);
    assert_eq!(code_link(&chip, UUID).map(|l| l.to_string()), Err(t!("admin-chip-not-needed").to_string()), "only with a PIN");
}

#[test]
fn the_password_is_taken_exactly_or_not_at_all() {
    assert_eq!(password(&mut &b"secret"[..]).map(|p| p.to_string()), Ok("secret".into()));
    assert_eq!(password(&mut &b"secret\n"[..]).map(|p| p.to_string()), Ok("secret".into()), "as Settings sends it");
    assert_eq!(password(&mut &b"\n"[..]).map(|p| p.to_string()), Err(t!("admin-password-none").to_string()));
    assert_eq!(password(&mut &b""[..]).map(|p| p.to_string()), Err(t!("admin-password-none").to_string()));
    for bad in [&b"two\nlines"[..], b"two\n\n", b"nul\0", b"\xff\xfe"] {
        assert!(password(&mut &bad[..]).is_err(), "{bad:?}");
    }
    let long = vec![b'a'; MOST_PASSWORD as usize + 1];
    assert!(password(&mut &long[..]).is_err());
}

#[test]
fn the_new_pin_comes_on_the_line_after_the_password() {
    let read = |text: &str| password_and_pin(&mut text.as_bytes()).map(|(p, n)| (p.to_string(), n.map(|n| n.to_string())));
    assert_eq!(read("river stone\n"), Ok(("river stone".into(), None)));
    assert_eq!(read("river stone\n246810\n"), Ok(("river stone".into(), Some("246810".into()))));
    assert_eq!(read("river stone\n2468\n"), Err(t!("admin-chip-pin").to_string()), "a new PIN is 6 digits or more");
    assert_eq!(read("river stone\n24a8\n"), Err(t!("admin-chip-pin").to_string()));
    assert_eq!(read("river stone\n123\n"), Err(t!("admin-chip-pin").to_string()));
    assert_eq!(read("\n246810\n"), Err(t!("admin-password-none").to_string()));
}

#[test]
fn repair_knows_each_folder_the_image_leaves_out() {
    let hook = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/iso/config/hooks/normal/0050-slim.hook.chroot")).unwrap();
    let excluded: Vec<&str> = hook.lines().filter_map(|l| l.strip_prefix("path-exclude ")?.strip_suffix("/*")).collect();
    assert_eq!(excluded, trindle_shared::chip_pin::trust::LEFT_OUT);
}
