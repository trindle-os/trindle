use super::*;
use std::cell::RefCell;

const FILES: [&str; 3] = ["flatpak_1.16.6-1~deb13u4_amd64.deb", "p11-kit_0.25.5-3_amd64.deb", "libostree-1-1_2025.2-1_amd64.deb"];

fn target(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("trindle-carried-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let folder = dir.join(CARRIED.trim_start_matches('/'));
    std::fs::create_dir_all(&folder).unwrap();
    for f in FILES {
        std::fs::write(folder.join(f), b"deb").unwrap();
    }
    let kept = dir.join("usr/share/trindle/optional");
    std::fs::create_dir_all(&kept).unwrap();
    std::fs::write(kept.join("trindle-flatpak.desktop"), include_str!("../../../share/applications/trindle-flatpak.desktop")).unwrap();
    std::fs::write(kept.join("trindle-flatpak-mimeapps.list"), include_str!("../../../system/xdg/trindle-flatpak-mimeapps.list")).unwrap();
    let list = FILES.map(|f| format!("{f}\t3\n")).concat();
    std::fs::write(folder.join(CARRIED_LIST), list).unwrap();
    dir
}

fn ran(on: bool, dir: &Path, fail: Option<&'static str>) -> (Vec<String>, Vec<String>) {
    ran_having(on, dir, fail, "bash\tii \nlibc6\tii \n")
}

fn ran_having(on: bool, dir: &Path, fail: Option<&'static str>, listing: &'static str) -> (Vec<String>, Vec<String>) {
    let seen = RefCell::new(Vec::new());
    let problems = flatpak(on, dir, &|argv| {
        seen.borrow_mut().push(argv.join(" "));
        match fail {
            Some(first) if argv.contains(&first) => Err("apt said no".into()),
            _ => Ok(()),
        }
    }, &|| listing.to_string());
    (seen.into_inner(), problems)
}

#[test]
fn switched_on_it_is_installed_from_the_carried_files_alone_and_the_copy_goes() {
    let dir = target("on");
    let (seen, problems) = ran(true, &dir, None);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(seen.len(), 2);
    let line = &seen[0];
    assert_eq!(seen[1], "apt-mark auto libostree-1-1", "all but flatpak and p11-kit go with Flatpak");
    assert_eq!(std::fs::read_to_string(dir.join(RECORD.trim_start_matches('/'))).unwrap(), "bash\nlibc6\n", "the list kept before the install");
    assert!(line.starts_with("env DEBIAN_FRONTEND=noninteractive apt-get -y -q --no-install-recommends --no-remove"), "{line}");
    assert!(line.contains("Dir::Etc::SourceList=/dev/null") && line.contains("Dir::Etc::SourceParts=/dev/null"), "no network: {line}");
    for f in FILES {
        assert!(line.contains(&format!(" {CARRIED}/{f}")), "{f}: {line}");
    }
    assert!(!dir.join("opt/trindle/optional").exists(), "the stick's copy is not kept");
    assert!(dir.join("usr/share/applications/trindle-flatpak.desktop").is_file() && dir.join("etc/xdg/trindle-mimeapps.list").is_file(), "the launcher and defaults are registered");
    let (seen, problems) = ran(true, &dir, None);
    assert!(seen.is_empty() && problems.len() == 1, "no copy left to install from: {seen:?} {problems:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn switched_off_nothing_is_installed_and_the_copy_goes() {
    let dir = target("off");
    let (seen, problems) = ran(false, &dir, None);
    assert!(seen.is_empty() && problems.is_empty(), "{seen:?} {problems:?}");
    assert!(!dir.join("opt/trindle/optional/flatpak").exists());
    assert!(!dir.join("usr/share/applications/trindle-flatpak.desktop").exists() && !dir.join("etc/xdg/trindle-mimeapps.list").exists(), "nothing of Flatpak is registered while it is off");
    let again = ran(false, &dir, None);
    assert!(again.0.is_empty() && again.1.is_empty(), "an image with no copy is no failure");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_failed_install_is_taken_out_said_and_does_not_stop_the_copy_going() {
    let dir = target("fails");
    let (seen, problems) = ran(true, &dir, Some("install"));
    assert_eq!(problems.len(), 1);
    assert!(problems[0].contains("apt said no"), "{problems:?}");
    assert!(seen.last().is_some_and(|l| l.starts_with("dpkg --purge --force-depends flatpak libostree-1-1 p11-kit")), "{seen:?}");
    assert!(!dir.join("opt/trindle/optional/flatpak").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_list_that_is_not_plain_files_of_the_folder_is_refused_and_nothing_runs() {
    for (name, list) in [("dots", "../../etc/passwd\t3\n"), ("none", ""), ("without-flatpak", "p11-kit_0.25.5-3_amd64.deb\t3\n"),
                         ("path", "a/b_1_amd64.deb\t3\n"), ("option", "--force-all_1_amd64.deb\t3\n")] {
        let dir = target(name);
        std::fs::write(dir.join(CARRIED.trim_start_matches('/')).join(CARRIED_LIST), list).unwrap();
        let (seen, problems) = ran(true, &dir, None);
        assert!(seen.is_empty() && problems.len() == 1, "{name}: {seen:?} {problems:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
    let dir = target("link");
    let folder = dir.join(CARRIED.trim_start_matches('/'));
    std::fs::remove_file(folder.join(FILES[1])).unwrap();
    std::os::unix::fs::symlink("/etc/passwd", folder.join(FILES[1])).unwrap();
    let (seen, problems) = ran(true, &dir, None);
    assert!(seen.is_empty() && problems.len() == 1, "{seen:?} {problems:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn only_the_parts_besides_flatpak_and_its_certificate_store_are_marked_as_put_in_by_themselves() {
    let names = |l: &[&str]| l.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    assert_eq!(auto_marked(&names(&["flatpak", "libostree-1-1", "p11-kit", "bubblewrap", "libostree-1-1"])), ["bubblewrap", "libostree-1-1"]);
    assert!(auto_marked(&names(&["flatpak", "p11-kit"])).is_empty());
    assert!(auto_marked(&[]).is_empty());
}

#[test]
fn a_mark_that_fails_is_said_and_the_install_stands() {
    let dir = target("mark-fails");
    let (seen, problems) = ran(true, &dir, Some("apt-mark"));
    assert_eq!(problems.len(), 1);
    assert!(problems[0].contains("will stay") && problems[0].contains("apt said no"), "{problems:?}");
    assert!(seen.iter().all(|l| !l.starts_with("dpkg --purge")), "the packages are not taken out for it: {seen:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_package_the_computer_already_had_is_neither_taken_back_nor_marked() {
    let had = "bash\tii \nlibc6\tii \nlibostree-1-1\tii \n";
    let dir = target("had-fails");
    let (seen, problems) = ran_having(true, &dir, Some("install"), had);
    assert_eq!(problems.len(), 1);
    assert_eq!(seen.last().map(String::as_str), Some("dpkg --purge --force-depends flatpak p11-kit"), "{seen:?}");
    let _ = std::fs::remove_dir_all(&dir);
    let dir = target("had-works");
    let (seen, problems) = ran_having(true, &dir, None, had);
    assert!(problems.is_empty(), "{problems:?}");
    assert!(seen.iter().all(|l| !l.starts_with("apt-mark")), "nothing new besides the pair, so nothing is marked: {seen:?}");
    let _ = std::fs::remove_dir_all(&dir);
    let before: std::collections::BTreeSet<String> = ["libc6", "bubblewrap"].map(String::from).into_iter().collect();
    let carried = ["flatpak", "bubblewrap", "libostree-1-1", "flatpak"].map(String::from);
    assert_eq!(added(&carried, &before), ["flatpak", "libostree-1-1"]);
}
