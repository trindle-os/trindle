//! The names a boxed app may own on the session bus.

use std::collections::BTreeSet;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use zbus::blocking::Connection;

use super::launchers::{own_file, read_at_most};
use super::{MARK, docs::WAIT};

pub const MOST_NAMES: usize = 8;
const NAME_MOST: usize = 255;
const FILE_MOST: u64 = 64 * 1024;
const FILES_MOST: usize = 5000;

const FAMILIES: [&str; 39] = [
    "org.freedesktop", "org.trindle", "io.github.trindle_os", "org.a11y", "org.bluez", "org.pulseaudio", "org.pipewire",
    "org.mpris", "org.gtk", "org.flatpak", "ca.desrt", "com.canonical", "org.fcitx", "org.ayatana", "org.gnome.shell",
    "org.gnome.sessionmanager", "org.gnome.settingsdaemon", "org.gnome.mutter", "org.gnome.screensaver",
    "org.gnome.settings", "org.gnome.evolution.dataserver", "org.gnome.onlineaccounts", "org.gnome.identity",
    "org.gnome.displaymanager", "org.gnome.gconf", "org.xfce.xfconf", "org.xfce.sessionmanager", "org.xfce.panel",
    "org.mate.sessionmanager", "org.mate.settingsdaemon", "org.gnome.controlcenter", "org.wayland",
    "org.systemd", "org.ibus", "org.maliit", "org.opensuse",
    "org.gimp.gimp.ui", "org.atheme.audacious", "im.pidgin.purple.purpleservice",
];

const BEGINNINGS: [&str; 17] = [
    "org.kde.statusnotifier", "org.kde.kded", "org.kde.kwin", "org.kde.kglobalaccel", "org.kde.klauncher", "org.kde.plasma",
    "org.kde.activitymanager", "org.kde.kiod", "org.kde.kpasswdserver", "org.kde.kscreen", "org.kde.klipper", "org.kde.osd",
    "org.kde.ksm",
    "org.xfce.terminal", "org.mate.terminal.display", "net.tenshu.terminator2",
    "org.libreoffice.libreofficeipc",
];

const MOZILLA: &str = "org.mozilla.";
const KATE: &str = "org.kde.kate";
const PROGRAM_PARTS: usize = 3;

const WORDS: [&str; 8] = ["kwallet", "keyring", "secret", "portal", "polkit", "screensaver", "pinentry", "password"];

pub(super) fn well_formed(name: &str) -> bool {
    name.len() <= NAME_MOST && name.contains('.') && name.split('.').all(|part| {
        part.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_' || c == '-')
            && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    })
}

fn trusted(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    FAMILIES.iter().any(|f| name.strip_prefix(f).is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '-'])))
        || BEGINNINGS.iter().any(|b| name.starts_with(b)) || WORDS.iter().any(|w| name.contains(w))
        || name.strip_prefix(MOZILLA).is_some_and(|rest| rest.contains('.'))
        || name.strip_prefix(KATE).is_some_and(|rest| !rest.is_empty() && !rest.starts_with('-'))
}

fn made_from(name: &str, taken: &BTreeSet<String>) -> bool {
    let name = name.to_ascii_lowercase();
    taken.contains(&name) || name.match_indices(['.', '-', '_']).map(|(at, _)| &name[..at])
        .any(|base| base.split('.').count() >= PROGRAM_PARTS && taken.contains(base))
}

fn files_of(folder: &Path, kind: &str) -> Vec<PathBuf> {
    std::fs::read_dir(folder).into_iter().flatten().flatten().take(FILES_MOST).map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == kind)).collect()
}

fn stem(path: &Path) -> Option<String> {
    Some(path.file_stem()?.to_str()?.to_string())
}

fn service_name(text: &str) -> Option<String> {
    text.lines().find_map(|l| l.trim().strip_prefix("Name")?.trim_start().strip_prefix('=').map(|n| n.trim().to_string()))
}

#[derive(Debug, Default, PartialEq)]
pub struct Wanted {
    pub launchers: BTreeSet<String>,
    pub asked: Vec<String>,
    pub services: BTreeSet<String>,
}

pub fn wanted(at: &Path) -> Wanted {
    let files = at.join("files");
    let launchers = files_of(&files.join("usr/share/applications"), "desktop").iter().filter_map(|p| stem(p))
        .filter(|n| well_formed(n)).chain(image_names(at)).collect();
    let services = files_of(&files.join("usr/share/dbus-1/services"), "service").iter()
        .filter_map(|p| service_name(&read_at_most(&own_file(&files, p)?, FILE_MOST)?)).filter(|n| well_formed(n)).collect();
    Wanted { launchers, asked: asked(at), services }
}

const ASKED_AT: &str = "bus-names-asked";

fn asked(at: &Path) -> Vec<String> {
    read_at_most(&at.join(ASKED_AT), FILE_MOST).unwrap_or_default().lines().filter(|n| well_formed(n)).take(MOST_NAMES).map(str::to_string).collect()
}

pub fn keep_given(at: &Path, given: &[String]) {
    let before = asked(at);
    if given.iter().all(|n| before.contains(n)) {
        return;
    }
    let all: Vec<&str> = given.iter().chain(before.iter().filter(|n| !given.contains(n))).map(String::as_str).take(MOST_NAMES).collect();
    let path = at.join(ASKED_AT);
    if let Err(e) = crate::common::files::write_text(&path, &(all.join("\n") + "\n")) {
        eprintln!("trindle-boxed: {}: {e}", path.display());
    }
}

const KEPT_AT: &str = "bus-names";

fn image_names(at: &Path) -> Vec<String> {
    read_at_most(&at.join(KEPT_AT), FILE_MOST).unwrap_or_default().lines().skip(1).filter(|n| well_formed(n)).map(str::to_string).collect()
}

pub fn keep_wanted(at: &Path, file: &Path, launchers: impl FnOnce() -> Vec<String>) {
    use std::os::unix::fs::MetadataExt;
    let Ok(m) = std::fs::metadata(file) else { return };
    let which = format!("{} {} {} {}", m.dev(), m.ino(), m.len(), m.mtime_nsec().wrapping_add(m.mtime()));
    let path = at.join(KEPT_AT);
    if read_at_most(&path, FILE_MOST).is_some_and(|t| t.lines().next() == Some(which.as_str())) {
        return;
    }
    let names: Vec<String> = launchers().iter().filter_map(|f| f.strip_suffix(".desktop").filter(|n| well_formed(n)).map(str::to_string))
        .take(MOST_NAMES + 1).collect();
    if let Err(e) = crate::common::files::write_text(&path, &format!("{which}\n{}\n", names.join("\n"))) {
        eprintln!("trindle-boxed: {}: {e}", path.display());
    }
}

pub struct Places {
    pub launchers: Vec<PathBuf>,
    pub services: Vec<PathBuf>,
    pub boxes: Vec<PathBuf>,
}

impl Places {
    pub fn here(at: &Path) -> Places {
        let launchers = crate::common::apps::app_dirs();
        let services = launchers.iter().filter_map(|d| Some(d.parent()?.join("dbus-1/services")))
            .chain([crate::store::pulse_guard::runtime_dir().join("dbus-1/services")]).collect();
        let boxes = [super::folders(), crate::store::loose::root()].iter().flat_map(std::fs::read_dir).flatten().flatten()
            .map(|e| e.path()).filter(|p| p != at).collect();
        Places { launchers, services, boxes }
    }

    fn taken(&self, app_id: &str) -> BTreeSet<String> {
        let mark = format!("{MARK}{app_id}");
        let ours = |p: &Path| read_at_most(p, FILE_MOST).is_some_and(|t| t.lines().any(|l| l.trim() == mark));
        let launchers = self.launchers.iter().filter(|d| !d.ends_with("flatpak/exports/share/applications")).flat_map(|d| files_of(d, "desktop")).filter(|p| !ours(p)).filter_map(|p| stem(&p));
        let services = self.services.iter().flat_map(|d| files_of(d, "service")).filter_map(|p| service_name(&read_at_most(&p, FILE_MOST)?));
        launchers.chain(services).map(|n| n.to_ascii_lowercase()).collect()
    }

    fn kept(&self) -> BTreeSet<String> {
        self.boxes.iter().flat_map(|at| asked(at)).map(|n| n.to_ascii_lowercase()).collect()
    }
}

pub fn may_own(wanted: &Wanted, app_id: &str, places: &Places, bus: &Connection, held: &Path) -> Result<Vec<String>, String> {
    if wanted.launchers.len() > MOST_NAMES {
        return Err(format!("it has {} names for the bus, more than {MOST_NAMES}", wanted.launchers.len()));
    }
    let (taken, kept) = (places.taken(app_id), places.kept());
    let free = |name: &String| {
        if trusted(name) {
            return Err(format!("{name} is a name other programs trust"));
        }
        if made_from(name, &taken) || kept.contains(&name.to_ascii_lowercase()) {
            return Err(format!("{name} is another program's name"));
        }
        match owner(bus, name)? {
            Some(owner) if !Held::is_box_of(held, owner, app_id) => Err(format!("{name} is in use by another program")),
            _ => Ok(name.clone()),
        }
    };
    let mut own = wanted.launchers.iter().map(free).collect::<Result<Vec<_>, _>>()?;
    for name in wanted.asked.iter().chain(&wanted.services) {
        if own.len() < MOST_NAMES && !own.contains(name) {
            own.extend(free(name));
        }
    }
    Ok(own)
}

fn owner(bus: &Connection, name: &str) -> Result<Option<u32>, String> {
    let dbus = zbus::blocking::fdo::DBusProxy::new(bus).map_err(|e| e.to_string())?;
    let bus_name = zbus::names::BusName::try_from(name).map_err(|e| e.to_string())?;
    if !dbus.name_has_owner(bus_name.clone()).map_err(|e| e.to_string())? {
        return Ok(None);
    }
    dbus.get_connection_unix_process_id(bus_name).map(Some).map_err(|e| e.to_string())
}

pub fn bus() -> Result<Connection, String> {
    zbus::blocking::connection::Builder::session().and_then(|b| b.method_timeout(WAIT).build()).map_err(|e| e.to_string())
}

pub struct Held {
    path: PathBuf,
    _lock: std::fs::File,
}

impl Held {
    pub fn keep(folder: &Path, proxy: u32, app_id: &str) -> std::io::Result<Held> {
        use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
        std::fs::DirBuilder::new().recursive(true).mode(0o700).create(folder)?;
        let path = folder.join(proxy.to_string());
        let mut file = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).mode(0o600)
            .custom_flags(libc::O_NOFOLLOW).open(&path)?;
        if !lock(&file) {
            return Err(std::io::ErrorKind::WouldBlock.into());
        }
        file.set_len(0)?;
        file.write_all(app_id.as_bytes())?;
        Ok(Held { path, _lock: file })
    }

    fn is_box_of(folder: &Path, proxy: u32, app_id: &str) -> bool {
        let path = folder.join(proxy.to_string());
        let Ok(file) = std::fs::File::open(&path) else { return false };
        !lock(&file) && read_at_most(&path, FILE_MOST).is_some_and(|t| t == app_id)
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn lock(file: &std::fs::File) -> bool {
    // SAFETY: flock only takes or refuses the lock on the descriptor it is given.
    unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) == 0 }
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
