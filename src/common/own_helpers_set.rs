//! Changing the marks `own_helpers` reads, which are root's record.

use std::io;

use super::own_helpers::{allowed_devices, on as marked, Helper};
use trindle_shared::hands_record::{made_id, DEVICE, ON_SCREEN_KEYBOARD, SCREEN_READER};

pub fn switch(helper: Helper, on: bool, own: bool) -> io::Result<()> {
    let on = on && own;
    if marked(helper) == on {
        return Ok(());
    }
    let word = match helper {
        Helper::Reader => SCREEN_READER,
        Helper::Keyboard => ON_SCREEN_KEYBOARD,
    };
    if on { keep(word, None) } else { drop(word, None) }
}

pub fn allow_device(id: &str, on: bool, own: bool) -> io::Result<()> {
    if !own {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "not the person's own press"));
    }
    let id = made_id(id).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no maker and model"))?;
    if allowed_devices().contains(&id) == on {
        return Ok(());
    }
    if on { keep(DEVICE, Some(&id)) } else { drop(DEVICE, Some(&id)) }
}

#[cfg(not(test))]
fn keep(_: &str, _: Option<&str>) -> io::Result<()> {
    Ok(())
}

#[cfg(not(test))]
fn drop(what: &str, id: Option<&str>) -> io::Result<()> {
    use super::run;
    let mut argv = vec![super::system_programs::PKEXEC.to_string(), run::admin_helper(), "hands-drop".into(), what.into()];
    argv.extend(id.map(String::from));
    let (ok, _, err) = run::captured(&argv, None);
    if ok { Ok(()) } else { Err(io::Error::other(run::admin_error(&err))) }
}

#[cfg(test)]
fn keep(what: &str, id: Option<&str>) -> io::Result<()> {
    kept(what, id, true)
}

#[cfg(test)]
fn drop(what: &str, id: Option<&str>) -> io::Result<()> {
    kept(what, id, false)
}

#[cfg(test)]
pub fn kept(what: &str, id: Option<&str>, on: bool) -> io::Result<()> {
    use trindle_shared::hands_record::{read_checked, MOST};
    let Some((file, owner)) = super::own_helpers::kept() else {
        return Err(io::Error::new(io::ErrorKind::NotFound, "no record to keep it in"));
    };
    if std::fs::symlink_metadata(&file).is_ok_and(|m| !m.is_file()) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a file"));
    }
    let mut record = read_checked(&file, owner).map_err(io::Error::other)?;
    if !record.set(what, id, on) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not something the record holds"));
    }
    let text = record.text();
    if text.len() as u64 > MOST {
        return Err(io::Error::new(io::ErrorKind::StorageFull, "too many to keep"));
    }
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    super::files::write_whole_private(&file, text.as_bytes())?;
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(trindle_shared::hands_record::RECORD_MODE))
}
