//! The record of every start-up file the chip's last approval covered.

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt::Write;
use crate::chip_pin::approve::hex;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const DIR: &str = "/swap/trindle-boot";
pub const RECORD: &str = "/swap/trindle-boot/record";
pub const ROOTS: &[&str] = &["/boot", "/boot/efi/EFI"];
const UNMEASURED: &[&str] = &["/boot/grub/trindle-snapshots.cfg", "/boot/grub/trindle-snapshots.new"];
const MOST_FILES: usize = 4096;
const MOST_BYTES: u64 = 2 << 30;

pub type Record = BTreeMap<String, String>;

pub fn take(roots: &[&Path]) -> Result<Record, String> {
    let mut record = Record::new();
    let mut bytes = 0;
    for root in roots {
        walk(root, &mut record, &mut bytes)?;
    }
    Ok(record)
}

fn walk(dir: &Path, record: &mut Record, bytes: &mut u64) -> Result<(), String> {
    let list = match std::fs::read_dir(dir) {
        Ok(list) => list,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("{}: {e}", dir.display())),
    };
    for entry in list {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        let name = path.to_string_lossy().into_owned();
        let kind = std::fs::symlink_metadata(&path).map_err(|e| format!("{name}: {e}"))?;
        if UNMEASURED.contains(&name.as_str()) || record.contains_key(&name) || other_systems(&name) {
            continue;
        }
        if kind.is_symlink() {
            let to = std::fs::read_link(&path).map_err(|e| format!("{name}: {e}"))?;
            record.insert(name, hex(&Sha256::digest(format!("link to {}", to.to_string_lossy()))));
        } else if kind.is_dir() {
            walk(&path, record, bytes)?;
        } else if kind.is_file() {
            *bytes += kind.len();
            if record.len() >= MOST_FILES || *bytes > MOST_BYTES {
                return Err(format!("{}: too many start-up files", dir.display()));
            }
            record.insert(name, hash(&path)?);
        }
    }
    Ok(())
}

fn other_systems(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    let folder = lower.find("/efi/efi/").and_then(|at| lower[at + 9..].split('/').next());
    folder.is_some_and(|f| !f.is_empty() && !["trindle", "boot", "debian"].contains(&f))
}

pub fn hash(path: &Path) -> Result<String, String> {
    let mut file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut sha = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => sha.update(&buf[..n]),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    Ok(hex(&sha.finalize()))
}

pub fn changed(was: &Record, now: &Record) -> Vec<String> {
    let mut paths: Vec<String> = was.iter().filter(|(p, h)| now.get(*p) != Some(h)).map(|(p, _)| p.clone()).collect();
    paths.extend(now.keys().filter(|p| !was.contains_key(*p)).cloned());
    paths.sort();
    paths
}

pub fn to_text(record: &Record) -> String {
    record.iter().fold(String::new(), |mut s, (p, h)| {
        let _ = writeln!(s, "{h} {p}");
        s
    })
}

pub fn from_text(text: &str) -> Option<Record> {
    let lines = text.lines().map(|l| {
        let (h, p) = l.split_once(' ')?;
        let sound = h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()) && p.starts_with('/');
        sound.then(|| (p.to_string(), h.to_string()))
    });
    lines.filter(|l| l.as_ref().is_none_or(|(p, _)| !other_systems(p))).collect()
}

pub fn save(record: &Record, at: &Path) -> Result<(), String> {
    keep(to_text(record).as_bytes(), at)?;
    match std::fs::remove_file(since(at)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {e}", since(at).display())),
        _ => Ok(()),
    }
}

pub fn save_after_start(record: &Record, at: &Path) -> Result<(), String> {
    save(record, at)?;
    keep(this_boot().as_bytes(), &since(at))
}

pub fn note_since_start(at: &Path) -> Result<(), String> {
    keep(this_boot().as_bytes(), &since(at))
}

pub fn forget(at: &Path) -> Result<(), String> {
    for path in [at.to_path_buf(), since(at)] {
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.to_string()),
            _ => {}
        }
    }
    Ok(())
}

pub fn saved_since_start(at: &Path) -> bool {
    let boot = this_boot();
    !boot.is_empty() && std::fs::read_to_string(since(at)).is_ok_and(|s| s == boot)
}

fn since(at: &Path) -> PathBuf {
    at.with_file_name("recorded-since")
}

fn this_boot() -> String {
    std::fs::read_to_string("/proc/sys/kernel/random/boot_id").map(|s| s.trim().to_string()).unwrap_or_default()
}

pub fn keep(bytes: &[u8], at: &Path) -> Result<(), String> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let dir = at.parent().ok_or("no folder")?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let new: PathBuf = at.with_extension("new");
    let _ = std::fs::remove_file(&new);
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW)
        .open(&new).map_err(|e| format!("{}: {e}", new.display()))?;
    file.write_all(bytes).and_then(|()| file.sync_all()).map_err(|e| format!("{}: {e}", new.display()))?;
    std::fs::rename(&new, at).map_err(|e| format!("{}: {e}", at.display()))?;
    sync_dir(dir)
}

pub fn sync_dir(dir: &Path) -> Result<(), String> {
    for d in [Some(dir), dir.parent().filter(|p| !p.as_os_str().is_empty())].into_iter().flatten() {
        std::fs::File::open(d).and_then(|f| f.sync_all()).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    Ok(())
}

pub fn load(at: &Path) -> Option<Record> {
    let meta = std::fs::symlink_metadata(at).ok()?;
    if !meta.is_file() || meta.len() > 1 << 20 {
        return None;
    }
    from_text(&std::fs::read_to_string(at).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_synced_with_the_one_that_holds_it() {
        let dir = crate::common::files::private_temp("sync-dir").unwrap();
        assert_eq!(sync_dir(&dir), Ok(()));
        assert!(sync_dir(&dir.join("not there")).is_err());
    }

    fn tree() -> PathBuf {
        let dir = crate::common::files::private_temp("boot-record").unwrap();
        for (p, t) in [("boot/vmlinuz-6.12.9", "kernel"), ("boot/initrd.img-6.12.9", "image"), ("boot/grub/grub.cfg", "menu"),
                       ("efi/EFI/trindle/shimx64.efi", "shim"), ("efi/EFI/trindle/grubx64.efi", "grub"),
                       ("efi/EFI/Microsoft/Boot/bootmgfw.efi", "theirs"), ("efi/EFI/ubuntu/shimx64.efi", "another system's"),
                       ("efi/EFI/debian/grub.cfg", "the small file Debian's signed GRUB reads first")] {
            std::fs::create_dir_all(dir.join(p).parent().unwrap()).unwrap();
            std::fs::write(dir.join(p), t).unwrap();
        }
        dir
    }

    #[test]
    fn every_start_up_file_is_recorded_and_any_change_is_found() {
        let dir = tree();
        let roots = [dir.join("boot"), dir.join("efi/EFI")];
        let roots: Vec<&Path> = roots.iter().map(PathBuf::as_path).collect();
        let was = take(&roots).unwrap();
        assert_eq!(was.len(), 6, "{was:?}");
        assert!(changed(&was, &take(&roots).unwrap()).is_empty());
        std::fs::write(dir.join("efi/EFI/trindle/grubx64.efi"), "another grub").unwrap();
        std::fs::write(dir.join("efi/EFI/Microsoft/Boot/bootmgfw.efi"), "theirs, updated").unwrap();
        std::fs::write(dir.join("boot/grub/extra.mod"), "new").unwrap();
        std::fs::remove_file(dir.join("boot/vmlinuz-6.12.9")).unwrap();
        std::os::unix::fs::symlink("initrd.img-6.12.9", dir.join("boot/initrd.img")).unwrap();
        let now = take(&roots).unwrap();
        let name = |p: &str| dir.join(p).to_string_lossy().into_owned();
        assert_eq!(changed(&was, &now), {
            let mut v = vec![name("boot/grub/extra.mod"), name("boot/initrd.img"), name("boot/vmlinuz-6.12.9"), name("efi/EFI/trindle/grubx64.efi")];
            v.sort();
            v
        });
        assert_ne!(now[&name("boot/initrd.img")], now[&name("boot/initrd.img-6.12.9")], "a link is not followed");
    }

    #[test]
    fn a_record_newer_than_this_start_is_known_only_until_a_restart() {
        let dir = crate::common::files::private_temp("record-since").unwrap();
        let at = dir.join("record");
        let record = Record::from([("/boot/grub/grub.cfg".to_string(), "a".repeat(64))]);
        save(&record, &at).unwrap();
        assert!(!saved_since_start(&at), "an ordinary save");
        save_after_start(&record, &at).unwrap();
        assert!(saved_since_start(&at), "saved after this start read its files");
        assert_eq!(load(&at), Some(record.clone()));
        std::fs::write(since(&at), "another start").unwrap();
        assert!(!saved_since_start(&at), "a restart since");
        save_after_start(&record, &at).unwrap();
        save(&record, &at).unwrap();
        assert!(!saved_since_start(&at) && !since(&at).exists(), "an ordinary save after it");
    }

    #[test]
    fn a_mark_with_no_record_holds_until_a_restart_or_forgotten() {
        let dir = crate::common::files::private_temp("record-since-alone").unwrap();
        let at = dir.join("keep/record");
        assert!(!saved_since_start(&at));
        note_since_start(&at).unwrap();
        assert!(saved_since_start(&at) && load(&at).is_none(), "the mark and no record");
        std::fs::write(since(&at), "another start").unwrap();
        assert!(!saved_since_start(&at), "a restart since");
        save_after_start(&Record::from([("/boot/grub/grub.cfg".to_string(), "a".repeat(64))]), &at).unwrap();
        assert_eq!(forget(&at), Ok(()));
        assert!(!at.exists() && !since(&at).exists());
        assert_eq!(forget(&at), Ok(()), "nothing there to forget");
    }

    #[test]
    fn a_record_is_saved_privately_and_read_back_and_a_spoilt_one_is_refused() {
        let dir = tree();
        let record = take(&[dir.join("boot").as_path()]).unwrap();
        let at = dir.join("keep/record");
        save(&record, &at).unwrap();
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&at).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(load(&at), Some(record));
        assert_eq!(from_text("abc /boot/x\n"), None);
        let older = format!("{0} /boot/efi/EFI/Microsoft/Boot/bootmgfw.efi\n{0} /boot/efi/EFI/Trindle/grubx64.efi\n", "a".repeat(64));
        assert_eq!(from_text(&older).map(|r| r.into_keys().collect::<Vec<_>>()), Some(vec!["/boot/efi/EFI/Trindle/grubx64.efi".to_string()]),
                   "another system's folder, recorded before they were left out");
        assert_eq!(from_text(&format!("{} boot/x\n", "a".repeat(64))), None, "only absolute paths");
    }
}
