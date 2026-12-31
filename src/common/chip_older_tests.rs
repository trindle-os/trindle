use super::*;

const NOW: Value = [7; 32];
const BEFORE: Value = [8; 32];

fn public(policy: &[u8]) -> Vec<u8> {
    let mut area = vec![0x00, 0x08, 0x00, 0x0b, 0x00, 0x00, 0x04, 0x92];
    area.extend_from_slice(&(policy.len() as u16).to_be_bytes());
    area.extend_from_slice(policy);
    area.extend_from_slice(&[0x00, 0x10, 0x00, 0x00]);
    [(area.len() as u16).to_be_bytes().to_vec(), area].concat()
}

fn encode(bytes: &[u8]) -> String {
    const ABC: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    bytes.chunks(3).flat_map(|c| {
        let n = c.iter().enumerate().fold(0u32, |n, (i, b)| n | (u32::from(*b) << (16 - 8 * i)));
        (0..=c.len()).map(move |i| ABC[((n >> (18 - 6 * i)) & 63) as usize] as char)
    }).collect()
}

fn clevis(public: &[u8], pcrs: &str) -> String {
    let protected = serde_json::json!({"alg": "dir", "clevis": {"pin": "tpm2", "tpm2": {"hash": "sha256", "key": "ecc", "pcr_bank": "sha256", "pcr_ids": pcrs, "jwk_pub": encode(public)}}});
    serde_json::json!({"keyslots": {"0": {}, "1": {}}, "tokens": {"0": {"type": "clevis", "keyslots": ["1"], "jwe": {"protected": encode(protected.to_string().as_bytes())}}}}).to_string()
}

fn older_pin(public: &[u8]) -> String {
    serde_json::json!({"tokens": {"0": {"type": crate::chip_pin::TOKEN, "keyslots": ["1"], "tpm2-public": crate::chip_pin::approve::hex(public), "tpm2-private": "0011"}}}).to_string()
}

fn with_pin(policy: Value) -> Vec<u8> {
    Sha256::new().chain_update(policy).chain_update(POLICY_AUTH_VALUE.to_be_bytes()).finalize().to_vec()
}

#[test]
fn an_older_key_is_known_to_open_only_when_sealed_for_pcr_7_as_it_is_now() {
    let now = pcr_policy(&[(7, NOW)]);
    assert_eq!(opens_now(&clevis(&public(&now), "7"), &NOW), Some(true), "clevis, sealed for now");
    assert_eq!(opens_now(&clevis(&public(&now), "7"), &BEFORE), Some(false), "clevis, PCR 7 changed since");
    assert_eq!(opens_now(&clevis(&public(&now), "7,8"), &NOW), None, "sealed to other PCRs too");
    assert_eq!(opens_now(&older_pin(&public(&with_pin(now))), &NOW), Some(true), "older PIN, sealed for now");
    assert_eq!(opens_now(&older_pin(&public(&with_pin(now))), &BEFORE), Some(false), "older PIN, PCR 7 changed since");
    assert_eq!(opens_now(&older_pin(&public(&now)), &NOW), Some(false), "a PIN token without the PIN's step");
    assert_eq!(opens_now(r#"{"tokens": {}}"#, &NOW), None, "no older key");
    let cut = public(&now);
    assert_eq!(opens_now(&clevis(&cut[..cut.len() - 1], "7"), &NOW), None, "a public part cut short");
    assert_eq!(opens_now(&clevis(&cut, "7").replace("\"protected\":\"", "\"protected\":\"*"), &NOW), None, "not base64url");
}

#[test]
fn base64url_is_read_unpadded_and_anything_else_refused() {
    assert_eq!(base64url("TWFu"), Some(b"Man".to_vec()));
    assert_eq!(base64url("TWE"), Some(b"Ma".to_vec()));
    assert_eq!(base64url("TQ"), Some(b"M".to_vec()));
    assert_eq!(base64url("-_8"), Some(vec![0xfb, 0xff]));
    assert_eq!(base64url("TQ=="), None);
    assert_eq!(base64url("T"), None);
    assert_eq!(base64url(&encode(&[1, 2, 3, 4, 5])), Some(vec![1, 2, 3, 4, 5]));
}

#[test]
fn the_token_a_real_beta_4_install_made_is_read_as_clevis_wrote_it() {
    let json = include_str!("../../tools/test/fixtures/chip/older-clevis-token.json");
    let then: Value = crate::chip_pin::from_hex("75677db6f14082d3bfec4d14bdd75c8d72612ef6914ca99cd5a5997b7a21309d").unwrap().try_into().unwrap();
    assert_eq!(opens_now(json, &then), Some(true));
    assert_eq!(opens_now(json, &BEFORE), Some(false));
}
