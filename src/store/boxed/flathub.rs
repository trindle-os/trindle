//! A Flathub app given all that Flatpak allows.

use std::io::{Error, ErrorKind, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::common::files::write_whole_private;

const EVERYTHING: [&str; 10] = ["--share=network", "--share=ipc", "--socket=wayland", "--socket=x11", "--socket=pulseaudio", "--socket=cups",
    "--socket=pcsc", "--device=all", "--filesystem=host", "--allow=bluetooth"];

const AT: &str = "trindle/flathub-before";
const NONE: &[u8] = b"none\n";
const SOME: &[u8] = b"kept\n";
const MOST: u64 = 256 * 1024;

fn checked(app: &str) -> Result<&str, Error> {
    crate::common::access::plain_app_id(app).then_some(app).ok_or_else(|| ErrorKind::InvalidInput.into())
}

fn kept_at(data: &Path, app: &str) -> PathBuf {
    data.join(AT).join(app)
}

fn overrides(data: &Path, app: &str) -> PathBuf {
    data.join("flatpak/overrides").join(app)
}

fn bytes(path: &Path) -> Result<Option<Vec<u8>>, Error> {
    let file = match std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        file => file?,
    };
    if !file.metadata()?.is_file() {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut out = Vec::new();
    file.take(MOST + 1).read_to_end(&mut out)?;
    if out.len() as u64 > MOST { Err(ErrorKind::FileTooLarge.into()) } else { Ok(Some(out)) }
}

pub fn on_in(data: &Path, app: &str) -> bool {
    checked(app).is_ok() && std::fs::symlink_metadata(kept_at(data, app)).is_ok_and(|m| m.is_file())
}

fn turn_in(data: &Path, app: &str, on: bool, flatpak: impl Fn(&[&str]) -> Result<(), Error>) -> Result<(), Error> {
    let (kept, at) = (kept_at(data, checked(app)?), overrides(data, app));
    if on {
        if on_in(data, app) {
            return Ok(());
        }
        let before = bytes(&at)?.map_or_else(|| NONE.to_vec(), |b| [SOME, &b].concat());
        std::fs::create_dir_all(data.join(AT))?;
        write_whole_private(&kept, &before)?;
        let mut words = vec!["override", "--user"];
        words.extend(EVERYTHING);
        words.push(app);
        return flatpak(&words).inspect_err(|_| {
            if let Err(e) = back(&kept, &at) {
                eprintln!("trindle-boxed: {app}: its permissions could not be put back: {e}");
            }
        });
    }
    if on_in(data, app) { back(&kept, &at) } else { Ok(()) }
}

fn back(kept: &Path, at: &Path) -> Result<(), Error> {
    let held = bytes(kept)?.ok_or(ErrorKind::NotFound)?;
    match held.strip_prefix(SOME) {
        Some(before) => crate::common::files::write_whole(at, before)?,
        None if held == NONE => match std::fs::remove_file(at) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
            _ => {}
        },
        None => return Err(ErrorKind::InvalidData.into()),
    }
    std::fs::remove_file(kept)
}

pub fn own_in(data: &Path, app: &str) -> Result<Option<Vec<u8>>, Error> {
    if !on_in(data, app) {
        return bytes(&overrides(data, checked(app)?));
    }
    let held = bytes(&kept_at(data, app))?.ok_or(ErrorKind::NotFound)?;
    match held.strip_prefix(SOME) {
        Some(before) => Ok(Some(before.to_vec())),
        None if held == NONE => Ok(None),
        None => Err(ErrorKind::InvalidData.into()),
    }
}

fn all_in(data: &Path) -> Vec<String> {
    std::fs::read_dir(data.join(AT)).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok())
        .filter(|app| on_in(data, app)).collect()
}

fn as_set_in(data: &Path, copies: &Path) -> Result<(), Error> {
    for app in all_in(data) {
        match own_in(data, &app)? {
            Some(own) => crate::common::files::write_whole(&copies.join(app), &own)?,
            None => std::fs::remove_file(copies.join(app)).or_else(|e| if e.kind() == ErrorKind::NotFound { Ok(()) } else { Err(e) })?,
        }
    }
    Ok(())
}

pub fn as_set(copies: &Path) -> Result<(), Error> {
    as_set_in(&super::data_home(), copies)
}

fn all_back_in(data: &Path) -> Result<(), Error> {
    all_in(data).iter().try_for_each(|app| turn_in(data, app, false, |_| Ok(())))
}

pub fn all_back() -> Result<(), Error> {
    all_back_in(&super::data_home())
}

const SYSTEM: &str = "/var/lib/flatpak/app";

fn left(app: &str, places: [&Path; 2]) -> bool {
    places.iter().any(|p| !matches!(std::fs::symlink_metadata(p.join(app)), Err(e) if e.kind() == ErrorKind::NotFound))
}

pub(super) fn is_there(app: &str) -> bool {
    checked(app).is_ok() && left(app, [&super::data_home().join("flatpak/app"), Path::new(SYSTEM)])
}

fn gone(at: &Path, places: [&Path; 2]) -> Vec<String> {
    std::fs::read_dir(at).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok())
        .filter(|app| checked(app).is_ok() && !left(app, places)).collect()
}

fn forget_gone_in(data: &Path, system: &Path) {
    let own = data.join("flatpak/app");
    for app in gone(&data.join(AT), [&own, system]) {
        if let Err(e) = turn_in(data, &app, false, |_| Ok(())) {
            eprintln!("trindle-boxed: {app}: its permissions could not be put back: {e}");
        }
    }
    let told = data.join(crate::store::first_opening::FLATHUB_TOLD);
    for app in gone(&told, [&own, system]) {
        if let Err(e) = std::fs::remove_dir_all(told.join(&app)) {
            eprintln!("trindle-boxed: {app}: what it was said to use could not be forgotten: {e}");
        }
    }
}

pub fn forget_gone() {
    forget_gone_in(&super::data_home(), Path::new(SYSTEM));
}

pub fn on(app: &str) -> bool {
    on_in(&super::data_home(), app)
}

pub fn turn(app: &str, on: bool) -> Result<(), Error> {
    turn_in(&super::data_home(), app, on, |words| {
        let out = Command::new(crate::common::system_programs::FLATPAK).args(words).output()?;
        if out.status.success() { Ok(()) } else { Err(Error::other(String::from_utf8_lossy(&out.stderr).trim().to_string())) }
    })
}

#[cfg(test)]
#[path = "flathub_tests.rs"]
mod tests;
