//! Screen-lock PIN, accepted only for a limited time after locking.

use std::ffi::{c_char, c_int, c_ulong, c_void, CStr, CString};

use zeroize::Zeroizing;
use std::path::PathBuf;

use super::files::{config_path, setting};
use crate::toolkit::t;

pub const LENGTH: usize = 4;
pub const WINDOWS: &[u32] = &[15, 30, 45, 60, 75, 90, 105, 120];
pub const TRIES: u32 = 5;

#[link(name = "libcrypt.so.1", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    fn crypt_rn(key: *const c_char, setting: *const c_char, data: *mut c_void, size: c_int) -> *mut c_char;
    fn crypt_gensalt_rn(prefix: *const c_char, count: c_ulong, rbytes: *const c_char, nrbytes: c_int, output: *mut c_char, size: c_int) -> *mut c_char;
}

const CRYPT_DATA: usize = 32768;
const SALT_MOST: usize = 192;

fn file() -> PathBuf {
    config_path("pin")
}

fn hash_with(pin: &str, setting: &str) -> Option<String> {
    let (k, s) = (CString::new(pin).ok()?, CString::new(setting).ok()?);
    let mut data = Zeroizing::new(vec![0u8; CRYPT_DATA]);
    // SAFETY: both strings are NUL-terminated and outlive the call, and
    // `data` is writable for the CRYPT_DATA bytes it is told of. The answer
    // is a pointer into `data`, which lives until after it is copied below.
    let out = unsafe { crypt_rn(k.as_ptr(), s.as_ptr(), data.as_mut_ptr().cast(), CRYPT_DATA as c_int) };
    if out.is_null() {
        return None;
    }
    // SAFETY: not null, and crypt's answer is NUL-terminated.
    let h = unsafe { CStr::from_ptr(out) }.to_string_lossy().to_string();
    (!h.starts_with('*')).then_some(h)
}

fn new_salt() -> Option<String> {
    let mut out = [0 as c_char; SALT_MOST];
    // SAFETY: a NUL-terminated prefix, a null rbytes, which is how libcrypt
    // is told to draw its own randomness, and an output buffer writable for
    // the length it is told.
    let salt = unsafe { crypt_gensalt_rn(c"$y$".as_ptr(), 0, std::ptr::null(), 0, out.as_mut_ptr(), SALT_MOST as c_int) };
    if salt.is_null() {
        return None;
    }
    // SAFETY: not null, and NUL-terminated within `out`.
    Some(unsafe { CStr::from_ptr(salt) }.to_string_lossy().to_string())
}

pub fn valid(pin: &str) -> bool {
    pin.len() == LENGTH && pin.chars().all(|c| c.is_ascii_digit())
}

pub fn is_set() -> bool {
    std::fs::read_to_string(file()).is_ok_and(|t| t.trim().starts_with('$'))
}

pub fn set(pin: &str) -> Result<(), String> {
    if !valid(pin) {
        return Err(t!("common-pin-digits", n = LENGTH.to_string()));
    }
    let not_hashed = || t!("common-pin-not-hashed").to_string();
    let salt = new_salt().ok_or_else(not_hashed)?;
    let hash = hash_with(pin, &salt).ok_or_else(not_hashed)?;
    let path = file();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    super::files::write_whole_private(&path, format!("{hash}\n").as_bytes()).map_err(|e| e.to_string())
}

pub fn remove() {
    let _ = std::fs::remove_file(file());
}

pub fn check(pin: &str) -> bool {
    let Ok(stored) = std::fs::read_to_string(file()) else { return false };
    let stored = stored.trim();
    valid(pin) && hash_with(pin, stored).is_some_and(|h| h == stored)
}

pub fn minutes() -> u32 {
    let m: u32 = setting("pin_minutes").parse().unwrap_or(60);
    if WINDOWS.contains(&m) { m } else { 60 }
}

pub fn window_label(m: u32) -> String {
    let hours = |h| t!("settings-power-pin-hours", n = h);
    let minutes = |m| t!("settings-power-pin-minutes", n = m);
    match (m / 60, m % 60) {
        (0, m) => minutes(m),
        (h, 0) => hours(h),
        (h, m) => t!("settings-power-pin-hours-minutes", hours = hours(h), minutes = minutes(m)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pin_is_four_digits() {
        assert!(valid("0123"));
        assert!(!valid("123"));
        assert!(!valid("12a4"));
        assert!(!valid("12345"));
    }

    #[test]
    fn hashes_check_and_differ() {
        let salt = new_salt().unwrap();
        let h = hash_with("4821", &salt).unwrap();
        assert!(h.starts_with("$y$"));
        assert_eq!(hash_with("4821", &h).unwrap(), h);
        assert_ne!(hash_with("4822", &h).unwrap(), h);
    }

    #[test]
    fn labels() {
        assert_eq!(window_label(45), "45 minutes");
        assert_eq!(window_label(60), "1 hour");
        assert_eq!(window_label(75), "1 hour 15 minutes");
        assert_eq!(window_label(120), "2 hours");
    }
}
