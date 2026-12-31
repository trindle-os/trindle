//! A Debian package installed in its own folder, never for the whole computer, and run inside bubblewrap.

pub mod added;
pub mod again;
pub mod bus;
mod chosen;
pub mod docs;
pub mod first_apps;
pub mod flathub;
pub mod install;
pub mod launchers;
pub mod lists;
pub mod layers;
pub mod link_opener;
pub mod link_road;
pub mod link_rules;
pub mod links;
pub mod mic;
pub mod names;
pub mod needs;
pub mod open;
pub mod opened;
pub mod opening;
mod own_word;
pub mod run;
pub mod start;
pub mod take_back;
pub mod unboxed;
pub mod walls;
pub mod x11;
#[cfg(test)]
pub(crate) mod e2e_tests;
#[cfg(test)]
mod tests;

use crate::toolkit::t;
use std::path::{Path, PathBuf};
use crate::common::files::data_home;

pub const MARK: &str = "X-Trindle-Boxed=";

pub const ALLOWED: &[&str] = &["network", "sound", "microphone", "camera", "files", "screen", "x11", "computer"];

const MOST_PARTS: usize = 300;

pub const FIRST_APPS: &str = "/usr/share/trindle/first-apps";

pub fn folders() -> PathBuf {
    data_home().join("trindle/debs")
}

pub fn folder(name: &str) -> PathBuf {
    folders().join(name)
}

fn applications() -> PathBuf {
    data_home().join("applications")
}

pub fn version(name: &str) -> Option<String> {
    std::fs::read_to_string(folder(name).join("version")).ok().map(|v| v.trim().to_string())
}

fn is_anothers(name: &str) -> bool {
    crate::store::loose::KINDS.iter().any(|k| name.strip_prefix(k).is_some_and(|rest| rest.starts_with('-')))
        || crate::plugins::find(name).is_some() || flathub::is_there(name)
}

fn gone(done: std::io::Result<()>) -> std::io::Result<()> {
    done.or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) })
}

fn disown(at: &Path) -> std::io::Result<()> {
    let name = docs::kept_name(at);
    docs::drop_name(at)?;
    if let (Some(name), Some(boxes)) = (name, at.parent()) {
        take_back::note(boxes, &name);
    }
    gone(std::fs::remove_file(at.join("allowed")))
}

pub(super) fn take_folder(at: &Path) -> std::io::Result<()> {
    disown(at)?;
    let taken = gone(std::fs::remove_dir_all(at));
    if let Some(boxes) = at.parent() {
        take_back::settle(boxes);
    }
    taken
}

pub fn device_rules_left_out(name: &str) -> bool {
    device_rules_in(&folder(name).join("files"))
}

fn device_rules_in(files: &Path) -> bool {
    ["usr/lib/udev/rules.d", "etc/udev/rules.d"].iter().any(|d| std::fs::read_dir(files.join(d)).is_ok_and(|mut d| d.next().is_some()))
}

pub fn forget_images(boxes: &[String]) {
    for id in boxes.iter().filter_map(|b| b.strip_prefix("appimage-")) {
        unboxed::forget(unboxed::Kind::AppImage, id);
    }
    boxes.iter().for_each(|b| mic::forget(b));
}

pub fn installed() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folders()).into_iter().flatten().flatten()
        .filter(|e| e.path().join("version").is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

pub(super) fn lines_at(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path).unwrap_or_default()
        .lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
}

pub(crate) fn write_kept_lines(path: &Path, what: &str, lines: &[String]) -> std::io::Result<()> {
    crate::common::damaged::may_write(path, what)?;
    write_lines(path, lines)
}

pub(super) fn write_lines(path: &Path, lines: &[String]) -> std::io::Result<()> {
    let text = if lines.is_empty() { String::new() } else { lines.join("\n") + "\n" };
    crate::common::files::write_text(path, &text)
}

pub fn allowed(name: &str) -> Vec<String> {
    allowed_of(&folder(name))
}

pub fn allow(name: &str, what: &str, on: bool) -> std::io::Result<()> {
    allow_of(&folder(name), what, on)
}

pub fn plays(at: &Path) -> bool {
    mic::before(allowed_at(at, ALLOWED)).iter().any(|a| a == "sound")
}

pub fn allowed_of(at: &Path) -> Vec<String> {
    let mut now = mic::before(allowed_at(at, ALLOWED));
    if mic::is_on(at) {
        now.push(mic::MICROPHONE.to_string());
    }
    now
}

pub fn allowed_as_kept(at: &Path) -> Vec<String> {
    let mut now = mic::before(allowed_at(at, ALLOWED));
    if mic::kept(at) {
        now.push(mic::MICROPHONE.to_string());
    }
    now
}

pub fn allow_of(at: &Path, what: &str, on: bool) -> std::io::Result<()> {
    if what == mic::MICROPHONE {
        return mic::turn(at, on);
    }
    change(at, || mic::before(allowed_at(at, ALLOWED)), what, on, || Ok(()))
}

fn change(at: &Path, kept: impl Fn() -> Vec<String>, what: &str, on: bool, also: impl FnOnce() -> std::io::Result<()>) -> std::io::Result<()> {
    let (file, words) = (at.join("allowed"), t!("common-unreadable-name-box-permissions"));
    crate::common::damaged::may_write(&file, words)?;
    std::fs::create_dir_all(at)?;
    let _held = crate::store::pulse_guard::lock(&file)?;
    let mut now = kept();
    now.retain(|w| w != what);
    if on {
        now.push(what.to_string());
    }
    write_kept_lines(&file, words, &now)?;
    also()
}

pub fn stands_of(paths: impl IntoIterator<Item = PathBuf>) -> Vec<Option<[i64; 4]>> {
    use std::os::unix::fs::MetadataExt;
    paths.into_iter().map(|p| std::fs::metadata(p).ok().map(|m| [m.ino() as i64, m.size() as i64, m.ctime(), m.ctime_nsec()])).collect()
}

pub fn allowed_at(at: &Path, known: &[&str]) -> Vec<String> {
    lines_at(&at.join("allowed")).into_iter().filter(|l| known.contains(&l.as_str())).collect()
}

#[cfg(test)]
pub fn allow_at(at: &Path, known: &[&str], what: &str, on: bool) -> std::io::Result<()> {
    allow_with(at, known, what, on, || Ok(()))
}

pub fn allow_with(at: &Path, known: &[&str], what: &str, on: bool, also: impl FnOnce() -> std::io::Result<()>) -> std::io::Result<()> {
    change(at, || allowed_at(at, known), what, on, also)
}

pub fn wants(name: &str) -> Vec<String> {
    lines_at(&folder(name).join("wants"))
}

pub fn asked(name: &str) -> Vec<String> {
    lines_at(&folder(name).join("asked"))
}

pub fn mark_asked(name: &str) -> std::io::Result<()> {
    mark_asked_at(&folder(name))
}

pub(crate) fn mark_asked_at(at: &Path) -> std::io::Result<()> {
    let mut all = lines_at(&at.join("asked"));
    for w in lines_at(&at.join("wants")) {
        if !all.contains(&w) {
            all.push(w);
        }
    }
    write_kept_lines(&at.join("asked"), t!("common-unreadable-name-box-asked"), &all)
}

pub fn categories(name: &str) -> String {
    categories_in(&folder(name).join("files"))
}

fn categories_in(files: &Path) -> String {
    std::fs::read_dir(files.join("usr/share/applications")).into_iter().flatten().flatten()
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .flat_map(|t| t.lines().filter_map(|l| l.strip_prefix("Categories=").map(String::from)).collect::<Vec<_>>())
        .collect::<Vec<_>>().join(";")
}

pub fn carried(name: &str) -> Vec<(String, String, String)> {
    lines_at(&folder(name).join("packages")).iter().filter_map(|l| {
        let mut w = l.split_whitespace();
        Some((w.next()?.to_string(), w.next()?.to_string(), w.next().unwrap_or("").to_string()))
    }).collect()
}
