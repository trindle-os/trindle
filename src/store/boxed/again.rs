//! An app that is already running and is started again with a link.

use std::io::{Read, Write};
use std::os::fd::{FromRawFd, OwnedFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::process::Command;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use super::{link_rules, run};

const SOCKET: &str = "again";
const ANSWERS_IN: Duration = Duration::from_secs(2);
const MOST: usize = 64 * 1024;
const TAKEN: u8 = b't';
const STARTED: u8 = b'1';
const NOT_STARTED: u8 = b'0';
static HANDING: Mutex<()> = Mutex::new(());

fn send(to: &mut UnixStream, words: &[&str]) -> std::io::Result<()> {
    let text = words.join("\0");
    if text.len() > MOST {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    let mut all = (text.len() as u32).to_be_bytes().to_vec();
    all.extend(text.as_bytes());
    to.write_all(&all)
}

fn take(from: &mut UnixStream) -> std::io::Result<Vec<String>> {
    let mut size = [0u8; 4];
    from.read_exact(&mut size)?;
    let size = u32::from_be_bytes(size) as usize;
    if size > MOST {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut text = vec![0u8; size];
    from.read_exact(&mut text)?;
    let text = String::from_utf8(text).map_err(|_| std::io::ErrorKind::InvalidData)?;
    Ok(text.split('\0').map(String::from).collect())
}

fn byte(from: &mut UnixStream, within: Duration) -> Option<u8> {
    let mut one = [0u8];
    from.set_read_timeout(Some(within)).ok()?;
    from.read_exact(&mut one).ok()?;
    Some(one[0])
}

fn taken(from: &mut UnixStream, within: Duration) -> bool {
    byte(from, within) == Some(TAKEN)
}

fn mark(app_id: &str, allowed: &[String]) -> String {
    let mut allowed: Vec<&str> = allowed.iter().map(String::as_str).collect();
    allowed.sort_unstable();
    format!("{app_id} {}", allowed.join(" "))
}

pub fn listen(at: &Path, app_id: &str, allowed: &[String]) -> std::io::Result<OwnedFd> {
    let (mut ours, theirs) = UnixStream::pair()?;
    let (listener, own) = (UnixListener::bind(at.join(SOCKET))?, mark(app_id, allowed));
    std::thread::Builder::new().name("box-again".into()).spawn(move || {
        for from in listener.incoming() {
            let Ok(mut from) = from else { return };
            let said = from.set_read_timeout(Some(ANSWERS_IN)).and_then(|()| take(&mut from)).unwrap_or_default();
            let [whose, words @ ..] = said.as_slice() else { continue };
            if *whose != own {
                continue;
            }
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            if send(&mut ours, &words).is_err() || !taken(&mut ours, ANSWERS_IN) {
                return;
            }
            let _ = from.write_all(&[TAKEN]);
            let Some(result) = byte(&mut ours, ANSWERS_IN) else { return };
            let _ = from.write_all(&[result]);
        }
    })?;
    Ok(theirs.into())
}

fn only_links(given: &[String]) -> bool {
    !given.is_empty() && given.iter().all(|w| link_rules::read(w).is_some_and(|l| l.text == *w))
}

pub fn handed(app_id: &str, allowed: &[String], command: &[String], given: &[String]) -> bool {
    only_links(given) && handed_in(&run::boxed_runs(), app_id, allowed, command)
}

fn handed_in(runs: &Path, app_id: &str, allowed: &[String], command: &[String]) -> bool {
    let own = mark(app_id, allowed);
    let pass = std::env::var("XDG_ACTIVATION_TOKEN").unwrap_or_default();
    let words: Vec<&str> = [own.as_str(), pass.as_str()].into_iter().chain(command.iter().map(String::as_str)).collect();
    std::fs::read_dir(runs).into_iter().flatten().flatten().filter(|e| run::is_run_of(&e.file_name().to_string_lossy(), app_id)).any(|e| {
        UnixStream::connect(e.path().join(SOCKET)).is_ok_and(|mut to| {
            send(&mut to, &words).is_ok() && taken(&mut to, ANSWERS_IN * 2) && byte(&mut to, ANSWERS_IN) != Some(NOT_STARTED)
        })
    })
}

pub fn take_all(from: OwnedFd, like: &Command) {
    let changed: Vec<_> = like.get_envs().map(|(k, v)| (k.to_owned(), v.map(ToOwned::to_owned))).collect();
    let mut from = UnixStream::from(from);
    let _ = std::thread::Builder::new().name("box-again".into()).spawn(move || {
        while let Ok(words) = take(&mut from) {
            let [pass, program, args @ ..] = words.as_slice() else { return };
            let mut c = Command::new(program);
            c.args(args);
            for (name, value) in &changed {
                match value {
                    Some(value) => c.env(name, value),
                    None => c.env_remove(name),
                };
            }
            if !pass.is_empty() {
                c.env("XDG_ACTIVATION_TOKEN", pass);
            }
            let held = HANDING.lock().unwrap_or_else(PoisonError::into_inner);
            if from.write_all(&[TAKEN]).is_err() {
                return;
            }
            let started = c.spawn();
            let _ = from.write_all(&[if started.is_ok() { STARTED } else { NOT_STARTED }]);
            drop(held);
            if let Ok(mut child) = started {
                let _ = std::thread::Builder::new().name("box-again-end".into()).spawn(move || child.wait());
            }
        }
    });
}

pub fn ending() {
    std::mem::forget(HANDING.lock().unwrap_or_else(PoisonError::into_inner));
}

pub fn own_end(fd: i32) -> Option<OwnedFd> {
    // SAFETY: fcntl only asks for and sets the descriptor's flags; one that is not open gives -1.
    if fd < 3 || unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) } != 0 {
        return None;
    }
    // SAFETY: the descriptor is open and was handed to this process alone, by its number, to be its own.
    Some(unsafe { OwnedFd::from_raw_fd(fd) })
}

#[cfg(test)]
#[path = "again_tests.rs"]
mod tests;
