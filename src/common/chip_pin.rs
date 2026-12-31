//! The TPM chip with a PIN.

use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::process::{Command, Stdio};

use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::luks_chip::{free_slot, read_header};
use approve::hex;

pub const TOKEN: &str = "trindle-tpm2-pin";
const PCRS: &str = "sha256:7";
pub const PIN_DIGITS: std::ops::RangeInclusive<usize> = 4..=12;
const MOST_BLOB: usize = 2048;
const TCTI: &str = "device:/dev/tpmrm0";
const MOST_SAID: usize = 200;
const MOST_FAILED: usize = 32;

#[derive(Debug, PartialEq)]
pub struct Token {
    pub slot: u32,
    pub public: Vec<u8>,
    pub private: Vec<u8>,
    pub primary: Vec<u8>,
}

#[derive(Debug, PartialEq)]
pub enum Fault {
    Wrong,
    Locked,
    Refused,
}

pub fn pin_shaped(pin: &str) -> bool {
    PIN_DIGITS.contains(&pin.len()) && pin.bytes().all(|b| b.is_ascii_digit())
}

pub fn token(json: &str) -> Option<Token> {
    let header: serde_json::Value = serde_json::from_str(json).ok()?;
    header.get("tokens")?.as_object()?.values().filter(|t| t.get("type").and_then(|v| v.as_str()) == Some(TOKEN))
        .find_map(|t| {
            let [slot] = t.get("keyslots")?.as_array()?.as_slice() else { return None };
            let slot = slot.as_str()?.parse().ok().filter(|s| *s < 32)?;
            let half = |name: &str| t.get(name)?.as_str().and_then(from_hex).filter(|b| !b.is_empty() && b.len() <= MOST_BLOB);
            let primary = match t.get("tpm2-primary") {
                None => Vec::new(),
                Some(_) => half("tpm2-primary")?,
            };
            Some(Token { slot, public: half("tpm2-public")?, private: half("tpm2-private")?, primary })
        })
}

fn token_json(t: &Token) -> String {
    let mut json = serde_json::json!({"type": TOKEN, "keyslots": [t.slot.to_string()], "tpm2-public": hex(&t.public), "tpm2-private": hex(&t.private)});
    if !t.primary.is_empty() {
        json["tpm2-primary"] = hex(&t.primary).into();
    }
    json.to_string()
}

pub const STEP: Duration = Duration::from_secs(30);

pub fn run_for(cmd: &mut Command, input: Option<&[u8]>, limit: Duration) -> Result<std::process::Output, String> {
    run_until(cmd, input, limit, &std::sync::atomic::AtomicBool::new(false))
}

pub fn run_until(cmd: &mut Command, input: Option<&[u8]>, limit: Duration, stop: &std::sync::atomic::AtomicBool) -> Result<std::process::Output, String> {
    let stopped = || stop.load(std::sync::atomic::Ordering::SeqCst);
    if stopped() {
        return Err("stopped".into());
    }
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    if let (Some(mut pipe), Some(bytes)) = (child.stdin.take(), input) {
        // A step that ended early says why below.
        let _ = pipe.write_all(bytes);
    }
    let read = |pipe: Option<Box<dyn Read + Send>>| std::thread::spawn(move || {
        let mut bytes = Zeroizing::new(Vec::with_capacity(16 << 10));
        if let Some(mut p) = pipe {
            let _ = p.read_to_end(&mut bytes);
        }
        bytes
    });
    let out = read(child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let err = read(child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let until = std::time::Instant::now() + limit;
    let status = loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(status) => break status,
            None if stopped() || std::time::Instant::now() >= until => {
                // Not waited for: a step stuck in the kernel may never end.
                let _ = child.kill();
                return Err(if stopped() { "stopped" } else { "took too long" }.into());
            }
            None => std::thread::sleep(Duration::from_millis(10)),
        }
    };
    let take = |t: std::thread::JoinHandle<Zeroizing<Vec<u8>>>| t.join().map(|mut b| std::mem::take(&mut *b)).unwrap_or_default();
    Ok(std::process::Output { status, stdout: take(out), stderr: take(err) })
}

pub struct Room(PathBuf, String, Duration, std::cell::RefCell<Vec<String>>);

impl Room {
    pub fn new(under: &Path) -> Result<Room, String> {
        Room::on(under, TCTI)
    }

    pub fn on(under: &Path, tcti: &str) -> Result<Room, String> {
        let dir = under.join(format!("trindle-chip-pin.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::DirBuilder::new().mode(0o700).create(&dir).map_err(|e| e.to_string())?;
        Ok(Room(dir, tcti.to_string(), STEP, Default::default()))
    }

    pub fn put(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600)
            .custom_flags(libc::O_NOFOLLOW).open(self.0.join(name)).map_err(|e| e.to_string())?;
        f.write_all(bytes).map_err(|e| e.to_string())
    }

    pub fn wipe(&self, name: &str) {
        wipe_file(&self.0.join(name));
    }

    pub fn file(&self, name: &str) -> std::path::PathBuf {
        self.0.join(name)
    }

    fn take(&self, name: &str) -> Result<Vec<u8>, String> {
        let mut bytes = Vec::new();
        std::fs::File::open(self.0.join(name)).and_then(|f| f.take(MOST_BLOB as u64 + 1).read_to_end(&mut bytes))
            .map_err(|e| e.to_string())?;
        Ok(bytes)
    }

    pub fn limited(mut self, limit: Duration) -> Room {
        self.2 = limit;
        self
    }

    fn tool(&self, argv: &[&str], input: Option<&[u8]>) -> Result<Zeroizing<Vec<u8>>, String> {
        let mut cmd = Command::new(argv[0]);
        cmd.args(&argv[1..]).current_dir(&self.0).env("LC_ALL", "C").env("TPM2TOOLS_TCTI", &self.1)
            .stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped());
        let out = run_for(&mut cmd, input, self.2).map_err(|e| {
            self.failed(argv[0], &e);
            format!("{}: {e}", argv[0])
        })?;
        let said = Zeroizing::new(out.stdout);
        if out.status.success() {
            return Ok(said);
        }
        let why = String::from_utf8_lossy(&out.stderr).trim().to_string();
        self.failed(argv[0], &why);
        Err(why)
    }

    fn failed(&self, tool: &str, why: &str) {
        let mut kept = self.3.borrow_mut();
        if tool != "tpm2_flushcontext" && kept.len() < MOST_FAILED {
            kept.push(format!("{tool}: {}", one_line(why)));
        }
    }

    fn failures(&self) -> Vec<String> {
        self.3.take()
    }

    fn flush(&self) {
        let _ = self.tool(&["tpm2_flushcontext", "-t"], None);
    }

    fn primary(&self) -> Result<Vec<u8>, String> {
        self.tool(&["tpm2_createprimary", "-Q", "-C", "o", "-g", "sha256", "-G", "ecc", "-c", "primary.ctx"], None)?;
        let _ = std::fs::remove_file(self.0.join("primary.name"));
        let named = self.tool(&["tpm2_readpublic", "-Q", "-c", "primary.ctx", "-n", "primary.name"], None);
        self.flush();
        named?;
        self.take("primary.name")
    }

    fn shield(&self, name: &[u8], recorded: &[u8]) -> Result<(), String> {
        if !recorded.is_empty() && name != recorded {
            return Err("the chip's storage key is not the one recorded".into());
        }
        self.tool(&["tpm2_startauthsession", "--hmac-session", "-c", "primary.ctx", "-S", "shield.ctx"], None)?;
        let set = self.tool(&["tpm2_sessionconfig", "shield.ctx", "--enable-encrypt", "--enable-decrypt"], None);
        self.flush();
        set.map(drop)
    }

    fn policy(&self, trial: bool) -> Result<(), String> {
        let start: &[&str] = if trial { &["tpm2_startauthsession", "-S", "session.ctx"] }
                             else { &["tpm2_startauthsession", "--policy-session", "-S", "session.ctx"] };
        self.tool(start, None)?;
        let out: &[&str] = if trial { &["-L", "policy.dat"] } else { &[] };
        self.tool(&[&["tpm2_policypcr", "-Q", "-S", "session.ctx", "-l", PCRS][..], out].concat(), None)?;
        self.tool(&[&["tpm2_policyauthvalue", "-Q", "-S", "session.ctx"][..], out].concat(), None)?;
        Ok(())
    }

    fn end_session(&self) {
        let _ = self.tool(&["tpm2_flushcontext", "session.ctx"], None);
        let _ = self.tool(&["tpm2_flushcontext", "shield.ctx"], None);
        self.flush();
    }
}

fn wipe_file(path: &Path) {
    if let Ok(mut f) = std::fs::OpenOptions::new().write(true).custom_flags(libc::O_NOFOLLOW).open(path) {
        let len = f.metadata().map_or(0, |m| m.len()).min(MOST_BLOB as u64 * 4);
        // The room is in /run, in memory: nothing to flush to a drive.
        let _ = f.write_all(&vec![0u8; len as usize]);
    }
    let _ = std::fs::remove_file(path);
}

impl Drop for Room {
    fn drop(&mut self) {
        for entry in std::fs::read_dir(&self.0).into_iter().flatten().flatten() {
            if entry.file_type().is_ok_and(|t| t.is_file()) {
                wipe_file(&entry.path());
            }
        }
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn auth(pin: &str) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(Sha256::digest(pin.as_bytes()).to_vec())
}

pub fn seal(room: &Room, secret: &[u8], pin: &str) -> Result<Sealed, String> {
    let name = room.primary()?;
    let trial = room.policy(true);
    room.end_session();
    trial?;
    room.shield(&name, &[])?;
    room.put("secret", secret)?;
    let made = room.tool(&["tpm2_create", "-Q", "-C", "primary.ctx", "-g", "sha256", "-L", "policy.dat", "-p", "file:-",
                           "-a", "fixedtpm|fixedparent", "-i", "secret", "-u", "public", "-r", "private", "-S", "shield.ctx"], Some(&auth(pin)));
    room.wipe("secret");
    room.end_session();
    made?;
    Ok((room.take("public")?, room.take("private")?, name))
}

pub type Sealed = (Vec<u8>, Vec<u8>, Vec<u8>);

pub fn unseal(room: &Room, uuid: &str, token: &Token, pin: &str) -> Result<Zeroizing<Vec<u8>>, Fault> {
    if moved(room, uuid) {
        return Err(Fault::Refused);
    }
    let said = |e: String| fault(&e);
    let _ = std::fs::remove_file(room.0.join("public"));
    let _ = std::fs::remove_file(room.0.join("private"));
    room.put("public", &token.public).map_err(|_| Fault::Refused)?;
    room.put("private", &token.private).map_err(|_| Fault::Refused)?;
    let name = room.primary().map_err(said)?;
    room.shield(&name, &token.primary).map_err(|_| Fault::Refused)?;
    let loaded = room.tool(&["tpm2_load", "-Q", "-C", "primary.ctx", "-u", "public", "-r", "private", "-c", "sealed.ctx"], None);
    room.flush();
    loaded.map_err(said)?;
    let given = room.policy(false)
        .and_then(|()| room.tool(&["tpm2_unseal", "-c", "sealed.ctx", "-p", "session:session.ctx+file:-", "-S", "shield.ctx"], Some(&auth(pin))))
        .map_err(said);
    room.end_session();
    given
}

pub fn loads(room: &Room, uuid: &str, token: &Token) -> bool {
    if moved(room, uuid) {
        return false;
    }
    let _ = std::fs::remove_file(room.0.join("public"));
    let _ = std::fs::remove_file(room.0.join("private"));
    let ready = room.put("public", &token.public).and_then(|()| room.put("private", &token.private))
        .and_then(|()| room.primary()).and_then(|name| room.shield(&name, &token.primary));
    let loaded = ready.and_then(|()| room.tool(&["tpm2_load", "-Q", "-C", "primary.ctx", "-u", "public", "-r", "private", "-c", "sealed.ctx"], None));
    room.flush();
    room.end_session();
    loaded.is_ok()
}

fn one_line(why: &str) -> String {
    let line = why.lines().find(|l| l.contains("ErrorCode (0x")).or_else(|| why.lines().next()).unwrap_or_default();
    line.chars().filter(|c| !c.is_control()).take(MOST_SAID).collect()
}

fn fault(said: &str) -> Fault {
    let code = said.split("ErrorCode (0x").nth(1).and_then(|r| u32::from_str_radix(r.get(..8)?, 16).ok());
    match code {
        Some(c) if c & 0x80 != 0 && matches!(c & 0xbf, 0x8e | 0xa2) => Fault::Wrong,
        Some(0x921) => Fault::Locked,
        _ => Fault::Refused,
    }
}

#[derive(Debug, PartialEq)]
pub enum Enrolled {
    Alone,
    OldKept,
}

pub fn password_slot(room: &Room, device: &str, password: &[u8]) -> Result<u32, String> {
    let said = room.tool(&["cryptsetup", "open", "--test-passphrase", "-v", "--key-file=-", device], Some(password))?;
    slot_opened(&String::from_utf8_lossy(&said)).ok_or_else(|| "no key slot opened".into())
}

pub fn slot_opened(said: &str) -> Option<u32> {
    said.lines().find_map(|l| l.trim().strip_prefix("Key slot ")?.strip_suffix(" unlocked.")?.parse().ok())
}

pub fn enrol(room: &Room, device: &str, password: &[u8], pin: &str, opened: u32) -> Result<Enrolled, String> {
    if !pin_shaped(pin) {
        return Err("PIN".into());
    }
    let header = read_header(std::fs::File::open(device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    let slot = free_slot(&header.json).ok_or("no free key slot")?;
    let mut raw = Zeroizing::new([0u8; 32]);
    getrandom::fill(&mut raw[..]).map_err(|e| e.to_string())?;
    let secret = Zeroizing::new(hex(&raw[..]).into_bytes());
    let (public, private, primary) = seal(room, &secret, pin)?;
    let token = Token { slot, public, private, primary };
    if unseal(room, &header.uuid, &token, pin).map_err(|f| format!("{f:?}"))?.as_slice() != secret.as_slice() {
        return Err("the chip gave back another key".into());
    }
    room.put("new-key", &secret)?;
    let added = room.tool(&["cryptsetup", "luksAddKey", "--batch-mode", "--key-file=-", "--new-key-slot", &slot.to_string(),
                            "--pbkdf", "pbkdf2", "--pbkdf-force-iterations", "1000", device, "new-key"], Some(password));
    room.wipe("new-key");
    added?;
    if let Err(e) = room.tool(&["cryptsetup", "token", "import", "--json-file", "-", device], Some(token_json(&token).as_bytes())) {
        let _ = room.tool(&["cryptsetup", "luksKillSlot", "--batch-mode", device, &slot.to_string()], None);
        return Err(e);
    }
    let mut left = Enrolled::Alone;
    for (id, old) in to_remove(&header.json, opened, slot) {
        let removed = room.tool(&["cryptsetup", "token", "remove", "--token-id", &id.to_string(), device], None).and_then(|_| match old {
            Some(s) => room.tool(&["cryptsetup", "luksKillSlot", "--batch-mode", device, &s.to_string()], None),
            None => Ok(Zeroizing::default()),
        });
        if removed.is_err() {
            left = Enrolled::OldKept;
        }
    }
    Ok(left)
}

fn to_remove(json: &str, opened: u32, new: u32) -> Vec<(u32, Option<u32>)> {
    old_tokens(json).into_iter().map(|(id, s)| (id, Some(s).filter(|s| *s != opened && *s != new))).collect()
}

fn old_tokens(json: &str) -> Vec<(u32, u32)> {
    let Ok(header) = serde_json::from_str::<serde_json::Value>(json) else { return Vec::new() };
    let Some(tokens) = header.get("tokens").and_then(|t| t.as_object()) else { return Vec::new() };
    tokens.iter().filter(|(_, t)| t.get("type").and_then(|v| v.as_str()) == Some(TOKEN))
        .filter_map(|(id, t)| Some((id.parse().ok()?, t.pointer("/keyslots/0")?.as_str()?.parse().ok().filter(|s| *s < 32)?)))
        .collect()
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 {
        return None;
    }
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok()).collect()
}

fn load_signer(room: &Room, pem: &str) -> Result<Vec<u8>, String> {
    let _ = std::fs::remove_file(room.0.join("signer.pem"));
    let _ = std::fs::remove_file(room.0.join("signer.name"));
    room.put("signer.pem", pem.as_bytes())?;
    room.tool(&["tpm2_loadexternal", "-Q", "-C", "o", "-G", "ecc", "-u", "signer.pem", "-c", "signer.ctx", "-n", "signer.name"], None)?;
    room.flush();
    room.take("signer.name")
}

pub fn moved(room: &Room, uuid: &str) -> bool {
    mark(room, uuid) != Some(false)
}

pub fn mark(room: &Room, uuid: &str) -> Option<bool> {
    match room.tool(&["tpm2_nvreadpublic", &format!("{:#x}", approve::mark_at(uuid))], None) {
        Ok(_) => Some(true),
        Err(e) if e.to_ascii_lowercase().contains("(0x18b)") => Some(false),
        Err(_) => None,
    }
}

pub fn counter_name(room: &Room, at: u32) -> Option<Vec<u8>> {
    let said = room.tool(&["tpm2_nvreadpublic", &format!("{at:#x}")], None).ok()?;
    String::from_utf8_lossy(&said).lines().find_map(|l| from_hex(l.trim().strip_prefix("name:")?.trim()))
}

pub fn seal_approved(room: &Room, secret: &[u8], pem: &str, pin: Option<&str>) -> Result<Sealed, String> {
    let name = room.primary()?;
    load_signer(room, pem)?;
    room.tool(&["tpm2_startauthsession", "-S", "session.ctx"], None)?;
    let trial = room.tool(&["tpm2_policyauthorize", "-Q", "-S", "session.ctx", "-L", "policy.dat", "-n", "signer.name"], None)
        .and_then(|_| match pin {
            Some(_) => room.tool(&["tpm2_policyauthvalue", "-Q", "-S", "session.ctx", "-L", "policy.dat"], None),
            None => Ok(Zeroizing::default()),
        });
    room.end_session();
    trial?;
    room.shield(&name, &[])?;
    room.put("secret", secret)?;
    let auth = pin.map(auth).unwrap_or_default();
    let with_pin: &[&str] = if pin.is_some() { &["-p", "file:-"] } else { &[] };
    let made = room.tool(&[&["tpm2_create", "-Q", "-C", "primary.ctx", "-g", "sha256", "-L", "policy.dat"][..], with_pin,
                           &["-a", "fixedtpm|fixedparent", "-i", "secret", "-u", "public", "-r", "private", "-S", "shield.ctx"]].concat(),
                           pin.map(|_| auth.as_slice()));
    room.wipe("secret");
    room.end_session();
    made?;
    Ok((room.take("public")?, room.take("private")?, name))
}

pub fn unseal_approved(room: &Room, token: &Token, pem: &str, counter: u32, approval: &approve::Approval, pin: Option<&str>) -> Result<Zeroizing<Vec<u8>>, Fault> {
    let said = |e: String| fault(&e);
    let policy = approval.policy(&counter_name(room, counter).ok_or(Fault::Refused)?);
    for f in ["approved", "signature", "most", "public", "private"] {
        let _ = std::fs::remove_file(room.0.join(f));
    }
    let put = |n: &str, b: &[u8]| room.put(n, b).map_err(|_| Fault::Refused);
    put("approved", &policy)?;
    put("signature", &approval.signature)?;
    put("public", &token.public)?;
    put("private", &token.private)?;
    put("most", &approval.counter.to_be_bytes())?;
    let name = room.primary().map_err(said)?;
    load_signer(room, pem).map_err(said)?;
    let checked = room.tool(&["tpm2_verifysignature", "-Q", "-c", "signer.ctx", "-g", "sha256", "-m", "approved", "-s", "signature", "-f", "ecdsa", "-t", "ticket"], None);
    room.flush();
    checked.map_err(|_| Fault::Refused)?;
    room.shield(&name, &token.primary).map_err(|_| Fault::Refused)?;
    let loaded = room.tool(&["tpm2_load", "-Q", "-C", "primary.ctx", "-u", "public", "-r", "private", "-c", "sealed.ctx"], None);
    room.flush();
    loaded.map_err(said)?;
    let pcrs = format!("sha256:{}", approve::PCRS.map(|p| p.to_string()).join(","));
    let counter = format!("{counter:#x}");
    let given = room.tool(&["tpm2_startauthsession", "--policy-session", "-S", "session.ctx"], None)
        .and_then(|_| room.tool(&["tpm2_policypcr", "-Q", "-S", "session.ctx", "-l", &pcrs], None))
        .and_then(|_| room.tool(&["tpm2_policynv", "-Q", "-S", "session.ctx", "-i", "most", "-C", &counter, &counter, "ule"], None))
        .and_then(|_| room.tool(&["tpm2_policyauthorize", "-Q", "-S", "session.ctx", "-i", "approved", "-n", "signer.name", "-t", "ticket"], None))
        .and_then(|_| match pin {
            Some(p) => room.tool(&["tpm2_policyauthvalue", "-Q", "-S", "session.ctx"], None)
                .and_then(|_| room.tool(&["tpm2_unseal", "-c", "sealed.ctx", "-p", "session:session.ctx+file:-", "-S", "shield.ctx"], Some(&auth(p)))),
            None => room.tool(&["tpm2_unseal", "-c", "sealed.ctx", "-p", "session:session.ctx", "-S", "shield.ctx"], None),
        })
        .map_err(said);
    room.end_session();
    given
}

#[path = "chip_way.rs"]
pub mod way;

#[path = "chip_code.rs"]
pub mod code;

#[path = "chip_after.rs"]
pub mod after;

#[path = "chip_move.rs"]
pub mod moving;

#[path = "chip_first.rs"]
pub mod first;

#[path = "chip_approve.rs"]
pub mod approve;

#[path = "chip_older.rs"]
pub mod older;

#[path = "chip_grub.rs"]
pub mod grub;

#[path = "chip_rule.rs"]
pub mod rule;

#[path = "chip_trust.rs"]
pub mod trust;

#[cfg(test)]
#[path = "chip_pin_tests.rs"]
mod tests;
