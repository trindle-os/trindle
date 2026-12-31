//! The pipe Debian's own askpass offers, so something other than a person can answer.

use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::io::AsRawFd;

use zeroize::Zeroizing;

use crate::keys::Secret;

const PATH: &str = "/lib/cryptsetup/passfifo";
const CLEVIS: &str = "/usr/bin/clevis";
const TRIED: &str = "/run/trindle-unlock-chip-tried";
const CHIP_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

pub struct PassFifo {
    file: std::fs::File,
}

impl PassFifo {
    pub fn open() -> Option<PassFifo> {
        let path = std::ffi::CString::new(PATH).ok()?;
        // SAFETY: a valid C string; mkfifo reads nothing else of ours.
        if unsafe { libc::mkfifo(path.as_ptr(), 0o600) } != 0
            && std::io::Error::last_os_error().kind() != std::io::ErrorKind::AlreadyExists
        {
            return None;
        }
        let file = std::fs::OpenOptions::new().read(true).write(true)
            .custom_flags(libc::O_NONBLOCK).open(PATH).ok()?;
        Some(PassFifo { file })
    }

    pub fn fd(&self) -> std::os::unix::io::RawFd {
        self.file.as_raw_fd()
    }

    pub fn wait_for_chip(&mut self, stopped: &std::sync::atomic::AtomicBool) -> Option<Secret> {
        if !std::path::Path::new(CLEVIS).exists() || std::path::Path::new(TRIED).exists() {
            return None;
        }
        let _ = std::fs::write(TRIED, b"");
        self.wait_until(std::time::Instant::now() + CHIP_WAIT, stopped)
    }

    fn wait_until(&mut self, until: std::time::Instant, stopped: &std::sync::atomic::AtomicBool) -> Option<Secret> {
        loop {
            let left = until.saturating_duration_since(std::time::Instant::now());
            if left.is_zero() || stopped.load(std::sync::atomic::Ordering::SeqCst) {
                return None;
            }
            let mut waiting = libc::pollfd { fd: self.fd(), events: libc::POLLIN, revents: 0 };
            let ms = i32::try_from(left.as_millis().min(1000)).unwrap_or(1000);
            // SAFETY: one pollfd that lives across the call.
            if unsafe { libc::poll(&mut waiting, 1, ms) } > 0 {
                if let Some(key) = self.take() {
                    return Some(key);
                }
            }
        }
    }

    pub fn take(&mut self) -> Option<Secret> {
        let mut key = Zeroizing::new(Vec::with_capacity(64 << 10));
        let mut chunk = Zeroizing::new([0u8; 512]);
        loop {
            match self.file.read(&mut chunk[..]) {
                Ok(0) => break,
                Ok(n) => key.extend_from_slice(&chunk[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        (!key.is_empty()).then_some(key)
    }
}

impl Drop for PassFifo {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(PATH);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    fn pipe() -> (std::mem::ManuallyDrop<PassFifo>, std::fs::File) {
        use std::os::fd::FromRawFd;
        let mut ends = [0; 2];
        // SAFETY: pipe2 fills in the two descriptors it opens, each owned by one File from here on.
        assert_eq!(unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_NONBLOCK) }, 0);
        // SAFETY: as above.
        let (read, write) = unsafe { (std::fs::File::from_raw_fd(ends[0]), std::fs::File::from_raw_fd(ends[1])) };
        (std::mem::ManuallyDrop::new(PassFifo { file: read }), write)
    }

    #[test]
    fn the_quiet_wait_for_the_chip_ends_on_a_signal() {
        use crate::test_clock::{self, TURNS};
        use std::io::Write;
        let (mut waiting, mut chip) = pipe();
        let far = test_clock::origin() + std::time::Duration::from_secs(24 * 3600);
        let stopped = std::sync::Arc::new(AtomicBool::new(false));
        let signal = stopped.clone();
        let soon = std::thread::spawn(move || {
            test_clock::let_pass(200);
            signal.store(true, Ordering::SeqCst);
        });
        let ended = test_clock::prompt(TURNS, move || {
            let none = waiting.wait_until(far, &stopped).is_none();
            (none, waiting)
        });
        soon.join().unwrap();
        let Some((true, mut waiting)) = ended else { panic!("ended by the signal, not by its time") };
        chip.write_all(b"the key").unwrap();
        let key = waiting.wait_until(far, &AtomicBool::new(false));
        assert_eq!(key.as_deref().map(|k| &k[..]), Some(&b"the key"[..]));
        assert!(waiting.wait_until(far, &AtomicBool::new(true)).is_none(), "nothing waited for after a signal");
    }
}
