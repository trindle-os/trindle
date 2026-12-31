//! One-click backup of Claude.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Component, Path, PathBuf};

use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;

use crate::settings::ui::Cause;
use crate::toolkit::t;

const MAGIC: &[u8] = b"TRINDLE-CLAUDE-BACKUP 1\n";
const END: &[u8] = b"END-OF-TRINDLE-CLAUDE-BACKUP\n";
const MAX_FILE: u64 = 256 << 20;
const MAX_TOTAL: u64 = 2 << 30;
const MAX_ENTRIES: u32 = 500_000;
const MAX_PATH: usize = 1024;
const MAX_DEPTH: usize = 40;
const MAX_ROOTS: u16 = 64;
const FIXED_ROOTS: usize = 3;
const FOLDER_NAME: &str = "Claude backups";
const EXTENSION: &str = ".trindle-claude";
const ASIDE: &str = ".before-restore-";
const SKIP_DIRS: [&str; 2] = ["node_modules", "target"];
const LOGIN_KEYS: [&str; 4] = ["oauthAccount", "primaryApiKey", "apiKey", "customApiKeyResponses"];
const SERVER_SECRETS: [&str; 2] = ["env", "headers"];
const NOT_PROJECTS: [&str; 10] = ["/etc", "/proc", "/sys", "/dev", "/boot", "/root", "/run", "/usr", "/bin", "/var"];

const DIR_LABEL: &str = "dir";
const CONFIG_LABEL: &str = "config";
const JSON_LABEL: &str = "json";
const PROJECT_LABEL: &str = "project:";

pub struct Places {
    pub home: PathBuf,
    pub store: PathBuf,
    pub lock: PathBuf,
    pub folders: Vec<PathBuf>,
}

impl Places {
    pub fn new(root: &Path, home: &Path) -> Places {
        Places { home: home.to_path_buf(), store: home.join(FOLDER_NAME), lock: root.join("claude-backup.lock"), folders: folders(root) }
    }

    fn roots(&self) -> Vec<(String, PathBuf)> {
        let mut roots = vec![
            (DIR_LABEL.to_string(), self.home.join(".claude")),
            (CONFIG_LABEL.to_string(), self.home.join(".config/claude")),
            (JSON_LABEL.to_string(), self.home.clone()),
        ];
        let home = &self.home;
        roots.extend(self.folders.iter().filter(|f| still_listed(home, f)).map(|f| (format!("{PROJECT_LABEL}{}", f.display()), f.clone())));
        roots
    }

    fn target(&self, label: &str) -> Option<PathBuf> {
        self.roots().into_iter().find(|r| r.0 == label).map(|r| r.1)
    }
}

pub enum Fail {
    Running,
    Busy,
    Nothing,
    Bad,
    TooMuch,
    Folder,
    Io(io::Error),
}

impl Cause for Fail {
    fn words(&self, could_not: &str) -> String {
        match self {
            Fail::Running => t!("settings-ai-backup-running").to_string(),
            Fail::Busy => t!("settings-ai-backup-busy").to_string(),
            Fail::Nothing => t!("settings-ai-backup-nothing").to_string(),
            Fail::Bad => t!("settings-ai-backup-bad").to_string(),
            Fail::TooMuch => t!("settings-ai-backup-too-much").to_string(),
            Fail::Folder => t!("settings-ai-backup-folder").to_string(),
            Fail::Io(e) => e.words(could_not),
        }
    }
}

impl From<io::Error> for Fail {
    fn from(e: io::Error) -> Fail {
        Fail::Io(e)
    }
}

pub struct Done {
    pub files: u32,
    pub left_out: u32,
}

pub fn claude_running(proc: &Path) -> bool {
    let me = std::process::id().to_string();
    let Ok(dir) = fs::read_dir(proc) else { return true };
    let mine = fs::metadata(proc.join("self")).map(|m| m.uid()).ok();
    dir.flatten().any(|e| {
        let pid = e.file_name().to_string_lossy().into_owned();
        if pid == me || !pid.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        let path = e.path();
        if fs::metadata(&path).map(|m| m.uid()).ok() != mine {
            return false;
        }
        let comm = fs::read_to_string(path.join("comm")).unwrap_or_default();
        let cmd = fs::read(path.join("cmdline")).unwrap_or_default();
        let named = |s: &[u8]| Path::new(&*String::from_utf8_lossy(s)).file_name().is_some_and(|n| n == "claude");
        comm.trim() == "claude" || cmd.split(|b| *b == 0).take(2).any(named)
    })
}

pub struct Lock { _held: File }

impl Lock {
    pub fn take(path: &Path) -> Result<Lock, Fail> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let file = OpenOptions::new().create(true).truncate(false).write(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(path)?;
        // SAFETY: flock takes a descriptor this File owns and plain numbers.
        if unsafe { libc::flock(std::os::fd::AsRawFd::as_raw_fd(&file), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err(Fail::Busy);
        }
        Ok(Lock { _held: file })
    }
}

fn guard(places: &Places, proc: &Path) -> Result<Lock, Fail> {
    let lock = Lock::take(&places.lock)?;
    if claude_running(proc) {
        return Err(Fail::Running);
    }
    Ok(lock)
}

pub fn folders(root: &Path) -> Vec<PathBuf> {
    let text = fs::read_to_string(root.join("claude-folders")).unwrap_or_default();
    text.lines().map(PathBuf::from)
        .filter(|p| p.is_absolute() && !p.components().any(|c| c == Component::ParentDir) && p.to_str().is_some_and(|s| s.len() + PROJECT_LABEL.len() <= MAX_PATH))
        .take(MAX_ROOTS as usize - FIXED_ROOTS).collect()
}

fn write_folders(root: &Path, list: &[PathBuf]) -> io::Result<()> {
    fs::create_dir_all(root)?;
    let text: String = list.iter().flat_map(|p| [p.display().to_string(), "\n".into()]).collect();
    let part = root.join("claude-folders.part");
    fs::write(&part, text)?;
    fs::rename(part, root.join("claude-folders"))
}

pub fn folder_ok(home: &Path, path: &Path) -> Option<PathBuf> {
    let real = fs::canonicalize(path).ok()?;
    (real.is_dir() && plain_place(home, &real)).then_some(real)
}

fn plain_place(home: &Path, real: &Path) -> bool {
    let home = fs::canonicalize(home).unwrap_or_else(|_| home.to_path_buf());
    if real.components().count() < 3 || home.starts_with(real) || NOT_PROJECTS.iter().any(|p| real.starts_with(p)) {
        return false;
    }
    let inside = real.strip_prefix(&home).unwrap_or(real);
    let hidden = inside.components().any(|c| c.as_os_str().to_string_lossy().starts_with('.'));
    !hidden && real != home.join(FOLDER_NAME)
}

fn still_listed(home: &Path, path: &Path) -> bool {
    path.ancestors().find(|a| fs::symlink_metadata(a).is_ok())
        .is_some_and(|up| up.is_dir() && fs::canonicalize(up).is_ok_and(|c| c == up) && plain_place(home, path))
}

pub fn add_folder(root: &Path, home: &Path, path: &Path) -> Result<(), Fail> {
    let real = folder_ok(home, path).ok_or(Fail::Folder)?;
    let mut list = folders(root);
    if !list.contains(&real) {
        if list.len() >= MAX_ROOTS as usize - FIXED_ROOTS {
            return Err(Fail::TooMuch);
        }
        list.push(real);
    }
    Ok(write_folders(root, &list)?)
}

pub fn drop_folder(root: &Path, path: &Path) -> io::Result<()> {
    let list: Vec<PathBuf> = folders(root).into_iter().filter(|p| p != path).collect();
    write_folders(root, &list)
}

fn is_login_file(name: &str) -> bool {
    let low = name.to_lowercase();
    [".credentials.json", "credentials.json", "auth.json", ".env", "id_rsa", "id_ed25519", "id_ecdsa"].contains(&low.as_str())
        || low.starts_with(".env.")
        || [".pem", ".key", ".p12"].iter().any(|e| low.ends_with(e))
}

fn is_secret_file(name: &str, rel: &str) -> bool {
    let low = name.to_lowercase();
    low == "settings.local.json" || low.starts_with("secrets.") || low.ends_with(".token") || rel == ".git/config" || rel.ends_with("/.git/config")
}

fn without_server_secrets(servers: Option<&mut serde_json::Value>) {
    for server in servers.and_then(|s| s.as_object_mut()).into_iter().flat_map(|m| m.values_mut()) {
        if let Some(map) = server.as_object_mut() {
            for key in SERVER_SECRETS {
                map.remove(key);
            }
        }
    }
}

fn without_logins(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let map = value.as_object_mut()?;
    for key in LOGIN_KEYS {
        map.remove(key);
    }
    without_server_secrets(map.get_mut("mcpServers"));
    for project in map.get_mut("projects").and_then(|p| p.as_object_mut()).into_iter().flat_map(|m| m.values_mut()) {
        without_server_secrets(project.get_mut("mcpServers"));
    }
    serde_json::to_vec(&value).ok()
}

fn with_live_logins(saved: &[u8], live: &Path) -> Result<Vec<u8>, Fail> {
    let mut value: serde_json::Value = serde_json::from_slice(saved).map_err(|_| Fail::Bad)?;
    let map = value.as_object_mut().ok_or(Fail::Bad)?;
    let kept = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(live).ok().filter(|f| f.metadata().is_ok_and(|m| m.is_file()))
        .and_then(|f| {
            let mut raw = Vec::new();
            f.take(MAX_FILE).read_to_end(&mut raw).ok()?;
            serde_json::from_slice::<serde_json::Value>(&raw).ok()
        });
    for key in LOGIN_KEYS {
        if let Some(v) = kept.as_ref().and_then(|k| k.get(key)) {
            map.insert(key.to_string(), v.clone());
        }
    }
    serde_json::to_vec(&value).map_err(|_| Fail::Bad)
}

struct Writer<W: Write> {
    out: W,
    total: u64,
    files: u32,
    left_out: u32,
    entries: u32,
}

impl<W: Write> Writer<W> {
    fn head(&mut self, kind: u8, root: u16, rel: &str, size: u64, mode: u32) -> Result<(), Fail> {
        self.entries += 1;
        if self.entries > MAX_ENTRIES {
            return Err(Fail::TooMuch);
        }
        self.out.write_all(&[kind])?;
        self.out.write_all(&root.to_le_bytes())?;
        self.out.write_all(&(rel.len() as u16).to_le_bytes())?;
        self.out.write_all(rel.as_bytes())?;
        self.out.write_all(&size.to_le_bytes())?;
        self.out.write_all(&mode.to_le_bytes())?;
        Ok(())
    }

    fn put_file(&mut self, root: u16, path: &Path, rel: &str, json: bool) -> Result<(), Fail> {
        let mut file = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path)?;
        let meta = file.metadata()?;
        if !meta.is_file() {
            return Ok(());
        }
        let mode = meta.mode() & 0o777;
        let (size, data) = if json {
            let mut raw = Vec::new();
            (&mut file).take(MAX_FILE + 1).read_to_end(&mut raw)?;
            match without_logins(&raw).filter(|d| d.len() as u64 <= MAX_FILE) {
                Some(d) => (d.len() as u64, Some(d)),
                None => return Ok(()),
            }
        } else {
            (meta.len(), None)
        };
        if size > MAX_FILE {
            self.left_out += 1;
            return Ok(());
        }
        if self.total + size > MAX_TOTAL {
            self.left_out += 1;
            return Ok(());
        }
        self.total += size;
        self.head(1, root, rel, size, mode)?;
        match data {
            Some(d) => self.out.write_all(&d)?,
            None => {
                let copied = io::copy(&mut file.take(size), &mut self.out)?;
                if copied != size {
                    return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "changed while saving").into());
                }
            }
        }
        self.files += 1;
        Ok(())
    }

    fn walk(&mut self, root: u16, base: &Path, rel: &str, depth: usize) -> Result<(), Fail> {
        if depth > MAX_DEPTH {
            return Ok(());
        }
        let Ok(dir) = fs::read_dir(base.join(rel)) else { return Ok(()) };
        let mut names: Vec<String> = dir.flatten().filter_map(|e| e.file_name().into_string().ok()).collect();
        names.sort();
        for name in names {
            let child = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
            if child.len() > MAX_PATH || self.entries >= MAX_ENTRIES {
                self.left_out += 1;
                continue;
            }
            let Ok(meta) = fs::symlink_metadata(base.join(&child)) else { continue };
            if meta.is_dir() && !SKIP_DIRS.contains(&name.as_str()) {
                self.head(2, root, &child, 0, 0o700)?;
                self.walk(root, base, &child, depth + 1)?;
            } else if meta.is_file() && !is_login_file(&name) && !is_secret_file(&name, &child) && !name.contains(ASIDE) {
                self.put_file(root, &base.join(&child), &child, false)?;
            }
        }
        Ok(())
    }

    fn put_home_files(&mut self, root: u16, home: &Path) -> Result<(), Fail> {
        let Ok(dir) = fs::read_dir(home) else { return Ok(()) };
        let mut names: Vec<String> = dir.flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.starts_with(".claude.json")).collect();
        names.sort();
        for name in names {
            self.put_file(root, &home.join(&name), &name, true)?;
        }
        Ok(())
    }
}

fn stamp(secs: i64) -> String {
    let (y, m, d) = crate::common::clock::civil(secs.div_euclid(86_400));
    let day = secs.rem_euclid(86_400);
    format!("{y:04}-{m:02}-{d:02}-{:02}{:02}{:02}", day / 3600, day % 3600 / 60, day % 60)
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

fn put_header<W: Write>(out: &mut W, roots: &[(String, PathBuf)]) -> io::Result<()> {
    out.write_all(MAGIC)?;
    out.write_all(&(roots.len() as u16).to_le_bytes())?;
    for (label, _) in roots {
        out.write_all(&(label.len() as u16).to_le_bytes())?;
        out.write_all(label.as_bytes())?;
    }
    Ok(())
}

fn fill<W: Write>(places: &Places, out: W) -> Result<(W, Done), Fail> {
    let roots = places.roots();
    let mut w = Writer { out, total: 0, files: 0, left_out: 0, entries: 0 };
    put_header(&mut w.out, &roots)?;
    for (i, (label, base)) in roots.iter().enumerate() {
        let i = i as u16;
        if label == JSON_LABEL {
            w.put_home_files(i, base)?;
        } else if base.is_dir() {
            w.walk(i, base, "", 0)?;
        }
    }
    if w.files == 0 {
        return Err(Fail::Nothing);
    }
    w.out.write_all(&[0])?;
    w.out.write_all(END)?;
    Ok((w.out, Done { files: w.files, left_out: w.left_out }))
}

fn write_part(places: &Places, part: &Path) -> Result<Done, Fail> {
    let file = OpenOptions::new().write(true).create_new(true).mode(0o600).open(part)?;
    let (gz, done) = fill(places, GzEncoder::new(BufWriter::new(file), Compression::default()))?;
    gz.finish()?.into_inner().map_err(io::IntoInnerError::into_error)?.sync_all()?;
    Ok(done)
}

pub fn save(places: &Places, proc: &Path) -> Result<Done, Fail> {
    let _lock = guard(places, proc)?;
    fs::DirBuilder::new().recursive(true).mode(0o700).create(&places.store)?;
    let part = places.store.join(".saving.part");
    let _ = fs::remove_file(&part);
    let done = write_part(places, &part);
    let name = format!("claude-{}", stamp(now()));
    let placed = done.and_then(|d| {
        let target = (0u32..1000)
            .map(|n| places.store.join(if n == 0 { format!("{name}{EXTENSION}") } else { format!("{name}-{n}{EXTENSION}") }))
            .find(|p| fs::symlink_metadata(p).is_err())
            .ok_or(Fail::Bad)?;
        fs::rename(&part, target)?;
        Ok(d)
    });
    if placed.is_err() {
        let _ = fs::remove_file(&part);
    }
    placed
}

struct Entry {
    base: Option<PathBuf>,
    kind: u8,
    rel: PathBuf,
    size: u64,
    mode: u32,
    json: bool,
}

fn number<R: Read, const N: usize>(r: &mut R) -> Result<[u8; N], Fail> {
    let mut b = [0u8; N];
    r.read_exact(&mut b).map_err(|_| Fail::Bad)?;
    Ok(b)
}

fn text<R: Read>(r: &mut R, max: usize) -> Result<String, Fail> {
    let n = u16::from_le_bytes(number(r)?) as usize;
    if n > max {
        return Err(Fail::Bad);
    }
    let mut b = vec![0u8; n];
    r.read_exact(&mut b).map_err(|_| Fail::Bad)?;
    String::from_utf8(b).map_err(|_| Fail::Bad)
}

fn clean(rel: &str) -> Option<PathBuf> {
    let p = Path::new(rel);
    let plain = !rel.is_empty() && !rel.contains(['\0', '\\']) && rel.split('/').all(|n| !n.is_empty()) && p.components().count() <= MAX_DEPTH + 1
        && p.components().all(|c| matches!(c, Component::Normal(_)));
    plain.then(|| p.to_path_buf())
}

fn each(file: &Path, places: &Places, mut f: impl FnMut(&Entry, &mut dyn Read) -> Result<(), Fail>) -> Result<Done, Fail> {
    let file = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW).open(file)?;
    if !file.metadata()?.is_file() {
        return Err(Fail::Bad);
    }
    let mut r = GzDecoder::new(BufReader::new(file));
    if number::<_, { MAGIC.len() }>(&mut r)?[..] != *MAGIC {
        return Err(Fail::Bad);
    }
    let n = u16::from_le_bytes(number(&mut r)?);
    if n > MAX_ROOTS {
        return Err(Fail::Bad);
    }
    let labels = (0..n).map(|_| text(&mut r, MAX_PATH)).collect::<Result<Vec<_>, _>>()?;
    let (mut total, mut count, mut done) = (0u64, 0u32, Done { files: 0, left_out: 0 });
    loop {
        let kind = number::<_, 1>(&mut r)?[0];
        if kind == 0 {
            if number::<_, { END.len() }>(&mut r)?[..] != *END {
                return Err(Fail::Bad);
            }
            return if r.read(&mut [0u8; 1]).map_err(|_| Fail::Bad)? == 0 { Ok(done) } else { Err(Fail::Bad) };
        }
        count += 1;
        let root = u16::from_le_bytes(number(&mut r)?) as usize;
        let rel = text(&mut r, MAX_PATH)?;
        let (size, mode) = (u64::from_le_bytes(number(&mut r)?), u32::from_le_bytes(number(&mut r)?));
        let label = labels.get(root).ok_or(Fail::Bad)?;
        let rel = clean(&rel).ok_or(Fail::Bad)?;
        let json = label == JSON_LABEL;
        let login = rel.file_name().is_some_and(|n| is_login_file(&n.to_string_lossy()));
        let name_ok = !login && (!json || (rel.components().count() == 1 && rel.to_string_lossy().starts_with(".claude.json")));
        let sized = if kind == 1 { size <= MAX_FILE } else { kind == 2 && size == 0 };
        total += size;
        if count > MAX_ENTRIES || total > MAX_TOTAL || !sized || !name_ok || (json && kind != 1) {
            return Err(Fail::Bad);
        }
        let entry = Entry { base: places.target(label), kind, rel, size, mode, json };
        let mut data = (&mut r).take(size);
        f(&entry, &mut data)?;
        let left = data.limit();
        if left > 0 && io::copy(&mut data, &mut io::sink())? != left {
            return Err(Fail::Bad);
        }
        if entry.base.is_none() {
            done.left_out += u32::from(kind == 1);
        } else {
            done.files += u32::from(kind == 1);
        }
    }
}

fn make_parents(base: &Path, rel: &Path, mode: u32) -> Result<PathBuf, Fail> {
    fs::DirBuilder::new().recursive(true).mode(mode).create(base)?;
    let mut at = base.to_path_buf();
    let parts: Vec<_> = rel.components().collect();
    for part in &parts[..parts.len().saturating_sub(1)] {
        at.push(part);
        match fs::symlink_metadata(&at) {
            Ok(m) if m.is_dir() => {}
            Ok(_) => return Err(Fail::Bad),
            Err(_) => fs::DirBuilder::new().mode(mode).create(&at)?,
        }
    }
    Ok(at.join(parts.last().ok_or(Fail::Bad)?))
}

fn same(a: &Path, b: &Path) -> io::Result<bool> {
    if fs::metadata(a)?.len() != fs::metadata(b)?.len() {
        return Ok(false);
    }
    let (mut x, mut y) = (BufReader::new(File::open(a)?), BufReader::new(File::open(b)?));
    let (mut p, mut q) = ([0u8; 65536], [0u8; 65536]);
    loop {
        let n = x.read(&mut p)?;
        if n == 0 {
            return Ok(true);
        }
        y.read_exact(&mut q[..n])?;
        if p[..n] != q[..n] {
            return Ok(false);
        }
    }
}

fn put_back(target: &Path, (size, mode): (u64, u32), data: &mut dyn Read, at: &str) -> Result<(), Fail> {
    let dir = target.parent().ok_or(Fail::Bad)?;
    let part = dir.join(".restoring.part");
    let _ = fs::remove_file(&part);
    let mut out = OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(&part)?;
    let wrote = io::copy(data, &mut out).and_then(|n| out.sync_all().map(|()| n));
    if wrote.as_ref().ok() != Some(&size) {
        let _ = fs::remove_file(&part);
        return Err(wrote.map_err(Fail::from).err().unwrap_or(Fail::Bad));
    }
    let _ = fs::set_permissions(&part, fs::Permissions::from_mode(mode & 0o777));
    match fs::symlink_metadata(target) {
        Err(_) => {}
        Ok(m) if m.is_file() => {
            if same(&part, target)? {
                let _ = fs::remove_file(&part);
                return Ok(());
            }
            let name = target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let aside = (0u32..1000).map(|n| dir.join(format!("{name}{ASIDE}{at}{}", if n == 0 { String::new() } else { format!("-{n}") })))
                .find(|p| fs::symlink_metadata(p).is_err()).ok_or(Fail::Bad)?;
            fs::rename(target, aside)?;
        }
        Ok(_) => {
            let _ = fs::remove_file(&part);
            return Err(Fail::Bad);
        }
    }
    Ok(fs::rename(&part, target)?)
}

pub fn restore(places: &Places, proc: &Path) -> Result<Done, Fail> {
    let _lock = guard(places, proc)?;
    let file = newest(&places.store).ok_or(Fail::Nothing)?;
    each(&file, places, |_, _| Ok(()))?;
    let at = stamp(now());
    each(&file, places, |entry, data| {
        let Some(base) = &entry.base else { return Ok(()) };
        let mode = if entry.json || base.ends_with(".claude") || base.ends_with(".config/claude") { 0o700 } else { 0o755 };
        let target = make_parents(base, &entry.rel, mode)?;
        if entry.kind == 2 {
            return match fs::symlink_metadata(&target) {
                Ok(m) if m.is_dir() => Ok(()),
                Ok(_) => Err(Fail::Bad),
                Err(_) => Ok(fs::DirBuilder::new().mode(mode).create(&target)?),
            };
        }
        if entry.json {
            let mut saved = Vec::new();
            data.read_to_end(&mut saved)?;
            let merged = with_live_logins(&saved, &target)?;
            return put_back(&target, (merged.len() as u64, entry.mode), &mut merged.as_slice(), &at);
        }
        put_back(&target, (entry.size, entry.mode), data, &at)
    })
}

pub fn newest(store: &Path) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(store).ok()?.flatten().map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| { let n = n.to_string_lossy(); n.starts_with("claude-") && n.ends_with(EXTENSION) }))
        .filter(|p| fs::symlink_metadata(p).is_ok_and(|m| m.is_file())).collect();
    found.sort();
    found.pop()
}

#[cfg(test)]
mod tests;
