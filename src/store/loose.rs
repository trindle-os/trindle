//! AppImages and the programs Folders starts, run in the same bubblewrap box as a boxed .deb (store::boxed), though they are not installed in a folder of their own.

use crate::toolkit::t;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};

use super::boxed::opened::{self, Handed};
use super::boxed::run::Desk;
use super::{boxed, downloaded};
use crate::common::files::{data_home, home};

pub const APPIMAGE_STARTS: &[&str] = &["network", "sound", "files", "x11"];

pub const PROGRAM_STARTS: &[&str] = &["network", "sound", "files"];

const FILES_GIVEN: &str = ".files-given";

pub(crate) const MOST_FILES: usize = 64;
const NAME_MOST: usize = 64;

const IMAGE_AT: &str = "/app/image.AppImage";

const NOT_SETTINGS: &[&str] = &[
    "autostart", "autostart-scripts", "systemd", "environment.d", "dconf", "trindle", "ssh", "gnupg", "gnupg2", "pki", "fontconfig",
    "gtk-2.0", "gtk-3.0", "gtk-4.0", "mimeapps", "applications", "icons", "themes", "fonts", "bash", "bashrc", "profile",
    "zsh", "zshrc", "zprofile", "local", "config", "cache", "share", "dbus-1", "pulse", "pipewire", "wireplumber", "keyrings",
    "password-store", "kwalletrc", "xdg", "user-dirs", "xinitrc", "xprofile", "xsession", "session", "login", "history",
    "bash_history", "bash_profile", "bash_login", "bash_logout", "netrc", "pam_environment", "inputrc", "mozilla-sync",
    "mozilla", "thunderbird", "aws", "kube", "docker", "gh", "rclone", "chromium", "google-chrome", "bravesoftware", "pass",
];

const SYSTEM: &[&str] = &["/usr", "/etc", "/proc", "/dev", "/sys", "/run", "/bin", "/sbin", "/lib", "/lib64", "/opt", "/var", "/app"];

pub fn root() -> PathBuf {
    data_home().join("trindle/loose")
}

pub fn id_for(name: &str) -> String {
    let s: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    let s: String = s.chars().take(64).collect();
    if s.is_empty() { "app".into() } else { s }
}

pub fn folder(kind: &str, id: &str) -> PathBuf {
    root().join(format!("{kind}-{}", id_for(id)))
}

pub fn box_of_image(file: &Path) -> Option<PathBuf> {
    let file = std::fs::canonicalize(file).ok()?;
    Some(folder("appimage", crate::common::apps::appimage_stem(&file.file_name()?.to_string_lossy())))
}

pub const KINDS: &[&str] = &["appimage", "program"];

#[derive(Debug, Clone, PartialEq)]
pub struct Boxed {
    pub kind: &'static str,
    pub id: String,
    pub name: String,
    pub allowed: Vec<String>,
}

pub fn name_of(at: &Path) -> Option<String> {
    std::fs::read_to_string(at.join("name")).ok().map(|n| n.trim().chars().take(NAME_MOST).collect::<String>())
        .filter(|n| !n.is_empty() && !n.chars().any(char::is_control))
}

pub fn listed_in(top: &Path) -> Vec<Boxed> {
    let mut out: Vec<Boxed> = Vec::new();
    for entry in std::fs::read_dir(top).into_iter().flatten().flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        let Some(kind) = KINDS.iter().copied().find(|k| file.strip_prefix(*k).is_some_and(|r| r.starts_with('-'))) else { continue };
        let id = file[kind.len() + 1..].to_string();
        let at = entry.path();
        if id.is_empty() || id_for(&id) != id || !real_folder(&at) || !real_folder(&at.join("home")) {
            continue;
        }
        let name = name_of(&at).unwrap_or_else(|| id.clone());
        out.push(Boxed { kind, id, name, allowed: boxed::allowed_as_kept(&at) });
    }
    out.sort_by(|a, b| (a.kind, a.name.to_lowercase(), &a.id).cmp(&(b.kind, b.name.to_lowercase(), &b.id)));
    out
}

pub fn allow_in(top: &Path, kind: &str, id: &str, what: &str, on: bool) -> std::io::Result<()> {
    let known = KINDS.contains(&kind) && id_for(id) == id;
    let at = top.join(format!("{kind}-{id}"));
    if !known || !real_folder(&at) || !boxed::ALLOWED.contains(&what) {
        return Err(std::io::Error::new(std::io::ErrorKind::NotFound, t!("store-loose-not-boxed")));
    }
    boxed::allow_of(&at, what, on)
}

pub fn give_files_once(top: &Path) {
    let mark = top.join(FILES_GIVEN);
    if mark.exists() || !real_folder(top) {
        return;
    }
    let all_given = listed_in(top).iter().filter(|b| !b.allowed.iter().any(|a| a == "files"))
        .all(|b| allow_in(top, b.kind, &b.id, "files", true).is_ok());
    if all_given {
        let _ = crate::common::files::write_text(&mark, "");
    }
}

pub fn forget_appimage(top: &Path, id: &str) -> std::io::Result<Option<String>> {
    let name = format!("appimage-{}", id_for(id));
    let at = top.join(&name);
    if !real_folder(&at) {
        return Ok(None);
    }
    boxed::take_folder(&at).map(|()| Some(name))
}

fn remember_from(at: &Path, file: &Path) {
    let path = at.join("from");
    let text = format!("{}\n", file.display());
    if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
        let _ = crate::common::files::write_text(&path, &text);
    }
}

pub fn sweep(top: &Path, added: &[String]) -> Vec<String> {
    sweep_with(top, added, |p| p.is_file())
}

const FAR_WAIT: std::time::Duration = std::time::Duration::from_millis(250);

fn present(file: &Path, look: fn(&Path) -> bool) -> bool {
    look(file) || !file.parent().is_some_and(Path::is_dir)
}

fn still_there(from: &Path, stuck: &mut bool, look: fn(&Path) -> bool) -> bool {
    if crate::common::files::own_place(from) {
        return present(from, look);
    }
    if *stuck {
        return true;
    }
    let (back, answer) = std::sync::mpsc::channel();
    let at = from.to_path_buf();
    if std::thread::Builder::new().name("box-from".into()).stack_size(128 << 10).spawn(move || {
        let _ = back.send(present(&at, look));
    }).is_err() {
        return true;
    }
    answer.recv_timeout(FAR_WAIT).unwrap_or_else(|_| {
        *stuck = true;
        true
    })
}

fn sweep_with(top: &Path, added: &[String], look: fn(&Path) -> bool) -> Vec<String> {
    let mut taken = Vec::new();
    let mut stuck = false;
    for b in listed_in(top) {
        let name = format!("{}-{}", b.kind, b.id);
        let at = top.join(&name);
        let from = std::fs::read_to_string(at.join("from")).ok().map(|f| PathBuf::from(f.trim()));
        let there = from.as_deref().is_some_and(|f| still_there(f, &mut stuck, look));
        let gone = match b.kind {
            "appimage" => !added.contains(&b.id) && !there,
            _ => from.is_some() && !there,
        };
        if gone && real_folder(&at) && boxed::take_folder(&at).is_ok() {
            taken.push(name);
        }
    }
    taken
}

pub fn remember_name(at: &Path, name: &str) {
    let path = at.join("name");
    if !path.exists() {
        let _ = crate::common::files::write_text(&path, &format!("{}\n", name.chars().filter(|c| !c.is_control()).take(NAME_MOST).collect::<String>()));
    }
}

pub fn prepare(at: &Path, starts: &[&str]) -> std::io::Result<()> {
    std::fs::create_dir_all(at.join("home"))?;
    let allowed = at.join("allowed");
    if !allowed.exists() {
        let lines: Vec<String> = starts.iter().map(|s| s.to_string()).collect();
        crate::common::files::write_text(&allowed, &(lines.join("\n") + "\n"))?;
    }
    Ok(())
}

pub(crate) fn path_of(word: &str) -> Option<PathBuf> {
    let raw = match word.strip_prefix("file://") {
        Some(rest) => {
            let rest = rest.strip_prefix("localhost").unwrap_or(rest);
            let bytes = rest.as_bytes();
            let mut out = Vec::with_capacity(bytes.len());
            let mut i = 0;
            while i < bytes.len() {
                if bytes[i] == b'%' && i + 3 <= bytes.len() {
                    let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok()?;
                    out.push(u8::from_str_radix(hex, 16).ok()?);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            String::from_utf8(out).ok()?
        }
        None => word.to_string(),
    };
    (raw.starts_with('/') && !raw.contains('\0')).then(|| PathBuf::from(raw))
}

pub fn handed<T>(words: &[String], home: &Path, open: impl Fn(&Path) -> Option<T>) -> Vec<(PathBuf, T)> {
    let mut out: Vec<(PathBuf, T)> = Vec::new();
    for word in words {
        let Some(p) = path_of(word) else { continue };
        if !opened::plain_words(&p) || home.starts_with(&p) || opened::hidden_in(&p, home) || SYSTEM.iter().any(|s| p.starts_with(s)) || out.iter().any(|(q, _)| *q == p) {
            continue;
        }
        let Some(held) = open(&p) else { continue };
        out.push((p, held));
        if out.len() == MOST_FILES {
            break;
        }
    }
    out
}

fn held_plain(p: &Path) -> Option<OwnedFd> {
    opened::held(p, |m| m.is_file() || m.is_dir())
}

fn held_folder(p: &Path) -> Option<OwnedFd> {
    opened::held(p, std::fs::Metadata::is_dir)
}

fn held_file(p: &Path) -> Option<OwnedFd> {
    opened::held(p, std::fs::Metadata::is_file)
}

fn settings_for<T>(base: &str, found: Option<&Path>, home: &Path, open: impl Fn(&Path) -> Option<T>, kept: impl Fn(&Path) -> bool) -> Vec<(PathBuf, T)> {
    match found {
        Some(p) if kept(p) => own_settings(base, home, open),
        _ => Vec::new(),
    }
}

fn named(command: &[String]) -> Option<&String> {
    command.iter().find(|a| *a != "env" && !a.ends_with("/env") && !a.contains('=') && !a.starts_with('-')).or(command.first())
}

fn settings_of<T>(command: &[String], home: &Path, open: impl Fn(&Path) -> Option<T>, kept: impl Fn(&Path) -> bool) -> Vec<(PathBuf, T)> {
    let Some(named) = named(command) else { return Vec::new() };
    let base = Path::new(named).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let found = crate::common::run::find(named).and_then(|p| std::fs::canonicalize(p).ok());
    settings_for(&base, found.as_deref(), home, open, kept)
}

fn root_kept(p: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    p.is_absolute() && p.ancestors().all(|a| std::fs::symlink_metadata(a).is_ok_and(|m| m.uid() == 0 && m.mode() & 0o022 == 0))
}

pub fn own_settings<T>(program: &str, home: &Path, open: impl Fn(&Path) -> Option<T>) -> Vec<(PathBuf, T)> {
    let name = program.to_lowercase();
    let plain = name.len() >= 2
        && name.len() <= 64
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        && !name.starts_with(['-', '_'])
        && !NOT_SETTINGS.contains(&name.as_str());
    if !plain {
        return Vec::new();
    }
    [format!(".config/{name}"), format!(".local/share/{name}"), format!(".cache/{name}"), format!(".{name}")]
        .iter()
        .map(|rel| home.join(rel))
        .filter_map(|p| open(&p).map(|held| (p, held)))
        .collect()
}

fn real_folder(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir())
}

type Held = (PathBuf, OwnedFd);

pub fn binds(settings: Vec<Held>, files: Vec<Held>, program: Option<Held>, closed: bool) -> Handed {
    let mut h = Handed::default();
    for (p, fd) in settings {
        h.bind(fd, &p, false);
    }
    for (p, fd) in files {
        h.bind(fd, &p, closed);
    }
    if let Some((p, fd)) = program {
        h.bind(fd, &p, true);
    }
    h
}

fn plan(files: Vec<Held>, settings: Vec<Held>, program: Option<Held>, allowed: Vec<String>) -> (Handed, Vec<String>) {
    let kinds = if downloaded::on() {
        let from = downloaded::folder();
        let paths: Vec<PathBuf> = files.iter().map(|(p, _)| p.clone()).collect();
        downloaded::boxed_kinds(&paths, |p| downloaded::arrived(p, &from), &downloaded::as_is_in(&downloaded::as_is_path()))
    } else {
        Vec::new()
    };
    if !kinds.is_empty() {
        let _ = downloaded::remember_in(&downloaded::seen_path(), &kinds);
        boxed::x11::tell(t!("store-downloaded-opened"), t!("store-downloaded-why"));
    }
    shut(files, settings, program, allowed, !kinds.is_empty())
}

fn shut(files: Vec<Held>, settings: Vec<Held>, program: Option<Held>, allowed: Vec<String>, downloaded: bool) -> (Handed, Vec<String>) {
    let allowed = if downloaded { downloaded::kept(&allowed) } else { allowed };
    (binds(settings, files, program, downloaded), allowed)
}

const START_IMAGE: &str = r#"i="$1"; shift; [ -x "$i" ] || { [ -x /tmp/image ] && i=/tmp/image; } || { cp -- "$i" /tmp/image && chmod 700 /tmp/image && i=/tmp/image; } && exec "$i" "$@""#;

fn image_command(args: &[String]) -> Vec<String> {
    let mut command: Vec<String> = ["/bin/sh", "-c", START_IMAGE, "sh", IMAGE_AT].map(String::from).into();
    command.extend(args.iter().cloned());
    command
}

pub fn appimage_read(file: &Path, out: &Path, pattern: &str) -> i32 {
    let (Ok(file), Ok(out)) = (std::fs::canonicalize(file), std::fs::canonicalize(out)) else { return 1 };
    let (Some(file), Some(out)) = (held_file(&file), held_folder(&out)) else { return 1 };
    let Ok(at) = crate::common::files::private_temp("trindle-appimage-box") else { return 1 };
    let code = match prepare(&at, &[]) {
        Ok(()) => {
            let mut h = Handed::default();
            h.bind(file, Path::new(IMAGE_AT), true);
            h.bind(out, Path::new("/out"), false);
            h.args.extend(["--chdir".to_string(), "/out".to_string()]);
            let command = image_command(&["--appimage-extract".to_string(), pattern.to_string()]);
            boxed::run::run_boxed_handed(&at, "appimage-reader", &[], (&h.args, &h.fds()), &command, Desk::None)
        }
        Err(_) => 1,
    };
    let _ = std::fs::remove_dir_all(&at);
    code
}

fn image_launchers(file: &Path) -> Vec<String> {
    let Ok(out) = crate::common::files::private_temp("trindle-appimage-names") else { return Vec::new() };
    let _ = appimage_read(file, &out, "*.desktop");
    let names = std::fs::read_dir(out.join("squashfs-root")).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).collect();
    let _ = std::fs::remove_dir_all(&out);
    names
}

pub fn appimage(file: &Path, args: &[String]) -> i32 {
    let Ok(file) = std::fs::canonicalize(file) else {
        eprintln!("trindle-boxed: {} is not there", file.display());
        let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        boxed::x11::tell(&t!("store-boxed-not-there", app = crate::store::sandbox_ask::one_line(crate::common::apps::appimage_stem(&name))),
                         &t!("store-boxed-not-there-file", file = crate::store::sandbox_ask::one_line(&file.to_string_lossy())));
        return 1;
    };
    let Some(image) = held_file(&file) else {
        eprintln!("trindle-boxed: {} is not a file", file.display());
        return 1;
    };
    let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let id = id_for(crate::common::apps::appimage_stem(&name));
    let at = folder("appimage", &id);
    if let Err(e) = prepare(&at, APPIMAGE_STARTS) {
        eprintln!("trindle-boxed: {}: {e}", at.display());
        return 1;
    }
    remember_name(&at, crate::common::apps::appimage_stem(&name));
    remember_from(&at, &file);
    boxed::names::keep_wanted(&at, &file, || image_launchers(&file));
    let opening = match boxed::opening::Opening::image(&image, &id, &name) {
        Ok(opening) => opening,
        Err(e) => {
            eprintln!("trindle-boxed: {name}: {e}");
            return 1;
        }
    };
    let app_id = format!("appimage-{id}");
    opening.run(&app_id, || in_box(&at, &app_id, image, args), |copy| copy.map_or(1, |file| boxed::open::image(file, args)))
}

fn in_box(at: &Path, app_id: &str, image: OwnedFd, args: &[String]) -> i32 {
    let command = image_command(args);
    if boxed::again::handed(app_id, &boxed::mic::before(boxed::allowed_of(at)), &command, args) {
        return 0;
    }
    let running = boxed::mic::Running::of(&image);
    let (mut h, allowed) = plan(handed(args, &home(), held_plain), Vec::new(), None, boxed::allowed_of(at));
    h.bind(image, Path::new(IMAGE_AT), true);
    h.args.extend(["--setenv".to_string(), "APPIMAGE_EXTRACT_AND_RUN".to_string(), "1".to_string()]);
    h.args.extend(["--setenv".to_string(), "NO_CLEANUP".to_string(), "1".to_string()]);
    boxed::run::run_boxed_running(at, app_id, &allowed, (&h.args, &h.fds()), &command, Desk::WindowAndBus, running)
}

pub fn program(id: &str, command: &[String]) -> i32 {
    let Some(first) = command.first() else { return 2 };
    let at = folder("program", id);
    if let Err(e) = prepare(&at, PROGRAM_STARTS) {
        eprintln!("trindle-boxed: {}: {e}", at.display());
        return 1;
    }
    let home = home();
    let base = named(command).and_then(|n| Path::new(n).file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    remember_name(&at, if base.is_empty() { id } else { &base });
    let found = crate::common::run::find(first).and_then(|p| std::fs::canonicalize(p).ok());
    if let Some(f) = &found {
        remember_from(&at, f);
    }
    let settings = settings_of(command, &home, held_folder, root_kept);
    let files = handed(&command[1..], &home, held_plain);
    let started = found.and_then(|p| held_file(&p).map(|fd| (p, fd)));
    let running = started.as_ref().and_then(|(_, fd)| boxed::mic::Running::of(fd));
    let outside = started.filter(|(p, _)| !SYSTEM.iter().any(|s| p.starts_with(s)));
    let (h, allowed) = plan(files, settings, outside, boxed::allowed_of(&at));
    boxed::run::run_boxed_running(&at, &format!("program-{}", id_for(id)), &allowed, (&h.args, &h.fds()), command, Desk::Window, running)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(w: &[&str]) -> Vec<String> {
        w.iter().map(|s| s.to_string()).collect()
    }

    fn paths<T>(got: Vec<(PathBuf, T)>) -> Vec<PathBuf> {
        got.into_iter().map(|(p, _)| p).collect()
    }

    fn some_fd() -> OwnedFd {
        std::fs::File::open("/dev/null").unwrap().into()
    }

    fn bound(a: &[String], kind: &str, at: &Path) -> bool {
        a.windows(3).any(|w| w[0] == kind && w[1].parse::<i32>().is_ok() && Path::new(&w[2]) == at)
    }

    #[test]
    fn an_image_is_started_in_the_box_without_changing_its_file() {
        let c = image_command(&words(&["--flag", "/tmp/a b"]));
        assert_eq!(c[..5], words(&["/bin/sh", "-c", START_IMAGE, "sh", IMAGE_AT])[..]);
        assert_eq!(c[5..], words(&["--flag", "/tmp/a b"])[..]);
        assert!(START_IMAGE.contains("cp -- \"$i\" /tmp/image") && !START_IMAGE.contains("/home"));
        let dir = std::env::temp_dir().join(format!("trindle-image-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("p.AppImage");
        std::fs::write(&file, "#!/bin/sh\necho \"$@\" > \"$OUT\"\n").unwrap();
        std::fs::set_permissions(&file, std::os::unix::fs::PermissionsExt::from_mode(0o600)).unwrap();
        let out = dir.join("out");
        let status = std::process::Command::new("/bin/sh").arg("-c").arg(START_IMAGE.replace("/tmp/image", &dir.join("copy").to_string_lossy()))
            .args(["sh"]).arg(&file).args(["one", "two"]).env("OUT", &out).status().unwrap();
        assert!(status.success());
        assert_eq!(std::fs::read_to_string(&out).unwrap().trim(), "one two");
        let mode = std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&file).unwrap().permissions());
        assert_eq!(mode & 0o111, 0, "the file outside keeps its mode");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn starts_said(starts: &[&str]) -> Option<String> {
        let mut words = Vec::new();
        for a in starts {
            match *a {
                "network" => words.push(t!("access-network-name").to_string()),
                "sound" => words.push(t!("access-sound-name").to_string()),
                "files" => words.push(t!("access-files-name").to_string()),
                "x11" => {}
                _ => return None,
            }
        }
        let (last, rest) = words.split_last()?;
        Some(format!("At first it can use {} and {last}. Any of them can be switched off in Permissions.", rest.join(", ")))
    }

    #[test]
    fn the_warning_says_what_an_appimage_starts_with() {
        for f in boxed::walls::OWN_FOLDERS {
            assert!(t!("access-files-name").contains(f), "{f} is not named");
        }
        let (card, hub) = (t!("store-appimage-warn-box"), t!("store-hub-warning"));
        let said = |starts: &[&str]| starts_said(starts).is_some_and(|end| card.ends_with(&end) && hub.ends_with(&end));
        assert!(said(APPIMAGE_STARTS), "{card:?} and {hub:?} do not end with {:?}", starts_said(APPIMAGE_STARTS));
        for gone in ["network", "sound", "files"] {
            let fewer: Vec<&str> = APPIMAGE_STARTS.iter().copied().filter(|a| *a != gone).collect();
            assert!(!said(&fewer), "the words still pass without {gone}");
        }
        for more in crate::common::access::ASKS.iter().copied().filter(|a| !APPIMAGE_STARTS.contains(a)) {
            assert!(!said(&[APPIMAGE_STARTS, &[more]].concat()), "the words still pass with {more}");
        }
    }

    #[test]
    fn files_start_on_and_older_boxes_get_them_once() {
        assert!(APPIMAGE_STARTS.contains(&"files") && PROGRAM_STARTS.contains(&"files"));
        let top = std::env::temp_dir().join(format!("trindle-files-once-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&top);
        prepare(&top.join("appimage-old"), &["network", "x11"]).unwrap();
        prepare(&top.join("program-gimp"), &["network"]).unwrap();
        give_files_once(&top);
        assert!(listed_in(&top).iter().all(|b| b.allowed.iter().any(|a| a == "files")));
        allow_in(&top, "appimage", "old", "files", false).unwrap();
        give_files_once(&top);
        let old = listed_in(&top).into_iter().find(|b| b.id == "old").unwrap();
        assert!(!old.allowed.iter().any(|a| a == "files"), "taken off by the person, and left off");
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn boxes_left_behind_are_swept() {
        let top = std::env::temp_dir().join(format!("trindle-sweep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&top);
        let file = top.join("Kept.AppImage");
        std::fs::create_dir_all(&top).unwrap();
        std::fs::write(&file, "x").unwrap();
        for name in ["appimage-added", "appimage-gone", "appimage-opened", "program-gone", "program-unnoted"] {
            prepare(&top.join(name), &[]).unwrap();
        }
        remember_from(&top.join("appimage-opened"), &file);
        remember_from(&top.join("program-gone"), &top.join("nowhere"));
        let taken = sweep(&top, &["added".to_string()]);
        assert!(!taken.is_empty() && taken.iter().all(|n| !top.join(n).exists()), "{taken:?}");
        let left: Vec<String> = listed_in(&top).into_iter().map(|b| format!("{}-{}", b.kind, b.id)).collect();
        assert_eq!(left, ["appimage-added", "appimage-opened", "program-unnoted"]);
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn a_box_is_kept_while_the_drive_its_file_was_on_is_away() {
        let top = std::env::temp_dir().join(format!("trindle-sweep-away-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&top);
        for name in ["appimage-away", "appimage-moved"] {
            prepare(&top.join(name), &[]).unwrap();
        }
        remember_from(&top.join("appimage-away"), &top.join("no-such-drive/App.AppImage"));
        remember_from(&top.join("appimage-moved"), &top.join("App.AppImage"));
        assert_eq!(sweep(&top, &[]), ["appimage-moved"]);
        assert!(top.join("appimage-away").exists());
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn a_sweep_does_not_wait_for_a_share_that_has_stopped_answering() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static LOOKS: AtomicUsize = AtomicUsize::new(0);
        fn stuck(_: &Path) -> bool {
            LOOKS.fetch_add(1, Ordering::SeqCst);
            std::thread::park();
            false
        }
        let top = std::env::temp_dir().join(format!("trindle-sweep-far-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&top);
        for name in ["appimage-one", "appimage-two", "program-three"] {
            prepare(&top.join(name), &[]).unwrap();
            remember_from(&top.join(name), Path::new("/nonexistent-share/app"));
        }
        let taken = sweep_with(&top, &[], stuck);
        assert!(taken.is_empty(), "a box was swept because a share was slow: {taken:?}");
        assert_eq!(LOOKS.load(Ordering::SeqCst), 1, "only the first look is made once one is stuck");
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn a_removed_appimages_box_goes_and_a_link_is_left() {
        let top = std::env::temp_dir().join(format!("trindle-forget-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&top);
        prepare(&top.join("appimage-krita"), APPIMAGE_STARTS).unwrap();
        assert_eq!(forget_appimage(&top, "Krita").unwrap().as_deref(), Some("appimage-krita"));
        assert!(!top.join("appimage-krita").exists());
        let elsewhere = top.join("keep");
        std::fs::create_dir_all(elsewhere.join("home")).unwrap();
        std::os::unix::fs::symlink(&elsewhere, top.join("appimage-link")).unwrap();
        assert_eq!(forget_appimage(&top, "link").unwrap(), None);
        assert!(elsewhere.join("home").exists(), "what a link points at is not removed");
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn a_boxs_folder_name_is_plain_and_cannot_climb() {
        assert_eq!(id_for("Obsidian"), "obsidian");
        assert_eq!(id_for("../../.ssh"), "ssh");
        assert_eq!(id_for("a/b c"), "a-b-c");
        assert_eq!(id_for("///"), "app");
        assert!(id_for(&"x".repeat(500)).len() <= 64);
        assert!(folder("appimage", "../../x").starts_with(root()));
    }

    #[test]
    fn only_the_files_a_program_was_handed_come_into_its_box() {
        let home = PathBuf::from("/home/john");
        let all = |_: &Path| Some(());
        let got = handed(
            &words(&["--flag", "/home/john/Pictures/a b.png", "file:///home/john/Documents/c%20d.txt", "relative.txt", "/etc/shadow", "/home/john",
                     "/home/john/../root/x", "/usr/bin/x", "https://example.com/x", "/home/john/Pictures/a b.png"]),
            &home,
            all,
        );
        assert_eq!(paths(got), [PathBuf::from("/home/john/Pictures/a b.png"), PathBuf::from("/home/john/Documents/c d.txt")]);
        assert!(handed(&words(&["/home/john/missing"]), &home, |_| None::<()>).is_empty(), "a file that is not there is not bound");
        assert!(handed(&words(&["/home/john/./Pictures/a.png", "/home/john/Pictures/../.ssh/key"]), &home, all).is_empty(), "a path with . or ..");
        let many: Vec<String> = (0..200).map(|i| format!("/home/john/Documents/{i}.txt")).collect();
        assert_eq!(handed(&many, &home, all).len(), MOST_FILES);
        assert!(path_of("file:///home/john/%zz").is_none());
    }

    #[test]
    fn nothing_above_or_hidden_in_the_home_and_no_link_is_handed_in() {
        let home = PathBuf::from("/home/john");
        let got = handed(&words(&["/home", "/home/john/.ssh/key", "/home/john/.config", "/home/john/.local/share/trindle/x", "/home/john/Pictures/a.png"]), &home, |_| Some(()));
        assert_eq!(paths(got), [PathBuf::from("/home/john/Pictures/a.png")]);
        let room = std::env::temp_dir().join(format!("trindle-loose-handed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&room);
        std::fs::create_dir_all(room.join("real")).unwrap();
        std::fs::write(room.join("real/file"), "").unwrap();
        std::os::unix::fs::symlink(room.join("real"), room.join("link")).unwrap();
        std::os::unix::fs::symlink(room.join("real/file"), room.join("file-link")).unwrap();
        let room = std::fs::canonicalize(&room).unwrap();
        assert!(held_plain(&room.join("real")).is_some() && held_plain(&room.join("real/file")).is_some());
        for not in ["link", "file-link", "link/file", "nothing"] {
            assert!(held_plain(&room.join(not)).is_none(), "{not} was held");
        }
        std::fs::remove_dir_all(&room).unwrap();
    }

    #[test]
    fn only_the_computers_own_programs_get_settings_by_name() {
        let home = PathBuf::from("/home/john");
        let there = |_: &Path| Some(());
        let system = |p: &Path| p.starts_with("/usr");
        assert_eq!(settings_for("gimp", Some(Path::new("/usr/bin/gimp")), &home, there, system).len(), 4);
        assert!(settings_for("gimp", Some(Path::new("/home/john/Downloads/gimp")), &home, there, system).is_empty());
        assert!(settings_for("gimp", None, &home, there, system).is_empty());
        for name in ["mozilla", "thunderbird", "aws", "kube", "docker", "gh", "rclone", "chromium", "google-chrome", "BraveSoftware", "pass"] {
            assert!(own_settings(name, &home, there).is_empty(), "{name} was given a settings folder");
        }
    }

    #[test]
    fn a_wrapper_or_a_shared_folder_does_not_pass_a_program_off_as_the_computers() {
        let home = PathBuf::from("/home/john");
        let there = |_: &Path| Some(());
        let dir = std::env::temp_dir().join(format!("trindle-loose-kept-{}-{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir_all(&dir).unwrap();
        let gimp = dir.join("gimp");
        std::fs::write(&gimp, "").unwrap();
        let gimp = gimp.to_string_lossy().into_owned();
        assert!(settings_of(&words(&["/usr/bin/env", "A=1", &gimp]), &home, there, root_kept).is_empty(), "env lent the program its place");
        assert!(settings_of(&words(&[&gimp]), &home, there, root_kept).is_empty());
        assert_eq!(settings_of(&words(&["/usr/bin/env", "/bin/sh"]), &home, there, root_kept).len(), 4, "the computer's own sh keeps its folders");
        assert!(root_kept(Path::new("/usr/bin/env")));
        for not in [Path::new(&gimp), &dir, Path::new("/var/tmp"), Path::new("/var/tmp/gimp"), Path::new("usr/bin/env"), Path::new("/usr/bin/no-such-program")] {
            assert!(!root_kept(not), "{} passed as the computer's own", not.display());
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_program_keeps_its_own_settings_folders_and_no_one_elses() {
        let home = PathBuf::from("/home/john");
        let there = |p: &Path| p.starts_with("/home/john").then_some(());
        let got = paths(own_settings("Gimp", &home, there));
        assert_eq!(got.len(), 4);
        assert!(got.contains(&PathBuf::from("/home/john/.config/gimp")) && got.contains(&PathBuf::from("/home/john/.gimp")));
        for bad in ["autostart", "ssh", "gnupg", "systemd", "bashrc", "..", ".", "a/b", "x", "config", "-rf", "dbus-1"] {
            assert!(own_settings(bad, &home, there).is_empty(), "{bad} was given a settings folder");
        }
        assert!(own_settings("gimp", &home, |_| None::<()>).is_empty(), "only folders that are there");
        let room = std::env::temp_dir().join(format!("trindle-loose-links-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&room);
        std::fs::create_dir_all(room.join("real")).unwrap();
        std::os::unix::fs::symlink(room.join("real"), room.join("link")).unwrap();
        assert!(held_folder(&room.join("real")).is_some() && held_folder(&room.join("link")).is_none());
        std::fs::remove_dir_all(&room).unwrap();
    }

    #[test]
    fn a_loose_programs_box_hides_the_persons_other_files() {
        let home = home();
        let handed_file = home.join("Pictures/a.png");
        let tool = Path::new("/home/john/bin/tool");
        let h = binds(vec![(home.join(".config/gimp"), some_fd())], vec![(handed_file.clone(), some_fd())], Some((tool.to_path_buf(), some_fd())), false);
        let gates = boxed::walls::Gates { extra: h.args.clone(), ..boxed::walls::Gates::default() };
        let at = PathBuf::from("/data/loose/program-gimp");
        let a = boxed::walls::walls(&at, &[], &gates, &words(&["gimp"]));
        let line = a.join(" ");
        let binds_of_home: Vec<&str> = line.split(" --").filter(|p| p.contains(&*home.to_string_lossy())).collect();
        assert!(binds_of_home.iter().any(|b| b.starts_with("bind /data/loose/program-gimp/home")), "{line}");
        assert!(bound(&a, "--bind-fd", &handed_file) && bound(&a, "--bind-fd", &home.join(".config/gimp")), "{line}");
        assert!(bound(&a, "--ro-bind-fd", tool), "{line}");
        assert_eq!(h.fds().len(), 3);
        assert!(!line.contains("--share-net") && !line.contains("--bind-try"), "nothing allowed, nothing shared: {line}");
        assert!(!line.contains(&format!("--bind {} {}", home.display(), home.display())), "the whole home was bound: {line}");
        let open = boxed::walls::walls(&at, &words(&["network", "files"]), &gates, &words(&["gimp"])).join(" ");
        assert!(open.contains("--share-net") && open.contains("--bind-try"));
    }

    #[test]
    fn a_downloaded_files_run_has_the_file_read_only_and_no_network_or_folders() {
        let home = home();
        let file = home.join("Downloads/a.pdf");
        let all: Vec<String> = ["network", "sound", "microphone", "files", "screen", "x11", "computer"].iter().map(|s| s.to_string()).collect();
        let at = PathBuf::from("/data/loose/program-evince");
        let line = |downloaded: bool| {
            let (h, allowed) = shut(vec![(file.clone(), some_fd())], Vec::new(), None, all.clone(), downloaded);
            let gates = boxed::walls::Gates { extra: h.args.clone(), ..boxed::walls::Gates::default() };
            boxed::walls::walls(&at, &allowed, &gates, &words(&["evince"]))
        };
        let closed = line(true);
        let shut_line = closed.join(" ");
        assert!(bound(&closed, "--ro-bind-fd", &file), "{shut_line}");
        assert!(!bound(&closed, "--bind-fd", &file), "writable: {shut_line}");
        assert!(!shut_line.contains("--share-net") && !shut_line.contains("--bind-try"), "{shut_line}");
        let open = line(false);
        assert!(bound(&open, "--bind-fd", &file) && open.iter().any(|w| w == "--share-net") && open.iter().any(|w| w == "--bind-try"));
    }

    #[test]
    fn a_file_swapped_for_a_link_after_the_look_is_not_what_is_bound() {
        use std::os::unix::fs::MetadataExt;
        let room = std::env::temp_dir().join(format!("trindle-loose-swap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&room);
        let home = room.join("home");
        for d in ["Pictures", ".config/gimp", "bin", ".ssh"] {
            std::fs::create_dir_all(home.join(d)).unwrap();
        }
        std::fs::write(home.join("Pictures/a.png"), "picture").unwrap();
        std::fs::write(home.join("bin/tool"), "tool").unwrap();
        std::fs::write(home.join(".ssh/id_test"), "PRIVATE-KEY").unwrap();
        let home = std::fs::canonicalize(&home).unwrap();
        let (file, folder, tool) = (home.join("Pictures/a.png"), home.join(".config/gimp"), home.join("bin/tool"));
        let was: Vec<u64> = [&file, &folder, &tool].iter().map(|p| std::fs::metadata(p).unwrap().ino()).collect();
        let files = handed(&words(&[&file.to_string_lossy()]), &home, held_plain);
        let settings = own_settings("gimp", &home, held_folder);
        let program = held_file(&tool).map(|fd| (tool.clone(), fd));
        for (p, to) in [(&file, ".ssh/id_test"), (&folder, ".ssh"), (&tool, ".ssh/id_test")] {
            std::fs::rename(p, p.with_extension("was")).unwrap();
            std::os::unix::fs::symlink(home.join(to), p).unwrap();
        }
        let h = binds(settings, files, program, false);
        let now: Vec<u64> = [&file, &folder, &tool].iter().map(|p| opened::bound_inode(&h.args, p)).collect();
        assert_eq!(now, was, "the link put in its place was bound: {:?}", h.args);
        assert!(handed(&words(&[&file.to_string_lossy()]), &home, held_plain).is_empty() && own_settings("gimp", &home, held_folder).is_empty());
        std::fs::remove_dir_all(&room).unwrap();
    }

    #[test]
    fn a_new_box_starts_with_its_grants_and_keeps_the_persons_choices() {
        let room = std::env::temp_dir().join(format!("trindle-loose-box-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&room);
        let at = room.join("appimage-krita");
        prepare(&at, APPIMAGE_STARTS).unwrap();
        assert!(at.join("home").is_dir());
        assert_eq!(boxed::allowed_at(&at, boxed::ALLOWED), ["network", "sound", "files", "x11"]);
        boxed::allow_at(&at, boxed::ALLOWED, "network", false).unwrap();
        boxed::allow_at(&at, boxed::ALLOWED, "files", true).unwrap();
        prepare(&at, APPIMAGE_STARTS).unwrap();
        assert_eq!(boxed::allowed_at(&at, boxed::ALLOWED), ["sound", "x11", "files"]);
        std::fs::remove_dir_all(&room).unwrap();
    }

    #[test]
    fn the_reader_has_no_desktop_socket_and_an_opened_image_keeps_its_own() {
        use std::os::unix::fs::PermissionsExt;
        crate::common::needs::programs(&["sh"]);
        if crate::common::scratch_home::inside().is_none() {
            return crate::common::scratch_home::rerun(module_path!(), "the_reader_has_no_desktop_socket_and_an_opened_image_keeps_its_own");
        }
        let dir = crate::common::files::private_temp("appimage-walls-test").unwrap();
        let desktop = dir.join("wayland-here");
        std::fs::write(&desktop, "").unwrap();
        std::env::set_var("WAYLAND_DISPLAY", &desktop);
        std::env::remove_var("WAYLAND_SOCKET");
        let inside = crate::store::pulse_guard::runtime_dir().join("wayland-0");
        let file = dir.join("says.AppImage");
        let script = format!("#!/bin/sh\n{{ echo \"${{WAYLAND_DISPLAY-unset}}\"; [ -e '{}' ] && echo socket; }} > /out/said\n", inside.display());
        std::fs::write(&file, script).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).unwrap();
        let out = dir.join("out");
        std::fs::create_dir(&out).unwrap();
        let said = || std::fs::read_to_string(out.join("said")).unwrap_or_default();

        appimage_read(&file, &out, "*.desktop");
        assert_eq!(said(), "unset\n", "the reader");

        let at = dir.join("box");
        prepare(&at, &[]).unwrap();
        let mut h = Handed::default();
        h.bind(held_file(&file).unwrap(), Path::new(IMAGE_AT), true);
        h.bind(held_folder(&out).unwrap(), Path::new("/out"), false);
        let screen = ["screen".to_string()];
        boxed::run::run_boxed_handed(&at, "appimage-walls-test", &screen, (&h.args, &h.fds()), &image_command(&[]), Desk::Window);
        let got = said();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(got, "wayland-0\nsocket\n", "an opened image");
    }
}
