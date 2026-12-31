//! Debian's own desktop apps, read from the DEP-11 lists apt fetches (the appstream package asks it to), for Apps to search and install.

use std::collections::HashSet;
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::common::apt_choice::valid_name;

pub const LISTS: &str = "/var/lib/apt/lists";
const ICON_ROOTS: [&str; 2] = ["/var/lib/swcatalog/icons", "/var/lib/app-info/icons"];
const ICON_SIZES: [&str; 3] = ["64x64", "128x128", "48x48"];

const DEBIAN_ORIGIN: &str = "debian-";
const MOST_FILES: usize = 64;
const MOST_PACKED: u64 = 64 << 20;
const MOST_READ: u64 = 512 << 20;
const MOST_LINE: usize = 16 << 10;
const MOST_APPS: usize = 20_000;
const MOST_NAME: usize = 120;
const MOST_SUMMARY: usize = 300;
const MOST_CATEGORIES: usize = 16;
const MOST_KEYWORDS: usize = 32;
const MOST_WORD: usize = 64;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DebianApp {
    pub package: String,
    pub name: String,
    pub summary: String,
    pub categories: Vec<String>,
    pub icon: String,
    pub desktop: String,
    hay: String,
}

impl DebianApp {
    pub fn matches(&self, words: &[String]) -> bool {
        words.iter().all(|w| self.hay.contains(w.as_str()))
    }

    #[cfg(test)]
    pub fn made_up(package: &str, name: &str, categories: &[&str]) -> DebianApp {
        let mut a = DebianApp { package: package.into(), name: name.into(), summary: format!("{name} for everyone"),
                                categories: categories.iter().map(|c| c.to_string()).collect(), ..Default::default() };
        a.hay = hay_of(&a, &[]);
        a
    }

    #[cfg(test)]
    pub fn made_up_about(package: &str, name: &str, categories: &[&str], summary: &str) -> DebianApp {
        let mut a = DebianApp::made_up(package, name, categories);
        a.summary = summary.into();
        a.hay = hay_of(&a, &[]);
        a
    }
}

fn hay_of(a: &DebianApp, keywords: &[String]) -> String {
    format!("{} {} {} {}", a.name, a.summary, a.package, keywords.join(" ")).to_lowercase()
}

pub type Stamp = Vec<(PathBuf, u64, Option<SystemTime>)>;

pub fn files_in(dir: &Path) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut all: Vec<PathBuf> = read.flatten().map(|e| e.path()).filter(|p| {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        name.contains("_dep11_Components-") && (name.ends_with(".yml.gz") || name.ends_with(".yml"))
    }).take(MOST_FILES).collect();
    all.sort_by_key(|p| (p.to_string_lossy().contains("backports"), p.clone()));
    all
}

pub fn stamp(dir: &Path) -> Stamp {
    files_in(dir).into_iter().map(|p| {
        let meta = std::fs::symlink_metadata(&p).ok();
        let (len, when) = meta.map_or((0, None), |m| (m.len(), m.modified().ok()));
        (p, len, when)
    }).collect()
}

pub fn read_from(dir: &Path, icon_roots: &[PathBuf]) -> Vec<DebianApp> {
    let mut apps = Vec::new();
    let mut seen = HashSet::new();
    for file in files_in(dir) {
        if apps.len() >= MOST_APPS {
            break;
        }
        let Some(reader) = open(&file) else { continue };
        read_one(reader, icon_roots, &mut apps, &mut seen);
    }
    apps.sort_by_cached_key(|a| a.name.to_lowercase());
    apps
}

pub fn read() -> Vec<DebianApp> {
    read_from(Path::new(LISTS), &ICON_ROOTS.map(PathBuf::from))
}

pub fn listed(dir: &Path, package: &str) -> bool {
    valid_name(package) && read_from(dir, &[]).iter().any(|a| a.package == package)
}

fn open(file: &Path) -> Option<Box<dyn BufRead>> {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    let f = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW).open(file).ok()?;
    let meta = f.metadata().ok()?;
    if !meta.is_file() || meta.len() > MOST_PACKED {
        return None;
    }
    let packed = file.extension().is_some_and(|e| e == "gz");
    Some(if packed {
        Box::new(std::io::BufReader::new(flate2::read::GzDecoder::new(f).take(MOST_READ)))
    } else {
        Box::new(std::io::BufReader::new(f.take(MOST_READ)))
    })
}

fn next_line(r: &mut dyn BufRead, line: &mut Vec<u8>) -> Option<bool> {
    line.clear();
    let (mut whole, mut any) = (true, false);
    loop {
        let buf = r.fill_buf().ok()?;
        if buf.is_empty() {
            return any.then_some(whole);
        }
        any = true;
        let (take, end) = buf.iter().position(|b| *b == b'\n').map_or((buf.len(), false), |i| (i + 1, true));
        if whole && line.len() + take <= MOST_LINE {
            line.extend_from_slice(&buf[..take]);
        } else {
            whole = false;
            line.clear();
        }
        r.consume(take);
        if end {
            return Some(whole);
        }
    }
}

#[derive(Default)]
struct Reading {
    origin: String,
    kind: String,
    app: DebianApp,
    keywords: Vec<String>,
    cached: Vec<(String, String)>,
    stock: String,
    top: String,
    sub: String,
}

fn read_one(mut r: Box<dyn BufRead>, icon_roots: &[PathBuf], apps: &mut Vec<DebianApp>, seen: &mut HashSet<String>) {
    let mut at = Reading::default();
    let mut line = Vec::new();
    while let Some(whole) = next_line(&mut *r, &mut line) {
        if apps.len() >= MOST_APPS {
            return;
        }
        let Ok(text) = std::str::from_utf8(&line) else { continue };
        let text = text.trim_end_matches(['\n', '\r']);
        if text.starts_with("---") {
            at.finish(icon_roots, apps, seen);
        } else if whole {
            at.line(text);
        }
    }
    at.finish(icon_roots, apps, seen);
}

impl Reading {
    fn line(&mut self, text: &str) {
        let indented = text.starts_with(' ');
        let trimmed = text.trim();
        if let Some(item) = trimmed.strip_prefix("- ") {
            return self.item(item.trim());
        }
        let Some((key, value)) = trimmed.split_once(':') else { return };
        let value = scalar(value);
        if !indented {
            self.top = key.to_string();
            self.sub.clear();
            match key {
                "Origin" => self.origin = value,
                "Type" => self.kind = value,
                "Package" => self.app.package = value,
                _ => {}
            }
            return;
        }
        match (self.top.as_str(), key) {
            ("Name", "C") => self.app.name = capped(value, MOST_NAME),
            ("Summary", "C") => self.app.summary = capped(value, MOST_SUMMARY),
            ("Icon", "stock") => self.stock = value,
            ("Icon", "width") if self.sub == "cached" => {
                if let Some(last) = self.cached.last_mut() {
                    last.1 = value;
                }
            }
            ("Icon", "name") if self.sub == "cached" => self.cached.push((value, String::new())),
            _ if value.is_empty() => self.sub = key.to_string(),
            _ => {}
        }
    }

    fn item(&mut self, item: &str) {
        match (self.top.as_str(), self.sub.as_str()) {
            ("Categories", _) if self.app.categories.len() < MOST_CATEGORIES => self.app.categories.push(capped(scalar(item), MOST_WORD)),
            ("Keywords", "C") if self.keywords.len() < MOST_KEYWORDS => self.keywords.push(capped(scalar(item), MOST_WORD)),
            ("Launchable", "desktop-id") if self.app.desktop.is_empty() => {
                let id = scalar(item);
                self.app.desktop = id.strip_suffix(".desktop").unwrap_or(&id).to_string();
            }
            ("Icon", "cached") => {
                if let Some(("name", v)) = item.split_once(':') {
                    self.cached.push((scalar(v), String::new()));
                }
            }
            _ => {}
        }
    }

    fn finish(&mut self, icon_roots: &[PathBuf], apps: &mut Vec<DebianApp>, seen: &mut HashSet<String>) {
        let mut done = std::mem::replace(self, Reading { origin: self.origin.clone(), ..Default::default() });
        let mut app = std::mem::take(&mut done.app);
        if !done.origin.starts_with(DEBIAN_ORIGIN) || done.kind != "desktop-application" || app.name.trim().is_empty() || !valid_name(&app.package) || !seen.insert(app.package.clone()) {
            return;
        }
        if !plain(&app.desktop) {
            app.desktop.clear();
        }
        app.icon = done.icon(icon_roots);
        app.hay = hay_of(&app, &done.keywords);
        apps.push(app);
    }

    fn icon(&self, roots: &[PathBuf]) -> String {
        let named = |size: &str| self.cached.iter().find(|(n, w)| !n.is_empty() && size == format!("{w}x{w}")).map(|(n, _)| n.as_str());
        let first = self.cached.iter().map(|(n, _)| n.as_str()).find(|n| !n.is_empty());
        if plain(&self.origin) {
            for size in ICON_SIZES {
                let Some(name) = named(size).or(first).filter(|n| plain(n)) else { break };
                for root in roots {
                    let path = root.join(&self.origin).join(size).join(name);
                    if path.symlink_metadata().is_ok_and(|m| m.is_file()) {
                        return path.to_string_lossy().into_owned();
                    }
                }
            }
        }
        if plain(&self.stock) { self.stock.clone() } else { String::new() }
    }
}

fn plain(name: &str) -> bool {
    !name.is_empty() && name.len() <= 255 && !name.starts_with('.')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._+-@".contains(&b))
}

fn capped(text: String, most: usize) -> String {
    match text.char_indices().nth(most) {
        Some((at, _)) => text[..at].to_string(),
        None => text,
    }
}

fn scalar(raw: &str) -> String {
    let raw = raw.trim();
    if let Some(inner) = raw.strip_prefix('\'').and_then(|r| r.strip_suffix('\'')) {
        return inner.replace("''", "'");
    }
    if let Some(inner) = raw.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        return inner.replace("\\\"", "\"").replace("\\\\", "\\");
    }
    if raw.starts_with(['|', '>']) {
        return String::new();
    }
    raw.chars().filter(|c| !c.is_control()).collect()
}

pub fn installed() -> HashSet<String> {
    let out = crate::common::run::text(&["dpkg-query", "-W", "-f=${db:Status-Abbrev}\t${Package}\n"]);
    installed_in(&out)
}

fn installed_in(said: &str) -> HashSet<String> {
    said.lines().filter_map(|l| l.split_once('\t')).filter(|(state, _)| state.starts_with("ii"))
        .map(|(_, name)| name.trim().to_string()).filter(|n| valid_name(n)).collect()
}

pub fn dpkg_changed_at() -> Option<SystemTime> {
    std::fs::metadata("/var/lib/dpkg/status").and_then(|m| m.modified()).ok()
}

#[path = "debian_apps_tests.rs"]
#[cfg(test)]
mod debian_apps_tests;
