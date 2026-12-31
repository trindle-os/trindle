//! Hardware that has no driver, or whose driver is missing a firmware file, said in plain words.

use std::io::Read;
use std::path::Path;
use std::sync::Mutex;

use crate::toolkit::t;

pub const HELP: &str = "hardware-no-driver";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Wifi,
    Bluetooth,
    Sound,
    Graphics,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gap {
    Driver { kernel: &'static str },
    Firmware { package: &'static str, version: &'static str },
    Wl,
    WlReady,
    WlFailed,
    AddOnFirmware { package: &'static str },
}

#[derive(PartialEq, Debug)]
pub struct Known {
    pub chip: &'static str,
    pub class: Class,
    pub pci: Option<(u16, u16)>,
    pub usb: Option<(u16, u16)>,
    pub firmware: Option<&'static str>,
    pub gap: Gap,
}

pub const KNOWN: &[Known] = &[
    Known { chip: "MediaTek MT7902 Wi-Fi", class: Class::Wifi, pci: Some((0x14c3, 0x7902)), usb: None, firmware: None,
            gap: Gap::Driver { kernel: "7.1" } },
    Known { chip: "MediaTek MT7902 Bluetooth", class: Class::Bluetooth, pci: None, usb: None,
            firmware: Some("mediatek/BT_RAM_CODE_MT7902_1_1_hdr.bin"),
            gap: Gap::Firmware { package: "firmware-mediatek", version: "20260916" } },
    Known { chip: "Broadcom Wi-Fi (b43)", class: Class::Wifi, pci: None, usb: None, firmware: Some("b43/"),
            gap: Gap::AddOnFirmware { package: "firmware-b43-installer" } },
    Known { chip: "Broadcom Wi-Fi (b43legacy)", class: Class::Wifi, pci: None, usb: None, firmware: Some("b43legacy/"),
            gap: Gap::AddOnFirmware { package: "firmware-b43legacy-installer" } },
];

const fn wl_chip(gap: Gap) -> Known {
    Known { chip: "Broadcom Wi-Fi", class: Class::Wifi, pci: None, usb: None, firmware: None, gap }
}
pub static WL: Known = wl_chip(Gap::Wl);
pub static WL_READY: Known = wl_chip(Gap::WlReady);
pub static WL_FAILED: Known = wl_chip(Gap::WlFailed);

fn known_firmware(file: &str) -> Option<&'static Known> {
    KNOWN.iter().find(|k| k.firmware.is_some_and(|f| f == file || (f.ends_with('/') && file.starts_with(f))))
}

pub const NEWER_KERNEL_FIRMWARE: &[&str] = &["iwlwifi-sc-", "iwlwifi-sc2-", "iwlwifi-sc2f-", "iwlwifi-br-", "iwlwifi-dr-"];

const FIRMWARE_CLASS: &[(&str, Class)] = &[
    ("iwlwifi-", Class::Wifi), ("rtlwifi/", Class::Wifi), ("rtw88/", Class::Wifi), ("rtw89/", Class::Wifi),
    ("ath9k_htc/", Class::Wifi), ("ath10k/", Class::Wifi), ("ath11k/", Class::Wifi), ("ath12k/", Class::Wifi),
    ("brcm/brcmfmac", Class::Wifi), ("mediatek/mt79", Class::Wifi), ("mediatek/mt76", Class::Wifi),
    ("rtl_bt/", Class::Bluetooth), ("intel/ibt-", Class::Bluetooth), ("qca/", Class::Bluetooth),
    ("mediatek/BT_", Class::Bluetooth), ("brcm/BCM", Class::Bluetooth),
    ("amdgpu/", Class::Graphics), ("radeon/", Class::Graphics), ("i915/", Class::Graphics), ("nvidia/", Class::Graphics),
    ("intel/sof", Class::Sound), ("cirrus/", Class::Sound),
];

#[derive(Clone, PartialEq, Debug)]
pub struct Found {
    pub class: Class,
    pub known: Option<&'static Known>,
    pub id: String,
    pub firmware: Option<String>,
}

fn hex(path: &Path) -> Option<u32> {
    let mut s = String::new();
    std::fs::File::open(path).ok()?.take(64).read_to_string(&mut s).ok()?;
    u32::from_str_radix(s.trim().trim_start_matches("0x"), 16).ok()
}

fn id_pair(dir: &Path, v: &str, d: &str) -> Option<(u16, u16)> {
    Some((hex(&dir.join(v))? as u16, hex(&dir.join(d))? as u16))
}

fn class_of_pci(code: u32) -> Option<Class> {
    match code >> 8 {
        0x0280 | 0x0d20 | 0x0d21 => Some(Class::Wifi),
        0x0d11 => Some(Class::Bluetooth),
        0x0401 | 0x0403 => Some(Class::Sound),
        c if c >> 8 == 0x03 => Some(Class::Graphics),
        _ => None,
    }
}

fn known_pci(id: (u16, u16)) -> Option<&'static Known> {
    KNOWN.iter().find(|k| k.pci == Some(id)).or_else(|| wl::drives(id).then_some(&WL))
}

fn known_usb(id: (u16, u16)) -> Option<&'static Known> {
    KNOWN.iter().find(|k| k.usb == Some(id))
}

fn id_text(id: (u16, u16)) -> String {
    format!("{:04x}:{:04x}", id.0, id.1)
}

fn bound(dir: &Path) -> bool {
    dir.join("driver").exists()
}

fn names_in(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten().take(4096)
        .map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

fn unbound(sys: &Path) -> Vec<Found> {
    let mut out = Vec::new();
    let pci = sys.join("bus/pci/devices");
    for n in names_in(&pci) {
        let d = pci.join(&n);
        let (Some(code), Some(id)) = (hex(&d.join("class")), id_pair(&d, "vendor", "device")) else { continue };
        let known = known_pci(id);
        let Some(class) = known.map(|k| k.class).or_else(|| class_of_pci(code)) else { continue };
        if !bound(&d) {
            out.push(Found { class, known, id: id_text(id), firmware: None });
        }
    }
    let usb = sys.join("bus/usb/devices");
    let all_usb = names_in(&usb);
    for n in &all_usb {
        let d = usb.join(n);
        if n.contains(':') || n.starts_with("usb") {
            continue;
        }
        let Some(id) = id_pair(&d, "idVendor", "idProduct") else { continue };
        let faces: Vec<std::path::PathBuf> = all_usb.iter()
            .filter(|f| f.starts_with(&format!("{n}:"))).map(|f| usb.join(f)).collect();
        if let Some(k) = known_usb(id) {
            if !faces.iter().any(|f| bound(f)) {
                out.push(Found { class: k.class, known: Some(k), id: id_text(id), firmware: None });
            }
            continue;
        }
        for f in faces.iter().filter(|f| !bound(f)) {
            let class = match (hex(&f.join("bInterfaceClass")), hex(&f.join("bInterfaceSubClass")), hex(&f.join("bInterfaceProtocol"))) {
                (Some(0xe0), Some(1), Some(1)) => Class::Bluetooth,
                (Some(1), _, _) => Class::Sound,
                _ => continue,
            };
            let found = Found { class, known: None, id: id_text(id), firmware: None };
            if !out.contains(&found) {
                out.push(found);
            }
        }
    }
    out
}

pub fn missing_firmware(log: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for l in log.lines() {
        let Some(at) = l.find("Direct firmware load for ") else { continue };
        let rest = &l[at + "Direct firmware load for ".len()..];
        let Some(end) = rest.find(" failed") else { continue };
        let file = rest[..end].trim().to_string();
        if !file.is_empty() && !out.contains(&file) {
            out.push(file);
        }
    }
    out
}

#[cfg(test)]
pub fn scan_in(sys: &Path, log: Option<&str>) -> Vec<Found> {
    scan_here(sys, log, wl::Here::default())
}

pub fn scan_here(sys: &Path, log: Option<&str>, here: wl::Here) -> Vec<Found> {
    let mut out = scan_plain(sys, log);
    let now = if here.failed { &WL_FAILED } else if here.offline { &WL_READY } else { &WL };
    for f in out.iter_mut().filter(|f| f.known == Some(&WL)) {
        f.known = Some(now);
    }
    out
}

fn b43_or_wl(file: String, k: &'static Known, sys: &Path) -> Found {
    match wl::chip_in(sys).filter(|_| matches!(k.gap, Gap::AddOnFirmware { .. })) {
        Some(id) => Found { class: Class::Wifi, known: Some(&WL), id: id_text(id), firmware: Some(file) },
        None => Found { class: k.class, known: Some(k), id: String::new(), firmware: Some(file) },
    }
}

fn scan_plain(sys: &Path, log: Option<&str>) -> Vec<Found> {
    let mut out = unbound(sys);
    let Some(log) = log else { return out };
    for file in missing_firmware(log) {
        if let Some(k) = known_firmware(&file) {
            let found = b43_or_wl(file, k, sys);
            if !out.iter().any(|f| f.known == found.known) {
                out.push(found);
            }
            continue;
        }
        let Some(&(_, class)) = FIRMWARE_CLASS.iter().find(|(p, _)| file.starts_with(p)) else { continue };
        let at = out.iter().position(|f| f.class == class && f.firmware.is_none());
        if let Some(at) = at {
            if out[at].known.is_none() {
                out[at].firmware = Some(file);
            }
        }
    }
    out
}

fn kernel_log() -> Option<String> {
    for argv in [&["journalctl", "-k", "-b", "--no-pager", "-q", "-o", "cat"][..], &["dmesg"][..]] {
        let t = crate::common::run::text(argv);
        if !t.is_empty() {
            return Some(t);
        }
    }
    None
}

pub fn scan() -> Vec<Found> {
    scan_here(Path::new("/sys"), kernel_log().as_deref(), wl::Here::now())
}

fn class_words(c: Class) -> &'static str {
    match c {
        Class::Wifi => t!("common-no-driver-class-wifi"),
        Class::Bluetooth => t!("common-no-driver-class-bluetooth"),
        Class::Sound => t!("common-no-driver-class-sound"),
        Class::Graphics => t!("common-no-driver-class-graphics"),
    }
}

pub fn words(f: &Found) -> String {
    words_named(f, None)
}

pub fn words_named(f: &Found, name: Option<&str>) -> String {
    if let Some(k) = f.known {
        let listed = name.map(str::to_string).unwrap_or_else(|| format!("{} ({})", k.chip, f.id));
        let line = match k.gap {
            Gap::Driver { kernel } => t!("common-no-driver-known-driver", chip = k.chip, kernel = kernel),
            Gap::Firmware { package, version } => t!("common-no-driver-known-firmware", chip = k.chip, package = package, version = version),
            Gap::AddOnFirmware { package } => t!("common-no-driver-known-addon-firmware", chip = k.chip, package = package),
            Gap::Wl => t!("common-no-driver-wl", chip = listed.as_str(), package = wl::PACKAGE),
            Gap::WlReady => return t!("common-no-driver-wl-ready", chip = listed.as_str()),
            Gap::WlFailed => t!("common-no-driver-wl-failed", chip = listed.as_str()),
        };
        return with_stick(line, k.class);
    }
    let class = class_words(f.class);
    let line = match &f.firmware {
        Some(file) if NEWER_KERNEL_FIRMWARE.iter().any(|p| file.starts_with(p)) => t!("common-no-driver-newer-kernel", class = class),
        Some(file) => t!("common-no-driver-generic-firmware", class = class, file = file.as_str()),
        None => t!("common-no-driver-generic", class = class, id = f.id.as_str()),
    };
    with_stick(line, f.class)
}

fn with_stick(line: String, class: Class) -> String {
    if class == Class::Wifi { super::words_list::sentences(&[line, t!("common-no-driver-stick").to_string()]) } else { line }
}

pub fn lines_for(found: &[Found], class: Class) -> Vec<String> {
    let mut v: Vec<String> = found.iter().filter(|f| f.class == class).map(words).collect();
    v.dedup();
    v
}

static READY: Mutex<Option<Vec<Found>>> = Mutex::new(None);

pub fn start() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        std::thread::spawn(|| {
            let found = scan();
            *READY.lock().unwrap_or_else(|e| e.into_inner()) = Some(found);
        });
    });
}

pub fn ready_lines(class: Class) -> Vec<String> {
    READY.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|f| lines_for(f, class)).unwrap_or_default()
}

mod devices;
pub mod wl;
pub use devices::{inventory, Device, Inventory, Kind, State, KINDS};
#[cfg(test)]
pub use devices::inventory_in;

#[cfg(test)]
mod tests;
