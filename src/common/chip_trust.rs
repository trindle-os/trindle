//! Whether the start-up files on /boot and the EFI partition are ones the installed packages vouch for.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::boot_record::Record;

const MAKERS: &[&str] = &["initramfs-tools", "initramfs-tools-core", "grub-common", "grub2-common", "grub-efi-amd64-bin",
                          "grub-efi-amd64-signed", "grub-efi-ia32-bin", "grub-pc-bin", "shim-signed",
                          "shim-helpers-amd64-signed", "shim-helpers-i386-signed", "shim-unsigned"];
const EFI: &str = "/sys/firmware/efi";
const FIRMWARE_SIZE: &str = "/sys/firmware/efi/fw_platform_size";
pub const GRUB: &str = "/boot/grub";
pub const GRUBENV: &str = "/boot/grub/grubenv";
pub const EFI_DIR: &str = "/boot/efi/EFI";
pub const OWN: &str = "trindle";
pub const FALLBACK: &str = "boot";
pub const MADE_HERE: [&str; 3] = ["grub.cfg", "trindle-snapshots.cfg", "trindle-snapshots.new"];
pub const LEFT_OUT: [&str; 6] = ["/usr/share/doc", "/usr/share/man", "/usr/share/groff", "/usr/share/info", "/usr/share/lintian", "/usr/share/linda"];
pub const FONT: &str = "/usr/share/grub/unicode.pf2";
const MADE_BY_GRUB: [&str; 4] = ["core.efi", "core.img", "grub.efi", "load.cfg"];
const LOADERS: [(&str, &str); 12] = [
    ("shimx64.efi", "/usr/lib/shim/shimx64.efi.signed"), ("bootx64.efi", "/usr/lib/shim/shimx64.efi.signed"),
    ("mmx64.efi", "/usr/lib/shim/mmx64.efi.signed"), ("fbx64.efi", "/usr/lib/shim/fbx64.efi.signed"),
    ("bootx64.csv", "/usr/lib/shim/BOOTX64.CSV"), ("grubx64.efi", "/usr/lib/grub/x86_64-efi-signed/grubx64.efi.signed"),
    ("shimia32.efi", "/usr/lib/shim/shimia32.efi.signed"), ("bootia32.efi", "/usr/lib/shim/shimia32.efi.signed"),
    ("mmia32.efi", "/usr/lib/shim/mmia32.efi.signed"), ("fbia32.efi", "/usr/lib/shim/fbia32.efi.signed"),
    ("bootia32.csv", "/usr/lib/shim/BOOTIA32.CSV"), ("grubia32.efi", "/usr/lib/grub/i386-efi-signed/grubia32.efi.signed"),
];

pub struct Root(pub PathBuf);

impl Root {
    pub fn at(&self, path: &str) -> PathBuf {
        self.0.join(path.trim_start_matches('/'))
    }

    pub fn real(&self, path: &Path) -> String {
        path.strip_prefix(&self.0).map(|p| format!("/{}", p.display())).unwrap_or_else(|_| path.display().to_string())
    }
}

#[derive(Clone, Copy)]
pub enum Target {
    Bios,
    Efi(&'static str),
}

impl Target {
    pub fn of(root: &Root) -> Target {
        if !root.at(EFI).exists() {
            return Target::Bios;
        }
        let small = std::fs::read_to_string(root.at(FIRMWARE_SIZE)).is_ok_and(|s| s.trim() == "32");
        Target::Efi(if small { "--target=i386-efi" } else { "--target=x86_64-efi" })
    }

    pub fn modules(self) -> &'static str {
        match self {
            Target::Bios => "i386-pc",
            Target::Efi("--target=i386-efi") => "i386-efi",
            Target::Efi(_) => "x86_64-efi",
        }
    }
}

pub fn vouched(read: &dyn Fn(&[&str]) -> Result<String, String>) -> Option<BTreeSet<String>> {
    let owners = read(&["dpkg", "-S", "/boot"]).ok()?;
    let mut packages: Vec<String> = owners.lines().filter_map(|l| l.strip_suffix(": /boot"))
        .flat_map(|names| names.split(", ")).map(|n| n.trim().to_string()).collect();
    let installed = read(&["dpkg-query", "-W", "-f=${db:Status-Abbrev} ${Package}\n"]).ok()?;
    let installed: BTreeSet<&str> = installed.lines().filter_map(|l| l.strip_prefix("ii ")).map(str::trim).collect();
    for maker in MAKERS.iter().filter(|m| installed.contains(*m)) {
        if !packages.iter().any(|p| p == maker) {
            packages.push(maker.to_string());
        }
    }
    if packages.is_empty() || packages.iter().any(|p| p.starts_with('-')) {
        return None;
    }
    let names: Vec<&str> = packages.iter().map(String::as_str).collect();
    let verify = read(&[&["dpkg", "--verify"][..], &names[..]].concat()).ok()?;
    if not_as_packaged(&verify).is_some() {
        return None;
    }
    let files = read(&[&["dpkg", "-L"][..], &names[..]].concat()).ok()?;
    Some(files.lines().filter(|l| l.starts_with('/')).map(str::to_string).collect())
}

fn not_as_packaged(verify: &str) -> Option<&str> {
    verify.lines().find(|l| !l.trim().is_empty() && !own_setting(l) && !left_out(l))
}

fn own_setting(line: &str) -> bool {
    let words: Vec<&str> = line.split_whitespace().collect();
    matches!(words[..], [_, "c", path] if !path.starts_with("/boot"))
}

fn left_out(line: &str) -> bool {
    let words: Vec<&str> = line.split_whitespace().collect();
    matches!(words[..], ["missing", path] if LEFT_OUT.iter().any(|d| path.strip_prefix(d).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))))
}

pub fn outside_grub(root: &Root, record: &Record, owned: &BTreeSet<String>) -> bool {
    record.keys().map(|k| root.real(Path::new(k))).all(|path| {
        path.starts_with(&format!("{GRUB}/")) || path.starts_with(&format!("{EFI_DIR}/")) || owned.contains(&path) || image_made(root, &path, owned)
    })
}

fn image_made(root: &Root, path: &str, owned: &BTreeSet<String>) -> bool {
    let kernel = |v: &str| format!("/boot/vmlinuz-{v}");
    path.strip_prefix("/boot/initrd.img-").is_some_and(|v| {
        !v.is_empty() && !v.contains('/') && !v.starts_with('.') && owned.contains(&kernel(v))
            && std::fs::symlink_metadata(root.at(&kernel(v))).is_ok_and(|m| m.file_type().is_file())
    })
}

pub fn lower(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

pub fn source_of(name: &str) -> Option<&'static str> {
    LOADERS.iter().find(|(n, _)| name.eq_ignore_ascii_case(n)).map(|(_, s)| *s)
}

pub fn copy_of_package(root: &Root, file: &Path, owned: &BTreeSet<String>) -> bool {
    source_of(&lower(file)).is_some_and(|s| same(root, file, s, owned))
}

fn same(root: &Root, file: &Path, source: &str, owned: &BTreeSet<String>) -> bool {
    owned.contains(source) && matches!((std::fs::read(file), std::fs::read(root.at(source))), (Ok(a), Ok(b)) if a == b)
}

pub fn module(name: &str, target: Target) -> Option<String> {
    let file = name.strip_prefix(target.modules())?.strip_prefix('/').filter(|f| !f.contains('/') && !f.starts_with('.'))?;
    Some(format!("/usr/lib/grub/{}/{file}", target.modules()))
}

pub fn translation(name: &str) -> Option<String> {
    let lang = name.strip_prefix("locale/")?.strip_suffix(".mo").filter(|l| !l.contains('/') && !l.starts_with('.') && !l.is_empty())?;
    Some(format!("/usr/share/locale/{lang}/LC_MESSAGES/grub.mo"))
}

pub fn efi_name(path: &str) -> Option<&str> {
    let rest = path.strip_prefix(&format!("{EFI_DIR}/"))?;
    let (folder, name) = rest.split_once('/')?;
    ([OWN, FALLBACK].iter().any(|f| folder.eq_ignore_ascii_case(f)) && !name.contains('/')).then_some(name)
}

pub fn made(root: &Root, record: &Record, owned: &BTreeSet<String>, target: Target) -> bool {
    record.keys().all(|key| {
        let path = root.real(Path::new(key));
        let file = Path::new(key);
        if owned.contains(&path) {
            return true;
        }
        if let Some(name) = path.strip_prefix(&format!("{GRUB}/")) {
            let copied = [("fonts/unicode.pf2" == name).then(|| FONT.to_string()), module(name, target), translation(name)];
            return MADE_HERE.contains(&name) || (path == GRUBENV && empty_settings(file))
                || name.strip_prefix(target.modules()).and_then(|m| m.strip_prefix('/')).is_some_and(|m| MADE_BY_GRUB.contains(&m))
                || copied.iter().any(|s| s.as_ref().is_some_and(|s| same(root, file, s, owned)));
        }
        match efi_name(&path) {
            Some(n) if n.eq_ignore_ascii_case("grub.cfg") => leads_to_menu(file),
            Some(n) if n.to_ascii_lowercase().starts_with("grub") && source_of(n).is_none_or(|s| !owned.contains(s)) => true,
            Some(n) => copy_of_package(root, file, owned) && source_of(n).is_some(),
            None => !in_own_folder(&path),
        }
    })
}

fn in_own_folder(path: &str) -> bool {
    path.strip_prefix(&format!("{EFI_DIR}/")).and_then(|r| r.split('/').next()).is_some_and(|f| f.eq_ignore_ascii_case(OWN) || f.eq_ignore_ascii_case(FALLBACK))
}

fn empty_settings(file: &Path) -> bool {
    std::fs::read(file).is_ok_and(|b| b.len() == 1024 && b.starts_with(b"# GRUB Environment Block\n") && b.split(|c| *c == b'\n').all(|l| l.starts_with(b"#")))
}

pub fn leads_to_menu(file: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(file) else { return false };
    text.len() < 1024 && text.lines().map(str::trim).filter(|l| !l.is_empty()).all(|l| {
        l.split_whitespace().next().is_some_and(|w| matches!(w, "search.fs_uuid" | "search.fs_label" | "search"))
            || l.starts_with("set prefix=") || l == "configfile $prefix/grub.cfg"
    })
}

pub fn reading(argv: &[&str]) -> Result<String, String> {
    let out = std::process::Command::new(argv[0]).args(&argv[1..]).env("LC_ALL", "C").stdin(std::process::Stdio::null()).output().map_err(|e| e.to_string())?;
    let err = String::from_utf8_lossy(&out.stderr);
    if !out.status.success() || !err.trim().is_empty() {
        return Err(err.trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
