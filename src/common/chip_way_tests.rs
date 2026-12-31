use super::super::tests::{cryptsetup, SoftChip};
use super::*;

const PASSWORD: &[u8] = b"the password";

fn disk(chip: &SoftChip, room: &Room) -> Option<String> {
    disk_named(chip, room, "disk")
}

fn disk_named(chip: &SoftChip, room: &Room, name: &str) -> Option<String> {
    let tool = cryptsetup()?;
    let disk = chip.dir.join(name);
    std::fs::File::create(&disk).unwrap().set_len(32 << 20).unwrap();
    let disk = disk.to_str().unwrap().to_string();
    let cheap = ["--pbkdf-memory", "32", "--pbkdf-force-iterations", "4", "--pbkdf-parallel", "1"];
    room.tool(&[&[tool, "luksFormat", "--type", "luks2", "--batch-mode", "--key-file=-"][..], &cheap, &[&disk]].concat(), Some(PASSWORD)).unwrap();
    Some(disk)
}

fn uuid(disk: &str) -> String {
    read_header(std::fs::File::open(disk).unwrap()).unwrap().uuid
}

fn place(disk: &str) -> u32 {
    approve::counter_at(&uuid(disk))
}

fn json(disk: &str) -> String {
    read_header(std::fs::File::open(disk).unwrap()).unwrap().json
}

fn opens(room: &Room, disk: &str, slot: u32, key: &[u8]) -> bool {
    room.tool(&["cryptsetup", "open", "--test-passphrase", "--key-slot", &slot.to_string(), "--key-file=-", disk], Some(key)).is_ok()
}

fn slots(disk: &str) -> Vec<u32> {
    let header: serde_json::Value = serde_json::from_str(&json(disk)).unwrap();
    let mut all: Vec<u32> = header["keyslots"].as_object().unwrap().keys().map(|k| k.parse().unwrap()).collect();
    all.sort_unstable();
    all
}

#[test]
fn a_new_pin_is_six_to_twelve_digits_and_an_older_one_still_reads() {
    for good in ["246810", "123456789012"] {
        assert!(new_pin_shaped(good), "{good}");
    }
    for bad in ["2468", "24681", "1234567890123", "24681a"] {
        assert!(!new_pin_shaped(bad), "{bad}");
    }
    assert!(super::super::pin_shaped("2468"), "a 4-digit PIN made before still opens");
}

#[test]
fn only_a_sound_key_token_is_read() {
    let key = Key { sealed: Token { slot: 2, public: vec![1], private: vec![2], primary: vec![3] }, signer: "-----BEGIN PUBLIC KEY-----\nAA\n-----END PUBLIC KEY-----\n".into(), pin: true, keep: 0, counter: approve::COUNTER };
    let header = |t: &str| format!(r#"{{"keyslots":{{}},"tokens":{{"3":{t}}}}}"#);
    assert_eq!(keys(&header(&key_json(&key))), [(3, key)].into_iter().collect::<Vec<_>>());
    let mut bad: serde_json::Value = serde_json::from_str(&key_json(&Key { sealed: Token { slot: 2, public: vec![1], private: vec![2], primary: vec![3] }, signer: "-----BEGIN PUBLIC KEY-----\nAA\n".into(), pin: false, keep: 0, counter: approve::COUNTER })).unwrap();
    for (field, value) in [("keep", serde_json::json!(2)), ("keep", serde_json::json!(40)), ("signer", serde_json::json!("not a key")),
                           ("tpm2-primary", serde_json::json!("")), ("pin", serde_json::json!("yes")), ("counter", serde_json::json!(0x0180_7473))] {
        let was = bad[field].clone();
        bad[field] = value;
        assert!(keys(&header(&bad.to_string())).is_empty(), "{field}");
        bad[field] = was;
    }
    assert_eq!(keys(&header(&bad.to_string())).len(), 1);
}

#[test]
fn the_values_at_the_start_are_read_and_worked_out_again_once_the_chip_is_closed() {
    let dir = crate::common::files::private_temp("chip-way-pcrs").unwrap();
    let put = |p: u32, v: &Value| std::fs::write(dir.join(p.to_string()), format!("{}\n", hex(v).to_uppercase())).unwrap();
    let nine_before = boot_measure::replay(&boot_measure::parse(&boot_measure::tests::log(&[(9, 13, [5; 32])])).unwrap(), 9).unwrap();
    for p in [2, 4, 7, 8] {
        put(p, &[p as u8; 32]);
    }
    put(9, &nine_before);
    let at_start = now_at_start(&dir).unwrap();
    assert_eq!(at_start, vec![(2, [2; 32]), (4, [4; 32]), (7, [7; 32]), (8, [8; 32]), (9, nine_before)]);
    let log = boot_measure::tests::log(&[(9, 13, [5; 32])]);
    assert_eq!(now_after_cap(&dir, &log), None, "the chip was not closed");
    put(9, &extend(&nine_before, &CAP));
    assert_eq!(now_after_cap(&dir, &log), Some(at_start), "9 as it was before the chip was closed");
    assert_eq!(now_after_cap(&dir, &boot_measure::tests::log(&[(9, 13, [6; 32])])), None, "a log that does not come to the chip's value");
    put(8, &[0; 32]);
    assert_eq!(now_at_start(&dir), None, "the boot loader measured nothing");
    std::fs::remove_file(dir.join("4")).unwrap();
    assert_eq!(now_at_start(&dir), None);
}

#[test]
fn an_approved_start_opens_the_disk_until_the_chip_is_closed() {
    let Some(chip) = SoftChip::start("way") else { return };
    let room = chip.room();
    let Some(disk) = disk(&chip, &room) else { return };
    let signer = signer_at(&chip.dir.join("keep/sign.key")).unwrap();
    for pin in [None, Some("246810")] {
        let values = live(&room).unwrap();
        let slot = setup(&room, &disk, PASSWORD, pin, 0, &signer, &values).unwrap();
        let (key, opened) = open(&room, &json(&disk), &values, pin).unwrap();
        assert_eq!(opened, slot);
        assert!(opens(&room, &disk, slot, &key), "{pin:?}");
        assert!(opens(&room, &disk, 0, PASSWORD), "the password still opens");
        if pin.is_some() {
            assert_eq!(open(&room, &json(&disk), &values, Some("135791")).map(drop), Err(Fault::Wrong));
            assert_ne!(open(&room, &json(&disk), &values, None).map(|(_, s)| s), Ok(slot), "a PIN key is never opened without the PIN");
        }
    }
    chip.extend(4);
    assert_eq!(open(&room, &json(&disk), &live(&room).unwrap(), None).map(drop), Err(Fault::Refused), "a start never approved");
    assert!(setup(&room, &disk, b"wrong", None, 0, &signer, &live(&room).unwrap()).is_err(), "a wrong password adds nothing");
    assert!(setup(&room, &disk, PASSWORD, Some("2468"), 0, &signer, &live(&room).unwrap()).is_err(), "a new PIN is 6 digits or more");
}

#[test]
fn the_way_needs_the_counter_and_never_goes_without() {
    let Some(chip) = SoftChip::start("no-counter") else { return };
    let room = chip.room();
    let Some(disk) = disk(&chip, &room) else { return };
    let signer = signer_at(&chip.dir.join("keep/sign.key")).unwrap();
    let at = format!("{:#x}", place(&disk));
    assert!(setup(&room, &disk, b"wrong", None, 0, &signer, &live(&room).unwrap()).is_err());
    assert_eq!(super::super::counter_name(&room, place(&disk)), None, "a move that failed leaves the older way as it was");
    room.tool(&["tpm2_nvdefine", "-Q", &at, "-C", "o", "-s", "8", "-a", "ownerread|ownerwrite"], None).unwrap();
    assert!(setup(&room, &disk, PASSWORD, None, 0, &signer, &live(&room).unwrap()).is_err(), "another index holds the counter's place");
    assert_eq!(slots(&disk), [0], "nothing was added");
    room.tool(&["tpm2_nvundefine", "-Q", "-C", "o", &at], None).unwrap();
    let values = live(&room).unwrap();
    setup(&room, &disk, PASSWORD, None, 0, &signer, &values).unwrap();
    assert!(open(&room, &json(&disk), &values, None).is_ok());
    room.tool(&["tpm2_nvundefine", "-Q", "-C", "o", &at], None).unwrap();
    assert_eq!(open(&room, &json(&disk), &values, None).map(drop), Err(Fault::Refused), "the counter is gone: the password alone");
    assert!(write_approvals(&room, &disk, &signer, &[values]).is_err(), "nothing is approved without the counter");
}

#[test]
fn closing_the_chip_stops_it_giving_the_key_for_the_rest_of_the_start() {
    let Some(chip) = SoftChip::start("cap") else { return };
    let room = chip.room();
    let Some(disk) = disk(&chip, &room) else { return };
    let signer = signer_at(&chip.dir.join("sign.key")).unwrap();
    let values = live(&room).unwrap();
    setup(&room, &disk, PASSWORD, None, 0, &signer, &values).unwrap();
    assert!(open(&room, &json(&disk), &values, None).is_ok());
    let cap = format!("9:sha256={}", hex(&CAP));
    room.tool(&["tpm2_pcrextend", &cap], None).unwrap();
    assert_eq!(open(&room, &json(&disk), &live(&room).unwrap(), None).map(drop), Err(Fault::Refused));
    assert_eq!(open(&room, &json(&disk), &values, None).map(drop), Err(Fault::Refused), "the old values named are not the chip's");
}

#[test]
fn approving_again_makes_every_earlier_approval_useless() {
    let Some(chip) = SoftChip::start("again") else { return };
    let room = chip.room();
    let Some(disk) = disk(&chip, &room) else { return };
    let signer = signer_at(&chip.dir.join("sign.key")).unwrap();
    let values = live(&room).unwrap();
    setup(&room, &disk, PASSWORD, None, 0, &signer, &values).unwrap();
    let (name, at) = counter(&room, place(&disk), false).expect("the counter is made at setup");
    let first = approvals(&json(&disk));
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].2.counter, at, "signed for the value the counter moved to");
    let others: Vec<Vec<(u32, Value)>> = (1..=5u8).map(|i| values.iter().map(|(p, v)| (*p, if *p == 9 { [i; 32] } else { *v })).collect()).collect();
    write_approvals(&room, &disk, &signer, &others).unwrap();
    let now = approvals(&json(&disk));
    assert_eq!(now.len(), approve::MOST_APPROVALS);
    assert_eq!(now[0].2.values, others[0], "the newest first");
    assert!(now.iter().all(|(_, _, a)| a.values != values), "the oldest went");
    let key = keys(&json(&disk)).remove(0).1;
    assert_eq!(unseal_approved(&room, &key.sealed, &key.signer, key.counter, &first[0].2, None).map(drop), Err(Fault::Refused), "an earlier approval put back");
    let ahead = signer.approve(&values, (&name, at + 2)).unwrap();
    assert!(unseal_approved(&room, &key.sealed, &key.signer, key.counter, &ahead, None).is_ok(), "signed for the next value, before the counter moves");
}

#[test]
fn the_older_chip_keys_go_once_the_new_one_has_opened_the_disk() {
    let Some(chip) = SoftChip::start("tidy") else { return };
    let room = chip.room();
    let Some(disk) = disk(&chip, &room) else { return };
    let add = |slot: u32| {
        room.put(&format!("k{slot}"), b"old chip key").unwrap();
        room.tool(&["cryptsetup", "luksAddKey", "--batch-mode", "--key-file=-", "--new-key-slot", &slot.to_string(),
                    "--pbkdf", "pbkdf2", "--pbkdf-force-iterations", "1000", &disk, &format!("k{slot}")], Some(PASSWORD)).unwrap();
    };
    add(1);
    add(2);
    let clevis = crate::luks_chip::made_up::clevis(0, "tpm2", 1);
    let clevis = clevis.split_once(':').unwrap().1;
    import(&room, &disk, clevis).unwrap();
    let pin = super::super::token_json(&Token { slot: 2, public: vec![1], private: vec![2], primary: vec![] });
    import(&room, &disk, &pin).unwrap();
    let stale = super::super::token_json(&Token { slot: 0, public: vec![1], private: vec![2], primary: vec![] });
    import(&room, &disk, &stale).unwrap();
    let signer = signer_at(&chip.dir.join("sign.key")).unwrap();
    let values = live(&room).unwrap();
    let slot = setup(&room, &disk, PASSWORD, None, 0, &signer, &values).unwrap();
    assert_eq!(slots(&disk), [0, 1, 2, slot], "nothing goes before the new key has opened the disk");
    let area = |at: u32| {
        let header: serde_json::Value = serde_json::from_str(&json(&disk)).unwrap();
        let number = |k: &str| header["keyslots"][at.to_string()]["area"][k].as_str().unwrap().parse::<usize>().unwrap();
        (number("offset"), number("size"))
    };
    let bytes = |(offset, size): (usize, usize)| std::fs::read(&disk).unwrap()[offset..offset + size].to_vec();
    let (pin_area, before) = (area(2), bytes(area(2)));
    assert!(tidy(&room, &disk, 0).is_err(), "only a key token's slot counts as opened by the chip");
    assert!(!super::super::moved(&room, &uuid(&disk)), "a move not finished");
    tidy(&room, &disk, slot).unwrap();
    assert!(super::super::moved(&room, &uuid(&disk)), "the chip is told the move is finished before any older key goes");
    let any = room.tool(&["cryptsetup", "open", "--test-passphrase", "--key-file=-", &disk], Some(b"old chip key"));
    assert!(any.is_err(), "a kept copy of the old PIN token's key opens nothing");
    assert_ne!(bytes(pin_area), before, "the old PIN key's slot is written over, not only unlisted");
    assert_eq!(slots(&disk), [0, slot]);
    let header: serde_json::Value = serde_json::from_str(&json(&disk)).unwrap();
    let kinds: Vec<&str> = header["tokens"].as_object().unwrap().values().map(|t| t["type"].as_str().unwrap()).collect();
    assert!(kinds.iter().all(|k| *k == KEY_TOKEN || *k == approve::TOKEN), "{kinds:?}");
    assert!(opens(&room, &disk, 0, PASSWORD));
}

#[test]
fn the_approving_key_is_kept_for_root_alone_and_read_back() {
    let dir = crate::common::files::private_temp("chip-way-key").unwrap();
    let at = dir.join("trindle-boot/sign.key");
    let made = signer_at(&at).unwrap();
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(std::fs::metadata(&at).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(signer_at(&at).unwrap().public_pem(), made.public_pem());
    std::fs::remove_file(&at).unwrap();
    std::os::unix::fs::symlink(dir.join("elsewhere"), &at).unwrap();
    assert_ne!(signer_at(&at).unwrap().public_pem(), made.public_pem(), "a link is replaced, never read");
    assert!(!dir.join("elsewhere").exists());
}

fn older_disk(chip: &SoftChip, room: &Room, pin: bool) -> Option<String> {
    let disk = disk(chip, room)?;
    room.put("k1", b"old chip key").unwrap();
    room.tool(&["cryptsetup", "luksAddKey", "--batch-mode", "--key-file=-", "--new-key-slot", "1",
                "--pbkdf", "pbkdf2", "--pbkdf-force-iterations", "1000", &disk, "k1"], Some(PASSWORD)).unwrap();
    let token = if pin {
        super::super::token_json(&Token { slot: 1, public: vec![1], private: vec![2], primary: vec![] })
    } else {
        crate::luks_chip::made_up::clevis(0, "tpm2", 1).split_once(':').unwrap().1.to_string()
    };
    import(room, &disk, &token).unwrap();
    Some(disk)
}

fn kinds(disk: &str) -> Vec<String> {
    let header: serde_json::Value = serde_json::from_str(&json(disk)).unwrap();
    header["tokens"].as_object().unwrap().values().map(|t| t["type"].as_str().unwrap().to_string()).collect()
}

#[test]
fn a_chip_alone_disk_moves_by_itself_and_its_clevis_slot_is_wiped_once_open() {
    let Some(chip) = SoftChip::start("mv-one") else { return };
    let room = chip.room();
    let Some(disk) = older_disk(&chip, &room, false) else { return };
    let signer = signer_at(&chip.dir.join("keep/sign.key")).unwrap();
    let values = live(&room).unwrap();
    let slot = move_older(&room, &disk, b"old chip key", None, &signer, &values).unwrap();
    assert_eq!(slots(&disk), [0, 1, slot]);
    assert!(opens(&room, &disk, 1, b"old chip key"), "the key this start already has still opens the disk");
    let (key, opened) = open(&room, &json(&disk), &values, None).unwrap();
    assert!(opened == slot && opens(&room, &disk, slot, &key));
    tidy(&room, &disk, opened).unwrap();
    assert_eq!(slots(&disk), [0, slot], "the clevis key's slot is gone once the disk is open");
    assert!(!kinds(&disk).iter().any(|k| k == "clevis"), "{:?}", kinds(&disk));
    assert!(room.tool(&["cryptsetup", "open", "--test-passphrase", "--key-file=-", &disk], Some(b"old chip key")).is_err());
    assert!(opens(&room, &disk, 0, PASSWORD), "the password's slot is never touched");
}

#[test]
fn a_pin_disk_moves_with_its_pin_and_its_old_slot_is_wiped() {
    let Some(chip) = SoftChip::start("mv-pin") else { return };
    let room = chip.room();
    let Some(disk) = older_disk(&chip, &room, true) else { return };
    let signer = signer_at(&chip.dir.join("keep/sign.key")).unwrap();
    let values = live(&room).unwrap();
    let slot = move_older(&room, &disk, b"old chip key", Some("246810"), &signer, &values).unwrap();
    assert_eq!(open(&room, &json(&disk), &values, Some("246810")).map(|(_, s)| s), Ok(slot));
    tidy(&room, &disk, slot).unwrap();
    assert_eq!(slots(&disk), [0, slot]);
    assert!(!kinds(&disk).iter().any(|k| k == super::super::TOKEN));
    assert!(opens(&room, &disk, 0, PASSWORD));
}

#[test]
fn a_power_cut_before_the_new_key_is_proved_leaves_the_older_way() {
    let Some(chip) = SoftChip::start("mv-early") else { return };
    let room = chip.room();
    let Some(disk) = older_disk(&chip, &room, true) else { return };
    let signer = signer_at(&chip.dir.join("keep/sign.key")).unwrap();
    let key = Key { sealed: Token { slot: 5, public: vec![1], private: vec![2], primary: vec![3] }, signer: signer.public_pem().unwrap(), pin: true, keep: 0, counter: approve::COUNTER };
    let mut pending: serde_json::Value = serde_json::from_str(&key_json(&key)).unwrap();
    pending["keyslots"] = serde_json::json!([]);
    pending["pending"] = 5.into();
    import(&room, &disk, &pending.to_string()).unwrap();
    room.put("stray", b"half made").unwrap();
    room.tool(&["cryptsetup", "luksAddKey", "--batch-mode", "--key-file=-", "--new-key-slot", "5",
                "--pbkdf", "pbkdf2", "--pbkdf-force-iterations", "1000", &disk, "stray"], Some(PASSWORD)).unwrap();
    assert_eq!(super::super::counter_name(&room, place(&disk)), None, "the older way is not refused");
    assert!(opens(&room, &disk, 1, b"old chip key"));
    let values = live(&room).unwrap();
    let slot = move_older(&room, &disk, b"old chip key", Some("246810"), &signer, &values).unwrap();
    assert_eq!(slots(&disk), [0, 1, slot]);
    assert!(room.tool(&["cryptsetup", "open", "--test-passphrase", "--key-file=-", &disk], Some(b"half made")).is_err());
    assert_eq!(keys(&json(&disk)).len(), 1, "only the finished key");
}

#[test]
fn a_power_cut_between_the_new_key_proved_and_the_old_slot_wiped_leaves_the_new_way() {
    let Some(chip) = SoftChip::start("mv-late") else { return };
    let room = chip.room();
    let Some(disk) = older_disk(&chip, &room, false) else { return };
    let signer = signer_at(&chip.dir.join("keep/sign.key")).unwrap();
    let values = live(&room).unwrap();
    let slot = setup(&room, &disk, b"old chip key", None, 0, &signer, &values).unwrap();
    let (_, opened) = open(&room, &json(&disk), &values, None).unwrap();
    assert_eq!(opened, slot, "the new way opens the next start");
    tidy(&room, &disk, opened).unwrap();
    assert_eq!(slots(&disk), [0, slot]);
    assert!(!kinds(&disk).iter().any(|k| k == "clevis"));
}

#[test]
fn no_move_when_the_passwords_slot_cannot_be_told() {
    let Some(chip) = SoftChip::start("mv-two") else { return };
    let room = chip.room();
    let Some(disk) = older_disk(&chip, &room, false) else { return };
    room.put("k2", b"another").unwrap();
    room.tool(&["cryptsetup", "luksAddKey", "--batch-mode", "--key-file=-", "--new-key-slot", "2",
                "--pbkdf", "pbkdf2", "--pbkdf-force-iterations", "1000", &disk, "k2"], Some(PASSWORD)).unwrap();
    let signer = signer_at(&chip.dir.join("keep/sign.key")).unwrap();
    assert!(move_older(&room, &disk, b"old chip key", None, &signer, &live(&room).unwrap()).is_err());
    assert_eq!(slots(&disk), [0, 1, 2]);
    assert_eq!(super::super::counter_name(&room, place(&disk)), None);
}

#[test]
fn a_power_cut_after_the_counter_before_the_approvals_leaves_the_older_way() {
    let Some(chip) = SoftChip::start("mv-window") else { return };
    let room = chip.room();
    let Some(disk) = disk(&chip, &room) else { return };
    let (public, private, primary) = super::super::seal(&room, b"old chip key", "2468").unwrap();
    room.put("k1", b"old chip key").unwrap();
    room.tool(&["cryptsetup", "luksAddKey", "--batch-mode", "--key-file=-", "--new-key-slot", "1",
                "--pbkdf", "pbkdf2", "--pbkdf-force-iterations", "1000", &disk, "k1"], Some(PASSWORD)).unwrap();
    let old = Token { slot: 1, public, private, primary };
    import(&room, &disk, &super::super::token_json(&old)).unwrap();
    counter(&room, place(&disk), true).unwrap();
    assert_eq!(super::super::unseal(&room, &uuid(&disk), &old, "2468").unwrap().as_slice(), b"old chip key", "the older way opens the next start");
    let signer = signer_at(&chip.dir.join("keep/sign.key")).unwrap();
    let values = live(&room).unwrap();
    let slot = move_older(&room, &disk, b"old chip key", Some("246810"), &signer, &values).unwrap();
    assert_eq!(super::super::unseal(&room, &uuid(&disk), &old, "2468").unwrap().as_slice(), b"old chip key", "the disk is not open yet");
    tidy(&room, &disk, slot).unwrap();
    assert_eq!(slots(&disk), [0, slot]);
    assert_eq!(super::super::unseal(&room, &uuid(&disk), &old, "2468"), Err(Fault::Refused), "the move is finished: the older way is over");
}

#[test]
fn each_disk_has_its_own_counter_and_its_own_mark() {
    let Some(chip) = SoftChip::start("two-disks") else { return };
    let room = chip.room();
    let (Some(a), Some(b)) = (disk_named(&chip, &room, "a"), disk_named(&chip, &room, "b")) else { return };
    let signer = signer_at(&chip.dir.join("sign.key")).unwrap();
    let values = live(&room).unwrap();
    setup(&room, &a, PASSWORD, None, 0, &signer, &values).unwrap();
    setup(&room, &b, PASSWORD, None, 0, &signer, &values).unwrap();
    write_approvals(&room, &b, &signer, std::slice::from_ref(&values)).unwrap();
    assert!(open(&room, &json(&a), &values, None).is_ok(), "the other disk's approval moved only its own counter");
    assert_ne!(keys(&json(&a))[0].1.counter, keys(&json(&b))[0].1.counter);
    let (public, private, primary) = super::super::seal(&room, b"older key", "2468").unwrap();
    let older = Token { slot: 1, public, private, primary };
    mark_moved(&room, &uuid(&a)).unwrap();
    assert_eq!(super::super::unseal(&room, &uuid(&a), &older, "2468").map(drop), Err(Fault::Refused), "this disk's move is finished");
    assert!(super::super::unseal(&room, &uuid(&b), &older, "2468").is_ok(), "the other disk's older way still opens");
}

#[test]
fn a_counter_made_but_never_raised_is_raised_and_read() {
    let Some(chip) = SoftChip::start("cut-counter") else { return };
    let room = chip.room();
    let Some(disk) = disk(&chip, &room) else { return };
    let at = format!("{:#x}", place(&disk));
    room.tool(&["tpm2_nvdefine", "-Q", &at, "-C", "o", "-s", "8", "-a", COUNTER_ATTRIBUTES], None).unwrap();
    assert!(room.tool(&["tpm2_nvread", "-C", &at, "-s", "8", &at], None).is_err(), "cut before the first raise");
    assert!(counter(&room, place(&disk), false).is_some());
    let signer = signer_at(&chip.dir.join("sign.key")).unwrap();
    let values = live(&room).unwrap();
    setup(&room, &disk, PASSWORD, None, 0, &signer, &values).unwrap();
    assert!(open(&room, &json(&disk), &values, None).is_ok());
}

fn header_with(tokens: &[String]) -> crate::luks_chip::Header {
    let json = format!(r#"{{"keyslots":{{"0":{{}},"1":{{}}}},"tokens":{{{}}}}}"#, tokens.join(","));
    crate::luks_chip::Header { uuid: crate::luks_chip::made_up::UUID.into(), json }
}

fn mark(id: u32, fields: &str) -> String {
    format!(r#""{id}":{{"type":"{KNOWN_TOKEN}",{fields}}}"#)
}

#[test]
fn only_the_disks_own_mark_once_and_of_its_shape_is_a_mark() {
    let uuid = crate::luks_chip::made_up::UUID;
    let clevis = crate::luks_chip::made_up::clevis(0, "tpm2", 1);
    let good = format!(r#""keyslots":[],"uuid":"{uuid}""#);
    let marked = header_with(&[clevis.clone(), mark(1, &good)]);
    assert!(known(&marked) && !waits(&marked));
    assert!(waits(&header_with(&[clevis.clone()])), "the older way and no mark");
    assert!(!waits(&header_with(&[])) && !waits(&header_with(&[mark(1, &good)])), "a disk no chip opens waits for nothing");
    let long = "f".repeat(64 << 10);
    let not_marks = [
        ("another disk's", r#""keyslots":[],"uuid":"1b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b""#.to_string()),
        ("a slot named", format!(r#""keyslots":["0"],"uuid":"{uuid}""#)),
        ("no slots said", format!(r#""uuid":"{uuid}","more":1"#)),
        ("a field more", format!(r#""keyslots":[],"uuid":"{uuid}","more":1"#)),
        ("a long field more", format!(r#""keyslots":[],"uuid":"{uuid}","more":"{long}""#)),
        ("a long UUID", format!(r#""keyslots":[],"uuid":"{uuid}{long}""#)),
        ("a UUID that is no text", r#""keyslots":[],"uuid":7"#.to_string()),
        ("no UUID", r#""keyslots":[],"more":1"#.to_string()),
    ];
    for (why, fields) in not_marks {
        let header = header_with(&[clevis.clone(), mark(1, &fields)]);
        assert!(!known(&header) && waits(&header), "{why}");
    }
    let twice = header_with(&[clevis.clone(), mark(1, &good), mark(2, &good)]);
    assert!(!known(&twice) && waits(&twice), "there twice");
    let mut odd = header_with(&[clevis, mark(1, &good)]);
    odd.uuid = "not a UUID".into();
    assert!(!known(&odd), "a header whose own UUID is not one");
}

#[test]
fn the_mark_is_written_once_and_goes_with_the_older_tokens() {
    let Some(chip) = SoftChip::start("known") else { return };
    let room = chip.room();
    let Some(disk) = older_disk(&chip, &room, false) else { return };
    let header = || read_header(std::fs::File::open(&disk).unwrap()).unwrap();
    assert!(waits(&header()));
    import(&room, &disk, &format!(r#"{{"type":"{KNOWN_TOKEN}","keyslots":[],"uuid":"not this disk"}}"#)).unwrap();
    assert!(waits(&header()), "another disk's mark is none");
    mark_known(&room, &disk).unwrap();
    mark_known(&room, &disk).unwrap();
    assert!(known(&header()) && !waits(&header()));
    assert_eq!(kinds(&disk).iter().filter(|k| *k == KNOWN_TOKEN).count(), 1, "{:?}", kinds(&disk));
    assert_eq!(slots(&disk), [0, 1], "the mark names no slot and takes none");
    let signer = signer_at(&chip.dir.join("keep/sign.key")).unwrap();
    let values = live(&room).unwrap();
    let slot = move_older(&room, &disk, b"old chip key", None, &signer, &values).unwrap();
    assert!(known(&header()), "the move leaves the mark for the step that takes the older keys away");
    tidy(&room, &disk, slot).unwrap();
    assert!(!kinds(&disk).iter().any(|k| k == KNOWN_TOKEN || k == "clevis"), "{:?}", kinds(&disk));
    assert_eq!(slots(&disk), [0, slot]);
}
