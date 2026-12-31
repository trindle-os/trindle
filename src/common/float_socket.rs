//! Where a plugin's floating-button socket is.

use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};

pub const FOLDER: &str = "trindle-float";
pub const SOCKET: &str = "socket";
pub const ENV: &str = "TRINDLE_FLOAT_SOCKET";
const MODE: u32 = 0o700;

pub fn folder() -> PathBuf {
    crate::store::pulse_guard::runtime_dir().join(FOLDER)
}

fn folder_in(top: &Path, id: &str) -> Option<PathBuf> {
    super::summon::good(id).then(|| top.join(id))
}

pub fn path_of(id: &str) -> Option<PathBuf> {
    folder_in(&folder(), id).map(|f| f.join(SOCKET))
}

fn ours_alone(dir: &Path) -> bool {
    match std::fs::DirBuilder::new().mode(MODE).create(dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(_) => return false,
    }
    // SAFETY: getuid cannot fail and touches no memory.
    let me = unsafe { libc::getuid() };
    dir.symlink_metadata().is_ok_and(|m| m.file_type().is_dir() && m.uid() == me && m.mode() & 0o077 == 0)
}

fn ensure_in(top: &Path, id: &str) -> Option<PathBuf> {
    let own = folder_in(top, id)?;
    (ours_alone(top) && ours_alone(&own)).then_some(own)
}

pub fn ensure_folder(id: &str) -> Option<PathBuf> {
    ensure_in(&folder(), id)
}

pub fn ensure(id: &str) -> Option<PathBuf> {
    ensure_folder(id).map(|f| f.join(SOCKET))
}

#[cfg(test)]
mod tests;
