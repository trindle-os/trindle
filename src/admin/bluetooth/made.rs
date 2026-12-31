//! Root's own list of every bond its pairing step made, and what keeps BlueZ to it.

use std::path::{Path, PathBuf};

use super::super::{at, replace, Outcome};
use trindle_shared::hands_record::{address, BONDED};

const FOLDER: &str = "/var/lib/trindle/bluetooth";
const LIST: &str = "bonds";
const MOST: u64 = 64 * 1024;
const DIGEST: usize = 64;
const BUS_SHARED: &str = "/usr/share/dbus-1";
const BUS_LOCAL: &str = "/etc/dbus-1";
const OURS: &str = "trindle-bluez.conf";
const MOST_BUS_FILE: u64 = 1024 * 1024;
const MOST_ADAPTERS: u32 = 16;

pub(super) struct Found {
    pub(super) adapter: zbus::zvariant::OwnedObjectPath,
    pub(super) path: zbus::zvariant::OwnedObjectPath,
    pub(super) address: String,
    pub(super) digest: Option<String>,
    pub(super) kind: &'static str,
    pub(super) classic: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Listed {
    pub(super) address: String,
    pub(super) digest: String,
    pub(super) kind: String,
    pub(super) classic: bool,
    pub(super) made: bool,
}

const KINDS: [&str; 3] = ["keyboard", "mouse", "device"];
const MADE: [&str; 2] = ["kept", "made"];
const LINKS: [&str; 2] = ["le", "br-edr"];

impl Listed {
    pub(super) fn read(line: &str) -> Option<Listed> {
        let parts: Vec<&str> = line.split(' ').collect();
        let digest = parts.get(1).filter(|d| d.len() == DIGEST && d.bytes().all(|b| b.is_ascii_hexdigit()))?.to_string();
        let address = address(parts[0])?;
        match parts[..] {
            [_, _] => Some(Listed { address, digest, kind: String::new(), classic: false, made: false }),
            [_, _, kind, link, made] if KINDS.contains(&kind) && LINKS.contains(&link) && MADE.contains(&made) =>
                Some(Listed { address, digest, kind: kind.to_string(), classic: link == LINKS[1], made: made == MADE[1] }),
            _ => None,
        }
    }

    pub(super) fn text(&self) -> String {
        if self.kind.is_empty() {
            return [self.address.as_str(), " ", &self.digest, "\n"].concat();
        }
        [self.address.as_str(), " ", &self.digest, " ", &self.kind, " ", LINKS[usize::from(self.classic)], " ", MADE[usize::from(self.made)], "\n"].concat()
    }

    pub(super) fn at_the_screen(&self, classic: bool) -> bool {
        KINDS[..2].contains(&self.kind.as_str()) && (classic || !self.classic)
    }
}

pub(super) struct Held {
    _folder: std::fs::File,
}

pub(super) fn held() -> Result<Held, String> {
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let folder = at(FOLDER);
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    let dir = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(&folder).map_err(|e| e.to_string())?;
    // SAFETY: a lock asked on a folder held open for the call.
    if unsafe { libc::flock(dir.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(Held { _folder: dir })
}

pub(super) fn list() -> Option<Vec<Listed>> {
    use std::io::Read;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(at(FOLDER).join(LIST)).ok()?;
    let meta = file.metadata().ok()?;
    // SAFETY: asks the kernel for this process's own user id.
    if !meta.is_file() || meta.uid() != unsafe { libc::geteuid() } {
        return Some(Vec::new());
    }
    let mut text = String::new();
    // Unreadable as text, the list holds nothing, so every bond goes: the safe way to fail.
    let _ = file.take(MOST).read_to_string(&mut text);
    Some(text.lines().filter_map(Listed::read).collect())
}

fn write(list: &[Listed]) -> Outcome {
    let text: String = list.iter().map(Listed::text).collect();
    replace(&at(FOLDER).join(LIST), text.as_bytes(), 0o600)?;
    shown(list)
}

fn shown(list: &[Listed]) -> Outcome {
    use std::os::unix::fs::PermissionsExt;
    let folder = at(SHOWN);
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    let addresses: String = at_the_screen(list).map(|at| [at, "\n"].concat()).collect();
    replace(&at(BONDED), addresses.as_bytes(), 0o644)?;
    replace(&at(BUS_FILE), refusals(list.iter().map(|l| l.address.as_str())).as_bytes(), 0o644)?;
    if let Err(why) = super::reload_bus() {
        eprintln!("trindle-admin: the system bus was not told to read its files again, so its refusals for paired devices wait for its next reading: {why}");
    }
    Ok(())
}

fn at_the_screen(list: &[Listed]) -> impl Iterator<Item = &str> {
    let classic = super::classic_applied() == Some(true);
    list.iter().filter(move |l| l.at_the_screen(classic)).map(|l| l.address.as_str())
}

fn shown_as(list: &[Listed]) -> bool {
    // SAFETY: asks the kernel for this process's own user id.
    let shows = trindle_shared::hands_record::bonded_in(&at(BONDED), unsafe { libc::geteuid() });
    at(BUS_FILE).is_file() && at_the_screen(list).eq(shows.iter().map(String::as_str))
}

pub(super) const SHOWN: &str = "/var/lib/trindle/bluetooth-shown";

pub(super) const BUS_FILE: &str = "/var/lib/trindle/bluetooth-shown/bus.conf";

pub(super) fn refusals<'a>(bonded: impl Iterator<Item = &'a str>) -> String {
    let mut denies = String::new();
    for at in bonded.filter_map(address) {
        let dev = at.replace(':', "_");
        for n in 0..MOST_ADAPTERS {
            denies.push_str(&format!("    <deny send_destination=\"org.bluez\" send_interface=\"org.freedesktop.DBus.Properties\" send_member=\"Set\" send_path=\"/org/bluez/hci{n}/dev_{dev}\"/>\n"));
        }
    }
    ["<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-BUS Bus Configuration 1.0//EN\"\n \"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\">\n<busconfig>\n",
     "  <policy context=\"default\">\n", &denies, "  </policy>\n  <policy group=\"bluetooth\">\n", &denies, "  </policy>\n</busconfig>\n"].concat()
}

pub(super) fn forget(at: &str) -> Outcome {
    match list() {
        Some(mut list) if list.iter().any(|l| l.address == at) => {
            list.retain(|l| l.address != at);
            write(&list)
        }
        _ => Ok(()),
    }
}

pub(super) fn kept<'a>(found: &'a [Found], made: Option<&Listed>) -> Result<Vec<&'a Found>, String> {
    let as_found = |f: &Found| Some(Listed { address: f.address.clone(), digest: f.digest.clone()?, kind: f.kind.to_string(), classic: f.classic, made: false });
    let mut list = match list() {
        Some(list) => list,
        None => {
            let seed: Vec<Listed> = found.iter().filter_map(as_found).collect();
            eprintln!("trindle-admin: root's list of Bluetooth bonds starts with the {} BlueZ keeps", seed.len());
            write(&seed)?;
            seed
        }
    };
    let before = list.clone();
    if let Some(made) = made {
        list.retain(|l| l.address != made.address);
        list.push(made.clone());
    }
    list.retain(|l| !found.iter().any(|f| f.address == l.address && f.digest.as_ref() != Some(&l.digest)));
    for l in list.iter_mut().filter(|l| l.kind.is_empty()) {
        if let Some(f) = found.iter().filter(|f| f.address == l.address).find_map(as_found) {
            (l.kind, l.classic) = (f.kind, f.classic);
        }
    }
    if list != before {
        write(&list)?;
    } else if !shown_as(&list) {
        shown(&list)?;
    }
    Ok(unlisted(found, &list))
}

pub(super) fn unlisted<'a>(found: &'a [Found], list: &[Listed]) -> Vec<&'a Found> {
    found.iter().filter(|f| !f.digest.as_ref().is_some_and(|d| list.iter().any(|l| l.address == f.address && l.digest == *d))).collect()
}

#[derive(Debug, PartialEq)]
pub(super) enum Exposed {
    Adapter(u32),
    File(PathBuf, String),
}

impl Exposed {
    pub(super) fn log(&self) {
        match self {
            Exposed::Adapter(n) => eprintln!("trindle-admin: no Bluetooth device counts: adapter hci{n} is beyond the bus file's refusals"),
            Exposed::File(file, head) => eprintln!("trindle-admin: no Bluetooth device counts: {} lets {head} past the refusals for BlueZ", file.display()),
        }
    }
}

pub(super) fn exposed<'a>(adapters: impl Iterator<Item = &'a str>) -> Option<Exposed> {
    let beyond = adapters.filter_map(|p| p.strip_prefix("/org/bluez/hci")?.parse::<u32>().ok()).find(|n| *n >= MOST_ADAPTERS);
    if let Some(n) = beyond {
        return Some(Exposed::Adapter(n));
    }
    bus_files(&at(BUS_SHARED), &at(BUS_LOCAL)).into_iter().find_map(|(file, after)| opened_by(&file, after))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Read {
    First,
    Before,
    After,
}

pub(super) fn bus_files(shared: &Path, local: &Path) -> Vec<(PathBuf, Read)> {
    let folder = |dir: PathBuf| {
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir).map(|all| all.flatten().map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "conf") && p.file_name().is_some_and(|n| n != OURS)).collect()).unwrap_or_default();
        files.sort();
        files
    };
    let mut out = vec![(shared.join("system.conf"), Read::First), (local.join("system.conf"), Read::Before)];
    out.extend(folder(shared.join("system.d")).into_iter().map(|f| (f, Read::Before)));
    out.extend(folder(local.join("system.d")).into_iter().map(|f| (f, Read::After)));
    out.push((local.join("system-local.conf"), Read::After));
    out.into_iter().filter(|(f, _)| f.exists()).collect()
}

pub(super) fn opened_by(file: &Path, read: Read) -> Option<Exposed> {
    let after = read == Read::After;
    use quick_xml::events::Event;
    let exposed = |why: &str| Some(Exposed::File(file.to_path_buf(), why.to_string()));
    let unread = "something it cannot read";
    let Ok(meta) = std::fs::metadata(file) else { return exposed(unread) };
    let Some(text) = (meta.len() <= MOST_BUS_FILE).then(|| std::fs::read_to_string(file).ok()).flatten() else { return exposed(unread) };
    let mut reader = quick_xml::Reader::from_str(&text);
    let (mut policy, mut depth): (Option<Vec<(String, String)>>, usize) = (None, 0);
    loop {
        let (e, empty) = match reader.read_event() {
            Ok(Event::Eof) => return if depth == 0 { None } else { exposed(unread) },
            Err(_) => return exposed(unread),
            Ok(Event::End(e)) => {
                if e.name().as_ref() == b"policy" {
                    policy = None;
                }
                depth = depth.saturating_sub(1);
                continue;
            }
            Ok(Event::Start(e)) => {
                depth += 1;
                (e, false)
            }
            Ok(Event::Empty(e)) => (e, true),
            Ok(_) => continue,
        };
        let Some(attrs) = attributes(&e) else { return exposed(unread) };
        match e.name().as_ref() {
            b"include" | b"includedir" if read != Read::First => return exposed("another file"),
            b"policy" if !empty => policy = Some(attrs),
            b"allow" => {
                let Some(head) = &policy else { continue };
                let said = |k: &str, v: &str| head.iter().any(|(n, w)| n == k && w == v);
                let Some(agent) = opens(&attrs) else { continue };
                let before_ours = !after && !agent && (said("context", "default") || said("group", "bluetooth"));
                if !said("user", "root") && !said("user", "0") && !before_ours {
                    return exposed(&head.iter().map(|(n, v)| format!("{n}=\"{v}\"")).collect::<Vec<_>>().join(" "));
                }
            }
            _ => {}
        }
    }
}

fn attributes(e: &quick_xml::events::BytesStart) -> Option<Vec<(String, String)>> {
    e.attributes().map(|a| {
        let a = a.ok()?;
        let value = a.normalized_value(quick_xml::XmlVersion::Implicit1_0).ok()?;
        Some((String::from_utf8(a.key.as_ref().to_vec()).ok()?, value.into_owned()))
    }).collect()
}

fn opens(rule: &[(String, String)]) -> Option<bool> {
    let get = |k: &str| rule.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
    if !rule.iter().any(|(n, _)| n.starts_with("send_")) || !matches!(get("send_type"), None | Some("*" | "method_call")) {
        return None;
    }
    let (dest, prefix, iface) = (get("send_destination"), get("send_destination_prefix"), get("send_interface").filter(|i| *i != "*"));
    let anyone = prefix.is_none() && dest.is_none_or(|d| d == "*" || d.starts_with(':'));
    if iface.is_some_and(|i| i.starts_with("org.bluez.Agent")) || (anyone && iface.is_none()) {
        return Some(true);
    }
    let bluez = anyone || dest == Some(super::BLUEZ) || prefix.is_some_and(|p| super::BLUEZ.strip_prefix(p).is_some_and(|r| r.is_empty() || r.starts_with('.')));
    (bluez && iface.is_none_or(|i| i.starts_with(super::BLUEZ) || i == super::PROPERTIES)).then_some(false)
}
