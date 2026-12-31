//! Whether this login's screen is locked.

use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const NAME: &str = "trindle-locked";
pub const HELD: &str = "/run/trindle/screen-lock";
const EARLIER: &str = "/run/trindle/screen-locked";
const INSTALLED: &str = "/usr/lib/tmpfiles.d/trindle-locked.conf";

#[derive(Clone, Debug)]
pub struct Where {
    pub held: PathBuf,
    pub earlier: PathBuf,
    pub installed: bool,
    pub run_user: PathBuf,
}

impl Where {
    pub fn system() -> Where {
        Where { held: HELD.into(), earlier: EARLIER.into(), installed: Path::new(INSTALLED).exists(), run_user: "/run/user".into() }
    }
}

static HOLD: Mutex<Option<(File, u32)>> = Mutex::new(None);

pub fn path() -> PathBuf {
    crate::common::files::scratch().join(NAME)
}

pub fn mark(locked: bool) {
    let file = path();
    let done = if locked { std::fs::write(&file, b"") } else { std::fs::remove_file(&file) };
    if let Err(e) = done {
        if locked || e.kind() != std::io::ErrorKind::NotFound {
            eprintln!("trindle: {} not kept: {e}", file.display());
        }
    }
    if !cfg!(test) {
        hold(&Path::new(HELD).join(me().to_string()), Path::new(EARLIER), me(), locked);
    }
}

fn me() -> u32 {
    // SAFETY: asks the kernel for this process's own user id. It reads nothing and cannot fail.
    unsafe { libc::getuid() }
}

fn hold(at: &Path, earlier: &Path, uid: u32, locked: bool) {
    let mut held = HOLD.lock().unwrap_or_else(|e| e.into_inner());
    if !locked {
        if let Some((f, at)) = held.take() {
            if let Err(e) = byte(&f, at, libc::F_OFD_SETLK, libc::F_UNLCK as libc::c_short) {
                eprintln!("trindle: the screen lock was not let go: {e}");
            }
        }
        return;
    }
    if held.is_some() {
        return;
    }
    let taken = std::fs::OpenOptions::new().read(true).write(true).custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC).open(at)
        .and_then(|f| byte(&f, 0, libc::F_OFD_SETLK, libc::F_WRLCK as libc::c_short).map(|_| (f, 0)))
        .or_else(|e| match e.kind() {
            std::io::ErrorKind::NotFound => File::open(earlier).and_then(|f| byte(&f, uid, libc::F_OFD_SETLK, libc::F_RDLCK as libc::c_short).map(|_| (f, uid))),
            _ => Err(e),
        });
    match taken {
        Ok(f) => *held = Some(f),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => eprintln!("trindle: the screen lock is not held in {}: {e}", at.display()),
    }
}

fn byte(file: &File, at: u32, cmd: libc::c_int, kind: libc::c_short) -> std::io::Result<libc::flock> {
    // SAFETY: an all-zero flock is a valid one; l_pid must be 0 for open-file locks.
    let mut fl: libc::flock = unsafe { std::mem::zeroed() };
    fl.l_type = kind;
    fl.l_whence = libc::SEEK_SET as libc::c_short;
    fl.l_start = libc::off_t::from(at);
    fl.l_len = 1;
    // SAFETY: the file is open for as long as the call, and fl is a valid flock for it to read and fill in.
    if unsafe { libc::fcntl(file.as_raw_fd(), cmd, &mut fl) } == 0 { Ok(fl) } else { Err(std::io::Error::last_os_error()) }
}

fn taken(file: &File, at: u32) -> bool {
    byte(file, at, libc::F_OFD_GETLK, libc::F_WRLCK as libc::c_short).map_or(true, |fl| fl.l_type != libc::F_UNLCK as libc::c_short)
}

fn held(folder: &Path, uid: u32, root: u32) -> Option<bool> {
    let f = match std::fs::symlink_metadata(folder) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(_) => return Some(true),
    };
    if !f.is_dir() || f.uid() != root || f.mode() & 0o022 != 0 {
        return Some(true);
    }
    let file = match std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
        .open(folder.join(uid.to_string())) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(_) => return Some(true),
    };
    let trusted = file.metadata().is_ok_and(|m| m.is_file() && m.uid() == uid && m.mode() & 0o077 == 0);
    Some(!trusted || taken(&file, 0))
}

fn held_earlier(at: &Path, uid: u32, root: u32) -> bool {
    let Ok(file) = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC).open(at)
        else { return false };
    file.metadata().is_ok_and(|m| m.is_file() && m.uid() == root && m.mode() & 0o022 == 0) && taken(&file, uid)
}

pub fn of(at: &Where, uid: u32) -> bool {
    of_at(at, 0, uid, &at.run_user.join(uid.to_string()).join(NAME))
}

pub fn now() -> bool {
    of_at(&Where::system(), 0, me(), &path())
}

fn of_at(at: &Where, root: u32, uid: u32, sign: &Path) -> bool {
    match held(&at.held, uid, root) {
        Some(locked) => locked,
        None if at.installed => !at.earlier.exists() || held_earlier(&at.earlier, uid, root),
        None => sign.exists(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn fd() -> Option<i32> {
        HOLD.lock().unwrap().as_ref().map(|(f, _)| f.as_raw_fd())
    }

    #[test]
    fn a_locked_screen_stays_locked_whatever_happens_to_the_sign_in_the_persons_folder() {
        let dir = crate::common::files::private_temp("screen-locked").unwrap();
        let uid = me();
        let at = Where { held: dir.join("screen-lock"), earlier: dir.join("screen-locked"), installed: true, run_user: dir.join("run-user") };
        std::fs::create_dir_all(at.run_user.join(uid.to_string())).unwrap();
        let sign = at.run_user.join(uid.to_string()).join(NAME);
        let held_folder = at.held.to_string_lossy().into_owned();

        let tmpfiles = include_str!("../../system/tmpfiles/trindle-locked.conf");
        assert!(tmpfiles.lines().any(|l| l == format!("d {HELD} 0755 root root -")), "{tmpfiles}");
        assert!(!tmpfiles.contains(EARLIER), "the one shared file is made no more");
        std::fs::create_dir(&at.held).unwrap();
        std::fs::set_permissions(&at.held, std::fs::Permissions::from_mode(0o755)).unwrap();
        let unit = include_str!("../../system/systemd/user-runtime-dir-trindle-locked.conf");
        let made = unit.lines().find_map(|l| l.strip_prefix("ExecStartPost=")).expect("the file is made at login");
        let words: Vec<String> = made.split(' ').map(|w| w.replace(HELD, &held_folder).replace("%i", &uid.to_string())).collect();
        assert!(crate::common::test_script::program(&dir, &words[0]).args(&words[1..]).output().status.success(), "{made}");
        let file = at.held.join(uid.to_string());
        let m = std::fs::metadata(&file).unwrap();
        assert_eq!((m.mode() & 0o777, m.uid(), m.len()), (0o600, uid, 0), "the login's alone, so nobody else can open it");
        let gone = unit.lines().find_map(|l| l.strip_prefix("ExecStopPost=")).expect("the file goes at the last logout");
        assert_eq!(gone, format!("/usr/bin/rm -f {HELD}/%i"));

        assert!(!of_at(&at, uid, uid, &sign), "nothing holds it yet");
        hold(&file, &at.earlier, uid, true);
        let first = fd();
        assert!(first.is_some() && of_at(&at, uid, uid, &sign), "held, and no sign was ever made");
        hold(&file, &at.earlier, uid, true);
        assert_eq!(fd(), first, "a second lock keeps the hold it has, so there is no moment it reads open");
        assert!(of_at(&at, uid, uid.wrapping_add(1), &sign), "a login with no file of its own reads as locked");
        hold(&file, &at.earlier, uid, false);
        assert!(fd().is_none() && !of_at(&at, uid, uid, &sign), "let go at unlock");
        hold(&file, &at.earlier, uid, true);
        let mut pipe = [0; 2];
        // SAFETY: a pipe of two descriptors this test owns; the child only reads one and exits, both safe after a fork.
        let child = unsafe {
            assert_eq!(libc::pipe2(pipe.as_mut_ptr(), libc::O_CLOEXEC), 0);
            let child = libc::fork();
            if child == 0 {
                libc::close(pipe[1]);
                let mut b = 0u8;
                libc::read(pipe[0], std::ptr::addr_of_mut!(b).cast(), 1);
                libc::_exit(0);
            }
            libc::close(pipe[0]);
            child
        };
        assert!(child > 0);
        hold(&file, &at.earlier, uid, false);
        let open = !of_at(&at, uid, uid, &sign);
        // SAFETY: closing this test's own end lets the child finish; waiting reaps it.
        unsafe {
            libc::close(pipe[1]);
            libc::waitpid(child, std::ptr::null_mut(), 0);
        }
        assert!(open, "a child being started kept the screen reading locked after unlock");
        std::fs::write(&sign, b"").unwrap();
        assert!(!of_at(&at, uid, uid, &sign), "a sign made by a program is not a lock");

        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(of_at(&at, uid, uid, &sign), "a file others may open reads as locked");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
        std::fs::set_permissions(&at.held, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert!(of_at(&at, uid, uid, &sign), "a folder anyone may change reads as locked");
        assert!(of_at(&at, uid.wrapping_add(1), uid, &sign), "and so does one of anybody else's");
        std::fs::remove_dir_all(&at.held).unwrap();
        std::fs::remove_file(&sign).unwrap();

        assert!(of_at(&at, uid, uid, &sign), "installed, with neither file: nothing says open");
        std::fs::write(&at.earlier, b"").unwrap();
        std::fs::set_permissions(&at.earlier, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(!of_at(&at, uid, uid, &sign));
        hold(&at.held.join(uid.to_string()), &at.earlier, uid, true);
        assert!(of_at(&at, uid, uid, &sign), "the compositor of such a login holds its byte there");
        hold(&file, &at.earlier, uid, false);
        assert!(!of_at(&at, uid, uid, &sign), "the earlier file's byte is let go at unlock");

        let elsewhere = Where { installed: false, ..at };
        std::fs::write(&sign, b"").unwrap();
        assert!(of_at(&elsewhere, uid, uid, &sign), "where Trindle's system files are not installed the sign alone is read");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
