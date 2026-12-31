//! The one rule for approving a start, for the automatic approval after a password start, Use the chip again and the move alike.

use std::path::Path;

use super::approve::{from_hex, hex, Value, PCRS};
use super::grub;
use crate::boot_measure::{self, Read, SecureBoot};
use crate::boot_record::Record;

pub const SECURE_BOOT: &str = "/swap/trindle-boot/secure-boot";
pub const FIRMWARE: &str = "/swap/trindle-boot/firmware";
pub const MOST_FILE: u64 = 64 << 20;
const BOOT: &str = "/boot";
const ESP: &str = "/boot/efi";
const OWN: &str = "trindle";
const FALLBACK: &str = "boot";
const LOADERS: [&str; 6] = ["shimx64.efi", "shimia32.efi", "bootx64.efi", "bootia32.efi", "grubx64.efi", "grubia32.efi"];
const GRUBENV: &str = "/boot/grub/grubenv";
const MENU: &str = "/grub/grub.cfg";

pub struct Facts<'a> {
    pub log: &'a [u8],
    pub values: &'a [(u32, Value)],
    pub record: &'a Record,
    pub read: &'a dyn Fn(&str) -> Option<Vec<u8>>,
    pub cmdline: &'a str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Seven {
    pub value: Value,
    pub state: SecureBoot,
}

impl Seven {
    pub fn as_recorded(&self, recorded: &Seven) -> bool {
        self.value == recorded.value || self.state == recorded.state
    }

    pub fn text(&self) -> String {
        let mut text = format!("{}\n{}\n", hex(&self.value), u8::from(self.state.on));
        for (name, digest) in &self.state.settings {
            text.push_str(&format!("{} {name}\n", hex(digest)));
        }
        for digest in &self.state.authorities {
            text.push_str(&format!("{}\n", hex(digest)));
        }
        text
    }

    pub fn from_text(text: &str) -> Option<Seven> {
        let mut lines = text.lines();
        let value = from_hex(lines.next()?)?.try_into().ok()?;
        let on = match lines.next()? {
            "1" => true,
            "0" => false,
            _ => return None,
        };
        let (mut settings, mut authorities) = (Vec::new(), Vec::new());
        for line in lines {
            match line.split_once(' ') {
                Some((digest, name)) => settings.push((name.to_string(), from_hex(digest)?.try_into().ok()?)),
                None => authorities.push(from_hex(line)?.try_into().ok()?),
            }
        }
        authorities.sort_unstable();
        authorities.dedup();
        Some(Seven { value, state: SecureBoot { on, settings, authorities } })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unfit {
    Bios,
    Small,
}

pub fn unfit(efi: &Path) -> Option<Unfit> {
    if !efi.is_dir() {
        return Some(Unfit::Bios);
    }
    let size = std::fs::read_to_string(efi.join("fw_platform_size")).unwrap_or_default();
    (size.trim() == "32").then_some(Unfit::Small)
}

pub fn fits(f: &Facts) -> Option<Seven> {
    let events = boot_measure::parse(f.log)?;
    let value = |p: u32| f.values.iter().find(|(q, _)| *q == p).map(|(_, v)| *v);
    for p in PCRS {
        (boot_measure::replay(&events, p)? == value(p)?).then_some(())?;
    }
    boot_measure::firmwares_own(&events).then_some(())?;
    let state = boot_measure::secure_boot(&events)?;
    let reads = boot_measure::reads(&events)?;
    let files = Files(f);
    let stub = reads.iter().find_map(|r| match r {
        Read::File(path, _) => files.place(path).filter(|p| stub(p)),
        _ => None,
    })?;
    let grubenv = match reads.iter().any(|r| matches!(r, Read::File(p, _) if files.place(p).as_deref() == Some(GRUBENV))) {
        true => text(files.bytes(GRUBENV)?)?,
        false => String::new(),
    };
    let menu = text(files.bytes(&format!("{BOOT}{MENU}"))?)?;
    let boot = grub::first_entry(&boot_measure::said(&events)?, &text(files.bytes(&stub)?)?, &menu, MENU, &grubenv)?;
    let kernel = format!("{BOOT}{}", plain(&boot.kernel)?);
    let images: Vec<String> = boot.images.iter().map(|i| Some(format!("{BOOT}{}", plain(i)?))).collect::<Option<_>>()?;
    files.nine(&reads, &boot_measure::said_before(&events), &kernel, &images, &boot.loaded)?;
    files.four(&boot_measure::started(&events)?, &kernel)?;
    line(f.cmdline, &boot)?;
    Some(Seven { value: value(7)?, state })
}

fn text(bytes: Vec<u8>) -> Option<String> {
    (bytes.len() <= grub::MOST_MENU).then_some(())?;
    String::from_utf8(bytes).ok()
}

fn plain(path: &str) -> Option<&str> {
    let path = match path.strip_prefix('(') {
        Some(rest) => &rest[rest.find(')')? + 1..],
        None => path,
    };
    (path.starts_with('/') && !path.split('/').any(|p| p == ".." || p == ".")).then_some(path)
}

fn stub(place: &str) -> bool {
    let lower = place.to_ascii_lowercase();
    ["trindle", "debian", "boot"].iter().any(|d| lower == format!("{ESP}/efi/{d}/grub.cfg"))
}

struct Files<'a, 'f>(&'f Facts<'a>);

impl Files<'_, '_> {
    fn place(&self, path: &str) -> Option<String> {
        let path = plain(path)?;
        let efi = path.get(..5).is_some_and(|p| p.eq_ignore_ascii_case("/efi/"));
        if !efi {
            return Some(format!("{BOOT}{path}"));
        }
        let want = format!("{ESP}{path}");
        self.0.record.keys().find(|k| k.eq_ignore_ascii_case(&want)).cloned()
    }

    fn hash(&self, place: &str) -> Option<&String> {
        self.0.record.get(place)
    }

    fn bytes(&self, place: &str) -> Option<Vec<u8>> {
        let bytes = (self.0.read)(place)?;
        (Some(&hex(&sha2_of(&bytes))) == self.hash(place)).then_some(bytes)
    }

    fn nine(&self, reads: &[Read], said_before: &[usize], kernel: &str, images: &[String], loaded: &[(usize, String)]) -> Option<()> {
        let mut seen = std::collections::BTreeSet::new();
        let mut unused: Vec<&(usize, String)> = loaded.iter().collect();
        for (at, read) in reads.iter().enumerate() {
            match read {
                Read::File(path, digest) => {
                    let place = self.place(path)?;
                    let mut module = || {
                        let name = module(&place)?;
                        let before = *said_before.get(at)?;
                        let i = unused.iter().position(|(said, n)| *said < before && n == name)?;
                        Some(unused.remove(i))
                    };
                    (needed(&place, kernel, images) || module().is_some()).then_some(())?;
                    (self.hash(&place) == Some(&hex(digest))).then_some(())?;
                    seen.insert(place);
                }
                Read::Image(digest) => images.iter().any(|i| self.hash(i) == Some(&hex(digest))).then_some(())?,
                Read::Line => {}
            }
        }
        let menu = format!("{BOOT}{MENU}");
        (seen.contains(kernel) && seen.contains(&menu) && images.iter().all(|i| seen.contains(i))).then_some(())
    }

    fn four(&self, started: &[(String, Value)], kernel: &str) -> Option<()> {
        let kernel_is = |digest: &Value| self.signed(kernel) == Some(*digest);
        let loaders = match started.split_last()? {
            (last, rest) if !rest.is_empty() && kernel_is(&last.1) => rest,
            _ => started,
        };
        (1..=2).contains(&loaders.len()).then_some(())?;
        loaders.iter().all(|(path, digest)| self.loader(path, digest)).then_some(())
    }

    fn loader(&self, path: &str, digest: &Value) -> bool {
        let Some(place) = self.place(path).filter(|p| p.starts_with(ESP)) else { return false };
        let lower = place.to_ascii_lowercase();
        let mut parts = lower.strip_prefix(&format!("{ESP}/efi/")).unwrap_or_default().split('/');
        let (Some(folder), Some(name), None) = (parts.next(), parts.next(), parts.next()) else { return false };
        let own_copy = |hash: &String| self.0.record.iter().any(|(k, h)| h == hash && k.to_ascii_lowercase().starts_with(&format!("{ESP}/efi/{OWN}/")));
        let trindle_s = folder == OWN || (folder == FALLBACK && self.hash(&place).is_some_and(own_copy));
        trindle_s && LOADERS.contains(&name) && self.signed(&place) == Some(*digest)
    }

    fn signed(&self, place: &str) -> Option<Value> {
        self.bytes(place).and_then(|b| boot_measure::authenticode(&b))
    }
}

fn sha2_of(bytes: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes).into()
}

fn module(place: &str) -> Option<&str> {
    let name = place.strip_prefix("/boot/grub/x86_64-efi/")?.strip_suffix(".mod")?;
    grub::module_name(name).then_some(name)
}

fn needed(place: &str, kernel: &str, images: &[String]) -> bool {
    let in_folder = |folder: &str, end: &str| place.strip_prefix(folder).is_some_and(|n| !n.contains('/') && n.ends_with(end));
    stub(place) || place == kernel || images.iter().any(|i| i == place)
        || [format!("{BOOT}{MENU}"), GRUBENV.to_string()].contains(&place.to_string())
        || in_folder("/boot/grub/x86_64-efi/", ".lst") || in_folder("/boot/grub/i386-efi/", ".lst")
        || in_folder("/boot/grub/fonts/", ".pf2") || in_folder("/boot/grub/locale/", ".mo")
        || place.strip_prefix("/boot/grub/themes/trindle/").is_some_and(|p| !p.is_empty() && !p.split('/').any(|w| w.is_empty()))
}

const PLAIN: [&str; 7] = ["ro", "quiet", "loglevel=3", "vt.global_cursor_default=0", "rd.systemd.show_status=false", "nmi_watchdog=0", "efi=noruntime"];

fn written(word: &str) -> bool {
    let name = |v: &str| !v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || "@._-/".contains(c)) && !v.contains("..");
    let uuid = |v: &str| v.len() == 36 && v.chars().all(|c| c.is_ascii_hexdigit() || c == '-');
    PLAIN.contains(&word)
        || word.strip_prefix("root=").is_some_and(|v| v.strip_prefix("UUID=").is_some_and(uuid) || v.strip_prefix("/dev/mapper/").is_some_and(name))
        || word.strip_prefix("rootflags=subvol=").is_some_and(name)
        || word.strip_prefix("resume=UUID=").is_some_and(uuid)
        || word.strip_prefix("resume_offset=").is_some_and(|v| !v.is_empty() && v.len() <= 20 && v.bytes().all(|b| b.is_ascii_digit()))
}

fn line(cmdline: &str, boot: &grub::Boot) -> Option<()> {
    let image = format!("BOOT_IMAGE={}", boot.kernel);
    let given = std::iter::once(image.as_str()).chain(boot.line.iter().map(String::as_str));
    (cmdline.split_whitespace().eq(given) && boot.line.iter().all(|w| written(w))).then_some(())
}

#[cfg(test)]
#[path = "chip_rule_tests.rs"]
pub mod tests;
