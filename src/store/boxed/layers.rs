//! A package's files over the computer's where something is mounted inside /usr or /etc.

use std::collections::BTreeMap;
use std::fs::FileType;
use std::path::{Path, PathBuf};
use super::walls::real_dir;

pub const MOST_WORDS: usize = 6000;

pub fn mounted() -> Vec<PathBuf> {
    let read = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    crate::common::home_snapshots::mounts(&read).into_iter().map(|m| PathBuf::from(m.point)).collect()
}

pub fn splits(mounts: &[PathBuf], folder: &Path) -> bool {
    mounts.iter().any(|m| m != folder && m.starts_with(folder))
}

fn names(folder: &Path) -> BTreeMap<String, FileType> {
    std::fs::read_dir(folder).into_iter().flatten().flatten().take(MOST_WORDS)
        .filter_map(|e| Some((e.file_name().into_string().ok()?, e.file_type().ok()?))).collect()
}

pub fn parts(mounts: &[PathBuf], system: &Path, own: &Path, most: usize) -> Option<Vec<String>> {
    let mut args = Vec::new();
    lay(mounts, system, own, &mut args, most).then_some(args)
}

fn lay(mounts: &[PathBuf], system: &Path, own: &Path, args: &mut Vec<String>, most: usize) -> bool {
    let (theirs, ours) = (names(system), names(own));
    let all: std::collections::BTreeSet<&String> = theirs.keys().chain(ours.keys()).collect();
    let word = |p: &Path| p.to_string_lossy().into_owned();
    args.extend(["--tmpfs".to_string(), word(system)]);
    for name in all {
        if args.len() > most {
            return false;
        }
        let (at, from) = (system.join(name), own.join(name));
        let there = theirs.get(name);
        let laid = ours.get(name).filter(|k| k.is_dir() || !there.is_some_and(FileType::is_dir));
        match laid {
            Some(k) if k.is_dir() && real_dir(&from) => {
                if !there.is_some_and(FileType::is_dir) {
                    args.extend(["--ro-bind".into(), word(&from), word(&at)]);
                } else if splits(mounts, &at) {
                    if !lay(mounts, &at, &from, args, most) {
                        return false;
                    }
                    args.extend(["--remount-ro".into(), word(&at)]);
                } else {
                    args.extend(["--overlay-src".into(), word(&at), "--overlay-src".into(), word(&from), "--ro-overlay".into(), word(&at)]);
                }
            }
            Some(k) if k.is_file() => args.extend(["--ro-bind".into(), word(&from), word(&at)]),
            Some(k) if k.is_symlink() => link(&from, &at, args),
            _ => match there {
                Some(k) if k.is_symlink() => link(&at, &at, args),
                Some(_) => args.extend(["--ro-bind".into(), word(&at), word(&at)]),
                None => {}
            },
        }
    }
    args.len() <= most
}

fn link(from: &Path, at: &Path, args: &mut Vec<String>) {
    if let Some(to) = std::fs::read_link(from).ok().and_then(|t| t.into_os_string().into_string().ok()) {
        args.extend(["--symlink".to_string(), to, at.to_string_lossy().into_owned()]);
    }
}

#[cfg(test)]
#[path = "layers_tests.rs"]
mod tests;
