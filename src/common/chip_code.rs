//! The phone code's secret on the chip.

use zeroize::Zeroizing;

use super::approve::Value;
use super::way::{approvals, matching};
use super::{from_hex, hex, seal_approved, unseal_approved, Room, Token, MOST_BLOB};

pub use crate::phone_code::TOKEN;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Clock {
    pub ahead: i64,
    pub until: Option<u64>,
    pub after: i64,
}

const MOST_AHEAD: i64 = 26 * 3600;

impl Clock {
    pub fn utc(&self, read: u64) -> u64 {
        let later = read.saturating_add_signed(-self.after);
        match self.until {
            Some(until) if later >= until => later,
            _ => read.saturating_add_signed(-self.ahead),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Code {
    pub sealed: Token,
    pub signer: String,
    pub clock: Clock,
}

pub fn code_json(c: &Code) -> String {
    serde_json::json!({"type": TOKEN, "keyslots": [], "tpm2-public": hex(&c.sealed.public), "tpm2-private": hex(&c.sealed.private),
        "tpm2-primary": hex(&c.sealed.primary), "signer": c.signer,
        "clock": {"ahead": c.clock.ahead, "until": c.clock.until, "after": c.clock.after}}).to_string()
}

pub fn code(json: &str) -> Option<(u32, Code)> {
    let header: serde_json::Value = serde_json::from_str(json).ok()?;
    header.get("tokens")?.as_object()?.iter().filter(|(_, t)| t.get("type").and_then(|v| v.as_str()) == Some(TOKEN)).find_map(|(id, t)| {
        let half = |name: &str| t.get(name)?.as_str().and_then(from_hex).filter(|b| !b.is_empty() && b.len() <= MOST_BLOB);
        let signer = t.get("signer")?.as_str().filter(|s| s.len() < 400 && s.starts_with("-----BEGIN PUBLIC KEY-----\n"))?.to_string();
        let ahead = |v: &serde_json::Value| v.as_i64().filter(|a| a.abs() <= MOST_AHEAD);
        let c = t.get("clock")?;
        let until = match c.get("until") {
            None | Some(serde_json::Value::Null) => None,
            Some(u) => Some(u.as_u64()?),
        };
        let clock = Clock { ahead: ahead(c.get("ahead")?)?, until, after: ahead(c.get("after")?)? };
        let sealed = Token { slot: 0, public: half("tpm2-public")?, private: half("tpm2-private")?, primary: half("tpm2-primary")? };
        Some((id.parse().ok()?, Code { sealed, signer, clock }))
    })
}

pub fn secret(room: &Room, json: &str, uuid: &str, now: &[(u32, Value)]) -> Option<Zeroizing<Vec<u8>>> {
    let (_, c) = code(json)?;
    let all = approvals(json);
    let counter = super::way::disk_counter(json, uuid);
    matching(&all, now).into_iter().find_map(|a| unseal_approved(room, &c.sealed, &c.signer, counter, a, None).ok())
}

pub fn make(room: &Room, device: &str, pem: &str, clock: Clock) -> Result<Zeroizing<Vec<u8>>, String> {
    let mut secret = Zeroizing::new(vec![0u8; crate::phone_code::SECRET_BYTES]);
    getrandom::fill(&mut secret[..]).map_err(|e| e.to_string())?;
    let (public, private, primary) = seal_approved(room, &secret, pem, None)?;
    let header = crate::luks_chip::read_header(std::fs::File::open(device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    let old = code(&header.json).map(|(id, _)| id);
    let made = Code { sealed: Token { slot: 0, public, private, primary }, signer: pem.to_string(), clock };
    room.tool(&["cryptsetup", "token", "import", "--json-file", "-", device], Some(code_json(&made).as_bytes()))?;
    if let Some(id) = old {
        room.tool(&["cryptsetup", "token", "remove", "--token-id", &id.to_string(), device], None)?;
    }
    Ok(secret)
}

pub fn set_clock(room: &Room, device: &str, clock: Clock) -> Result<bool, String> {
    let header = crate::luks_chip::read_header(std::fs::File::open(device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    let Some((id, mut c)) = code(&header.json) else { return Ok(false) };
    if c.clock == clock {
        return Ok(false);
    }
    c.clock = clock;
    room.tool(&["cryptsetup", "token", "import", "--json-file", "-", device], Some(code_json(&c).as_bytes()))?;
    room.tool(&["cryptsetup", "token", "remove", "--token-id", &id.to_string(), device], None)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::super::tests::SoftChip;
    use super::super::way::{live, setup, signer_at};
    use super::*;

    #[test]
    fn utc_is_worked_out_from_a_hardware_clock_ahead_of_it() {
        let utc = Clock::default();
        assert_eq!(utc.utc(1_000_000), 1_000_000);
        let summer = Clock { ahead: 3600, until: Some(2_000_000), after: 0 };
        assert_eq!(summer.utc(1_003_600), 1_000_000);
        assert_eq!(summer.utc(2_003_600), 2_003_600, "past the change the clock is read with the winter offset");
        let west = Clock { ahead: -5 * 3600, until: None, after: 0 };
        assert_eq!(west.utc(1_000_000 - 5 * 3600), 1_000_000);
        assert_eq!(Clock { ahead: 3600, until: None, after: 0 }.utc(10), 0, "never before 1970");
    }

    #[test]
    fn only_a_sound_code_token_is_read() {
        let c = Code { sealed: Token { slot: 0, public: vec![1], private: vec![2], primary: vec![3] },
                       signer: "-----BEGIN PUBLIC KEY-----\nAA\n".into(), clock: Clock { ahead: 3600, until: Some(5), after: 0 } };
        let header = |t: &str| format!(r#"{{"tokens":{{"4":{t}}}}}"#);
        assert_eq!(code(&header(&code_json(&c))), Some((4, c)));
        let mut far: serde_json::Value = serde_json::from_str(&code_json(&Code { sealed: Token { slot: 0, public: vec![1], private: vec![2], primary: vec![3] },
            signer: "-----BEGIN PUBLIC KEY-----\nAA\n".into(), clock: Clock::default() })).unwrap();
        far["clock"]["ahead"] = (MOST_AHEAD + 1).into();
        assert_eq!(code(&header(&far.to_string())), None);
    }

    #[test]
    fn the_code_shows_only_at_a_start_trindle_approved() {
        let Some(chip) = SoftChip::start("code") else { return };
        let room = chip.room();
        let Some(tool) = super::super::tests::cryptsetup() else { return };
        let disk = chip.dir.join("disk");
        std::fs::File::create(&disk).unwrap().set_len(32 << 20).unwrap();
        let disk = disk.to_str().unwrap();
        let cheap = ["--pbkdf-memory", "32", "--pbkdf-force-iterations", "4", "--pbkdf-parallel", "1"];
        room.tool(&[&[tool, "luksFormat", "--type", "luks2", "--batch-mode", "--key-file=-"][..], &cheap, &[disk]].concat(), Some(b"pw")).unwrap();
        let signer = signer_at(&chip.dir.join("sign.key")).unwrap();
        let values = live(&room).unwrap();
        setup(&room, disk, b"pw", Some("246810"), 0, &signer, &values).unwrap();
        let made = make(&room, disk, &signer.public_pem().unwrap(), Clock::default()).unwrap();
        let json = || crate::luks_chip::read_header(std::fs::File::open(disk).unwrap()).unwrap().json;
        assert_eq!(secret(&room, &json(), "", &values).map(|s| s.to_vec()), Some(made.to_vec()));
        let again = make(&room, disk, &signer.public_pem().unwrap(), Clock::default()).unwrap();
        assert_eq!(secret(&room, &json(), "", &values).map(|s| s.to_vec()), Some(again.to_vec()), "the newer secret alone");
        let local = Clock { ahead: 3600, until: Some(9), after: 0 };
        assert_eq!(set_clock(&room, disk, local), Ok(true));
        assert_eq!(set_clock(&room, disk, local), Ok(false), "unchanged: the header is left alone");
        assert_eq!(code(&json()).unwrap().1.clock, local);
        assert_eq!(secret(&room, &json(), "", &values).map(|s| s.to_vec()), Some(again.to_vec()), "the clock's offset leaves the secret alone");
        chip.extend(8);
        assert_eq!(secret(&room, &json(), "", &live(&room).unwrap()), None, "a start never approved shows no code");
    }
}
