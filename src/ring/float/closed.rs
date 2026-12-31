//! Which plugins' buttons the person closed.

use std::io;
use std::path::{Path, PathBuf};

use super::places;
use crate::common::files;
use crate::common::float;

pub fn file() -> PathBuf {
    files::state_home().join(float::CLOSED)
}

pub fn is_in(path: &Path, id: &str) -> bool {
    places::read(path).is_ok_and(|text| float::is_closed(&text, id))
}

pub fn keep_in(path: &Path, id: &str, closed: bool) -> io::Result<()> {
    let text = places::read(path)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    files::write_text(path, &float::with_closed(&text, id, closed))
}
