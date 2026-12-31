//! The changing 6-digit code the start screen shows, so the person can check it against a phone before typing the disk password.

pub const STEP: u64 = 30;
pub const DIGITS: u32 = 6;
pub const SECRET_BYTES: usize = 20;
pub const TOKEN: &str = "trindle-tpm2-code";

pub fn code(secret: &[u8], unix: u64) -> u32 {
    let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, secret);
    let mac = ring::hmac::sign(&key, &(unix / STEP).to_be_bytes());
    let mac = mac.as_ref();
    let at = (mac[mac.len() - 1] & 0x0f) as usize;
    let n = u32::from_be_bytes([mac[at] & 0x7f, mac[at + 1], mac[at + 2], mac[at + 3]]);
    n % 10u32.pow(DIGITS)
}

pub fn shown(code: u32) -> String {
    let all = format!("{code:06}");
    format!("{} {}", &all[..3], &all[3..])
}

pub fn base32(bytes: &[u8]) -> String {
    const A: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut out = String::new();
    let (mut buf, mut bits) = (0u32, 0);
    for b in bytes {
        buf = (buf << 8) | *b as u32;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(A[((buf >> bits) & 31) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(A[((buf << (5 - bits)) & 31) as usize] as char);
    }
    out
}

pub fn link(secret: &[u8], name: &str) -> String {
    let name: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(63).collect();
    format!("otpauth://totp/Trindle:{name}?secret={}&issuer=Trindle&digits={DIGITS}&period={STEP}", base32(secret))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_codes_are_the_standards_own() {
        let secret = b"12345678901234567890";
        for (t, want) in [(59, 287_082), (1_111_111_109, 81_804), (1_111_111_111, 50_471), (1_234_567_890, 5_924), (2_000_000_000, 279_037)] {
            assert_eq!(code(secret, t), want, "{t}");
        }
        assert_eq!(shown(5_924), "005 924");
    }

    #[test]
    fn the_secret_and_link_are_written_as_apps_read_them() {
        assert_eq!(base32(b"12345678901234567890"), "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
        assert_eq!(base32(b"f"), "MY");
        assert_eq!(base32(b"foobar"), "MZXW6YTBOI");
        assert_eq!(link(b"12345678901234567890", "John's laptop/1"), "otpauth://totp/Trindle:Johnslaptop1?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Trindle&digits=6&period=30");
    }
}
