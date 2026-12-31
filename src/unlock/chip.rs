//! Why the box is up on a disk the TPM chip is meant to open.

use trindle_shared::boot_measure;
use trindle_shared::chip_pin::approve::Value;
use trindle_shared::chip_pin::{self, code, pin_shaped, way, Enrolled, Fault, Room, Token};
use trindle_shared::luks_chip::{chip_seen, leave, has_chip_key, read_header, valid_uuid, REFUSED, WAITING_KEY, WAITING_PIN};
use trindle_toolkit::t;

use crate::keys::Secret;

const PIN_TRIES: u32 = 3;
const ROOM: &str = "/run";

pub struct Way {
    json: String,
    uuid: String,
    now: Option<Vec<(u32, Value)>>,
}

pub fn way(device: Option<&str>) -> Option<Way> {
    let header = read_header(std::fs::File::open(device?).ok()?)?;
    if way::keys(&header.json).is_empty() || !chip_seen() {
        return None;
    }
    Some(Way { now: way::now_at_start(std::path::Path::new(boot_measure::PCR_DIR)), json: header.json, uuid: header.uuid })
}

impl Way {
    fn has(&self, pin: bool) -> bool {
        way::keys(&self.json).iter().any(|(_, k)| k.pin == pin)
    }

    pub fn pin(&self) -> bool {
        self.has(true)
    }

    pub fn older_left(&self) -> bool {
        has_chip_key(&self.json) || chip_pin::token(&self.json).is_some()
    }

    pub fn approved(&self) -> bool {
        let all = way::approvals(&self.json);
        self.now.as_ref().is_some_and(|now| !way::matching(&all, now).is_empty())
    }

    pub fn quiet(&self) -> Option<Secret> {
        if !self.has(false) {
            return None;
        }
        self.open(None).ok()
    }

    fn open(&self, pin: Option<&str>) -> Result<Secret, Fault> {
        let now = self.now.as_ref().ok_or(Fault::Refused)?;
        let room = Room::new(std::path::Path::new(ROOM)).map_err(|_| Fault::Refused)?;
        let (key, slot) = way::open(&room, &self.json, now, pin)?;
        if valid_uuid(&self.uuid) {
            leave(std::path::Path::new(way::OPENED), &format!("{}\n{slot}\n", self.uuid));
        }
        Ok(key)
    }

    pub fn code(&self) -> Option<Shown> {
        let (_, c) = code::code(&self.json)?;
        let room = Room::new(std::path::Path::new(ROOM)).ok()?;
        Some(Shown { secret: code::secret(&room, &self.json, &self.uuid, self.now.as_ref()?)?, clock: c.clock })
    }

    pub fn refused(&self) -> String {
        if valid_uuid(&self.uuid) {
            leave_refused(&self.uuid);
        }
        changed(code::code(&self.json).is_some())
    }
}

pub struct Shown {
    secret: Secret,
    clock: code::Clock,
}

impl Shown {
    pub fn at(&self, read: u64) -> String {
        trindle_shared::phone_code::shown(trindle_shared::phone_code::code(&self.secret, self.clock.utc(read)))
    }
}

pub enum Sealed {
    Old(Token, String),
    New(Way),
}

pub struct Pin {
    pub sealed: Sealed,
    pub disk: Option<String>,
    pub wrong: u32,
}

pub enum Tried {
    Key(Secret),
    Older(Secret),
    Password,
    Again,
    Instead(String),
}

pub fn pin_token(device: Option<&str>) -> Option<(Token, String)> {
    let header = read_header(std::fs::File::open(device?).ok()?)?;
    let token = named_token(&header.json).filter(|_| chip_seen())?;
    (!older_over(&header.uuid)).then_some((token, header.uuid))
}

fn named_token(json: &str) -> Option<Token> {
    chip_pin::token(json).filter(|t| !t.primary.is_empty())
}

pub fn older_over(uuid: &str) -> bool {
    chip_seen() && Room::new(std::path::Path::new(ROOM)).ok().is_none_or(|room| chip_pin::moved(&room, uuid))
}

impl Pin {
    pub fn start(sealed: Sealed, disk: Option<String>) -> Pin {
        Pin::start_after(sealed, disk, tried())
    }

    fn start_after(sealed: Sealed, disk: Option<String>, tried: u32) -> Pin {
        Pin { sealed, disk, wrong: tried }
    }

    fn count_wrong(&mut self) -> Tried {
        self.wrong += 1;
        if self.wrong < PIN_TRIES { Tried::Again } else { Tried::Instead(t!("unlock-pin-too-many").into()) }
    }

    pub fn try_pin(&mut self, typed: &str) -> Tried {
        if !self.shaped(typed) {
            return Tried::Password;
        }
        let given = match &self.sealed {
            Sealed::Old(token, uuid) => Room::new(std::path::Path::new(ROOM)).map_err(|_| Fault::Refused)
                .and_then(|room| chip_pin::unseal(&room, uuid, token, typed)),
            Sealed::New(way) => way.open(Some(typed)),
        };
        self.answer(given)
    }

    fn answer(&mut self, given: Result<Secret, Fault>) -> Tried {
        match given {
            Ok(key) => tried_key(&self.sealed, key),
            Err(Fault::Wrong) => self.count_wrong(),
            Err(Fault::Locked) => Tried::Instead(t!("unlock-pin-locked").into()),
            Err(Fault::Refused) => Tried::Instead(match &self.sealed {
                Sealed::New(way) => way.refused(),
                Sealed::Old(..) => note(self.disk.as_deref()).unwrap_or_else(|| why(true, true).unwrap_or_default()),
            }),
        }
    }

    fn shaped(&self, typed: &str) -> bool {
        match self.sealed {
            Sealed::Old(..) => pin_shaped(typed),
            Sealed::New(_) => way::new_pin_shaped(typed),
        }
    }
}

fn tried_key(sealed: &Sealed, key: Secret) -> Tried {
    match sealed {
        Sealed::Old(..) => Tried::Older(key),
        Sealed::New(_) => Tried::Key(key),
    }
}

#[derive(Default)]
pub struct NewPin {
    first: Option<zeroize::Zeroizing<String>>,
}

pub enum Asked {
    Again,
    Pin(zeroize::Zeroizing<String>),
    Skip,
}

impl NewPin {
    pub fn title(&self) -> &'static str {
        if self.first.is_some() { t!("unlock-new-pin-again") } else { t!("unlock-new-pin") }
    }

    pub fn enter(&mut self, typed: &str) -> Asked {
        if !way::new_pin_shaped(typed) {
            return Asked::Skip;
        }
        match self.first.take() {
            None => {
                self.first = Some(zeroize::Zeroizing::new(typed.to_string()));
                Asked::Again
            }
            Some(first) if *first == typed => Asked::Pin(first),
            Some(_) => Asked::Skip,
        }
    }
}

pub fn enrol_first(device: Option<&str>) -> std::process::ExitCode {
    let Some(device) = device.filter(|d| d.starts_with("/dev/disk/by-uuid/") && valid_uuid(&d[18..])) else {
        eprintln!("usage: trindle-unlock --pin-enrol /dev/disk/by-uuid/UUID");
        return std::process::ExitCode::FAILURE;
    };
    let password = zeroize::Zeroizing::new(std::fs::read(WAITING_KEY).unwrap_or_default());
    let pin = zeroize::Zeroizing::new(std::fs::read_to_string(WAITING_PIN).unwrap_or_default());
    let done = Room::new(std::path::Path::new(ROOM)).and_then(|room| {
        let opened = chip_pin::password_slot(&room, device, &password)?;
        chip_pin::enrol(&room, device, &password, pin.trim(), opened)
    });
    match done {
        Ok(Enrolled::Alone) => std::process::ExitCode::SUCCESS,
        Ok(Enrolled::OldKept) => {
            eprintln!("the chip is set up; an earlier PIN key could not be removed");
            std::process::ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("the chip was not set up: {why}");
            std::process::ExitCode::FAILURE
        }
    }
}

pub fn pin_sealed(way: Option<Way>, device: Option<&str>) -> Option<Sealed> {
    pin_sealed_from(way, pin_token(device))
}

fn pin_sealed_from(way: Option<Way>, old: Option<(Token, String)>) -> Option<Sealed> {
    match way {
        Some(w) if w.pin() && w.approved() => Some(Sealed::New(w)),
        _ => old.map(|(t, uuid)| Sealed::Old(t, uuid)),
    }
}

pub fn tried() -> u32 {
    tried_from(std::env::var("CRYPTTAB_TRIED").ok().as_deref())
}

fn tried_from(value: Option<&str>) -> u32 {
    value.and_then(|n| n.trim().parse().ok()).unwrap_or(0)
}

fn for_the_chip(typed: &str, tried: u32) -> bool {
    tried < PIN_TRIES && pin_shaped(typed)
}

pub fn plain_question(asked: &str, tried: u32) -> String {
    if tried < PIN_TRIES {
        return asked.to_string();
    }
    format!("{}\n{}", t!("unlock-pin-too-many"), t!("unlock-title-encryption"))
}

pub fn pin_or_password(device: Option<&str>, typed: Secret, tried: u32) -> Secret {
    let Some(text) = std::str::from_utf8(&typed).ok().filter(|t| for_the_chip(t, tried)) else { return typed };
    match pin_sealed(way(device), device).map(|sealed| (Pin { sealed, disk: None, wrong: tried }).try_pin(text)) {
        Some(Tried::Key(key)) => key,
        Some(Tried::Older(key)) => crate::moving::moved(device, key, Some(text).filter(|t| way::new_pin_shaped(t))).unwrap_or(typed),
        _ => typed,
    }
}

pub fn note(device: Option<&str>) -> Option<String> {
    let header = read_header(std::fs::File::open(device?).ok()?)?;
    let seen = chip_seen();
    let line = why(has_chip_key(&header.json) || chip_pin::token(&header.json).is_some(), seen)?;
    if seen && valid_uuid(&header.uuid) {
        leave_refused(&header.uuid);
    }
    Some(line)
}

pub fn why(chip_key: bool, chip_seen: bool) -> Option<String> {
    let (why, fix) = match (chip_key, chip_seen) {
        (false, _) => return None,
        (true, false) => (t!("unlock-chip-missing"), t!("unlock-chip-missing-fix")),
        (true, true) => (t!("unlock-chip-refused"), t!("unlock-chip-refused-fix")),
    };
    Some(format!("{why}\n{fix}"))
}

pub fn changed(code: bool) -> String {
    if code {
        format!("{}\n{}", t!("unlock-code-missing"), t!("unlock-code-missing-fix"))
    } else {
        format!("{}\n{}", t!("unlock-start-changed"), t!("unlock-start-changed-fix"))
    }
}

fn leave_refused(uuid: &str) {
    leave(std::path::Path::new(REFUSED), &format!("{uuid}\n"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn old_token() -> Token {
        Token { slot: 1, public: vec![1], private: vec![2], primary: vec![3] }
    }

    #[test]
    fn a_pin_token_naming_no_storage_key_is_not_asked_for_the_pin() {
        let header = |primary: &str| format!(r#"{{"keyslots":{{}},"tokens":{{"0":{{"type":"trindle-tpm2-pin","keyslots":["1"],"tpm2-public":"01","tpm2-private":"02"{primary}}}}}}}"#);
        assert_eq!(named_token(&header("")), None);
        assert_eq!(named_token(&header(r#","tpm2-primary":"0b""#)).map(|t| t.primary), Some(vec![0x0b]));
    }

    #[test]
    fn a_start_the_chip_refused_never_leads_to_a_move() {
        let old = || Token { slot: 1, public: vec![1], private: vec![2], primary: vec![3] };
        for fault in [Fault::Refused, Fault::Wrong, Fault::Locked] {
            let mut pin = Pin::start_after(Sealed::Old(old(), String::new()), None, 0);
            let said = format!("{fault:?}");
            assert!(!matches!(pin.answer(Err(fault)), Tried::Older(_) | Tried::Key(_)), "{said}");
        }
        let mut pin = Pin::start_after(Sealed::Old(old(), String::new()), None, 0);
        assert!(matches!(pin.answer(Ok(Secret::new(b"key".to_vec()))), Tried::Older(_)), "only a right PIN of the older way");
        assert!(matches!(tried_key(&Sealed::New(made_up_way(true, true)), Secret::new(b"key".to_vec())), Tried::Key(_)));
    }

    #[test]
    fn a_move_cut_short_still_asks_for_the_older_pin() {
        let old = old_token();
        assert!(matches!(pin_sealed_from(Some(made_up_way(true, false)), Some((old, String::new()))), Some(Sealed::Old(..))));
        assert!(matches!(pin_sealed_from(Some(made_up_way(true, true)), None), Some(Sealed::New(_))));
        assert!(pin_sealed_from(Some(made_up_way(true, false)), None).is_none());
        assert!(!made_up_way(true, false).older_left());
        let mut cut = made_up_way(false, false);
        cut.json = cut.json.replace(r#""tokens":{"#, r#""tokens":{"9":{"type":"trindle-tpm2-pin","keyslots":["2"],"tpm2-public":"0102","tpm2-private":"0405"},"#);
        assert!(cut.older_left(), "{}", cut.json);
    }

    #[test]
    fn a_new_pin_is_asked_for_twice_and_anything_else_skips_the_move() {
        let mut asked = NewPin::default();
        assert_eq!(asked.title(), t!("unlock-new-pin"));
        assert!(matches!(asked.enter("246810"), Asked::Again));
        assert_eq!(asked.title(), t!("unlock-new-pin-again"));
        assert!(matches!(asked.enter("246810"), Asked::Pin(p) if p.as_str() == "246810"));
        let mut slip = NewPin::default();
        assert!(matches!(slip.enter("246810"), Asked::Again));
        assert!(matches!(slip.enter("246811"), Asked::Skip), "not the same twice");
        for bad in ["2468", "24681a", "1234567890123", ""] {
            assert!(matches!(NewPin::default().enter(bad), Asked::Skip), "{bad}");
        }
    }

    #[test]
    fn the_line_says_why_only_where_the_chip_should_have_opened_it() {
        assert_eq!(why(false, true), None);
        assert_eq!(why(false, false), None);
        let refused = why(true, true).unwrap();
        assert!(refused.starts_with("The security chip didn't unlock the disk"), "{refused}");
        assert!(refused.lines().nth(1).is_some_and(|fix| fix.contains("Settings") && fix.contains("Use the chip again")), "{refused}");
        let missing = why(true, false).unwrap();
        assert!(missing.starts_with("The security chip wasn't found"), "{missing}");
        assert!(missing.lines().nth(1).is_some_and(|fix| fix.contains("BIOS")), "{missing}");
        assert_eq!(note(None), None, "no disk named");
        assert_eq!(note(Some("/nonexistent/disk")), None);
    }

    #[test]
    fn only_a_pin_shaped_answer_goes_to_the_chip_and_only_while_tries_are_left() {
        let mut pin = Pin { sealed: Sealed::Old(Token { slot: 1, public: vec![1], private: vec![2], primary: Vec::new() }, String::new()), disk: None, wrong: 0 };
        for password in ["river stone", "123", "1234567890123", "12a4"] {
            assert!(matches!(pin.try_pin(password), Tried::Password), "{password}");
            assert!(!for_the_chip(password, 0), "{password}");
        }
        assert!(for_the_chip("2468", 0) && for_the_chip("2468", PIN_TRIES - 1));
        assert!(!for_the_chip("2468", PIN_TRIES), "the tries are used: it is the password now");
        assert_eq!(pin_or_password(None, Secret::new(b"2468".to_vec()), PIN_TRIES).as_slice(), b"2468");
        assert_eq!(plain_question("PIN", 0), "PIN");
        let spent = plain_question("PIN", PIN_TRIES);
        assert!(spent.starts_with(t!("unlock-pin-too-many")) && spent.ends_with(t!("unlock-title-encryption")), "{spent}");
    }

    #[test]
    fn the_box_counts_from_the_tries_cryptroot_has_made() {
        assert_eq!((tried_from(None), tried_from(Some("2")), tried_from(Some("x"))), (0, 2, 0));
        let token = || Sealed::Old(Token { slot: 1, public: vec![1], private: vec![2], primary: Vec::new() }, String::new());
        let mut fresh = Pin::start_after(token(), None, tried_from(None));
        assert!(matches!(fresh.count_wrong(), Tried::Again));
        std::env::set_var("CRYPTTAB_TRIED", "1");
        let mut after_a_password = Pin::start(token(), None);
        std::env::remove_var("CRYPTTAB_TRIED");
        assert!(matches!(after_a_password.count_wrong(), Tried::Again), "the second of three");
        assert!(matches!(after_a_password.count_wrong(), Tried::Instead(_)), "two PIN tries, not three, after one failed password");
        let mut spent = Pin::start_after(token(), None, tried_from(Some("3")));
        assert!(matches!(spent.count_wrong(), Tried::Instead(_)));
    }

    fn made_up_way(pin: bool, approved: bool) -> Way {
        let values: Vec<(u32, Value)> = trindle_shared::chip_pin::approve::PCRS.iter().map(|p| (*p, [*p as u8; 32])).collect();
        let key = way::Key { sealed: Token { slot: 1, public: vec![1], private: vec![2], primary: vec![3] },
                             signer: "-----BEGIN PUBLIC KEY-----\nAA\n".into(), pin, keep: 0, counter: trindle_shared::chip_pin::approve::COUNTER };
        let signer = trindle_shared::chip_pin::approve::Signer::make().unwrap();
        let approval = trindle_shared::chip_pin::approve::token_json(&signer.approve(&values, (b"counter", 1)).unwrap());
        let json = format!(r#"{{"keyslots":{{}},"tokens":{{"0":{},"1":{approval}}}}}"#, way::key_json(&key));
        let mut now = values;
        if !approved {
            now[3].1[0] ^= 1;
        }
        Way { json, uuid: String::new(), now: Some(now) }
    }

    #[test]
    fn the_pin_is_asked_for_only_at_an_approved_start() {
        assert!(matches!(pin_sealed(Some(made_up_way(true, true)), None), Some(Sealed::New(_))));
        assert!(pin_sealed(Some(made_up_way(true, false)), None).is_none());
        assert!(pin_sealed(Some(made_up_way(false, true)), None).is_none(), "the chip alone needs no PIN");
        let mut pin = Pin { sealed: Sealed::New(made_up_way(true, true)), disk: None, wrong: 0 };
        assert!(matches!(pin.try_pin("2468"), Tried::Password));
        assert!(made_up_way(false, true).approved() && !made_up_way(false, false).approved());
        let refused = made_up_way(false, false).refused();
        assert_eq!(refused, changed(false));
        assert!(refused.starts_with(t!("unlock-start-changed")));
    }

    #[test]
    fn the_code_is_worked_out_for_utc_from_the_hardware_clock() {
        let secret = b"12345678901234567890".to_vec();
        let utc = Shown { secret: Secret::new(secret.clone()), clock: code::Clock::default() };
        assert_eq!(utc.at(59), "287 082");
        let local = Shown { secret: Secret::new(secret), clock: code::Clock { ahead: 3600, until: None, after: 0 } };
        assert_eq!(local.at(3659), "287 082", "a hardware clock kept an hour ahead");
    }
}
