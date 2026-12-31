//! Run as the computer shuts down or restarts.

use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::{Duration, Instant};

use super::Outcome;
use crate::toolkit::t;

const UPDATER: &str = "/usr/bin/unattended-upgrade";
pub const WAIT: Duration = Duration::from_secs(840);

pub fn updaters(proc: &Path) -> Vec<i32> {
    updaters_of(proc, 0)
}

fn updaters_of(proc: &Path, owner: u32) -> Vec<i32> {
    let Ok(all) = std::fs::read_dir(proc) else { return Vec::new() };
    let mut found: Vec<i32> = all.flatten().filter_map(|e| {
        let pid: i32 = e.file_name().to_str()?.parse().ok()?;
        let root = e.metadata().ok()?.uid() == owner;
        let line = std::fs::read(e.path().join("cmdline")).ok()?;
        let named = line.split(|b| *b == 0).take(3).any(|arg| arg == UPDATER.as_bytes());
        (root && named && pid > 1).then_some(pid)
    }).collect();
    found.sort_unstable();
    found
}

fn held(pid: i32) -> Option<OwnedFd> {
    // SAFETY: pidfd_open takes a process number and flags and returns a new descriptor or -1; nothing is borrowed.
    let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
    // SAFETY: a descriptor the kernel just gave to this process, owned by nothing else.
    (fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(fd as i32) })
}

pub fn ask_and_wait(pid: i32, limit: Duration) -> bool {
    let Some(hold) = held(pid) else { return true };
    // SAFETY: the descriptor is this function's own and open; a null info and no flags are what the call takes.
    unsafe { libc::syscall(libc::SYS_pidfd_send_signal, hold.as_raw_fd(), libc::SIGTERM, std::ptr::null::<libc::siginfo_t>(), 0) };
    let until = Instant::now() + limit;
    loop {
        let left = until.saturating_duration_since(Instant::now());
        let mut ask = libc::pollfd { fd: hold.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: one pollfd that lives through the call, and a wait bounded by what is left.
        let got = unsafe { libc::poll(&mut ask, 1, left.as_millis().min(i32::MAX as u128) as i32) };
        if got > 0 {
            return true;
        }
        if got == 0 || std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
            return false;
        }
    }
}

pub fn end() -> Outcome {
    let until = Instant::now() + WAIT;
    for pid in updaters(Path::new("/proc")) {
        if !ask_and_wait(pid, until.saturating_duration_since(Instant::now())) {
            return Err(t!("admin-security-update-still", seconds = WAIT.as_secs()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process(proc: &Path, pid: &str, args: &[&str]) {
        let dir = proc.join(pid);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("cmdline"), args.join("\0") + "\0").unwrap();
    }

    #[test]
    fn only_the_updater_itself_is_found() {
        let proc = crate::common::files::private_temp("update-end").unwrap();
        process(&proc, "310", &["/usr/bin/python3", UPDATER]);
        process(&proc, "311", &["/usr/bin/python3", "/usr/share/unattended-upgrades/unattended-upgrade-shutdown", "--wait-for-signal"]);
        process(&proc, "312", &["grep", "-r", "see /usr/bin/unattended-upgrade for more"]);
        process(&proc, "313", &["/bin/sh", "-c", UPDATER, "x"]);
        process(&proc, "1", &["/usr/bin/python3", UPDATER]);
        process(&proc, "self", &[UPDATER]);
        let me = std::fs::metadata(&proc).unwrap().uid();
        assert_eq!(updaters_of(&proc, me), [310, 313]);
        assert!(updaters_of(&proc, me + 1).is_empty(), "another account's process is not root's updater");
        assert!(updaters(&proc.join("missing")).is_empty());
        let _ = std::fs::remove_dir_all(&proc);
    }

    #[test]
    fn a_process_asked_to_stop_is_waited_for() {
        let mut child = std::process::Command::new("cat").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).spawn().unwrap();
        let pid = child.id() as i32;
        assert!(ask_and_wait(pid, Duration::from_secs(30)), "it stops when asked");
        assert!(child.wait().is_ok());
        assert!(ask_and_wait(pid, Duration::ZERO), "nothing there to wait for");
    }

    #[test]
    fn one_that_will_not_stop_is_given_up_on() {
        use std::os::unix::process::CommandExt;
        let mut cat = std::process::Command::new("cat");
        cat.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null());
        // SAFETY: only async-signal-safe work between fork and exec; a signal set to be ignored stays so in the new program.
        unsafe { cat.pre_exec(|| { libc::signal(libc::SIGTERM, libc::SIG_IGN); Ok(()) }) };
        let mut child = cat.spawn().unwrap();
        let pid = child.id() as i32;
        assert!(!ask_and_wait(pid, Duration::ZERO));
        drop(child.stdin.take());
        assert!(child.wait().is_ok());
    }

    #[test]
    fn the_unit_waits_at_shutdown_and_keeps_nothing_running() {
        let unit = include_str!("../../system/systemd/trindle-security-update-end.service");
        let line = |key: &str| unit.lines().find_map(|l| l.strip_prefix(key)).unwrap_or_default().trim().to_string();
        assert_eq!(line("After="), "apt-daily-upgrade.service", "stopped before the update's own unit is, so the update is asked first");
        assert_eq!((line("Type="), line("RemainAfterExit=")), ("oneshot".into(), "yes".into()));
        assert!(!unit.contains("\nExecStart="), "nothing runs until the computer goes off");
        assert_eq!(line("ExecStop="), "/usr/lib/trindle/libexec/trindle-admin security-update-end");
        assert!(line("TimeoutStopSec=").parse::<u64>().unwrap() > WAIT.as_secs());
        let install = include_str!("../../tools/system-files.sh");
        assert!(install.contains("multi-user.target.wants/trindle-security-update-end.service"));
        let postinst = include_str!("../../tools/deb/postinst");
        assert!(postinst.contains("systemctl mask unattended-upgrades.service"), "Debian's all-day watcher is not kept");
    }
}
