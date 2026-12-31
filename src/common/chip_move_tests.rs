use super::super::tests::{cryptsetup, SoftChip};
use super::super::way::{keys, live, signer_at};
use super::*;
use crate::luks_chip::read_header;

const PASSWORD: &[u8] = b"the password";
const PIN: &str = "864213579024";

fn older(chip: &SoftChip, room: &Room) -> Option<String> {
    let tool = cryptsetup()?;
    let disk = chip.dir.join("disk");
    std::fs::File::create(&disk).unwrap().set_len(32 << 20).unwrap();
    let disk = disk.to_str().unwrap().to_string();
    let cheap = ["--pbkdf-memory", "32", "--pbkdf-force-iterations", "4", "--pbkdf-parallel", "1"];
    room.tool(&[&[tool, "luksFormat", "--type", "luks2", "--batch-mode", "--key-file=-"][..], &cheap, &[&disk]].concat(), Some(PASSWORD)).unwrap();
    room.put("k1", b"old chip key").unwrap();
    room.tool(&["cryptsetup", "luksAddKey", "--batch-mode", "--key-file=-", "--new-key-slot", "1",
                "--pbkdf", "pbkdf2", "--pbkdf-force-iterations", "1000", &disk, "k1"], Some(PASSWORD)).unwrap();
    std::fs::remove_file(room.file("k1")).unwrap();
    let token = super::super::token_json(&super::super::Token { slot: 1, public: vec![1], private: vec![2], primary: room.primary().unwrap() });
    room.tool(&["cryptsetup", "token", "import", "--json-file", "-", &disk], Some(token.as_bytes())).unwrap();
    Some(disk)
}

fn header(disk: &str) -> Header {
    read_header(std::fs::File::open(disk).unwrap()).unwrap()
}

fn all_files(dir: &Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            out.extend(all_files(&path));
        } else if entry.file_type().unwrap().is_file() {
            out.push((path.clone(), std::fs::read(&path).unwrap()));
        }
    }
    out
}

fn holds(bytes: &[u8], what: &[u8]) -> bool {
    bytes.windows(what.len()).any(|w| w == what)
}

#[test]
fn the_move_waits_without_a_sound_approving_key() {
    let swap = crate::common::files::private_temp("chip-move-found").unwrap();
    assert!(found_in(&swap).is_none(), "no key: no move this start");
    let at = swap.join("trindle-boot/sign.key");
    let made = signer_at(&at).unwrap();
    assert!(found_in(&swap).is_none(), "no start kept for the move");
    let start: Vec<(u32, super::super::approve::Value)> = super::super::approve::PCRS.iter().map(|p| (*p, [*p as u8; 32])).collect();
    super::super::after::expect(&start, &swap.join("trindle-boot/expected")).unwrap();
    let found = found_in(&swap).unwrap();
    assert_eq!(found.expected, Some(start));
    assert_eq!(found.signer.public_pem(), made.public_pem());
    assert_eq!(found.named, None);
    std::fs::write(swap.join("trindle-boot/storage-key"), "000b20\n").unwrap();
    assert_eq!(found_in(&swap).unwrap().named, Some(vec![0, 0x0b, 0x20]));
    std::fs::write(&at, b"not a key").unwrap();
    assert!(found_in(&swap).is_none(), "an unreadable key: no move");
    std::fs::remove_file(&at).unwrap();
    std::os::unix::fs::symlink(swap.join("elsewhere"), &at).unwrap();
    std::fs::write(swap.join("elsewhere"), made.pkcs8()).unwrap();
    assert!(found_in(&swap).is_none(), "a link is never followed");
    std::fs::remove_file(&at).unwrap();
    std::fs::write(&at, vec![0u8; 8192]).unwrap();
    assert!(found_in(&swap).is_none(), "too big to be a key");
}

#[test]
fn a_pin_disk_moves_and_no_file_holds_the_pin_or_the_keys() {
    let Some(chip) = SoftChip::start("mv-run") else { return };
    let room = chip.room();
    let Some(disk) = older(&chip, &room) else { return };
    let signer = signer_at(&chip.dir.join("keep/sign.key")).unwrap();
    let pkcs8 = signer.pkcs8().to_vec();
    let found = Found { signer, named: None, expected: None };
    let opened = chip.dir.join("note/opened");
    std::fs::create_dir_all(opened.parent().unwrap()).unwrap();
    let values = live(&room).unwrap();
    assert!(move_with(&room, &disk, &header(&disk), b"old chip key", Some(PIN), &found, &values, &opened));
    let slot = keys(&header(&disk).json)[0].1.sealed.slot;
    assert_eq!(std::fs::read_to_string(&opened).unwrap(), format!("{}\n{slot}\n", header(&disk).uuid));
    assert!(room.tool(&["cryptsetup", "open", "--test-passphrase", "--key-file=-", &disk], Some(b"old chip key")).is_ok());
    let (key, _) = way::open(&room, &header(&disk).json, &values, Some(PIN)).unwrap();
    for (path, bytes) in all_files(&chip.dir).into_iter().filter(|(p, _)| !p.starts_with(chip.dir.join("keep")) && *p != Path::new(&disk)) {
        for (what, name) in [(PIN.as_bytes(), "the PIN"), (&pkcs8[..], "the approving key"), (&key[..], "the new key"), (b"old chip key", "the old key")] {
            assert!(!holds(&bytes, what), "{} holds {name}", path.display());
        }
    }
}

#[test]
fn no_move_where_a_pin_token_names_another_storage_key() {
    let Some(chip) = SoftChip::start("mv-named") else { return };
    let room = chip.room();
    let Some(disk) = older(&chip, &room) else { return };
    let found = Found { signer: signer_at(&chip.dir.join("keep/sign.key")).unwrap(), named: Some(vec![0, 0x0b, 1, 2]), expected: None };
    let opened = chip.dir.join("opened");
    let before = header(&disk).json;
    assert!(!move_with(&room, &disk, &header(&disk), b"old chip key", Some(PIN), &found, &live(&room).unwrap(), &opened));
    assert_eq!(header(&disk).json, before, "nothing changed");
    assert!(!opened.exists());
    let found = Found { named: Some(room.primary().unwrap()), ..found };
    assert!(move_with(&room, &disk, &header(&disk), b"old chip key", Some(PIN), &found, &live(&room).unwrap(), &opened), "the recorded name");
}

#[test]
fn a_pin_disk_never_moves_without_a_pin() {
    let Some(chip) = SoftChip::start("mv-nopin") else { return };
    let room = chip.room();
    let Some(disk) = older(&chip, &room) else { return };
    let found = Found { signer: signer_at(&chip.dir.join("keep/sign.key")).unwrap(), named: None, expected: None };
    let before = header(&disk).json;
    assert!(!move_with(&room, &disk, &header(&disk), b"old chip key", None, &found, &live(&room).unwrap(), &chip.dir.join("opened")));
    assert_eq!(header(&disk).json, before);
}
