//! Typing, read from the console the kernel has already set up, so the keyboard layout chosen when the system was installed is the one that works.

use std::io::{Read, Write};
use std::os::unix::io::AsRawFd;

use zeroize::Zeroizing;

pub enum Key {
    Char(char),
    Backspace,
    Enter,
    Clear,
    Show,
    Restart,
    Off,
}

pub type Secret = Zeroizing<Vec<u8>>;

pub use crate::typed::Typed;

pub fn into_key(typed: Typed) -> Secret {
    typed.into_bytes()
}

struct Plain<'a>(&'a std::sync::atomic::AtomicBool);

impl std::io::Read for Plain<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let mut waiting = libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 };
        loop {
            if self.0.load(std::sync::atomic::Ordering::SeqCst) {
                return Err(std::io::Error::other("stopped"));
            }
            // SAFETY: one pollfd that lives across the call, on standard input, which stays open.
            let ready = unsafe { libc::poll(&mut waiting, 1, 1000) };
            if ready > 0 || (ready < 0 && std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted) {
                break;
            }
        }
        // SAFETY: reads into the caller's buffer, no more than its length, from standard input, which stays open.
        let n = unsafe { libc::read(0, buf.as_mut_ptr().cast(), buf.len().min(1)) };
        usize::try_from(n).map_err(|_| std::io::Error::last_os_error())
    }
}

fn read_plain(from: &mut impl std::io::Read) -> Option<Secret> {
    use zeroize::Zeroize;
    let mut key = Zeroizing::new(Vec::with_capacity(crate::typed::MOST));
    let mut byte = [0u8; 1];
    loop {
        match from.read(&mut byte) {
            Ok(0) => break,
            Ok(_) if byte[0] == b'\n' => break,
            Ok(_) if key.len() < crate::typed::MOST => key.push(byte[0]),
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
    byte.zeroize();
    Some(key)
}

pub struct Tty {
    file: std::fs::File,
    was: libc::termios,
}

impl Tty {
    pub fn raw() -> Option<Tty> {
        let file = std::fs::OpenOptions::new().read(true).write(true).open("/dev/tty")
            .or_else(|_| std::fs::OpenOptions::new().read(true).write(true).open("/dev/console"))
            .ok()?;
        Tty::on(file)
    }

    #[cfg(test)]
    pub fn pair() -> (Tty, std::fs::File) {
        use std::os::unix::io::FromRawFd;
        let (mut near, mut far) = (0, 0);
        // SAFETY: openpty only fills in the two descriptors it opens; the rest may be null.
        let made = unsafe { libc::openpty(&mut near, &mut far, std::ptr::null_mut(), std::ptr::null(), std::ptr::null()) };
        assert_eq!(made, 0);
        // SAFETY: both descriptors were just opened here, and each is owned by one File from now on.
        let (near, far) = unsafe { (std::fs::File::from_raw_fd(near), std::fs::File::from_raw_fd(far)) };
        (Tty::on(far).expect("a terminal"), near)
    }

    fn on(file: std::fs::File) -> Option<Tty> {
        let fd = file.as_raw_fd();
        // SAFETY: `file` keeps the descriptor open; isatty reads nothing of ours.
        if unsafe { libc::isatty(fd) } != 1 {
            return None;
        }
        // SAFETY: termios is plain numbers, so all-zeroes is a valid starting value.
        let mut was: libc::termios = unsafe { std::mem::zeroed() };
        // SAFETY: the kernel fills in that local struct, through the same descriptor.
        if unsafe { libc::tcgetattr(fd, &mut was) } != 0 {
            return None;
        }
        let mut now = was;
        now.c_lflag &= !(libc::ICANON | libc::ECHO);
        now.c_cc[libc::VMIN] = 1;
        now.c_cc[libc::VTIME] = 0;
        // SAFETY: the settings just read back, with two flags cleared.
        if unsafe { libc::tcsetattr(fd, libc::TCSANOW, &now) } != 0 {
            return None;
        }
        // the picture at the top left.
        let _ = (&file).write_all(b"\x1b[?25l");
        Some(Tty { file, was })
    }

    pub fn fd(&self) -> std::os::unix::io::RawFd {
        self.file.as_raw_fd()
    }

    pub fn next(&mut self) -> Option<Key> {
        let mut bytes = Zeroizing::new(Vec::with_capacity(8));
        loop {
            let mut one = [0u8; 1];
            if self.file.read(&mut one).ok()? == 0 {
                return None;
            }
            match one[0] {
                b'\r' | b'\n' => return Some(Key::Enter),
                0x7f | 0x08 => return Some(Key::Backspace),
                0x15 => return Some(Key::Clear),
                b'\t' => return Some(Key::Show),
                0x1b => {
                    let mut rest = [0u8; 8];
                    let n = self.file.read(&mut rest).unwrap_or(0);
                    let seq = &rest[..n];
                    return Some(match seq {
                        b"OP" | b"[11~" | b"[[A" => Key::Restart,
                        b"OQ" | b"[12~" | b"[[B" => Key::Off,
                        _ => Key::Clear,
                    });
                }
                b => bytes.push(b),
            }
            if let Ok(text) = std::str::from_utf8(&bytes) {
                if let Some(c) = text.chars().next() {
                    return Some(Key::Char(c));
                }
            }
            if bytes.len() > 4 {
                bytes.clear();
            }
        }
    }
}

impl Drop for Tty {
    fn drop(&mut self) {
        // SAFETY: the settings saved when this Tty was made, put back through
        // the descriptor it still owns.
        unsafe { libc::tcsetattr(self.file.as_raw_fd(), libc::TCSANOW, &self.was) };
        let _ = self.file.write_all(b"\x1b[?25h");
    }
}

pub fn ask_plainly(prompt: &str, pipe: &mut Option<crate::fifo::PassFifo>, stopped: &std::sync::atomic::AtomicBool) -> Option<Secret> {
    let mut err = std::io::stderr();
    let _ = write!(err, "{prompt}: ");
    let _ = err.flush();
    let quiet = Tty::raw();
    let got = if quiet.is_some() {
        let mut typed = Typed::default();
        let mut tty = quiet?;
        loop {
            match wait(&tty, pipe, stopped) {
                Came::Typed => {}
                Came::Chip(key) => {
                    let _ = writeln!(err);
                    return Some(key);
                }
                Came::Stopped => return None,
            }
            match tty.next()? {
                Key::Enter => break,
                Key::Backspace => typed.pop(),
                Key::Clear => typed.zeroize(),
                Key::Show | Key::Restart | Key::Off => {}
                Key::Char(c) => {
                    typed.push(c);
                }
            }
        }
        into_key(typed)
    } else {
        read_plain(&mut Plain(stopped))?
    };
    let _ = writeln!(err);
    Some(got)
}

enum Came {
    Typed,
    Chip(Secret),
    Stopped,
}

fn wait(tty: &Tty, pipe: &mut Option<crate::fifo::PassFifo>, stopped: &std::sync::atomic::AtomicBool) -> Came {
    let mut waiting = [
        libc::pollfd { fd: tty.fd(), events: libc::POLLIN, revents: 0 },
        libc::pollfd { fd: pipe.as_ref().map_or(-1, crate::fifo::PassFifo::fd), events: libc::POLLIN, revents: 0 },
    ];
    loop {
        if stopped.load(std::sync::atomic::Ordering::SeqCst) {
            return Came::Stopped;
        }
        // SAFETY: two live pollfd; the descriptors are held open by `tty` and `pipe`, and one below zero is passed over.
        let ready = unsafe { libc::poll(waiting.as_mut_ptr(), 2, 1000) };
        if ready < 0 && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
            continue;
        }
        if ready < 0 || waiting[0].revents != 0 {
            return Came::Typed;
        }
        if waiting[1].revents != 0 {
            if let Some(key) = pipe.as_mut().and_then(crate::fifo::PassFifo::take) {
                return Came::Chip(key);
            }
            waiting[1].revents = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn letter(i: usize) -> u8 {
        b'!' + ((i * i * i * 7 + i * 101) % 997 % 90) as u8
    }

    const PAGE: u64 = 4096;

    fn copies_in_memory() -> usize {
        use std::io::{Seek, SeekFrom};
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
        let mut memory = std::fs::File::open("/proc/self/mem").unwrap();
        let mut part = vec![0u8; 64 << 10];
        let own = part.as_ptr_range();
        let own = own.start as u64..own.end as u64;
        let mut found = 0;
        for line in maps.lines().filter(|l| l.contains(" rw-p ")) {
            let (from, to) = line.split(' ').next().unwrap().split_once('-').unwrap();
            let (mut at, to) = (u64::from_str_radix(from, 16).unwrap(), u64::from_str_radix(to, 16).unwrap());
            while at < to {
                let most = part.len().min((to - at) as usize);
                let read = memory.seek(SeekFrom::Start(at)).and_then(|_| memory.read(&mut part[..most])).unwrap_or(0);
                if read < 16 {
                    at = (at / PAGE + 1) * PAGE;
                    continue;
                }
                found += part[..read].windows(16).enumerate().filter(|(n, w)| !own.contains(&(at + *n as u64)) && w.iter().enumerate().all(|(i, b)| *b == letter(16 + i))).count();
                part.fill(0);
                if at + read as u64 >= to {
                    break;
                }
                at += read as u64 - 15;
            }
        }
        found
    }

    #[test]
    fn a_typed_password_leaves_no_copy_in_memory() {
        let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        let mut typed = Typed::default();
        for i in 0..700 {
            typed.push(letter(i) as char);
        }
        assert_eq!(copies_in_memory(), 1, "the one being typed, and no shorter buffer left behind");
        typed.pop();
        let room = typed.as_ptr();
        let key = into_key(typed);
        assert_eq!(key.as_ptr(), room, "the typed room itself is handed on");
        assert_eq!(key.len(), crate::typed::MOST - 1, "kept to the longest a password may be");
        assert_eq!(copies_in_memory(), 1, "handed on, not copied");
        drop(key);
        assert_eq!(copies_in_memory(), 0);
        let mut again = Typed::default();
        (0..40).for_each(|i| {
            again.push(letter(i) as char);
        });
        again.zeroize();
        assert!(again.is_empty());
        drop(again);
        assert_eq!(copies_in_memory(), 0, "cleared, then let go");
    }

    #[test]
    fn the_plain_prompt_ends_on_a_signal() {
        use std::sync::atomic::AtomicBool;
        let (tty, mut typing) = Tty::pair();
        assert!(matches!(wait(&tty, &mut None, &AtomicBool::new(true)), Came::Stopped));
        typing.write_all(b"a").unwrap();
        assert!(matches!(wait(&tty, &mut None, &AtomicBool::new(false)), Came::Typed));
        assert!(std::io::Read::read(&mut Plain(&AtomicBool::new(true)), &mut [0u8; 1]).is_err());
    }

    #[test]
    fn a_password_read_plainly_takes_its_room_once() {
        let mut long = vec![b'a'; crate::typed::MOST + 100];
        long.extend_from_slice(b"\nnext");
        let key = read_plain(&mut &long[..]).unwrap();
        assert_eq!((key.len(), key.capacity()), (crate::typed::MOST, crate::typed::MOST), "it moved, or kept more than the most");
        assert_eq!(&**read_plain(&mut &b"pass\n"[..]).unwrap(), b"pass");
        assert_eq!(&**read_plain(&mut &b""[..]).unwrap(), b"");
    }
}
