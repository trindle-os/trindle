//! Where each button was last left.

use std::io::{self, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use crate::common::files;
use crate::common::float::{self, Place};

const MOST: u64 = 16 * 1024;

pub fn file() -> PathBuf {
    files::state_home().join(float::PLACES)
}

pub(super) fn read(path: &Path) -> io::Result<String> {
    let opened = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC).open(path);
    let file = match opened {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(String::new()),
        Err(e) => return Err(e),
    };
    if !file.metadata()?.is_file() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut bytes = Vec::new();
    file.take(MOST + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MOST {
        return Err(io::ErrorKind::InvalidData.into());
    }
    String::from_utf8(bytes).map_err(|_| io::ErrorKind::InvalidData.into())
}

pub fn kept_in(path: &Path, id: &str) -> Option<Place> {
    read(path).ok().and_then(|text| float::place_of(&text, id))
}

pub fn keep_in(path: &Path, id: &str, place: Place) -> io::Result<()> {
    let text = read(path)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    files::write_text(path, &float::with_place(&text, id, place))
}
