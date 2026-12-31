//! A small index of Flathub's catalogue, so opening Apps reads about a megabyte, not the 52 MB file.

use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::catalogue::{App, Catalogue, ICON_SIZES};

const MAGIC: &str = "trindle-catalogue-index 1";
pub const MOST_INDEX: u64 = 16 << 20;
pub const MOST_APPS: usize = 100_000;
pub const MOST_REST: u64 = 4 << 20;
pub const MOST_FILE: u64 = 1 << 30;
const FIELDS: usize = 9;
const LIST: char = '\u{1f}';

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stamp {
    size: u64,
    modified: (i64, i64),
    changed: (i64, i64),
    inode: u64,
}

impl Stamp {
    pub fn of(m: &std::fs::Metadata) -> Stamp {
        Stamp { size: m.len(), modified: (m.mtime(), m.mtime_nsec()), changed: (m.ctime(), m.ctime_nsec()), inode: m.ino() }
    }

    fn text(&self) -> String {
        format!("{},{},{},{},{},{}", self.size, self.modified.0, self.modified.1, self.changed.0, self.changed.1, self.inode)
    }
}

#[derive(Clone, Debug)]
pub struct Rest {
    pub place: Arc<PathBuf>,
    pub stamp: Stamp,
    pub at: u64,
    pub len: u32,
}

impl Rest {
    pub fn read(&self, id: &str) -> Option<App> {
        let mut file = std::fs::File::open(self.place.join("appstream.xml")).ok()?;
        if Stamp::of(&file.metadata().ok()?) != self.stamp || u64::from(self.len) > MOST_REST {
            return None;
        }
        file.seek(SeekFrom::Start(self.at)).ok()?;
        let mut bytes = Vec::with_capacity(self.len as usize);
        file.take(u64::from(self.len)).read_to_end(&mut bytes).ok()?;
        if bytes.len() != self.len as usize || !bytes.starts_with(b"<component") || !bytes.ends_with(b"</component>") {
            return None;
        }
        super::catalogue::parse_reader(std::io::Cursor::new(bytes), &self.place, None).ok()?.remove(id)
    }
}

pub struct Capped<R> {
    pub inner: R,
    pub left: u64,
}

impl<R: Read> Read for Capped<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.left == 0 {
            let mut one = [0u8; 1];
            return match self.inner.read(&mut one)? {
                0 => Ok(0),
                _ => Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "the catalogue is too big")),
            };
        }
        let want = buf.len().min(usize::try_from(self.left).unwrap_or(usize::MAX));
        let got = self.inner.read(&mut buf[..want])?;
        self.left -= got as u64;
        Ok(got)
    }
}

pub fn folder() -> PathBuf {
    crate::common::files::cache_home().join("trindle/apps")
}

pub fn path_in(dir: &Path) -> PathBuf {
    dir.join("catalogue-index")
}

pub fn stamp_of(place: &Path) -> Option<Stamp> {
    let m = std::fs::metadata(place.join("appstream.xml")).ok()?;
    m.is_file().then(|| Stamp::of(&m))
}

fn clean(s: &str) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect()
}

fn icon_parts(place: &Path, icon: &Path) -> (String, String) {
    let name = icon.file_name().and_then(|n| n.to_str());
    let size = icon.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str());
    match (size, name) {
        (Some(size), Some(name)) if icon == place.join("icons").join(size).join(name) && ICON_SIZES.contains(&size) => (size.to_string(), clean(name)),
        _ => (String::new(), String::new()),
    }
}

fn line_of(place: &Path, a: &App, rest: &Rest) -> String {
    let (size, name) = a.icon.as_deref().map(|i| icon_parts(place, i)).unwrap_or_default();
    let list = a.categories.iter().map(|c| clean(c).replace(LIST, " ")).collect::<Vec<_>>().join(&LIST.to_string());
    [clean(&a.id), clean(&a.name), clean(&a.summary), clean(&a.keywords), list, size, name, rest.at.to_string(), rest.len.to_string()].join("\t")
}

pub fn write(place: &Path, dir: &Path, apps: &Catalogue) {
    let Some(stamp) = stamp_of(place) else { return };
    let place_text = place.to_string_lossy();
    if place_text.chars().any(char::is_control) || apps.len() > MOST_APPS {
        return;
    }
    if apps.values().any(|a| a.rest.is_none()) {
        return;
    }
    let mut rows: Vec<&App> = apps.values().collect();
    rows.sort_by(|a, b| a.id.cmp(&b.id));
    let mut text = format!("{MAGIC}\t{place_text}\t{}\t{}\n", stamp.text(), rows.len());
    for a in rows {
        if let Some(rest) = &a.rest {
            text.push_str(&line_of(place, a, rest));
            text.push('\n');
        }
    }
    if let Err(e) = crate::common::files::write_whole_private(&path_in(dir), text.as_bytes()) {
        eprintln!("trindle-apps: the catalogue index was not kept: {e}");
    }
}

pub fn read(place: &Path, dir: &Path) -> Option<Catalogue> {
    let stamp = stamp_of(place)?;
    let bytes = crate::common::files::read_bytes_within(&path_in(dir), MOST_INDEX).ok()?;
    let text = std::str::from_utf8(&bytes).ok()?;
    let mut lines = text.lines();
    let mut head = lines.next()?.split('\t');
    let count: usize = match (head.next()?, head.next()?, head.next()?, head.next()?, head.next()) {
        (MAGIC, p, s, n, None) if Path::new(p) == place && s == stamp.text() => n.parse().ok()?,
        _ => return None,
    };
    if count > MOST_APPS {
        return None;
    }
    let shared = Arc::new(place.to_path_buf());
    let mut apps: Catalogue = HashMap::with_capacity(count);
    for line in lines {
        let a = app_of(line, place, &shared, stamp)?;
        apps.insert(a.id.clone(), a);
    }
    (apps.len() == count).then_some(apps)
}

fn app_of(line: &str, place: &Path, shared: &Arc<PathBuf>, stamp: Stamp) -> Option<App> {
    let f: Vec<&str> = line.split('\t').collect();
    if f.len() != FIELDS || f[0].is_empty() {
        return None;
    }
    let (at, len): (u64, u32) = (f[7].parse().ok()?, f[8].parse().ok()?);
    if len == 0 || u64::from(len) > MOST_REST || at.checked_add(u64::from(len))? > stamp.size {
        return None;
    }
    let icon = match (f[5], f[6]) {
        ("", "") => None,
        (size, name) if ICON_SIZES.contains(&size) && !name.is_empty() && !name.contains('/') && name != ".." && name != "." => {
            Some(place.join("icons").join(size).join(name))
        }
        _ => return None,
    };
    Some(App {
        id: f[0].into(), name: f[1].into(), summary: f[2].into(), keywords: f[3].into(),
        categories: f[4].split(LIST).filter(|c| !c.is_empty()).map(String::from).collect(),
        icon, rest: Some(Rest { place: shared.clone(), stamp, at, len }), ..App::default()
    })
}
