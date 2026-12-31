//! trindle-admin's own list of what was installed for the whole computer from a file.

use serde::{Deserialize, Serialize};

use super::Holds;

pub const FOLDER: &str = "/var/lib/trindle/driver";
pub const LIST: &str = "/var/lib/trindle/driver/installed.json";
const MOST_BYTES: u64 = 1 << 20;

pub fn held(uid: u32) -> (String, String) {
    (format!("{FOLDER}/held-{uid}.deb"), format!("{FOLDER}/held-{uid}.from"))
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Installed {
    pub package: String,
    pub version: String,
    pub name: String,
    pub holds: Holds,
    pub came: Vec<String>,
    pub done: bool,
    #[serde(default)]
    pub there: Option<Vec<String>>,
}

pub fn read(file: &std::path::Path) -> std::io::Result<Vec<Installed>> {
    match crate::common::files::read_within(file, MOST_BYTES) {
        Ok(text) if text.is_empty() => Ok(Vec::new()),
        Ok(text) => serde_json::from_str(&text).map_err(std::io::Error::other),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}
