//! Btrfs system snapshots via snapper, and the GRUB submenu that boots them.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::common::run::text;

pub const CONFIG: &str = "root";
pub const READ_ONLY_MARKER: &str = "/etc/trindle/read-only-system";

#[derive(Clone, Debug)]
pub struct Snapshot {
    pub number: u32,
    pub kind: String,
    pub date: String,
    pub description: String,
    pub important: bool,
}

impl Snapshot {
    pub fn what(&self) -> String {
        crate::common::snapshot_title::what_alone(&self.kind, &self.description)
    }
}

pub fn root_fs() -> String {
    text(&["findmnt", "-no", "FSTYPE", "/"])
}

pub fn root_subvolume() -> String {
    text(&["findmnt", "-no", "FSROOT", "/"])
}

pub fn home_separate() -> bool {
    text(&["findmnt", "-no", "TARGET", "/home"]) == "/home"
}

pub fn available() -> bool {
    Path::new("/etc/snapper/configs").join(CONFIG).exists()
}

pub const SET_ASIDE: &str = "/var/lib/trindle/set-aside";

pub fn set_aside() -> Vec<String> {
    std::fs::read_to_string(SET_ASIDE).unwrap_or_default().lines()
        .map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
}

pub fn booted_snapshot() -> Option<u32> {
    let cmdline = std::fs::read_to_string("/proc/cmdline").unwrap_or_default();
    cmdline.split_whitespace().find_map(|w| w.strip_prefix("trindle.snapshot=")).and_then(|n| n.parse().ok())
}

pub fn parse_list(json: &str) -> Vec<Snapshot> {
    let v: Value = serde_json::from_str(json).unwrap_or(Value::Null);
    let mut out: Vec<Snapshot> = v[CONFIG].as_array().map(|a| a.iter().filter_map(|s| {
        let number = s["number"].as_u64()? as u32;
        (number != 0).then(|| Snapshot {
            number,
            kind: s["type"].as_str().unwrap_or("single").to_string(),
            date: s["date"].as_str().unwrap_or("").to_string(),
            description: s["description"].as_str().unwrap_or("").to_string(),
            important: s["userdata"]["important"].as_str() == Some("yes"),
        })
    }).collect()).unwrap_or_default();
    out.sort_by_key(|s| std::cmp::Reverse(s.number));
    out
}

pub(crate) fn xml_field(xml: &str, tag: &str) -> String {
    let open = format!("<{tag}>");
    xml.split(&open).nth(1).and_then(|r| r.split(&format!("</{tag}>")).next()).unwrap_or("")
        .replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'")
}

fn grub_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn kernel_in(boot: &Path, snapshot: &Path) -> Option<(String, String)> {
    let mut kernels: Vec<String> = std::fs::read_dir(boot).ok()?.flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.starts_with("vmlinuz-"))
        .collect();
    kernels.sort_by(|a, b| version_order(b, a));
    kernels.into_iter().find_map(|k| {
        let version = k.trim_start_matches("vmlinuz-");
        let initrd = format!("initrd.img-{version}");
        let modules = ["usr/lib/modules", "lib/modules"].iter().any(|m| snapshot.join(m).join(version).is_dir());
        (boot.join(&initrd).exists() && modules).then_some((k, initrd))
    })
}

fn version_order(a: &str, b: &str) -> std::cmp::Ordering {
    let key = |s: &str| s.split(|c: char| !c.is_ascii_digit()).filter_map(|p| p.parse::<u64>().ok()).collect::<Vec<_>>();
    key(a).cmp(&key(b))
}

pub fn grub_main() -> i32 {
    if !available() || root_fs() != "btrfs" {
        return 0;
    }
    let sub = root_subvolume();
    if sub.is_empty() || sub == "/" {
        return 0;
    }
    let uuid = text(&["findmnt", "-no", "UUID", "/"]);
    if uuid.is_empty() {
        return 0;
    }
    let boot_separate = text(&["findmnt", "-no", "TARGET", "/boot"]) == "/boot";
    let boot_uuid = if boot_separate { text(&["findmnt", "-no", "UUID", "/boot"]) } else { uuid.clone() };
    let mut numbers: Vec<u32> = std::fs::read_dir("/.snapshots").map(|d| d.flatten()
        .filter_map(|e| e.file_name().to_string_lossy().parse().ok()).collect()).unwrap_or_default();
    numbers.sort_unstable_by(|a, b| b.cmp(a));
    let own = format!("{} {}", std::env::var("GRUB_CMDLINE_LINUX").unwrap_or_default(),
                      std::env::var("GRUB_CMDLINE_LINUX_DEFAULT").unwrap_or_else(|_| "quiet".into()));
    let extra = format!("{} systemd.mask=systemd-remount-fs.service systemd.mask=snapper-boot.service",
                        own.split_whitespace().filter(|w| !w.starts_with("root=") && !w.starts_with("rootflags="))
                            .collect::<Vec<_>>().join(" "));
    let mut entries = Vec::new();
    for n in numbers.into_iter().take(12) {
        let base = PathBuf::from(format!("/.snapshots/{n}"));
        let info = std::fs::read_to_string(base.join("info.xml")).unwrap_or_default();
        if !base.join("snapshot").is_dir() {
            continue;
        }
        let boot_dir = if boot_separate { PathBuf::from("/boot") } else { base.join("snapshot/boot") };
        let Some((kernel, initrd)) = kernel_in(&boot_dir, &base.join("snapshot")) else { continue };
        let snap_sub = format!("{}/.snapshots/{n}/snapshot", sub.trim_end_matches('/'));
        let prefix = if boot_separate { String::new() } else { format!("{snap_sub}/boot") };
        let desc = xml_field(&info, "description");
        let kind = xml_field(&info, "type");
        let title = crate::common::snapshot_title::title(n, &xml_field(&info, "date"), &kind, &desc);
        entries.push(format!(
            "    menuentry {} --class trindle {{\n\
             \x20       insmod btrfs\n\
             \x20       search --no-floppy --fs-uuid --set=root {boot_uuid}\n\
             \x20       echo 'Starting from snapshot {n}. Nothing done here is kept.'\n\
             \x20       linux {prefix}/{kernel} root=UUID={uuid} rootflags=subvol={} ro trindle.snapshot={n} {extra}\n\
             \x20       initrd {prefix}/{initrd}\n\
             \x20   }}\n",
            grub_quote(&title), snap_sub.trim_start_matches('/')));
    }
    match menu(&entries, Path::new(LIST)) {
        Ok(text) => print!("{text}"),
        Err(e) => eprintln!("trindle: could not write {LIST}: {e}"),
    }
    0
}

pub const LIST: &str = "/boot/grub/trindle-snapshots.cfg";

fn menu(entries: &[String], list: &Path) -> std::io::Result<String> {
    if entries.is_empty() {
        return match std::fs::remove_file(list) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(String::new()),
        };
    }
    if let Err(e) = crate::common::files::write_whole(list, entries.concat().as_bytes()) {
        if !list.exists() {
            return Err(e);
        }
        eprintln!("trindle: could not write {}: {e}; the list before it stays", list.display());
    }
    let name = list.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
    Ok(format!("submenu 'Trindle snapshots' {{\n    configfile ${{prefix}}/{name}\n}}\n"))
}

pub fn list_argv() -> [&'static str; 6] {
    ["snapper", "--utc", "--jsonout", "-c", CONFIG, "list"]
}

pub const KEEP_LEAST: u32 = 2;
pub const SPACE_LIMIT: &str = "0.5";
pub const FREE_LIMIT: &str = "0.2";
pub const SYSTEM_MOST: u32 = 10;
pub const SYSTEM_MOST_IMPORTANT: u32 = 5;

pub fn limit_range(most: u32) -> String {
    format!("{KEEP_LEAST}-{most}")
}

pub fn room_values() -> Vec<String> {
    vec![format!("SPACE_LIMIT={SPACE_LIMIT}"), format!("FREE_LIMIT={FREE_LIMIT}")]
}

pub fn system_limits() -> Vec<String> {
    let mut all = vec![format!("NUMBER_LIMIT={}", limit_range(SYSTEM_MOST)),
                       format!("NUMBER_LIMIT_IMPORTANT={}", limit_range(SYSTEM_MOST_IMPORTANT))];
    all.extend(room_values());
    all
}

pub fn system_config_values() -> Vec<String> {
    let mut all = vec!["TIMELINE_CREATE=no".to_string()];
    all.extend(system_limits());
    all.extend(["ALLOW_GROUPS=sudo".to_string(), "SYNC_ACL=yes".to_string()]);
    all
}

pub fn system_limits_to_fix(config: &str) -> Option<Vec<String>> {
    let value = |key: &str| config.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim() == key).then(|| v.trim().trim_matches('"').to_string())
    });
    let ranged = |key: &str| value(key).is_some_and(|v| v.contains('-'));
    if ranged("NUMBER_LIMIT") && ranged("NUMBER_LIMIT_IMPORTANT") {
        return None;
    }
    let mut argv: Vec<String> = ["snapper", "--no-dbus", "-c", CONFIG, "set-config"].map(String::from).into();
    argv.extend(system_limits());
    Some(argv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_is_booted_with_the_newest_kernel_it_has_modules_for() {
        let dir = std::env::temp_dir().join(format!("trindle-snapshot-kernels-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (boot, snapshot) = (dir.join("boot"), dir.join("snapshot"));
        std::fs::create_dir_all(&boot).unwrap();
        for v in ["6.12.9-amd64", "6.12.10-amd64", "6.12.11-amd64"] {
            std::fs::write(boot.join(format!("vmlinuz-{v}")), "").unwrap();
            std::fs::write(boot.join(format!("initrd.img-{v}")), "").unwrap();
        }
        std::fs::remove_file(boot.join("initrd.img-6.12.11-amd64")).unwrap();
        std::fs::create_dir_all(snapshot.join("usr/lib/modules/6.12.9-amd64")).unwrap();
        std::fs::create_dir_all(snapshot.join("lib/modules/6.12.10-amd64")).unwrap();
        assert_eq!(kernel_in(&boot, &snapshot), Some(("vmlinuz-6.12.10-amd64".into(), "initrd.img-6.12.10-amd64".into())));
        std::fs::remove_dir_all(snapshot.join("lib")).unwrap();
        assert_eq!(kernel_in(&boot, &snapshot).map(|k| k.0), Some("vmlinuz-6.12.9-amd64".to_string()));
        std::fs::remove_dir_all(snapshot.join("usr")).unwrap();
        assert_eq!(kernel_in(&boot, &snapshot), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_boot_menu_stays_the_same_as_snapshots_come_and_go() {
        let dir = crate::common::files::private_temp("grub-list").unwrap();
        let list = dir.join("trindle-snapshots.cfg");
        let one = vec!["    menuentry 'Snapshot 7' {\n    }\n".to_string()];
        let two = vec![one[0].clone(), "    menuentry 'Snapshot 8' {\n    }\n".to_string()];
        let first = menu(&one, &list).unwrap();
        assert_eq!(menu(&two, &list).unwrap(), first);
        assert!(!first.contains("Snapshot"), "{first}");
        assert!(first.contains("configfile ${prefix}/trindle-snapshots.cfg"), "{first}");
        assert_eq!(std::fs::read_to_string(&list).unwrap(), two.concat());
        let names: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(names, [std::ffi::OsString::from("trindle-snapshots.cfg")]);
        let elsewhere = dir.join("elsewhere");
        std::os::unix::fs::symlink(&elsewhere, dir.join("trindle-snapshots.new")).unwrap();
        menu(&one, &list).unwrap();
        assert!(!elsewhere.exists(), "written through a link");
        std::fs::remove_file(dir.join("trindle-snapshots.new")).unwrap();
        std::fs::set_permissions(&dir, std::os::unix::fs::PermissionsExt::from_mode(0o500)).unwrap();
        let kept = menu(&two, &list);
        std::fs::set_permissions(&dir, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
        assert_eq!(kept.unwrap(), first);
        assert_eq!(std::fs::read_to_string(&list).unwrap(), one.concat());
        assert_eq!(menu(&[], &list).unwrap(), "");
        assert!(!list.exists(), "no snapshots, no list");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn snapshots_are_named_by_the_clock_and_what_they_are() {
        use crate::common::snapshot_title::{local_label, what_it_is};
        assert!(local_label("2026-10-04 09:34:12").is_some());
        assert!(local_label("not a date").is_none());
        assert_eq!(what_it_is("single", "boot"), "when the computer started");
    }

    #[test]
    fn snapper_list_is_read() {
        let json = r#"{"root":[{"number":0,"type":"single","pre-number":null,"date":"","description":"current","userdata":null},
            {"number":7,"type":"pre","pre-number":null,"date":"2026-09-19 20:00:00","description":"apt","userdata":{"important":"yes"}},
            {"number":8,"type":"post","pre-number":7,"date":"2026-09-19 20:01:00","description":"apt","userdata":null}]}"#;
        let list = parse_list(json);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].number, 8);
        assert_eq!(list[1].what(), "Before software change");
        assert!(list[1].important);
    }

    #[test]
    fn info_xml_fields() {
        let xml = "<snapshot>\n  <type>pre</type>\n  <num>7</num>\n  <date>2026-09-19 20:00:00</date>\n  <description>A &amp; B</description>\n</snapshot>";
        assert_eq!(xml_field(xml, "description"), "A & B");
        assert_eq!(xml_field(xml, "type"), "pre");
        assert_eq!(grub_quote("it's"), "'it'\\''s'");
    }
}

#[cfg(test)]
mod list_tests {
    use super::{system_config_values, system_limits_to_fix};

    #[test]
    fn the_list_asks_for_dates_in_utc_everywhere() {
        let a = super::list_argv();
        assert!(a.contains(&"--utc"), "snapper's list is read in UTC");
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for f in [
            "src/settings/panels/snapshots.rs", "src/disks/mod.rs", "src/disks/actions.rs", "src/disks/app.rs", "src/disks/cards.rs", "src/disks/job.rs",
            "src/disks/map.rs", "src/disks/model.rs", "src/disks/refresh.rs", "src/disks/rows.rs", "src/disks/steps.rs", "src/disks/udisks.rs",
            "src/disks/view.rs",
        ] {
            let text = std::fs::read_to_string(root.join(f)).unwrap();
            assert!(!text.contains("\"snapper\", \"--jsonout\""), "{f} builds its own snapper list command");
        }
    }

    #[test]
    fn the_system_config_limits_are_ranges_so_a_full_disk_is_cleaned() {
        let set = system_config_values();
        for want in ["NUMBER_LIMIT=2-10", "NUMBER_LIMIT_IMPORTANT=2-5", "SPACE_LIMIT=0.5", "FREE_LIMIT=0.2", "TIMELINE_CREATE=no", "ALLOW_GROUPS=sudo", "SYNC_ACL=yes"] {
            assert!(set.iter().any(|v| v == want), "{want} in {set:?}");
        }
    }

    #[test]
    fn an_old_system_config_with_single_numbers_is_given_the_ranges_once() {
        let old = "SUBVOLUME=\"/\"\nNUMBER_LIMIT=\"10\"\nNUMBER_LIMIT_IMPORTANT=\"5\"\nSPACE_LIMIT=\"0.5\"\n";
        let fix = system_limits_to_fix(old).expect("a single number is mended");
        assert_eq!(fix.join(" "), "snapper --no-dbus -c root set-config NUMBER_LIMIT=2-10 NUMBER_LIMIT_IMPORTANT=2-5 SPACE_LIMIT=0.5 FREE_LIMIT=0.2");
        let new = "NUMBER_LIMIT=\"2-10\"\nNUMBER_LIMIT_IMPORTANT=\"2-5\"\n";
        assert_eq!(system_limits_to_fix(new), None);
        assert_eq!(system_limits_to_fix("NUMBER_LIMIT=\"5-30\"\nNUMBER_LIMIT_IMPORTANT=\"3-9\"\n"), None);
        assert!(system_limits_to_fix("NUMBER_LIMIT=\"2-10\"\nNUMBER_LIMIT_IMPORTANT=\"5\"\n").is_some());
        assert!(system_limits_to_fix("").is_some());
    }
}
