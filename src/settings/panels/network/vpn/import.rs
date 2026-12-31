//! Taking a VPN file in.

use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::common::run::on_thread;
use super::{kind_of, Kind, Refused, MAX_FILE};

const MAX_REFS: usize = 8;
const FILE_DIRECTIVES: &[&str] = &["ca", "cert", "key", "tls-auth", "tls-crypt", "tls-crypt-v2", "pkcs12", "extra-certs"];

pub(super) type Said = (bool, String, String);

struct Places {
    runtime: Option<PathBuf>,
    keep: PathBuf,
    user: String,
}

impl Places {
    fn here() -> Places {
        let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute())
            .unwrap_or_else(|| crate::common::files::home().join(".local/share"));
        Places { runtime: std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute()),
                 keep: data.join("trindle/vpn"), user: my_name() }
    }
}

fn my_uid() -> u32 {
    // SAFETY: getuid cannot fail.
    unsafe { libc::getuid() }
}

fn my_name() -> String {
    // SAFETY: getpwuid returns null or an entry that is copied at once.
    unsafe {
        let p = libc::getpwuid(libc::getuid());
        if p.is_null() { String::new() } else { std::ffi::CStr::from_ptr((*p).pw_name).to_string_lossy().into_owned() }
    }
}

fn open_plain(path: &Path) -> Result<Vec<u8>, Refused> {
    let mut file = std::fs::OpenOptions::new().read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path).map_err(|e| {
            if e.raw_os_error() == Some(libc::ELOOP) { Refused::NotPlain } else { Refused::Unreadable }
        })?;
    let meta = file.metadata().map_err(|_| Refused::Unreadable)?;
    if !meta.is_file() {
        return Err(Refused::NotPlain);
    }
    if meta.len() > MAX_FILE {
        return Err(Refused::TooBig);
    }
    let mut bytes = Vec::new();
    (&mut file).take(MAX_FILE + 1).read_to_end(&mut bytes).map_err(|_| Refused::Unreadable)?;
    if bytes.len() as u64 > MAX_FILE {
        return Err(Refused::TooBig);
    }
    Ok(bytes)
}

fn read_plain(path: &Path) -> Result<(Kind, String, Vec<u8>), Refused> {
    let name = path.file_name().ok_or(Refused::Name)?;
    let kind = kind_of(name).ok_or(Refused::Name)?;
    let bytes = open_plain(path)?;
    if bytes.contains(&0) || std::str::from_utf8(&bytes).is_err() {
        return Err(Refused::NotText);
    }
    let stem = Path::new(name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    Ok((kind, stem, bytes))
}

fn connection_name(stem: &str, kind: Kind) -> String {
    let keep = |c: &char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
    let mut name: String = stem.chars().map(|c| if keep(&c) { c } else { '_' }).collect();
    name.truncate(if kind == Kind::WireGuard { 15 } else { 40 });
    let name = name.trim_matches('.').to_string();
    if name.is_empty() { "vpn".into() } else { name }
}

fn first_word(rest: &str) -> Option<String> {
    let rest = rest.trim_start();
    match rest.chars().next()? {
        q @ ('"' | '\'') => rest[1..].split(q).next().map(String::from),
        _ => rest.split_whitespace().next().map(String::from),
    }
}

fn references(text: &str) -> Result<Vec<String>, Refused> {
    let mut found: Vec<String> = Vec::new();
    let mut inside: Option<String> = None;
    for line in text.lines().map(str::trim) {
        if let Some(tag) = &inside {
            if line == format!("</{tag}>") {
                inside = None;
            }
            continue;
        }
        if let Some(tag) = line.strip_prefix('<').and_then(|l| l.strip_suffix('>')).filter(|t| !t.starts_with('/')) {
            inside = Some(tag.to_string());
            continue;
        }
        let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        if names_other_file(word, rest) {
            return Err(Refused::Unsupported);
        }
        if !FILE_DIRECTIVES.contains(&word) {
            continue;
        }
        let Some(name) = first_word(rest).filter(|n| !n.to_ascii_lowercase().contains("[inline]")) else { continue };
        if !same_folder(&name) {
            return Err(Refused::Outside);
        }
        if !found.contains(&name) {
            found.push(name);
        }
    }
    if found.len() > MAX_REFS { Err(Refused::TooBig) } else { Ok(found) }
}

fn names_other_file(word: &str, rest: &str) -> bool {
    let named = |w: Option<String>| w.is_some_and(|w| !w.to_ascii_lowercase().contains("[inline]"));
    match word {
        "secret" | "crl-verify" | "auth-user-pass" | "askpass" | "http-proxy-user-pass" => named(first_word(rest)),
        "http-proxy" => named(rest.split_whitespace().nth(2).filter(|w| !matches!(*w, "auto" | "auto-nct")).map(String::from)),
        _ => false,
    }
}

fn same_folder(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\']) && !name.chars().any(char::is_control)
}

fn private_folder(root: &Path) -> std::io::Result<PathBuf> {
    private_folder_as(root, my_uid())
}

fn private_folder_as(root: &Path, uid: u32) -> std::io::Result<PathBuf> {
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(root)?;
    let held = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_DIRECTORY).open(root)?;
    if held.metadata()?.uid() != uid {
        return Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied));
    }
    held.set_permissions(std::fs::Permissions::from_mode(0o700))?;
    for n in 0..10_000u32 {
        let dir = root.join(format!("import-{n}"));
        match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists))
}

fn stage(root: &Path, files: &[(String, Vec<u8>)]) -> std::io::Result<PathBuf> {
    let dir = private_folder(root)?;
    let written = files.iter().try_for_each(|(name, bytes)| {
        std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(dir.join(name)).and_then(|mut f| f.write_all(bytes))
    });
    match written {
        Ok(()) => Ok(dir),
        Err(e) => {
            let _ = std::fs::remove_dir_all(&dir);
            Err(e)
        }
    }
}

fn import_argv(kind: Kind, path: &Path) -> Vec<String> {
    let kind = if kind == Kind::WireGuard { super::WIRE } else { "openvpn" };
    ["nmcli", "connection", "import", "type", kind, "file"].iter().map(|s| s.to_string())
        .chain([path.to_string_lossy().to_string()]).collect()
}

fn new_uuid(said: &str) -> Option<String> {
    said.split(|c: char| !(c.is_ascii_hexdigit() || c == '-')).find(|w| super::valid_uuid(w)).map(String::from)
}

fn gather(path: &Path) -> Result<(Kind, Vec<(String, Vec<u8>)>), Refused> {
    let (kind, stem, bytes) = read_plain(path)?;
    let named = if kind == Kind::OpenVpn { references(&String::from_utf8_lossy(&bytes))? } else { Vec::new() };
    let folder = path.parent().ok_or(Refused::Name)?;
    let ext = if kind == Kind::WireGuard { "conf" } else { "ovpn" };
    let mut main = format!("{}.{ext}", connection_name(&stem, kind));
    while named.contains(&main) {
        main.insert(0, '_');
    }
    let mut files = vec![(main, bytes)];
    for name in named {
        let bytes = open_plain(&folder.join(&name))?;
        files.push((name, bytes));
    }
    Ok((kind, files))
}

fn import_file(path: &Path, places: &Places, nmcli: &dyn Fn(&[String]) -> Said) -> Result<(), Refused> {
    let (kind, files) = gather(path)?;
    let lasting = files.len() > 1;
    let root = if lasting { Some(places.keep.clone()) } else { places.runtime.clone() };
    let dir = stage(&root.ok_or(Refused::Unreadable)?, &files).map_err(|_| Refused::Unreadable)?;
    let (ok, out, err) = nmcli(&import_argv(kind, &dir.join(&files[0].0)));
    let result = match (ok, err.to_lowercase().contains("plugin")) {
        (true, _) => own(new_uuid(&out), places, nmcli),
        (false, true) => Err(Refused::NoOpenVpn),
        (false, false) => Err(Refused::Failed),
    };
    if !lasting || result.is_err() {
        let _ = std::fs::remove_dir_all(&dir);
    }
    result
}

fn own(uuid: Option<String>, places: &Places, nmcli: &dyn Fn(&[String]) -> Said) -> Result<(), Refused> {
    let Some(uuid) = uuid else { return Err(Refused::Failed) };
    let modify: Vec<String> = ["nmcli", "connection", "modify", "uuid", &uuid, "connection.permissions", &format!("user:{}", places.user)]
        .iter().map(|s| s.to_string()).collect();
    if !places.user.is_empty() && nmcli(&modify).0 {
        return Ok(());
    }
    let _ = nmcli(&super::delete_argv(&uuid));
    Err(Refused::Failed)
}

fn forget_files(vpn_data: &str, keep: &Path) {
    forget_files_as(vpn_data, keep, my_uid());
}

fn forget_files_as(vpn_data: &str, keep: &Path, uid: u32) {
    let mine = |p: &Path| p.symlink_metadata().is_ok_and(|m| m.is_dir() && m.uid() == uid);
    if !mine(keep) {
        return;
    }
    let prefix = format!("{}/", keep.display());
    for (at, _) in vpn_data.match_indices(&prefix) {
        if !vpn_data[..at].chars().next_back().is_none_or(|c| matches!(c, ' ' | '=' | ',')) {
            continue;
        }
        let tail = vpn_data[at + prefix.len()..].split(", ").next().unwrap_or("").trim_end();
        let mut parts = tail.split('/');
        let first = parts.next().unwrap_or("");
        let numbered = first.strip_prefix("import-").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        if numbered && !parts.any(|p| p == "..") && mine(&keep.join(first)) {
            let _ = std::fs::remove_dir_all(keep.join(first));
        }
    }
}

pub(super) fn import(path: PathBuf, nmcli: fn(&[String]) -> Said, done: impl FnOnce(Result<(), Refused>) + 'static) {
    on_thread(move || import_file(&path, &Places::here(), &nmcli), done);
}

pub(super) fn forget(vpn_data: String, done: impl FnOnce() + 'static) {
    on_thread(move || forget_files(&vpn_data, &Places::here().keep), move |()| done());
}

#[cfg(test)]
mod tests;
