//! Each person's `~/.cache` as a Btrfs subvolume of its own, so the daily snapshots of /home never hold it.

use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use super::{and_undone, at, reading, run, Outcome};
use crate::common::home_snapshots as home;
use crate::toolkit::t;

const CACHE: &str = ".cache";
const OLD: &str = ".cache.trindle-old";
const STAGING: &str = ".trindle-cache-";

#[derive(Debug, PartialEq, Eq)]
pub enum Done {
    Nothing,
    Made,
    Moved,
    Busy,
}

struct Held {
    file: std::fs::File,
    name: PathBuf,
}

impl Held {
    fn open(path: &Path) -> Result<Held, String> {
        let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_DIRECTORY | libc::O_CLOEXEC)
            .open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Held { file, name: path.to_path_buf() })
    }

    fn path(&self) -> PathBuf {
        PathBuf::from(format!("/proc/{}/fd/{}", std::process::id(), self.file.as_raw_fd()))
    }

    fn meta(&self) -> Result<std::fs::Metadata, String> {
        self.file.metadata().map_err(|e| e.to_string())
    }
}

fn text(p: &Path) -> String {
    p.display().to_string()
}

fn busy(uid: u32) -> bool {
    if !reading(&["loginctl", "show-user", &uid.to_string(), "--property=State", "--value"]).trim().is_empty() {
        return true;
    }
    let Ok(procs) = std::fs::read_dir(at("/proc")) else { return true };
    procs.flatten().any(|e| {
        e.file_name().to_string_lossy().bytes().all(|b| b.is_ascii_digit())
            && std::fs::symlink_metadata(e.path()).is_ok_and(|m| m.uid() == uid)
    })
}

fn is_subvolume(path: &Path) -> bool {
    !reading(&["btrfs", "subvolume", "show", &text(path)]).trim().is_empty()
}

fn all_there(src: &Path, dst: &Path) -> bool {
    let mut work = vec![(src.to_path_buf(), dst.to_path_buf())];
    while let Some((from, to)) = work.pop() {
        let Ok(entries) = std::fs::read_dir(&from) else { return false };
        for e in entries {
            let Ok(e) = e else { return false };
            let (a, b) = (e.path(), to.join(e.file_name()));
            let (Ok(ma), Ok(mb)) = (std::fs::symlink_metadata(&a), std::fs::symlink_metadata(&b)) else { return false };
            let (ta, tb) = (ma.file_type(), mb.file_type());
            let same = if ta.is_dir() {
                tb.is_dir() && {
                    work.push((a, b));
                    true
                }
            } else if ta.is_symlink() {
                tb.is_symlink() && std::fs::read_link(&a).ok() == std::fs::read_link(&b).ok()
            } else if ta.is_file() {
                tb.is_file() && ma.len() == mb.len()
            } else {
                ta == tb
            };
            if !same {
                return false;
            }
        }
    }
    true
}

fn copy(from: &Path, to: &Path, owner: (u32, u32)) -> Outcome {
    let (from, to) = (format!("{}/.", from.display()), format!("{}/", to.display()));
    let (uid, gid) = (format!("--reuid={}", owner.0), format!("--regid={}", owner.1));
    run(&crate::common::gentle::argv(&["setpriv", &uid, &gid, "--clear-groups", "--", "cp", "-a", "--reflink=always",
        "--remove-destination", "--", &from, &to]), None)
}

fn staged(staging: &Path, old: &Held) -> Result<PathBuf, String> {
    let meta = old.meta()?;
    let owner = (meta.uid(), meta.gid());
    private_folder(staging, 0o711)?;
    let fresh = staging.join("cache");
    run(&["btrfs", "subvolume", "create", &text(&fresh)], None)?;
    std::os::unix::fs::lchown(&fresh, Some(owner.0), Some(owner.1)).map_err(|e| e.to_string())?;
    std::fs::set_permissions(&fresh, std::fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    let held = Held::open(&fresh)?;
    copy(&old.name, &fresh, owner)?;
    if !all_there(&old.path(), &held.path()) {
        copy(&old.name, &fresh, owner)?;
        if !all_there(&old.path(), &held.path()) {
            return Err(t!("admin-cache-changed", path = text(&old.name)));
        }
    }
    std::fs::set_permissions(&fresh, std::fs::Permissions::from_mode(meta.mode() & 0o7777)).map_err(|e| e.to_string())?;
    Ok(fresh)
}

fn private_folder(path: &Path, mode: u32) -> Outcome {
    std::fs::create_dir(path).and_then(|()| std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)))
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn discard(staging: &Path) {
    let fresh = staging.join("cache");
    if fresh.exists() {
        // A copy left behind is taken away again by the next look.
        let _ = run(&["btrfs", "subvolume", "delete", &text(&fresh)], None);
    }
    // The same: nothing in it is the only one of anything.
    let _ = std::fs::remove_dir_all(staging);
}

fn swap(person: &Path, fresh: &Path, old: &Held) -> Outcome {
    let (cache, away) = (person.join(CACHE), person.join(OLD));
    let new = Held::open(fresh)?;
    std::fs::rename(&cache, &away).map_err(|e| format!("{}: {e}", cache.display()))?;
    if let Err(e) = std::fs::rename(fresh, &cache) {
        let undone = std::fs::rename(&away, &cache).map_err(|e| e.to_string());
        return Err(and_undone(format!("{}: {e}", cache.display()), undone));
    }
    let meta = old.meta()?;
    copy(&away, &cache, (meta.uid(), meta.gid()))?;
    if !all_there(&old.path(), &new.path()) {
        return Err(t!("admin-cache-kept", path = text(&away)));
    }
    std::fs::remove_dir_all(&away).map_err(|e| format!("{}: {e}", away.display()))
}

fn leftover(person: &Path) -> Outcome {
    let (cache, away) = (person.join(CACHE), person.join(OLD));
    if std::fs::symlink_metadata(&away).is_err() {
        return Ok(());
    }
    if std::fs::symlink_metadata(&cache).is_err() {
        return std::fs::rename(&away, &cache).map_err(|e| format!("{}: {e}", away.display()));
    }
    let (old, new) = (Held::open(&away)?, Held::open(&cache)?);
    if !all_there(&old.path(), &new.path()) {
        return Err(t!("admin-cache-kept", path = text(&away)));
    }
    std::fs::remove_dir_all(&away).map_err(|e| format!("{}: {e}", away.display()))
}

pub fn make(person: &Path, mountinfo: &str) -> Result<Done, String> {
    let owner = std::fs::symlink_metadata(person).map_err(|e| e.to_string())?;
    if busy(owner.uid()) {
        return Ok(Done::Busy);
    }
    leftover(person)?;
    let cache = person.join(CACHE);
    let staging = person.parent().unwrap_or(person).join(format!("{STAGING}{}", owner.uid()));
    match std::fs::symlink_metadata(&cache) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            discard(&staging);
            return fresh_one(person, &staging, &owner);
        }
        Err(e) => return Err(e.to_string()),
        Ok(m) if !m.is_dir() => return Err(t!("admin-cache-refused", path = text(&cache))),
        Ok(_) => {}
    }
    if is_subvolume(&cache) {
        return Ok(Done::Nothing);
    }
    let mounted = home::mounts(mountinfo).iter().any(|m| Path::new(&m.point) == cache);
    if mounted {
        return Err(t!("admin-cache-refused", path = text(&cache)));
    }
    let old = Held::open(&cache)?;
    if old.meta()?.uid() != owner.uid() {
        return Err(t!("admin-cache-refused", path = text(&cache)));
    }
    discard(&staging);
    let result = staged(&staging, &old).and_then(|fresh| swap(person, &fresh, &old));
    discard(&staging);
    result.map(|()| Done::Moved)
}

fn fresh_one(person: &Path, staging: &Path, owner: &std::fs::Metadata) -> Result<Done, String> {
    private_folder(staging, 0o700)?;
    let fresh = staging.join("cache");
    let made = run(&["btrfs", "subvolume", "create", &text(&fresh)], None).and_then(|()| {
        std::os::unix::fs::lchown(&fresh, Some(owner.uid()), Some(owner.gid())).map_err(|e| e.to_string())?;
        std::fs::set_permissions(&fresh, std::fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
        std::fs::rename(&fresh, person.join(CACHE)).map_err(|e| e.to_string())
    });
    discard(staging);
    made.map(|()| Done::Made)
}

fn consider(person: &Path, mountinfo: &str) {
    let Some(name) = person.file_name() else { return };
    if name.to_string_lossy().starts_with('.') || home::reaches(mountinfo, &Path::new(home::HOME).join(name), 0).is_err() {
        return;
    }
    let Ok(m) = std::fs::symlink_metadata(person) else { return };
    if !m.is_dir() || m.uid() == 0 || is_subvolume(person) {
        return;
    }
    if let Err(why) = make(person, mountinfo) {
        eprintln!("trindle: {}", t!("admin-cache-failed", name = name.to_string_lossy().into_owned(), why = why));
    }
}

pub fn all() {
    let Ok(entries) = std::fs::read_dir(at(home::HOME)) else { return };
    let Ok(mountinfo) = std::fs::read_to_string(at("/proc/self/mountinfo")) else { return };
    for e in entries.flatten() {
        consider(&e.path(), &mountinfo);
    }
}

pub fn at_login(person: &Path) {
    std::env::set_var("PATH", "/usr/sbin:/usr/bin:/sbin:/bin");
    login_if(home::Setting::read().on && home::possible_here().is_ok(), person);
}

fn login_if(allowed: bool, person: &Path) {
    if !allowed {
        return;
    }
    let Ok(mountinfo) = std::fs::read_to_string(at("/proc/self/mountinfo")) else { return };
    consider(person, &mountinfo);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::admin::stand_in::StandIn;
    use std::os::unix::fs::symlink;

    fn btrfs(tag: &str, lose: Option<&'static str>) -> StandIn {
        let s = StandIn::new(tag, move |argv| match argv {
            ["btrfs", "subvolume", "create", p] => std::fs::create_dir(p).map_err(|e| e.to_string()),
            ["btrfs", "subvolume", "delete", p] => std::fs::remove_dir_all(p).map_err(|e| e.to_string()),
            [.., "cp", "-a", "--reflink=always", _, _, _] | [.., "cp", "-a", "--reflink=always", _, _, _, _] => {
                let at = argv.iter().position(|a| *a == "cp").unwrap_or_default();
                let rest = &argv[at + 1..];
                let rest: Vec<&str> = rest.iter().map(|a| if *a == "--reflink=always" { "--reflink=auto" } else { *a }).collect();
                let done = std::process::Command::new("cp").args(&rest).status().map_err(|e| e.to_string())?;
                if let (Some(name), Some(to)) = (lose, rest.last()) {
                    let _ = std::fs::remove_file(Path::new(to).join(name));
                }
                done.success().then_some(()).ok_or_else(|| "cp failed".to_string())
            }
            _ => Err(format!("unexpected {argv:?}")),
        });
        std::fs::create_dir_all(s.path("/proc")).unwrap();
        s
    }

    fn a_home(s: &StandIn) -> PathBuf {
        let cache = s.path("/home/john/.cache");
        std::fs::create_dir_all(cache.join("mozilla/deep")).unwrap();
        std::fs::write(cache.join("a.bin"), b"one").unwrap();
        std::fs::write(cache.join("mozilla/deep/b.bin"), b"two two").unwrap();
        std::fs::set_permissions(cache.join("a.bin"), std::fs::Permissions::from_mode(0o600)).unwrap();
        std::fs::create_dir_all(cache.join("empty")).unwrap();
        symlink("/nowhere/at/all", cache.join("dangling")).unwrap();
        s.path("/home/john")
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut all: Vec<String> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        all.sort();
        all
    }

    #[test]
    fn the_cache_moves_into_a_subvolume_with_every_file_and_nothing_left_behind() {
        let s = btrfs("cache-move", None);
        let person = a_home(&s);
        assert_eq!(make(&person, ""), Ok(Done::Moved));
        let cache = person.join(".cache");
        assert_eq!(std::fs::read(cache.join("a.bin")).unwrap(), b"one");
        assert_eq!(std::fs::read(cache.join("mozilla/deep/b.bin")).unwrap(), b"two two");
        assert_eq!(std::fs::metadata(cache.join("a.bin")).unwrap().permissions().mode() & 0o777, 0o600);
        assert!(cache.join("empty").is_dir());
        assert_eq!(std::fs::read_link(cache.join("dangling")).unwrap(), Path::new("/nowhere/at/all"));
        assert_eq!(names(&person), [".cache"], "the old folder is gone from the home");
        assert_eq!(names(person.parent().unwrap()), ["john"], "so is the staging folder");
        assert!(s.ran().iter().any(|c| c.starts_with("btrfs subvolume create ")), "{:?}", s.ran());
    }

    #[test]
    fn a_link_put_in_the_new_cache_leads_nowhere() {
        let outside = std::env::temp_dir().join(format!("trindle-cache-outside-{}", std::process::id()));
        std::fs::write(&outside, b"root's own").unwrap();
        let (seen, planted) = (std::rc::Rc::new(std::cell::RefCell::new(Vec::new())), outside.clone());
        let ran = seen.clone();
        let s = StandIn::new("cache-link", move |argv| match argv {
            ["btrfs", "subvolume", "create", p] => std::fs::create_dir(p).map_err(|e| e.to_string()),
            ["btrfs", "subvolume", "delete", p] => std::fs::remove_dir_all(p).map_err(|e| e.to_string()),
            _ if argv.contains(&"cp") => {
                ran.borrow_mut().push(argv.join(" "));
                let to = Path::new(argv[argv.len() - 1]);
                if ran.borrow().len() == 2 {
                    std::fs::remove_file(to.join("a.bin")).unwrap();
                    symlink(&planted, to.join("a.bin")).unwrap();
                }
                let at = argv.iter().position(|a| *a == "cp").unwrap_or_default();
                let rest: Vec<&str> = argv[at + 1..].iter().map(|a| if *a == "--reflink=always" { "--reflink=auto" } else { *a }).collect();
                let done = std::process::Command::new("cp").args(&rest).status().map_err(|e| e.to_string())?;
                done.success().then_some(()).ok_or_else(|| "cp failed".to_string())
            }
            _ => Err(format!("unexpected {argv:?}")),
        });
        std::fs::create_dir_all(s.path("/proc")).unwrap();
        let person = a_home(&s);
        let _ = make(&person, "");
        assert_eq!(std::fs::read(&outside).unwrap(), b"root's own", "written through a link");
        let me = std::fs::metadata(&person).unwrap();
        let as_them = format!("setpriv --reuid={} --regid={} --clear-groups -- cp ", me.uid(), me.gid());
        assert!(seen.borrow().iter().all(|c| c.contains(&as_them)), "{:?}", seen.borrow());
        let _ = std::fs::remove_file(&outside);
    }

    #[test]
    fn a_cache_that_cannot_be_copied_whole_stays_where_it_is() {
        let s = btrfs("cache-lost", Some("a.bin"));
        let person = a_home(&s);
        let why = make(&person, "").unwrap_err();
        assert_eq!(why, t!("admin-cache-changed", path = text(&person.join(".cache"))));
        let cache = person.join(".cache");
        assert_eq!(std::fs::read(cache.join("a.bin")).unwrap(), b"one");
        assert_eq!(std::fs::read(cache.join("mozilla/deep/b.bin")).unwrap(), b"two two");
        assert_eq!(names(&person), [".cache"]);
        assert_eq!(names(person.parent().unwrap()), ["john"], "the half-made copy is gone");
    }

    #[test]
    fn a_person_with_a_program_running_is_left_alone() {
        let s = btrfs("cache-process", None);
        let person = a_home(&s);
        std::fs::create_dir_all(s.path("/proc/4242")).unwrap();
        assert_eq!(make(&person, ""), Ok(Done::Busy));
        assert!(s.ran().is_empty(), "{:?}", s.ran());
        assert_eq!(names(&person), [".cache"]);
        assert_eq!(names(&person.join(".cache")), ["a.bin", "dangling", "empty", "mozilla"]);
        assert_eq!(names(person.parent().unwrap()), ["john"]);
    }

    #[test]
    fn a_person_with_a_session_is_left_alone() {
        let s = btrfs("cache-session", None);
        let person = a_home(&s);
        let uid = std::fs::symlink_metadata(&person).unwrap().uid();
        s.prints(&format!("loginctl show-user {uid} "), "active\n");
        assert_eq!(make(&person, ""), Ok(Done::Busy));
        assert!(s.ran().is_empty(), "{:?}", s.ran());
        assert_eq!(names(&person), [".cache"]);
        assert_eq!(names(person.parent().unwrap()), ["john"]);
    }

    #[test]
    fn a_proc_that_cannot_be_read_counts_as_a_program_running() {
        let s = btrfs("cache-no-proc", None);
        let person = a_home(&s);
        std::fs::remove_dir(s.path("/proc")).unwrap();
        assert_eq!(make(&person, ""), Ok(Done::Busy));
        assert!(s.ran().is_empty(), "{:?}", s.ran());
    }

    #[test]
    fn the_login_moves_the_cache_only_where_snapshots_are_on_and_the_person_is_idle() {
        let s = btrfs("cache-login", None);
        let person = a_home(&s);
        let uid = std::fs::symlink_metadata(&person).unwrap().uid();
        s.write("/proc/self/mountinfo", b"");
        login_if(false, &person);
        assert!(s.ran().is_empty(), "{:?}", s.ran());
        std::fs::create_dir_all(s.path("/proc/4242")).unwrap();
        login_if(true, &person);
        assert!(s.ran().is_empty(), "{:?}", s.ran());
        std::fs::remove_dir(s.path("/proc/4242")).unwrap();
        s.prints(&format!("loginctl show-user {uid} "), "active\n");
        login_if(true, &person);
        assert!(s.ran().is_empty(), "{:?}", s.ran());
        assert_eq!(names(&person.join(".cache")), ["a.bin", "dangling", "empty", "mozilla"]);
    }

    #[test]
    fn the_login_moves_the_cache_of_a_person_with_nothing_running() {
        let s = btrfs("cache-login-idle", None);
        let person = a_home(&s);
        s.write("/proc/self/mountinfo", b"");
        login_if(true, &person);
        assert!(s.ran().iter().any(|c| c.starts_with("btrfs subvolume create ")), "{:?}", s.ran());
        assert_eq!(std::fs::read(person.join(".cache/a.bin")).unwrap(), b"one");
        assert_eq!(names(&person), [".cache"]);
    }

    #[test]
    fn a_cache_that_is_a_link_is_refused_and_nothing_is_run() {
        let s = btrfs("cache-link", None);
        let person = s.path("/home/john");
        let elsewhere = s.path("/home/john/elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("keep"), b"x").unwrap();
        symlink(&elsewhere, person.join(".cache")).unwrap();
        let why = make(&person, "").unwrap_err();
        assert_eq!(why, t!("admin-cache-refused", path = text(&person.join(".cache"))));
        assert!(s.ran().is_empty(), "{:?}", s.ran());
        assert!(std::fs::symlink_metadata(person.join(".cache")).unwrap().file_type().is_symlink());
        assert_eq!(std::fs::read(elsewhere.join("keep")).unwrap(), b"x");
    }

    #[test]
    fn a_cache_that_is_mounted_is_refused() {
        let s = btrfs("cache-mount", None);
        let person = a_home(&s);
        let line = format!("40 30 0:33 / {} rw - tmpfs tmpfs rw\n", person.join(".cache").display());
        let why = make(&person, &line).unwrap_err();
        assert_eq!(why, t!("admin-cache-refused", path = text(&person.join(".cache"))));
        assert!(s.ran().is_empty(), "{:?}", s.ran());
        assert!(person.join(".cache/a.bin").exists());
    }

    #[test]
    fn a_cache_that_is_a_subvolume_already_is_left_alone() {
        let s = btrfs("cache-already", None);
        let person = a_home(&s);
        s.prints(&format!("btrfs subvolume show {}", person.join(".cache").display()), "Name: .cache\n");
        assert_eq!(make(&person, ""), Ok(Done::Nothing));
        assert!(s.ran().is_empty(), "{:?}", s.ran());
        assert_eq!(names(&person), [".cache"]);
    }

    #[test]
    fn a_home_with_no_cache_gets_a_subvolume_and_an_interrupted_move_is_put_right() {
        let s = btrfs("cache-fresh", None);
        let person = s.path("/home/john");
        std::fs::create_dir_all(&person).unwrap();
        assert_eq!(make(&person, ""), Ok(Done::Made));
        assert!(person.join(".cache").is_dir());
        assert_eq!(names(person.parent().unwrap()), ["john"]);
        std::fs::remove_dir(person.join(".cache")).unwrap();
        std::fs::create_dir_all(person.join(".cache.trindle-old")).unwrap();
        std::fs::write(person.join(".cache.trindle-old/kept"), b"k").unwrap();
        assert!(leftover(&person).is_ok());
        assert_eq!(std::fs::read(person.join(".cache/kept")).unwrap(), b"k");
        std::fs::create_dir_all(person.join(".cache.trindle-old")).unwrap();
        std::fs::write(person.join(".cache.trindle-old/more"), b"m").unwrap();
        assert_eq!(leftover(&person).unwrap_err(), t!("admin-cache-kept", path = text(&person.join(".cache.trindle-old"))));
        assert!(person.join(".cache.trindle-old/more").exists());
    }

    #[test]
    fn one_home_that_fails_does_not_stop_the_next() {
        let s = btrfs("cache-all", None);
        let bad = s.path("/home/ann");
        std::fs::create_dir_all(s.path("/home/ann/elsewhere")).unwrap();
        symlink(s.path("/home/ann/elsewhere"), bad.join(".cache")).unwrap();
        let good = a_home(&s);
        std::fs::create_dir_all(s.path("/home/.snapshots/1")).unwrap();
        s.write("/proc/self/mountinfo", b"");
        all();
        assert_eq!(names(&good), [".cache"]);
        assert!(s.ran().iter().any(|c| c.starts_with("btrfs subvolume create")), "{:?}", s.ran());
        assert!(std::fs::symlink_metadata(bad.join(".cache")).unwrap().file_type().is_symlink());
        assert!(!s.path("/home/.snapshots/1/.cache").exists());
    }
}
