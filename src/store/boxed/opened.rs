//! Files the person opened with a boxed app not allowed "files".

use std::ffi::CString;
use std::io::Write;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Component, Path, PathBuf};
use crate::common::keyfile::command_words;
use crate::store::loose::{MOST_FILES, path_of};

const MARK: &str = "--trindle-opened";

const FIELD_CODES: &[&str] = &["%f", "%F", "%u", "%U"];

const SYSTEM: &[&str] = &["/proc", "/sys", "/dev", "/run"];

const POINTS: &str = ".opened-points";
const LOCK: &str = ".opened.lock";

pub(crate) const WORD: &str = "opened-word";

fn from(word: &str) -> String {
    format!("{MARK}={word}")
}

fn to(word: &str) -> String {
    format!("{MARK}-end={word}")
}

fn is_mark(w: &str) -> bool {
    w.strip_prefix(MARK).is_some_and(|r| r.starts_with('=') || r.starts_with("-end="))
}

pub fn word() -> Option<String> {
    word_in(&crate::common::files::data_home().join("trindle"))
}

pub(crate) fn word_in(folder: &Path) -> Option<String> {
    std::fs::create_dir_all(folder).ok()?;
    super::own_word::kept(folder, WORD).ok()
}

pub fn marked(cmd: &str, word: Option<&str>) -> Option<String> {
    let held = |w: &String| w.contains(MARK) || word.is_some_and(|x| w.contains(x));
    if cmd.contains(MARK) || word.is_some_and(|x| cmd.contains(x)) {
        return None;
    }
    let Some(words) = command_words(cmd) else { return Some(cmd.to_string()) };
    if words.iter().any(held) {
        return None;
    }
    let Some(word) = word else { return Some(cmd.to_string()) };
    let pieces: Vec<&str> = cmd.split(' ').collect();
    let with = |marks: &dyn Fn(usize) -> bool| pieces.iter().enumerate().map(|(i, w)| match marks(i) {
        true => format!("{} {w} {}", from(word), to(word)),
        false => w.to_string(),
    }).collect::<Vec<_>>().join(" ");
    let codes: Vec<usize> = (0..pieces.len()).filter(|&i| FIELD_CODES.contains(&pieces[i]) && whole(&with(&|j| j == i), word, 1)).collect();
    let line = with(&|i| codes.contains(&i));
    whole(&line, word, codes.len()).then_some(line)
}

fn whole(line: &str, word: &str, n: usize) -> bool {
    let Some(ws) = command_words(line) else { return false };
    let (open, close) = (from(word), to(word));
    let held = ws.iter().filter(|w| w.contains(MARK) || w.contains(word)).count();
    let round = ws.windows(3).filter(|t| t[0] == open && FIELD_CODES.contains(&t[1].as_str()) && t[2] == close).count();
    held == 2 * n && round == n
}

pub fn stale(text: &str, word: &str) -> bool {
    text.lines().filter_map(|l| l.strip_prefix("Exec=trindle-boxed ")).any(|l| match l.contains(MARK) {
        true => {
            let n = l.matches(&from(word)).count();
            n == 0 || !whole(l, word, n)
        }
        false => marked(l, Some(word)).is_some_and(|m| m != l),
    })
}

pub fn split(command: &[String], word: Option<&str>) -> (Vec<String>, Vec<String>) {
    let (open, close) = (word.map(from), word.map(to));
    let (mut cmd, mut given, mut held, mut inside) = (Vec::new(), Vec::new(), Vec::new(), false);
    for w in command {
        if !inside && open.as_ref() == Some(w) {
            inside = true;
        } else if inside && close.as_ref() == Some(w) {
            inside = false;
            given.append(&mut held);
        } else if !is_mark(w) && !word.is_some_and(|x| w.contains(x)) {
            if inside {
                held.push(w.clone());
            }
            cmd.push(w.clone());
        }
    }
    (cmd, given)
}

pub struct Places {
    pub home: PathBuf,
    pub drives: Vec<PathBuf>,
    pub kept: Vec<PathBuf>,
}

impl Places {
    pub fn here(at: &Path) -> Places {
        use crate::common::files::{data_home, home, user};
        let (home, data, user) = (home(), data_home(), user());
        let drives = match user.is_empty() || user.contains('/') || user.starts_with('.') {
            true => Vec::new(),
            false => vec![Path::new("/media").join(&user), Path::new("/run/media").join(&user)],
        };
        let kept = vec![data.join("trindle"), data.join("keyrings"), home.join(".ssh"), home.join(".gnupg"), at.to_path_buf()];
        Places { home, drives, kept }
    }

    fn area(&self, p: &Path) -> Option<(&Path, PathBuf)> {
        if !plain_words(p) {
            return None;
        }
        for drive in &self.drives {
            if let Some(rest) = p.strip_prefix(drive).ok().map(Path::to_path_buf).filter(|r| r.components().count() >= 2) {
                return Some((drive, rest));
            }
        }
        if SYSTEM.iter().any(|s| p.starts_with(s)) || self.home.components().count() < 2 {
            return None;
        }
        let rest = p.strip_prefix(&self.home).ok()?;
        let hidden = rest.as_os_str().is_empty() || hidden_in(p, &self.home);
        (!hidden && !self.kept.iter().any(|k| p.starts_with(k))).then(|| (self.home.as_path(), rest.to_path_buf()))
    }
}

pub(crate) fn plain_words(p: &Path) -> bool {
    let bytes = p.as_os_str().as_bytes();
    bytes.starts_with(b"/") && !bytes.split(|b| *b == b'/').any(|s| s == b"." || s == b"..")
}

pub(crate) fn hidden_in(p: &Path, home: &Path) -> bool {
    p.strip_prefix(home).ok().and_then(|rest| rest.components().next()).is_some_and(|c| c.as_os_str().as_bytes().starts_with(b"."))
}

pub(crate) fn held(p: &Path, kind: fn(&std::fs::Metadata) -> bool) -> Option<OwnedFd> {
    let rest = p.strip_prefix("/").ok().filter(|_| plain_words(p))?;
    let file = std::fs::File::from(open_beneath(Path::new("/"), rest, libc::O_PATH)?);
    file.metadata().is_ok_and(|m| kind(&m)).then(|| file.into())
}

pub(crate) fn bind_words(fd: RawFd, dest: &Path, read_only: bool) -> [String; 3] {
    [if read_only { "--ro-bind-fd" } else { "--bind-fd" }.to_string(), fd.to_string(), dest.to_string_lossy().into_owned()]
}

pub(super) fn open_beneath(root: &Path, rest: &Path, flags: libc::c_int) -> Option<OwnedFd> {
    let dir = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_PATH | libc::O_DIRECTORY).open(root).ok()?;
    let name = CString::new(rest.as_os_str().as_bytes()).ok()?;
    // SAFETY: open_how is plain numbers; zero is "nothing asked" for each, and every field is set below.
    let mut how: libc::open_how = unsafe { std::mem::zeroed() };
    how.flags = (flags | libc::O_CLOEXEC | libc::O_NOFOLLOW) as u64;
    how.mode = if flags & libc::O_CREAT != 0 { 0o600 } else { 0 };
    how.resolve = libc::RESOLVE_BENEATH | libc::RESOLVE_NO_SYMLINKS | libc::RESOLVE_NO_MAGICLINKS;
    // SAFETY: openat2 reads the name and the open_how it is given, of the size given, and returns a new descriptor or -1.
    let fd = unsafe { libc::syscall(libc::SYS_openat2, dir.as_raw_fd(), name.as_ptr(), &how, std::mem::size_of::<libc::open_how>()) };
    // SAFETY: a descriptor openat2 has just returned is ours alone.
    (fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(fd as RawFd) })
}

fn plain_file(root: &Path, rest: &Path) -> Option<OwnedFd> {
    let fd = open_beneath(root, rest, libc::O_PATH)?;
    let file = std::fs::File::from(fd);
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return None;
    }
    let own = CString::new(format!("/proc/self/fd/{}", file.as_raw_fd())).ok()?;
    // SAFETY: access reads the name it is given; the name is this process's own open descriptor.
    (unsafe { libc::access(own.as_ptr(), libc::R_OK) } == 0).then(|| file.into())
}

fn to_make(box_home: &Path, rest: &Path) -> Option<usize> {
    let parts: Vec<Component> = rest.components().collect();
    let mut at = box_home.to_path_buf();
    for (i, c) in parts.iter().enumerate() {
        at.push(c);
        match std::fs::symlink_metadata(&at) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(parts.len() - i),
            Err(_) => return None,
            Ok(m) if (i + 1 == parts.len() && !m.is_file()) || (i + 1 < parts.len() && !m.is_dir()) => return None,
            Ok(_) => {}
        }
    }
    Some(0)
}

#[derive(Default)]
pub struct Handed {
    pub args: Vec<String>,
    fds: Vec<OwnedFd>,
    made: Vec<(usize, PathBuf)>,
    at: PathBuf,
    lock: Option<std::fs::File>,
    pub refused: usize,
}

pub fn for_box(allowed: &[String], given: &[String], places: &Places, at: &Path) -> Handed {
    match allowed.iter().any(|a| a == "files") {
        true => Handed::default(),
        false => hand_in(given, places, at),
    }
}

pub fn hand_in(given: &[String], places: &Places, at: &Path) -> Handed {
    let mut h = Handed { args: Vec::new(), fds: Vec::new(), made: Vec::new(), at: at.to_path_buf(), lock: lock(at, libc::LOCK_SH), refused: 0 };
    let box_home = at.join("home");
    let mut seen: Vec<PathBuf> = Vec::new();
    for p in given.iter().filter_map(|w| path_of(w)).take(MOST_FILES) {
        if seen.contains(&p) {
            continue;
        }
        seen.push(p.clone());
        let Some((root, rest)) = places.area(&p) else { h.refused += 1; continue };
        let made = match root == places.home {
            true => to_make(&box_home, &rest),
            false => Some(0),
        };
        let (Some(made), Some(fd)) = (made, plain_file(root, &rest)) else { h.refused += 1; continue };
        if made > 0 {
            h.made.push((made, rest));
        }
        h.bind(fd, &p, false);
    }
    if h.fds.is_empty() {
        h.lock = None;
    }
    h
}

impl Handed {
    pub(crate) fn bind(&mut self, fd: OwnedFd, dest: &Path, read_only: bool) {
        self.args.extend(bind_words(fd.as_raw_fd(), dest, read_only));
        self.fds.push(fd);
    }

    pub fn fds(&self) -> Vec<RawFd> {
        self.fds.iter().map(AsRawFd::as_raw_fd).collect()
    }
}

fn lock(at: &Path, how: libc::c_int) -> Option<std::fs::File> {
    let f = std::fs::OpenOptions::new().read(true).append(true).create(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(at.join(LOCK)).ok()?;
    // SAFETY: flock only takes or changes a lock on a descriptor of ours.
    (unsafe { libc::flock(f.as_raw_fd(), how) } == 0).then_some(f)
}

impl Drop for Handed {
    fn drop(&mut self) {
        let Some(held) = self.lock.take() else { return };
        let points = self.at.join(POINTS);
        let mut line = Vec::new();
        for (n, rest) in &self.made {
            line.extend_from_slice(format!("{n}\0").as_bytes());
            line.extend_from_slice(rest.as_os_str().as_bytes());
            line.push(0);
        }
        let f = std::fs::OpenOptions::new().append(true).create(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(&points);
        let _ = f.and_then(|mut f| f.write_all(&line));
        drop(held);
        let Some(_last) = lock(&self.at, libc::LOCK_EX | libc::LOCK_NB) else { return };
        let kept = std::fs::read(&points).unwrap_or_default();
        let mut words = kept.split(|b| *b == 0);
        let home = self.at.join("home");
        while let (Some(n), Some(rest)) = (words.next(), words.next()) {
            if let Some(n) = std::str::from_utf8(n).ok().and_then(|n| n.parse::<usize>().ok()) {
                take_away(&home, Path::new(std::ffi::OsStr::from_bytes(rest)), n);
            }
        }
        let _ = std::fs::remove_file(&points);
    }
}

fn take_away(box_home: &Path, rest: &Path, made: usize) {
    let mut at = rest.to_path_buf();
    for i in 0..made.min(rest.components().count()) {
        let (Some(up), Some(name)) = (at.parent(), at.file_name()) else { return };
        let Some(name) = CString::new(name.as_bytes()).ok() else { return };
        let dir = match up.as_os_str().is_empty() {
            true => std::fs::OpenOptions::new().read(true).custom_flags(libc::O_PATH | libc::O_DIRECTORY | libc::O_NOFOLLOW).open(box_home).ok().map(OwnedFd::from),
            false => open_beneath(box_home, up, libc::O_PATH | libc::O_DIRECTORY),
        };
        let Some(dir) = dir else { return };
        let gone = match i {
            0 => {
                // SAFETY: a stat is plain numbers, for which zero is a value.
                let mut st: libc::stat = unsafe { std::mem::zeroed() };
                // SAFETY: fstatat writes one stat into the one given, for a name in a folder of ours, not following a link.
                let plain = unsafe { libc::fstatat(dir.as_raw_fd(), name.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW) } == 0
                    && st.st_mode & libc::S_IFMT == libc::S_IFREG && st.st_size == 0;
                // SAFETY: unlinkat removes one name in a folder of ours.
                plain && (unsafe { libc::unlinkat(dir.as_raw_fd(), name.as_ptr(), 0) }) == 0
            }
            // SAFETY: as above; a folder that is not empty, or a link, is refused.
            _ => (unsafe { libc::unlinkat(dir.as_raw_fd(), name.as_ptr(), libc::AT_REMOVEDIR) }) == 0,
        };
        if !gone {
            return;
        }
        at = up.to_path_buf();
    }
}

#[cfg(test)]
pub(crate) fn inode(fd: RawFd) -> u64 {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(format!("/proc/self/fd/{fd}")).map(|m| m.ino()).unwrap_or(0)
}

#[cfg(test)]
pub(crate) fn bound_inode(args: &[String], dest: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt;
    let w = args.windows(3).find(|w| w[0].contains("bind") && Path::new(&w[2]) == dest).unwrap_or_else(|| panic!("{} not bound: {args:?}", dest.display()));
    match w[0].ends_with("-fd") {
        true => inode(w[1].parse().unwrap_or(-1)),
        false => std::fs::metadata(&w[1]).map(|m| m.ino()).unwrap_or(0),
    }
}

#[path = "opened_tests.rs"]
#[cfg(test)]
mod opened_tests;
