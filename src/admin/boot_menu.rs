//! The helper's step for the boot menu switch.

use std::fs::{File, OpenOptions};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::process::{Command, Stdio};

use super::install_gap::DPKG_LOCK;
use super::{and_undone, at, gone, kept, replace, Outcome};
use crate::common::boot_menu::{self, GRUB_DIR, HIDDEN, LOCK, SHOWN, UPDATE_GRUB};
use crate::toolkit::t;

const TRIES: u32 = 10;
const WAIT_MS: u64 = 50;
const SECONDS: &str = "300";
const REMAKE: [&str; 5] = ["timeout", "-k", "10", SECONDS, "update-grub"];

pub(super) fn switch(args: &[String]) -> Outcome {
    let word = match args {
        [w] if w == SHOWN || w == HIDDEN => w.as_str(),
        _ => return Err(format!("usage: trindle-admin boot-menu {SHOWN}|{HIDDEN}")),
    };
    if from_a_snapshot()? {
        return Err(t!("admin-boot-menu-snapshot").into());
    }
    if !at(GRUB_DIR).is_dir() || !at(UPDATE_GRUB).exists() {
        return Err(t!("admin-boot-menu-no-grub").into());
    }
    let _held = lock()?;
    let path = at(boot_menu::CHOICE);
    let before = if path.exists() { Some(kept(&path)?) } else { None };
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("/"))).map_err(|e| t!("admin-boot-menu-not-kept", why = e.to_string()))?;
    keep(&path, format!("{word}\n").as_bytes())?;
    remake().map_err(|why| and_undone(why, match &before {
        Some(old) => keep(&path, old.as_bytes()),
        None => gone(&path),
    }))
}

fn keep(path: &Path, bytes: &[u8]) -> Outcome {
    replace(path, bytes, 0o644).map_err(|why| t!("admin-boot-menu-not-kept", why = why))?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o644)).map_err(|e| t!("admin-boot-menu-not-kept", why = e.to_string()))
}

pub(super) fn from_a_snapshot() -> Result<bool, String> {
    let cmdline = kept(&at("/proc/cmdline"))?;
    Ok(cmdline.split_whitespace().any(|w| w == "trindle.snapshot" || w.starts_with("trindle.snapshot=")))
}

pub(super) struct Held {
    _dpkg: File,
    _menu: File,
}

pub(super) fn lock() -> Result<Held, String> {
    let dpkg = at(DPKG_LOCK);
    if let Some(folder) = dpkg.parent() {
        std::fs::create_dir_all(folder).map_err(|e| t!("admin-boot-menu-not-kept", why = e.to_string()))?;
    }
    let dpkg = taken(&dpkg, 0o640, package_run_or_menu, |fd| {
        // SAFETY: an all-zero flock is a valid one to fill in.
        let mut whole: libc::flock = unsafe { std::mem::zeroed() };
        whole.l_type = libc::F_WRLCK as _;
        whole.l_whence = libc::SEEK_SET as _;
        // SAFETY: the kind of lock apt and dpkg take, on a descriptor this function owns; it reads the local struct.
        unsafe { libc::fcntl(fd, libc::F_OFD_SETLK, &whole) }
    })?;
    // SAFETY: flock on a file descriptor this function owns; it reads and writes no memory.
    let menu = taken(&at(LOCK), 0o600, menu_busy, |fd| unsafe { libc::flock(fd, libc::LOCK_EX | libc::LOCK_NB) })?;
    Ok(Held { _dpkg: dpkg, _menu: menu })
}

fn menu_busy() -> String {
    t!("admin-boot-menu-busy").into()
}

fn package_run_or_menu() -> String {
    let menu_held = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW).open(at(LOCK)).is_ok_and(|menu| {
        // SAFETY: flock on a file descriptor this closure owns; it reads and writes no memory.
        unsafe { libc::flock(menu.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) != 0 }
    });
    if menu_held { menu_busy() } else { t!("admin-system-busy").into() }
}

fn taken(path: &Path, mode: u32, busy: fn() -> String, take: impl Fn(std::os::fd::RawFd) -> libc::c_int) -> Result<File, String> {
    let file = OpenOptions::new().write(true).create(true).truncate(false).mode(mode).custom_flags(libc::O_NOFOLLOW)
        .open(path).map_err(|e| t!("admin-boot-menu-not-kept", why = e.to_string()))?;
    for turn in 0..TRIES {
        if take(file.as_raw_fd()) == 0 {
            return Ok(file);
        }
        let e = std::io::Error::last_os_error();
        if !matches!(e.raw_os_error(), Some(libc::EWOULDBLOCK) | Some(libc::EACCES)) {
            return Err(t!("admin-boot-menu-not-kept", why = e.to_string()));
        }
        if turn + 1 < TRIES {
            std::thread::sleep(std::time::Duration::from_millis(WAIT_MS));
        }
    }
    Err(busy())
}

pub(super) fn remake() -> Outcome {
    chip_step(BEFORE_MENU);
    let made = remade();
    chip_step(AFTER_MENU);
    made
}

fn remade() -> Outcome {
    #[cfg(test)]
    if let Some(answer) = super::stand_in::run(&["update-grub"]) {
        return answer;
    }
    remake_with(&REMAKE)
}

const UNLOCK: &str = "/usr/lib/trindle/bin/trindle-unlock";
const BEFORE_MENU: &str = "--chip-before-menu";
const AFTER_MENU: &str = "--chip-after-menu";

fn chip_step(step: &str) {
    #[cfg(test)]
    if super::stand_in::run(&[UNLOCK, step]).is_some() {
        return;
    }
    // Only tidying: a step that failed leaves the record as it was, and the next change of the boot menu does it again.
    let _ = Command::new(UNLOCK).arg(step).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

fn named<'a>(argv: &[&'a str]) -> &'a str {
    match argv {
        ["timeout", _, _, _, tool, ..] => tool,
        _ => argv[0],
    }
}

pub(super) fn remake_with(argv: &[&str]) -> Outcome {
    let out = Command::new(argv[0]).args(&argv[1..]).env("LC_ALL", "C").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped())
        .output().map_err(|e| t!("admin-tool-error", tool = argv[0], why = e.to_string()))?;
    match out.status.code() {
        Some(0) => Ok(()),
        Some(124) | Some(137) => Err(t!("admin-boot-menu-slow").into()),
        _ => {
            let said = String::from_utf8_lossy(&out.stderr);
            let last = said.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or_default();
            Err(if last.is_empty() { t!("admin-tool-failed", tool = named(argv)) } else { t!("admin-boot-menu-failed", why = last) })
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::admin::stand_in::StandIn;
    use std::os::unix::fs::PermissionsExt;

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    fn computer(s: &StandIn) {
        s.write("/proc/cmdline", b"BOOT_IMAGE=/vmlinuz root=UUID=x ro quiet\n");
        s.write("/boot/grub/grub.cfg", b"");
        s.write("/usr/sbin/update-grub", b"");
        s.write("/run/kept", b"");
    }

    fn chosen(s: &StandIn) -> Option<String> {
        std::fs::read_to_string(s.path(super::boot_menu::CHOICE)).ok()
    }

    #[test]
    fn only_the_two_exact_words_are_taken_and_nothing_is_written_for_anything_else() {
        let s = StandIn::all_well("boot-args");
        computer(&s);
        for odd in [&[][..], &[""], &["Shown"], &["show"], &["shown ", "x"], &["shown", "hidden"], &["shown\n"], &["--help"], &["../shown"], &["on"], &["hidden;reboot"]] {
            assert!(super::switch(&args(odd)).unwrap_err().starts_with("usage:"), "{odd:?}");
        }
        assert!(chosen(&s).is_none() && s.ran().is_empty(), "{:?}", s.ran());
    }

    #[test]
    fn a_choice_is_one_exact_file_then_the_menu_is_made_again() {
        let s = StandIn::all_well("boot-ok");
        computer(&s);
        super::switch(&args(&["hidden"])).unwrap();
        assert_eq!(chosen(&s).as_deref(), Some("hidden\n"));
        let chip = |step: &str| format!("{} {step}", super::UNLOCK);
        assert_eq!(s.ran(), [chip("--chip-before-menu"), "update-grub".into(), chip("--chip-after-menu")], "the chip's record is kept round the new menu");
        super::switch(&args(&["shown"])).unwrap();
        assert_eq!(chosen(&s).as_deref(), Some("shown\n"));
        let meta = std::fs::metadata(s.path(super::boot_menu::CHOICE)).unwrap();
        assert_eq!(meta.permissions().mode() & 0o7777, 0o644);
        // SAFETY: asks the kernel for this process's own user id; it reads nothing and cannot fail.
        assert_eq!(std::os::unix::fs::MetadataExt::uid(&meta), unsafe { libc::geteuid() }, "owned by whoever runs the helper, which is root");
        assert!(!s.path("/etc/trindle/boot-menu.trindle-new").exists(), "no temporary file is left");
    }

    #[test]
    fn a_menu_that_could_not_be_made_leaves_the_old_choice_in_place_and_says_why() {
        let s = StandIn::failing("boot-fail", "update-grub", "grub-mkconfig: No space left on device");
        computer(&s);
        assert_eq!(super::switch(&args(&["shown"])).unwrap_err(), "grub-mkconfig: No space left on device");
        assert!(chosen(&s).is_none(), "no file before, so none after");
        drop(s);
        let s = StandIn::failing("boot-fail-had", "update-grub", "no room");
        computer(&s);
        s.write(super::boot_menu::CHOICE, b"hidden\n");
        assert!(super::switch(&args(&["shown"])).is_err());
        assert_eq!(chosen(&s).as_deref(), Some("hidden\n"), "the old choice is back, byte for byte");
        s.write(super::boot_menu::CHOICE, b"odd content");
        assert!(super::switch(&args(&["hidden"])).is_err());
        assert_eq!(chosen(&s).as_deref(), Some("odd content"));
    }

    #[test]
    fn a_choice_that_cannot_be_kept_runs_nothing_and_says_so() {
        let s = StandIn::all_well("boot-stuck");
        computer(&s);
        s.stuck(super::boot_menu::CHOICE);
        assert!(super::switch(&args(&["shown"])).is_err());
        assert!(s.ran().is_empty(), "{:?}", s.ran());
    }

    #[test]
    fn nothing_is_done_from_a_snapshot_or_without_grub() {
        let s = StandIn::all_well("boot-snapshot");
        computer(&s);
        s.write("/proc/cmdline", b"root=UUID=x ro trindle.snapshot=12 quiet\n");
        assert_eq!(super::switch(&args(&["shown"])).unwrap_err(), crate::toolkit::t!("admin-boot-menu-snapshot"));
        s.write("/proc/cmdline", b"ro trindle.snapshot\n");
        assert!(super::switch(&args(&["shown"])).is_err());
        s.write("/proc/cmdline", b"ro not.trindle.snapshot=1 xtrindle.snapshot\n");
        super::switch(&args(&["shown"])).unwrap();
        drop(s);
        let s = StandIn::all_well("boot-no-grub");
        s.write("/proc/cmdline", b"ro quiet\n");
        assert_eq!(super::switch(&args(&["shown"])).unwrap_err(), crate::toolkit::t!("admin-boot-menu-no-grub"));
        s.write("/boot/grub/grub.cfg", b"");
        assert!(super::switch(&args(&["shown"])).is_err(), "the folder alone is not enough");
        assert!(chosen(&s).is_none() && s.ran().is_empty());
    }

    fn dpkg_s(file: &std::fs::File, kind: libc::c_int) -> bool {
        // SAFETY: an all-zero flock is a valid one to fill in.
        let mut whole: libc::flock = unsafe { std::mem::zeroed() };
        whole.l_type = kind as _;
        whole.l_whence = libc::SEEK_SET as _;
        // SAFETY: a lock on a descriptor the caller owns; it reads the local struct.
        unsafe { libc::fcntl(std::os::fd::AsRawFd::as_raw_fd(file), libc::F_OFD_SETLK, &whole) == 0 }
    }

    fn opened(s: &StandIn, path: &str) -> std::fs::File {
        std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(s.path(path)).unwrap()
    }

    fn soon(free: impl FnMut() -> bool) -> bool {
        crate::common::test_clock::until(super::TRIES * super::WAIT_MS as u32, free)
    }

    #[test]
    fn the_menu_is_not_made_while_a_package_run_is_at_work() {
        let s = StandIn::all_well("boot-dpkg");
        computer(&s);
        s.write(super::DPKG_LOCK, b"");
        let apt = opened(&s, super::DPKG_LOCK);
        assert!(dpkg_s(&apt, libc::F_WRLCK));
        assert_eq!(super::switch(&args(&["shown"])).unwrap_err(), crate::toolkit::t!("admin-system-busy"), "said as the package run it is");
        assert!(chosen(&s).is_none() && s.ran().is_empty());
        let menu = opened(&s, super::LOCK);
        // SAFETY: flock on a descriptor this test owns.
        assert_eq!(unsafe { libc::flock(std::os::fd::AsRawFd::as_raw_fd(&menu), libc::LOCK_EX | libc::LOCK_NB) }, 0, "the boot menu's lock was let go");
        drop((apt, menu));
        super::switch(&args(&["shown"])).unwrap();
    }

    #[test]
    fn dpkg_s_lock_and_the_boot_menu_s_are_held_together_and_let_go_together() {
        let s = StandIn::all_well("boot-both");
        computer(&s);
        let held = super::lock().unwrap();
        let (apt, menu) = (opened(&s, super::DPKG_LOCK), opened(&s, super::LOCK));
        // SAFETY: flock on a descriptor this test owns.
        let menu_s = |kind| unsafe { libc::flock(std::os::fd::AsRawFd::as_raw_fd(&menu), kind | libc::LOCK_NB) } == 0;
        assert!(!dpkg_s(&apt, libc::F_WRLCK) && !menu_s(libc::LOCK_EX), "a package run and another menu both wait");
        drop(held);
        assert!(soon(|| menu_s(libc::LOCK_EX)), "the boot menu's lock is free again");
        assert_eq!(super::lock().err(), Some(crate::toolkit::t!("admin-boot-menu-busy").to_string()), "another is making the menu");
        assert!(soon(|| dpkg_s(&apt, libc::F_WRLCK)), "dpkg's lock was let go when the boot menu's was busy");
        assert!(dpkg_s(&apt, libc::F_UNLCK) && menu_s(libc::LOCK_UN));
        drop(super::lock().unwrap());
    }

    #[test]
    fn a_second_copy_running_is_refused_and_says_so() {
        let s = StandIn::all_well("boot-busy");
        computer(&s);
        let held = super::lock().unwrap();
        assert_eq!(super::switch(&args(&["shown"])).unwrap_err(), crate::toolkit::t!("admin-boot-menu-busy"));
        assert!(chosen(&s).is_none() && s.ran().is_empty());
        drop(held);
        super::switch(&args(&["shown"])).unwrap();
    }

    #[test]
    fn update_grub_is_run_in_the_c_locale_with_a_time_limit_and_says_why_it_failed() {
        assert!(super::remake_with(&["sh", "-c", "test \"$LC_ALL\" = C"]).is_ok(), "run in the C locale");
        assert_eq!(super::remake_with(&["sh", "-c", "echo 'Generating grub configuration file ...' >&2; echo 'grub-probe: error: no such device.' >&2; exit 1"]).unwrap_err(),
                   crate::toolkit::t!("admin-boot-menu-failed", why = "grub-probe: error: no such device."));
        assert_eq!(super::remake_with(&["sh", "-c", "exit 1"]).unwrap_err(), crate::toolkit::t!("admin-tool-failed", tool = "sh"));
        assert_eq!(super::remake_with(&["timeout", "-k", "1", "5", "false"]).unwrap_err(), crate::toolkit::t!("admin-tool-failed", tool = "false"), "the tool named, not the time limit");
        assert_eq!(super::remake_with(&["timeout", "-k", "1", "1", "sh", "-c", "sleep 30"]).unwrap_err(), crate::toolkit::t!("admin-boot-menu-slow"));
        assert!(super::remake_with(&["/nonexistent/update-grub"]).is_err(), "a program that is missing is said");
        assert_eq!(super::REMAKE, ["timeout", "-k", "10", "300", "update-grub"]);
    }
}
