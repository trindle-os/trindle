//! What was answered about the microphone, kept outside every box.

use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use crate::common::files::{data_home, read_small, write_text};
use crate::toolkit::t;

const MOST_LINES: usize = 2000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Standing {
    Always,
    Never,
    Off,
}

const WORDS: [(Standing, &str); 3] = [(Standing::Always, "always"), (Standing::Never, "never"), (Standing::Off, "off")];

#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub package: String,
    pub source: String,
}

impl Key {
    fn line_end(&self) -> String {
        let plain = |s: &str| s.chars().map(|c| if c.is_control() { ' ' } else { c }).take(500).collect::<String>();
        format!("{}\t{}", plain(&self.package), plain(&self.source))
    }
}

pub type Entry = Option<(Standing, u64)>;

pub fn file() -> PathBuf {
    data_home().join("trindle/microphone-answers")
}

fn entry_of(line: &str) -> Option<(Standing, u64, &str)> {
    let (word, rest) = line.split_once('\t')?;
    let (count, key) = rest.split_once('\t')?;
    let standing = WORDS.iter().find(|(_, w)| *w == word)?.0;
    Some((standing, count.parse().ok()?, key))
}

pub fn read(file: &Path, key: &Key) -> io::Result<Entry> {
    let text = match read_small(file) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let end = key.line_end();
    Ok(text.lines().filter_map(entry_of).find(|(_, _, k)| *k == end).map(|(s, n, _)| (s, n)))
}

pub fn lock(file: &Path) -> io::Result<File> {
    let held = std::fs::OpenOptions::new().create(true).truncate(false).write(true).mode(0o600)
        .custom_flags(libc::O_NOFOLLOW).open(file.with_extension("lock"))?;
    // SAFETY: flock on a file this program holds open.
    if unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(held)
}

pub fn set(file: &Path, key: &Key, standing: Standing) -> io::Result<()> {
    std::fs::create_dir_all(file.parent().unwrap_or(file))?;
    let _held = lock(file)?;
    crate::common::damaged::may_write(file, t!("common-unreadable-name-box-permissions"))?;
    let text = read_small(file).unwrap_or_default();
    let end = key.line_end();
    let count = read(file, key)?.map_or(0, |(_, n)| n).wrapping_add(1);
    let mut lines: Vec<&str> = text.lines().filter(|l| entry_of(l).is_some_and(|(_, _, k)| k != end)).collect();
    let word = WORDS.iter().find(|(s, _)| *s == standing).map_or("off", |(_, w)| w);
    let line = format!("{word}\t{count}\t{end}");
    lines.push(&line);
    let skip = lines.len().saturating_sub(MOST_LINES);
    write_text(file, &(lines[skip..].join("\n") + "\n"))
}

pub fn answered(package: &str) -> bool {
    let start = name_line(package).line_end();
    read_small(&file()).is_ok_and(|text| text.lines().filter_map(entry_of).any(|(_, _, k)| k.starts_with(&start)))
}

pub fn given(package: &str) -> bool {
    let start = name_line(package).line_end();
    let lines = read_small(&file()).unwrap_or_default();
    lines.lines().filter_map(entry_of).any(|(s, _, k)| s == Standing::Always && k.starts_with(&start))
}

pub fn forget(package: &str) -> io::Result<()> {
    if !answered(package) {
        return Ok(());
    }
    let (file, start) = (file(), name_line(package).line_end());
    let _held = lock(&file)?;
    let text = read_small(&file)?;
    let left: String = text.lines().filter(|l| !entry_of(l).is_some_and(|(_, _, k)| k.starts_with(&start))).flat_map(|l| [l, "\n"]).collect();
    write_text(&file, &left)
}

pub(super) fn name_line(package: &str) -> Key {
    Key { package: package.into(), source: String::new() }
}

pub fn off(file: &Path, package: &str) -> io::Result<()> {
    let start = name_line(package).line_end();
    let text = read_small(file).unwrap_or_default();
    let given = text.lines().filter_map(entry_of).filter(|(s, _, k)| *s == Standing::Always && k.starts_with(&start));
    for (package, source) in given.filter_map(|(_, _, k)| k.split_once('\t')) {
        set(file, &Key { package: package.into(), source: source.into() }, Standing::Off)?;
    }
    set(file, &name_line(package), Standing::Off)
}

pub fn is_on(key: &Key) -> bool {
    matches!(read(&file(), key), Ok(Some((Standing::Always, _))))
}

pub fn is_never(key: &Key) -> bool {
    matches!(read(&file(), key), Ok(Some((Standing::Never, _))))
}

pub fn switch_on(key: &Key) -> io::Result<()> {
    set(&file(), key, Standing::Always)
}

pub fn switch_off(package: &str) -> io::Result<()> {
    off(&file(), package)
}
