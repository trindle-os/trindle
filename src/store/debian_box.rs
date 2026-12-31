//! A Debian desktop app put in its own box.

use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::toolkit::t;
use super::boxed::install::Installed;
use super::{boxed, debian_apps, help, parts};

const LARGE: u64 = 1 << 30;
const ROOM_PER_BYTE: u64 = 4;
const ROOM_FLOOR: u64 = 256 << 20;
const FULL_BELOW: u64 = 16 << 20;
const FETCHING: &str = ".fetching";
const MOST_SAID: usize = 8000;
const MOST_FILES: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Offer {
    NoLists,
    No,
    Yes,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub version: String,
    pub size: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fetched {
    Offline,
    Failed,
}

pub trait World {
    fn offer(&self, package: &str) -> Offer;
    fn boxed(&self, package: &str) -> bool;
    fn candidate(&self, package: &str) -> Option<Candidate>;
    fn room(&self, at: &Path) -> Option<u64>;
    fn fetch(&self, package: &str, into: &Path) -> Result<(), Fetched>;
    fn control(&self, deb: &Path) -> String;
    fn put_in(&self, deb: &Path) -> Result<Installed, String>;
}

pub struct Real;

impl World for Real {
    fn offer(&self, package: &str) -> Offer {
        let lists = Path::new(debian_apps::LISTS);
        if debian_apps::files_in(lists).is_empty() {
            Offer::NoLists
        } else if debian_apps::listed(lists, package) {
            Offer::Yes
        } else {
            Offer::No
        }
    }

    fn boxed(&self, package: &str) -> bool {
        boxed::version(package).is_some()
    }

    fn candidate(&self, package: &str) -> Option<Candidate> {
        let c = boxed::needs::candidate(package)?;
        let size = parts::field_of(&c, "Size").parse().ok().filter(|s| *s > 0)?;
        Some(Candidate { version: parts::field_of(&c, "Version"), size })
    }

    fn room(&self, at: &Path) -> Option<u64> {
        crate::common::home_snapshots::room_on(at).map(|r| r.free)
    }

    fn fetch(&self, package: &str, into: &Path) -> Result<(), Fetched> {
        let mut apt = Command::new("apt-get");
        apt.args(["download", "-q", "--", package]).current_dir(into).stdin(Stdio::null());
        let out = crate::common::run::parsed(&mut apt).output().map_err(|_| Fetched::Failed)?;
        if out.status.success() {
            return Ok(());
        }
        let said = [&out.stdout[..], &out.stderr[..]].map(|b| String::from_utf8_lossy(&b[..b.len().min(MOST_SAID)]).into_owned()).join("\n");
        Err(if offline_in(&said) { Fetched::Offline } else { Fetched::Failed })
    }

    fn control(&self, deb: &Path) -> String {
        parts::control_of(deb)
    }

    fn put_in(&self, deb: &Path) -> Result<Installed, String> {
        boxed::install::install(deb, &boxed::unboxed::Source::Debian, |_| {})
    }
}

pub(super) fn offline_in(said: &str) -> bool {
    ["Could not resolve", "Temporary failure resolving", "Could not connect", "Unable to connect", "Network is unreachable", "No route to host", "Connection failed"]
        .iter().any(|w| said.contains(w))
}

struct Work(PathBuf);

impl Work {
    fn make(at: &Path) -> std::io::Result<Work> {
        match std::fs::remove_dir_all(at) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        std::fs::DirBuilder::new().mode(0o700).create(at)?;
        Ok(Work(at.to_path_buf()))
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Not {
    pub words: String,
    pub page: &'static str,
    pub large: bool,
}

fn not(words: impl Into<String>) -> Not {
    Not { words: words.into(), page: help::INSTALL, large: false }
}

pub fn install(package: &str, name: &str, told: bool) -> Result<Option<Installed>, Not> {
    install_with(&Real, package, name, told, &boxed::folders().join(FETCHING))
}

pub(super) fn install_with(world: &impl World, package: &str, name: &str, told: bool, at: &Path) -> Result<Option<Installed>, Not> {
    let full = || not(t!("store-debian-disk-full", name = name));
    if !crate::common::apt_choice::valid_name(package) {
        return Err(not(t!("store-debian-not-listed")));
    }
    match world.offer(package) {
        Offer::Yes => {}
        Offer::No => return Err(not(t!("store-debian-not-listed"))),
        Offer::NoLists => return Err(not(t!("store-debian-no-lists"))),
    }
    if world.boxed(package) {
        return Ok(None);
    }
    let wanted = world.candidate(package).ok_or_else(|| not(t!("store-debian-not-listed")))?;
    if wanted.size > LARGE && !told {
        return Err(Not { large: true, ..not(t!("store-debian-large", name = name, size = super::github::size_text(wanted.size))) });
    }
    let beside = at.parent().unwrap_or(at);
    std::fs::create_dir_all(beside).map_err(|e| not(e.to_string()))?;
    if world.room(beside).is_some_and(|free| free < wanted.size.saturating_mul(ROOM_PER_BYTE).saturating_add(ROOM_FLOOR)) {
        return Err(full());
    }
    let work = Work::make(at).map_err(|e| not(e.to_string()))?;
    let nearly_full = || world.room(beside).is_some_and(|free| free < FULL_BELOW);
    world.fetch(package, &work.0).map_err(|why| match why {
        Fetched::Offline => Not { page: help::OFFLINE, ..not(t!("store-debian-offline")) },
        Fetched::Failed if nearly_full() => full(),
        Fetched::Failed => not(t!("store-debian-not-fetched", name = name)),
    })?;
    let file = the_file(world, package, name, &wanted, &work.0)?;
    world.put_in(&file).map(Some).map_err(|why| if nearly_full() { full() } else { Not { page: help::DEB, ..not(why) } })
}

fn the_file(world: &impl World, package: &str, name: &str, wanted: &Candidate, folder: &Path) -> Result<PathBuf, Not> {
    let found: Vec<PathBuf> = std::fs::read_dir(folder).map_err(|e| not(e.to_string()))?.flatten().take(MOST_FILES)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()) && e.path().extension().is_some_and(|x| x == "deb"))
        .map(|e| e.path()).collect();
    let [file] = &found[..] else { return Err(not(t!("store-debian-not-fetched", name = name))) };
    if std::fs::symlink_metadata(file).map_err(|e| not(e.to_string()))?.len() != wanted.size {
        return Err(not(t!("store-debian-cut-short", name = name)));
    }
    let control = world.control(file);
    if parts::field_of(&control, "Package") != package || parts::field_of(&control, "Version") != wanted.version {
        return Err(not(t!("store-debian-wrong-file", name = name)));
    }
    Ok(file.clone())
}

#[path = "debian_box_tests.rs"]
#[cfg(test)]
mod debian_box_tests;
