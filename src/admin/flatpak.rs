//! Flatpak put on the whole computer, and taken off completely.

use std::collections::BTreeSet;
use std::fs::{File, Metadata};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use super::packages::{install_taking_nothing_away, installed_version, simulated, taken_away, tidy};
use super::updates::no_questions;
use super::{apt_run, at, gone, kept, reading, Outcome};
use crate::toolkit::t;

pub const PACKAGES: &[&str] = &["flatpak", "p11-kit"];
pub const CARRIED: &str = "/opt/trindle/optional/flatpak";
pub const CARRIED_LIST: &str = "files.txt";
pub const RECORD: &str = "/var/lib/trindle/flatpak-before";
const MOST_NAMES: usize = 50_000;
pub const LISTING: [&str; 3] = ["dpkg-query", "-W", "-f=${Package}\t${db:Status-Abbrev}\n"];
const SYSTEM_PLACES: [&str; 3] = ["/var/lib/flatpak", "/var/cache/flatpak", "/etc/flatpak"];
const HOME_PLACES: [&str; 3] = [".local/share/flatpak", ".var/app", ".cache/flatpak"];
const HOMES: &str = "/home/";
const NOBODY: u32 = 65534;

const KEPT_IN: &str = "usr/share/trindle/optional";
pub const REGISTERED: [(&str, &str); 2] = [
    ("trindle-flatpak.desktop", "usr/share/applications/trindle-flatpak.desktop"),
    ("trindle-flatpak-mimeapps.list", "etc/xdg/trindle-mimeapps.list"),
];
const REGISTERED_MOST: u64 = 4096;

pub(crate) fn register_in(root: &Path) -> Outcome {
    for (kept, place) in REGISTERED {
        let text = crate::common::files::read_within(&root.join(KEPT_IN).join(kept), REGISTERED_MOST).map_err(|e| e.to_string())?;
        let place = root.join(place);
        if let Some(dir) = place.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        super::replace(&place, text.as_bytes(), 0o644)?;
    }
    Ok(())
}

fn unregister_in(root: &Path) -> Outcome {
    let mut left = Vec::new();
    for (_, place) in REGISTERED {
        if let Err(e) = gone(&root.join(place)) {
            left.push(e);
        }
    }
    if left.is_empty() { Ok(()) } else { Err(left.join("\n")) }
}

const OPENERS_CACHE: &str = "/usr/share/applications/mimeinfo.cache";

fn refresh() -> Outcome {
    if !at(OPENERS_CACHE).exists() {
        return Ok(());
    }
    super::run(&["update-desktop-database", "-q", "/usr/share/applications"], None)
}

fn registered_now() -> Outcome {
    register_in(&at("/"))?;
    refresh()
}

fn unregistered_now() -> Outcome {
    unregister_in(&at("/"))?;
    refresh()
}

pub(super) fn register(args: &[String]) -> Outcome {
    if !args.is_empty() {
        return Err("usage: trindle-admin flatpak-register".into());
    }
    if installed_version(PACKAGES[0]).is_some() { registered_now() } else { unregistered_now() }
}

pub(super) fn on(args: &[String]) -> Outcome {
    if !args.is_empty() {
        return Err("usage: trindle-admin flatpak-on".into());
    }
    let missing: Vec<&str> = PACKAGES.iter().copied().filter(|p| installed_version(p).is_none()).collect();
    if !missing.is_empty() {
        let before = installed_names(&reading(&LISTING));
        if before.is_empty() {
            return Err(t!("admin-tool-failed", tool = LISTING[0]));
        }
        write_record(&at(RECORD), &before)?;
        install_taking_nothing_away(&missing).map_err(|why| super::and_undone(why, gone(&at(RECORD))))?;
    }
    registered_now()
}

pub(super) fn off(args: &[String]) -> Outcome {
    if !args.is_empty() {
        return Err("usage: trindle-admin flatpak-off".into());
    }
    let open = crate::activity::procs::flatpak_apps_running(&at("/proc"), None);
    if !open.is_empty() {
        return Err(t!("admin-flatpak-apps-open", list = crate::common::words_list::names(&open)));
    }
    super::flatpak_kept::let_go()?;
    super::flatpak_kept::looked()?;
    let present: Vec<&str> = PACKAGES.iter().copied().filter(|p| installed_version(p).is_some()).collect();
    let purge = purgeable(&present)?;
    if !purge.is_empty() {
        no_questions();
        let mut argv = vec!["-q", "-y", "purge", "--"];
        argv.extend(&purge);
        apt_run(&argv)?;
    }
    let mut left = cleared(super::accounts::first_uid());
    if let Err(e) = unregistered_now() {
        left.push(e);
    }
    if let Err(e) = tidy() {
        left.push(e);
    }
    if let Err(e) = compared() {
        left.push(e);
    }
    if left.is_empty() { Ok(()) } else { Err(left.join("\n")) }
}

pub(crate) fn installed_names(listing: &str) -> BTreeSet<String> {
    listing.lines().take(MOST_NAMES).filter_map(|l| l.split_once('\t')).filter(|(_, state)| state.starts_with("ii"))
        .map(|(name, _)| name.trim()).filter(|n| crate::common::apt_choice::valid_name(n)).map(String::from).collect()
}

fn recorded(text: &str) -> BTreeSet<String> {
    text.lines().take(MOST_NAMES).map(str::trim).filter(|n| crate::common::apt_choice::valid_name(n)).map(String::from).collect()
}

fn left_behind(before: &BTreeSet<String>, now: &BTreeSet<String>) -> Vec<String> {
    now.difference(before).cloned().collect()
}

pub(crate) fn write_record(path: &Path, names: &BTreeSet<String>) -> Outcome {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| not_removed(dir, &e))?;
    }
    let text: String = names.iter().flat_map(|n| [n.as_str(), "\n"]).collect();
    super::replace(path, text.as_bytes(), 0o644)
}

fn compared() -> Outcome {
    let record = at(RECORD);
    match kept(&record) {
        Ok(text) if text.trim().is_empty() => {}
        Ok(text) => {
            let more = left_behind(&recorded(&text), &installed_names(&reading(&LISTING)));
            if !more.is_empty() {
                println!("{}", t!("admin-flatpak-left-behind", list = crate::common::words_list::names(&more)));
            }
        }
        Err(why) => println!("{}", t!("admin-flatpak-record-unread", why = why)),
    }
    gone(&record)
}

fn purgeable<'a>(present: &[&'a str]) -> Result<Vec<&'a str>, String> {
    let mut refused = String::new();
    for set in [present.to_vec(), present.iter().copied().filter(|p| *p == PACKAGES[0]).collect::<Vec<_>>()] {
        if set.is_empty() {
            continue;
        }
        let mut sim = vec!["apt-get", "-s", "-q", "purge", "--"];
        sim.extend(&set);
        let others: Vec<String> = taken_away(&simulated(&sim)?).into_iter().filter(|g| !set.contains(&g.rsplit_once(':').map_or(g.as_str(), |(name, _arch)| name))).collect();
        if others.is_empty() {
            return Ok(set);
        }
        refused = t!("admin-extra-would-remove", list = crate::common::words_list::names(&others));
    }
    if refused.is_empty() { Ok(Vec::new()) } else { Err(refused) }
}

fn cleared(first: u32) -> Vec<String> {
    let mut left = Vec::new();
    for place in SYSTEM_PLACES {
        if let Err(e) = clear_last(&at(place)) {
            left.push(e);
        }
    }
    match kept(&at("/etc/passwd")) {
        Ok(passwd) => {
            for person in people_in(&passwd, first) {
                left.extend(clear_home(&person));
            }
        }
        Err(e) => left.push(e),
    }
    left
}

#[derive(Debug, PartialEq)]
pub(super) struct Person {
    name: String,
    pub(super) uid: u32,
    pub(super) home: String,
}

pub(super) fn homes() -> Vec<String> {
    people().map(|people| people.into_iter().map(|p| p.home).collect()).unwrap_or_default()
}

pub(super) fn people() -> Result<Vec<Person>, String> {
    kept(&at("/etc/passwd")).map(|passwd| people_in(&passwd, super::accounts::first_uid()))
}

fn people_in(passwd: &str, first: u32) -> Vec<Person> {
    passwd.lines().filter_map(|l| {
        let f: Vec<&str> = l.split(':').collect();
        let (name, uid, home) = (f.first()?, f.get(2)?.parse::<u32>().ok()?, f.get(5)?);
        let folder = home.strip_prefix(HOMES)?;
        let plain = !folder.is_empty() && folder != "." && folder != ".." && !folder.contains('/') && !folder.chars().any(char::is_control);
        (plain && !name.is_empty() && (first..NOBODY).contains(&uid)).then(|| Person { name: name.to_string(), uid, home: home.to_string() })
    }).collect()
}

fn not_removed(place: &Path, why: &std::io::Error) -> String {
    t!("admin-flatpak-not-removed", place = place.display().to_string(), why = why.to_string())
}

fn clear_last(place: &Path) -> Outcome {
    let meta = match std::fs::symlink_metadata(place) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(not_removed(place, &e)),
    };
    let done = if meta.is_dir() { remove_tree(place) } else { std::fs::remove_file(place) };
    done.map_err(|e| not_removed(place, &e))
}

fn remove_tree(top: &Path) -> std::io::Result<()> {
    let disk = |p: &Path| std::fs::symlink_metadata(p).map(|m| m.dev());
    let home = match top.parent() {
        Some(parent) => std::fs::metadata(parent)?.dev(),
        None => return Err(std::io::Error::other(t!("admin-flatpak-mounted"))),
    };
    let mounts = crate::common::files::read_within(Path::new(MOUNTS), MOUNTS_MOST)?;
    if mounted_inside(&std::fs::canonicalize(top)?, &mounts) || other_disk_inside(top, home, &disk)? {
        return Err(std::io::Error::other(t!("admin-flatpak-mounted")));
    }
    std::fs::remove_dir_all(top)
}

const MOUNTS: &str = "/proc/self/mountinfo";
const MOUNTS_MOST: u64 = 4 * 1024 * 1024;

fn mounted_inside(real: &Path, mountinfo: &str) -> bool {
    let plain = |word: &str| word.replace("\\040", " ").replace("\\011", "\t").replace("\\012", "\n").replace("\\134", "\\");
    mountinfo.lines().filter_map(|l| l.split_whitespace().nth(4)).any(|at| Path::new(&plain(at)).starts_with(real))
}

fn other_disk_inside(top: &Path, home: u64, disk: &dyn Fn(&Path) -> std::io::Result<u64>) -> std::io::Result<bool> {
    let mut left = vec![top.to_path_buf()];
    while let Some(folder) = left.pop() {
        if disk(&folder)? != home {
            return Ok(true);
        }
        for entry in std::fs::read_dir(&folder)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                left.push(entry.path());
            }
        }
    }
    Ok(false)
}

fn clear_home(person: &Person) -> Vec<String> {
    let home = at(&person.home);
    let opened = open_folder(&home);
    let folder = match opened.and_then(|f| f.metadata().map(|m| (f, m))) {
        Ok((f, m)) if m.uid() == person.uid => f,
        Ok(_) => return vec![t!("admin-flatpak-not-theirs", name = &person.name)],
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(e) => return vec![t!("admin-flatpak-home-skipped", name = &person.name, why = e.to_string())],
    };
    HOME_PLACES.iter().filter_map(|rel| clear_below(&folder, rel).err()).collect()
}

fn open_folder(path: &Path) -> std::io::Result<File> {
    std::fs::OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW).open(path)
}

fn inside(folder: &File, name: &str) -> PathBuf {
    PathBuf::from(format!("/proc/self/fd/{}", folder.as_raw_fd())).join(name)
}

fn clear_below(home: &File, rel: &str) -> Outcome {
    let names: Vec<&str> = rel.split('/').collect();
    let mut folder = home.try_clone().map_err(|e| not_removed(Path::new(rel), &e))?;
    for (i, name) in names.iter().enumerate() {
        let path = inside(&folder, name);
        let meta: Metadata = match std::fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(not_removed(Path::new(rel), &e)),
        };
        let last = i + 1 == names.len();
        if meta.is_dir() && !last {
            folder = open_folder(&path).map_err(|e| not_removed(Path::new(rel), &e))?;
            continue;
        }
        if !last && !meta.file_type().is_symlink() {
            return Ok(());
        }
        let done = if meta.is_dir() { remove_tree(&path) } else { std::fs::remove_file(&path) };
        return done.map_err(|e| not_removed(Path::new(rel), &e));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::admin::stand_in::StandIn;

    fn person(name: &str, uid: u32) -> Person {
        Person { name: name.into(), uid, home: format!("/home/{name}") }
    }

    #[test]
    fn only_ordinary_accounts_with_a_plain_home_are_people() {
        let passwd = "root:x:0:0::/root:/bin/bash\njohn:x:1000:1000::/home/john:/bin/bash\nsvc:x:998:998::/home/svc:/bin/false\n\
                      nobody:x:65534:65534::/nonexistent:/bin/false\nmary:x:1001:1001::/home/mary:/bin/bash\n\
                      sly:x:1002:1002::/home/../etc:/bin/bash\ndeep:x:1003:1003::/home/a/b:/bin/bash\nroot2:x:1004:1004::/:/bin/bash\n\
                      odd:x:abc:1::/home/odd:/bin/bash\nshort:x:1005\n";
        assert_eq!(people_in(passwd, 1000), vec![person("john", 1000), person("mary", 1001)]);
        assert_eq!(people_in(passwd, 0).len(), 3, "root's home is not under /home, so root is never a person; a service account counts from a lower first uid");
    }

    fn computer(tag: &str) -> (StandIn, std::path::PathBuf) {
        let s = StandIn::all_well(tag);
        // SAFETY: asks the kernel for this process's own real user id. It reads nothing and cannot fail.
        let me = unsafe { libc::getuid() };
        s.write("/etc/passwd", format!("john:x:{me}:{me}::/home/john:/bin/bash\n").as_bytes());
        let home = s.path("/home/john");
        (s, home)
    }

    #[test]
    fn the_places_are_emptied_and_what_is_beside_them_is_left() {
        let (s, home) = computer("flatpak-off-places");
        for place in ["/var/lib/flatpak/app/x", "/var/cache/flatpak/y", "/etc/flatpak/remotes.d/z", "/home/john/.local/share/flatpak/repo/c",
                      "/home/john/.var/app/org.example.App/data", "/home/john/.cache/flatpak/w"] {
            s.write(&format!("{place}/file"), b"x");
        }
        s.write("/home/john/.var/other/keep", b"mine");
        s.write("/home/john/.local/share/applications/keep.desktop", b"mine");
        s.write("/home/john/Documents/keep", b"mine");
        assert_eq!(cleared(0), Vec::<String>::new());
        for gone in ["/var/lib/flatpak", "/var/cache/flatpak", "/etc/flatpak", "/home/john/.local/share/flatpak", "/home/john/.var/app", "/home/john/.cache/flatpak"] {
            assert!(!s.path(gone).exists(), "{gone}");
        }
        for stays in ["/home/john/.var/other/keep", "/home/john/.local/share/applications/keep.desktop", "/home/john/Documents/keep"] {
            assert!(s.path(stays).is_file(), "{stays}");
        }
        assert!(home.is_dir());
        assert_eq!(cleared(0), Vec::<String>::new(), "twice is the same as once");
    }

    #[test]
    fn a_link_in_a_home_is_removed_as_a_link_and_what_it_leads_to_is_never_walked() {
        let (s, home) = computer("flatpak-off-links");
        s.write("/elsewhere/precious/keep", b"x");
        s.write("/elsewhere/share/flatpak/keep", b"x");
        std::fs::create_dir_all(home.join(".local/share")).unwrap();
        std::os::unix::fs::symlink(s.path("/elsewhere/precious"), home.join(".var")).unwrap();
        std::os::unix::fs::symlink(s.path("/elsewhere/share/flatpak"), home.join(".local/share/flatpak")).unwrap();
        assert_eq!(cleared(0), Vec::<String>::new());
        assert!(std::fs::symlink_metadata(home.join(".var")).is_err() && std::fs::symlink_metadata(home.join(".local/share/flatpak")).is_err());
        assert!(s.path("/elsewhere/precious/keep").is_file() && s.path("/elsewhere/share/flatpak/keep").is_file());
        std::fs::create_dir_all(home.join(".var")).unwrap();
        std::os::unix::fs::symlink(s.path("/elsewhere/precious"), home.join(".var/app")).unwrap();
        assert_eq!(cleared(0), Vec::<String>::new());
        assert!(std::fs::symlink_metadata(home.join(".var/app")).is_err() && s.path("/elsewhere/precious/keep").is_file());
    }

    #[test]
    fn a_home_that_is_a_link_or_not_the_accounts_own_is_left_alone_and_said() {
        let (s, home) = computer("flatpak-off-homes");
        s.write("/elsewhere/.var/app/keep", b"x");
        std::fs::create_dir_all(home.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(s.path("/elsewhere"), &home).unwrap();
        let said = cleared(0);
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].contains("john"), "{said:?}");
        assert!(s.path("/elsewhere/.var/app/keep").is_file());
        std::fs::remove_file(&home).unwrap();
        std::fs::create_dir_all(home.join(".var/app")).unwrap();
        // SAFETY: asks the kernel for this process's own real user id. It reads nothing and cannot fail.
        let other = unsafe { libc::getuid() } + 1;
        s.write("/etc/passwd", format!("john:x:{other}:{other}::/home/john:/bin/bash\n").as_bytes());
        assert_eq!(cleared(0).len(), 1);
        assert!(home.join(".var/app").is_dir(), "a home owned by someone else is not touched");
    }

    #[test]
    fn a_deletion_that_fails_is_carried_back_and_the_rest_still_goes() {
        let (s, home) = computer("flatpak-off-fails");
        s.write("/var/lib/flatpak/app/x", b"x");
        s.write("/home/john/.var/app/y", b"x");
        let locked = home.join(".cache");
        std::fs::create_dir_all(locked.join("flatpak/inner")).unwrap();
        std::fs::set_permissions(locked.join("flatpak"), std::os::unix::fs::PermissionsExt::from_mode(0o500)).unwrap();
        let said = cleared(0);
        // SAFETY: asks the kernel for this process's own effective user id. It reads nothing and cannot fail.
        let root = unsafe { libc::geteuid() } == 0;
        std::fs::set_permissions(locked.join("flatpak"), std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
        assert!(!s.path("/var/lib/flatpak").exists() && !home.join(".var/app").exists(), "the others still went");
        assert_eq!(said.len(), usize::from(!root), "{said:?}");
    }

    #[test]
    fn what_is_left_behind_is_what_is_there_now_and_was_not_before() {
        let names = |l: &[&str]| l.iter().map(|n| n.to_string()).collect::<BTreeSet<String>>();
        let listing = "bash\tii \nflatpak\tii \nlibostree-1-1\tii \nold\trc \ngone\tun \nBad Name\tii \n--force\tii \nlibstdc++6\tii \nno tab\n";
        let now = installed_names(listing);
        assert_eq!(now, names(&["bash", "flatpak", "libostree-1-1", "libstdc++6"]), "only what is installed, under a real name");
        let record = "bash\n  libstdc++6 \nBash\n../../etc/passwd\n-rf\n\nname with space\nx\n\u{0}nul\nfoo-\n";
        assert_eq!(recorded(record), names(&["bash", "libstdc++6"]), "only real package names count");
        assert_eq!(left_behind(&recorded(record), &now), ["flatpak", "libostree-1-1"]);
        assert!(left_behind(&now, &now).is_empty() && left_behind(&names(&["a1"]), &BTreeSet::new()).is_empty());
        let huge = (0..MOST_NAMES * 3).fold(String::new(), |all, i| all + "pkg" + &i.to_string() + "\n");
        assert_eq!(recorded(&huge).len(), MOST_NAMES, "a huge record is read only so far");
        assert_eq!(installed_names(&huge.replace('\n', "\tii \n")).len(), MOST_NAMES);
    }

    #[test]
    fn the_record_is_written_before_the_install_compared_after_the_purge_and_then_removed() {
        let s = StandIn::all_well("flatpak-record");
        s.prints("dpkg-query -W -f", "bash\tii \nlibc6\tii \n");
        s.prints("apt-get -s", "Inst flatpak (1.16 Debian)\n");
        assert_eq!(on(&[]), Ok(()));
        assert_eq!(std::fs::read_to_string(s.path(RECORD)).unwrap(), "bash\nlibc6\n");
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(s.path(RECORD)).unwrap().permissions().mode() & 0o777, 0o644);
        assert!(!s.path("/var/lib/trindle/flatpak-before.trindle-new").exists(), "written whole, by a rename");
        assert_eq!(compared(), Ok(()));
        assert!(!s.path(RECORD).exists(), "the record goes at the end");
        assert_eq!(compared(), Ok(()), "no record, nothing to do");
        drop(s);
        let s = StandIn::all_well("flatpak-no-list");
        s.prints("apt-get -s", "Inst flatpak (1.16 Debian)\n");
        assert!(on(&[]).is_err() && !s.path(RECORD).exists(), "nothing is installed when the list cannot be kept");
    }

    #[test]
    fn off_refuses_while_a_flatpak_app_runs_and_deletes_and_purges_nothing() {
        let (s, home) = computer("flatpak-off-running");
        s.write("/proc/4242/cgroup", b"0::/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-org.signal.Signal-7.scope\n");
        s.write("/home/john/.var/app/x", b"x");
        s.prints("dpkg-query -W flatpak", "ii \t1.16");
        let said = off(&[]).unwrap_err();
        assert!(said.contains("org.signal.Signal") && said.contains("Close"), "{said}");
        assert!(s.ran().is_empty() && home.join(".var/app/x").is_file());
        std::fs::remove_dir_all(s.path("/proc")).unwrap();
        s.write("/proc/4243/cgroup", b"0::/user.slice/user-1000.slice/session-2.scope\n");
        s.prints("apt-get -s", "Purg flatpak [1.16]\n");
        assert_eq!(off(&[]), Ok(()), "a plain program does not stop it");
    }

    const LAUNCHER_TEXT: &str = include_str!("../../share/applications/trindle-flatpak.desktop");
    const DEFAULTS_TEXT: &str = include_str!("../../system/xdg/trindle-flatpak-mimeapps.list");

    fn shipped(s: &StandIn) {
        s.write("/usr/share/trindle/optional/trindle-flatpak.desktop", LAUNCHER_TEXT.as_bytes());
        s.write("/usr/share/trindle/optional/trindle-flatpak-mimeapps.list", DEFAULTS_TEXT.as_bytes());
    }

    fn refreshed(s: &StandIn) -> usize {
        s.ran().iter().filter(|c| *c == "update-desktop-database -q /usr/share/applications").count()
    }

    fn registered(s: &StandIn) -> [bool; 2] {
        REGISTERED.map(|(_, place)| s.path(place).exists())
    }

    #[test]
    fn with_flatpak_off_nothing_the_package_ships_in_a_place_read_names_the_launcher() {
        let defaults = include_str!("../../system/xdg/trindle-mimeapps.list");
        assert!(!defaults.contains("flatpak"), "the shipped defaults name Flatpak");
        assert!(DEFAULTS_TEXT.contains("application/vnd.flatpak.ref=trindle-flatpak.desktop") && DEFAULTS_TEXT.contains("application/vnd.flatpak=trindle-flatpak.desktop"));
        let script = include_str!("../../tools/system-files.sh");
        let kept = script.find("trindle-flatpak.desktop) install").expect("the launcher is set aside");
        assert!(script[kept..].lines().next().is_some_and(|l| l.contains("usr/share/trindle/optional/")), "the launcher goes to the kept place");
        assert!(kept < script.find("trindle-*) install").expect("the other launchers"), "the other launchers' rule would take it first");
        assert!(script.contains("trindle-flatpak-mimeapps.list\" \"$dest/usr/share/trindle/optional/"), "the defaults go to the kept place");
        assert!(include_str!("../../tools/deb/postinst").contains("trindle-admin flatpak-register"), "the package no longer sets Flatpak's launcher to match the computer");
    }

    #[test]
    fn on_registers_the_launcher_and_the_defaults_and_off_takes_both_away() {
        let (s, _) = computer("flatpak-register-cycle");
        shipped(&s);
        s.write("/usr/share/applications/mimeinfo.cache", b"[MIME Cache]\n");
        s.prints("dpkg-query -W flatpak", "ii \t1.16");
        s.prints("dpkg-query -W p11-kit", "ii \t0.25");
        assert_eq!(registered(&s), [false, false]);
        assert_eq!(on(&[]), Ok(()));
        assert_eq!(registered(&s), [true, true]);
        assert_eq!(refreshed(&s), 1, "the desktop database was not made again on: {:?}", s.ran());
        assert_eq!(std::fs::read_to_string(s.path("/usr/share/applications/trindle-flatpak.desktop")).unwrap(), LAUNCHER_TEXT);
        assert_eq!(std::fs::read_to_string(s.path("/etc/xdg/trindle-mimeapps.list")).unwrap(), DEFAULTS_TEXT);
        s.write("/proc/4243/cgroup", b"0::/user.slice/user-1000.slice/session-2.scope\n");
        s.prints("apt-get -s", "Purg flatpak [1.16]\n");
        assert_eq!(off(&[]), Ok(()));
        assert_eq!(registered(&s), [false, false], "something of Flatpak is still registered");
        assert_eq!(refreshed(&s), 2, "the desktop database was not made again off: {:?}", s.ran());
    }

    #[test]
    fn the_desktop_database_is_made_again_by_the_update_step_too_and_only_where_there_is_one() {
        let s = StandIn::all_well("flatpak-register-refresh");
        shipped(&s);
        s.write("/usr/share/applications/mimeinfo.cache", b"x");
        s.prints("dpkg-query -W flatpak", "ii \t1.16");
        assert_eq!(register(&[]), Ok(()));
        assert_eq!(refreshed(&s), 1);
        drop(s);
        let s = StandIn::all_well("flatpak-register-refresh-none");
        s.write("/usr/share/applications/trindle-flatpak.desktop", b"old");
        s.prints("dpkg-query -W flatpak", "");
        assert_eq!(register(&[]), Ok(()));
        assert_eq!(refreshed(&s), 0, "nothing to refresh where no database was made");
        drop(s);
        let s = StandIn::failing("flatpak-register-refresh-fails", "update-desktop-database", "no go");
        s.write("/usr/share/applications/mimeinfo.cache", b"x");
        s.prints("dpkg-query -W flatpak", "");
        assert!(register(&[]).is_err(), "a database left naming the launcher is said");
    }

    #[test]
    fn an_update_keeps_the_launcher_where_flatpak_is_installed_and_leaves_none_where_it_is_not() {
        let s = StandIn::all_well("flatpak-register-update");
        shipped(&s);
        s.prints("dpkg-query -W flatpak", "ii \t1.16");
        assert!(register(&["x".into()]).is_err());
        assert_eq!(register(&[]), Ok(()));
        assert_eq!(registered(&s), [true, true]);
        drop(s);
        let s = StandIn::all_well("flatpak-register-update-none");
        shipped(&s);
        s.write("/usr/share/applications/trindle-flatpak.desktop", b"old");
        s.write("/etc/xdg/trindle-mimeapps.list", b"old");
        s.prints("dpkg-query -W flatpak", "rc \t1.16");
        assert_eq!(register(&[]), Ok(()));
        assert_eq!(registered(&s), [false, false]);
    }

    #[test]
    fn on_puts_in_only_what_is_missing_and_takes_nothing_away() {
        let s = StandIn::all_well("flatpak-on");
        shipped(&s);
        s.prints("dpkg-query -W -f", "bash\tii \n");
        assert!(on(&["x".into()]).is_err() && s.ran().is_empty());
        s.prints("apt-get -s", "Inst flatpak (1.16 Debian)\nInst p11-kit (0.25 Debian)\n");
        assert_eq!(on(&[]), Ok(()));
        let last = s.ran().last().cloned().unwrap_or_default();
        assert!(last.starts_with("apt-get -q -y") && last.contains("--no-remove") && last.ends_with("install -- flatpak p11-kit"), "{last}");
        drop(s);
        let s = StandIn::all_well("flatpak-on-would-remove");
        s.prints("dpkg-query -W -f", "bash\tii \n");
        s.prints("apt-get -s", "Remv fuse-overlayfs [1.0]\nInst flatpak (1.16 Debian)\n");
        assert!(on(&[]).unwrap_err().contains("fuse-overlayfs"));
        assert!(s.ran().is_empty() && !s.path(RECORD).exists(), "{:?}", s.ran());
        drop(s);
        let s = StandIn::all_well("flatpak-on-already");
        shipped(&s);
        s.prints("dpkg-query -W flatpak", "ii \t1.16");
        s.prints("dpkg-query -W p11-kit", "ii \t0.25");
        assert_eq!(on(&[]), Ok(()));
        assert!(s.ran().is_empty(), "{:?}", s.ran());
    }

    #[test]
    fn off_purges_only_the_set_and_says_what_else_would_go() {
        let (s, home) = computer("flatpak-off-purge");
        s.prints("dpkg-query -W flatpak", "ii \t1.16");
        s.prints("dpkg-query -W p11-kit", "ii \t0.25");
        s.write("/home/john/.var/app/x", b"x");
        s.prints("apt-get -s", "Purg flatpak [1.16]\nPurg p11-kit [0.25]\n");
        assert_eq!(off(&[]), Ok(()));
        let ran = s.ran();
        assert!(ran.iter().any(|c| c.ends_with("purge -- flatpak p11-kit")), "{ran:?}");
        assert!(!home.join(".var/app").exists());
        drop(s);

        let (s, home) = computer("flatpak-off-refused");
        s.prints("dpkg-query -W flatpak", "ii \t1.16");
        s.write("/home/john/.var/app/x", b"x");
        s.prints("apt-get -s", "Purg flatpak [1.16]\nPurg fuse-overlayfs [1.0]\n");
        assert!(off(&[]).unwrap_err().contains("fuse-overlayfs"));
        assert!(s.ran().iter().all(|c| !c.contains("purge -q") && !c.ends_with("purge -- flatpak")), "{:?}", s.ran());
        assert!(home.join(".var/app/x").is_file(), "nothing is deleted when the packages cannot go");
        assert!(off(&["x".into()]).is_err());
    }

    #[test]
    fn a_shared_certificate_store_stays_and_flatpak_alone_goes() {
        let (s, _home) = computer("flatpak-off-shared");
        s.prints("dpkg-query -W flatpak", "ii \t1.16");
        s.prints("dpkg-query -W p11-kit", "ii \t0.25");
        s.prints("apt-get -s -q purge -- flatpak p11-kit", "Purg flatpak [1.16]\nPurg p11-kit [0.25]\nPurg gnome-keyring [46]\n");
        s.prints("apt-get -s -q purge -- flatpak", "Purg flatpak [1.16]\n");
        assert_eq!(purgeable(&["flatpak", "p11-kit"]), Ok(vec!["flatpak"]));
    }

    #[test]
    fn the_shipped_hook_and_this_list_name_the_same_packages() {
        let hook = include_str!("../../tools/iso/config/hooks/normal/0130-optional-flatpak.hook.chroot");
        let line = hook.lines().find_map(|l| l.strip_prefix("packages=")).expect("the hook says which packages");
        assert_eq!(line.trim_matches('"').split_whitespace().collect::<Vec<_>>(), PACKAGES);
        for word in [CARRIED.trim_start_matches('/').strip_prefix("opt/trindle/optional/").unwrap_or("?"), CARRIED_LIST] {
            assert!(hook.contains(word), "the hook no longer names {word}");
        }
    }

    #[test]
    fn nothing_mounted_inside_is_emptied() {
        let room = crate::common::files::private_temp("flatpak-mounted").unwrap();
        let top = room.join("app");
        std::fs::create_dir_all(top.join("org.example.One/data")).unwrap();
        std::fs::create_dir_all(top.join("org.example.Two/drive")).unwrap();
        let one_disk = |_: &Path| Ok(1u64);
        assert!(!other_disk_inside(&top, 1, &one_disk).unwrap());
        let drive = top.join("org.example.Two/drive");
        let mounted = move |p: &Path| Ok(if p == drive { 2u64 } else { 1 });
        assert!(other_disk_inside(&top, 1, &mounted).unwrap(), "a drive mounted inside");
        let whole = top.clone();
        let own_disk = move |p: &Path| Ok(if p.starts_with(&whole) { 2u64 } else { 1 });
        assert!(other_disk_inside(&top, 1, &own_disk).unwrap(), "the folder is a disk of its own");
        let listed = "36 25 0:31 / /home rw - btrfs /dev/a rw\n40 36 0:31 /x /home/john/.var/app/org.example.Two/drive rw - btrfs /dev/a rw\n\
                      41 36 0:31 /y /home/john/My\\040Files rw - btrfs /dev/a rw\nshort line\n";
        assert!(mounted_inside(Path::new("/home/john/.var/app"), listed), "a mount from the same disk is seen by its place");
        assert!(mounted_inside(Path::new("/home/john/My Files"), listed), "a place with a space in it is read as written");
        assert!(!mounted_inside(Path::new("/home/john/.var/ap"), listed) && !mounted_inside(Path::new("/home/john/.cache/flatpak"), listed));
        remove_tree(&top).unwrap();
        assert!(!top.exists() && room.exists());
        let _ = std::fs::remove_dir_all(&room);
    }
}
