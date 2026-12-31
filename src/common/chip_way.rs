//! The chip's way of opening the disk since Trindle signs its own starts.

use std::path::Path;

use zeroize::Zeroizing;

use super::approve::{self, Approval, Signer, Value, PCRS};
use super::{from_hex, hex, seal_approved, unseal_approved, Fault, Room, Token, MOST_BLOB};
use crate::boot_measure;
use crate::luks_chip::{free_slot, read_header};

pub const KEY_TOKEN: &str = "trindle-tpm2-key";
pub const SIGN_KEY: &str = "/swap/trindle-boot/sign.key";
pub const KNOWN_TOKEN: &str = "trindle-password-known";
const PENDING: &str = "pending";
pub const OPENED: &str = "/run/trindle-chip-opened";
pub const CAP: Value = *b"Trindle: the disk is open now.\n\0";
const COUNTER_ATTRIBUTES: &str = "ownerread|ownerwrite|authread|nt=counter|no_da";
const COUNTER_BITS: u32 = 0x0206_0012;
const WRITTEN: u32 = 0x2000_0000;
pub const NEW_PIN_DIGITS: std::ops::RangeInclusive<usize> = 6..=12;

pub fn new_pin_shaped(pin: &str) -> bool {
    NEW_PIN_DIGITS.contains(&pin.len()) && super::pin_shaped(pin)
}

#[derive(Debug, PartialEq)]
pub struct Key {
    pub sealed: Token,
    pub signer: String,
    pub pin: bool,
    pub keep: u32,
    pub counter: u32,
}

pub fn key_json(k: &Key) -> String {
    serde_json::json!({"type": KEY_TOKEN, "keyslots": [k.sealed.slot.to_string()], "tpm2-public": hex(&k.sealed.public),
        "tpm2-private": hex(&k.sealed.private), "tpm2-primary": hex(&k.sealed.primary), "signer": k.signer, "pin": k.pin,
        "keep": k.keep, "counter": k.counter}).to_string()
}

fn tokens<'a>(header: &'a serde_json::Value, kind: &'a str) -> impl Iterator<Item = (u32, &'a serde_json::Value)> + 'a {
    header.get("tokens").and_then(|t| t.as_object()).into_iter().flatten()
        .filter(move |(_, t)| t.get("type").and_then(|v| v.as_str()) == Some(kind))
        .filter_map(|(id, t)| Some((id.parse().ok().filter(|i| *i < 32)?, t)))
}

fn read_key(t: &serde_json::Value) -> Option<Key> {
    let [slot] = t.get("keyslots")?.as_array()?.as_slice() else { return None };
    let slot = slot.as_str()?.parse().ok().filter(|s| *s < 32)?;
    let half = |name: &str| t.get(name)?.as_str().and_then(from_hex).filter(|b| !b.is_empty() && b.len() <= MOST_BLOB);
    let signer = t.get("signer")?.as_str().filter(|s| s.len() < 400 && s.starts_with("-----BEGIN PUBLIC KEY-----\n"))?.to_string();
    let keep = t.get("keep")?.as_u64().filter(|s| *s < 32 && *s != slot as u64)? as u32;
    let sealed = Token { slot, public: half("tpm2-public")?, private: half("tpm2-private")?, primary: half("tpm2-primary")? };
    let counter = match t.get("counter") {
        None => approve::COUNTER,
        Some(c) => c.as_u64().and_then(|c| u32::try_from(c).ok()).filter(|c| *c == approve::COUNTER || approve::own_counter(*c))?,
    };
    Some(Key { sealed, signer, pin: t.get("pin")?.as_bool()?, keep, counter })
}

pub fn disk_counter(json: &str, uuid: &str) -> u32 {
    keys(json).first().map_or_else(|| approve::counter_at(uuid), |(_, k)| k.counter)
}

pub fn keys(json: &str) -> Vec<(u32, Key)> {
    let Ok(header) = serde_json::from_str::<serde_json::Value>(json) else { return Vec::new() };
    tokens(&header, KEY_TOKEN).filter_map(|(id, t)| Some((id, read_key(t)?))).collect()
}

pub fn lost(json: &str) -> Option<bool> {
    let header = serde_json::from_str::<serde_json::Value>(json).ok()?;
    let mut pins = tokens(&header, KEY_TOKEN)
        .filter(|(_, t)| t.get("keyslots").and_then(|k| k.as_array()).is_some_and(|k| k.is_empty()))
        .filter_map(|(_, t)| t.get("pin")?.as_bool());
    let first = pins.next()?;
    Some(pins.fold(first, |any, pin| any || pin))
}

pub(super) fn keep_lost(room: &Room, device: &str, pin: bool) -> Result<(), String> {
    let header = read_header(std::fs::File::open(device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    if !keys(&header.json).is_empty() || lost(&header.json).is_some() {
        return Ok(());
    }
    import(room, device, &serde_json::json!({"type": KEY_TOKEN, "keyslots": [], "pin": pin}).to_string())
}

pub fn approvals(json: &str) -> Vec<(u32, u64, Approval)> {
    let Ok(header) = serde_json::from_str::<serde_json::Value>(json) else { return Vec::new() };
    let mut all: Vec<(u32, u64, Approval)> = tokens(&header, approve::TOKEN)
        .filter_map(|(id, t)| Some((id, t.get("seq").and_then(|s| s.as_u64()).unwrap_or(0), approve::token(t)?))).collect();
    all.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));
    all
}

pub fn matching<'a>(all: &'a [(u32, u64, Approval)], now: &[(u32, Value)]) -> Vec<&'a Approval> {
    all.iter().filter(|(_, _, a)| a.matches(now)).map(|(_, _, a)| a).collect()
}

fn extend(value: &Value, with: &Value) -> Value {
    use sha2::{Digest, Sha256};
    Sha256::new().chain_update(value).chain_update(with).finalize().into()
}

fn sorted(mut values: Vec<(u32, Value)>) -> Vec<(u32, Value)> {
    values.sort_by_key(|(p, _)| *p);
    values
}

pub fn now_at_start(pcrs: &Path) -> Option<Vec<(u32, Value)>> {
    let values: Vec<(u32, Value)> = PCRS.iter().map(|p| Some((*p, boot_measure::read_pcr(pcrs, *p)?))).collect::<Option<_>>()?;
    let measured = values.iter().filter(|(p, _)| *p == 8 || *p == 9).all(|(_, v)| *v != [0; 32]);
    measured.then(|| sorted(values))
}

pub fn now_after_cap(pcrs: &Path, log: &[u8]) -> Option<Vec<(u32, Value)>> {
    let mut values = now_at_start(pcrs)?;
    let events = boot_measure::parse(log)?;
    let before = boot_measure::replay(&events, 9)?;
    let nine = values.iter_mut().find(|(p, _)| *p == 9)?;
    (extend(&before, &CAP) == nine.1).then(|| nine.1 = before)?;
    Some(values)
}

pub fn counter(room: &Room, place: u32, make: bool) -> Option<(Vec<u8>, u64)> {
    let at = format!("{place:#x}");
    if make && super::counter_name(room, place).is_none() {
        room.tool(&["tpm2_nvdefine", "-Q", &at, "-C", "o", "-s", "8", "-a", COUNTER_ATTRIBUTES], None).ok()?;
    }
    let bits = |room: &Room| {
        let said = room.tool(&["tpm2_nvreadpublic", &at], None).ok()?;
        String::from_utf8_lossy(&said).lines().skip_while(|l| l.trim() != "attributes:").find_map(|l| l.trim().strip_prefix("value: 0x"))
            .and_then(|v| u32::from_str_radix(v.trim(), 16).ok())
    };
    let mut seen = bits(room)?;
    if seen == COUNTER_BITS {
        room.tool(&["tpm2_nvincrement", "-Q", "-C", "o", &at], None).ok()?;
        seen = bits(room)?;
    }
    if seen != COUNTER_BITS | WRITTEN {
        return None;
    }
    let said = room.tool(&["tpm2_nvreadpublic", &at], None).ok()?;
    let said = String::from_utf8_lossy(&said);
    let name = said.lines().find_map(|l| from_hex(l.trim().strip_prefix("name:")?.trim()))?;
    let value = room.tool(&["tpm2_nvread", "-C", &at, "-s", "8", &at], None).ok()?;
    Some((name, u64::from_be_bytes(value.as_slice().try_into().ok()?)))
}

pub fn live(room: &Room) -> Result<Vec<(u32, Value)>, String> {
    let _ = std::fs::remove_file(room.0.join("pcrs"));
    let list = format!("sha256:{}", PCRS.map(|p| p.to_string()).join(","));
    room.tool(&["tpm2_pcrread", "-Q", &list, "-o", "pcrs"], None)?;
    let all = room.take("pcrs")?;
    (all.len() == 32 * PCRS.len()).then_some(()).ok_or("not every value")?;
    Ok(PCRS.iter().zip(all.chunks(32)).map(|(p, v)| (*p, v.try_into().unwrap_or([0; 32]))).collect())
}

pub fn known(header: &crate::luks_chip::Header) -> bool {
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&header.json) else { return false };
    let all = json.get("tokens").and_then(|t| t.as_object()).into_iter().flatten().map(|(_, t)| t);
    let marks: Vec<_> = all.filter(|t| t.get("type").and_then(|v| v.as_str()) == Some(KNOWN_TOKEN)).collect();
    let [mark] = marks[..] else { return false };
    mark.as_object().is_some_and(|fields| fields.len() == 3)
        && mark.get("keyslots").and_then(|k| k.as_array()).is_some_and(Vec::is_empty)
        && crate::luks_chip::valid_uuid(&header.uuid)
        && mark.get("uuid").and_then(|u| u.as_str()) == Some(header.uuid.as_str())
}

pub fn waits(header: &crate::luks_chip::Header) -> bool {
    on_older(&header.json) && !known(header)
}

pub fn on_older(json: &str) -> bool {
    keys(json).is_empty() && (crate::luks_chip::has_chip_key(json) || super::token(json).is_some())
}

pub fn mark_known(room: &Room, device: &str) -> Result<(), String> {
    let header = read_header(std::fs::File::open(device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    if known(&header) {
        return Ok(());
    }
    forget_known(room, device, &header.json)?;
    import(room, device, &serde_json::json!({"type": KNOWN_TOKEN, "keyslots": [], "uuid": header.uuid}).to_string())
}

fn forget_known(room: &Room, device: &str, json: &str) -> Result<(), String> {
    let Ok(header) = serde_json::from_str::<serde_json::Value>(json) else { return Ok(()) };
    let ids: Vec<u32> = tokens(&header, KNOWN_TOKEN).map(|(id, _)| id).collect();
    ids.into_iter().try_for_each(|id| remove_token(room, device, id))
}

pub(super) fn import(room: &Room, device: &str, json: &str) -> Result<(), String> {
    room.tool(&["cryptsetup", "token", "import", "--json-file", "-", device], Some(json.as_bytes())).map(drop)
}

pub(super) fn remove_token(room: &Room, device: &str, id: u32) -> Result<(), String> {
    room.tool(&["cryptsetup", "token", "remove", "--token-id", &id.to_string(), device], None).map(drop)
}

pub fn write_approvals(room: &Room, device: &str, signer: &Signer, starts: &[Vec<(u32, Value)>]) -> Result<(), String> {
    let header = read_header(std::fs::File::open(device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    let old = approvals(&header.json);
    let mut keep: Vec<Vec<(u32, Value)>> = Vec::new();
    for values in starts.iter().cloned().chain(old.iter().map(|(_, _, a)| a.values.clone())).map(sorted) {
        if values.len() == PCRS.len() && !keep.contains(&values) && keep.len() < approve::MOST_APPROVALS {
            keep.push(values);
        }
    }
    let place = disk_counter(&header.json, &header.uuid);
    let (name, value) = counter(room, place, false).ok_or("the chip's counter is missing")?;
    let next = (name.as_slice(), value + 1);
    let seq = old.iter().map(|(_, s, _)| *s).max().unwrap_or(0) + keep.len() as u64;
    for (i, values) in keep.iter().enumerate() {
        let a = signer.approve(values, next)?;
        let mut json: serde_json::Value = serde_json::from_str(&approve::token_json(&a)).map_err(|e| e.to_string())?;
        json["seq"] = (seq - i as u64).into();
        import(room, device, &json.to_string())?;
    }
    room.tool(&["tpm2_nvincrement", "-Q", "-C", "o", &format!("{place:#x}")], None)?;
    for (id, _, _) in old {
        remove_token(room, device, id)?;
    }
    Ok(())
}

pub fn kept_signer(at: &Path) -> Result<Signer, String> {
    let meta = std::fs::symlink_metadata(at).map_err(|e| format!("approving key: {e}"))?;
    if !meta.is_file() || meta.len() >= 4096 {
        return Err("approving key: not a plain file".into());
    }
    std::fs::read(at).map_err(|e| e.to_string()).and_then(|b| Signer::read(&Zeroizing::new(b)))
}

pub fn signer_at(at: &Path) -> Result<Signer, String> {
    if let Ok(s) = kept_signer(at) {
        return Ok(s);
    }
    let signer = Signer::make()?;
    crate::boot_record::keep(signer.pkcs8(), at)?;
    Ok(signer)
}

pub fn setup(room: &Room, device: &str, password: &[u8], pin: Option<&str>, keep: u32, signer: &Signer, values: &[(u32, Value)]) -> Result<u32, String> {
    let lost_pin = std::fs::File::open(device).ok().and_then(read_header).and_then(|h| lost(&h.json));
    let done = sealed_anew(room, device, password, pin, keep, signer, values);
    match (done, lost_pin) {
        (Err(why), Some(had_pin)) => Err(match keep_lost(room, device, had_pin) {
            Ok(()) => why,
            Err(e) => format!("{why}; the disk's header did not take the note for Settings: {e}"),
        }),
        (done, _) => done,
    }
}

fn sealed_anew(room: &Room, device: &str, password: &[u8], pin: Option<&str>, keep: u32, signer: &Signer, values: &[(u32, Value)]) -> Result<u32, String> {
    if pin.is_some_and(|p| !new_pin_shaped(p)) {
        return Err("PIN".into());
    }
    let (id, key, secret) = add_key(room, device, password, pin, keep, signer)?;
    let had = super::counter_name(room, key.counter).is_some();
    let done = approve_key(room, device, &key, &secret, pin, signer, values);
    if done.is_err() {
        if !had {
            let _ = room.tool(&["tpm2_nvundefine", "-Q", "-C", "o", &format!("{:#x}", key.counter)], None);
        }
        forget(room, device, id, key.sealed.slot);
    }
    done.map(|()| key.sealed.slot)
}

fn add_key(room: &Room, device: &str, password: &[u8], pin: Option<&str>, keep: u32, signer: &Signer)
           -> Result<(u32, Key, Zeroizing<Vec<u8>>), String> {
    clear_pending(room, device)?;
    let header = read_header(std::fs::File::open(device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    let slot = free_slot(&header.json).ok_or("no free key slot")?;
    let id = free_token(&header.json).ok_or("no free token")?;
    let pem = signer.public_pem()?;
    let mut raw = Zeroizing::new([0u8; 32]);
    getrandom::fill(&mut raw[..]).map_err(|e| e.to_string())?;
    let secret = Zeroizing::new(hex(&raw[..]).into_bytes());
    let (public, private, primary) = seal_approved(room, &secret, &pem, pin)?;
    let counter = disk_counter(&header.json, &header.uuid);
    let key = Key { sealed: Token { slot, public, private, primary }, signer: pem, pin: pin.is_some(), keep, counter };
    let mut pending: serde_json::Value = serde_json::from_str(&key_json(&key)).map_err(|e| e.to_string())?;
    pending["keyslots"] = serde_json::json!([]);
    pending[PENDING] = slot.into();
    room.tool(&["cryptsetup", "token", "import", "--token-id", &id.to_string(), "--json-file", "-", device], Some(pending.to_string().as_bytes()))?;
    room.put("new-key", &secret)?;
    let added = room.tool(&["cryptsetup", "luksAddKey", "--batch-mode", "--key-file=-", "--new-key-slot", &slot.to_string(),
                            "--pbkdf", "pbkdf2", "--pbkdf-force-iterations", "1000", device, "new-key"], Some(password));
    room.wipe("new-key");
    let done = added
        .and_then(|_| room.tool(&["cryptsetup", "token", "import", "--token-replace", "--token-id", &id.to_string(), "--json-file", "-", device],
                                Some(key_json(&key).as_bytes())))
        .and_then(|_| room.tool(&["cryptsetup", "open", "--test-passphrase", "--key-slot", &slot.to_string(), "--key-file=-", device], Some(&secret)));
    if let Err(e) = done {
        forget(room, device, id, slot);
        return Err(e);
    }
    let secret = Zeroizing::new(secret.to_vec());
    Ok((id, key, secret))
}

fn approve_key(room: &Room, device: &str, key: &Key, secret: &[u8], pin: Option<&str>, signer: &Signer, values: &[(u32, Value)]) -> Result<(), String> {
    let (name, value) = counter(room, key.counter, true).ok_or("the chip has no counter for the disk")?;
    let trial = signer.approve(&live(room)?, (&name, value))?;
    let back = unseal_approved(room, &key.sealed, &key.signer, key.counter, &trial, pin).map_err(|f| format!("the chip did not give the key back: {f:?}"))?;
    if back.as_slice() != secret {
        return Err("the chip gave back another key".into());
    }
    write_approvals(room, device, signer, &[values.to_vec()])
}

fn forget(room: &Room, device: &str, id: u32, slot: u32) {
    let _ = room.tool(&["cryptsetup", "luksKillSlot", "--batch-mode", device, &slot.to_string()], None);
    let _ = remove_token(room, device, id);
}

fn clear_pending(room: &Room, device: &str) -> Result<(), String> {
    let header = read_header(std::fs::File::open(device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&header.json) else { return Err("not LUKS2".into()) };
    let unnamed = crate::luks_chip::password_slots(&header.json);
    let pending: Vec<(u32, Option<u32>)> = tokens(&json, KEY_TOKEN)
        .filter(|(_, t)| t.get("keyslots").and_then(|k| k.as_array()).is_some_and(|k| k.is_empty()))
        .map(|(id, t)| (id, t.get(PENDING).and_then(|s| s.as_u64()).filter(|s| *s < 32).map(|s| s as u32)))
        .collect();
    for (id, slot) in pending {
        if let Some(s) = slot.filter(|s| unnamed.contains(s) && unnamed.len() > 1) {
            room.tool(&["cryptsetup", "luksKillSlot", "--batch-mode", device, &s.to_string()], None)?;
        }
        remove_token(room, device, id)?;
    }
    Ok(())
}

fn free_token(json: &str) -> Option<u32> {
    let header: serde_json::Value = serde_json::from_str(json).ok()?;
    let used = header.get("tokens").and_then(|t| t.as_object());
    (0..32).find(|id| used.is_none_or(|t| !t.contains_key(&id.to_string())))
}

pub fn move_older(room: &Room, device: &str, old_key: &[u8], pin: Option<&str>, signer: &Signer, values: &[(u32, Value)])
                  -> Result<u32, String> {
    clear_pending(room, device)?;
    let header = read_header(std::fs::File::open(device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    let [keep] = crate::luks_chip::password_slots(&header.json)[..] else { return Err("the password's slot cannot be told".into()) };
    for (id, key) in keys(&header.json) {
        forget(room, device, id, key.sealed.slot);
    }
    setup(room, device, old_key, pin, keep, signer, values)
}

pub fn open(room: &Room, json: &str, now: &[(u32, Value)], pin: Option<&str>) -> Result<(Zeroizing<Vec<u8>>, u32), Fault> {
    let all = approvals(json);
    let fitting = matching(&all, now);
    for (_, key) in keys(json).iter().filter(|(_, k)| k.pin == pin.is_some()) {
        for a in &fitting {
            match unseal_approved(room, &key.sealed, &key.signer, key.counter, a, pin) {
                Ok(secret) => return Ok((secret, key.sealed.slot)),
                Err(Fault::Refused) => continue,
                Err(f) => return Err(f),
            }
        }
    }
    Err(Fault::Refused)
}

pub fn tidy(room: &Room, device: &str, opened: u32) -> Result<(), String> {
    let header = read_header(std::fs::File::open(device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    let ours = keys(&header.json);
    if !ours.iter().any(|(_, k)| k.sealed.slot == opened) {
        return Err("the slot that opened the disk has no key token".into());
    }
    let kept: Vec<u32> = ours.iter().map(|(_, k)| k.keep).chain([opened]).collect();
    mark_moved(room, &header.uuid)?;
    forget_known(room, device, &header.json)?;
    for (id, slot) in others(&header.json, opened) {
        if let Some(s) = slot.filter(|s| !kept.contains(s)) {
            room.tool(&["cryptsetup", "luksKillSlot", "--batch-mode", device, &s.to_string()], None)?;
        }
        remove_token(room, device, id)?;
    }
    Ok(())
}

pub fn clear_older(room: &Room, device: &str) -> Result<(), String> {
    let header = read_header(std::fs::File::open(device).map_err(|e| e.to_string())?).ok_or("not LUKS2")?;
    let kept: Vec<u32> = keys(&header.json).iter().flat_map(|(_, k)| [k.keep, k.sealed.slot]).collect();
    let older = older_ways(&header.json);
    if !older.is_empty() && crate::luks_chip::password_slots(&header.json).is_empty() {
        return Err("the password's slot cannot be told".into());
    }
    forget_known(room, device, &header.json)?;
    for (id, slot) in older {
        if let Some(s) = slot.filter(|s| !kept.contains(s)) {
            room.tool(&["cryptsetup", "luksKillSlot", "--batch-mode", device, &s.to_string()], None)?;
        }
        remove_token(room, device, id)?;
    }
    Ok(())
}

pub fn older_left(json: &str, opened: u32) -> bool {
    !others(json, opened).is_empty()
}

pub fn mark_moved(room: &Room, uuid: &str) -> Result<(), String> {
    if super::mark(room, uuid) == Some(true) {
        return Ok(());
    }
    let made = room.tool(&["tpm2_nvdefine", "-Q", &format!("{:#x}", approve::mark_at(uuid)), "-C", "o", "-s", "1", "-a", "ownerread|ownerwrite|authread|no_da"], None);
    match made {
        Err(e) if !e.to_ascii_lowercase().contains("(0x14c)") => Err(e),
        _ => Ok(()),
    }
}

fn one_slot(t: &serde_json::Value) -> Option<u32> {
    match t.get("keyslots").and_then(|k| k.as_array()).map(Vec::as_slice) {
        Some([s]) => s.as_str().and_then(|s| s.parse().ok()).filter(|s| *s < 32),
        _ => None,
    }
}

fn older_ways(json: &str) -> Vec<(u32, Option<u32>)> {
    let Ok(header) = serde_json::from_str::<serde_json::Value>(json) else { return Vec::new() };
    let chip_slots = crate::luks_chip::chip_slots(json);
    let none = |t: &serde_json::Value| t.get("keyslots").and_then(|k| k.as_array()).is_some_and(Vec::is_empty);
    let clevis = tokens(&header, "clevis").filter(|(_, t)| none(t) || one_slot(t).is_some_and(|s| chip_slots.contains(&s)));
    clevis.chain(tokens(&header, super::TOKEN)).map(|(id, t)| (id, one_slot(t))).collect()
}

fn others(json: &str, opened: u32) -> Vec<(u32, Option<u32>)> {
    let Ok(header) = serde_json::from_str::<serde_json::Value>(json) else { return Vec::new() };
    let keys = tokens(&header, KEY_TOKEN).filter(|(_, t)| one_slot(t) != Some(opened)).map(|(id, t)| (id, one_slot(t)));
    older_ways(json).into_iter().chain(keys).collect()
}

#[cfg(test)]
#[path = "chip_way_tests.rs"]
mod tests;
