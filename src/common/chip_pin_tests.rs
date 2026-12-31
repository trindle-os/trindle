use super::*;

fn required() -> bool {
    std::env::var_os("TRINDLE_REQUIRE_CHIP").is_some()
}

fn skip(why: &str, required: bool) {
    eprintln!("skipped: {why}");
    assert!(!required, "TRINDLE_REQUIRE_CHIP is set but {why}");
}

pub(super) fn shim() -> &'static Path {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("trindle-shim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let real = ["/usr/sbin/cryptsetup", "/sbin/cryptsetup"].into_iter().find(|p| Path::new(p).exists()).unwrap_or("cryptsetup");
        let refuse = format!("refuse() {{\n  f=\"{dir}/fail.$1.$(printf %s \"$2\" | tr / _)\"\n  [ -f \"$f\" ] || return 1\n  n=$(cat \"$f\"); [ \"$n\" -gt 0 ] || return 1\n  echo $((n - 1)) > \"$f\"\n}}\n", dir = dir.display());
        let cryptsetup = format!("#!/bin/sh\n{refuse}case \" $* \" in *\" luksKillSlot \"*) kind=kill ;; *\" token import \"*) kind=import ;; *) kind= ;; esac\nif [ -n \"$kind\" ]; then for a in \"$@\"; do refuse \"$kind\" \"$a\" && exit 1; done; fi\nexec {real} \"$@\"\n");
        let tpm = |step: &str, name: &str, code: &str| format!("#!/bin/sh\n{refuse}if refuse {step} \"$TPM2TOOLS_TCTI\"; then\n  echo 'WARNING:esys: Received TPM Error' >&2\n  echo 'ERROR:esys: {name}() Esys Finish ErrorCode ({code})' >&2\n  exit 1\nfi\nexec /usr/bin/tpm2_{step} \"$@\"\n");
        for (name, script) in [("cryptsetup", cryptsetup), ("tpm2_unseal", tpm("unseal", "Esys_Unseal", "0x0000099d")), ("tpm2_create", tpm("create", "Esys_Create", "0x00000921"))] {
            let tool = dir.join(name);
            std::fs::write(&tool, script).unwrap();
            std::fs::set_permissions(&tool, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        }
        std::env::set_var("PATH", format!("{}:{}:/usr/sbin:/sbin", dir.display(), std::env::var("PATH").unwrap_or_default()));
        extern "C" fn tidy() {
            if let Some(d) = DIR.get() {
                let _ = std::fs::remove_dir_all(d);
            }
        }
        // SAFETY: tidy takes no arguments and only removes a folder.
        unsafe { libc::atexit(tidy) };
        dir
    })
}

fn refuse_next(kind: &str, of: &str, times: u32) {
    std::fs::write(shim().join(format!("fail.{kind}.{}", of.replace('/', "_"))), format!("{times}\n")).unwrap();
}

pub(super) fn refuse_creates(tcti: &str, times: u32) {
    refuse_next("create", tcti, times);
}

pub(super) fn refuse_kills(disk: &str, times: u32) {
    refuse_next("kill", disk, times);
}

pub(super) fn refuse_imports(disk: &str, times: u32) {
    refuse_next("import", disk, times);
}

pub(super) fn refuse_unseals(tcti: &str, times: u32) {
    refuse_next("unseal", tcti, times);
}

pub(super) fn cryptsetup() -> Option<&'static str> {
    shim();
    let found = ["/usr/sbin/cryptsetup", "/sbin/cryptsetup"].into_iter().find(|p| Path::new(p).exists());
    if found.is_none() {
        skip("cryptsetup missing", required());
    }
    found
}

pub(super) struct SoftChip {
    pub(super) dir: PathBuf,
    pub(super) tcti: String,
}

impl SoftChip {
    pub(super) fn start(name: &str) -> Option<SoftChip> {
        shim();
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let tpmx = [here.join("target/qemu/tpmx"), here.join("../../../target/qemu/tpmx")].into_iter()
            .find(|d| d.join("usr/bin/swtpm").exists());
        let Some(tpmx) = tpmx.filter(|_| Command::new("tpm2_createprimary").arg("-v").output().is_ok()) else {
            skip("swtpm or tpm2-tools missing (swtpm is looked for in target/qemu/tpmx of this source folder)", required());
            return None;
        };
        let dir = std::env::temp_dir().join(format!("trindle-softchip-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("state")).unwrap();
        let libs = tpmx.join("usr/lib/x86_64-linux-gnu");
        let sock = dir.join("sock");
        let started = Command::new(tpmx.join("usr/bin/swtpm"))
            .env("LD_LIBRARY_PATH", format!("{}:{}", libs.display(), libs.join("swtpm").display()))
            .args(["socket", "--tpm2", "--flags", "not-need-init,startup-clear", "--daemon"])
            .arg("--server").arg(format!("type=unixio,path={}", sock.display()))
            .arg("--ctrl").arg(format!("type=unixio,path={}.ctrl", sock.display()))
            .arg("--tpmstate").arg(format!("dir={}", dir.join("state").display()))
            .arg("--pid").arg(format!("file={}", dir.join("pid").display()))
            .arg("--log").arg(format!("file={},level=20", dir.join("wire").display()))
            .status().unwrap();
        assert!(started.success(), "swtpm did not start");
        Some(SoftChip { tcti: format!("swtpm:path={}", sock.display()), dir })
    }

    pub(super) fn room(&self) -> Room {
        Room::on(&self.dir, &self.tcti).unwrap()
    }

    pub(super) fn change_start(&self) {
        let done = Command::new("tpm2_pcrextend").arg(format!("7:sha256={}", "00".repeat(32)))
            .env("TPM2TOOLS_TCTI", &self.tcti).status().unwrap();
        assert!(done.success());
    }
}

impl Drop for SoftChip {
    fn drop(&mut self) {
        if let Ok(pid) = std::fs::read_to_string(self.dir.join("pid")) {
            let _ = Command::new("kill").arg(pid.trim()).status();
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn a_pin_is_four_to_twelve_digits() {
    for good in ["1234", "000000", "123456789012"] {
        assert!(pin_shaped(good), "{good}");
    }
    for bad in ["", "123", "1234567890123", "12a4", "12 34", "١٢٣٤", "correct horse"] {
        assert!(!pin_shaped(bad), "{bad}");
    }
}

#[test]
fn the_chip_s_answer_is_read_from_its_code() {
    let said = |code: &str| format!("ERROR:esys:... Esys Finish ErrorCode ({code})\nERROR: Unable to run tpm2_unseal");
    assert_eq!(fault(&said("0x0000098e")), Fault::Wrong, "the PIN's HMAC failed");
    assert_eq!(fault(&said("0x000009a2")), Fault::Wrong);
    assert_eq!(fault(&said("0x00000921")), Fault::Locked);
    assert_eq!(fault(&said("0x0000099d")), Fault::Refused, "the policy failed: the start changed");
    assert_eq!(fault("ERROR: Could not load tcti"), Fault::Refused);
}

#[test]
fn only_a_sound_token_is_read() {
    let t = Token { slot: 2, public: vec![1, 2, 3], private: vec![4, 5], primary: vec![6] };
    let header = |tokens: &str| format!(r#"{{"keyslots":{{}},"tokens":{{{tokens}}}}}"#);
    assert_eq!(token(&header(&format!(r#""0":{}"#, token_json(&t)))), Some(t));
    let bad = [
        r#""0":{"type":"trindle-tpm2-pin","keyslots":["2"],"tpm2-public":"0102","tpm2-private":"zz"}"#,
        r#""0":{"type":"trindle-tpm2-pin","keyslots":["40"],"tpm2-public":"0102","tpm2-private":"0405"}"#,
        r#""0":{"type":"trindle-tpm2-pin","keyslots":["1","2"],"tpm2-public":"0102","tpm2-private":"0405"}"#,
        r#""0":{"type":"trindle-tpm2-pin","keyslots":["2"],"tpm2-public":"","tpm2-private":"0405"}"#,
        r#""0":{"type":"clevis","keyslots":["2"],"tpm2-public":"0102","tpm2-private":"0405"}"#,
    ];
    for tokens in bad {
        assert_eq!(token(&header(tokens)), None, "{tokens}");
    }
    let huge = format!(r#""0":{{"type":"trindle-tpm2-pin","keyslots":["2"],"tpm2-public":"{}","tpm2-private":"0405"}}"#, "00".repeat(MOST_BLOB + 1));
    assert_eq!(token(&header(&huge)), None, "too big to be the chip's");
    assert_eq!(token("not json"), None);
}

#[test]
fn an_older_pin_token_is_refused_once_the_move_is_finished() {
    let header = |tokens: &str| format!(r#"{{"keyslots":{{}},"tokens":{{{tokens}}}}}"#);
    let old = r#""0":{"type":"trindle-tpm2-pin","keyslots":["2"],"tpm2-public":"0102","tpm2-private":"0405"}"#;
    let beside = format!(r#"{old},"1":{{"type":"{}","keyslots":["3"]}}"#, approve::TOKEN);
    assert_eq!(token(&header(&beside)), token(&header(old)), "the header does not say whether the disk moved");
    let Some(chip) = SoftChip::start("moved") else { return };
    let room = chip.room();
    let (public, private, primary) = seal(&room, b"the disk key", "246810").unwrap();
    let nameless = Token { slot: 1, public: public.clone(), private: private.clone(), primary: Vec::new() };
    let named = Token { slot: 1, public, private, primary };
    for t in [&named, &nameless] {
        assert_eq!(unseal(&room, "test-disk", t, "246810").unwrap().as_slice(), b"the disk key", "a disk not yet moved opens as before");
        assert!(loads(&room, "test-disk", t), "the sealed object loads without its PIN");
    }
    let other = Token { slot: 1, public: named.public.clone(), private: named.private.clone(), primary: vec![0x00, 0x0b, 9, 9] };
    assert!(!loads(&room, "test-disk", &other), "named for another storage key");
    chip.counter(&room);
    for t in [&named, &nameless] {
        assert_eq!(unseal(&room, "test-disk", t, "246810").unwrap().as_slice(), b"the disk key", "a move not finished leaves the older way");
    }
    way::mark_moved(&room, "test-disk").unwrap();
    assert!(moved(&room, "test-disk"));
    for t in [&named, &nameless] {
        assert_eq!(unseal(&room, "test-disk", t, "246810"), Err(Fault::Refused), "the chip says the move is finished: the older way is over");
        assert!(!loads(&room, "test-disk", t), "nor is it proven to open");
    }
}

#[test]
fn a_mark_that_cannot_be_read_ends_the_older_way() {
    let Some(chip) = SoftChip::start("mark-doubt") else { return };
    let room = chip.room();
    let (public, private, primary) = seal(&room, b"the disk key", "246810").unwrap();
    let t = Token { slot: 1, public, private, primary };
    assert!(!moved(&room, "doubt-disk"), "the chip says no mark is there");
    for d in ["lost", "slow"] {
        std::fs::create_dir_all(chip.dir.join(d)).unwrap();
    }
    let lost = Room::on(&chip.dir.join("lost"), "swtpm:path=/nonexistent/chip").unwrap();
    assert!(moved(&lost, "doubt-disk"), "a chip that does not answer");
    assert_eq!(unseal(&lost, "doubt-disk", &t, "246810"), Err(Fault::Refused));
    let slow = Room::on(&chip.dir.join("slow"), &chip.tcti).unwrap().limited(std::time::Duration::ZERO);
    assert!(moved(&slow, "doubt-disk"), "a read stopped by its time limit");
    way::mark_moved(&room, "doubt-disk").unwrap();
    way::mark_moved(&room, "doubt-disk").unwrap();
    assert!(moved(&room, "doubt-disk"), "made once, and made again is no fault");
}

#[test]
fn the_chip_gives_the_key_for_the_pin_and_this_start_alone() {
    let Some(chip) = SoftChip::start("seal") else { return };
    let room = chip.room();
    let secret = b"0123456789abcdef0123456789abcdef";
    let (public, private, primary) = seal(&room, secret, "2468").unwrap();
    let t = Token { slot: 1, public, private, primary };
    assert_eq!(unseal(&room, "test-disk", &t, "2468").unwrap().as_slice(), secret);
    assert_eq!(unseal(&room, "test-disk", &t, "1357").unwrap_err(), Fault::Wrong);
    assert_eq!(unseal(&room, "test-disk", &t, "2468").unwrap().as_slice(), secret, "one wrong PIN is not a lockout");
    // The software chip allows three wrong in a row.
    let _ = unseal(&room, "test-disk", &t, "1111");
    let _ = unseal(&room, "test-disk", &t, "2222");
    assert_eq!(unseal(&room, "test-disk", &t, "2468").unwrap_err(), Fault::Locked);
    let other = SoftChip::start("changed").unwrap();
    let room = other.room();
    let (public, private, primary) = seal(&room, secret, "2468").unwrap();
    other.change_start();
    assert_eq!(unseal(&room, "test-disk", &Token { slot: 1, public, private, primary }, "2468").unwrap_err(), Fault::Refused);
}

#[test]
fn enrolling_adds_a_slot_the_chip_opens_and_keeps_the_password() {
    let Some(chip) = SoftChip::start("enrol") else { return };
    let Some(tool) = cryptsetup() else { return };
    let disk = chip.dir.join("disk");
    std::fs::File::create(&disk).unwrap().set_len(32 << 20).unwrap();
    let disk = disk.to_str().unwrap();
    let cheap = ["--pbkdf-memory", "32", "--pbkdf-force-iterations", "4", "--pbkdf-parallel", "1"];
    let room = chip.room();
    room.tool(&[&[tool, "luksFormat", "--type", "luks2", "--batch-mode", "--key-file=-"][..], &cheap, &[disk]].concat(), Some(b"the password")).unwrap();
    assert_eq!(enrol(&room, disk, b"wrong", "2468", 0).map_err(|_| ()), Err(()), "a wrong password adds nothing");
    let json = || read_header(std::fs::File::open(disk).unwrap()).unwrap().json;
    assert_eq!(token(&json()), None);
    assert_eq!(enrol(&room, disk, b"the password", "2468", 0), Ok(Enrolled::Alone));
    assert_eq!(enrol(&room, disk, b"the password", "1357", 0), Ok(Enrolled::Alone));
    let t = token(&json()).unwrap();
    assert_eq!(old_tokens(&json()).len(), 1, "the first PIN's token and slot are gone");
    let key = unseal(&room, "test-disk", &t, "1357").unwrap();
    let opens = |slot: &str, key: &[u8]| room.tool(&[tool, "open", "--test-passphrase", "--key-slot", slot, "--key-file=-", disk], Some(key)).is_ok();
    assert!(opens(&t.slot.to_string(), &key), "the chip's key opens its slot");
    assert!(opens("0", b"the password"), "the password's slot is untouched");
    assert_eq!(unseal(&room, "test-disk", &t, "2468").unwrap_err(), Fault::Wrong, "the old PIN no longer counts");
}

#[test]
fn the_slot_the_password_opens_stays_even_where_a_pin_token_names_it() {
    let Some(chip) = SoftChip::start("stale") else { return };
    let Some(tool) = cryptsetup() else { return };
    let disk = chip.dir.join("disk");
    std::fs::File::create(&disk).unwrap().set_len(32 << 20).unwrap();
    let disk = disk.to_str().unwrap();
    let cheap = ["--pbkdf-memory", "32", "--pbkdf-force-iterations", "4", "--pbkdf-parallel", "1"];
    let room = chip.room();
    room.tool(&[&[tool, "luksFormat", "--type", "luks2", "--batch-mode", "--key-file=-"][..], &cheap, &[disk]].concat(), Some(b"the password")).unwrap();
    let stale = Token { slot: 0, public: vec![1], private: vec![2], primary: Vec::new() };
    room.tool(&[tool, "token", "import", "--json-file", "-", disk], Some(token_json(&stale).as_bytes())).unwrap();
    let opened = password_slot(&room, disk, b"the password").unwrap();
    assert_eq!(opened, 0);
    assert_eq!(enrol(&room, disk, b"the password", "2468", opened), Ok(Enrolled::Alone));
    let opens = |slot: &str, key: &[u8]| room.tool(&[tool, "open", "--test-passphrase", "--key-slot", slot, "--key-file=-", disk], Some(key)).is_ok();
    assert!(opens("0", b"the password"), "the password's slot is still there");
    let json = read_header(std::fs::File::open(disk).unwrap()).unwrap().json;
    assert_eq!(old_tokens(&json).len(), 1, "only the new PIN's token is left");
    assert_ne!(token(&json).unwrap().slot, 0);
}

#[test]
fn only_stale_tokens_go_and_never_the_password_s_slot_or_the_new_one() {
    let header = r#"{"tokens":{"0":{"type":"trindle-tpm2-pin","keyslots":["0"]},"1":{"type":"trindle-tpm2-pin","keyslots":["2"]},
                    "3":{"type":"trindle-tpm2-pin","keyslots":["5"]},"4":{"type":"clevis","keyslots":["1"]}}}"#;
    let mut gone = to_remove(header, 0, 5);
    gone.sort();
    assert_eq!(gone, [(0, None), (1, Some(2)), (3, None)]);
}

#[test]
fn the_slot_the_password_opened_is_read_from_cryptsetup() {
    assert_eq!(slot_opened("No usable token is available.\nKey slot 3 unlocked.\nCommand successful.\n"), Some(3));
    assert_eq!(slot_opened("Command successful.\n"), None);
}

#[test]
fn a_skipped_chip_test_says_so_and_fails_where_the_chip_is_required() {
    skip("swtpm missing", false);
    let required = std::panic::catch_unwind(|| skip("swtpm missing", true));
    let message = required.unwrap_err().downcast::<String>().unwrap();
    assert!(message.contains("TRINDLE_REQUIRE_CHIP") && message.contains("swtpm missing"), "{message}");
}

fn bound() -> String {
    format!("sha256:{}", approve::PCRS.map(|p| p.to_string()).join(","))
}

impl SoftChip {
    pub(super) fn pcrs(&self, room: &Room) -> Vec<(u32, approve::Value)> {
        let _ = std::fs::remove_file(room.0.join("pcrs"));
        room.tool(&["tpm2_pcrread", "-Q", &bound(), "-o", "pcrs"], None).unwrap();
        let all = std::fs::read(room.0.join("pcrs")).unwrap();
        approve::PCRS.iter().zip(all.chunks(32)).map(|(p, v)| (*p, v.try_into().unwrap())).collect()
    }

    pub(super) fn counter(&self, room: &Room) {
        let at = format!("{:#x}", approve::COUNTER);
        room.tool(&["tpm2_nvdefine", "-Q", &at, "-C", "o", "-s", "8", "-a", "ownerread|ownerwrite|authread|nt=counter|no_da"], None).unwrap();
        self.raise(room);
    }

    pub(super) fn raise(&self, room: &Room) {
        room.tool(&["tpm2_nvincrement", "-Q", "-C", "o", &format!("{:#x}", approve::COUNTER)], None).unwrap();
    }

    pub(super) fn extend(&self, pcr: u32) {
        let done = Command::new("tpm2_pcrextend").arg(format!("{pcr}:sha256={}", "11".repeat(32)))
            .env("TPM2TOOLS_TCTI", &self.tcti).status().unwrap();
        assert!(done.success());
    }
}

#[test]
fn trindles_policy_sums_are_the_chips_own() {
    let Some(chip) = SoftChip::start("sums") else { return };
    let room = chip.room();
    chip.extend(9);
    let values = chip.pcrs(&room);
    room.tool(&["tpm2_startauthsession", "-S", "session.ctx"], None).unwrap();
    room.tool(&["tpm2_policypcr", "-Q", "-S", "session.ctx", "-l", &bound(), "-L", "by-chip"], None).unwrap();
    assert_eq!(std::fs::read(room.0.join("by-chip")).unwrap(), approve::pcr_policy(&values));
    chip.counter(&room);
    room.put("most", &5u64.to_be_bytes()).unwrap();
    let at = format!("{:#x}", approve::COUNTER);
    room.tool(&["tpm2_policynv", "-Q", "-S", "session.ctx", "-i", "most", "-C", &at, &at, "ule", "-L", "by-chip"], None).unwrap();
    room.end_session();
    let name = counter_name(&room, approve::COUNTER).unwrap();
    assert_eq!(std::fs::read(room.0.join("by-chip")).unwrap(), approve::counter_policy(approve::pcr_policy(&values), &name, 5));
}

#[test]
fn an_approved_start_opens_and_a_changed_or_superseded_one_does_not() {
    let Some(chip) = SoftChip::start("approved") else { return };
    let room = chip.room();
    chip.counter(&room);
    let signer = approve::Signer::make().unwrap();
    let pem = signer.public_pem().unwrap();
    let name = counter_name(&room, approve::COUNTER).unwrap();
    for pin in [None, Some("246810")] {
        let (public, private, primary) = seal_approved(&room, b"the disk key", &pem, pin).unwrap();
        let token = Token { slot: 1, public, private, primary };
        let now = chip.pcrs(&room);
        let ok = signer.approve(&now, (&name, 1)).unwrap();
        assert_eq!(unseal_approved(&room, &token, &pem, approve::COUNTER, &ok, pin).unwrap().as_slice(), b"the disk key", "{pin:?}");
        if let Some(pin) = pin {
            assert_eq!(unseal_approved(&room, &token, &pem, approve::COUNTER, &ok, Some(&format!("{pin}1"))), Err(Fault::Wrong));
        }
        let mut forged = ok.clone();
        forged.values[0].1[0] ^= 1;
        assert_eq!(unseal_approved(&room, &token, &pem, approve::COUNTER, &forged, pin), Err(Fault::Refused), "values the key never signed");
        let other = approve::Signer::make().unwrap().approve(&now, (&name, 1)).unwrap();
        assert_eq!(unseal_approved(&room, &token, &pem, approve::COUNTER, &other, pin), Err(Fault::Refused), "another key's approval");
    }
    let (public, private, primary) = seal_approved(&room, b"the disk key", &pem, None).unwrap();
    let token = Token { slot: 1, public, private, primary };
    let ok = signer.approve(&chip.pcrs(&room), (&name, 1)).unwrap();
    chip.raise(&room);
    assert_eq!(unseal_approved(&room, &token, &pem, approve::COUNTER, &ok, None), Err(Fault::Refused), "the counter moved past it");
    let ok = signer.approve(&chip.pcrs(&room), (&name, 2)).unwrap();
    assert!(unseal_approved(&room, &token, &pem, approve::COUNTER, &ok, None).is_ok());
    chip.extend(8);
    assert_eq!(unseal_approved(&room, &token, &pem, approve::COUNTER, &ok, None), Err(Fault::Refused), "the start changed");
}

impl SoftChip {
    fn wire(&self) -> Vec<u8> {
        let text = std::fs::read_to_string(self.dir.join("wire")).unwrap_or_default();
        text.lines().flat_map(|l| {
            let bytes: Option<Vec<u8>> = l.split_whitespace().map(|b| u8::from_str_radix(b, 16).ok().filter(|_| b.len() == 2)).collect();
            bytes.filter(|b| !b.is_empty()).unwrap_or_else(|| vec![b'|'])
        }).collect()
    }

    fn commands_after(&self, from: usize) -> Vec<u32> {
        let text = std::fs::read_to_string(self.dir.join("wire")).unwrap_or_default();
        let mut seen = 0;
        let mut out = Vec::new();
        let mut lines = text.lines();
        while let Some(l) = lines.next() {
            if l.trim_start().starts_with("SWTPM_IO_Read") {
                let first: Vec<u8> = lines.next().unwrap_or("").split_whitespace().filter_map(|b| u8::from_str_radix(b, 16).ok()).collect();
                if seen >= from && first.len() >= 10 {
                    out.push(u32::from_be_bytes([first[6], first[7], first[8], first[9]]));
                }
                seen += 1;
            }
        }
        out
    }

    fn sent(&self) -> usize {
        std::fs::read_to_string(self.dir.join("wire")).unwrap_or_default().lines().filter(|l| l.trim_start().starts_with("SWTPM_IO_Read")).count()
    }
}

fn holds(all: &[u8], part: &[u8]) -> bool {
    all.windows(part.len()).any(|w| w == part)
}

const UNSEAL: u32 = 0x15e;
const LOAD: u32 = 0x157;

#[test]
fn the_key_and_the_pin_never_cross_the_wires_readable() {
    let Some(chip) = SoftChip::start("wire") else { return };
    let room = chip.room();
    let (key, pin) = (b"QQ-the-disk-key-QQ".as_slice(), "246810");
    let (public, private, primary) = seal(&room, key, pin).unwrap();
    let token = Token { slot: 1, public, private, primary };
    assert_eq!(unseal(&room, "test-disk", &token, pin).unwrap().as_slice(), key);
    let signer = approve::Signer::make().unwrap();
    let pem = signer.public_pem().unwrap();
    let (public, private, primary) = seal_approved(&room, key, &pem, Some(pin)).unwrap();
    let approved = Token { slot: 1, public, private, primary };
    chip.counter(&room);
    let ok = signer.approve(&chip.pcrs(&room), (&counter_name(&room, approve::COUNTER).unwrap(), 1)).unwrap();
    assert_eq!(unseal_approved(&room, &approved, &pem, approve::COUNTER, &ok, Some(pin)).unwrap().as_slice(), key);
    let wire = chip.wire();
    assert!(chip.commands_after(0).contains(&UNSEAL), "the recording holds the steps");
    assert!(!holds(&wire, key), "the key");
    assert!(!holds(&wire, pin.as_bytes()), "the PIN");
    assert!(!holds(&wire, &auth(pin)), "the PIN's hash");
}

#[test]
fn a_storage_key_other_than_the_recorded_one_is_sent_nothing() {
    let Some(chip) = SoftChip::start("not-ours") else { return };
    let room = chip.room();
    let (public, private, mut primary) = seal(&room, b"the disk key", "246810").unwrap();
    primary[5] ^= 1;
    let token = Token { slot: 1, public, private, primary };
    let from = chip.sent();
    assert_eq!(unseal(&room, "test-disk", &token, "246810"), Err(Fault::Refused));
    let asked = chip.commands_after(from);
    assert!(!asked.contains(&LOAD) && !asked.contains(&UNSEAL), "{asked:x?}");
}

#[test]
fn a_room_file_is_overwritten_before_it_goes() {
    let under = std::env::temp_dir().join(format!("trindle-wipe-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&under);
    std::fs::create_dir_all(&under).unwrap();
    let room = Room::on(&under, "none").unwrap();
    let seen = |name: &str, peek: &str| {
        let peek = under.join(peek);
        room.put(name, b"held for one step").unwrap();
        std::fs::hard_link(room.file(name), &peek).unwrap();
        peek
    };
    let named = seen("new-key", "peek-named");
    room.wipe("new-key");
    assert!(!room.file("new-key").exists());
    assert_eq!(std::fs::read(&named).unwrap(), vec![0u8; 17], "wiped by name");
    let left = seen("secret", "peek-left");
    drop(room);
    assert_eq!(std::fs::read(&left).unwrap(), vec![0u8; 17], "wiped as the room went");
    let _ = std::fs::remove_dir_all(&under);
}

#[test]
fn a_step_that_hangs_is_stopped_at_its_limit() {
    let under = std::env::temp_dir().join(format!("trindle-hang-{}", std::process::id()));
    std::fs::create_dir_all(&under).unwrap();
    let room = Room::on(&under, "none").unwrap().limited(Duration::from_millis(200));
    let (room, failed) = crate::common::test_clock::prompt(5_000, move || {
        let failed = room.tool(&["sleep", "600"], None).is_err();
        (room, failed)
    }).expect("the step was stopped at its limit");
    assert!(failed);
    assert_eq!(room.tool(&["printf", "said"], None).unwrap().as_slice(), b"said", "a step that ends in time is read whole");
    drop(room);
    let _ = std::fs::remove_dir_all(&under);
}
