//! The sockets of the floating buttons.

use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::path::{Path, PathBuf};

use crate::common::{float, float_socket};
use crate::store::copied_guard::{from_me, listener, recv_message, send_message};

#[derive(Debug, PartialEq)]
pub enum Read {
    Packet(Vec<u8>),
    Bad,
    Gone,
    Empty,
}

fn clear_stale(path: &Path) -> bool {
    use std::os::unix::fs::FileTypeExt;
    match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => true,
        Ok(m) if m.file_type().is_socket() => std::fs::remove_file(path).is_ok(),
        _ => {
            eprintln!("trindle-ring: {} is in the way of a floating button's socket and is not a socket", path.display());
            false
        }
    }
}

fn nonblocking(fd: RawFd) -> io::Result<()> {
    // SAFETY: fcntl on a descriptor the caller holds, with plain flag values.
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    // SAFETY: the same descriptor and a flag value read from it just now.
    if flags < 0 || unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub fn listen(id: &str) -> Option<(OwnedFd, PathBuf)> {
    bind_at(float_socket::ensure(id)?, id)
}

pub fn bind_at(path: PathBuf, id: &str) -> Option<(OwnedFd, PathBuf)> {
    if !clear_stale(&path) {
        return None;
    }
    let made = listener(&path).and_then(|fd| nonblocking(fd.as_raw_fd()).map(|()| fd));
    match made {
        Ok(fd) => Some((fd, path)),
        Err(e) => {
            eprintln!("trindle-ring: no floating button socket for {id}: {e}");
            None
        }
    }
}

pub fn remove(path: &Path) {
    use std::os::unix::fs::FileTypeExt;
    if path.symlink_metadata().is_ok_and(|m| m.file_type().is_socket()) {
        let _ = std::fs::remove_file(path);
    }
}

pub fn accept(listener: RawFd) -> Option<OwnedFd> {
    loop {
        // SAFETY: accept4 on a listening socket held open by the caller; the peer's name is not wanted.
        let raw = unsafe { libc::accept4(listener, std::ptr::null_mut(), std::ptr::null_mut(), libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK) };
        if raw < 0 {
            if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return None;
        }
        // SAFETY: a descriptor the kernel has just made for this process, that nothing else owns.
        let fd = unsafe { OwnedFd::from_raw_fd(raw) };
        if from_me(fd.as_raw_fd()) {
            return Some(fd);
        }
    }
}

pub fn read(fd: RawFd) -> Read {
    match recv_message(fd, float::PACKET_MAX) {
        Ok(Some((body, fds))) if fds.is_empty() => Read::Packet(body),
        Ok(Some(_)) => Read::Bad,
        Ok(None) => Read::Gone,
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => Read::Empty,
        Err(e) if e.kind() == io::ErrorKind::InvalidData => Read::Bad,
        Err(_) => Read::Gone,
    }
}

pub fn send(fd: RawFd, text: &str) -> bool {
    send_message(fd, text.as_bytes(), &[]).is_ok()
}
