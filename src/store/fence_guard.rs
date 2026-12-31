//! The files in a shared folder that the person's own programs run or obey, which a fenced program may read and not change.

use std::collections::{BTreeMap, VecDeque};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use super::boxed::opened::held;
use super::fence::Share;

const BESIDE: [&str; 2] = [".envrc", ".vscode"];
const MOST_FOLDERS: usize = 20_000;
const DEEPEST: usize = 10;
const MOST_BOUND: usize = 700;
const MOST_SETTINGS: u64 = 1 << 20;
const ITSELF: &str = ".\n";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Missing {
    Skip,
    Folder,
    File(&'static str),
}

#[derive(Default, Debug)]
pub struct Found {
    pub bound: BTreeMap<PathBuf, bool>,
    make: Vec<(PathBuf, Missing)>,
}

struct Look<'a> {
    shares: &'a [Share],
    home: &'a Path,
    everywhere: Vec<PathBuf>,
    found: Found,
}

pub fn find(shares: &[Share], home: &Path) -> Found {
    let own = [home.join(".gitconfig"), home.join(".config/git/config")];
    let everywhere = own.iter().flat_map(|f| named(&settings(f), home).hooks).filter(|h| h.is_relative()).collect();
    let mut look = Look { shares, home, everywhere, found: Found::default() };
    for share in shares.iter().filter(|s| !s.read_only) {
        for name in BESIDE {
            look.guard(&share.path.join(name), Missing::Folder);
        }
        look.walk(&share.path);
    }
    let mut found = look.found;
    let read_only: Vec<PathBuf> = found.bound.iter().filter(|(_, ro)| **ro).map(|(p, _)| p.clone()).collect();
    found.bound.retain(|p, _| !p.ancestors().skip(1).any(|a| read_only.binary_search_by(|r| r.as_path().cmp(a)).is_ok()));
    found
}

impl Look<'_> {
    fn walk(&mut self, top: &Path) {
        let mut next = VecDeque::from([(top.to_path_buf(), 0)]);
        let mut looked = 0;
        while let Some((dir, depth)) = next.pop_front() {
            looked += 1;
            if looked > MOST_FOLDERS || self.found.bound.len() >= MOST_BOUND {
                return;
            }
            for (path, kind) in entries(&dir) {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
                match name {
                    ".git" => self.repository(&dir, &path, kind.is_dir()),
                    n if BESIDE.contains(&n) => self.guard(&path, Missing::Skip),
                    "node_modules" => {}
                    _ if !kind.is_dir() || self.shares.iter().any(|s| s.path == path) => {}
                    _ if is_git_folder(&path) => self.git_folder(&path, None),
                    _ if depth < DEEPEST => next.push_back((path, depth + 1)),
                    _ => {}
                }
            }
        }
    }

    fn repository(&mut self, top: &Path, git: &Path, is_dir: bool) {
        for name in BESIDE {
            self.guard(&top.join(name), Missing::Folder);
        }
        for hooks in self.everywhere.clone() {
            self.guard(&top.join(hooks), Missing::Skip);
        }
        if is_dir {
            self.git_folder(git, Some(top));
        } else {
            self.guard(git, Missing::Skip);
        }
    }

    fn git_folder(&mut self, git: &Path, top: Option<&Path>) {
        let config = git.join("config");
        let text = settings(&config);
        self.guard(&config, Missing::Skip);
        self.guard(&git.join("hooks"), Missing::Folder);
        self.guard(&git.join("commondir"), Missing::File(ITSELF));
        let per_worktree = if text.to_ascii_lowercase().contains("worktreeconfig") { Missing::File("") } else { Missing::Skip };
        self.guard(&git.join("config.worktree"), per_worktree);
        let names = named(&text, self.home);
        for hooks in names.hooks {
            let hooks = if hooks.ends_with("_") { hooks.parent().map(Path::to_path_buf).unwrap_or(hooks) } else { hooks };
            let at = top.unwrap_or(git).join(hooks);
            if !plain(&at).is_some_and(|at| git.starts_with(at)) {
                self.guard(&at, Missing::Folder);
            }
        }
        for more in names.included {
            self.guard(&git.join(more), Missing::File(""));
        }
        for (tree, _) in entries(&git.join("worktrees")).into_iter().filter(|(_, k)| k.is_dir()) {
            self.guard(&tree.join("commondir"), Missing::Skip);
            self.guard(&tree.join("config.worktree"), per_worktree);
        }
        self.submodules(&git.join("modules"), 0);
    }

    fn submodules(&mut self, dir: &Path, depth: usize) {
        for (path, _) in entries(dir).into_iter().filter(|(_, k)| k.is_dir()) {
            if is_git_folder(&path) {
                self.git_folder(&path, None);
            } else if depth < DEEPEST {
                self.submodules(&path, depth + 1);
            }
        }
    }

    fn guard(&mut self, path: &Path, missing: Missing) {
        let Some(path) = plain(path) else { return };
        let (path, missing) = match std::fs::symlink_metadata(&path) {
            Ok(m) if m.file_type().is_symlink() => match std::fs::canonicalize(&path) {
                Ok(real) => (real, Missing::Skip),
                Err(_) => return,
            },
            Ok(_) => (path, Missing::Skip),
            Err(_) if missing == Missing::Skip => return,
            Err(_) => (path, missing),
        };
        let Some(share) = self.shares.iter().filter(|s| path.starts_with(&s.path)).max_by_key(|s| s.path.components().count()) else { return };
        if share.read_only || path == share.path || self.found.bound.len() >= MOST_BOUND {
            return;
        }
        for on_the_way in path.ancestors().skip(1).take_while(|a| *a != share.path) {
            self.found.bound.entry(on_the_way.to_path_buf()).or_insert(false);
        }
        if missing != Missing::Skip {
            self.found.make.push((path.clone(), missing));
        }
        self.found.bound.insert(path, true);
    }
}

fn entries(dir: &Path) -> Vec<(PathBuf, std::fs::FileType)> {
    std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| Some((e.path(), e.file_type().ok()?))).collect()
}

fn is_git_folder(p: &Path) -> bool {
    p.join("HEAD").is_file() && p.join("objects").is_dir() && p.join("refs").is_dir()
}

fn plain(p: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => out.pop().then_some(())?,
            std::path::Component::CurDir => {}
            c => out.push(c),
        }
    }
    Some(out)
}

fn settings(file: &Path) -> String {
    let mut bytes = Vec::new();
    if let Ok(f) = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(file) {
        let _ = f.take(MOST_SETTINGS).read_to_end(&mut bytes);
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

#[derive(Default)]
struct Named {
    hooks: Vec<PathBuf>,
    included: Vec<PathBuf>,
}

fn named(text: &str, home: &Path) -> Named {
    let mut out = Named::default();
    let mut section = String::new();
    for line in text.lines().map(str::trim) {
        let mut line = line;
        if let Some((head, rest)) = line.strip_prefix('[').and_then(|l| l.split_once(']')) {
            section = head.split([' ', '\t', '"', '.']).next().unwrap_or_default().to_ascii_lowercase();
            line = rest.trim();
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let value = value.trim().trim_matches('"');
        let value = value.strip_prefix("~/").map_or_else(|| PathBuf::from(value), |under| home.join(under));
        match (section.as_str(), key.trim().to_ascii_lowercase().as_str()) {
            ("core", "hookspath") => out.hooks.push(value),
            ("include" | "includeif", "path") => out.included.push(value),
            _ => {}
        }
    }
    out
}

pub struct StandIns {
    list: File,
}

impl StandIns {
    pub fn make(root: &Path, found: &Found) -> std::io::Result<StandIns> {
        let mut list = std::fs::OpenOptions::new().read(true).append(true).create(true).mode(0o600)
            .custom_flags(libc::O_NOFOLLOW).open(root.join("stand-ins"))?;
        lock(&list, libc::LOCK_SH)?;
        for (path, what) in &found.make {
            let Some((dir, name)) = path.parent().zip(path.file_name()) else { continue };
            let Some(dir) = held(dir, std::fs::Metadata::is_dir) else { continue };
            let at = Path::new("/proc/self/fd").join(dir.as_raw_fd().to_string()).join(name);
            let made = match what {
                Missing::Skip => continue,
                Missing::Folder => std::fs::create_dir(&at),
                Missing::File(text) => std::fs::OpenOptions::new().write(true).create_new(true).open(&at).and_then(|mut f| f.write_all(text.as_bytes())),
            };
            if made.is_ok() {
                list.write_all(format!("{}\n", path.display()).as_bytes())?;
            }
        }
        Ok(StandIns { list })
    }
}

impl Drop for StandIns {
    fn drop(&mut self) {
        if lock(&self.list, libc::LOCK_EX | libc::LOCK_NB).is_err() {
            return;
        }
        let mut text = String::new();
        if self.list.seek(SeekFrom::Start(0)).and_then(|_| (&self.list).take(MOST_SETTINGS).read_to_string(&mut text)).is_err() {
            return;
        }
        for path in text.lines().map(Path::new) {
            let Some((dir, name)) = path.parent().zip(path.file_name()) else { continue };
            let Some(dir) = held(dir, std::fs::Metadata::is_dir) else { continue };
            let at = Path::new("/proc/self/fd").join(dir.as_raw_fd().to_string()).join(name);
            match std::fs::symlink_metadata(&at) {
                Ok(m) if m.is_dir() => drop(std::fs::remove_dir(&at)),
                Ok(m) if m.is_file() && ["", ITSELF].contains(&settings(&at).as_str()) => drop(std::fs::remove_file(&at)),
                _ => {}
            }
        }
        let _ = self.list.set_len(0);
    }
}

fn lock(f: &File, how: libc::c_int) -> std::io::Result<()> {
    // SAFETY: flock on a file held open here.
    if unsafe { libc::flock(f.as_raw_fd(), how) } == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
}

#[cfg(test)]
mod tests;
