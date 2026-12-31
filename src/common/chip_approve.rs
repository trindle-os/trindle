//! Signed approvals of a start.

use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

pub const PCRS: [u32; 5] = [2, 4, 7, 8, 9];
pub const COUNTER: u32 = 0x0180_7472;
pub const COUNTERS: u32 = 0x0181_0000;
pub const MARKS: u32 = 0x0182_0000;

pub fn counter_at(uuid: &str) -> u32 {
    COUNTERS + place(uuid)
}

pub fn mark_at(uuid: &str) -> u32 {
    MARKS + place(uuid)
}

pub fn own_counter(at: u32) -> bool {
    (COUNTERS..COUNTERS + 0x1_0000).contains(&at)
}

fn place(uuid: &str) -> u32 {
    let h = Sha256::digest(uuid.to_ascii_lowercase().as_bytes());
    u16::from_be_bytes([h[0], h[1]]) as u32
}
const POLICY_PCR: u32 = 0x0000_017f;
const POLICY_NV: u32 = 0x0000_0149;
const SHA256: u16 = 0x000b;
const UNSIGNED_LE: u16 = 0x0009;

pub type Value = [u8; 32];

pub fn pcr_policy(values: &[(u32, Value)]) -> Value {
    let mut select = [0u8; 3];
    for (pcr, _) in values {
        select[(*pcr / 8) as usize] |= 1 << (pcr % 8);
    }
    let mut sorted = values.to_vec();
    sorted.sort_by_key(|(p, _)| *p);
    let mut all = Sha256::new();
    for (_, v) in &sorted {
        all.update(v);
    }
    let digest: Value = all.finalize().into();
    Sha256::new().chain_update([0u8; 32]).chain_update(POLICY_PCR.to_be_bytes()).chain_update(1u32.to_be_bytes())
        .chain_update(SHA256.to_be_bytes()).chain_update([3u8]).chain_update(select).chain_update(digest).finalize().into()
}

pub fn counter_policy(policy: Value, name: &[u8], most: u64) -> Value {
    let args: Value = Sha256::new().chain_update(most.to_be_bytes()).chain_update(0u16.to_be_bytes())
        .chain_update(UNSIGNED_LE.to_be_bytes()).finalize().into();
    Sha256::new().chain_update(policy).chain_update(POLICY_NV.to_be_bytes()).chain_update(args).chain_update(name).finalize().into()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Approval {
    pub values: Vec<(u32, Value)>,
    pub counter: u64,
    pub signature: Vec<u8>,
}

impl Approval {
    pub fn policy(&self, counter_name: &[u8]) -> Value {
        counter_policy(pcr_policy(&self.values), counter_name, self.counter)
    }

    pub fn matches(&self, now: &[(u32, Value)]) -> bool {
        self.complete() && self.values.iter().all(|v| now.contains(v))
    }

    pub fn complete(&self) -> bool {
        let mut pcrs: Vec<u32> = self.values.iter().map(|(p, _)| *p).collect();
        pcrs.sort_unstable();
        pcrs == PCRS
    }
}

pub struct Signer(Zeroizing<Vec<u8>>);

impl Signer {
    pub fn make() -> Result<Signer, String> {
        let rng = ring::rand::SystemRandom::new();
        let doc = ring::signature::EcdsaKeyPair::generate_pkcs8(&ring::signature::ECDSA_P256_SHA256_ASN1_SIGNING, &rng)
            .map_err(|_| "no key made")?;
        Ok(Signer(Zeroizing::new(doc.as_ref().to_vec())))
    }

    pub fn read(bytes: &[u8]) -> Result<Signer, String> {
        Signer(Zeroizing::new(bytes.to_vec())).pair().map(|_| Signer(Zeroizing::new(bytes.to_vec())))
    }

    pub fn pkcs8(&self) -> &[u8] {
        &self.0
    }

    fn pair(&self) -> Result<Pair, String> {
        let rng = ring::rand::SystemRandom::new();
        ring::signature::EcdsaKeyPair::from_pkcs8(&ring::signature::ECDSA_P256_SHA256_ASN1_SIGNING, &self.0, &rng)
            .map(|p| Pair(std::mem::MaybeUninit::new(p)))
            .map_err(|_| "not a P-256 key".to_string())
    }

    pub fn public_pem(&self) -> Result<String, String> {
        use ring::signature::KeyPair;
        let pair = self.pair()?;
        let mut der = from_hex("3059301306072a8648ce3d020106082a8648ce3d030107034200").unwrap_or_default();
        der.extend_from_slice(pair.public_key().as_ref());
        Ok(format!("-----BEGIN PUBLIC KEY-----\n{}\n-----END PUBLIC KEY-----\n", base64(&der)))
    }

    pub fn approve(&self, values: &[(u32, Value)], (name, most): (&[u8], u64)) -> Result<Approval, String> {
        let mut approval = Approval { values: values.to_vec(), counter: most, signature: Vec::new() };
        let policy = approval.policy(name);
        let rng = ring::rand::SystemRandom::new();
        approval.signature = self.pair()?.sign(&rng, &policy).map_err(|_| "not signed")?.as_ref().to_vec();
        Ok(approval)
    }
}

pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::with_capacity(bytes.len() * 2), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

pub fn from_hex(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 {
        return None;
    }
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok()).collect()
}

fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | ((*b as u32) << (16 - 8 * i)));
        for i in 0..4 {
            out.push(if i <= chunk.len() { A[((n >> (18 - 6 * i)) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

pub const TOKEN: &str = "trindle-tpm2-approval";
pub const MOST_APPROVALS: usize = 4;

pub fn token_json(a: &Approval) -> String {
    let values: serde_json::Map<String, serde_json::Value> = a.values.iter().map(|(p, v)| (p.to_string(), hex(v).into())).collect();
    serde_json::json!({"type": TOKEN, "keyslots": [], "pcrs": values, "counter": a.counter, "signature": hex(&a.signature)}).to_string()
}

pub fn token(json: &serde_json::Value) -> Option<Approval> {
    if json.get("type")?.as_str()? != TOKEN {
        return None;
    }
    let values = json.get("pcrs")?.as_object()?.iter().map(|(p, v)| {
        let pcr: u32 = p.parse().ok().filter(|p| PCRS.contains(p))?;
        Some((pcr, from_hex(v.as_str()?)?.try_into().ok()?))
    }).collect::<Option<Vec<_>>>()?;
    let counter = json.get("counter")?.as_u64()?;
    let signature = from_hex(json.get("signature")?.as_str()?).filter(|s| !s.is_empty() && s.len() <= 80)?;
    Some(Approval { values, counter, signature })
}

struct Pair(std::mem::MaybeUninit<ring::signature::EcdsaKeyPair>);

impl Pair {
    fn wipe(&mut self) {
        use zeroize::Zeroize;
        // SAFETY: the pair holds the private key inline, with no heap and no
        // Drop of its own; only its bytes are written, and it is never read again.
        unsafe { std::slice::from_raw_parts_mut(self.0.as_mut_ptr().cast::<u8>(), std::mem::size_of::<ring::signature::EcdsaKeyPair>()) }.zeroize();
    }

    #[cfg(test)]
    fn bytes(&self) -> &[u8] {
        // SAFETY: the pair's own bytes, read as bytes, for as long as it is borrowed.
        unsafe { std::slice::from_raw_parts(self.0.as_ptr().cast::<u8>(), std::mem::size_of::<ring::signature::EcdsaKeyPair>()) }
    }
}

impl std::ops::Deref for Pair {
    type Target = ring::signature::EcdsaKeyPair;
    fn deref(&self) -> &Self::Target {
        // SAFETY: made from a whole pair in `Signer::pair`, and written over only in Drop.
        unsafe { self.0.assume_init_ref() }
    }
}

impl Drop for Pair {
    fn drop(&mut self) {
        self.wipe();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rings_copy_of_the_approving_key_is_written_over_once_used() {
        let signer = Signer::make().unwrap();
        let mut pair = signer.pair().unwrap();
        assert!(pair.bytes().iter().any(|b| *b != 0));
        pair.wipe();
        assert!(pair.bytes().iter().all(|b| *b == 0), "a byte of the pair is left");
    }

    #[test]
    fn the_public_key_is_written_as_pem() {
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
        let pem = Signer::make().unwrap().public_pem().unwrap();
        assert!(pem.starts_with("-----BEGIN PUBLIC KEY-----\nMFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE"), "{pem}");
    }

    #[test]
    fn an_approval_reads_back_and_matches_only_its_own_start() {
        let signer = Signer::make().unwrap();
        let values: Vec<(u32, Value)> = PCRS.iter().map(|p| (*p, [*p as u8; 32])).collect();
        let a = signer.approve(&values, (b"name", 3)).unwrap();
        let json: serde_json::Value = serde_json::from_str(&token_json(&a)).unwrap();
        assert_eq!(token(&json), Some(a.clone()));
        assert!(a.matches(&values));
        let mut other = values.clone();
        other[2].1[0] ^= 1;
        assert!(!a.matches(&other));
        assert!(!a.matches(&values[..3]));
        let without_two: Vec<(u32, Value)> = [4, 7, 8, 9].map(|p| (p, [p as u8; 32])).to_vec();
        let older = signer.approve(&without_two, (b"name", 3)).unwrap();
        assert!(!older.complete() && !older.matches(&values), "signed before PCR 2 was bound: opens nothing");
        let mut without = json.clone();
        without.as_object_mut().unwrap().remove("counter");
        assert_eq!(token(&without), None, "every approval is for the counter");
        let k = Signer::read(signer.pkcs8()).unwrap();
        assert_eq!(k.public_pem(), signer.public_pem());
        assert!(Signer::read(b"not a key").is_err());
        let mut spoilt = json.clone();
        spoilt["pcrs"]["10"] = "00".repeat(32).into();
        assert_eq!(token(&spoilt), None, "only the PCRs bound");
    }
}
