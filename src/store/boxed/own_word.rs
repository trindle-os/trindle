//! A word of random hex kept in a file no box is shown, so nothing in a box can know it or make one.

use std::fs::OpenOptions;
use std::io::{Error, ErrorKind, Read, Result};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;

const BYTES: usize = 16;

pub fn kept(folder: &Path, name: &str) -> Result<String> {
    let path = folder.join(name);
    if let Some(word) = read(&path) {
        return Ok(word);
    }
    let held = OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW).open(folder)?;
    // SAFETY: flock only takes the lock on the descriptor it is given.
    if unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(Error::last_os_error());
    }
    if let Some(word) = read(&path) {
        return Ok(word);
    }
    let mut raw = [0u8; BYTES];
    getrandom::fill(&mut raw).map_err(|e| Error::other(e.to_string()))?;
    let word = format!("{:0digits$x}", u128::from_be_bytes(raw), digits = 2 * BYTES);
    super::gone(std::fs::remove_file(&path))?;
    crate::common::files::write_whole_private(&path, word.as_bytes())?;
    read(&path).ok_or_else(|| ErrorKind::InvalidData.into())
}

pub fn read(path: &Path) -> Option<String> {
    let file = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path).ok()?;
    let m = file.metadata().ok()?;
    // SAFETY: getuid only answers a number.
    if !m.is_file() || m.mode() & 0o077 != 0 || m.uid() != unsafe { libc::getuid() } {
        return None;
    }
    let mut word = String::new();
    file.take(2 * BYTES as u64 + 1).read_to_string(&mut word).ok()?;
    (word.len() == 2 * BYTES && word.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))).then_some(word)
}
