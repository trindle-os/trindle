//! One question of Trindle's about an app at a time on the whole desktop, whichever program asks it, and how a window that asks nothing hears of it and steps aside.

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const LOOK_AGAIN: Duration = Duration::from_millis(50);
pub const NOT_ANOTHERS: Duration = Duration::from_millis(500);

pub fn file() -> PathBuf {
    crate::store::pulse_guard::runtime_dir().join("trindle-app-asking")
}

pub fn open(at: &Path) -> std::io::Result<File> {
    std::fs::OpenOptions::new().create(true).truncate(false).write(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(at)
}

fn lock(file: &File, how: libc::c_int) -> std::io::Result<()> {
    // SAFETY: flock on a file this program holds open.
    if unsafe { libc::flock(file.as_raw_fd(), how) } == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
}

pub fn wait_for(file: &File, how: libc::c_int) -> bool {
    while let Err(e) = lock(file, how) {
        if e.kind() != std::io::ErrorKind::Interrupted {
            return false;
        }
    }
    true
}

pub fn take(at: &Path, wait: Duration) -> Option<File> {
    let mut file = open(at).ok()?;
    let until = Instant::now() + wait;
    while lock(&file, libc::LOCK_EX | libc::LOCK_NB).is_err() {
        if Instant::now() >= until {
            return None;
        }
        std::thread::sleep(LOOK_AGAIN);
    }
    if let Err(e) = file.write_all(b"1") {
        eprintln!("trindle-boxed: {}: that a question is out could not be told: {e}", at.display());
    }
    Some(file)
}

pub fn follow(at: &Path, tell: impl Fn(bool) -> bool + Send + 'static) -> bool {
    let followed = open(at).and_then(|file| Ok((file, writes(at)?)));
    match followed {
        Ok((file, writes)) => crate::common::places::started(move || {
            while gone(&file, &writes) && tell(false) && come(&writes) && tell(true) {}
        }),
        Err(e) => {
            eprintln!("trindle-boxed: {}: questions cannot be heard of: {e}", at.display());
            false
        }
    }
}

fn writes(at: &Path) -> std::io::Result<File> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(at.as_os_str().as_bytes())?;
    // SAFETY: inotify_init1 takes flags and gives a new descriptor or -1.
    let fd = unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: the descriptor is new and belongs to nothing else.
    let heard = unsafe { File::from_raw_fd(fd) };
    // SAFETY: the path is a nul-ended string that lives through the call.
    if unsafe { libc::inotify_add_watch(fd, path.as_ptr(), libc::IN_MODIFY | libc::IN_DONT_FOLLOW) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(heard)
}

fn gone(file: &File, mut writes: &File) -> bool {
    if !wait_for(file, libc::LOCK_SH) {
        return false;
    }
    let mut old = [0u8; 1024];
    while writes.read(&mut old).is_ok_and(|n| n > 0) {}
    lock(file, libc::LOCK_UN).is_ok()
}

fn come(writes: &File) -> bool {
    let mut on = libc::pollfd { fd: writes.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    loop {
        // SAFETY: poll reads and writes the one entry it is given.
        if unsafe { libc::poll(&mut on, 1, -1) } > 0 {
            return on.revents & libc::POLLIN != 0;
        }
        if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
            return false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_clock::{heard, let_pass, TURNS};

    #[test]
    fn a_question_is_heard_of_as_it_comes_and_goes() {
        let d = crate::common::files::private_temp("question-turn").unwrap();
        let at = d.join("turn");
        let first = take(&at, Duration::ZERO).unwrap();
        assert!(take(&at, Duration::ZERO).is_none(), "two at once");
        let (tell, told) = std::sync::mpsc::channel();
        assert!(follow(&at, move |out| tell.send(out).is_ok()));
        let_pass(50);
        assert!(told.try_recv().is_err(), "said to be none while one is out");
        drop(first);
        assert_eq!(heard(&told, TURNS), Ok(false));
        for _ in 0..20 {
            let next = take(&at, NOT_ANOTHERS).expect("the follower kept a question from being asked");
            assert_eq!(heard(&told, TURNS), Ok(true));
            drop(next);
            assert_eq!(heard(&told, TURNS), Ok(false));
        }
        let_pass(50);
        assert!(told.try_recv().is_err(), "told twice");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_question_whose_asker_dies_is_over() {
        const ASKS_AT: &str = "TRINDLE_TEST_ASKS_AT";
        if let Some(at) = std::env::var_os(ASKS_AT) {
            let _turn = take(Path::new(&at), NOT_ANOTHERS).unwrap();
            std::thread::park();
            return;
        }
        let d = crate::common::files::private_temp("question-turn-dies").unwrap();
        let at = d.join("turn");
        let (tell, told) = std::sync::mpsc::channel();
        assert!(follow(&at, move |out| tell.send(out).is_ok()));
        assert_eq!(heard(&told, TURNS), Ok(false));
        let name = concat!(module_path!(), "::a_question_whose_asker_dies_is_over").split_once("::").unwrap().1;
        let mut asks = std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", name]).env(ASKS_AT, &at)
            .stdout(std::process::Stdio::null()).spawn().unwrap();
        let came = heard(&told, TURNS);
        let taken = take(&at, Duration::ZERO).is_some();
        asks.kill().unwrap();
        asks.wait().unwrap();
        assert_eq!((came, taken), (Ok(true), false));
        assert_eq!(heard(&told, TURNS), Ok(false), "it waits for a question whose asker has died");
        assert!(take(&at, NOT_ANOTHERS).is_some(), "nobody else can ask");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_forged_word_of_a_question_is_over_at_once() {
        let d = crate::common::files::private_temp("question-turn-forged").unwrap();
        let at = d.join("turn");
        let (tell, told) = std::sync::mpsc::channel();
        assert!(follow(&at, move |out| tell.send(out).is_ok()));
        assert_eq!(heard(&told, TURNS), Ok(false));
        std::fs::write(&at, "anything at all").unwrap();
        assert_eq!((heard(&told, TURNS), heard(&told, TURNS)), (Ok(true), Ok(false)));
        assert!(take(&at, NOT_ANOTHERS).is_some());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn what_cannot_be_followed_says_so() {
        assert!(!follow(Path::new("/nowhere/at/all"), |_| true));
    }
}
