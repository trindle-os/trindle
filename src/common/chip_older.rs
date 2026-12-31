//! The older way's chip keys.

use super::approve::{pcr_policy, Value};
use sha2::{Digest, Sha256};

const POLICY_AUTH_VALUE: u32 = 0x0000_016b;
const MOST_PUBLIC: usize = 4096;

pub fn opens_now(json: &str, seven: &Value) -> Option<bool> {
    let bare = pcr_policy(&[(7, *seven)]);
    let pin = Sha256::new().chain_update(bare).chain_update(POLICY_AUTH_VALUE.to_be_bytes()).finalize();
    let mut policies: Vec<(Vec<u8>, bool)> = clevis_publics(json)?.into_iter().map(|p| (p, false)).collect();
    if let Some(t) = super::token(json) {
        policies.push((t.public, true));
    }
    if policies.is_empty() {
        return None;
    }
    policies.iter().try_fold(false, |any, (public, with_pin)| {
        let want: &[u8] = if *with_pin { &pin } else { &bare };
        Some(any || auth_policy(public)? == want)
    })
}

fn clevis_publics(json: &str) -> Option<Vec<Vec<u8>>> {
    let header: serde_json::Value = serde_json::from_str(json).ok()?;
    let tokens = header.get("tokens")?.as_object()?;
    tokens.values().filter(|t| t["type"] == "clevis").map(|t| {
        let protected: serde_json::Value = serde_json::from_slice(&base64url(t["jwe"]["protected"].as_str()?)?).ok()?;
        let clevis = &protected["clevis"];
        let tpm2 = &clevis["tpm2"];
        (clevis["pin"] == "tpm2" && tpm2["pcr_bank"] == "sha256" && tpm2["pcr_ids"] == "7").then_some(())?;
        base64url(tpm2["jwk_pub"].as_str()?).filter(|p| p.len() <= MOST_PUBLIC)
    }).collect()
}

fn auth_policy(public: &[u8]) -> Option<&[u8]> {
    let size = u16::from_be_bytes([*public.first()?, *public.get(1)?]) as usize;
    let area = public.get(2..).filter(|a| a.len() == size)?;
    let len = u16::from_be_bytes([*area.get(8)?, *area.get(9)?]) as usize;
    area.get(10..10 + len)
}

fn base64url(text: &str) -> Option<Vec<u8>> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'-' => Some(62),
        b'_' => Some(63),
        _ => None,
    };
    let digits: Vec<u8> = text.bytes().map(value).collect::<Option<_>>()?;
    if digits.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(digits.len() * 3 / 4);
    for chunk in digits.chunks(4) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, d)| n | (u32::from(*d) << (18 - 6 * i)));
        out.extend_from_slice(&n.to_be_bytes()[1..chunk.len()]);
    }
    Some(out)
}

#[cfg(test)]
#[path = "chip_older_tests.rs"]
mod tests;
