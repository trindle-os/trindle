//! Repair start-up files.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use trindle_shared::chip_pin::after;
use trindle_shared::chip_pin::trust::{self, copy_of_package, efi_name, leads_to_menu, lower, module, source_of, translation, Root, Target, EFI_DIR, FALLBACK, FONT, GRUB, GRUBENV, MADE_HERE, OWN};
use trindle_shared::{boot_measure, boot_record};

use super::super::{at, boot_menu, Outcome};
use crate::toolkit::t;

const LIMIT: [&str; 4] = ["timeout", "-k", "10", "600"];
const VARS: &str = "/sys/firmware/efi/efivars";
const GLOBAL: &str = "8be4df61-93ca-11d2-aa0d-00e098032b8c";

pub(in crate::admin) fn repair(args: &[String]) -> Outcome {
    if !args.is_empty() {
        return Err("usage: trindle-admin chip-repair".into());
    }
    repairing()
}

pub(super) fn repairing() -> Outcome {
    if boot_menu::from_a_snapshot()? {
        return Err(t!("admin-chip-repair-snapshot").into());
    }
    let _held = boot_menu::lock()?;
    let root = root();
    let target = Target::of(&root);
    let unsafe_ = || t!("admin-chip-repair-unsafe").to_string();
    let owned = trust::vouched(&strict).ok_or_else(unsafe_)?;
    let folders = efi_folders(target)?;
    let fallback = fallback(&root, &folders, &owned)?;
    started_first(target, &folders)?;
    trust::outside_grub(&root, &taken()?, &owned).then_some(()).ok_or_else(unsafe_)?;
    for file in cleared(&root, target, &folders, fallback, &owned)? {
        std::fs::remove_file(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    make(&["update-initramfs", "-u", "-k", "all"])?;
    make(&["grub-editenv", &at(GRUBENV).to_string_lossy(), "create"])?;
    match target {
        Target::Bios => make(&["grub-install", "--target=i386-pc", "--recheck", &boot_disk().ok_or_else(unsafe_)?])?,
        Target::Efi(efi) => make(&["grub-install", efi, "--efi-directory=/boot/efi", "--bootloader-id=Trindle", "--no-nvram", "--recheck"])?,
    }
    if let (Target::Efi(efi), Fallback::Ours) = (target, fallback) {
        make(&["grub-install", efi, "--efi-directory=/boot/efi", "--removable", "--no-nvram", "--recheck"])?;
    }
    make(&["update-grub"])?;
    let record = taken()?;
    (trust::outside_grub(&root, &record, &owned) && trust::made(&root, &record, &owned, target)).then_some(()).ok_or_else(unsafe_)?;
    boot_record::save_after_start(&record, &at(boot_record::RECORD))?;
    after::forget_next(&at(after::EXPECTED))?;
    super::after_repair()
}

fn root() -> Root {
    Root(at("/"))
}

#[derive(Clone, Copy, PartialEq)]
enum Fallback {
    Kept,
    Ours,
}

fn efi_folders(target: Target) -> Result<Vec<PathBuf>, String> {
    let Target::Efi(_) = target else { return Ok(Vec::new()) };
    let mut folders = Vec::new();
    for entry in std::fs::read_dir(at(EFI_DIR)).map_err(|e| format!("{EFI_DIR}: {e}"))? {
        let path = entry.map_err(|e| format!("{EFI_DIR}: {e}"))?.path();
        if std::fs::symlink_metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?.is_dir() {
            folders.push(path);
        }
    }
    Ok(folders)
}

fn named<'a>(folders: &'a [PathBuf], name: &str) -> Option<&'a PathBuf> {
    folders.iter().find(|f| lower(f) == name)
}

fn fallback(root: &Root, folders: &[PathBuf], owned: &BTreeSet<String>) -> Result<Fallback, String> {
    let Some(boot) = named(folders, FALLBACK) else { return Ok(Fallback::Kept) };
    if folders.iter().all(|f| matches!(lower(f).as_str(), "boot" | "trindle" | "debian" | "tools")) {
        return Ok(Fallback::Ours);
    }
    let mut there = Vec::new();
    files(boot, &mut there)?;
    let trindle_s = |f: &PathBuf| copy_of_package(root, f, owned) || (lower(f) == "grub.cfg" && leads_to_menu(f));
    match there.iter().all(trindle_s) {
        true => Ok(Fallback::Kept),
        false => Err(t!("admin-chip-repair-fallback").into()),
    }
}

fn started_first(target: Target, folders: &[PathBuf]) -> Outcome {
    let Target::Efi(_) = target else { return Ok(()) };
    let other = || t!("admin-chip-repair-other-first").to_string();
    let raw = |name: &str| std::fs::read(at(VARS).join(format!("{name}-{GLOBAL}")));
    loads_only_its_own(&raw)?;
    let var = |name: &str| raw(name).ok().filter(|v| v.len() <= 1 << 16);
    let order = var("BootOrder").ok_or_else(other)?;
    let first = order.get(4..6).map(|b| u16::from_le_bytes([b[0], b[1]])).ok_or_else(other)?;
    let option = var(&format!("Boot{first:04X}")).ok_or_else(other)?;
    let path = loads(&option).ok_or_else(other)?.to_ascii_lowercase();
    let own = path.strip_prefix(&format!("/efi/{OWN}/")).is_some_and(|n| ["shimx64.efi", "grubx64.efi", "shimia32.efi", "grubia32.efi"].contains(&n));
    let through_fallback = matches!(path.as_str(), "" | "/efi/boot/bootx64.efi" | "/efi/boot/bootia32.efi") && named(folders, FALLBACK).is_some();
    (own || through_fallback).then_some(()).ok_or_else(other)
}

fn loads_only_its_own(raw: &dyn Fn(&str) -> std::io::Result<Vec<u8>>) -> Outcome {
    let loads = || t!("admin-chip-repair-firmware-loads").to_string();
    let read = |name: &str| match raw(name) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Ok(bytes) if bytes.len() <= 1 << 17 => Ok(Some(bytes)),
        _ => Err(loads()),
    };
    for kind in ["Driver", "SysPrep"] {
        let Some(order) = read(&format!("{kind}Order"))? else { continue };
        let numbers = order.get(4..).filter(|n| n.len() % 2 == 0).ok_or_else(loads)?;
        for number in numbers.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])) {
            let Some(option) = read(&format!("{kind}{number:04X}"))? else { continue };
            device_path(&option).is_some_and(boot_measure::own_place).then_some(()).ok_or_else(loads)?;
        }
    }
    Ok(())
}

fn loads(option: &[u8]) -> Option<String> {
    boot_measure::file_path(device_path(option)?)
}

fn device_path(option: &[u8]) -> Option<&[u8]> {
    let at = 4 + 4;
    let length = option.get(at..at + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize)?;
    let name_end = at + 2 + option.get(at + 2..)?.chunks_exact(2).position(|c| c == [0, 0])? * 2 + 2;
    option.get(name_end..name_end.checked_add(length)?)
}

fn cleared(root: &Root, target: Target, folders: &[PathBuf], fallback: Fallback, owned: &BTreeSet<String>) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    files(&at(GRUB), &mut found)?;
    for folder in folders.iter().filter(|f| lower(f) == OWN || (lower(f) == FALLBACK && fallback == Fallback::Ours)) {
        files(folder, &mut found)?;
    }
    Ok(found.into_iter().filter(|f| !kept_while_made(&root.real(f), target, owned)).collect())
}

fn files(dir: &Path, found: &mut Vec<PathBuf>) -> Outcome {
    let list = match std::fs::read_dir(dir) {
        Ok(list) => list,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("{}: {e}", dir.display())),
    };
    for entry in list {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        let kind = std::fs::symlink_metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if kind.is_dir() {
            files(&path, found)?;
        } else {
            found.push(path);
        }
    }
    Ok(())
}

fn kept_while_made(path: &str, target: Target, owned: &BTreeSet<String>) -> bool {
    if owned.contains(path) {
        return true;
    }
    if let Some(name) = path.strip_prefix(&format!("{GRUB}/")) {
        let from_package = |source: Option<String>| source.is_some_and(|s| owned.contains(&s));
        return MADE_HERE.contains(&name) || (name == "fonts/unicode.pf2" && owned.contains(FONT))
            || from_package(module(name, target)) || from_package(translation(name));
    }
    efi_name(path).is_some_and(|n| source_of(n).is_some() || n.eq_ignore_ascii_case("grub.cfg"))
}

fn boot_disk() -> Option<String> {
    let part = strict(&["findmnt", "-no", "SOURCE", "/boot"]).ok()?;
    let disk = strict(&["lsblk", "-ndo", "PKNAME", part.trim()]).ok()?;
    let disk = disk.trim();
    (!disk.is_empty() && disk.bytes().all(|b| b.is_ascii_alphanumeric())).then(|| format!("/dev/{disk}"))
}

fn taken() -> Result<boot_record::Record, String> {
    let roots: Vec<_> = boot_record::ROOTS.iter().map(at).collect();
    boot_record::take(&roots.iter().map(|p| p.as_path()).collect::<Vec<_>>())
}

fn make(argv: &[&str]) -> Outcome {
    let argv = [&LIMIT[..], argv].concat();
    #[cfg(test)]
    if let Some(answer) = super::super::stand_in::run(&argv) {
        return answer;
    }
    boot_menu::remake_with(&argv)
}

fn strict(argv: &[&str]) -> Result<String, String> {
    #[cfg(test)]
    if let Some(answer) = super::super::stand_in::said(argv) {
        return answer;
    }
    trust::reading(argv)
}
