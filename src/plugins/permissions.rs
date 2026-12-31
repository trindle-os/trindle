//! What a plugin is allowed.

use trindle_shared::hands_record::CONTROL_AND_CAPTURE;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use crate::common::firewall;
use crate::common::files::{read_text, write_text};
use crate::common::firewall::Door;
use crate::store::boxed;
use crate::toolkit::t;

use super::install::same_ports;
use super::manifest::{check, folder, folders, good_id, Plugin};

pub const PERMISSIONS: &[&str] = &[
    "network", "sound", "microphone", "files", "notifications", "background", "control", "capture", "listen", "copied",
    crate::common::summon::WORD, HOME_NETWORK, USB_DEVICES, crate::common::expand::WORD, ACCESSIBILITY, FLOAT, TYPE, SELECTION,
];

pub const HOME_NETWORK: &str = "home-network";
pub const USB_DEVICES: &str = "usb-devices";
pub const ACCESSIBILITY: &str = "accessibility";
pub const FLOAT: &str = "float";
pub const TYPE: &str = "type";
pub const SELECTION: &str = "selection";

const PRESET: &str = "preset";

pub fn preset_reader(folders: &Path, id: &str) {
    let at = folders.join(id);
    if !crate::common::own_hands::is_screen_reader_in(folders, id) || at.join(PRESET).exists() {
        return;
    }
    if write_text(&at.join(PRESET), "").is_err() {
        return;
    }
    if !["sound", ACCESSIBILITY].iter().all(|w| set_allow(&at, &[], w, true).is_ok()) {
        let _ = std::fs::remove_file(at.join(PRESET));
    }
}

pub fn installed() -> Vec<Plugin> {
    installed_in(&folders())
}

pub(super) fn installed_in(root: &Path) -> Vec<Plugin> {
    let mut all: Vec<Plugin> = std::fs::read_dir(root).into_iter().flatten().flatten()
        .filter_map(|e| check(&e.path().join("app")).ok().filter(|p| e.file_name() == p.id.as_str()))
        .collect();
    all.sort_by_key(|p| p.name.to_lowercase());
    all
}

pub fn find(id: &str) -> Option<Plugin> {
    find_in(&folders(), id)
}

pub(super) fn find_in(root: &Path, id: &str) -> Option<Plugin> {
    good_id(id).then(|| check(&root.join(id).join("app")).ok()).flatten().filter(|p| p.id == id)
}

pub fn allowed(p: &Plugin) -> Vec<String> {
    let mut all = saved(p);
    let (control, capture) = crate::common::own_helpers::record().steers(&p.id);
    all.retain(|a| (a != STEERING[0] || control) && (a != STEERING[1] || capture));
    all
}

fn saved(p: &Plugin) -> Vec<String> {
    boxed::allowed_at(&folder(&p.id), PERMISSIONS).into_iter().filter(|a| p.asks.contains(a)).collect()
}

pub fn may_record(id: &str) -> bool {
    may_record_in(&folders(), id)
}

pub(crate) fn may_record_in(root: &Path, id: &str) -> bool {
    has_now_in(root, id, boxed::mic::MICROPHONE)
}

pub fn may_play(id: &str) -> bool {
    may_play_in(&folders(), id)
}

pub(crate) fn may_play_in(root: &Path, id: &str) -> bool {
    has_now_in(root, id, "sound")
}

pub(super) fn has_now_in(root: &Path, id: &str, what: &str) -> bool {
    find_in(root, id).is_some_and(|p| p.asks.iter().any(|a| a == what) && !boxed::allowed_at(&root.join(id), &[what]).is_empty())
}

pub const STEERING: [&str; 2] = ["control", "capture"];

pub fn allowed_to_run(p: &Plugin) -> Vec<String> {
    only_listed(saved(p), &super::catalogue::listed_for(&p.id).unwrap_or_default())
}

fn only_listed(allowed: Vec<String>, listed: &[String]) -> Vec<String> {
    allowed.into_iter().filter(|a| !STEERING.contains(&a.as_str()) || listed.contains(a)).collect()
}

pub fn unlisted(p: &Plugin) -> Option<String> {
    let given: Vec<String> = allowed(p).into_iter().filter(|a| STEERING.contains(&a.as_str())).collect();
    if given.is_empty() {
        return None;
    }
    unlisted_words(&p.name, &given, super::catalogue::listed_for(&p.id).as_deref())
}

fn unlisted_words(name: &str, given: &[String], listed: Option<&[String]>) -> Option<String> {
    match listed {
        None => Some(t!("plugins-no-list", name = name)),
        Some(listed) if given.iter().any(|g| !listed.contains(g)) => Some(t!("plugins-not-listed", name = name)),
        Some(_) => None,
    }
}

pub fn all_unlisted(all: &[Plugin]) -> HashMap<String, String> {
    all.iter().filter_map(|p| Some((p.id.clone(), unlisted(p)?))).collect()
}

pub fn standing(p: &Plugin) -> (usize, usize) {
    let allowed = allowed(p);
    let asks: Vec<&String> = p.asks.iter().filter(|a| PERMISSIONS.contains(&a.as_str())).collect();
    (asks.len(), asks.iter().filter(|a| allowed.contains(a)).count())
}

pub fn needs_words(name: &str, asks: usize, allowed: usize) -> Option<String> {
    match (asks, allowed) {
        (0, _) => None,
        (n, a) if a >= n => None,
        (n, 0) => Some(t!("plugins-needs-none", name = name, n = n)),
        (n, a) => Some(t!("plugins-needs-some", name = name, a = a, n = n)),
    }
}

pub fn settled_words(asks: usize) -> String {
    t!("plugins-settled", n = asks)
}

pub fn allow_word() -> &'static str {
    t!("plugins-allow")
}
pub use crate::common::icons::CONFIRM_ICON as ALLOW_ICON;

pub fn ask_again(id: &str) -> bool {
    crate::common::run::spawn(&["trindle-plugin", "ask", id, "again"])
}

pub fn allow(id: &str, what: &str, on: bool) -> std::io::Result<()> {
    allow_for_press(id, what, on, crate::toolkit::window::press_now())
}

pub fn allow_for_press(id: &str, what: &str, on: bool, serial: Option<u32>) -> std::io::Result<()> {
    if STEERING.contains(&what) {
        steer(id, &[what], on, serial)?;
    }
    let ports = find(id).map(|p| p.listen).unwrap_or_default();
    set_allow(&folder(id), &ports, what, on)
}

pub fn allow_steering(id: &str, whats: &[&str], serial: Option<u32>) -> std::io::Result<()> {
    steer(id, whats, true, serial)
}

fn steer(id: &str, whats: &[&str], on: bool, serial: Option<u32>) -> std::io::Result<()> {
    use super::press_asks::{self, Steers};
    let refused = || std::io::Error::new(std::io::ErrorKind::PermissionDenied, "not the person's own press");
    let serial = serial.unwrap_or(0);
    let of = |told: (Steers, Steers), what: &str| if what == STEERING[0] { told.0 } else { told.1 };
    let now = press_asks::ask_steering(serial, id, whats, on)?;
    if whats.iter().any(|w| (of(now, w) == Steers::No && on) || (of(now, w) == Steers::Yes && !on)) {
        return Err(refused());
    }
    let waiting: Vec<&str> = whats.iter().copied().filter(|w| of(now, w) == Steers::Waiting).collect();
    let needed: Vec<&str> = whats.iter().copied().filter(|w| !(on && of(now, w) == Steers::Yes && kept_by_root(id, w))).collect();
    let take = || {
        if waiting.is_empty() {
            return Ok(());
        }
        let told = press_asks::ask_steering(serial, id, whats, true)?;
        if whats.iter().any(|w| of(told, w) != Steers::Yes) {
            return Err(refused());
        }
        Ok(())
    };
    let done = match needed[..] {
        [] => take(),
        [what] => keep_at_root(id, what, what, on, take),
        _ => keep_at_root(id, STEERING[0], CONTROL_AND_CAPTURE, on, take),
    };
    if done.is_err() && !waiting.is_empty() {
        let _ = press_asks::ask_steering(0, id, &waiting, false);
    }
    done
}

fn take_after(step: Result<(), String>, taken: impl FnOnce() -> std::io::Result<()>) -> std::io::Result<()> {
    step.map_err(std::io::Error::other)?;
    taken()
}

fn keep_at_root(id: &str, what: &str, keep: &str, on: bool, taken: impl FnOnce() -> std::io::Result<()>) -> std::io::Result<()> {
    if keep == CONTROL_AND_CAPTURE || kept_by_root(id, what) != on {
        let words = super::press_asks::keep_words(keep, Some(id), on);
        return if on { admin_held(&words, taken) } else { take_after(admin(&words), taken) };
    }
    if !on {
        return taken();
    }
    use crate::common::password_ask::{ask, shown, Guard};
    let g = if what == STEERING[0] { Guard::Control } else { Guard::Capture };
    let name = find(id).map_or_else(|| id.to_string(), |p| p.name);
    take_after(ask(g, &shown(&name)).map(|_| ()), taken)
}

fn kept_by_root(id: &str, what: &str) -> bool {
    let (control, capture) = crate::common::own_helpers::record().steers(id);
    if what == STEERING[0] { control } else { capture }
}

pub(super) const GRANTED: &str = "listening";

pub(super) fn set_allow(at: &Path, ports: &[Door], what: &str, on: bool) -> std::io::Result<()> {
    boxed::allow_with(at, PERMISSIONS, what, on, || {
        if what != "listen" {
            return Ok(());
        }
        if on {
            return write_text(&at.join(GRANTED), &granted_text(ports));
        }
        let _ = std::fs::remove_file(at.join(GRANTED));
        Ok(())
    })
}

pub(super) fn granted_text(ports: &[Door]) -> String {
    let mut all = ports.to_vec();
    all.sort();
    all.iter().fold(String::new(), |mut s, d| { let _ = writeln!(s, "{d}"); s })
}

pub fn open_ports(p: &Plugin, allowed: &[String]) -> Vec<Door> {
    let has = |k: &str| allowed.iter().any(|a| a == k);
    if has("listen") && has("network") { p.listen.clone() } else { Vec::new() }
}

pub(super) fn my_uid() -> u32 {
    // SAFETY: getuid only reads this process's own user number and cannot fail.
    unsafe { libc::getuid() }
}

pub(super) fn entitled(id: &str) -> bool {
    let me = my_uid();
    firewall::entitled().iter().any(|e| e.uid == me && e.id == id)
}

pub fn listen_refusal(p: &Plugin) -> Option<String> {
    if p.listen.is_empty() {
        return None;
    }
    let me = my_uid();
    let all = firewall::with(&firewall::without(&firewall::entitled(), me, &p.id), me, &p.id);
    let read = |e: &firewall::Entitled| -> Result<Vec<Door>, String> {
        if e.uid != me {
            return Ok(Vec::new());
        }
        if e.id == p.id { Ok(p.listen.clone()) } else { find(&e.id).map(|o| o.listen).ok_or_else(|| t!("plugins-not-installed").to_string()) }
    };
    let name = |id: &str| find(id).map_or_else(|| t!("plugins-another-plugin").to_string(), |o| o.name);
    firewall::derive(&all, &read).into_iter().find(|(e, _)| e.uid == me && e.id == p.id)
        .and_then(|(_, r)| r.err()).map(|r| r.words(&name))
}

pub fn firewall_apply(id: &str) -> Result<(), String> {
    let p = find(id).ok_or(t!("plugins-that-not-installed"))?;
    let wanted = !open_ports(&p, &allowed(&p)).is_empty();
    match (wanted, entitled(id)) {
        (true, false) => admin(&["firewall-plugin", id]),
        (false, true) => admin(&["firewall-plugin-close", id]),
        _ => Ok(()),
    }
}

pub(super) fn firewall_said(opening: bool, why: &str, put_off: Result<(), String>) -> String {
    if put_off.is_ok() && crate::common::refused::closed_box(why) {
        return t!("polkit-ask-not-given").to_string();
    }
    let why = why.trim().trim_end_matches('.');
    match (opening, put_off) {
        (false, _) => t!("plugins-ports-not-closed", why = why).to_string(),
        (true, Ok(())) => t!("plugins-ports-not-opened", why = why).to_string(),
        (true, Err(kept)) => t!("plugins-ports-not-opened-kept", why = why, kept = kept.trim().trim_end_matches('.')).to_string(),
    }
}

pub(super) fn admin(args: &[&str]) -> Result<(), String> {
    #[cfg(test)]
    if let Some(kept) = super::press_asks::stand::root(args) {
        return kept;
    }
    let mut argv: Vec<String> = vec![crate::common::system_programs::PKEXEC.into(), crate::common::run::admin_helper()];
    argv.extend(args.iter().map(|a| a.to_string()));
    let (ok, _, err) = crate::common::run::captured(&argv, None);
    if ok { Ok(()) } else { Err(crate::common::run::admin_error(&err)) }
}

fn admin_held(args: &[&str], taken: impl FnOnce() -> std::io::Result<()>) -> std::io::Result<()> {
    #[cfg(test)]
    let taken = match super::press_asks::stand::root_held(args, taken) {
        Ok(kept) => return kept,
        Err(taken) => taken,
    };
    let mut argv: Vec<String> = vec![crate::common::system_programs::PKEXEC.into(), crate::common::run::admin_helper()];
    argv.extend(args.iter().map(|a| a.to_string()));
    argv.push(trindle_shared::hands_record::HELD.into());
    crate::common::run::held(&argv, taken)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotGiven {
    pub keys: Vec<String>,
    pub why: String,
    pub press: bool,
}

pub fn give(id: &str, changes: &[(&str, bool)], serial: Option<u32>) -> Option<NotGiven> {
    let had = find(id).map(|p| allowed(&p)).unwrap_or_default();
    let mut not: Option<NotGiven> = None;
    let mut missed = |keys: &[&str], why: String| {
        let n = not.get_or_insert_with(|| NotGiven { keys: Vec::new(), why, press: false });
        n.keys.extend(keys.iter().map(|k| k.to_string()));
    };
    let saved = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::Other => crate::common::password_ask::said(e.to_string()),
        _ => t!("plugins-not-saved", why = e.to_string()).to_string(),
    };
    let steering: Vec<&str> = changes.iter().filter(|(k, on)| *on && STEERING.contains(k)).map(|(k, _)| *k).collect();
    let mut ungiven: Vec<&str> = Vec::new();
    if !steering.is_empty() {
        match allow_steering(id, &steering, serial) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                let keys = steering.iter().map(|k| k.to_string()).collect();
                return Some(NotGiven { keys, why: t!("greeter-press-again").into(), press: true });
            }
            Err(e) => {
                missed(&steering, saved(e));
                ungiven = steering;
            }
        }
    }
    for &(key, on) in changes.iter().filter(|(k, _)| !ungiven.contains(k)) {
        if let Err(e) = allow_for_press(id, key, on, serial) {
            missed(&[key], saved(e));
        }
    }
    let ports: Vec<(&str, bool)> = changes.iter().copied().filter(|(k, _)| matches!(*k, "listen" | "network")).collect();
    if let Err((keys, why)) = fit_ports(id, &ports, &had) {
        missed(&keys, why);
    }
    not
}

fn fit_ports<'a>(id: &str, ports: &[(&'a str, bool)], had: &[String]) -> Result<(), (Vec<&'a str>, String)> {
    let Some(p) = find(id).filter(|p| !ports.is_empty() && !p.listen.is_empty()) else { return Ok(()) };
    let opening = !open_ports(&p, &allowed(&p)).is_empty();
    let done = match listen_refusal(&p).filter(|_| opening) {
        Some(why) => Err(why),
        None => firewall_apply(id),
    };
    let Err(why) = done else { return Ok(()) };
    if opening {
        let put_off = allow(id, "listen", false).map_err(|e| e.to_string());
        return Err((vec!["listen"], firewall_said(true, &why, put_off)));
    }
    let mut back = Vec::new();
    let mut put_back = Ok(());
    for &(key, _) in ports.iter().filter(|(k, on)| !on && had.iter().any(|h| h == k)) {
        put_back = put_back.and(allow(id, key, true).map_err(|e| e.to_string()));
        back.push(key);
    }
    Err((back, firewall_said(false, &why, put_back)))
}

pub fn asked(id: &str) -> Vec<String> {
    read_text(folder(id).join("asked")).lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
}

pub fn mark_asked(p: &Plugin) -> std::io::Result<()> {
    mark_asked_in(&folder(&p.id).join("asked"), &p.asks)
}

pub(crate) fn mark_asked_in(file: &Path, asks: &[String]) -> std::io::Result<()> {
    let mut all: Vec<String> = crate::common::files::read_small(file)?
        .lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect();
    for a in asks {
        if !all.contains(a) {
            all.push(a.clone());
        }
    }
    write_text(file, &all.iter().fold(String::new(), |mut s, a| { let _ = writeln!(s, "{a}"); s }))
}

pub fn asks_more(old: &Plugin, asks: &[String], listen: Option<&[Door]>) -> Vec<String> {
    let mut more: Vec<String> = asks.iter().filter(|a| !old.asks.contains(a))
        .map(|a| crate::common::access::ask(a).name.to_string()).collect();
    if listen.is_some_and(|l| !same_ports(&old.listen, l)) {
        more.push(other_ports().into());
    }
    more
}

pub(super) fn other_ports() -> &'static str {
    t!("plugins-other-ports")
}

#[cfg(test)]
mod tests;
