//! Putting the keyring's file down so that a power cut at any moment leaves one that opens, and no copy is kept under an old key or in an old form.

use std::fs;
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::time::Duration;

use super::{backup, parse, Error, Store};
use crate::toolkit::t;

const MOST_BYTES: u64 = 64 << 20;
const TURN_TRIES: u32 = 50;
const TURN_WAIT: Duration = Duration::from_millis(20);

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Seal {
    Same,
    Fresh,
}

#[derive(Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub(super) enum Step {
    Folder,
    Write,
    Proved,
    BackupGone,
    Renamed,
}

pub(super) fn read(path: &Path) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    fs::File::open(path)?.take(MOST_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MOST_BYTES {
        return Err(Error::Damaged);
    }
    Ok(bytes)
}

pub(super) fn write(store: &mut Store, seal: Seal, expect: Option<&[u8]>) -> Result<(), Error> {
    let out = store.sealed()?;
    let path = store.path.clone();
    let dir = path.parent().ok_or_else(|| Error::Io(t!("keyring-error-no-folder").into()))?;
    stop(Step::Folder)?;
    fs::create_dir_all(dir)?;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    let _turn = take_turn(&path)?;
    let mut seal = seal;
    match read(&path) {
        Ok(now) if matches!(parse(&now), Err(Error::Newer)) => return Err(Error::Newer),
        Ok(now) if expect.is_some_and(|e| e != now) => return Ok(()),
        Ok(now) if parse(&now).is_ok_and(|p| p.version < super::VERSION) => seal = Seal::Fresh,
        Err(_) if expect.is_some() => return Ok(()),
        _ => {}
    }
    let temp = path.with_extension("new");
    let placed = put_down(&temp, &out)
        .and_then(|()| read(&temp))
        .and_then(|b| store.proves(&b).map_err(|_| Error::Io(t!("keyring-error-not-written").into())))
        .and_then(|()| stop(Step::Proved))
        .and_then(|()| place(&path, dir, &temp, seal));
    if let Err(e) = placed {
        let _ = fs::remove_file(&temp);
        return Err(e);
    }
    stop(Step::Renamed)?;
    if seal == Seal::Fresh {
        if let Err(e) = put_down(&temp, &out).and_then(|()| Ok(fs::rename(&temp, backup(&path))?)) {
            let _ = fs::remove_file(&temp);
            eprintln!("trindle-keyring: no backup of {}: {e}", path.display());
        }
    }
    if let Err(e) = fs::File::open(dir).and_then(|d| d.sync_all()) {
        eprintln!("trindle-keyring: {}: {e}", dir.display());
    }
    Ok(())
}

fn put_down(temp: &Path, out: &[u8]) -> Result<(), Error> {
    let mut f = fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600)
        .custom_flags(libc::O_NOFOLLOW).open(temp)?;
    f.set_permissions(fs::Permissions::from_mode(0o600))?;
    stop(Step::Write)?;
    f.write_all(out)?;
    f.sync_all()?;
    Ok(())
}

fn place(path: &Path, dir: &Path, temp: &Path, seal: Seal) -> Result<(), Error> {
    let bak = backup(path);
    if seal == Seal::Fresh {
        match fs::remove_file(&bak) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
        fs::File::open(dir)?.sync_all()?;
        stop(Step::BackupGone)?;
    } else if path.exists() {
        let _ = fs::remove_file(&bak);
        fs::hard_link(path, &bak)?;
    }
    fs::rename(temp, path)?;
    Ok(())
}

fn take_turn(path: &Path) -> Result<fs::File, Error> {
    let lock = fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).mode(0o600)
        .custom_flags(libc::O_NOFOLLOW).open(path.with_extension("lock"))?;
    for _ in 0..TURN_TRIES {
        // SAFETY: flock on a descriptor this function owns.
        if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(lock);
        }
        let e = std::io::Error::last_os_error();
        if e.raw_os_error() != Some(libc::EWOULDBLOCK) {
            return Err(e.into());
        }
        std::thread::sleep(TURN_WAIT);
    }
    Err(Error::Io(t!("keyring-error-busy").into()))
}

#[cfg(test)]
thread_local! {
    pub(super) static STOP: std::cell::Cell<Option<(Step, i32)>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
fn stop(at: Step) -> Result<(), Error> {
    match STOP.with(|s| s.get()) {
        Some((step, 0)) if step == at => panic!("the power went at {at:?}"),
        Some((step, n)) if step == at => Err(std::io::Error::from_raw_os_error(n).into()),
        _ => Ok(()),
    }
}

#[cfg(not(test))]
fn stop(_: Step) -> Result<(), Error> {
    Ok(())
}
