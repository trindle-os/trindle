//! The rule over made-up starts.

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use super::super::after::{unapprovable, Start};
use super::super::grub::tests::{grubenv, said_with, menu_with, STUB, WORDS};
use super::*;

pub type Ev = (u32, u32, Value, Vec<u8>);

pub const KERNEL: &str = "/boot/vmlinuz-6.12.9";
pub const IMAGE: &str = "/boot/initrd.img-6.12.9";
const OLD_KERNEL: &str = "/boot/vmlinuz-6.12.8";
const OLD_IMAGE: &str = "/boot/initrd.img-6.12.8";

pub fn sha(bytes: &[u8]) -> Value {
    Sha256::digest(bytes).into()
}

pub fn pe(tag: u8) -> Vec<u8> {
    let mut f = vec![0u8; 1040];
    f[..2].copy_from_slice(b"MZ");
    f[0x3c..0x40].copy_from_slice(&0x40u32.to_le_bytes());
    f[0x40..0x44].copy_from_slice(b"PE\0\0");
    let coff = 0x44;
    f[coff..coff + 2].copy_from_slice(&0x8664u16.to_le_bytes());
    f[coff + 2..coff + 4].copy_from_slice(&1u16.to_le_bytes());
    f[coff + 16..coff + 18].copy_from_slice(&240u16.to_le_bytes());
    let opt = coff + 20;
    f[opt..opt + 2].copy_from_slice(&0x20bu16.to_le_bytes());
    f[opt + 60..opt + 64].copy_from_slice(&512u32.to_le_bytes());
    f[opt + 64..opt + 68].copy_from_slice(&[9, 9, 9, 9]);
    f[opt + 108..opt + 112].copy_from_slice(&16u32.to_le_bytes());
    f[opt + 144..opt + 148].copy_from_slice(&1024u32.to_le_bytes());
    f[opt + 148..opt + 152].copy_from_slice(&16u32.to_le_bytes());
    let section = opt + 240;
    f[section..section + 5].copy_from_slice(b".text");
    f[section + 16..section + 20].copy_from_slice(&512u32.to_le_bytes());
    f[section + 20..section + 24].copy_from_slice(&512u32.to_le_bytes());
    f[512..1024].fill(tag);
    f[1024..].fill(0xee);
    f
}

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

pub fn setting(name: &str, value: &[u8]) -> Ev {
    let units = name.encode_utf16().count() as u64;
    let data = [&[0u8; 16][..], &units.to_le_bytes(), &(value.len() as u64).to_le_bytes(), &utf16(name)[..2 * units as usize], value].concat();
    (7, 0x8000_0001, sha(&data), data)
}

fn node(kind: u8, sub: u8, body: &[u8]) -> Vec<u8> {
    [&[kind, sub][..], &((4 + body.len()) as u16).to_le_bytes(), body].concat()
}

fn on_disk(path: &str) -> Vec<u8> {
    [node(4, 1, &[0; 38]), node(4, 4, &utf16(path))].concat()
}

fn on_card() -> Vec<u8> {
    [node(2, 1, &[0xd0, 0x41, 0x03, 0x0a, 0, 0, 0, 0]), node(1, 1, &[0, 2]), node(4, 8, &[0; 20])].concat()
}

fn in_firmware() -> Vec<u8> {
    [node(4, 7, &[7; 16]), node(4, 6, &[6; 16])].concat()
}

fn loaded(pcr: u32, kind: u32, device: &[u8], digest: Value) -> Ev {
    let device = [device, &[0x7f, 0xff, 4, 0]].concat();
    let data = [&[0u8; 24][..], &(device.len() as u64).to_le_bytes(), &device].concat();
    (pcr, kind, digest, data)
}

const DRIVER: u32 = 0x8000_0004;
const APPLICATION: u32 = 0x8000_0003;

fn started(path: &str, digest: Value) -> Ev {
    loaded(4, APPLICATION, &node(4, 4, &utf16(path)), digest)
}

pub fn cmd(said: &str) -> Ev {
    let (prefix, words) = said.split_once(": ").unwrap();
    (8, 13, sha(words.as_bytes()), format!("{prefix}: {words}\0").into_bytes())
}

pub fn read(path: &str, bytes: &[u8]) -> Ev {
    (9, 13, sha(bytes), format!("{path}\0").into_bytes())
}

pub fn tagged(tag: u32, digest: Value) -> Ev {
    (9, 6, digest, [&tag.to_le_bytes()[..], &4u32.to_le_bytes(), b"name"].concat())
}

#[derive(Clone)]
pub struct World {
    pub files: BTreeMap<String, Vec<u8>>,
    pub events: Vec<Ev>,
    pub cmdline: String,
}

impl World {
    pub fn clean() -> World {
        World::with_words(WORDS)
    }

    pub fn with_words(words: &str) -> World {
        let files: BTreeMap<String, Vec<u8>> = [
            ("/boot/efi/EFI/trindle/shimx64.efi", pe(1)), ("/boot/efi/EFI/trindle/grubx64.efi", pe(2)),
            ("/boot/efi/EFI/trindle/mmx64.efi", pe(3)), ("/boot/efi/EFI/trindle/grub.cfg", STUB.as_bytes().to_vec()),
            ("/boot/efi/EFI/BOOT/BOOTX64.EFI", pe(1)), ("/boot/efi/EFI/BOOT/grubx64.efi", pe(2)),
            ("/boot/grub/grub.cfg", menu_with(words).into_bytes()), ("/boot/grub/grubenv", grubenv("").into_bytes()),
            ("/boot/grub/x86_64-efi/command.lst", b"commands".to_vec()), ("/boot/grub/x86_64-efi/fs.lst", b"fs".to_vec()),
            ("/boot/grub/x86_64-efi/gzio.mod", b"module".to_vec()), ("/boot/grub/fonts/unicode.pf2", b"font".to_vec()),
            ("/boot/grub/themes/trindle/starting.png", b"png".to_vec()), ("/boot/grub/themes/trindle/theme.txt", b"theme".to_vec()),
            (KERNEL, b"kernel 6.12.9".to_vec()), (IMAGE, b"image 6.12.9".to_vec()),
            (OLD_KERNEL, b"kernel 6.12.8".to_vec()), (OLD_IMAGE, b"image 6.12.8".to_vec()),
        ].into_iter().map(|(p, b)| (p.to_string(), b)).collect();
        let mut events = vec![loaded(2, DRIVER, &on_card(), sha(b"graphics card")), (2, 4, sha(&[0; 4]), vec![0; 4]),
                              setting("SecureBoot", &[1]), setting("PK", b"pk"), setting("KEK", b"kek"), setting("db", b"db"), setting("dbx", b"dbx"),
                              (7, 4, sha(&[0; 4]), vec![0; 4]), (7, 0x8000_00e0, sha(b"db cert"), b"db cert".to_vec()),
                              (4, 0x8000_0007, sha(b"Calling EFI Application from Boot Option"), b"Calling EFI Application from Boot Option".to_vec()),
                              (4, 4, sha(&[0; 4]), vec![0; 4]),
                              started("\\EFI\\trindle\\shimx64.efi", boot_measure::authenticode(&pe(1)).unwrap()),
                              started("\\EFI\\trindle\\grubx64.efi", boot_measure::authenticode(&pe(2)).unwrap())];
        let file = |p: &str| files[p].clone();
        let stub = file("/boot/efi/EFI/trindle/grub.cfg");
        events.extend([read("(hd0,gpt1)/EFI/trindle/grub.cfg", &stub), read("(hd0,gpt1)/EFI/trindle/grub.cfg", &stub)]);
        for said in said_with(words) {
            events.push(cmd(&said));
            let after: &[(&str, &str)] = match said.as_str() {
                "grub_cmd: set prefix=(hd1)/grub" => &[("(hd1)/grub/x86_64-efi/command.lst", "/boot/grub/x86_64-efi/command.lst"),
                                                       ("(hd1)/grub/x86_64-efi/fs.lst", "/boot/grub/x86_64-efi/fs.lst")],
                "grub_cmd: configfile (hd1)/grub/grub.cfg" => &[("(hd1)/grub/grub.cfg", "/boot/grub/grub.cfg")],
                "grub_cmd: [ -s (hd1)/grub/grubenv ]" | "grub_cmd: load_env" => &[("(hd1)/grub/grubenv", "/boot/grub/grubenv")],
                "grub_cmd: background_image (hd1)/grub/themes/trindle/starting.png" => &[("(hd1)/grub/themes/trindle/starting.png", "/boot/grub/themes/trindle/starting.png")],
                s if s.starts_with("grub_cmd: linux ") => &[("/vmlinuz-6.12.9", KERNEL)],
                s if s.starts_with("grub_cmd: initrd ") => &[("/initrd.img-6.12.9", IMAGE)],
                _ => &[],
            };
            events.extend(after.iter().map(|(grub, place)| read(grub, &file(place))));
        }
        events.extend([tagged(0x8f3b_22ed, sha(b"options")), tagged(0x8f3b_22ec, sha(&file(IMAGE)))]);
        let cmdline = format!("BOOT_IMAGE=/vmlinuz-6.12.9 root=/dev/mapper/trindle ro rootflags=subvol=@rootfs quiet {words}\n");
        World { files, events, cmdline }
    }

    pub fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.files.get(path).cloned()
    }

    pub fn record(&self) -> Record {
        self.files.iter().map(|(p, b)| (p.clone(), hex(&sha(b)))).collect()
    }

    pub fn log(&self) -> Vec<u8> {
        boot_measure::tests::log_with(&self.events)
    }

    pub fn values(&self) -> Vec<(u32, Value)> {
        let events = boot_measure::parse(&self.log()).unwrap();
        PCRS.map(|p| (p, boot_measure::replay(&events, p).unwrap())).to_vec()
    }

    pub fn pcrs(&self, dir: &std::path::Path) {
        std::fs::create_dir_all(dir).unwrap();
        for (p, v) in self.values() {
            let v = if p == 9 { Sha256::new().chain_update(v).chain_update(super::super::way::CAP).finalize().into() } else { v };
            std::fs::write(dir.join(p.to_string()), hex(&v)).unwrap();
        }
    }

    pub fn seven(&self) -> Seven {
        let events = boot_measure::parse(&self.log()).unwrap();
        Seven { value: self.values().iter().find(|(p, _)| *p == 7).unwrap().1, state: boot_measure::secure_boot(&events).unwrap() }
    }

    pub fn said(mut self, said: &[String]) -> World {
        let at = self.events.iter().position(|e| e.0 == 8).unwrap();
        self.events.retain(|e| e.0 != 8);
        self.events.splice(at..at, said.iter().map(|s| cmd(s)));
        self
    }

    pub fn with_driver_from_disk(mut self) -> World {
        let at = self.events.iter().position(|e| e.0 == 2).unwrap();
        self.events.insert(at + 1, loaded(2, DRIVER, &on_disk("\\EFI\\other\\driver.efi"), sha(b"a driver of one's own")));
        self
    }

    pub fn with_firmware_driver(mut self, digest: Value) -> World {
        let at = self.events.iter().position(|e| e.0 == 2).unwrap();
        self.events.insert(at + 1, loaded(2, DRIVER, &in_firmware(), digest));
        self
    }

    pub fn with_program_before_handover(mut self, digest: Value) -> World {
        let at = self.events.iter().position(|e| e.0 == 4 && e.1 == 0x8000_0007).unwrap();
        self.events.insert(at, loaded(4, APPLICATION, &in_firmware(), digest));
        self
    }

    pub fn event(mut self, find: impl Fn(&Ev) -> bool, to: Ev) -> World {
        let at = self.events.iter().position(find).unwrap();
        self.events[at] = to;
        self
    }
}

pub fn judge(w: &World, kept: Option<&Seven>) -> bool {
    let dir = crate::common::files::private_temp("rule-pcrs").unwrap();
    w.pcrs(&dir);
    let (log, record) = (w.log(), w.record());
    let read = |p: &str| w.files.get(p).cloned();
    let s = Start { device: "/nonexistent", uuid: "u", opened: None, pcrs: &dir, log: &log, record: Some(record.clone()), now: record,
                    cmdline: &w.cmdline, read: &read, secure_boot: kept.cloned(), firmware: Vec::new() };
    let approved = unapprovable(&s).is_none();
    let _ = std::fs::remove_dir_all(&dir);
    approved
}

fn clean_kept() -> Seven {
    World::clean().seven()
}

#[test]
fn a_start_exactly_as_trindle_made_it_is_approved() {
    assert!(judge(&World::clean(), Some(&clean_kept())));
    let mut fallback = World::clean();
    fallback.events.retain(|e| e.0 != 4 || e.1 != 0x8000_0003);
    fallback.events.extend([started("\\EFI\\BOOT\\BOOTX64.EFI", boot_measure::authenticode(&pe(1)).unwrap()),
                            started("\\EFI\\BOOT\\grubx64.efi", boot_measure::authenticode(&pe(2)).unwrap())]);
    assert!(judge(&fallback, Some(&clean_kept())), "through the fallback folder, a copy of Trindle's own");
}

#[test]
fn a_start_with_a_typed_command_is_refused() {
    let said = said_with(WORDS);
    let entry = said.iter().position(|s| s.ends_with("setparams Trindle GNU/Linux")).unwrap();
    let mut typed = said[..entry].to_vec();
    typed.extend(["grub_cmd: insmod memrw", "grub_cmd: write_dword 0x1000 0x90909090"].map(String::from));
    typed.extend(said[entry..].iter().filter(|s| s.contains("linux") || s.contains("initrd")).cloned());
    assert!(!judge(&World::clean().said(&typed), Some(&clean_kept())), "typed at the prompt");
    let mut before = said.clone();
    before.insert(entry, "grub_cmd: set root=(hd2)".into());
    assert!(!judge(&World::clean().said(&before), Some(&clean_kept())), "a command before the first entry");
}

#[test]
fn an_older_kernel_under_the_new_name_is_refused() {
    let w = World::clean();
    let (old_kernel, old_image) = (w.files[OLD_KERNEL].clone(), w.files[OLD_IMAGE].clone());
    let kernel = w.clone().event(|e| e.3 == b"/vmlinuz-6.12.9\0", read("/vmlinuz-6.12.9", &old_kernel));
    assert!(!judge(&kernel, Some(&clean_kept())), "an older kernel");
    let image = w.event(|e| e.3 == b"/initrd.img-6.12.9\0", read("/initrd.img-6.12.9", &old_image))
        .event(|e| e.1 == 6 && e.3.starts_with(&0x8f3b_22ecu32.to_le_bytes()), tagged(0x8f3b_22ec, sha(&old_image)));
    assert!(!judge(&image, Some(&clean_kept())), "an older start-up image");
}

#[test]
fn a_start_with_secure_boot_off_or_unsaid_is_refused() {
    let off = World::clean().event(|e| e.0 == 7 && e.3.ends_with(&[1]), setting("SecureBoot", &[0]));
    assert!(!judge(&off, Some(&clean_kept())), "switched off since it was recorded");
    assert!(judge(&off, Some(&off.seven())), "off as recorded");
    let mut unsaid = World::clean();
    unsaid.events.retain(|e| e.0 != 7 || !e.3.ends_with(&[1]));
    assert!(!judge(&unsaid, Some(&clean_kept())), "the firmware said nothing of it");
    assert!(!judge(&World::clean(), None), "nothing recorded to hold it to");
    let mut revoked = World::clean().event(|e| e.0 == 7 && e.3.ends_with(b"dbx"), setting("dbx", b"dbx and one more"));
    assert!(judge(&revoked, Some(&clean_kept())), "only the list of revoked keys grew, as an update grows it");
    revoked = revoked.event(|e| e.0 == 7 && e.3.ends_with(b"db"), setting("db", b"db and a key of one's own"));
    assert!(!judge(&revoked, Some(&clean_kept())), "a key added to the allowed list");
}

#[test]
fn a_start_through_a_boot_loader_not_trindle_s_is_refused() {
    let mut w = World::clean();
    w.files.insert("/boot/efi/EFI/other/shimx64.efi".into(), pe(9));
    let other = w.clone().event(|e| e.0 == 4 && e.1 == 0x8000_0003, started("\\EFI\\other\\shimx64.efi", boot_measure::authenticode(&pe(9)).unwrap()));
    assert!(!judge(&other, Some(&clean_kept())), "another folder's");
    w.files.insert("/boot/efi/EFI/BOOT/BOOTX64.EFI".into(), pe(9));
    let fallback = w.clone().event(|e| e.0 == 4 && e.1 == 0x8000_0003, started("\\EFI\\BOOT\\BOOTX64.EFI", boot_measure::authenticode(&pe(9)).unwrap()));
    assert!(!judge(&fallback, Some(&clean_kept())), "the fallback, not a copy of Trindle's");
    let manager = w.event(|e| e.0 == 4 && e.1 == 0x8000_0003, started("\\EFI\\trindle\\mmx64.efi", boot_measure::authenticode(&pe(3)).unwrap()));
    assert!(!judge(&manager, Some(&clean_kept())), "Trindle's folder, but not a loader of the start");
}

#[test]
fn a_start_reading_planted_modules_is_refused() {
    let mut w = World::clean();
    let planted = grubenv("prefix=(hd1)/grub/x86_64-efi/x\n").into_bytes();
    w.files.insert("/boot/grub/grubenv".into(), planted.clone());
    w.files.insert("/boot/grub/x86_64-efi/x/x86_64-efi/gzio.mod".into(), b"a module of one's own".to_vec());
    w.events.retain(|e| e.3 != b"(hd1)/grub/grubenv\0");
    let at = w.events.iter().position(|e| e.3 == b"grub_cmd: load_env\0").unwrap();
    w.events.insert(at, read("(hd1)/grub/grubenv", &planted));
    let at = w.events.iter().position(|e| e.3 == b"grub_cmd: insmod gzio\0").unwrap();
    w.events.insert(at + 1, read("(hd1)/grub/x86_64-efi/x/x86_64-efi/gzio.mod", b"a module of one's own"));
    assert!(!judge(&w, Some(&clean_kept())), "a module read");
    let mut font = World::clean();
    font.files.insert("/boot/grub/unicode.pf2".into(), b"a font of one's own".to_vec());
    font.events.push(read("(hd1)/grub/unicode.pf2", b"a font of one's own"));
    assert!(!judge(&font, Some(&clean_kept())), "a font where Trindle keeps none");
}

fn module_read(mut w: World, at: usize, grub: &str, place: &str, bytes: &[u8]) -> World {
    w.files.insert(place.into(), bytes.to_vec());
    w.events.insert(at, read(grub, bytes));
    w
}

fn with_menu(mut w: World, change: impl Fn(&str) -> String) -> World {
    let menu = change(std::str::from_utf8(&w.files["/boot/grub/grub.cfg"]).unwrap());
    w.files.insert("/boot/grub/grub.cfg".into(), menu.clone().into_bytes());
    w.event(|e| e.3 == b"(hd1)/grub/grub.cfg\0", read("(hd1)/grub/grub.cfg", menu.as_bytes()))
}

fn after(w: &World, said: &str) -> usize {
    w.events.iter().position(|e| e.3 == format!("{said}\0").into_bytes()).unwrap() + 1
}

#[test]
fn a_module_is_read_only_once_for_each_insmod_measured_before_it() {
    let kept = Some(clean_kept());
    let gzio = "/boot/grub/x86_64-efi/gzio.mod";
    let clean = World::clean();
    let at = after(&clean, "grub_cmd: insmod gzio");
    assert!(judge(&clean, kept.as_ref()), "no module read");
    let once = module_read(clean.clone(), at, "(hd1)/grub/x86_64-efi/gzio.mod", gzio, b"module");
    assert!(judge(&once, kept.as_ref()), "read after its insmod");
    assert!(!judge(&module_read(once.clone(), at, "(hd1)/grub/x86_64-efi/gzio.mod", gzio, b"module"), kept.as_ref()), "read twice for one insmod");
    assert!(!judge(&module_read(clean.clone(), at - 1, "(hd1)/grub/x86_64-efi/gzio.mod", gzio, b"module"), kept.as_ref()), "read before its insmod");
    let mut other = once.clone();
    other.events[at] = read("(hd1)/grub/x86_64-efi/gzio.mod", b"another module");
    assert!(!judge(&other, kept.as_ref()), "not the recorded file");
    assert!(!judge(&module_read(clean.clone(), at, "(hd1)/grub/i386-efi/gzio.mod", "/boot/grub/i386-efi/gzio.mod", b"module"), kept.as_ref()), "32-bit GRUB's");
    assert!(!judge(&module_read(clean.clone(), at, "(hd1)/grub/x86_64-efi/ntfs.mod", "/boot/grub/x86_64-efi/ntfs.mod", b"ntfs"), kept.as_ref()), "a recorded module no insmod loads");
    let by_path = |w: &World| {
        let w = with_menu(w.clone(), |m| m.replace("\tinsmod gzio\n", "\tinsmod (hd1)/grub/x86_64-efi/gzio.mod\n"));
        let said: Vec<String> = w.events.iter().filter(|e| e.0 == 8).map(|e| String::from_utf8(e.3[..e.3.len() - 1].to_vec()).unwrap()
            .replace("insmod gzio", "insmod (hd1)/grub/x86_64-efi/gzio.mod")).collect();
        w.said(&said)
    };
    assert!(judge(&by_path(&clean), kept.as_ref()), "an insmod by path, nothing read");
    assert!(!judge(&by_path(&once), kept.as_ref()), "an insmod by path lets no read through");
}

#[test]
fn debian_s_own_bli_block_and_its_read_pass() {
    let block = "if [ \"$grub_platform\" = \"efi\" ]; then\n  insmod bli\nfi\n";
    let mut w = with_menu(World::clean(), |m| m.replacen("submenu 'Trindle snapshots'", &format!("{block}submenu 'Trindle snapshots'"), 1));
    let at = w.events.iter().position(|e| e.3.starts_with(b"grub_cmd: submenu Trindle snapshots")).unwrap();
    w.events.splice(at..at, [cmd("grub_cmd: [ efi = efi ]"), cmd("grub_cmd: insmod bli")]);
    let w = module_read(w, at + 2, "(hd1)/grub/x86_64-efi/bli.mod", "/boot/grub/x86_64-efi/bli.mod", b"bli module");
    assert!(judge(&w, Some(&clean_kept())));
}

#[test]
fn a_start_line_with_a_word_trindle_does_not_write_is_refused() {
    for word in ["systemd.wants=debug-shell.service", "systemd.run=/bin/sh", "rd.systemd.debug-shell", "init=/bin/sh", "console=ttyS0",
                 "root=/dev/sdb1", "rootflags=subvol=../x", "resume_offset=1x"] {
        let w = World::with_words(&format!("{WORDS} {word}"));
        assert!(!judge(&w, Some(&clean_kept())), "{word}");
    }
    let w = World::with_words(&format!("{WORDS} vt.global_cursor_default=0 rd.systemd.show_status=false efi=noruntime resume=UUID=0b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b resume_offset=533760"));
    assert!(judge(&w, Some(&w.seven())), "every word Trindle writes");
    let mut w = World::clean();
    w.cmdline = w.cmdline.replace(" quiet", " quiet single");
    assert!(!judge(&w, Some(&clean_kept())), "a start line other than the one GRUB handed over");
}

#[test]
fn a_start_loading_anything_from_a_disk_before_handing_over_is_refused() {
    let w = World::clean();
    let at = |w: &World, pcr: u32, kind: u32| w.events.iter().position(|e| e.0 == pcr && e.1 == kind).unwrap();
    for kind in [DRIVER, 0x8000_0005] {
        let mut driver = w.clone();
        driver.events.insert(at(&w, 2, DRIVER) + 1, loaded(2, kind, &on_disk("\\EFI\\other\\driver.efi"), sha(b"a driver of one's own")));
        assert!(!judge(&driver, Some(&clean_kept())), "a driver from a disk, measured as {kind:#x}");
    }
    let mut own = w.clone();
    own.events.insert(at(&w, 2, DRIVER) + 1, loaded(2, DRIVER, &in_firmware(), sha(b"the firmware's own driver")));
    assert!(judge(&own, Some(&clean_kept())), "a driver inside the firmware");
    let mut empty = w.clone();
    empty.events.insert(at(&w, 2, DRIVER) + 1, loaded(2, DRIVER, &[], sha(b"from memory")));
    assert!(judge(&empty, Some(&clean_kept())), "a driver the firmware names no place for");
    let action = at(&w, 4, 0x8000_0007);
    let mut prep = w.clone();
    prep.events.insert(action, loaded(4, APPLICATION, &on_disk("\\EFI\\other\\prep.efi"), sha(b"a program of one's own")));
    assert!(!judge(&prep, Some(&clean_kept())), "a program from a disk before the separator");
    let mut menu = w.clone();
    menu.events.insert(action, loaded(4, APPLICATION, &in_firmware(), sha(b"the firmware's own menu")));
    assert!(judge(&menu, Some(&clean_kept())), "the firmware's own program before the separator");
    let mut spoilt = w.clone();
    spoilt.events.insert(at(&w, 2, DRIVER) + 1, (2, DRIVER, sha(b"x"), vec![0; 30]));
    assert!(!judge(&spoilt, Some(&clean_kept())), "a driver whose place cannot be read");
    let mut authority = w.clone();
    authority.events.insert(at(&w, 7, 4), (7, 0x8000_00e0, sha(b"another cert"), b"another cert".to_vec()));
    assert!(!judge(&authority, Some(&clean_kept())), "a new signing authority before the firmware handed over");
    assert!(judge(&authority, Some(&authority.seven())), "the same authorities as recorded");
    let mut shim_s = w.clone();
    shim_s.events.push((7, 0x8000_00e0, sha(b"SbatLevel, newer"), b"SbatLevel, newer".to_vec()));
    assert!(judge(&shim_s, Some(&clean_kept())), "after the firmware handed over, shim's own, as its update moves them");
}

#[test]
fn the_kept_secure_boot_state_is_read_back_as_written_and_nothing_else() {
    let mut card = World::clean();
    let at = card.events.iter().position(|e| e.0 == 7 && e.1 == 4).unwrap();
    card.events.insert(at, (7, 0x8000_00e0, sha(b"a card's cert"), b"a card's cert".to_vec()));
    let seven = card.seven();
    assert_eq!(seven.state.authorities.len(), 1);
    assert_eq!(Seven::from_text(&seven.text()), Some(seven.clone()));
    let seven = clean_kept();
    assert_eq!(Seven::from_text(&seven.text().replacen("\n1\n", "\n2\n", 1)), None);
    assert_eq!(Seven::from_text("zz\n1\n"), None);
}

#[test]
fn authenticode_leaves_out_the_checksum_and_the_signature() {
    let base = boot_measure::authenticode(&pe(1)).unwrap();
    let mut other = pe(1);
    other[0x44 + 20 + 64] = 7;
    other[1030] = 1;
    assert_eq!(boot_measure::authenticode(&other), Some(base), "checksum and signature changed");
    other[600] = 2;
    assert_ne!(boot_measure::authenticode(&other), Some(base), "the program changed");
    assert_eq!(boot_measure::authenticode(&pe(1)[..1000]), None, "cut short");
}
