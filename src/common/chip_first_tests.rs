use std::path::PathBuf;

use super::super::after::{Kind, Start, Why};
use super::super::rule::tests::World;
use super::super::rule::Seven;
use super::super::tests::{cryptsetup, refuse_creates, refuse_imports, refuse_kills, refuse_unseals, SoftChip};
use super::*;

const PASSWORD: &str = "river stone lamp";
const PIN: &str = "246810";

struct First {
    chip: SoftChip,
    room: Room,
    disk: String,
    pcrs: PathBuf,
    w: World,
}

struct Ran {
    done: Result<(), String>,
    waits: u32,
    said: Vec<String>,
}

fn first(name: &str) -> Option<First> {
    let chip = SoftChip::start(name)?;
    let room = chip.room();
    let tool = cryptsetup()?;
    let disk = chip.dir.join("disk");
    std::fs::File::create(&disk).unwrap().set_len(32 << 20).unwrap();
    let disk = disk.to_str().unwrap().to_string();
    let cheap = ["--pbkdf-memory", "32", "--pbkdf-force-iterations", "4", "--pbkdf-parallel", "1"];
    room.tool(&[&[tool, "luksFormat", "--type", "luks2", "--batch-mode", "--key-file=-"][..], &cheap, &[&disk]].concat(), Some(PASSWORD.as_bytes())).unwrap();
    let pcrs = chip.dir.join("pcrs");
    std::fs::create_dir_all(&pcrs).unwrap();
    let w = World::clean();
    w.pcrs(&pcrs);
    std::fs::write(chip.dir.join("tpmrm0"), "").unwrap();
    Some(First { chip, room, disk, pcrs, w })
}

impl First {
    fn file(&self, name: &str) -> PathBuf {
        self.chip.dir.join(name)
    }

    fn header(&self) -> crate::luks_chip::Header {
        crate::luks_chip::read_header(std::fs::File::open(&self.disk).unwrap()).unwrap()
    }

    fn slots(&self) -> Vec<u32> {
        let header: serde_json::Value = serde_json::from_str(&self.header().json).unwrap();
        let mut all: Vec<u32> = header["keyslots"].as_object().unwrap().keys().map(|k| k.parse().unwrap()).collect();
        all.sort_unstable();
        all
    }

    fn tokens(&self) -> Vec<serde_json::Value> {
        let header: serde_json::Value = serde_json::from_str(&self.header().json).unwrap();
        header["tokens"].as_object().unwrap().values().cloned().collect()
    }

    fn seen<T>(&self, cmdline: &str, chip: &str, f: impl FnOnce(&Start, &At) -> T) -> T {
        let (log, read) = (self.w.log(), |p: &str| self.w.read(p));
        let [chip, sign_key, record, secure_boot, firmware, state] = [chip, "keep/sign.key", "keep/record", "keep/secure-boot", "keep/firmware", "note"].map(|n| self.file(n));
        let kept = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
        let uuid = self.header().uuid;
        let s = Start { device: &self.disk, uuid: &uuid, opened: None, pcrs: &self.pcrs, log: &log, record: boot_record::load(&record), now: self.w.record(),
                        cmdline, read: &read, secure_boot: Seven::from_text(&kept(&secure_boot)), firmware: after::firmware_from_text(&kept(&firmware)) };
        f(&s, &At { chip: &chip, sign_key: &sign_key, record: &record, secure_boot: &secure_boot, firmware: &firmware, state: &state })
    }

    fn run_as(&self, password: &str, pin: Option<&str>, cmdline: &str, chip: &str) -> Ran {
        let (mut waits, mut said) = (0, Vec::new());
        let done = self.seen(cmdline, chip, |s, at| set_up(&self.room, s, password.as_bytes(), pin, at, &mut || waits += 1, &mut |l| said.push(l.to_string())));
        Ran { done, waits, said }
    }

    fn run(&self, pin: Option<&str>) -> Ran {
        self.run_as(PASSWORD, pin, &self.w.cmdline, "tpmrm0")
    }

    fn state(&self) -> Option<String> {
        std::fs::read_to_string(self.file("note")).ok()
    }

    fn refused(&self) -> Option<Why> {
        self.seen(&self.w.cmdline, "tpmrm0", |s, _| after::unapprovable(s))
    }

    fn again(&self, pin: Option<&str>) -> Result<u32, String> {
        let signer = way::signer_at(&self.file("keep/sign.key")).unwrap();
        let values = self.seen(&self.w.cmdline, "tpmrm0", |s, _| way::now_after_cap(s.pcrs, s.log)).unwrap();
        way::setup(&self.room, &self.disk, PASSWORD.as_bytes(), pin, 0, &signer, &values)
    }

    fn counter(&self) -> Option<Vec<u8>> {
        super::super::counter_name(&self.room, way::disk_counter("{}", &self.header().uuid))
    }
}

fn words_and_no_secret(said: &[String]) {
    assert!(said.iter().any(|l| l.starts_with("tpm2_unseal: ERROR:esys") && l.contains("ErrorCode (0x0000099d)")), "{said:#?}");
    for l in said {
        assert!(!l.contains(PASSWORD) && !l.contains(PIN) && !l.contains('\n'), "{l}");
        assert!(!l.split(|c: char| !c.is_ascii_hexdigit()).any(|run| run.len() >= 64), "a key in {l}");
    }
}

#[test]
fn a_setup_that_fails_at_every_try_leaves_the_card_that_takes_the_chip_again() {
    for (name, pin, word) in [("ff", None, "lost"), ("ff-pin", Some(PIN), "lost-pin")] {
        let Some(f) = first(name) else { return };
        let signer = way::signer_at(&f.file("keep/sign.key")).unwrap();
        let approval = signer.approve(&way::live(&f.room).unwrap(), (&[0; 34], 1)).unwrap();
        way::import(&f.room, &f.disk, &super::super::approve::token_json(&approval)).unwrap();
        assert_eq!(way::approvals(&f.header().json).len(), 1);
        refuse_unseals(&f.chip.tcti, 99);
        let ran = f.run(pin);
        assert_eq!(ran.done, Err("the chip was not set up: the chip did not give the key back: Refused".to_string()), "{:#?}", ran.said);
        assert_eq!(ran.waits, 2, "three tries");
        words_and_no_secret(&ran.said);
        assert_eq!(f.slots(), [0], "the password's slot alone");
        assert_eq!(f.tokens(), [serde_json::json!({"type": way::KEY_TOKEN, "keyslots": [], "pin": pin.is_some()})]);
        assert_eq!(f.counter(), None, "no counter left");
        assert_eq!(Kind::of(&f.header().json).map(|k| (k.lost(), k.pin())), Some((true, pin.is_some())));
        assert_eq!(f.state(), Some(format!("{}\n{word}\n", f.header().uuid)));
        assert_eq!(f.refused(), None, "Use the chip again may seal for this start");
        assert!(f.again(pin).is_err());
        assert_eq!(way::lost(&f.header().json), Some(pin.is_some()), "a failed press keeps the card");
        refuse_unseals(&f.chip.tcti, 0);
        f.again(pin).unwrap();
        assert_eq!(Kind::of(&f.header().json), Some(if pin.is_some() { Kind::NewPin } else { Kind::New }));
        assert_eq!(way::lost(&f.header().json), None, "only the new key is left");
    }
}

#[test]
fn a_setup_that_fails_once_is_tried_again_and_leaves_one_key() {
    let Some(f) = first("f1") else { return };
    refuse_unseals(&f.chip.tcti, 1);
    let ran = f.run(None);
    assert_eq!(ran.done, Ok(()), "{:#?}", ran.said);
    assert_eq!(ran.waits, 1);
    words_and_no_secret(&ran.said);
    assert_eq!(way::keys(&f.header().json).len(), 1);
    assert_eq!(way::lost(&f.header().json), None);
    assert_eq!(f.state(), None, "nothing new is noted");
}

#[test]
fn a_locked_chip_is_said_in_one_line_with_its_code() {
    let Some(f) = first("fl") else { return };
    refuse_creates(&f.chip.tcti, 99);
    let ran = f.run(None);
    let why = ran.done.unwrap_err();
    assert!(why.contains("ErrorCode (0x00000921)") && !why.contains('\n') && why.len() < 300, "{why}");
    assert!(ran.said.iter().any(|l| l.starts_with("tpm2_create: ") && l.contains("(0x00000921)")), "{:#?}", ran.said);
    assert!(ran.said.iter().all(|l| !l.contains('\n') && !l.contains(PASSWORD)), "{:#?}", ran.said);
    assert_eq!((ran.waits, way::lost(&f.header().json), f.slots()), (2, Some(false), vec![0]));
    assert!(f.again(None).is_err());
    assert_eq!(way::lost(&f.header().json), Some(false), "a press while locked keeps the card");
}

#[test]
fn a_header_left_holding_a_key_or_a_slot_gets_no_token_of_a_lost_one() {
    let Some(f) = first("fk") else { return };
    assert_eq!(f.run(None).done, Ok(()));
    let had = f.tokens().len();
    refuse_unseals(&f.chip.tcti, 99);
    let ran = f.run(None);
    assert!(ran.done.is_err());
    assert_eq!((way::keys(&f.header().json).len(), way::lost(&f.header().json), f.state(), f.tokens().len()), (1, None, None, had));
    let Some(f) = first("fs") else { return };
    refuse_unseals(&f.chip.tcti, 99);
    refuse_kills(&f.disk, 1);
    let ran = f.run(None);
    assert_eq!((ran.done.is_err(), ran.waits), (true, 0), "a slot left is not added to: {:#?}", ran.said);
    assert_eq!(f.slots().len(), 2);
    assert_eq!((way::lost(&f.header().json), f.state()), (None, None));
}

#[test]
fn with_no_chip_nothing_is_written() {
    let Some(f) = first("fn") else { return };
    let ran = f.run_as(PASSWORD, None, &f.w.cmdline, "no-such-chip");
    assert_eq!(ran.done, Err("the chip was not set up: no security chip was found".to_string()));
    assert_eq!((ran.said.len(), ran.waits, f.tokens().len(), f.state()), (0, 0, 0, None));
}

#[test]
fn a_wrong_waiting_password_is_tried_once_and_still_leaves_the_card() {
    let Some(f) = first("fw") else { return };
    refuse_imports(&f.disk, 1);
    let ran = f.run_as("not the password", None, &f.w.cmdline, "tpmrm0");
    assert_eq!((ran.done.is_err(), ran.waits), (true, 0));
    assert!(ran.said.iter().any(|l| l.starts_with("the disk's header did not take")), "{:#?}", ran.said);
    assert!(ran.said.iter().all(|l| !l.contains("not the password")), "{:#?}", ran.said);
    assert_eq!(f.state(), Some(format!("{}\nlost\n", f.header().uuid)), "the card all the same");
    assert!(f.run_as("not the password", None, &f.w.cmdline, "tpmrm0").done.is_err());
    assert_eq!(way::lost(&f.header().json), Some(false));
}

#[test]
fn a_first_start_not_the_files_own_records_nothing() {
    let Some(f) = first("fu") else { return };
    let ran = f.run_as(PASSWORD, None, "BOOT_IMAGE=/vmlinuz-6.12.9 root=x ro single", "tpmrm0");
    assert!(ran.done.is_err());
    assert_eq!(way::lost(&f.header().json), Some(false));
    assert!(!f.file("keep/record").exists() && !f.file("keep/secure-boot").exists());
    assert_eq!(f.refused(), Some(Why::Changed));
}
