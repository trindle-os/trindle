//! Which programs the person lets open without their sandbox.

use std::io::Read;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::super::loose;

const AT: &str = "trindle/sandbox-off";
const SOURCE: &str = "source";
const MOST: u64 = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Deb,
    AppImage,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    Debian,
    GitHub(String),
    File,
}

pub fn source_of(at: &Path) -> Source {
    read_own(&at.join(SOURCE)).map_or(Source::File, |l| Source::parse(&l))
}

impl Source {
    fn line(&self) -> String {
        match self {
            Source::Debian => "debian".into(),
            Source::GitHub(repo) => format!("github {repo}"),
            Source::File => "file".into(),
        }
    }

    fn parse(line: &str) -> Source {
        match line.trim() {
            "debian" => Source::Debian,
            l => l.strip_prefix("github ").filter(|r| !r.is_empty()).map_or(Source::File, |r| Source::GitHub(r.into())),
        }
    }
}

fn read_own(path: &Path) -> Option<String> {
    let f = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path).ok()?;
    let m = f.metadata().ok()?;
    // SAFETY: getuid only answers a number.
    if !m.is_file() || m.uid() != unsafe { libc::getuid() } || m.mode() & 0o022 != 0 || m.len() > MOST {
        return None;
    }
    let mut text = String::new();
    f.take(MOST).read_to_string(&mut text).ok()?;
    Some(text)
}

pub fn forget_source(at: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(at.join(SOURCE)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

pub fn keep_source(at: &Path, source: &Source) -> std::io::Result<()> {
    crate::common::files::write_whole_private(&at.join(SOURCE), source.line().as_bytes())
}

pub fn package_tie(at: &Path) -> Option<String> {
    let name = at.file_name()?.to_str()?;
    match source_of(at) {
        Source::File => std::fs::read_to_string(at.join("parts")).ok()?.lines().last().filter(|l| l.contains(super::super::parts::OWN))
            .map(|part| format!("file {name} {part}")),
        known => Some(format!("{} {name}", known.line())),
    }
}

pub fn image_tie(image: &std::fs::File) -> Option<String> {
    use sha2::{Digest, Sha256};
    let again = std::fs::File::open(format!("/proc/self/fd/{}", std::os::fd::AsRawFd::as_raw_fd(image))).ok()?;
    let mut sum = Sha256::new();
    std::io::copy(&mut crate::common::gentle::In::new(again), &mut sum).ok()?;
    Some(sum.finalize().iter().fold(String::from("sum "), |a, b| a + &format!("{b:02x}")))
}

fn place(data: &Path, kind: Kind, id: &str) -> Option<PathBuf> {
    let name = match kind {
        Kind::Deb if super::super::deb::valid_name(id) => format!("deb-{id}"),
        Kind::AppImage if loose::id_for(id) == id => format!("appimage-{id}"),
        _ => return None,
    };
    Some(data.join(AT).join(name))
}

pub fn answered_in(data: &Path, kind: Kind, id: &str) -> bool {
    place(data, kind, id).and_then(|p| read_own(&p)).is_some_and(|k| !k.is_empty())
}

pub fn off_in(data: &Path, kind: Kind, id: &str, tie: impl FnOnce() -> Option<String>) -> bool {
    let kept = place(data, kind, id).and_then(|p| read_own(&p)).filter(|k| !k.is_empty());
    kept.is_some_and(|k| tie() == Some(k))
}

pub fn keep_in(data: &Path, kind: Kind, id: &str, tie: &str, off: bool) -> std::io::Result<()> {
    let wrong = || std::io::Error::from(std::io::ErrorKind::InvalidInput);
    let at = place(data, kind, id).ok_or_else(wrong)?;
    if !off {
        return match std::fs::remove_file(&at) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    if tie.is_empty() || tie.len() as u64 > MOST {
        return Err(wrong());
    }
    std::fs::create_dir_all(data.join(AT))?;
    crate::common::files::write_whole_private(&at, tie.as_bytes())
}

pub fn forget(kind: Kind, id: &str) {
    if let Err(e) = keep_in(&super::data_home(), kind, id, "", false) {
        eprintln!("trindle-boxed: {id}: that its sandbox was off could not be forgotten: {e}");
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Ended {
    pub code: i32,
    pub shown: bool,
    pub ran: Duration,
}

const NOT_THERE: [i32; 2] = [126, 127];
const ASKED_TO_END: [i32; 4] = [128 + libc::SIGHUP, 128 + libc::SIGINT, 128 + libc::SIGKILL, 128 + libc::SIGTERM];

const OPENING: Duration = Duration::from_secs(30);

pub fn did_not_open(ended: Ended) -> bool {
    !ended.shown && ended.ran < OPENING && ended.code != 0 && !NOT_THERE.contains(&ended.code) && !ASKED_TO_END.contains(&ended.code)
}

pub fn part_missing(ended: Ended) -> bool {
    !ended.shown && ended.ran < OPENING && NOT_THERE.contains(&ended.code)
}

#[cfg(test)]
#[path = "unboxed_tests.rs"]
mod tests;
