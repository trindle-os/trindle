//! Whether updates that went in since the computer started need a restart, and whether it is critical, for the ring's box (ring/restart_box.rs).

use std::fs::File;
use std::io::{BufRead, BufReader, Read, Take};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use super::files::{set_setting, setting};
use super::remind::{self, Reminder, LONGEST_ID};

pub const KEY: &str = "restart_box";

pub const REBOOT_REQUIRED: &str = "/run/reboot-required";

pub const NEEDS_RESTART: &[&str] = &["linux-image", "linux-firmware", "systemd", "libc6", "dbus", "firmware-"];

const DPKG_INFO: &str = "/var/lib/dpkg/info";
const DPKG_STATUS: &str = "/var/lib/dpkg/status";
const APT_LISTS: &str = "/var/lib/apt/lists";
const STAT: &str = "/proc/stat";
const SECURITY_HOSTS: [&str; 2] = ["security.debian.org_", "deb.debian.org_debian-security_"];

const MOST_BYTES: u64 = 32 << 20;
const MOST_ENTRIES: usize = 50_000;
const MOST_LISTS: usize = 64;
const MOST_NAME: usize = 200;

pub const AGAIN_HOURS: u64 = 24;
pub const AGAIN_CRITICAL_HOURS: u64 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Need {
    pub at: u64,
    pub critical: bool,
}

pub fn core(name: &str) -> bool {
    name.starts_with("linux-image-") || matches!(name, "libc6" | "systemd" | "libssl3" | "libssl3t64" | "openssl")
}

fn at(root: &Path, file: &str) -> PathBuf {
    root.join(file.trim_start_matches('/'))
}

fn open(path: &Path) -> Option<Take<File>> {
    let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC).open(path).ok()?;
    let meta = file.metadata().ok()?;
    (meta.is_file() && meta.len() <= MOST_BYTES).then(|| file.take(MOST_BYTES))
}

fn written(path: &Path) -> Option<u64> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    meta.is_file().then(|| u64::try_from(meta.mtime()).ok()).flatten()
}

fn started(root: &Path) -> Option<u64> {
    let mut text = String::new();
    open(&at(root, STAT))?.read_to_string(&mut text).ok()?;
    text.lines().find_map(|l| l.strip_prefix("btime ")).and_then(|n| n.trim().parse().ok())
}

fn plain_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= MOST_NAME && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"+.-".contains(&b))
}

fn went_in_since(root: &Path, since: u64) -> Vec<(String, u64)> {
    let Ok(dir) = std::fs::read_dir(at(root, DPKG_INFO)) else { return Vec::new() };
    dir.take(MOST_ENTRIES).flatten().filter_map(|entry| {
        let file = entry.file_name().into_string().ok()?;
        let name = file.strip_suffix(".list")?.split(':').next()?.to_string();
        if !plain_name(&name) || !(NEEDS_RESTART.iter().any(|n| name.starts_with(n)) || core(&name)) {
            return None;
        }
        written(&entry.path()).filter(|&w| w > since).map(|w| (name, w))
    }).collect()
}

fn stanzas(path: &Path, mut found: impl FnMut(&str, &str, &str) -> bool) -> bool {
    let Some(file) = open(path) else { return false };
    let mut reader = BufReader::new(file);
    let (mut line, mut stanza) = (Vec::new(), [String::new(), String::new(), String::new()]);
    loop {
        line.clear();
        let end = reader.read_until(b'\n', &mut line).map_or(true, |n| n == 0);
        let text = String::from_utf8_lossy(&line);
        let text = text.trim_end();
        if end || text.is_empty() {
            if !stanza[0].is_empty() && found(&stanza[0], &stanza[1], &stanza[2]) {
                return true;
            }
            if end {
                return false;
            }
            stanza = Default::default();
        }
        for (field, slot) in ["Package: ", "Version: ", "Status: "].iter().zip(stanza.iter_mut()) {
            if let Some(v) = text.strip_prefix(field) {
                *slot = v.to_string();
            }
        }
    }
}

fn critical(root: &Path, names: &[String]) -> bool {
    if names.is_empty() {
        return false;
    }
    let mut installed = Vec::new();
    stanzas(&at(root, DPKG_STATUS), |p, v, s| {
        if s.ends_with(" installed") && names.iter().any(|n| n == p) {
            installed.push((p.to_string(), v.to_string()));
        }
        false
    });
    let Ok(dir) = std::fs::read_dir(at(root, APT_LISTS)) else { return false };
    let mut lists = dir.take(MOST_ENTRIES).flatten().filter(|e| e.file_name().to_str().is_some_and(security_list)).take(MOST_LISTS);
    !installed.is_empty() && lists.any(|e| stanzas(&e.path(), |p, v, _| installed.iter().any(|(n, iv)| n == p && iv == v)))
}

fn security_list(name: &str) -> bool {
    SECURITY_HOSTS.iter().any(|h| name.starts_with(h)) && name.contains("-security_") && name.ends_with("_Packages")
}

pub fn look(root: &Path, known: Option<Need>) -> Option<Need> {
    let since = started(root).unwrap_or(u64::MAX);
    let went = went_in_since(root, since);
    let restarts = went.iter().filter(|(n, _)| NEEDS_RESTART.iter().any(|r| n.starts_with(r))).map(|&(_, w)| w);
    let newest = written(&at(root, REBOOT_REQUIRED)).into_iter().chain(restarts).max()?;
    if let Some(known) = known.filter(|k| k.at == newest) {
        return Some(known);
    }
    let core: Vec<String> = went.into_iter().map(|(n, _)| n).filter(|n| core(n)).collect();
    Some(Need { at: newest, critical: critical(root, &core) })
}

pub fn answer(now: u64, boot: &str, update: u64) -> String {
    format!("{now}:{boot}:{update}")
}

fn answered(saved: &str, now: u64, boot: &str) -> Option<(u64, u64)> {
    let mut parts = saved.trim().splitn(3, ':');
    let (when, id, update) = (parts.next()?.parse::<u64>().ok()?, parts.next()?, parts.next()?.parse::<u64>().ok()?);
    (!id.is_empty() && id.len() <= LONGEST_ID && id == boot && when <= now).then_some((when, update))
}

pub fn shows(need: Option<Need>, by_itself: bool, saved: &str, reminder: &str, now: u64, boot: &str) -> bool {
    let Some(need) = need.filter(|_| by_itself) else { return false };
    if remind::reminder(reminder, now, boot) == Reminder::Waiting {
        return false;
    }
    let Some((when, update)) = answered(saved, now, boot) else { return true };
    let again = if need.critical { AGAIN_CRITICAL_HOURS } else { AGAIN_HOURS };
    update != need.at || remind::due_at(reminder, now, boot).is_some_and(|due| when < due) || now >= when.saturating_add(again * 3600)
}

fn by_itself() -> bool {
    super::auto_update::on() || super::security_updates::on()
}

pub fn current(known: Option<Need>) -> (Option<Need>, bool) {
    let need = look(Path::new("/"), known);
    (need, shows(need, by_itself(), &setting(KEY), &setting(remind::KEY), remind::now(), remind::boot()))
}

pub fn save(update: u64) -> std::io::Result<()> {
    set_setting(KEY, &answer(remind::now(), remind::boot(), update))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOOT: &str = "3f2a1c9e-0b7d-4d51-9c1e-5a6b7c8d9e0f";
    const NOW: u64 = 2_000_000_000;
    const PLAIN: Need = Need { at: 1_999_990_000, critical: false };
    const CRITICAL: Need = Need { at: 1_999_990_000, critical: true };
    const SECURITY: &str = "var/lib/apt/lists/security.debian.org_dists_trixie-security_main_binary-amd64_Packages";

    fn root(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("restart-box-{tag}"));
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["proc", "run", "var/lib/dpkg/info", "var/lib/apt/lists"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        std::fs::write(dir.join("proc/stat"), "cpu 1 2 3\nbtime 1000\nprocesses 5\n").unwrap();
        dir
    }

    fn put(dir: &Path, file: &str, text: &str, when: i64) {
        let path = dir.join(file);
        std::fs::write(&path, text).unwrap();
        let t = libc::timespec { tv_sec: when, tv_nsec: 0 };
        let c = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
        // SAFETY: a path made above and two plain times.
        assert_eq!(unsafe { libc::utimensat(libc::AT_FDCWD, c.as_ptr(), [t, t].as_ptr(), 0) }, 0);
    }

    #[test]
    fn nothing_that_needs_a_restart_shows_no_box() {
        let dir = root("none");
        put(&dir, "var/lib/dpkg/info/firefox-esr.list", "", 5000);
        put(&dir, "var/lib/dpkg/info/systemd.list", "", 500);
        assert_eq!(look(&dir, None), None, "an older systemd and a program that needs no restart");
        assert!(!shows(None, true, "", "", NOW, BOOT));
    }

    #[test]
    fn debians_flag_or_a_package_that_needs_one_brings_the_box() {
        let dir = root("needs");
        put(&dir, "run/reboot-required", "", 4000);
        assert_eq!(look(&dir, None), Some(Need { at: 4000, critical: false }));
        put(&dir, "var/lib/dpkg/info/libc6:amd64.list", "", 6000);
        assert_eq!(look(&dir, None), Some(Need { at: 6000, critical: false }), "the newest update is the one answered");
        assert!(shows(Some(PLAIN), true, "", "", NOW, BOOT));
        assert!(!shows(Some(PLAIN), false, "", "", NOW, BOOT), "nothing goes in by itself: Apps offers the restart");
    }

    #[test]
    fn a_security_fix_to_the_kernel_libc_systemd_or_openssl_is_critical() {
        let dir = root("critical");
        put(&dir, "var/lib/dpkg/info/linux-image-6.12.57+deb13-amd64.list", "", 5000);
        let status = "Package: linux-image-6.12.57+deb13-amd64\nStatus: install ok installed\nVersion: 6.12.57-1\n\nPackage: zsh\nStatus: install ok installed\nVersion: 5.9-8\n";
        put(&dir, "var/lib/dpkg/status", status, 5000);
        put(&dir, SECURITY, "Package: zsh\nVersion: 5.9-8\n\nPackage: linux-image-6.12.57+deb13-amd64\nVersion: 6.12.57-1\n", 5000);
        assert_eq!(look(&dir, None), Some(Need { at: 5000, critical: true }));
        put(&dir, SECURITY, "Package: linux-image-6.12.57+deb13-amd64\nVersion: 6.12.56-1\n", 5000);
        assert_eq!(look(&dir, None), Some(Need { at: 5000, critical: false }), "another version is not the fix");
        put(&dir, SECURITY, "Package: linux-image-6.12.57+deb13-amd64\nVersion: 6.12.57-1\n", 5000);
        std::fs::rename(dir.join(SECURITY), dir.join("var/lib/apt/lists/evil.example_dists_trixie-security_main_binary-amd64_Packages")).unwrap();
        assert_eq!(look(&dir, None), Some(Need { at: 5000, critical: false }), "only Debian's security hosts count");
        assert!(core("libc6") && core("systemd") && core("libssl3t64") && core("openssl") && core("linux-image-amd64"));
        assert!(!core("firefox-esr") && !core("dbus") && !core("linux-headers-amd64"));
    }

    #[test]
    fn links_and_huge_files_are_not_read() {
        let dir = root("hostile");
        std::os::unix::fs::symlink("/etc/hostname", dir.join("run/reboot-required")).unwrap();
        std::os::unix::fs::symlink("/etc/hostname", dir.join("var/lib/dpkg/info/systemd.list")).unwrap();
        assert_eq!(look(&dir, None), None, "a link is never followed");
        let big = File::create(dir.join("var/lib/dpkg/status")).unwrap();
        big.set_len(MOST_BYTES + 1).unwrap();
        assert!(open(&dir.join("var/lib/dpkg/status")).is_none());
        assert!(!plain_name("../x") && !plain_name("") && !plain_name(&"a".repeat(MOST_NAME + 1)) && plain_name("libc6"));
        assert!(security_list("deb.debian.org_debian-security_dists_trixie-security_main_binary-amd64_Packages"));
        assert!(!security_list("deb.debian.org_debian_dists_trixie_main_binary-amd64_Packages"));
    }

    #[test]
    fn ok_closes_it_and_it_does_not_come_back_in_the_same_start() {
        let saved = answer(NOW, BOOT, PLAIN.at);
        assert!(!shows(Some(PLAIN), true, &saved, "", NOW, BOOT));
        assert!(!shows(Some(PLAIN), true, &saved, "", NOW + AGAIN_HOURS * 3600 - 1, BOOT), "not more than once a day");
        assert!(shows(Some(PLAIN), true, &saved, "", NOW + AGAIN_HOURS * 3600, BOOT));
        assert!(shows(Some(CRITICAL), true, &saved, "", NOW + AGAIN_CRITICAL_HOURS * 3600, BOOT), "critical comes back sooner");
        assert!(shows(Some(Need { at: PLAIN.at + 1, ..PLAIN }), true, &saved, "", NOW + 1, BOOT), "a newer update brings it back");
        let other = "00000000-0000-0000-0000-000000000000";
        assert!(shows(Some(PLAIN), true, &answer(NOW, other, PLAIN.at), "", NOW, BOOT), "an answer from another start");
        for damaged in ["x", "::", &format!("{}:{BOOT}:{}", NOW + 10, PLAIN.at), &format!("{NOW}:{BOOT}:x")] {
            assert!(shows(Some(PLAIN), true, damaged, "", NOW, BOOT), "{damaged}");
        }
    }

    #[test]
    fn remind_me_later_keeps_the_shared_reminder_and_brings_the_box_back_at_its_time() {
        let at = 2;
        let reminder = remind::value(remind::HOURS[at], NOW, BOOT).expect("offered");
        let saved = answer(NOW, BOOT, CRITICAL.at);
        let due = NOW + remind::HOURS[at] * 3600;
        assert!(!shows(Some(CRITICAL), true, &saved, &reminder, NOW, BOOT));
        assert!(!shows(Some(CRITICAL), true, &saved, &reminder, due - 1, BOOT), "a waiting reminder keeps it away");
        assert!(!shows(Some(CRITICAL), true, "", &reminder, due - 1, BOOT), "a reminder set in Apps does too");
        assert!(shows(Some(CRITICAL), true, &saved, &reminder, due, BOOT), "back at the time chosen");
        assert!(!shows(Some(CRITICAL), true, &answer(due, BOOT, CRITICAL.at), &reminder, due + 60, BOOT), "OK after the reminder ends it");
        let dir = std::env::temp_dir().join("restart-box-conf");
        std::fs::create_dir_all(&dir).unwrap();
        let conf = dir.join("trindle.conf");
        super::super::files::update_env(&conf, &[(remind::KEY, Some(&reminder)), (KEY, Some(&saved))]).unwrap();
        let read = super::super::files::read_env(&conf);
        assert_eq!((read.get(remind::KEY), read.get(KEY)), (Some(&reminder), Some(&saved)), "one saved reminder, shared with Apps");
    }

    #[test]
    fn a_marker_after_a_kernel_update_ends_in_the_box_shown_unless_locked_answered_or_reminded() {
        use crate::ring::restart_box::wanted;
        let dir = root("chain");
        put(&dir, "var/lib/dpkg/info/linux-image-6.12.121+deb13-amd64.list", "", 5000);
        put(&dir, "run/reboot-required", "", 5001);
        let need = look(&dir, None);
        assert_eq!(need, Some(Need { at: 5001, critical: false }));
        let reminder = remind::value(remind::HOURS[1], NOW, BOOT).expect("offered");
        let shown = |saved: &str, reminder: &str, by_itself: bool, locked: bool| {
            wanted(need, shows(need, by_itself, saved, reminder, NOW, BOOT), false, locked)
        };
        assert_eq!(shown("", "", true, false), Some(false), "marker to box");
        assert_eq!(shown("", "", true, true), None, "never over the lock screen");
        assert_eq!(shown(&answer(NOW, BOOT, 5001), "", true, false), None, "answered");
        assert_eq!(shown("", &reminder, true, false), None, "a reminder waits");
        assert_eq!(shown("", "", false, false), None, "nothing goes in by itself");
        assert_eq!(shown(&answer(NOW, "other-start", 5001), "", true, false), Some(false), "answered in another start");
    }
}
