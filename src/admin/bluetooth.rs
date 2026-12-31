//! Bluetooth's risky steps, as root.

mod agent;
mod made;
mod shown;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use zbus::blocking::Connection;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

use super::{at, gone, replace, Outcome};
use crate::toolkit::t;
use crate::common::rfkill::{self, Radio};
use trindle_shared::hands_record::{address, read_to_change, settled, Bond, Record, BLUETOOTH, CHECKED, FOLDER};

const BLUEZ: &str = "org.bluez";
const ADAPTER: &str = "org.bluez.Adapter1";
const DEVICE: &str = "org.bluez.Device1";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const KEPT: &str = "/var/lib/bluetooth";
const WAIT: Duration = Duration::from_secs(90);
#[cfg(not(test))]
const FIND_TURNS: u32 = 60;
#[cfg(not(test))]
const FIND_TURN: Duration = Duration::from_millis(500);
#[cfg(test)]
const FIND_TURNS: u32 = 2;
#[cfg(test)]
const FIND_TURN: Duration = Duration::ZERO;
const MOST_INFO: u64 = 64 * 1024;
const MOST_FOLDERS: usize = 64;
const KEY_SECTIONS: [&str; 4] = ["LinkKey", "LongTermKey", "PeripheralLongTermKey", "SlaveLongTermKey"];
const AUTHENTICATED_LINK: [&str; 2] = ["5", "8"];
const AUTHENTICATED_LTK: &str = "3";

type Objects = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>;

struct Device {
    path: OwnedObjectPath,
    adapter: OwnedObjectPath,
    paired: bool,
    name: String,
    kind: &'static str,
    heard: bool,
    flags: Option<u8>,
}

impl Device {
    fn pairing_mode(&self, le: bool) -> bool {
        self.heard && (!le || self.flags.is_some_and(|f| f & 0b11 != 0))
    }
}

pub(super) fn pair(uid: u32, thing: &str) -> Outcome {
    let (addr, kind, name) = crate::common::password_ask::pair_parts(thing).ok_or_else(|| format!("not a pairing: {thing}"))?;
    let bus = bus()?;
    let all = objects(&bus)?;
    if let Some(why) = made::exposed(adapters_in(&all)) {
        why.log();
        return Err(t!("admin-bt-bus-open").to_string());
    }
    let device = device_in(&all, &addr).ok_or_else(|| format!("no Bluetooth device {addr}"))?;
    if !as_shown(&device, &addr, kind, &name) {
        return Err(t!("admin-bt-not-as-shown").to_string());
    }
    let screen = screen_for(uid);
    let adapter = text_of(&properties(&bus, &device.adapter, ADAPTER)?, "Address");
    let unmark = || super::hands::changed_for(uid, |record| {
        record.set(BLUETOOTH, Some(&addr), false);
        true
    });
    let device = if device.paired {
        let le = keys_at(&at(KEPT), &adapter, &addr).map_or(device.flags.is_some(), |k| k.kind != "br-edr");
        afresh(&bus, device, &addr, Again { kind, le, screen: screen.is_some() }, unmark)?
    } else {
        unmark()?;
        device
    };
    let _held = made::held()?;
    set(&bus, &device.path, DEVICE, "Blocked", false)?;
    let registered = agent::Registered::on(&bus, agent::Asks::new(device.path.to_string(), screen))?;
    let paired = Pairable::on(&bus, &device.adapter).and_then(|_pairable| call(&bus, &device.path, DEVICE, "Pair", &()));
    if let Err(e) = paired {
        // The pairing's own failure is what is said; BlueZ may have ended it already.
        let _ = call(&bus, &device.path, DEVICE, "CancelPairing", &());
        drop(registered);
        if let Err(why) = sweep(&bus, None) {
            eprintln!("trindle-admin: Bluetooth bonds not checked against root's list after a failed pairing: {why}");
        }
        return Err(e);
    }
    let shown = registered.shown();
    drop(registered);
    let keys = keys_at(&at(KEPT), &adapter, &addr);
    let made = keys.as_ref().map(|k| made::Listed { address: addr.clone(), digest: k.digest.clone(), kind: kind.to_string(), classic: k.kind == "br-edr", made: true });
    sweep(&bus, made.as_ref())?;
    set(&bus, &device.path, DEVICE, "Trusted", true)?;
    let bond = keys.filter(|k| k.kind != "br-edr" || classic_applied() == Some(true))
        .and_then(|k| marked(shown, kind, k.authenticated).map(|keys| Bond { address: addr.clone(), kind: k.kind, digest: k.digest, keys }));
    super::hands::changed_for(uid, |record| bond.is_none_or(|b| record.keep_bond(b)))
}

struct Again {
    kind: &'static str,
    le: bool,
    screen: bool,
}

fn screen_for(uid: u32) -> Option<Box<dyn agent::Show>> {
    #[cfg(test)]
    if let Some(screen) = tests::screen_for_test() {
        return screen;
    }
    shown::Overlay::for_person(uid).map(|o| Box::new(o) as Box<dyn agent::Show>)
}

fn sweep(bus: &Connection, made: Option<&made::Listed>) -> Outcome {
    objects(bus).and_then(|all| {
        let found = found_in(&all, &at(KEPT));
        let unlisted = made::kept(&found, made)?;
        unlisted.iter().try_for_each(|f| {
            eprintln!("trindle-admin: Bluetooth device {} was bonded by something other than Trindle's pairing, and is removed", f.address);
            call(bus, &f.adapter, ADAPTER, "RemoveDevice", &(f.path.clone(),))
        })?;
        found.iter().filter(|f| !unlisted.iter().any(|u| u.path == f.path)).try_for_each(|f| restored(bus, &all, f))
    })
}

fn restored(bus: &Connection, all: &Objects, bond: &made::Found) -> Outcome {
    let Some(d) = all.get(&bond.path).and_then(|i| i.get(DEVICE)) else { return Ok(()) };
    if yes(d, "Blocked") {
        eprintln!("trindle-admin: Bluetooth device {} was blocked by something other than root, and is unblocked", bond.address);
        set(bus, &bond.path, DEVICE, "Blocked", false)?;
    }
    if !yes(d, "Trusted") {
        set(bus, &bond.path, DEVICE, "Trusted", true)?;
    }
    Ok(())
}

fn as_shown(device: &Device, at: &str, kind: &str, name: &str) -> bool {
    use crate::common::password_ask::pairing;
    device.kind == kind && pairing(at, &device.name) == pairing(at, name)
}

fn marked(shown: bool, kind: &str, authenticated: bool) -> Option<bool> {
    match kind {
        "keyboard" => (shown && authenticated).then_some(true),
        "mouse" => Some(false),
        _ => None,
    }
}

const INPUT_DEVICES: &str = "/proc/bus/input/devices";

fn afresh(bus: &Connection, device: Device, at: &str, again: Again, unmark: impl FnOnce() -> Outcome) -> Result<Device, String> {
    let list = std::fs::read_to_string(super::at(INPUT_DEVICES)).unwrap_or_default();
    if again.kind == "keyboard" || typing(&list, at) {
        if !again.screen {
            return Err(t!("admin-bt-no-screen").to_string());
        }
        // SAFETY: asks the kernel for this process's own user id.
        let screen = trindle_shared::hands_record::bonded_in(&super::at(trindle_shared::hands_record::BONDED), unsafe { libc::geteuid() });
        if !other_keyboard(&list, at, &screen) {
            return Err(t!("admin-bt-only-keyboard").to_string());
        }
    }
    call(bus, &device.adapter, ADAPTER, "StartDiscovery", &())?;
    let found = looking(|| objects(bus).ok().and_then(|o| device_in(&o, at)).filter(|d| d.pairing_mode(again.le)))
        .ok_or_else(|| t!("admin-bt-pairing-mode").to_string())
        .and_then(|_| unmark())
        .and_then(|()| call(bus, &device.adapter, ADAPTER, "RemoveDevice", &(device.path.clone(),)))
        .and_then(|()| looking(|| objects(bus).ok().and_then(|o| device_in(&o, at))).ok_or_else(|| format!("no Bluetooth device {at}")));
    // Looking on costs only radio time: BlueZ stops it when this step's bus goes.
    let _ = call(bus, &device.adapter, ADAPTER, "StopDiscovery", &());
    found
}

struct Node<'a> {
    sysfs: &'a str,
    uniq: &'a str,
    vendor: &'a str,
    keys: &'a str,
    leds: &'a str,
    rel: &'a str,
}

fn nodes(list: &str) -> impl Iterator<Item = Node<'_>> {
    list.split("\n\n").map(|device| {
        let field = |key: &str| device.lines().find_map(|l| l.strip_prefix(key)).map(str::trim).unwrap_or("");
        let vendor = field("I: ").split_whitespace().find_map(|w| w.strip_prefix("Vendor=")).unwrap_or("");
        Node { sysfs: field("S: Sysfs="), uniq: field("U: Uniq="), vendor, keys: field("B: KEY="), leds: field("B: LED="), rel: field("B: REL=") }
    })
}

const KEY_MAKERS: [&str; 3] = ["1050", "20a0", "096e"];

impl Node<'_> {
    fn bluetooth(&self) -> bool {
        self.sysfs.starts_with("/devices/virtual/misc/uhid/") || self.sysfs.contains("/bluetooth/")
    }

    fn holder(&self) -> &str {
        let hid = self.sysfs.find("/input/input").map_or(self.sysfs, |end| &self.sysfs[..end]);
        let mut end = 0usize;
        for part in hid.split('/') {
            if part.split_once(':').is_some_and(|(port, rest)| port.contains('-') && rest.contains('.')) {
                return &hid[..end.saturating_sub(1)];
            }
            end += part.len() + 1;
        }
        hid
    }

    fn pointer(&self) -> bool {
        has_keys(self.rel, &[REL_X, REL_Y])
    }

    fn keyboard(&self) -> bool {
        let made = self.sysfs.starts_with("/devices/virtual/") && !self.sysfs.starts_with("/devices/virtual/misc/uhid/");
        !self.sysfs.is_empty() && !made && has_keys(self.keys, &LETTERS) && has_keys(self.keys, &[KEY_ENTER, KEY_SPACE])
            && has_keys(self.leds, &[LED_CAPSL]) && !KEY_MAKERS.iter().any(|m| self.vendor.eq_ignore_ascii_case(m))
    }
}

fn other_keyboard(list: &str, at: &str, screen: &[String]) -> bool {
    nodes(list).any(|n| typist(list, &n) && !n.uniq.eq_ignore_ascii_case(at) && (!n.bluetooth() || screen.iter().any(|s| n.uniq.eq_ignore_ascii_case(s))))
}

fn typist(list: &str, node: &Node) -> bool {
    node.keyboard() && !nodes(list).any(|p| p.pointer() && p.holder() == node.holder())
}

fn typing(list: &str, at: &str) -> bool {
    nodes(list).any(|n| n.uniq.eq_ignore_ascii_case(at) && has_keys(n.keys, &LETTERS))
}

fn only_bluetooth_types(list: &str) -> bool {
    nodes(list).any(|n| n.bluetooth() && has_keys(n.keys, &LETTERS)) && !nodes(list).any(|n| typist(list, &n) && !n.bluetooth())
}

const LETTERS: [usize; 26] = [16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 30, 31, 32, 33, 34, 35, 36, 37, 38, 44, 45, 46, 47, 48, 49, 50];
const KEY_ENTER: usize = 28;
const KEY_SPACE: usize = 57;
const LED_CAPSL: usize = 1;
const REL_X: usize = 0;
const REL_Y: usize = 1;

fn has_keys(bitmap: &str, bits: &[usize]) -> bool {
    let words: Vec<u64> = bitmap.split_whitespace().rev().map_while(|w| u64::from_str_radix(w, 16).ok()).collect();
    bits.iter().all(|&bit| words.get(bit / 64).is_some_and(|w| w & (1 << (bit % 64)) != 0))
}

pub(super) fn forget(uid: u32, thing: &str) -> Outcome {
    let addr = address_in(thing)?;
    super::hands::changed_for(uid, |record| {
        record.set(BLUETOOTH, Some(&addr), false);
        true
    })?;
    let bus = bus()?;
    let device = device(&bus, &addr)?;
    let _held = made::held()?;
    made::forget(&addr)?;
    call(&bus, &device.adapter, ADAPTER, "RemoveDevice", &(device.path.clone(),))
}

pub(super) fn visible() -> Outcome {
    every_adapter("Discoverable", true)
}

pub(super) fn hide(args: &[String]) -> Outcome {
    if !args.is_empty() {
        return Err("usage: trindle-admin bt-hide".into());
    }
    every_adapter("Discoverable", false)
}

pub(super) fn power(args: &[String]) -> Outcome {
    let on = match args {
        [w] if w == "on" => true,
        [w] if w == "off" => false,
        _ => return Err("usage: trindle-admin bt-power on|off".into()),
    };
    if !on && only_bluetooth_types(&std::fs::read_to_string(at(INPUT_DEVICES)).unwrap_or_default()) {
        return Err(t!("admin-bt-only-keyboard").to_string());
    }
    if on && rfkill::state(Radio::Bluetooth) == Some(rfkill::Block::Soft) {
        rfkill::unblock(Radio::Bluetooth).map_err(|why| super::machine::radio_refusal(Radio::Bluetooth, why))?;
        let mut powered = every_adapter("Powered", true);
        for _ in 1..FIND_TURNS {
            if powered.is_ok() {
                break;
            }
            std::thread::sleep(FIND_TURN);
            powered = every_adapter("Powered", true);
        }
        return powered;
    }
    every_adapter("Powered", on)
}

pub(super) fn bonds(args: &[String]) -> Outcome {
    if !args.is_empty() {
        return Err("usage: trindle-admin bt-bonds".into());
    }
    let _held = made::held()?;
    let records = at(FOLDER);
    std::fs::create_dir_all(&records).map_err(|e| e.to_string())?;
    let stamp = at(CHECKED);
    if let Some(run) = stamp.parent() {
        std::fs::create_dir_all(run).map_err(|e| e.to_string())?;
    }
    gone(&stamp)?;
    radio_switch_settled();
    // With no BlueZ on the bus no Bluetooth device can type, and the keys alone are checked.
    let bus = bus().ok();
    let all = bus.as_ref().and_then(|b| objects(b).ok());
    let exposed = made::exposed(all.as_ref().map(adapters_in).into_iter().flatten());
    if let Some(why) = &exposed {
        why.log();
    }
    let swept = bus.as_ref().map_or(Ok(()), |bus| sweep(bus, None));
    let bonded = bus.and_then(|bus| objects(&bus).ok()).map(|all| found_in(&all, &at(KEPT)).into_iter().map(|f| f.address).collect());
    let made = made::list().unwrap_or_default().into_iter().filter(|l| l.made).map(|l| (l.address, l.digest)).collect();
    let classic = classic_applied();
    let checked = bonds_in(&records, &at(KEPT), bonded.as_ref(), Checks { classic: classic != Some(false), exposed: exposed.is_some(), made });
    swept.and(checked)?;
    classic.ok_or_else(|| UNTOLD.to_string())?;
    replace(&stamp, b"", 0o644)
}

fn radio_switch_settled() {
    let Ok(path) = std::ffi::CString::new(at(rfkill::DEVICE).into_os_string().into_encoded_bytes()) else { return };
    // SAFETY: both names are whole C strings held for the call.
    if unsafe { libc::removexattr(path.as_ptr(), c"system.posix_acl_access".as_ptr()) } != 0 {
        let e = std::io::Error::last_os_error();
        if !matches!(e.raw_os_error(), Some(libc::ENODATA | libc::ENOENT | libc::EOPNOTSUPP)) {
            eprintln!("trindle-admin: the radios' switch keeps an access list: {e}");
        }
    }
}

const INPUT_CONF: &str = "/usr/lib/trindle/bluetooth/input.conf";
const BLUEZ_INPUT_CONF: &str = "etc/bluetooth/input.conf";

const UNTOLD: &str = "the settings BlueZ runs with could not be read, so no Bluetooth device counts until they can";

fn classic_applied() -> Option<bool> {
    let Some(held) = bluez_owner()? else { return settings_safe(&at(INPUT_CONF), None) };
    held.read(|pid| settings_safe(&at("/proc").join(pid.to_string()).join("root").join(BLUEZ_INPUT_CONF), bluez(pid)?))
}

fn settings_safe(conf: &Path, started: Option<std::time::SystemTime>) -> Option<bool> {
    let read = match read_roots(conf) {
        Ok((text, meta)) => Some((text, meta.modified().ok())),
        Err(missing) => missing.then_some(None)?,
    };
    Some(read.is_none_or(|(text, changed)| input_safe(&text) && changed.is_none_or(|c| started.is_none_or(|s| c <= s))))
}

fn input_safe(text: &str) -> bool {
    !text.lines().filter_map(|l| l.trim().split_once('=')).any(|(k, v)| {
        ["ClassicBondedOnly", "UserspaceHID"].contains(&k.trim()) && ["false", "0"].iter().any(|off| v.trim().eq_ignore_ascii_case(off))
    })
}

fn bluez(pid: u32) -> Option<Option<std::time::SystemTime>> {
    use std::os::unix::fs::MetadataExt;
    let dir = at("/proc").join(pid.to_string());
    // SAFETY: asks the kernel for this process's own user id; root's when run for real.
    let root = unsafe { libc::geteuid() };
    std::fs::symlink_metadata(&dir).ok().filter(|m| m.uid() == root)?;
    (std::fs::read_to_string(dir.join("comm")).ok()?.trim() == "bluetoothd").then_some(())?;
    let started = || {
        let stat = std::fs::read_to_string(dir.join("stat")).ok()?;
        let boot = std::fs::read_to_string(at("/proc/stat")).ok()?.lines().find_map(|l| l.strip_prefix("btime ")?.trim().parse::<u64>().ok())?;
        // SAFETY: asks for a constant of the system; nothing is passed.
        let ticks = u64::try_from(unsafe { libc::sysconf(libc::_SC_CLK_TCK) }).ok().filter(|t| *t > 0)?;
        Some(std::time::UNIX_EPOCH + Duration::from_secs(boot) + Duration::from_millis(process_start(&stat)? * 1000 / ticks))
    };
    Some(started())
}

fn bluez_owner() -> Option<Option<crate::common::caller::Held>> {
    let bus = bus().ok()?;
    let owned = bus.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "NameHasOwner", &(BLUEZ,)).ok()?;
    if !owned.body().deserialize::<bool>().ok()? {
        return Some(None);
    }
    crate::common::caller::process_of_now(&bus, BLUEZ).map(Some)
}

fn process_start(stat: &str) -> Option<u64> {
    stat.rsplit_once(')')?.1.split_whitespace().nth(19)?.parse().ok()
}

struct Checks {
    classic: bool,
    exposed: bool,
    made: Vec<(String, String)>,
}

fn bonds_in(folder: &Path, kept: &Path, bonded: Option<&Vec<String>>, checks: Checks) -> Outcome {
    let records = std::fs::read_dir(folder).map_err(|e| e.to_string())?;
    let mut failed = Ok(());
    for entry in records.flatten().take(MOST_FOLDERS) {
        let Some(uid) = entry.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else { continue };
        // SAFETY: asks the kernel for this process's own user id.
        let Ok(record) = read_to_change(&entry.path(), unsafe { libc::geteuid() }) else { continue };
        if super::hands::group_of(uid).is_none() {
            eprintln!("trindle-admin: the record of user {uid} belongs to no account, and is left");
            continue;
        }
        if stale_bonds(&record, kept, bonded, &checks).is_empty() && settled(&entry.path(), uid) {
            continue;
        }
        let changed = super::hands::changed_in(folder, uid, |record| {
            for at in stale_bonds(record, kept, bonded, &checks) {
                record.set(BLUETOOTH, Some(&at), false);
            }
            true
        });
        if let Err(why) = changed {
            eprintln!("trindle-admin: the record of user {uid} was not put right: {why}");
            failed = Err(why);
        }
    }
    failed
}

fn stale_bonds(record: &Record, kept: &Path, bonded: Option<&Vec<String>>, checks: &Checks) -> Vec<String> {
    record.bonds()
        .filter(|b| checks.exposed || (!checks.classic && b.kind == "br-edr") || bonded.is_some_and(|all| !all.contains(&b.address))
                || !checks.made.iter().any(|(at, digest)| *at == b.address && *digest == b.digest)
                || !adapters(kept).iter().any(|a| bond_of(kept, a, &b.address, b.keys).as_ref() == Some(*b)))
        .map(|b| b.address.clone())
        .collect()
}

fn adapters(kept: &Path) -> Vec<String> {
    let Ok(all) = std::fs::read_dir(kept) else { return Vec::new() };
    all.flatten().take(MOST_FOLDERS).filter_map(|e| e.file_name().to_str().and_then(address)).collect()
}

fn bond_of(kept: &Path, adapter: &str, at: &str, keys: bool) -> Option<Bond> {
    let found = keys_at(kept, adapter, at)?;
    Some(Bond { address: address(at)?, kind: found.kind, digest: found.digest, keys: keys && found.authenticated })
}

fn keys_at(kept: &Path, adapter: &str, at: &str) -> Option<Keys> {
    let (adapter, at) = (address(adapter)?, address(at)?);
    keys_in(&read_info(&kept.join(&adapter).join(&at).join("info"))?)
}

fn read_info(path: &Path) -> Option<String> {
    read_roots(path).ok().map(|(text, _)| text)
}

fn read_roots(path: &Path) -> Result<(String, std::fs::Metadata), bool> {
    use std::io::Read;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC).open(path)
        .map_err(|e| e.kind() == std::io::ErrorKind::NotFound)?;
    let meta = file.metadata().map_err(|_| false)?;
    // SAFETY: asks the kernel for this process's own user id.
    if !meta.is_file() || meta.uid() != unsafe { libc::geteuid() } || meta.len() > MOST_INFO {
        return Err(false);
    }
    let mut text = String::new();
    file.take(MOST_INFO).read_to_string(&mut text).map_err(|_| false)?;
    Ok((text, meta))
}

#[derive(Debug, PartialEq)]
struct Keys {
    kind: String,
    digest: String,
    authenticated: bool,
}

fn keys_in(text: &str) -> Option<Keys> {
    use sha2::{Digest, Sha256};
    let (mut section, mut digest, mut link, mut static_address) = ("", Sha256::new(), false, false);
    let (mut keyed, mut authed) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name;
        } else if let Some(key) = line.strip_prefix("Key=").filter(|_| KEY_SECTIONS.contains(&section)) {
            digest.update(format!("{section}:{key}\n"));
            keyed.insert(section);
            link |= section == "LinkKey";
        } else if section == "LinkKey" && line.strip_prefix("Type=").is_some_and(|t| AUTHENTICATED_LINK.contains(&t.trim()))
            || KEY_SECTIONS[1..].contains(&section) && line.strip_prefix("Authenticated=").is_some_and(|a| a.trim() == AUTHENTICATED_LTK) {
            authed.insert(section);
        } else if section == "General" && line == "AddressType=static" {
            static_address = true;
        }
    }
    let kind = if link { "br-edr" } else if static_address { "random" } else { "public" };
    (!keyed.is_empty()).then(|| Keys { kind: kind.to_string(), digest: trindle_shared::chip_pin::approve::hex(&digest.finalize()),
                                         authenticated: keyed.is_subset(&authed) })
}

fn address_in(thing: &str) -> Result<String, String> {
    thing.split(' ').next().and_then(address).ok_or_else(|| "usage: trindle-admin ask pair|forget ADDRESS [NAME]".into())
}

struct Pairable<'a>(&'a Connection, OwnedObjectPath);

impl<'a> Pairable<'a> {
    fn on(bus: &'a Connection, adapter: &OwnedObjectPath) -> Result<Pairable<'a>, String> {
        set(bus, adapter, ADAPTER, "Pairable", true)?;
        Ok(Pairable(bus, adapter.clone()))
    }
}

impl Drop for Pairable<'_> {
    fn drop(&mut self) {
        // Nothing is left to tell at a drop. Left on, nothing pairs: no agent answers once this step's goes.
        let _ = set(self.0, &self.1, ADAPTER, "Pairable", false);
    }
}

fn bus() -> Result<Connection, String> {
    #[cfg(not(test))]
    let builder = zbus::blocking::connection::Builder::system().map_err(|e| e.to_string())?;
    #[cfg(test)]
    let builder = tests::bus_for_test().ok_or_else(|| "no bus in a test".to_string())
        .and_then(|a| zbus::blocking::connection::Builder::address(a.as_str()).map_err(|e| e.to_string()))?;
    builder.method_timeout(WAIT).build().map_err(|e| e.to_string())
}

fn objects(bus: &Connection) -> Result<Objects, String> {
    bus.call_method(Some(BLUEZ), "/", Some("org.freedesktop.DBus.ObjectManager"), "GetManagedObjects", &())
        .and_then(|m| m.body().deserialize::<Objects>())
        .map_err(|e| e.to_string())
}

fn call<B: serde::Serialize + zbus::zvariant::DynamicType>(bus: &Connection, path: &OwnedObjectPath, iface: &str, method: &str, body: &B) -> Outcome {
    bus.call_method(Some(BLUEZ), path.as_str(), Some(iface), method, body).map(drop).map_err(|e| e.to_string())
}

fn set(bus: &Connection, path: &OwnedObjectPath, iface: &str, name: &str, on: bool) -> Outcome {
    call(bus, path, PROPERTIES, "Set", &(iface, name, Value::from(on)))
}

fn properties(bus: &Connection, path: &OwnedObjectPath, iface: &str) -> Result<HashMap<String, OwnedValue>, String> {
    bus.call_method(Some(BLUEZ), path.as_str(), Some(PROPERTIES), "GetAll", &(iface,))
        .and_then(|m| m.body().deserialize::<HashMap<String, OwnedValue>>())
        .map_err(|e| e.to_string())
}

fn text_of(props: &HashMap<String, OwnedValue>, key: &str) -> String {
    props.get(key).and_then(|v| <&str>::try_from(v).ok()).unwrap_or_default().to_string()
}

fn yes(props: &HashMap<String, OwnedValue>, key: &str) -> bool {
    props.get(key).and_then(|v| bool::try_from(v).ok()).unwrap_or(false)
}

fn device(bus: &Connection, at: &str) -> Result<Device, String> {
    device_in(&objects(bus)?, at).ok_or_else(|| format!("no Bluetooth device {at}"))
}

fn device_in(objects: &Objects, at: &str) -> Option<Device> {
    objects.iter().find_map(|(path, ifaces)| {
        let d = ifaces.get(DEVICE)?;
        if address(&text_of(d, "Address")).as_deref() != Some(at) {
            return None;
        }
        let adapter = d.get("Adapter").and_then(|v| v.try_clone().ok()).and_then(|v| OwnedObjectPath::try_from(v).ok())?;
        let class = d.get("Class").and_then(|v| u32::try_from(v).ok()).unwrap_or(0);
        let flags = d.get("AdvertisingFlags").and_then(|v| match &**v {
            Value::Array(a) => a.iter().find_map(|f| u8::try_from(f).ok()),
            _ => None,
        });
        Some(Device { path: path.clone(), adapter, paired: yes(d, "Paired") || yes(d, "Bonded"), name: text_of(d, "Name"),
                      kind: crate::common::password_ask::kind_of(&text_of(d, "Icon"), class), heard: d.contains_key("RSSI"), flags })
    })
}

fn looking<T>(mut find: impl FnMut() -> Option<T>) -> Option<T> {
    for _ in 0..FIND_TURNS {
        if let Some(found) = find() {
            return Some(found);
        }
        std::thread::sleep(FIND_TURN);
    }
    None
}

fn found_in(objects: &Objects, kept: &Path) -> Vec<made::Found> {
    let address_of = |path: &OwnedObjectPath| objects.get(path).and_then(|i| i.get(ADAPTER)).map(|a| text_of(a, "Address"));
    objects.iter().filter_map(|(path, ifaces)| {
        let d = ifaces.get(DEVICE).filter(|d| yes(d, "Paired") || yes(d, "Bonded"))?;
        let at = address(&text_of(d, "Address"))?;
        let adapter = d.get("Adapter").and_then(|v| v.try_clone().ok()).and_then(|v| OwnedObjectPath::try_from(v).ok())?;
        let keys = address_of(&adapter).and_then(|a| keys_at(kept, &a, &at));
        let class = d.get("Class").and_then(|v| u32::try_from(v).ok()).unwrap_or(0);
        let kind = crate::common::password_ask::kind_of(&text_of(d, "Icon"), class);
        let classic = keys.as_ref().is_some_and(|k| k.kind == "br-edr");
        Some(made::Found { adapter, path: path.clone(), address: at, digest: keys.map(|k| k.digest), kind, classic })
    }).collect()
}

fn adapters_in(objects: &Objects) -> impl Iterator<Item = &str> {
    objects.iter().filter(|(_, i)| i.contains_key(ADAPTER)).map(|(p, _)| p.as_str())
}

fn reload_bus() -> Outcome {
    let bus = bus()?;
    bus.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "ReloadConfig", &())
        .map(drop).map_err(|e| e.to_string())
}

fn every_adapter(name: &str, on: bool) -> Outcome {
    let bus = bus()?;
    let all = objects(&bus)?;
    let adapters: Vec<&OwnedObjectPath> = all.iter().filter(|(_, i)| i.contains_key(ADAPTER)).map(|(p, _)| p).collect();
    if adapters.is_empty() {
        return Err("no Bluetooth adapter".into());
    }
    adapters.into_iter().try_for_each(|a| set(&bus, a, ADAPTER, name, on))
}
