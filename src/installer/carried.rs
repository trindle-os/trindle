//! Flatpak, carried on the stick and not installed.

use std::path::{Path, PathBuf};

use crate::admin::flatpak::{installed_names, write_record, CARRIED, CARRIED_LIST, PACKAGES, RECORD};
use crate::admin::wifi_driver::{package_of, plain_file, MOST_FILES, NO_SOURCES};
use crate::toolkit::t;

pub(super) type Chroot<'a> = &'a dyn Fn(&[&str]) -> Result<(), String>;

const LIST_MOST: u64 = 64 * 1024;

pub(super) fn flatpak(on: bool, target: &Path, chroot: Chroot, listing: &dyn Fn() -> String) -> Vec<String> {
    let folder = target.join(CARRIED.trim_start_matches('/'));
    let mut problems = Vec::new();
    if on {
        match put_in(&folder, target, chroot, listing) {
            Ok(Some(why)) => problems.push(t!("installer-flatpak-parts-kept", why = why)),
            Ok(None) => {}
            Err(why) => problems.push(t!("installer-flatpak-failed", why = why)),
        }
    }
    match std::fs::remove_dir_all(&folder) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => problems.push(t!("installer-flatpak-copy-kept", why = e.to_string())),
        _ => {
            if let Some(optional) = folder.parent() {
                // Only when nothing else is carried beside it.
                let _ = std::fs::remove_dir(optional);
            }
        }
    }
    problems
}

fn listed(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let list = crate::common::files::read_within(&folder.join(CARRIED_LIST), LIST_MOST).map_err(|e| e.to_string())?;
    let names: Vec<&str> = list.lines().filter_map(|l| l.split('\t').next()).map(str::trim).filter(|n| !n.is_empty()).collect();
    if names.is_empty() || names.len() > MOST_FILES || !names.iter().all(|n| plain_file(n)) {
        return Err(t!("installer-flatpak-list-bad").into());
    }
    let files: Vec<PathBuf> = names.iter().map(|n| folder.join(n)).collect();
    let plain = |f: &PathBuf| std::fs::symlink_metadata(f).is_ok_and(|m| m.is_file());
    if !files.iter().all(plain) || !PACKAGES.iter().all(|p| files.iter().any(|f| package_of(f) == *p)) {
        return Err(t!("installer-flatpak-list-bad").into());
    }
    Ok(files)
}

fn auto_marked(names: &[String]) -> Vec<String> {
    let mut marked: Vec<String> = names.iter().filter(|n| !PACKAGES.contains(&n.as_str())).cloned().collect();
    marked.sort();
    marked.dedup();
    marked
}

fn added(carried: &[String], before: &std::collections::BTreeSet<String>) -> Vec<String> {
    let mut new: Vec<String> = carried.iter().filter(|n| !before.contains(*n)).cloned().collect();
    new.sort();
    new.dedup();
    new
}

fn carried_names(files: &[PathBuf]) -> Vec<String> {
    files.iter().map(|f| package_of(f)).collect()
}

fn put_in(folder: &Path, target: &Path, chroot: Chroot, listing: &dyn Fn() -> String) -> Result<Option<String>, String> {
    let files = listed(folder)?;
    let before = installed_names(&listing());
    if before.is_empty() {
        return Err(t!("installer-flatpak-list-bad").into());
    }
    write_record(&target.join(RECORD.trim_start_matches('/')), &before)?;
    let inside: Vec<String> = files.iter().filter_map(|f| f.file_name()).map(|n| format!("{CARRIED}/{}", n.to_string_lossy())).collect();
    let mut argv = vec!["env", "DEBIAN_FRONTEND=noninteractive", "apt-get", "-y", "-q", "--no-install-recommends", "--no-remove"];
    argv.extend(NO_SOURCES);
    argv.push("install");
    argv.extend(inside.iter().map(String::as_str));
    let new = added(&carried_names(&files), &before);
    chroot(&argv).map_err(|why| {
        if new.is_empty() {
            return why;
        }
        let mut back = vec!["dpkg", "--purge", "--force-depends"];
        back.extend(new.iter().map(String::as_str));
        match chroot(&back) {
            Ok(()) => why,
            Err(more) => format!("{why} {more}"),
        }
    })?;
    let unregistered = crate::admin::flatpak::register_in(target).err();
    let marked = auto_marked(&new);
    if marked.is_empty() {
        return Ok(unregistered);
    }
    let mut mark = vec!["apt-mark", "auto"];
    mark.extend(marked.iter().map(String::as_str));
    Ok(chroot(&mark).err().or(unregistered))
}

#[cfg(test)]
mod tests;
