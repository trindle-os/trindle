//! Tests of the files Trindle ships or builds with outside src/.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::common::test_script;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn scratch(name: &str) -> PathBuf {
    crate::common::files::private_temp(&format!("shipped-{name}")).unwrap()
}

fn gate_ships() -> bool {
    root().join(GATE).is_file()
}

const GATE: &str = "tools/release/release-check.sh";

fn release_check(conf: &Path, args: &[&str]) -> (bool, String) {
    let out = test_script::file(conf.parent().unwrap(), &root().join(GATE)).bash().args(args)
        .env("TRINDLE_RELEASE_CONF", conf).env("LC_ALL", "C").output();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

#[test]
fn the_release_gate_reads_private_words_from_outside_the_repository() {
    if !gate_ships() {
        return;
    }
    let script = read(GATE);
    for private in ["/home/", &["Cla", "ude"].concat(), &["ibis", "-porgy"].concat(), &["forg", "ejo"].concat(), &["light", "morphic"].concat(), &["8-Cla", "ude"].concat()] {
        assert!(!script.contains(private), "release-check.sh holds {private}");
    }
    let dir = scratch("release-words");
    let (clean, leak) = (dir.join("clean"), dir.join("leak"));
    std::fs::create_dir_all(&clean).unwrap();
    std::fs::create_dir_all(&leak).unwrap();
    std::fs::write(clean.join("a"), "nothing here").unwrap();
    std::fs::write(leak.join("a"), "built by johnsmith").unwrap();
    std::fs::write(dir.join("words"), "# a comment\njohnsmith\n").unwrap();
    let conf = dir.join("check.conf");
    let (ok, said) = release_check(&conf, &["scan", clean.to_str().unwrap()]);
    assert!(!ok && said.contains("no settings file"), "{said}");
    std::fs::write(&conf, format!("words={}\n", dir.join("words").display())).unwrap();
    assert!(release_check(&conf, &["scan", clean.to_str().unwrap()]).0);
    let (ok, said) = release_check(&conf, &["scan", leak.to_str().unwrap()]);
    assert!(!ok && said.contains("hits in 1 files"), "{said}");
    std::fs::write(&conf, "words=relative/words\n").unwrap();
    assert!(!release_check(&conf, &["scan", clean.to_str().unwrap()]).0, "a relative path is refused");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_release_gate_refuses_a_signature_by_another_key() {
    if !gate_ships() {
        return;
    }
    if Command::new("gpg").arg("--version").output().is_err() {
        return;
    }
    let dir = scratch("release-sig");
    let own = dir.join("own");
    std::fs::create_dir_all(&own).unwrap();
    std::fs::write(dir.join("SHA256SUMS"), "0  trindle-0.9.5-build90-amd64.iso\n").unwrap();
    let gpg = |args: &[&str]| Command::new("gpg").arg("--homedir").arg(&own).args(["--batch", "--quiet", "--passphrase", ""]).args(args)
        .output().unwrap().status.success();
    assert!(gpg(&["--pinentry-mode", "loopback", "--quick-gen-key", "John Smith <john@example.com>", "ed25519", "sign", "never"]));
    let sums = dir.join("SHA256SUMS");
    assert!(gpg(&["--pinentry-mode", "loopback", "--detach-sign", "-o", dir.join("SHA256SUMS.sig").to_str().unwrap(), sums.to_str().unwrap()]));
    let _ = Command::new("gpgconf").arg("--homedir").arg(&own).args(["--kill", "all"]).status();
    let out = test_script::text(&dir, "source <(sed '/^case ${1/,$d' \"$1\"); here=$2; signed_by_archive_key \"$3\"").bash()
        .arg(root().join(GATE)).arg(root()).arg(&dir).source().env("HOME", &dir).output();
    assert!(!out.status.success(), "a signature by another key passed");
    assert!(String::from_utf8_lossy(&out.stderr).contains("not a good signature by the archive key"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_release_gate_refuses_an_image_named_for_another_version() {
    if !gate_ships() {
        return;
    }
    let dir = scratch("release-version");
    let iso = dir.join("trindle-0.0.1-build90-amd64.iso");
    std::fs::write(&iso, "").unwrap();
    let (ok, said) = release_check(&dir.join("none"), &["versions", iso.to_str().unwrap(), "none.deb"]);
    assert!(!ok && said.contains(&format!("trindle-{}-build{}-amd64.iso", env!("CARGO_PKG_VERSION"), read("tools/release/build-number").trim())), "{said}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_release_gate_compares_the_whole_export() {
    if !gate_ships() {
        return;
    }
    let script = read(GATE);
    assert!(script.contains("find \"$clean\" -mindepth 1 -maxdepth 1 ! -name target -exec rm -rf {} +"));
    assert!(script.contains("git -C \"$here\" archive HEAD | tar -x -C \"$tmp\""));
    assert!(!script.contains("0.9.0~beta"), "the package version is read, not written in");
    assert!(script.contains("has no line in SHA256SUMS"));
}

fn boot_menu_cfg(dir: &Path) -> String {
    use crate::common::boot_menu::{AUTOMATIC, CHOICE};
    let cfg = read("system/grub/trindle.cfg").replace("/boot/efi/EFI", dir.join("efi").to_str().unwrap())
        .replace(CHOICE, dir.join("choice").to_str().unwrap()).replace(AUTOMATIC, dir.join("var/automatic").to_str().unwrap());
    assert!(!cfg.contains("/var/lib/trindle") && !cfg.contains("/etc/trindle"), "a path the test did not move");
    let out = test_script::text(dir, &format!("{cfg}\necho \"$GRUB_TIMEOUT_STYLE $GRUB_TIMEOUT\"")).output();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn the_boot_menu_stays_hidden_where_there_are_no_efi_folders() {
    let dir = scratch("grub-efi");
    assert_eq!(boot_menu_cfg(&dir), "hidden 1");
    std::fs::create_dir_all(dir.join("efi/debian")).unwrap();
    assert_eq!(boot_menu_cfg(&dir), "hidden 1");
    std::fs::create_dir_all(dir.join("efi/Microsoft")).unwrap();
    assert_eq!(boot_menu_cfg(&dir), "menu 5");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_boot_menu_choice_wins_both_ways_and_only_the_two_words_count() {
    let dir = scratch("grub-choice");
    let choose = |bytes: &[u8]| std::fs::write(dir.join("choice"), bytes).unwrap();
    assert_eq!(boot_menu_cfg(&dir), "hidden 1", "no file, no other system: today's behaviour");
    choose(b"shown\n");
    assert_eq!(boot_menu_cfg(&dir), "menu 5");
    choose(b"hidden\n");
    assert_eq!(boot_menu_cfg(&dir), "hidden 1");
    std::fs::create_dir_all(dir.join("efi/Microsoft")).unwrap();
    assert_eq!(boot_menu_cfg(&dir), "hidden 1", "hidden wins over another system on the disk");
    choose(b"shown");
    assert_eq!(boot_menu_cfg(&dir), "menu 5");
    std::fs::remove_file(dir.join("choice")).unwrap();
    assert_eq!(boot_menu_cfg(&dir), "menu 5", "no file, another system: shown by itself");
    let long = [b'x'; 100_000];
    let odds: [&[u8]; 11] = [b"", b"\n", b"Shown\n", b"shown ", b" hidden", b"shown\nhidden", b"$(touch ran)", b"shown;touch ran", b"`touch ran`", b"hidden\0", &long];
    for odd in odds {
        choose(odd);
        assert_eq!(boot_menu_cfg(&dir), "menu 5", "{odd:?} is no choice, so the rule for another system stands");
    }
    std::fs::remove_dir_all(dir.join("efi/Microsoft")).unwrap();
    for odd in [&b"shown;touch ran"[..], b"$(touch ran)", b"`touch ran`", b"hidden\n\n\n\n\n"] {
        choose(odd);
        assert_eq!(boot_menu_cfg(&dir), "hidden 1", "{odd:?}");
    }
    assert!(!dir.join("ran").exists(), "the file was run");
    std::fs::remove_file(dir.join("choice")).unwrap();
    std::fs::create_dir(dir.join("choice")).unwrap();
    assert_eq!(boot_menu_cfg(&dir), "hidden 1");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_automatic_rule_is_written_down_for_settings_and_never_the_choice() {
    use crate::common::boot_menu::shown_in;
    let dir = scratch("grub-record");
    std::fs::create_dir_all(dir.join("var")).unwrap();
    let (choice, record) = (dir.join("choice"), dir.join("var/automatic"));
    assert_eq!(boot_menu_cfg(&dir), "hidden 1");
    assert_eq!(std::fs::read_to_string(&record).unwrap(), "hidden\n");
    std::fs::create_dir_all(dir.join("efi/Microsoft")).unwrap();
    std::fs::write(&choice, "hidden\n").unwrap();
    assert_eq!(boot_menu_cfg(&dir), "hidden 1");
    assert_eq!(std::fs::read_to_string(&record).unwrap(), "shown\n", "what the rule gave, not the choice");
    assert!(shown_in(Path::new("/nonexistent"), &record) && !shown_in(&choice, &record), "the choice wins in what Settings shows");
    assert!(!dir.join("var/automatic.new").exists());
    std::fs::remove_dir_all(dir.join("var")).unwrap();
    assert_eq!(boot_menu_cfg(&dir), "hidden 1");
    assert!(!dir.join("var").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_package_update_keeps_the_boot_menu_choice() {
    for rel in ["tools/system-files.sh", "tools/deb/build.sh", "tools/deb/preinst", "tools/deb/postinst", "tools/deb/prerm", "tools/deb/postrm"] {
        let text = read(rel);
        assert!(!text.contains("boot-menu"), "{rel} must not touch the choice");
    }
    assert!(read("tools/deb/postrm").contains("if [ \"$1\" = purge ]; then\n    rm -rf /var/lib/trindle /etc/trindle"));
    let dest = scratch("update-keeps");
    let program = dest.join("trindle");
    std::fs::copy("/bin/true", &program).unwrap();
    crate::common::test_tmp::ready(&program);
    std::fs::create_dir_all(dest.join("etc/trindle")).unwrap();
    std::fs::write(dest.join("etc/trindle/boot-menu"), "shown\n").unwrap();
    let status = test_script::file(&dest, &root().join("tools/system-files.sh")).arg(&program).env("TRINDLE_DESTDIR", &dest).output();
    assert!(status.status.success(), "{}", String::from_utf8_lossy(&status.stderr));
    assert_eq!(std::fs::read_to_string(dest.join("etc/trindle/boot-menu")).unwrap(), "shown\n");
    assert!(dest.join("etc/default/grub.d/trindle.cfg").is_file(), "the new files did go in");
    let _ = std::fs::remove_dir_all(&dest);
}

#[test]
fn the_readme_names_every_program_that_runs_as_root() {
    let readme = read("README.md");
    for entry in std::fs::read_dir(root().join("system/systemd")).unwrap().flatten() {
        if !entry.file_name().to_string_lossy().ends_with(".service") {
            continue;
        }
        let unit = std::fs::read_to_string(entry.path()).unwrap();
        if unit.lines().any(|l| l.starts_with("User=")) {
            continue;
        }
        for line in unit.lines().filter(|l| l.starts_with("Exec")) {
            let Some(program) = line.split_whitespace().next().and_then(|p| p.rsplit('/').next()) else { continue };
            if program.starts_with("trindle-") {
                assert!(readme.contains(&format!("`{program}")), "{program} runs as root ({}) and the README does not say so", entry.path().display());
            }
        }
    }
    for (name, text) in [("README.md", readme.as_str()), ("SECURITY.md", &read("SECURITY.md"))] {
        assert!(!text.contains("Only `trindle-admin` runs as root") && !text.contains("only `trindle-admin` runs as root"), "{name}");
    }
}

#[test]
fn no_document_says_the_update_switch_stops_security_fixes() {
    for name in ["README.md", "SECURITY.md", "packages.txt"] {
        let text = read(name);
        for wrong in ["also stops Debian's daily security fixes", "unless Check for updates is switched off", "(Debian's daily security fixes and"] {
            assert!(!text.contains(wrong), "{name} says the switch stops the security fixes: {wrong}");
        }
    }
    let packages = read("packages.txt");
    assert!(!packages.contains("install.sh") && !packages.contains("authorization") && !packages.contains("two Trindle icon sets"));
}

#[test]
fn the_flash_drive_starts_as_quietly_as_an_installed_system() {
    let line = |file: &str| {
        let text = read(file).replace("\"\n              \"", "");
        let from = text.find("\"boot=live").unwrap_or_else(|| panic!("no start line in {file}")) + 1;
        text[from..].split('"').next().unwrap().split_whitespace().map(str::to_string).collect::<Vec<_>>()
    };
    let drive = line("tools/iso/build.sh");
    let quiet = "loglevel=3".to_string();
    assert!(drive.contains(&quiet) && read("system/grub/trindle.cfg").contains("quiet loglevel=3"), "{drive:?}");
    if !root().join("tools/testvm.py").exists() {
        return;
    }
    assert_eq!(line("tools/testvm.py")[..drive.len()], drive[..], "the test machine starts otherwise than the drive");
}

#[test]
fn the_image_build_writes_what_the_download_page_names() {
    let build = read("tools/iso/build.sh");
    assert!(!build.contains("version-suffix") && !build.contains("target/pkg.sh") && !build.contains("cp -r \"$here/share\""));
    assert!(build.contains("dpkg-deb -f \"$main_deb\" Version") && build.contains("a test image needs a test package"));
    assert!(build.contains("sha256sum \"$name\" > SHA256SUMS") && build.contains("name=\"trindle-$cargo_version-build$TRINDLE_BUILD-amd64"));
    let page = read("docs/verify-download.md");
    assert!(page.contains("trindle-<version>-build<number>-amd64.iso") && page.contains("download it from `system/apt/`"));
    assert!(!page.contains("beta.1-amd64.iso"));
}

#[test]
fn a_private_package_only_goes_into_an_image_named_private() {
    let build = read("tools/iso/build.sh");
    assert!(build.contains("tag=-PRIVATE") && build.contains("-amd64$tag.iso\"") && build.contains("volume=\"Trindle PRIVATE\""));
    assert!(build.contains("but this is not a PRIVATE image; not building"));
    assert!(!gate_ships() || read(GATE).contains("-amd64.iso, Cargo.toml"), "the release gate must refuse a PRIVATE image");
}

#[test]
fn no_tool_needs_a_script_from_the_build_folder() {
    for name in ["tools/iso/build.sh", "tools/real-polkit-check.sh", "tools/themes-preview.sh", "tools/site/strip.py", GATE] {
        if name == GATE && !gate_ships() {
            continue;
        }
        let text = read(name);
        for local in ["target/pkg.sh", "devlibs/env.sh", "rebuild.sh"] {
            assert!(!text.contains(local), "{name} needs {local}, which is not in the repository");
        }
    }
}

#[test]
fn the_image_carries_the_keyboard_the_ring_starts() {
    let build = read("tools/iso/build.sh");
    let own = build.lines().find(|l| l.starts_with("own_packages=")).expect("own_packages");
    assert!(own.split(['"', ' ']).any(|p| p == crate::ring::tray::KEYBOARD), "{own}");
}

#[test]
fn the_image_takes_only_the_listed_packages() {
    let build = read("tools/iso/build.sh");
    assert!(build.contains("sh \"$here/tools/iso/own-debs.sh\" \"$own_list\" config/includes.chroot/opt/trindle/debs $own_packages"));
    assert!(!build.contains("newest") && build.matches("sort -V").count() == 1, "a package is still taken by its file name");
    let own = build.lines().find(|l| l.starts_with("own_packages=")).unwrap();
    for name in ["trindle-folders", "trindle-help", "trindle-welcome", "trindle-toolkit-lang", "trindle-reporting", "trindle-voice", "$icon_sets"] {
        assert!(own.split(['"', ' ']).any(|p| p == name), "{name} is not in the image's list");
    }
    let dir = crate::common::files::private_temp("own-debs").unwrap();
    let (from, into) = (dir.join("from"), dir.join("into"));
    std::fs::create_dir_all(&from).unwrap();
    let make = |package: &str, file: &str, text: &str| {
        let tree = dir.join("tree");
        let _ = std::fs::remove_dir_all(&tree);
        std::fs::create_dir_all(tree.join("DEBIAN")).unwrap();
        std::fs::create_dir_all(tree.join("usr/share/doc")).unwrap();
        std::fs::write(tree.join("usr/share/doc/note"), text).unwrap();
        std::fs::write(tree.join("DEBIAN/control"), format!("Package: {package}\nVersion: 1.0\nArchitecture: all\nMaintainer: Trindle <distro@trindle.org>\nDescription: stand-in\n")).unwrap();
        assert!(Command::new("dpkg-deb").args(["--root-owner-group", "-Zgzip", "--build"]).arg(&tree).arg(from.join(file)).output().unwrap().status.success());
        trindle_shared::chip_pin::approve::hex(&<sha2::Sha256 as sha2::Digest>::digest(std::fs::read(from.join(file)).unwrap()))
    };
    let help = make("trindle-help", "trindle-help_1.0_all.deb", "help");
    let welcome = make("trindle-welcome", "trindle-welcome_1.0_all.deb", "welcome");
    let good = format!("{help}  trindle-help_1.0_all.deb  0123456789abcdef0123456789abcdef01234567\n{welcome}  trindle-welcome_1.0_all.deb  -\n");
    let run = |list: &str| {
        let _ = std::fs::remove_dir_all(&into);
        std::fs::create_dir_all(&into).unwrap();
        std::fs::write(from.join("list"), list).unwrap();
        let out = test_script::file(&dir, &root().join("tools/iso/own-debs.sh")).arg(from.join("list")).arg(&into).args(["trindle-help", "trindle-welcome"]).output();
        (out.status.success(), String::from_utf8_lossy(&out.stderr).into_owned())
    };
    assert_eq!(run(&good), (true, String::new()));
    assert!(into.join("trindle-help_1.0_all.deb").exists() && into.join("trindle-welcome_1.0_all.deb").exists());
    let refused = |list: &str, why: &str| {
        let (ok, err) = run(list);
        assert!(!ok && err.contains(why), "{why}: {err}");
    };
    refused(&good.replace(&help, &welcome), "is not the package listed");
    refused(good.lines().next().unwrap(), "trindle-welcome is not in");
    refused(&format!("{good}{help}  trindle-help_1.0_all.deb  -\n"), "is named twice");
    refused(&good.replace("trindle-help_1.0_all.deb", "../from/trindle-help_1.0_all.deb"), "not a package file name");
    refused(&good.replace("0123456789abcdef0123456789abcdef01234567", "main"), "not a commit");
    let lying = make("trindle-welcome", "trindle-help_2.0_all.deb", "lying");
    refused(&format!("{lying}  trindle-help_2.0_all.deb  -\n{welcome}  trindle-welcome_1.0_all.deb  -\n"), "holds the package trindle-welcome");
    std::fs::remove_file(from.join("trindle-help_2.0_all.deb")).unwrap();
    make("trindle-help", "trindle-help_0.9_all.deb", "older");
    refused(&good, "trindle-help_0.9_all.deb is beside");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_catalogue_list_holds_no_computers_paths() {
    let sums = read("tools/catalogue-release.sums");
    for line in sums.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let path = line.split_whitespace().nth(2).unwrap_or("");
        assert!(!path.is_empty() && !path.starts_with('/') && !path.contains(".."), "{line}");
    }
    let scan_id = ["org.", "trindle.Scan"].concat();
    assert!(!(sums.contains(&scan_id) && sums.contains("Not built, not listed: trindle-scan")));
    assert!(read("tools/catalogue-release.sh").contains("TRINDLE_PLUGIN_SRC"));
}

#[test]
fn the_package_build_does_no_work_it_throws_away() {
    assert!(!read("tools/system-files.sh").contains("--names"), "the links are made by the postinst alone");
    assert!(!read("tools/deb/build.sh").contains("usr/bin"));
    let lock = read("tools/lock.sh");
    assert!(!lock.contains("0\\.9\\.0"), "lock.sh names one version of trindle-common");
}

#[test]
fn removing_trindle_remakes_the_boot_menu_and_purge_clears_its_state() {
    let dir = scratch("postrm");
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let log = dir.join("calls");
    for tool in ["update-grub", "dpkg-divert", "dpkg-maintscript-helper", "rm"] {
        crate::common::test_tmp::write_program(bin.join(tool), format!("#!/bin/sh\necho \"{tool} $*\" >> {}\n", log.display()));
    }
    let script = read("tools/deb/postrm").replace("/usr/sbin/update-grub", &bin.join("update-grub").display().to_string()).replace("/boot/grub", "/")
        .replace(crate::common::boot_menu::LOCK, &dir.join("lock").display().to_string());
    for verb in ["remove", "purge"] {
        let _ = std::fs::remove_file(&log);
        let ok = test_script::text(&dir, &script).arg(verb).stubs(&bin).output().status.success();
        let calls = std::fs::read_to_string(&log).unwrap_or_default();
        assert!(ok && calls.contains("update-grub"), "{verb}: {calls}");
        assert_eq!(calls.contains("rm -rf /var/lib/trindle /etc/trindle"), verb == "purge", "{verb}: {calls}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_archive_offers_only_amd64() {
    for name in ["system/apt/trindle.sources", "tools/apt/build.sh", "tools/apt/publish.sh"] {
        assert!(!read(name).contains("arm64"), "{name} offers arm64");
    }
}

#[test]
fn the_vendored_smithay_changes_are_all_recorded() {
    let notes = read("vendor/smithay/TRINDLE.md");
    assert!(notes.contains("`README.md` lacks one line"));
    let numbers: Vec<u32> = notes.lines().filter_map(|l| l.strip_prefix("Change ")).filter_map(|l| l.split([',', ':']).next()?.parse().ok()).collect();
    assert_eq!(numbers, (1..=numbers.len() as u32).collect::<Vec<_>>(), "the changes are numbered once, in order");
    assert!(!read("Cargo.toml").contains("Smithay 0.7.0 with one change"));
}

#[test]
fn shipped_words_say_what_is_true_now() {
    assert!(!read("tools/deb/preinst").contains("Ubuntu"));
    assert!(!read(&["system/polkit/org.", "trindle.admin.policy"].concat()).contains("Change users and languages"));
    assert!(!read("system/pam.d/trindle-lock").starts_with("# Not a back door"));
    let dated = |t: &str| ["October 2026", "November 2026"].iter().any(|m| t.contains(m));
    for name in ["system/polkit/60-trindle.rules", "system/apt/hardware-packages.txt", "tools/apt/publish.sh", "docs/apt-key-rotation.md"] {
        assert!(!dated(&read(name)), "{name} carries dated history");
    }
    let rotation = read("docs/apt-key-rotation.md");
    assert!(!rotation.contains("project session") && !rotation.contains("backed up"));
    assert!(!read("tools/apt/publish.sh").contains("GitHub Pages"));
    assert!(!read("CHANGELOG.md").contains("The first version published"));
    assert!(!read("tools/site/strip.py").contains("gi.write_text"), "the stripper never writes to the working tree");
    let polkit_check = read("tools/real-polkit-check.sh");
    assert!(polkit_check.lines().take_while(|l| l.starts_with('#')).count() < 25, "the header retells the test");
}

#[test]
fn every_word_on_opening_the_ring_at_the_edge_says_one_click() {
    if !read("src/compose/config.rs").contains("DEFAULT_EDGE_CLICKS: u8 = 1;") {
        return;
    }
    let mut told = 0;
    for file in ["share/lang/en/installer.ftl", "share/lang/en/settings-help-topics.ftl", "README.md"] {
        let text = read(file).replace('\n', " ").to_lowercase();
        for sentence in text.split(". ").filter(|s| s.contains("edge of the screen") && s.contains("click") && !s.contains("bar")) {
            let edge = sentence.find("edge of the screen").unwrap();
            let near = &sentence[sentence[..edge].rfind(", or").unwrap_or(0)..];
            let near = near.split(", a double click on the empty desktop").next().unwrap();
            assert!(!near.contains("double-click") && !near.contains("double click"), "{file}: {near}");
            told += 1;
        }
    }
    assert!(told >= 5, "only {told} places were looked at");
}

#[test]
fn the_shell_tools_name_their_variables() {
    for name in ["tools/apt/simulate-upgrade.sh", "tools/renewal-check.sh"] {
        let text = read(name);
        for one in 'A'..='Z' {
            assert!(!text.contains(&format!("${one} ")) && !text.contains(&format!("${one}/")) && !text.lines().any(|l| l.trim_start().starts_with(&format!("{one}="))),
                "{name} has a one-letter variable {one}");
        }
    }
    assert!(read("tools/idle-cost.sh").contains("nothing was measured"));
}

#[test]
fn the_test_machine_starts_only_an_image_of_the_testers_own() {
    use std::os::unix::fs::PermissionsExt;
    if !root().join("tools/testvm.py").exists() {
        return;
    }
    crate::common::needs::programs(&["python3"]);
    let dir = crate::common::files::private_temp("testvm-images").unwrap();
    let image = |folder: &str, mode: u32| {
        let at = dir.join(folder);
        std::fs::create_dir_all(&at).unwrap();
        std::fs::set_permissions(&at, std::fs::Permissions::from_mode(mode)).unwrap();
        let iso = at.join("trindle-1-amd64.iso");
        std::fs::write(&iso, "").unwrap();
        std::fs::set_permissions(&iso, std::fs::Permissions::from_mode(0o644)).unwrap();
        iso.display().to_string()
    };
    let mine = image("trindle-iso-mine", 0o755);
    let shared = image("trindle-iso-shared", 0o755);
    std::fs::set_permissions(&shared, std::fs::Permissions::from_mode(0o664)).unwrap();
    let open = image("trindle-iso-open", 0o777);
    std::os::unix::fs::symlink(dir.join("trindle-iso-mine"), dir.join("trindle-iso-link")).unwrap();
    let linked = dir.join("trindle-iso-link/trindle-1-amd64.iso").display().to_string();
    let tool = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/testvm.py");
    let script = format!("import importlib.util as u, sys\ns = u.spec_from_file_location('testvm', {tool:?})\nm = u.module_from_spec(s)\n\
                          s.loader.exec_module(m)\nprint(m.newest_own(sys.argv[1:]))");
    let picked = |found: &[&str]| {
        let out = test_script::program(&dir, "python3").args(["-I", "-c", &script]).args(found).source().output();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    assert_eq!(picked(&[&mine, &open, &linked]), mine);
    assert_eq!(picked(&[&open, &linked, &shared]), "None");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_test_machine_types_on_a_british_keyboard() {
    if !root().join("tools/testvm.py").exists() {
        return;
    }
    let testvm = read("tools/testvm.py");
    assert!(testvm.contains("\"#\": \"backslash\"") && !testvm.contains("\"#\": \"3\""));
    assert!(!testvm.contains("open(a[0], \"rb\").read()") && !testvm.contains("return open(WHO).read()"));
}

#[test]
fn the_checks_run_on_debian_13_with_pinned_actions() {
    let ci = read(".github/workflows/ci.yml");
    assert!(ci.contains("container: debian:13"));
    for line in ci.lines().filter_map(|l| l.trim().strip_prefix("- uses: ")) {
        let pin = line.rsplit('@').next().unwrap_or("");
        assert!(pin.len() == 40 && pin.bytes().all(|b| b.is_ascii_hexdigit()), "{line} is not pinned to a commit");
    }
}

#[test]
fn the_build_stops_without_the_english_words() {
    let build = read("build.rs");
    assert!(!build.contains("unwrap_or_default") && build.contains("holds no .ftl files"));
}

#[test]
fn a_session_has_room_for_more_than_128_file_watchers() {
    let conf = read("system/sysctl/90-trindle-watches.conf");
    let n: u32 = conf.lines().find_map(|l| l.strip_prefix("fs.inotify.max_user_instances = ")).expect("the setting").parse().unwrap();
    assert!(n >= 1024, "{n}");
    assert!(read("tools/system-files.sh").contains("usr/lib/sysctl.d/90-trindle-watches.conf"), "the file goes into the package");
}

#[test]
fn a_program_reads_only_the_programs_it_started() {
    let conf = read("system/sysctl/90-trindle-hardening.conf");
    assert!(conf.lines().any(|l| l.trim() == "kernel.yama.ptrace_scope = 1"), "{conf}");
    assert!(read("tools/system-files.sh").contains("usr/lib/sysctl.d/90-trindle-hardening.conf"), "the file goes into the package");
}

#[test]
fn every_kernel_setting_trindle_ships_takes_effect_when_installed() {
    let postinst = read("tools/deb/postinst");
    let applied = postinst.lines().find(|l| l.trim_start().starts_with("systemd-sysctl ")).expect("the settings applied");
    let files = read("tools/system-files.sh");
    let shipped: Vec<&str> = files.split("usr/lib/sysctl.d/").skip(1).filter_map(|r| r.split('"').next()).collect();
    assert!(!shipped.is_empty());
    for name in shipped {
        assert!(applied.contains(name), "{name} waits for a restart");
    }
}

#[test]
fn every_shipped_language_has_its_fonts_package() {
    use crate::toolkit::lang::{script, tags_of};
    let packages: Vec<String> = read("packages.txt").lines()
        .filter_map(|l| l.split('#').next()).flat_map(|l| l.split_whitespace().map(str::to_string)).collect();
    let readme = read("README.md");
    for tag in crate::common::shipped_languages::tags() {
        let Some(s) = script::script_of(&tags_of(&tag)) else { continue };
        assert!(packages.iter().any(|p| p == s.package), "{tag} is written in {} and needs {}", s.name, s.package);
        assert!(readme.contains(&format!("| `{}` |", s.package)), "the README does not list {}", s.package);
    }
    for tag in ["zh-Hans", "ur", "bn", "hi", "ar"] {
        assert!(script::script_of(&tags_of(tag)).is_some(), "{tag} has no script in the toolkit's table");
    }
}

fn between(text: &str, from: &str, to: &str) -> String {
    let mut out = Vec::new();
    let (mut on, mut ended) = (false, false);
    for line in text.lines() {
        on = on || line.starts_with(from);
        if on && line.starts_with(to) {
            ended = true;
            break;
        }
        if on {
            out.push(line);
        }
    }
    assert!(!out.is_empty(), "no part of the file starts {from:?}");
    assert!(ended, "no part from {from:?} to {to:?}");
    out.join("\n")
}

#[test]
#[should_panic(expected = "no part from")]
fn a_part_of_a_script_whose_end_was_renamed_is_never_run() {
    between("# One\necho one\n# Three\necho three", "# One", "# Two");
}

fn stubs(dir: &Path, names: &[&str]) -> (PathBuf, PathBuf) {
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let log = dir.join("calls");
    for name in names {
        crate::common::test_tmp::write_program(bin.join(name), format!("#!/bin/sh\necho \"{name} $*\" >> {}\n", log.display()));
    }
    (bin, log)
}

fn moved(dir: &Path, script: &str) -> String {
    let at = |name: &str| dir.join(name).display().to_string();
    std::fs::create_dir_all(dir.join("run")).unwrap();
    std::fs::write(dir.join("pin"), "").unwrap();
    script.replace("/var/lib/trindle", &at("var")).replace("/usr/lib/trindle/systemd", &at("lib")).replace("/etc/systemd/system", &at("etc"))
        .replace("/run/systemd/system", &at("run")).replace("/etc/apt/preferences.d/trindle-backports.pref", &at("pin"))
}

#[test]
fn catch_up_jobs_run_behind_the_login_and_none_is_switched_off() {
    let files = read("tools/system-files.sh");
    let idle = read("system/systemd/catch-up-idle.conf");
    for want in ["Nice=19", "CPUSchedulingPolicy=idle", "IOSchedulingClass=idle"] {
        assert!(idle.contains(want), "{want}");
    }
    let apt = read("system/systemd/catch-up-apt.conf");
    assert!(apt.contains("Nice=19") && apt.contains("IOSchedulingPriority=7"));
    assert!(!apt.contains("=idle"), "the jobs that hold apt's lock are never starved");
    for (conf, units) in [("catch-up-idle.conf", "fstrim.service systemd-tmpfiles-clean.service"), ("catch-up-apt.conf", "apt-daily.service apt-daily-upgrade.service")] {
        let line = format!("for unit in {units}; do\n    install -Dm644 \"$here/system/systemd/{conf}\" \"$dest/usr/lib/systemd/system/$unit.d/trindle.conf\"");
        assert!(files.contains(&line), "{conf} does not reach {units}");
    }
    let mains = read("system/systemd/fstrim-on-mains.conf");
    assert!(mains.lines().any(|l| l == "ConditionACPower=true"));
    assert!(files.contains("system/systemd/fstrim-on-mains.conf\" \"$dest/usr/lib/systemd/system/fstrim.service.d/trindle-mains-only.conf\""));
    for conf in ["catch-up-idle.conf", "catch-up-apt.conf", "fstrim-on-mains.conf"] {
        let text = read(&format!("system/systemd/{conf}"));
        assert!(!text.contains("Persistent") && !text.contains("ExecStart"), "{conf} changes more than priority");
    }
}

#[test]
fn printing_starts_when_asked_for_and_a_person_who_turns_it_back_on_keeps_that() {
    let postinst = between(&read("tools/deb/postinst"), "# Debian's systemd-binfmt.service waits", "# The blocker's own user");
    let dir = scratch("printing");
    let (bin, log) = stubs(&dir, &["systemctl"]);
    let (var, script) = (dir.join("var"), moved(&dir, &postinst));
    let run = || {
        let _ = std::fs::remove_file(&log);
        assert!(test_script::text(&dir, &script).arg("configure").stubs(&bin).output().status.success());
        std::fs::read_to_string(&log).unwrap_or_default()
    };
    let first = run();
    assert!(first.contains("systemctl disable cups.service avahi-daemon.service"), "{first}");
    assert!(first.contains("systemctl enable cups.socket cups.path avahi-daemon.socket"), "{first}");
    assert!(var.join("on-demand-printing").exists());
    let again = run();
    assert!(!again.contains("cups"), "an update turns printing off again: {again}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn printing_is_not_marked_done_when_switching_it_failed() {
    let postinst = between(&read("tools/deb/postinst"), "# Debian's systemd-binfmt.service waits", "# The blocker's own user");
    let dir = scratch("printing-failed");
    let (bin, _) = stubs(&dir, &["systemctl"]);
    crate::common::test_tmp::write_program(bin.join("systemctl"), "#!/bin/sh\n[ \"$1\" = enable ] && exit 1\nexit 0\n");
    let (var, script) = (dir.join("var"), moved(&dir, &postinst));
    assert!(test_script::text(&dir, &format!("set -eu\n{script}")).arg("configure").stubs(&bin).output().status.success());
    assert!(!var.join("on-demand-printing").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn systemd_binfmt_no_longer_holds_sysinit_back() {
    let own = read("system/systemd/systemd-binfmt.service");
    const BEFORE: &str = "Before=systemd-user-sessions.service shutdown.target";
    let before: Vec<&str> = own.lines().filter(|l| l.starts_with("Before=")).collect();
    assert_eq!(before, [BEFORE]);
    for line in ["ExecStart=/usr/lib/systemd/systemd-binfmt", "ExecStop=/usr/lib/systemd/systemd-binfmt --unregister", "After=local-fs.target"] {
        assert!(own.lines().any(|l| l == line), "{line}");
    }
    assert!(!own.contains("[Install]"));
    if let Ok(debian) = std::fs::read_to_string("/usr/lib/systemd/system/systemd-binfmt.service") {
        let code = |t: &str| t.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(str::to_string).collect::<Vec<_>>();
        let want: Vec<String> = code(&debian).into_iter().map(|l| if l == "Before=sysinit.target shutdown.target" { BEFORE.into() } else { l }).collect();
        assert_eq!(code(&own), want, "Debian's systemd-binfmt.service has changed: update system/systemd/systemd-binfmt.service");
    }
    assert!(read("tools/system-files.sh").contains("system/systemd/systemd-binfmt.service\" \"$dest$prefix/systemd/systemd-binfmt.service\""));
}

#[test]
fn installing_links_the_binfmt_unit_masks_the_wake_ups_and_removing_puts_them_back() {
    let postinst = between(&read("tools/deb/postinst"), "# Debian's systemd-binfmt.service waits", "# The blocker's own user");
    let prerm = between(&read("tools/deb/prerm"), "# Debian's systemd-binfmt.service back", "# Debian's DKMS hooks back");
    let dir = scratch("binfmt");
    let (bin, log) = stubs(&dir, &["systemctl"]);
    let (lib, etc) = (dir.join("lib"), dir.join("etc"));
    std::fs::create_dir_all(&lib).unwrap();
    let run = |script: &str, verb: &str| {
        let _ = std::fs::remove_file(&log);
        let ok = test_script::text(&dir, script).arg(verb).stubs(&bin).output().status.success();
        assert!(ok);
        std::fs::read_to_string(&log).unwrap_or_default()
    };
    std::fs::write(lib.join("systemd-binfmt.service"), "[Unit]\n").unwrap();
    let link = etc.join("systemd-binfmt.service");
    let (post, pre) = (moved(&dir, &postinst), moved(&dir, &prerm));
    for (what, set_up) in [("nothing there", None), ("an older link of its own", Some("link")), ("a dangling link", Some("dangling"))] {
        let _ = std::fs::remove_dir_all(&etc);
        std::fs::create_dir_all(&etc).unwrap();
        match set_up {
            Some("link") => std::os::unix::fs::symlink(lib.join("systemd-binfmt.service"), &link).unwrap(),
            Some(_) => std::os::unix::fs::symlink(dir.join("gone"), &link).unwrap(),
            None => {}
        }
        let calls = run(&post, "configure");
        let linked = std::fs::read_link(&link).ok();
        if set_up == Some("dangling") {
            assert_eq!(linked, Some(dir.join("gone")), "{what}: a link that is not Trindle's is left");
        } else {
            assert_eq!(linked, Some(lib.join("systemd-binfmt.service")), "{what}");
        }
        assert!(calls.contains("systemctl mask e2scrub_all.timer e2scrub_reap.service"), "{what}: {calls}");
        assert!(calls.contains("systemctl mask snapper-boot.timer"), "{what}: no snapshot at every start: {calls}");
        assert!(calls.contains("systemctl mask fwupd-refresh.timer"), "{what}: no hourly firmware wake-up: {calls}");
        for timer in ["e2scrub_all.timer", "snapper-boot.timer", "fwupd-refresh.timer"] {
            let (stop, mask) = (calls.find(&format!("systemctl stop {timer}")), calls.find(&format!("systemctl mask {timer}")));
            assert!(stop.is_some() && stop < mask, "{what}: {timer} is stopped before it is masked, or it shows as failed until the next start: {calls}");
        }
    }
    for own_unit in [true, false] {
        let _ = std::fs::remove_dir_all(&etc);
        std::fs::create_dir_all(&etc).unwrap();
        if own_unit {
            std::fs::write(&link, "[Unit]\nDescription=mine\n").unwrap();
        } else {
            std::os::unix::fs::symlink("/dev/null", &link).unwrap();
        }
        run(&post, "configure");
        assert!(if own_unit { link.is_file() } else { std::fs::read_link(&link).unwrap() == Path::new("/dev/null") });
    }
    for (kind, gone) in [("trindle", true), ("own", false)] {
        let _ = std::fs::remove_dir_all(&etc);
        std::fs::create_dir_all(&etc).unwrap();
        if gone {
            std::os::unix::fs::symlink(lib.join("systemd-binfmt.service"), &link).unwrap();
        } else {
            std::fs::write(&link, "[Unit]\n").unwrap();
        }
        std::os::unix::fs::symlink("/dev/null", etc.join("e2scrub_all.timer")).unwrap();
        std::os::unix::fs::symlink("/dev/null", etc.join("snapper-boot.timer")).unwrap();
        std::os::unix::fs::symlink("/dev/null", etc.join("fwupd-refresh.timer")).unwrap();
        std::fs::write(etc.join("e2scrub_reap.service"), "[Unit]\n").unwrap();
        run(&pre, "remove");
        assert_eq!(link.symlink_metadata().is_err(), gone, "{kind}");
        assert!(std::fs::symlink_metadata(etc.join("e2scrub_all.timer")).is_err(), "the mask is lifted");
        assert!(std::fs::symlink_metadata(etc.join("snapper-boot.timer")).is_err(), "the boot snapshot mask is lifted");
        assert!(std::fs::symlink_metadata(etc.join("fwupd-refresh.timer")).is_err(), "the firmware refresh mask is lifted");
        assert!(etc.join("e2scrub_reap.service").is_file(), "a unit that is not a mask stays");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn shutdown_waits_thirty_seconds_for_a_service_and_ten_for_the_session() {
    let secs = |rel: &str, key: &str| -> u32 {
        let text = read(rel);
        let value = text.lines().find_map(|l| l.strip_prefix(key)).unwrap_or_else(|| panic!("{rel} has no {key}"));
        value.trim_end_matches('s').parse().unwrap()
    };
    let system = secs("system/systemd/system-stop-quickly.conf", "DefaultTimeoutStopSec=");
    let session = secs("system/systemd/user-stop-quickly.conf", "DefaultTimeoutStopSec=");
    let user_unit = secs("system/systemd/user-at-stop-quickly.conf", "TimeoutStopSec=");
    assert_eq!(system, 30);
    assert!(user_unit <= system, "the session is not given longer than any other service");
    assert!(session < user_unit, "the user manager is given more time than it gives its programs");
    let files = read("tools/system-files.sh");
    assert!(files.contains("system/systemd/system-stop-quickly.conf\" \"$dest/usr/lib/systemd/system.conf.d/90-trindle-stop.conf\""));
    assert!(files.contains("system/systemd/user-at-stop-quickly.conf\" \"$dest/usr/lib/systemd/system/user@.service.d/trindle.conf\""));
    assert!(read("system/systemd/system-stop-quickly.conf").lines().any(|l| l == "[Manager]"));
    assert!(!files.contains("DefaultTimeoutStartSec"));
}

#[test]
fn the_image_drops_ifupdown_alone_and_nothing_depends_on_it() {
    let hook = read("tools/iso/config/hooks/normal/0150-trim.hook.chroot");
    let dir = scratch("trim");
    let apt = dir.join("bin");
    std::fs::create_dir_all(&apt).unwrap();
    let log = dir.join("calls");
    let write_apt = |simulated: &str| {
        crate::common::test_tmp::write_program(apt.join("apt-get"), format!("#!/bin/sh\necho \"apt-get $*\" >> {}\n[ \"$1\" = -s ] && printf '%s' '{simulated}'\nexit 0\n", log.display()));
    };
    let run = |simulated: &str| {
        write_apt(simulated);
        let _ = std::fs::remove_file(&log);
        let ok = test_script::text(&dir, &hook).stubs(&apt).output().status.success();
        (ok, std::fs::read_to_string(&log).unwrap_or_default())
    };
    let (ok, calls) = run("Purg ifupdown [0.8.44]\n");
    assert!(ok && calls.contains("apt-get purge -y ifupdown"), "{calls}");
    let (ok, calls) = run("Purg ifupdown [0.8.44]\nPurg something-needing-it [1]\n");
    assert!(!ok && !calls.contains("purge -y"), "another package would go with it: {calls}");
    let (ok, calls) = run("");
    assert!(ok && !calls.contains("purge -y"), "not installed: {calls}");
    let _ = std::fs::remove_dir_all(&dir);
    for rel in ["tools/system-files.sh", "tools/deb/postinst", "packages.txt", "system/apt/hardware-packages.txt", "tools/iso/build.sh"] {
        let text = read(rel);
        assert!(!text.contains("ifup") && !text.contains("/etc/network/interfaces"), "{rel} depends on ifupdown");
    }
}

fn depended_names() -> Vec<String> {
    read("packages.txt").lines().filter_map(|l| l.split('#').next()).flat_map(|l| l.split_whitespace().map(str::to_string)).collect()
}

#[test]
fn the_sound_profiles_for_modern_laptops_are_in_the_package_list() {
    let names = depended_names();
    for need in ["alsa-ucm-conf", "alsa-topology-conf"] {
        assert!(names.iter().any(|p| p == need), "{need} is missing from packages.txt");
        assert!(read("README.md").contains(&format!("| `{need}` |")), "the README does not list {need}");
    }
}

#[test]
fn the_bus_of_an_external_screen_is_opened_to_the_person_at_the_seat_and_only_that() {
    let rules = read("system/udev/60-trindle-ddc.rules");
    let lines: Vec<&str> = rules.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).collect();
    assert!(!lines.is_empty() && lines.iter().all(|l| l.contains("uaccess") && l.contains("ATTRS{class}==\"0x03")), "a rule that is not about display controllers: {lines:?}");
    assert!(lines.iter().all(|l| l.contains("ATTR{name}==\"") && !l.contains("ATTR{name}==\"*\"")), "a bus of the card's own power or fan parts is opened: {lines:?}");
    assert!(read("system/modules-load/trindle-i2c.conf").lines().any(|l| l == "i2c-dev"));
    let script = read("tools/system-files.sh");
    assert!(script.contains("60-trindle-ddc.rules") && script.contains("trindle-i2c.conf"), "tools/system-files.sh does not install them");
}

#[test]
fn enrolling_a_fingerprint_asks_for_the_password_every_time() {
    let rules = read("system/polkit/60-trindle.rules");
    let at = rules.find("net.reactivated.fprint.device.enroll").expect("no fingerprint rule");
    let rule = &rules[at..];
    let rule = &rule[..rule.find("});").expect("the rule does not end")];
    assert!(rule.contains("AUTH_SELF") && !rule.contains("_KEEP"), "the approval is kept: {rule}");
}

#[test]
fn thunderbolt_and_graphics_card_switching_services_are_in_the_package_list() {
    let names = depended_names();
    for need in ["bolt", "switcheroo-control"] {
        assert!(names.iter().any(|p| p == need), "{need} is missing from packages.txt");
        assert!(read("README.md").contains(&format!("| `{need}` |")), "the README does not list {need}");
    }
}

#[test]
fn the_sensor_service_for_turning_tablets_is_in_the_package_list() {
    assert!(depended_names().iter().any(|p| p == "iio-sensor-proxy"), "iio-sensor-proxy is missing from packages.txt");
    assert!(read("README.md").contains("| `iio-sensor-proxy` |"), "the README does not list iio-sensor-proxy");
}

#[test]
fn the_start_up_image_always_has_the_usb_controller_drivers_for_a_dock_keyboard() {
    let hook = read("system/initramfs/trindle-unlock-hook");
    let line = hook.lines().find(|l| l.starts_with("manual_add_modules") && l.contains("xhci_pci")).expect("a line adding the controllers");
    for module in ["xhci_pci", "xhci_hcd", "ehci_pci", "ohci_pci", "uhci_hcd"] {
        assert!(line.split_whitespace().any(|m| m == module), "{module} is not added to the start-up image");
    }
    assert!(read("system/initramfs/trindle-small.conf").contains("MODULES=dep"), "the reason for the line is gone; check it is still needed");
}

#[test]
fn the_wifi_country_rules_are_in_the_package_list() {
    assert!(depended_names().iter().any(|p| p == "wireless-regdb"), "wireless-regdb is missing from packages.txt");
    assert!(read("README.md").contains("| `wireless-regdb` |"), "the README does not list wireless-regdb");
}

#[test]
fn the_nvidia_help_installs_the_buffer_backend_and_headers() {
    let ftl = read("share/lang/en/settings-help-topics.ftl");
    let line = ftl.lines().find(|l| l.starts_with("settings-help-topics-nvidia-step5-2 =")).expect("the install step");
    for need in ["nvidia-driver", "libnvidia-allocator1", "libnvidia-egl-gbm1", "linux-headers-amd64"] {
        assert!(line.split_whitespace().any(|w| w == need), "the NVIDIA install step lacks {need}");
    }
}

#[test]
fn the_pieces_debian_only_recommends_for_graphics_video_network_and_memory_are_in_the_list() {
    let names = depended_names();
    for need in ["mesa-vulkan-drivers", "mesa-va-drivers", "intel-media-va-driver", "ppp", "libnss-mdns", "systemd-zram-generator"] {
        assert!(names.iter().any(|p| p == need), "{need} is missing from packages.txt");
        assert!(read("README.md").contains(&format!("| `{need}` |")), "the README does not list {need}");
    }
}

#[test]
fn the_safe_graphics_entry_keeps_nomodeset_only() {
    let base = scratch("safe-graphics");
    let dir = base.join("binary");
    std::fs::create_dir_all(dir.join("boot/grub")).unwrap();
    std::fs::create_dir_all(base.join("config")).unwrap();
    std::fs::write(base.join("config/trindle-splash.png"), "picture").unwrap();
    let cfg = "menuentry \"Live system (amd64 fail-safe mode)\" {\n\tlinux /live/vmlinuz boot=live components memtest noapic noapm nodma nomce nolapic nomodeset nosmp nosplash vga=normal\n}\n\
               menuentry \"Live system (amd64)\" {\n\tlinux /live/vmlinuz boot=live components quiet splash\n}\n";
    std::fs::write(dir.join("boot/grub/grub.cfg"), cfg).unwrap();
    let hook = root().join("tools/iso/config/hooks/normal/0300-boot-menu.hook.binary");
    let out = test_script::file(&base, &hook).dir(&dir).output();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let after = std::fs::read_to_string(dir.join("boot/grub/grub.cfg")).unwrap();
    assert!(after.contains("components memtest nomodeset\n"), "{after}");
    for gone in ["noapic", "noapm", "nodma", "nomce", "nolapic", "nosmp", "nosplash", "vga=normal"] {
        assert!(!after.contains(gone), "{gone} is still there");
    }
    assert!(after.contains("components quiet splash"), "the normal entry is untouched");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn the_older_boot_menu_shows_trindles_picture_or_no_image_is_made() {
    let hook = root().join("tools/iso/config/hooks/normal/0300-boot-menu.hook.binary");
    let run = |with: bool| {
        let base = scratch(if with { "old-menu-with" } else { "old-menu-without" });
        let dir = base.join("binary");
        std::fs::create_dir_all(dir.join("isolinux")).unwrap();
        std::fs::create_dir_all(base.join("config")).unwrap();
        std::fs::write(dir.join("isolinux/splash.png"), "debian").unwrap();
        if with {
            std::fs::write(base.join("config/trindle-splash.png"), "trindle").unwrap();
        }
        let out = test_script::file(&base, &hook).dir(&dir).output();
        let shown = std::fs::read_to_string(dir.join("isolinux/splash.png")).unwrap();
        let _ = std::fs::remove_dir_all(&base);
        (out.status.success(), shown)
    };
    assert_eq!(run(true), (true, "trindle".to_string()));
    assert_eq!(run(false), (false, "debian".to_string()), "an image without the picture would show Debian's");
    let build = std::fs::read_to_string(root().join("tools/iso/build.sh")).unwrap();
    assert!(build.contains("cp \"$here/share/iso/splash.png\" config/trindle-splash.png"), "the build no longer puts the picture there");
    assert!(root().join("share/iso/splash.png").is_file());
}

#[test]
fn the_nvidia_help_says_rtx_50_cards_have_no_driver_here() {
    assert!(read("share/lang/en/settings-help-topics.ftl").lines().any(|l| l.starts_with("settings-help-topics-nvidia-blackwell =") && l.contains("RTX 50")));
    assert!(read("src/settings/help_topics.rs").contains("settings-help-topics-nvidia-blackwell"), "the topic does not show it");
}

#[test]
fn the_firmware_skew_check_reports_a_file_only_a_newer_kernel_would_take() {
    let dir = scratch("skew");
    let fw = dir.join("fw");
    std::fs::create_dir_all(&fw).unwrap();
    for f in ["iwlwifi-so-a0-gf-a0-92.ucode.zst", "iwlwifi-ty-a0-gf-a0-89.ucode"] {
        std::fs::write(fw.join(f), "").unwrap();
    }
    let fake = dir.join("modinfo");
    crate::common::test_tmp::write_program(&fake, "#!/bin/sh\n[ \"$5\" = iwlwifi ] || exit 0\nprintf '%s\\n' iwlwifi-so-a0-gf-a0-93.ucode iwlwifi-ty-a0-gf-a0-89.ucode iwlwifi-sc-a0-fm-c0-93.ucode\n");
    let run = |args: &[&str]| test_script::file(&dir, &root().join("tools/release/firmware-skew.sh")).bash().args(args).env("MODINFO", &fake).output();
    let out = run(&["6.12.0", fw.to_str().unwrap()]);
    let said = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert_eq!(said.trim(), "iwlwifi: iwlwifi-sc-a0-fm-c0-93.ucode", "a lower API number and an exact file are fine");
    std::fs::write(fw.join("iwlwifi-sc-a0-fm-c0-92.ucode"), "").unwrap();
    assert!(run(&["6.12.0", fw.to_str().unwrap()]).status.success());
    crate::common::test_tmp::write_program(&fake, "#!/bin/sh\nexit 1\n");
    assert_eq!(run(&["6.99.0", fw.to_str().unwrap()]).status.code(), Some(2), "a kernel that cannot be read is not 'no skew'");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_assistant_connection_is_a_package_of_its_own() {
    let dir = scratch("mcp-package");
    let fake = dir.join("fake");
    let release = fake.join("target/release");
    let script = fake.join("tools/deb");
    std::fs::create_dir_all(&release).unwrap();
    std::fs::create_dir_all(&script).unwrap();
    crate::common::test_tmp::write_program(release.join("trindle"), "#!/bin/sh\n[ \"$1\" = --extra-names ] && echo trindle-mcp\n");
    for f in ["build-extras.sh", "control-mcp", "postrm-mcp"] {
        std::fs::copy(root().join("tools/deb").join(f), script.join(f)).unwrap();
    }
    let out = dir.join("out");
    let built = test_script::file(&dir, &script.join("build-extras.sh")).args([out.to_str().unwrap(), "1:0.9.0~beta1", "amd64", "0.9.0~beta1"]).output();
    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
    let deb = out.join("trindle-mcp_0.9.0~beta1_amd64.deb");
    let dpkg = |args: &[&str]| String::from_utf8(Command::new("dpkg-deb").args(args).arg(&deb).output().unwrap().stdout).unwrap();
    let field = |f: &str| dpkg(&["-f"]).lines().find_map(|l| l.strip_prefix(&format!("{f}: ")).map(str::to_string)).unwrap_or_default();
    assert_eq!(field("Package"), "trindle-mcp");
    assert_eq!(field("Version"), "1:0.9.0~beta1");
    assert_eq!(field("Depends"), "trindle (>= 1:0.9.0~beta1)");
    assert_eq!(field("Breaks"), "trindle (<< 1:0.9.0~beta1)");
    assert_eq!(field("Replaces"), "trindle (<< 1:0.9.0~beta1)");
    let listing = dpkg(&["-c"]);
    assert!(listing.contains("./usr/bin/trindle-mcp -> /usr/lib/trindle/bin/trindle"), "{listing}");
    assert!(!listing.lines().any(|l| l.starts_with('-')), "no file but links: {listing}");
    let extracted = dir.join("x");
    Command::new("dpkg-deb").args(["-e"]).arg(&deb).arg(&extracted).status().unwrap();
    let postrm = std::fs::read_to_string(extracted.join("postrm")).unwrap();
    assert!(postrm.contains("--extra-names") && postrm.contains("rm -f \"$link\""), "{postrm}");
    assert!(read("tools/deb/postinst").contains("--extra-names"), "an older link is dealt with in the upgrade");
    assert!(read("tools/deb/build.sh").contains("build-extras.sh"));
    for script in ["tools/deb/postrm-mcp", "tools/deb/build-extras.sh", "tools/deb/postinst"] {
        assert!(test_script::text(&dir, "sh -n \"$1\"").arg(root().join(script)).source().output().status.success(), "{script}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

fn catalogue_release_with(name: &str, signed: &str, secret: &str) -> (bool, String, PathBuf) {
    let dir = Path::new("/tmp").join(format!("trindle-shipped-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (shelf, key, publisher) = (dir.join("shelf"), dir.join("the.key"), dir.join("publisher"));
    std::fs::create_dir_all(&shelf).unwrap();
    std::fs::write(shelf.join("org.example.Fake.tar"), "an archive").unwrap();
    let sum = Command::new("sha256sum").arg("org.example.Fake.tar").current_dir(&shelf).output().unwrap().stdout;
    std::fs::write(shelf.join("SHA256SUMS"), sum).unwrap();
    std::fs::write(&key, secret).unwrap();
    Command::new("chmod").arg("600").arg(&key).status().unwrap();
    let log = dir.join("calls");
    crate::common::test_tmp::write_program(&publisher, format!(
        "#!/bin/sh\necho \"$*\" >> {}\ncase $1 in\n  catalogue) echo '[Catalogue]' > \"$2/catalogue.ini\" ;;\n  sign) echo '{signed}'; echo sig > \"$(dirname \"$2\")/catalogue.ini.sig\" ;;\nesac\n",
        log.display()));
    let out = test_script::file(&dir, &root().join("tools/catalogue-release.sh")).bash().arg("make").arg(&shelf).arg(dir.join("out"))
        .env("TRINDLE_PUBLISHER", &publisher).env("TRINDLE_CATALOGUE_KEY", &key).env("LC_ALL", "C").output();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    (out.status.success(), said, dir)
}

#[test]
fn the_catalogue_release_script_uses_a_publisher_build_and_never_one_that_lacks_the_real_key() {
    let script = read("tools/catalogue-release.sh");
    assert!(script.contains("--features publisher") && script.contains("not test-catalogue"));
    let (ok, said, dir) = catalogue_release_with("release-not-built-in", "Note: this Trindle does not accept that key yet.", "secret-bytes");
    assert!(!ok && said.contains("not one built into this Trindle"), "{said}");
    let _ = std::fs::remove_dir_all(&dir);
    let (ok, said, dir) = catalogue_release_with("release-built-in", "This Trindle accepts that key.", "secret-bytes");
    assert!(ok, "{said}");
    let _ = std::fs::remove_dir_all(&dir);
    let dir = scratch("release-no-publisher");
    let none = test_script::file(&dir, &root().join("tools/catalogue-release.sh")).bash().args(["make", "a", "b"])
        .env("TRINDLE_CATALOGUE_KEY", "/nowhere").env("LC_ALL", "C").output();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!none.status.success(), "no publisher build named, nothing is made");
}

#[test]
fn the_catalogue_release_script_never_reads_prints_or_copies_the_key_file() {
    let secret = "PRIVATE-KEY-BYTES-0123456789";
    let (ok, said, dir) = catalogue_release_with("release-key", "This Trindle accepts that key.", secret);
    assert!(ok, "{said}");
    assert!(!said.contains(secret), "printed: {said}");
    let calls = std::fs::read_to_string(dir.join("calls")).unwrap();
    assert!(calls.contains(&format!("sign {} {}", dir.join("out/catalogue.ini").display(), dir.join("the.key").display())), "{calls}");
    let found = Command::new("grep").args(["-rl", secret]).arg(&dir).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&found.stdout).trim(), dir.join("the.key").to_str().unwrap(), "copied somewhere");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_backports_pin_is_never_lost() {
    let build = read("tools/iso/build.sh");
    assert!(!build.contains("config/archives/trindle-backports.pref.chroot"), "live-build removes its copy under the package's own name");
    assert!(build.lines().any(|l| l.trim() == r#"sh "$here/tools/iso/conffiles-present.sh" chroot"#));
    assert!(read("tools/deb/postinst").contains(r#"[ -e "$pin" ] || cp /usr/share/trindle/trindle-backports.pref "$pin""#));
    let sys = scratch("conffiles");
    std::fs::create_dir_all(sys.join("var/lib/dpkg")).unwrap();
    std::fs::create_dir_all(sys.join("etc/apt/preferences.d")).unwrap();
    std::fs::write(sys.join("etc/kept.conf"), "").unwrap();
    let status = "Package: trindle\nConffiles:\n /etc/kept.conf 0123\n /etc/apt/preferences.d/trindle-backports.pref 4567\n /etc/old.conf 89ab obsolete\nDescription: x\n";
    std::fs::write(sys.join("var/lib/dpkg/status"), status).unwrap();
    let check = || test_script::file(&sys, &root().join("tools/iso/conffiles-present.sh")).arg(&sys).output();
    let out = check();
    assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("/etc/apt/preferences.d/trindle-backports.pref"));
    assert!(!String::from_utf8_lossy(&out.stderr).contains("old.conf"), "an obsolete one is not asked for");
    std::fs::write(sys.join("etc/apt/preferences.d/trindle-backports.pref"), "").unwrap();
    assert!(check().status.success());
    let _ = std::fs::remove_dir_all(&sys);
}

#[test]
fn the_guard_profiles_packages_ship_are_loaded() {
    assert!(include_str!("../packages.txt").lines().any(|l| l.split_whitespace().next() == Some("apparmor")));
}

#[test]
fn no_seat_daemon_hands_the_keyboards_to_a_persons_programs() {
    let listed: Vec<&str> = include_str!("../packages.txt").lines().filter_map(|l| l.split('#').next()?.split_whitespace().next()).collect();
    assert!(listed.contains(&"libpam-systemd") && !listed.contains(&"seatd"), "logind is named, so libseat1 never brings seatd");
    let hook = read("tools/iso/config/hooks/normal/0160-no-seatd.hook.chroot");
    assert!(hook.contains("dpkg --purge seatd") && hook.contains("exit 1"), "the image leaves seatd out");
    let postinst = read("tools/deb/postinst");
    assert!(postinst.lines().any(|l| l.starts_with("systemctl mask seatd.service")), "an update masks seatd");
    assert!(!postinst.lines().any(|l| l.contains("seatd") && (l.contains(" stop ") || l.contains("disable --now"))), "the desktop running now keeps its seat");
    let live = read("tools/iso/config/hooks/normal/0200-live.hook.chroot");
    let groups = live.lines().find_map(|l| l.trim().strip_prefix("-G ")).expect("the stick's account");
    assert!(!groups.split([',', ' ']).any(|g| g == "video" || g == "input"), "{groups}");
}

#[test]
fn the_install_sticks_own_welcome_never_shows_the_installed_computers_welcome() {
    let hook = read("tools/iso/config/hooks/normal/0200-live.hook.chroot");
    let autostarts: Vec<&str> = hook.lines().filter(|l| l.contains(".config/autostart/") && l.contains(".desktop")).collect();
    assert!(!autostarts.is_empty() && autostarts.iter().all(|l| l.contains("trindle-live-welcome.desktop")), "{autostarts:?}");
    assert!(hook.lines().filter(|l| l.starts_with("Exec=")).all(|l| !l.contains("trindle-welcome")), "the stick starts trindle-welcome");
    let stick = read("src/installer/welcome.rs");
    assert!(!stick.contains("\"trindle-welcome\""), "the stick's welcome starts the installed one");
}

#[test]
fn the_blocking_library_never_moves_off_1_6_2() {
    assert!(read("Cargo.toml").lines().any(|l| l.trim() == "blocking = \"=1.6.2\""), "Cargo.toml does not pin blocking");
    let lock = read("Cargo.lock");
    let versions: Vec<&str> = lock.split("[[package]]").filter(|p| p.lines().any(|l| l == "name = \"blocking\""))
        .filter_map(|p| p.lines().find_map(|l| l.strip_prefix("version = \""))).collect();
    assert_eq!(versions, ["1.6.2\""], "Cargo.lock holds blocking at {versions:?}");
}

#[test]
fn permissions_are_described_as_restricted_by_default_and_never_as_isolation() {
    let page = read("share/lang/en/settings-permissions.ftl");
    assert!(page.contains("Plugins start with limits"), "the Permissions help no longer says plugins start with limits");
    let mut said = Vec::new();
    for lang in ["en", "en-GB-oxendict", "en-US"] {
        for file in std::fs::read_dir(root().join("share/lang").join(lang)).unwrap().flatten() {
            let text = std::fs::read_to_string(file.path()).unwrap_or_default().to_lowercase();
            if text.contains("isolat") {
                said.push(file.path().display().to_string());
            }
        }
    }
    assert!(said.is_empty(), "words that say isolation: {said:?}");
}

#[test]
fn no_gtk_or_gnome_package_is_on_the_images_list() {
    let list = read("packages.txt");
    let names: Vec<&str> = list.lines().filter_map(|l| l.split('#').next()).map(str::trim).filter(|n| !n.is_empty()).collect();
    assert!(names.len() > 80, "{}", names.len());
    let family = ["gnome", "gtk", "adwaita", "dconf", "gsettings", "gvfs", "librsvg", "libadwaita", "gcr", "libsecret", "yelp", "zenity", "nautilus"];
    let found: Vec<&&str> = names.iter().filter(|n| family.iter().any(|f| n.contains(f))).collect();
    assert!(found.is_empty(), "on the list: {found:?}");
    assert!(read("tools/deb/control").lines().any(|l| l.starts_with("Provides: ") && l.split(", ").any(|p| p.trim_start_matches("Provides: ") == "gsettings-backend")),
            "the package stands in for a settings backend, so nothing pulls dconf in");
    assert!(!root().join("system/glib").exists() && !read("tools/system-files.sh").contains("glib-2.0/schemas"));
    let readme = read("README.md");
    let table: Vec<&str> = readme.lines().filter_map(|l| l.strip_prefix("| `")).filter_map(|l| l.split('`').next())
        .filter(|n| !n.contains('/') && !["environment", "shortcuts.xml", "trindle.conf"].contains(n)).collect();
    let (listed, shown): (std::collections::BTreeSet<&str>, std::collections::BTreeSet<&str>) = (names.iter().copied().collect(), table.into_iter().collect());
    assert_eq!(listed, shown, "the README's table and packages.txt name different packages");
}

#[test]
fn the_stick_starts_and_installs_on_32_bit_firmware() {
    assert!(read("tools/iso/config/package-lists/trindle.list.chroot").split_whitespace().any(|p| p == "grub-efi-ia32-bin"));
    let hook = read("tools/iso/config/hooks/normal/0310-uefi-32.hook.binary");
    assert!(hook.starts_with("#!/bin/sh\n") && hook.contains("\nset -e\n"));
    assert!(hook.contains("grub-mkimage -O i386-efi") && hook.contains("EFI/boot/bootia32.efi") && hook.contains("boot/grub/efi.img"));
    assert!(hook.contains("search --set=root --file /.disk/info"), "the starter finds the stick as the 64-bit one does");
    let first_words = hook.split("<<'CFG'\n").nth(1).and_then(|rest| rest.split("\nCFG\n").next()).expect("the starter's first words");
    assert_eq!(first_words.lines().last(), Some("set prefix=($root)/boot/grub"), "the starter opens the menu itself, which reads the lists of modules; \
               a menu opened by the first words never does");
    assert!(hook.matches("exit 1").count() >= 3, "a starter that could not be made stops the build");
    let steps = read("src/installer/steps.rs");
    assert!(steps.contains("/sys/firmware/efi/fw_platform_size") && steps.contains("--target=i386-efi"));
    assert!(hook.contains("then set small_firmware=efi=noruntime; fi") && hook.contains("export small_firmware") && hook.contains(r"\1 ${small_firmware}"));
    assert!(read("system/grub/trindle.cfg").lines().any(|l| l == r#"[ "$(cat /sys/firmware/efi/fw_platform_size 2>/dev/null)" = 32 ] && GRUB_CMDLINE_LINUX="$GRUB_CMDLINE_LINUX efi=noruntime""#),
            "the installed system is told the same");
}

#[test]
fn the_pointer_is_trindles_own_and_the_gnome_set_is_not_shipped() {
    use crate::common::pointer::THEME;
    let old = ["adw", "aita-icon-theme"].concat();
    let list = read("packages.txt");
    assert!(!list.contains(&old) && list.lines().any(|l| l.starts_with("trindle-cursor-theme ")));
    assert!(read("tools/deb/build.sh").contains("packages.txt must name trindle-cursor-theme"));
    assert!(read("tools/iso/build.sh").contains("trindle-square-icon-theme trindle-cursor-theme\""), "the image installs it beside the icons");
    assert!(read("config/desktop/environment").lines().any(|l| l == format!("XCURSOR_THEME={THEME}")));
    assert!(!read("tools/system-files.sh").contains("settings.ini"));
    assert!(!std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("config/gtk-4.0").exists() && !std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("config/gtk-3.0").exists());
}

#[test]
fn the_login_screen_types_with_trindles_own_keyboard() {
    let greeter = read("src/greeter/mod.rs");
    assert!(greeter.contains("const KEYBOARD: &str = \"trindle-keyboard\";") && greeter.contains("const KEYBOARD_ARGS: &[&str] = &[\"--greeter\"];"));
    let old = ["wv", "kbd"].concat();
    assert!(!read("packages.txt").contains(&old), "still in the image's list");
    assert!(read("tools/iso/build.sh").contains("trindle-keyboard"), "Trindle's own goes in the image");
    assert!(read("packages.txt").lines().any(|l| l.starts_with("trindle-keyboard ")), "the package does not bring Trindle's keyboard on an upgrade");
    assert!(!read("src/settings/panels/thanks.rs").contains(&old));
    for lang in std::fs::read_dir(root().join("share/lang")).unwrap().flatten() {
        let words = std::fs::read_to_string(lang.path().join("settings-thanks.ftl")).unwrap_or_default();
        assert!(!words.contains(&old), "{:?}", lang.file_name());
    }
}

#[test]
fn every_program_a_system_unit_runs_is_installed_where_it_is_named() {
    let files = read("tools/system-files.sh");
    let mut seen = 0;
    for entry in std::fs::read_dir(root().join("system/systemd")).unwrap().flatten().filter(|e| e.path().is_file()) {
        let unit = std::fs::read_to_string(entry.path()).unwrap();
        for path in unit.lines().filter(|l| l.starts_with("Exec")).filter_map(|l| l.split_once('=')).map(|(_, v)| v.trim_start_matches(['-', '+', '@', '!', ':']))
            .filter_map(|v| v.split_whitespace().next()).filter(|v| v.starts_with("/usr/lib/trindle/")) {
            seen += 1;
            let made = match path.strip_prefix("/usr/lib/trindle/libexec/") {
                Some(name) => files.contains(&format!("$prefix/libexec/{name}\"")),
                None => ["/usr/lib/trindle/bin/trindle", "/usr/lib/trindle/bin/trindle-compose", "/usr/lib/trindle/bin/trindle-unlock"].contains(&path),
            };
            assert!(made, "{:?} runs {path}, which the package does not put there", entry.file_name());
        }
    }
    assert!(seen > 10, "only {seen} read");
}

#[test]
fn mobile_broadband_starts_only_when_a_modem_shows_up() {
    let rule = read("system/udev/81-trindle-modem.rules");
    let rules: Vec<&str> = rule.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).collect();
    assert_eq!(rules.len(), 4, "{rules:?}");
    for r in &rules {
        assert!(r.starts_with("ACTION!=\"remove\", SUBSYSTEM==") && r.ends_with("TAG+=\"systemd\", ENV{SYSTEMD_WANTS}+=\"ModemManager.service\""), "{r}");
    }
    let narrowed = |subsystem: &str, by: &str| rules.iter().any(|r| r.contains(&format!("SUBSYSTEM==\"{subsystem}\"")) && r.contains(by));
    assert!(rules.iter().any(|r| r.contains("SUBSYSTEM==\"wwan\"")));
    assert!(narrowed("usbmisc", "KERNEL==\"cdc-wdm*\"") && narrowed("net", "ENV{DEVTYPE}==\"wwan\"") && narrowed("tty", "ENV{ID_USB_DRIVER}=="),
            "a network card or a serial port that is no modem starts nothing");
    assert!(!rule.contains("ttyS") && !rule.contains("ID_MM_CANDIDATE"), "those match every computer");
    let files = read("tools/system-files.sh");
    assert!(files.contains("rules.d/81-trindle-modem.rules") && !files.lines().any(|l| l.contains("wants") && l.contains("ModemManager")));
    let after = read("tools/deb/postinst");
    assert!(after.contains("systemctl disable ModemManager.service") && after.contains("/var/lib/trindle/on-demand-modem"), "done once");
    assert!(!after.contains("systemctl mask ModemManager"), "masked, udev could not start it");
}

#[test]
fn the_firewall_starts_shut_and_never_holds_the_network_back() {
    let unit = read("system/systemd/trindle-firewall.service");
    let at = |line: &str| unit.lines().position(|l| l == line).unwrap_or_else(|| panic!("no line {line}"));
    assert!(at("ExecStartPre=-/usr/sbin/nft -f /usr/lib/trindle/nftables/trindle-closed.nft") < at("ExecStart=/usr/lib/trindle/libexec/trindle-admin firewall-apply"));
    assert!(unit.lines().any(|l| l.starts_with("TimeoutStartSec=")) && !unit.contains("RequiredBy="));
    assert!(!unit.contains("ConditionPathExists"), "it runs at every start, and the kept choice decides the rules");
    for kept in ["CapabilityBoundingSet=CAP_NET_ADMIN CAP_DAC_READ_SEARCH", "ProtectSystem=strict", "ReadWritePaths=-/etc/trindle",
                 "ProtectHome=read-only", "PrivateTmp=yes", "RestrictAddressFamilies=AF_UNIX AF_NETLINK"] {
        assert!(unit.lines().any(|l| l == kept), "{kept}");
    }
    assert!(read("tools/system-files.sh").contains("system/nftables/trindle-closed.nft\" \"$dest$prefix/nftables/trindle-closed.nft\""));
}

fn pad_opened(bus: &str, maker: &str, model: &str) -> bool {
    let rules = read("system/udev/70-trindle-game-controllers.rules");
    let matches = |pattern: &str, text: &str| pattern.split('|').any(|p| udev_glob(p.as_bytes(), text.as_bytes()));
    let device = format!("{bus}:{}:{}.0001", maker.to_uppercase(), model.to_uppercase());
    rules.lines().filter(|l| l.contains("TAG+=\"uaccess\"") && !l.starts_with('#')).any(|l| l.split(", ").all(|term| match term.split_once("==") {
        Some(("ATTRS{idVendor}", v)) => bus == "0003" && matches(v.trim_matches('"'), maker),
        Some(("ATTRS{idProduct}", v)) => bus == "0003" && matches(v.trim_matches('"'), model),
        Some(("KERNELS", v)) => matches(v.trim_matches('"'), &device),
        Some((other, _)) => panic!("a term this test does not know: {other}"),
        None => true,
    }))
}

fn udev_glob(pattern: &[u8], text: &[u8]) -> bool {
    match pattern.split_first() {
        None => text.is_empty(),
        Some((b'*', rest)) => (0..=text.len()).any(|i| udev_glob(rest, &text[i..])),
        Some((b'[', rest)) => {
            let end = rest.iter().position(|&c| c == b']').expect("a closed set");
            text.split_first().is_some_and(|(c, after)| rest[..end].contains(c) && udev_glob(&rest[end + 1..], after))
        }
        Some((c, rest)) => text.split_first().is_some_and(|(t, after)| t == c && udev_glob(rest, after)),
    }
}

#[test]
fn game_controllers_are_opened_to_the_person_and_keyboards_are_not() {
    const USB: &str = "0003";
    const BLUETOOTH: &str = "0005";
    for (maker, models) in [("045e", &["02ea", "0b12"][..]), ("054c", &["05c4", "09cc", "0ce6", "0df2"]), ("057e", &["2006", "2007", "2009", "200e"]),
                            ("28de", &["1102", "1142", "1205", "1302"]), ("2dc8", &["3106", "3109", "310a", "310b", "6000", "6001", "6002", "6003", "6009", "6012"])] {
        for model in models {
            assert!(pad_opened(USB, maker, model), "{maker}:{model} by cable");
        }
    }
    for (maker, model) in [("045e", "0b13"), ("054c", "09cc"), ("054c", "0ce6"), ("057e", "2009"), ("28de", "1303"), ("2dc8", "6100"), ("2dc8", "6101"), ("2dc8", "6006")] {
        assert!(pad_opened(BLUETOOTH, maker, model), "{maker}:{model} by Bluetooth");
    }
    for (maker, model) in [("2dc8", "5200"), ("2dc8", "5201"), ("2dc8", "ffff"), ("045e", "07a5"), ("04d9", "a0f8")] {
        assert!(!pad_opened(USB, maker, model) && !pad_opened(BLUETOOTH, maker, model), "{maker}:{model} is no pad");
    }
    let rules = read("system/udev/70-trindle-game-controllers.rules");
    assert_eq!(rules.lines().filter(|l| l.to_uppercase().contains("2DC8")).count(), 1, "8BitDo's pads are listed once");
    for named in std::fs::read_dir("/sys/bus/hid/devices").into_iter().flatten().flatten() {
        let name = named.file_name().to_string_lossy().to_string();
        let four = |p: &str| p.len() == 4 && p.bytes().all(|b| b.is_ascii_digit() || (b'A'..=b'F').contains(&b));
        assert!(name.split([':', '.']).take(3).all(four) && name.split(':').count() == 3, "{name}");
    }
}

#[test]
fn the_screen_readers_hand_over_file_is_the_login_screens_alone_to_write() {
    use std::os::unix::fs::PermissionsExt;
    crate::common::needs::programs(&["systemd-tmpfiles", "id", "flock"]);
    let dir = scratch("reader");
    let name = |flag: &str| String::from_utf8(Command::new("id").arg(flag).output().unwrap().stdout).unwrap().trim().to_string();
    let conf = read("system/tmpfiles/trindle-reader.conf").replace("/run/trindle", dir.to_str().unwrap()).replace("_greetd _greetd", &format!("{} {}", name("-u"), name("-g")))
        .replace("root root", &format!("{} {}", name("-u"), name("-g")));
    std::fs::write(dir.join("reader.conf"), conf).unwrap();
    let made = test_script::program(&dir, "systemd-tmpfiles").arg("--create").arg(dir.join("reader.conf")).output();
    let lock = dir.join("greeter/screen-reader-handover.lock");
    let mode = std::fs::metadata(&lock).unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&made.stderr))).permissions().mode();
    assert_eq!(mode & 0o777, 0o644);
    let free = || Command::new("/usr/bin/flock").args(["-n", "-s"]).arg(&lock).arg("/bin/true").status().unwrap().success();
    let mut held = Command::new("/usr/bin/flock").arg(&lock).args(["/bin/sh", "-c", "echo held; read x"])
        .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
    std::io::Read::read(held.stdout.as_mut().unwrap(), &mut [0u8; 4]).unwrap();
    assert!(!free(), "the session's reader sees it held");
    drop(held.stdin.take());
    held.wait().unwrap();
    assert!(free(), "and sees it let go");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_walled_service_limits_its_calls_and_sees_no_other_program() {
    let mut seen = 0;
    for entry in std::fs::read_dir(root().join("system/systemd")).unwrap().flatten().filter(|e| e.path().is_file()) {
        let unit = std::fs::read_to_string(entry.path()).unwrap();
        let has = |line: &str| unit.lines().any(|l| l == line);
        if !has("ProtectSystem=strict") {
            continue;
        }
        seen += 1;
        let name = entry.file_name().into_string().unwrap();
        for wall in ["SystemCallFilter=@system-service", "SystemCallArchitectures=native", "NoNewPrivileges=yes", "MemoryDenyWriteExecute=yes", "RestrictNamespaces=yes"] {
            assert!(has(wall), "{name} has no {wall}");
        }
        if name != "trindle-controller.service" {
            assert!(has("ProtectProc=invisible"), "{name} sees other programs");
        }
        if !["trindle-controller.service", "trindle-chip-start.service", "trindle-chip-after-update.service"].contains(&name.as_str()) {
            assert!(has("ProcSubset=pid"), "{name} sees more of /proc than its own");
        }
    }
    assert_eq!(seen, 9);
}

#[test]
fn a_test_images_key_never_reaches_a_new_home() {
    let dir = scratch("test-way-in");
    let config = dir.join("config");
    for made in ["package-lists", "hooks/normal", "includes.chroot/etc"] {
        std::fs::create_dir_all(config.join(made)).unwrap();
    }
    std::fs::copy(root().join("tools/iso/config/includes.chroot/etc/trindle-installer.conf"), config.join("includes.chroot/etc/trindle-installer.conf")).unwrap();
    std::fs::write(dir.join("key.pub"), "ssh-ed25519 AAAA test\n").unwrap();
    let out = test_script::file(&dir, &root().join("tools/iso/test-way-in.sh")).arg(&config).arg(dir.join("key.pub")).output();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!config.join("includes.chroot/etc/skel").exists(), "a key every new account would be given");
    let hook = std::fs::read_to_string(config.join("hooks/normal/0400-test-ssh.hook.chroot")).unwrap();
    assert!(!hook.contains("skel") && hook.contains("/home/trindle/.ssh/authorized_keys") && hook.contains("rm -f /opt/trindle/test-key"), "{hook}");
    let installer = std::fs::read_to_string(config.join("includes.chroot/etc/trindle-installer.conf")).unwrap();
    assert!(installer.lines().any(|l| l.starts_with("remove=") && l.contains("openssh-server") && l.contains("live-boot")), "{installer}");
    let build = read("tools/iso/build.sh");
    assert!(!build.contains("etc/skel"));
    let fixed: Vec<&str> = build.lines().filter(|l| !l.starts_with('#') && l.contains("/var/tmp/") && !l.contains("mktemp -d")).collect();
    assert!(fixed.is_empty(), "{fixed:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_thunderbolt_service_never_runs_without_a_controller() {
    let rule = read("system/udev/90-trindle-thunder.rules");
    let rules: Vec<&str> = rule.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).collect();
    assert_eq!(rules.len(), 1, "{rules:?}");
    assert!(rules[0].contains("SUBSYSTEM==\"thunderbolt\"") && rules[0].contains("thunderbolt_domain") && rules[0].contains("SYSTEMD_WANTS}+=\"trindle-thunder.service\""), "{}", rules[0]);
    let unit = read("system/systemd/trindle-thunder.service");
    assert!(!unit.contains("[Install]") && !unit.contains("WantedBy"), "the service is wanted by a boot target");
    let files = read("tools/system-files.sh");
    assert!(!files.lines().any(|l| l.contains("wants") && l.contains("trindle-thunder")), "the service is linked into a target");
    let after = read("tools/deb/postinst");
    let restart = after.lines().position(|l| l.contains("restart trindle-thunder.service")).expect("the install restarts it");
    assert!(after.lines().take(restart).any(|l| l.contains("/sys/bus/thunderbolt/devices/domain")) && after.lines().nth(restart - 1).is_some_and(|l| l.contains("-n \"$tb\"")), "restarted where there is no controller");
}

#[test]
fn the_usb_retry_service_never_runs_with_no_usb() {
    let unit = read("system/systemd/trindle-usb-retry.service");
    assert!(unit.lines().any(|l| l == "ConditionPathExists=/sys/bus/usb/devices"), "no condition on a USB bus");
    let after = read("tools/deb/postinst");
    let restart = after.lines().position(|l| l.contains("restart trindle-usb-retry.service")).expect("the install restarts it");
    assert!(after.lines().nth(restart - 1).is_some_and(|l| l.contains("-d /sys/bus/usb/devices")), "restarted where there is no USB bus");
}

fn screen_reader_words() -> [String; 4] {
    [["or", "ca"].concat(), ["speech", "-dispatcher"].concat(), ["e", "speak"].concat(), ["spd", "-say"].concat()]
}

fn names_a_word(text: &str, words: &[String]) -> Option<String> {
    let low = text.to_ascii_lowercase();
    let boundary = |c: Option<char>| !c.is_some_and(|c| c.is_ascii_alphanumeric());
    words.iter().find(|w| low.match_indices(w.as_str()).any(|(at, m)| {
        boundary(low[..at].chars().next_back()) && boundary(low[at + m.len()..].chars().next())
    })).cloned()
}

fn walk_text(dir: &Path, found: &mut Vec<String>, words: &[String]) {
    let Ok(list) = std::fs::read_dir(dir) else { return };
    for entry in list.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk_text(&path, found, words);
        } else if path.file_name().is_some_and(|n| n != "protected-packages.txt") && path.metadata().is_ok_and(|m| m.len() < 4_000_000) {
            if let Some(w) = std::fs::read_to_string(&path).ok().and_then(|t| names_a_word(&t, words)) {
                found.push(format!("{w} in {}", path.display()));
            }
        }
    }
}

#[test]
fn no_screen_reader_or_speech_package_is_ever_installed_or_started() {
    let words = screen_reader_words();
    assert_eq!(names_a_word(&format!("tools, {}-ng", words[2]), &words).as_deref(), Some(words[2].as_str()));
    assert_eq!(names_a_word(&format!("{} --start", words[0]), &words).as_deref(), Some(words[0].as_str()));
    assert_eq!(names_a_word(&format!("{0}s and a c{0}ss", words[0]), &words), None);
    let mut found = Vec::new();
    if let Some(w) = names_a_word(&read("packages.txt"), &words) {
        found.push(format!("{w} in packages.txt"));
    }
    for dir in ["src", "system", "share", "config", "tools", "tests"] {
        walk_text(&root().join(dir), &mut found, &words);
    }
    assert!(found.is_empty(), "a program for reading the screen aloud is named: {found:?}");
    assert!(read("system/protected-packages.txt").contains(&words[1]), "the protected list no longer keeps the speech programs from being taken away");
}

#[test]
fn a_computers_own_start_up_options_come_after_trindles_and_are_never_touched() {
    const LOCAL: &str = "zz-local.cfg";
    let ours = ["trindle.cfg", "trindle-resume.cfg"];
    assert!(ours.iter().all(|f| *f < LOCAL), "grub reads grub.d in name order, so Trindle's own must sort first");
    assert!(read("system/grub/trindle.cfg").contains("nmi_watchdog=0"));
    for file in ["tools/system-files.sh", "tools/deb/postinst", "tools/deb/prerm", "tools/deb/postrm", "src/admin/swap.rs"] {
        let text = std::fs::read_to_string(root().join(file)).unwrap_or_default();
        assert!(!text.contains(LOCAL) && !text.contains("grub.d/*") && !text.contains("grub.d/\\*"), "{file} touches the computer's own file");
    }
}

#[test]
fn ssh_puts_post_quantum_key_exchange_first() {
    let conf = "system/ssh/90-trindle-quantum-safe.conf";
    let install = read("tools/system-files.sh");
    for dir in ["ssh_config.d", "sshd_config.d"] {
        assert!(install.contains(&format!("\"$here/{conf}\" \"$dest/etc/ssh/{dir}/90-trindle-quantum-safe.conf\"")), "{dir}");
    }
    let out = Command::new(crate::common::needs::program("ssh")).args(["-F", root().join(conf).to_str().unwrap(), "-G", "example.invalid"])
        .env("LC_ALL", "C").output().expect("ssh runs");
    let said = String::from_utf8_lossy(&out.stdout);
    let kex = said.lines().find_map(|l| l.strip_prefix("kexalgorithms ")).expect("ssh read the file");
    assert!(kex.starts_with("mlkem768x25519-sha256,sntrup761x25519-sha512,"), "{kex}");
}

#[test]
fn the_start_up_image_has_every_chip_step_the_pin_needs() {
    let code = ["src/common/chip_pin.rs", "src/common/chip_way.rs", "src/common/chip_approve.rs", "src/common/chip_move.rs"].map(read).concat();
    let hook = read("system/initramfs/trindle-unlock-hook");
    let listed = hook.lines().find(|l| l.starts_with("for tool in tpm2_")).expect("the line copying the chip's steps");
    let steps: std::collections::BTreeSet<&str> = code.split('"').filter(|w| w.starts_with("tpm2_") && !w.contains(' ')).collect();
    assert!(steps.len() >= 6, "{steps:?}");
    for step in steps {
        assert!(listed.split_whitespace().any(|w| w.trim_end_matches(';') == step), "{step} is not put in the start-up image");
    }
    assert!(hook.contains("libtss2-tcti-device"), "the way to the chip is not in the start-up image");
    let moving = read("src/unlock/moving.rs");
    assert!(moving.contains("\"btrfs\"") && hook.contains("manual_add_modules btrfs"), "the disk is looked at for the approving key");
}

#[test]
fn the_install_step_readies_the_move_around_the_new_start_up_image() {
    let postinst = read("tools/deb/postinst");
    let at = |what: &str| postinst.find(what).unwrap_or_else(|| panic!("{what}"));
    assert!(at("--chip-before-update") < at("update-grub"), "this start read against a boot menu made again");
    assert!(at("[ \"$1\" = configure ] || exit 0") < at("--chip-before-update"), "a removal given up runs the step before and never owes the step after");
    assert!(at("--chip-before-update") < at(&format!(": > {}", trindle_shared::chip_pin::after::AFTER_OWED)), "owed from the step before");
    assert!(postinst.contains(&format!("if [ -e {} ]; then\n    systemctl start --no-block trindle-chip-after-update.service", trindle_shared::chip_pin::after::AFTER_OWED)),
            "the unit started wherever the step after is owed, whichever run noted it");
    assert!(at("--chip-before-update") < at("update-initramfs -u") && at("update-initramfs -u") < at("systemctl start --no-block trindle-chip-after-update.service"));
    assert!(!postinst.contains("--chip-after-update"), "the start-up image read inside the install step");
    let owed = format!(": > {}", trindle_shared::chip_pin::after::AFTER_OWED);
    assert!(at(&owed) < at("systemctl start --no-block trindle-chip-after-update.service"), "the step after is noted as owed before the unit starts");
    let unit = read("system/systemd/trindle-chip-after-update.service");
    assert!(unit.contains("ExecStart=/usr/lib/trindle/bin/trindle-unlock --chip-after-apt") && !unit.contains("[Install]"), "{unit}");
    assert!(read("src/unlock/main.rs").contains("\"--chip-after-apt\" => return system::after_apt()"));
    assert!(!unit.lines().any(|l| l.starts_with("ProtectKernelModules") || l.starts_with("InaccessiblePaths") || l.starts_with("TemporaryFileSystem")),
            "the unit is as it was proven, with /usr/lib/modules in view");
    assert!(unit.lines().any(|l| l == "CapabilityBoundingSet=~CAP_SYS_MODULE"), "the step may not load a module");
    assert!(read("tools/system-files.sh").contains("usr/lib/systemd/system/trindle-chip-after-update.service"));
    assert!(postinst.contains(&format!("[ ! -e {} ]", trindle_shared::chip_pin::after::BEFORE)), "apt's own steps ran");
}

#[test]
fn an_install_step_stopped_half_way_still_starts_the_owed_step_after() {
    use trindle_shared::chip_pin::after::{AFTER_OWED, BEFORE};
    let postinst = read("tools/deb/postinst");
    let from = |start: &str, end: &str| {
        let at = postinst.find(start).unwrap_or_else(|| panic!("{start}"));
        let len = postinst[at..].find(end).unwrap_or_else(|| panic!("{end}")) + end.len();
        postinst[at..at + len].to_string()
    };
    let before = from("unlock=/usr/lib/trindle/bin/trindle-unlock", "\nfi\n");
    let after = from(&format!("if [ -e {AFTER_OWED} ]; then"), "\nfi\n");
    let dir = std::env::temp_dir().join(format!("trindle-halfway-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    std::fs::create_dir_all(dir.join("systemd")).unwrap();
    let (log, said, owed) = (dir.join("log"), dir.join("before"), dir.join("owed"));
    let stub = |name: &str, body: &str| {
        let at = dir.join("bin").join(name);
        std::fs::write(&at, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&at, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    };
    stub("unlock", &format!("echo \"unlock $*\" >> {}; echo changed > {}", log.display(), said.display()));
    stub("systemctl", &format!("echo \"systemctl $*\" >> {}", log.display()));
    stub("timeout", "shift; exec \"$@\"");
    let local = |text: &str| text.replace("/usr/lib/trindle/bin/trindle-unlock", &dir.join("bin/unlock").display().to_string())
        .replace("/run/systemd/system", &dir.join("systemd").display().to_string())
        .replace(BEFORE, &said.display().to_string()).replace(AFTER_OWED, &owed.display().to_string());
    let run = |script: String| {
        let out = test_script::text(&dir, &script).stubs(&dir.join("bin")).output();
        String::from_utf8_lossy(&out.stderr).into_owned()
    };
    run(format!("{}exit 1\n", local(&before)));
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "unlock --chip-before-update\n", "the first run stopped before the end");
    assert!(owed.exists());
    let err = run(format!("{}{}", local(&before), local(&after)));
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "unlock --chip-before-update\nsystemctl start --no-block trindle-chip-after-update.service\n", "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_missing_chip_step_stops_the_start_up_image_being_built() {
    let dir = std::env::temp_dir().join(format!("trindle-hook-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for d in ["bin", "dest/lib/cryptsetup"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    let hook = read("system/initramfs/trindle-unlock-hook");
    let listed = hook.lines().find(|l| l.starts_with("for tool in tpm2_")).expect("the line copying the chip's steps");
    let tools: Vec<&str> = listed.split_whitespace().filter(|w| w.starts_with("tpm2_")).map(|w| w.trim_end_matches(';')).collect();
    std::fs::write(dir.join("functions"), "copy_exec() { :; }\nforce_load() { :; }\ncopy_modules_dir() { :; }\nmanual_add_modules() { :; }\n").unwrap();
    std::fs::write(dir.join("unlock"), "").unwrap();
    std::os::unix::fs::symlink("/bin/rm", dir.join("bin/rm")).unwrap();
    std::os::unix::fs::symlink("/bin/mkdir", dir.join("bin/mkdir")).unwrap();
    std::process::Command::new("chmod").arg("755").arg(dir.join("unlock")).status().unwrap();
    let local = hook.replace("/usr/share/initramfs-tools/hook-functions", &dir.join("functions").display().to_string())
        .replace("/usr/lib/trindle/bin/trindle-unlock", &dir.join("unlock").display().to_string());
    std::fs::write(dir.join("hook"), &local).unwrap();
    let build = |missing: &[&str]| {
        for t in &tools {
            let _ = std::fs::remove_file(dir.join("bin").join(t));
            if !missing.contains(t) {
                std::os::unix::fs::symlink("/bin/true", dir.join("bin").join(t)).unwrap();
            }
        }
        test_script::file(&dir, &dir.join("hook")).env("DESTDIR", dir.join("dest")).env("PATH", dir.join("bin")).output().status.success()
    };
    let mark = dir.join("dest/usr/lib/trindle/chip-steps");
    assert!(build(&[]), "every step there");
    assert!(mark.exists(), "an image holding the chip's steps is marked, so a chip left open stops its start");
    std::fs::remove_file(&mark).unwrap();
    assert!(!build(&[tools[tools.len() / 2]]), "a step missing is not noticed");
    assert!(build(&tools), "no chip steps at all: the password opens the disk, and the kernel's updates go on");
    assert!(!mark.exists(), "an image without the chip's steps is not marked, so its start never stops for the chip");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_chip_proof_reads_what_the_program_writes_and_changes_nothing() {
    use trindle_shared::{chip_pin::{self, after, approve, way}, phone_code};
    let proof = read("tools/chip-proof.sh");
    let cap = approve::hex(&way::CAP);
    let counter = format!("{:#x}", approve::COUNTER);
    let marks = format!("{:#x}", approve::MARKS);
    for name in [way::OPENED, way::SIGN_KEY, way::KEY_TOKEN, after::STATE, after::SAID, after::CHANGED, approve::TOKEN,
                 chip_pin::TOKEN, phone_code::TOKEN, trindle_shared::boot_record::RECORD, "/run/trindle-chip-closed",
                 "trindle-chip-start.service", "apt.conf.d/80trindle-chip", "trindle-chip-close", &cap, &counter, &marks] {
        assert!(proof.contains(name), "the proof does not check {name}");
    }
    assert!(proof.contains(&format!("most={}", approve::MOST_APPROVALS)));
    let place = proof.lines().find(|l| l.starts_with("place() ")).expect("the proof's way to a disk's own place");
    let uuid = "0B5F6A7E-1c2d-4e3f-8a9b-0c1d2e3f4a5b";
    let dir = scratch("chip-proof");
    let said = test_script::text(&dir, &format!("{place}\nprintf '%#x' $(({marks} + 0x$(place {uuid})))")).output();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(String::from_utf8_lossy(&said.stdout), format!("{:#x}", approve::mark_at(uuid)), "the proof looks where the program marks");
    let code: Vec<&str> = proof.lines().filter(|l| !l.trim_start().starts_with('#')).collect();
    for writes in ["luksKillSlot", "luksAddKey", "token import", "token remove", "tpm2_nv", "tpm2_pcrextend", "rm ", "mv ", "tee ", "chmod", "touch", "mkdir", "systemctl start", "systemctl restart"] {
        assert!(!code.iter().any(|l| l.contains(writes) && !l.contains("tpm2_nvreadpublic")), "the proof runs {writes}");
    }
    assert!(!code.iter().any(|l| l.replace("2>/dev/null", "").replace(">&2", "").contains('>')), "the proof writes a file");
    assert!(!code.iter().any(|l| l.split_whitespace().any(|w| w == "eval")), "every check runs as written, never text made into code");
}

#[test]
fn the_start_screen_says_to_check_the_code_on_the_phone_first() {
    assert!(read("share/lang/en/unlock.ftl").lines().any(|l| l == "unlock-code-check = Check the code on the phone first."));
}

#[test]
fn the_chip_is_closed_again_on_waking_from_hibernation() {
    let dir = crate::common::files::private_temp("chip-wake").unwrap();
    let hook = read("system/systemd/trindle-chip-close-after-wake")
        .replace("/run/", &format!("{}/", dir.display())).replace("/usr/lib/trindle/libexec/", &format!("{}/", dir.display()));
    std::fs::write(dir.join("hook"), hook).unwrap();
    std::fs::write(dir.join("trindle-chip-close"), format!("#!/bin/sh\necho \"$@\" >> {}/ran\n", dir.display())).unwrap();
    std::fs::set_permissions(dir.join("trindle-chip-close"), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    for (args, closes) in [(["pre", "hibernate"], false), (["post", "suspend"], false), (["post", "hibernate"], true),
                           (["post", "hybrid-sleep"], true), (["post", "suspend-then-hibernate"], true)] {
        std::fs::write(dir.join("trindle-chip-closed"), "").unwrap();
        let _ = std::fs::remove_file(dir.join("ran"));
        assert!(test_script::file(&dir, &dir.join("hook")).args(args).output().status.success(), "{args:?}");
        let ran = std::fs::read_to_string(dir.join("ran")).unwrap_or_default();
        assert_eq!(ran == "--system\n", closes, "{args:?}: {ran:?}");
        assert_eq!(dir.join("trindle-chip-closed").exists(), !closes, "{args:?}: the mark of this start's close goes before it is closed again");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

fn read_from_source(file: &Path, source: &str) -> Vec<String> {
    let literal = |after: &str| -> Vec<String> {
        source.match_indices(after).filter_map(|(at, _)| source[at + after.len()..].split('"').next().map(str::to_string)).collect()
    };
    let beside = file.parent().and_then(|d| d.strip_prefix(root()).ok()).unwrap_or(Path::new(""));
    let mut paths = Vec::new();
    for included in [literal("include_str!(\""), literal("include_bytes!(\"")].concat() {
        let mut parts: Vec<String> = beside.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
        for part in included.split('/') {
            match part {
                ".." => drop(parts.pop()),
                "." | "" => {}
                name => parts.push(name.to_string()),
            }
        }
        paths.push(parts.join("/"));
    }
    for from_top in [literal("env!(\"CARGO_MANIFEST_DIR\"), \""), literal("env!(\"CARGO_MANIFEST_DIR\")).join(\"")].concat() {
        paths.push(from_top.trim_start_matches('/').to_string());
    }
    paths
}

#[test]
fn every_file_a_test_reads_is_in_a_clean_export() {
    let left_out: Vec<String> = read(".gitattributes").lines().filter_map(|l| l.trim().strip_suffix("export-ignore")).map(|p| p.trim().trim_end_matches('/').to_string()).collect();
    assert!(left_out.iter().any(|p| p == "tools/test/chip-vm"), "{left_out:?}");
    let mut folders = vec![root().join("src")];
    let mut seen = 0;
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("shipped_tests.rs") {
                let source = std::fs::read_to_string(&path).unwrap();
                for reads in read_from_source(&path, &source) {
                    seen += 1;
                    assert!(!left_out.iter().any(|out| reads == *out || reads.starts_with(&format!("{out}/"))),
                            "{} reads {reads}, which a clean export leaves out", path.display());
                }
            }
        }
    }
    assert!(seen > 20, "the reads were not found: {seen}");
    let made_up = read_from_source(&root().join("src/common/x.rs"), "include_str!(\"../../tools/a.json\") concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/tools/b\")");
    assert_eq!(made_up, ["tools/a.json", "tools/b"]);
}

#[test]
fn a_look_at_the_disk_left_open_is_closed_before_the_root_is_mounted() {
    let dir = crate::common::files::private_temp("look-close").unwrap();
    let script = read("system/initramfs/trindle-look-close");
    assert!(script.contains("look=/dev/mapper/trindle-look\n") && script.contains("dir=/run/trindle-look\n"), "{script}");
    let unlock = read("src/unlock/moving.rs");
    assert!(unlock.contains("const LOOK: &str = \"/run/trindle-look\";") && unlock.contains("const LOOK_NAME: &str = \"trindle-look\";"), "the names are the program's");
    let at = |name: &str| dir.join(name).display().to_string();
    let here = script.replace("/dev/mapper/trindle-look", &at("mapper")).replace("/run/trindle-look", &at("look")).replace("/proc/sysrq-trigger", &at("trigger"))
        .replace("/usr/bin/trindle-unlock", &at("unlock"));
    std::fs::write(dir.join("close"), here).unwrap();
    let stand_in = |name: &str, does: &str| {
        std::fs::write(dir.join(name), format!("#!/bin/sh\necho \"{name} $1\" >> {}\n{does}\n", at("ran"))).unwrap();
        std::fs::set_permissions(dir.join(name), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    };
    stand_in("umount", "");
    stand_in("unlock", "");
    stand_in("sleep", "[ \"$1\" != 3600 ]");
    stand_in("blkid", "[ \"$3\" = UUID=there ] && echo /dev/there");
    let run = |root: Option<&str>| {
        let mut close = test_script::file(&dir, &dir.join("close")).stubs(&dir);
        if let Some(root) = root {
            close = close.env("ROOT", root);
        }
        let out = close.output();
        let ran = std::fs::read_to_string(dir.join("ran")).unwrap_or_default().replace(&at(""), "");
        let _ = std::fs::remove_file(dir.join("ran"));
        (out.status.success(), String::from_utf8_lossy(&out.stderr).into_owned(), ran, std::fs::read_to_string(dir.join("trigger")).unwrap_or_default())
    };
    stand_in("cryptsetup", &format!("rm -f {}", at("mapper")));
    assert_eq!(run(None), (true, String::new(), String::new(), String::new()), "no look, nothing run");
    let closed = "umount look\ncryptsetup close\n";
    let advice = "The computer switches off in 30 seconds. Switch it on again.\nIf this shows a second time, switch the security chip off in the\ncomputer's start-up settings; the disk password then opens the disk.\n";
    assert!(read("system/initramfs/trindle-chip-close").contains("start-up settings; the disk password then opens the disk."), "one advice for both steps");
    let help = crate::common::help_pages::section("settings#security-chip").unwrap();
    for words in ["The security chip could not be closed, so this start stops", "The disk could not be made safe to start from.", "The disk could not be opened."] {
        assert!(help.contains(&format!("\"{words}\"")), "Help does not say: {words}");
        assert!(script.contains(&format!("\"{words}\"")) || read("system/initramfs/trindle-chip-close").contains(&format!("\"{words}\"")), "no step says: {words}");
    }
    assert!(!script.contains("look at the disk could not") && !script.contains("was not opened"), "words that mean nothing to a person");
    for (root, there) in [(Some(at("close")), true), (Some("UUID=there".to_string()), true), (Some("UUID=gone".to_string()), false), (Some(at("no-such")), false), (None, false)] {
        std::fs::write(dir.join("mapper"), "").unwrap();
        let (went_on, said, ran, key) = run(root.as_deref());
        assert!(said.contains("was closed") && !dir.join("mapper").exists(), "{root:?}: {said}");
        if there {
            assert!(went_on && ran.replace("blkid -l\n", "") == closed && key.is_empty(), "{root:?}: the start goes on: {ran} {key}");
        } else {
            assert!(!went_on && said.contains("\nThe disk could not be opened.\n") && said.contains(advice) && key == "o\n", "{root:?}: {said} {key}");
            assert_eq!(ran.replace("blkid -l\n", ""), format!("{closed}unlock --spin-stop\nsleep 30\nsleep 3600\n"), "{root:?}");
        }
    }
    stand_in("cryptsetup", "exit 1");
    std::fs::write(dir.join("mapper"), "").unwrap();
    let (went_on, said, ran, key) = run(Some(&at("close")));
    assert!(!went_on && said.contains("\nThe disk could not be made safe to start from.\n") && said.contains(advice) && key == "o\n", "{said} {key}");
    assert_eq!(ran, format!("umount look\n{}unlock --spin-stop\nsleep 30\nsleep 3600\n", "cryptsetup close\nsleep 1\n".repeat(5)));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_look_is_closed_before_a_sleeping_computer_is_woken() {
    use std::io::Write;
    let files = read("tools/system-files.sh");
    let guard = "close-trindle-look";
    assert!(files.contains(&format!("\"$dest/etc/initramfs-tools/scripts/local-premount/{guard}\"")), "installed under that name");
    assert!(files.contains("for phase in local-block local-premount init-bottom panic; do"), "the chip's closing step is in the folder too");
    let named = |file: &str| {
        let dir = scratch("prereqs");
        let out = test_script::file(&dir, &root().join("system/initramfs").join(file)).arg("prereqs").output();
        let _ = std::fs::remove_dir_all(&dir);
        String::from_utf8_lossy(&out.stdout).split_whitespace().map(String::from).collect::<Vec<_>>()
    };
    assert!(named("trindle-look-close").is_empty(), "it names no step to come after: a named one would put it after resume");
    let mut pairs = String::new();
    for (step, before) in [("btrfs", vec![]), ("ntfs_3g", vec![]), ("resume", vec![]), (guard, named("trindle-look-close")), ("trindle-chip-close", named("trindle-chip-close"))] {
        pairs.push_str(&format!("{step} {step}\n"));
        before.iter().for_each(|b| pairs.push_str(&format!("{b} {step}\n")));
    }
    let mut sort = std::process::Command::new("tsort").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().expect("tsort, as mkinitramfs uses");
    sort.stdin.take().unwrap().write_all(pairs.as_bytes()).unwrap();
    let order = String::from_utf8(sort.wait_with_output().unwrap().stdout).unwrap();
    let at = |step: &str| order.lines().position(|l| l == step).unwrap_or_else(|| panic!("{step} is not in {order}"));
    assert!(at(guard) < at("resume"), "{order}");
}

#[test]
fn the_chip_is_closed_once_the_disk_is_open_and_before_a_rescue_shell() {
    let close = read("system/initramfs/trindle-chip-close");
    let cap = trindle_shared::chip_pin::approve::hex(&trindle_shared::chip_pin::way::CAP);
    assert!(close.contains(&format!("tpm2_pcrextend 9:sha256={cap}")), "the value is not CAP");
    assert!(close.contains("PREREQ=\"cryptroot\""), "not after cryptroot");
    let files = read("tools/system-files.sh");
    let line = files.lines().find(|l| l.trim_start().starts_with("for phase in")).expect("the phases");
    for phase in ["local-block", "local-premount", "init-bottom", "panic"] {
        assert!(line.split_whitespace().any(|w| w.trim_end_matches(';') == phase), "{phase}");
    }
    assert!(!line.split_whitespace().any(|w| w == "local-top"), "not in local-top");
    let older = "dpkg-maintscript-helper rm_conffile /etc/initramfs-tools/scripts/local-top/trindle-chip-close ";
    for script in ["preinst", "postinst", "postrm"] {
        assert!(read(&format!("tools/deb/{script}")).contains(older), "{script} leaves the older local-top copy");
    }
    let hook = read("system/initramfs/trindle-unlock-hook");
    assert!(hook.contains("tpm2_pcrextend"), "the step is not in the start-up image");
    let marked = hook.find(": > \"${DESTDIR}/usr/lib/trindle/chip-steps\"").expect("the image is marked as holding the chip's steps");
    assert!(hook[..marked].contains("if [ -n \"$found\" ]; then") && hook[..marked].rfind("exit 1") < hook[..marked].rfind("$found"),
            "only an image holding every step is marked");
    let dir = crate::common::files::private_temp("chip-close").unwrap();
    for d in ["bin", "mapper", "run", "panic", "local-premount", "init-bottom", "libexec", "tpm/tpm0"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    let tool = dir.join("bin/tpm2_pcrextend");
    let works = format!("#!/bin/sh\necho \"$@\" >> {}/extended\n", dir.display());
    std::fs::write(&tool, &works).unwrap();
    std::fs::set_permissions(&tool, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    std::fs::write(dir.join("tpmrm0"), "").unwrap();
    std::fs::write(dir.join("tpm/tpm0/tpm_version_major"), "2\n").unwrap();
    std::fs::write(dir.join("chip-steps"), "").unwrap();
    std::fs::set_permissions(dir.join("bin/tpm2_pcrextend"), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let local = close.replace("/dev/tpmrm0", &dir.join("tpmrm0").display().to_string()).replace("/dev/mapper", &dir.join("mapper").display().to_string())
        .replace("/run/", &format!("{}/run/", dir.display())).replace("/sys/class/tpm/", &format!("{}/tpm/", dir.display()))
        .replace("/proc/sysrq-trigger", &dir.join("sysrq").display().to_string())
        .replace("/usr/lib/trindle/chip-steps", &dir.join("chip-steps").display().to_string())
        .replace("/usr/bin/trindle-unlock", &dir.join("bin/trindle-unlock").display().to_string());
    std::fs::write(dir.join("bin/trindle-unlock"), "#!/bin/sh\n[ \"$1\" = --spin-stop ] && echo SPIN-STOPPED >&2\nexit 0\n").unwrap();
    std::fs::set_permissions(dir.join("bin/trindle-unlock"), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    std::fs::write(dir.join("bin/sleep"), format!("#!/bin/sh\n[ \"$1\" = 1 ] && exit 0\n[ -e {0}/slept ] && kill -9 $PPID\n: > {0}/slept\n", dir.display())).unwrap();
    std::fs::set_permissions(dir.join("bin/sleep"), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let read_tool = dir.join("bin/tpm2_pcrread");
    std::fs::write(&read_tool, "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::set_permissions(&read_tool, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    assert!(hook.contains("tpm2_pcrread"), "the chip cannot be asked in the start-up image");
    let run = |phase: &str, args: &[&str]| {
        let script = dir.join(phase).join("trindle-chip-close");
        std::fs::write(&script, &local).unwrap();
        let out = test_script::file(&dir, &script).args(args).stubs(&dir.join("bin")).output();
        let closed = std::fs::read_to_string(dir.join("extended")).unwrap_or_default().lines().count();
        (closed, out.status.success(), String::from_utf8_lossy(&out.stderr).into_owned())
    };
    let reopen = || std::fs::remove_file(dir.join("run/trindle-chip-closed")).unwrap();
    std::fs::write(dir.join("mapper/control"), "").unwrap();
    assert_eq!(run("local-premount", &[]).0, 0, "the disk is not open yet: the chip must still answer");
    assert_eq!(run("panic", &[]).0, 1, "before a rescue shell, open or not");
    assert_eq!(run("panic", &[]).0, 1, "once is enough");
    reopen();
    std::fs::write(dir.join("mapper/trindle"), "").unwrap();
    assert_eq!(run("local-premount", &[]).0, 2, "the disk is open");
    reopen();
    std::fs::remove_file(dir.join("mapper/trindle")).unwrap();
    assert_eq!(run("local-premount", &[]).0, 2, "a plain disk in place of the encrypted one opens nothing");
    let (closed, ended_well, _) = run("init-bottom", &[]);
    assert!(closed == 3 && ended_well, "once the root is mounted the chip is closed whatever opened");
    reopen();
    std::fs::write(dir.join("mapper/trindle"), "").unwrap();

    std::fs::write(&tool, "#!/bin/sh\nexit 1\n").unwrap();
    let (_, ended_well, said) = run("local-premount", &[]);
    assert!(ended_well && said.contains("could not be closed"), "{said}");
    assert!(!dir.join("run/trindle-chip-closed").exists(), "a chip still open is not marked closed");
    let (_, ended_well, said) = run("init-bottom", &[]);
    assert!(!ended_well && said.contains("start stops"), "a chip that answers but will not close could give the key: {said}");
    assert!(said.contains("switch it off in the computer's\nstart-up settings; the disk password then opens the disk"), "the stop names the way on: {said}");
    assert!(said.find("SPIN-STOPPED").is_some_and(|at| at < said.find("start stops").unwrap()), "the turning mark stops before the reason is written: {said}");
    assert!(said.lines().all(|l| l.chars().count() <= 80), "a console 80 wide shows every line whole: {said}");
    assert_eq!(std::fs::read_to_string(dir.join("sysrq")).unwrap(), "o\n", "it waits so the reason can be read, then switches off");
    std::fs::remove_file(dir.join("slept")).unwrap();
    std::fs::remove_file(dir.join("sysrq")).unwrap();
    std::fs::write(&read_tool, "#!/bin/sh\nexit 1\n").unwrap();
    let (_, ended_well, said) = run("init-bottom", &[]);
    assert!(ended_well && said.contains("does not answer"), "a person whose chip died still reaches their files: {said}");
    assert!(!said.contains("SPIN-STOPPED"), "a start that goes on leaves the turning mark alone: {said}");
    assert!(!dir.join("sysrq").exists() && !dir.join("run/trindle-chip-closed").exists(), "not switched off, not marked closed");
    std::fs::write(&read_tool, "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::write(&tool, format!("#!/bin/sh\n[ -e {0}/tried ] || {{ : > {0}/tried; exit 1; }}\necho \"$@\" >> {0}/extended\n", dir.display())).unwrap();
    let (closed, ended_well, _) = run("init-bottom", &[]);
    assert!(ended_well && closed == 4 && dir.join("run/trindle-chip-closed").exists(), "the second try closes it");
    std::fs::remove_file(dir.join("tried")).unwrap();
    reopen();
    std::fs::write(&tool, "#!/bin/sh\nexit 1\n").unwrap();
    std::fs::write(dir.join("tpm/tpm0/tpm_version_major"), "1\n").unwrap();
    let (_, ended_well, said) = run("init-bottom", &[]);
    assert!(ended_well && said.contains("start goes on"), "a TPM 1.2 chip gives no key: {said}");
    std::fs::write(dir.join("tpm/tpm0/tpm_version_major"), "2\n").unwrap();
    std::fs::remove_file(dir.join("chip-steps")).unwrap();
    let (_, ended_well, said) = run("init-bottom", &[]);
    assert!(ended_well && said.contains("start goes on"), "an image without the chip's steps opens nothing with the chip: {said}");
    std::fs::remove_file(&tool).unwrap();
    let (_, ended_well, said) = run("init-bottom", &[]);
    assert!(ended_well && said.contains("start goes on"), "an image without the steps has no tpm2_pcrextend either: {said}");
    std::fs::write(&tool, "#!/bin/sh\nexit 1\n").unwrap();
    std::fs::set_permissions(&tool, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    std::fs::write(dir.join("chip-steps"), "").unwrap();
    assert!(!dir.join("sysrq").exists() && !dir.join("slept").exists(), "nothing switched off");
    let (_, ended_well, said) = run("libexec", &["--system"]);
    assert!(!ended_well && said.contains("could not be closed"), "the running system's unit fails loudly: {said}");
    std::fs::write(&tool, &works).unwrap();
    std::fs::remove_file(dir.join("mapper/trindle")).unwrap();
    let (closed, ended_well, _) = run("libexec", &["--system"]);
    assert!(ended_well && closed == 5, "the running system closes it whatever is open");
    reopen();

    std::fs::remove_file(dir.join("tpmrm0")).unwrap();
    assert!(run("local-premount", &[]).1, "no device in the start-up image does not stop the start");
    assert!(!run("init-bottom", &[]).1, "a chip the kernel has but cannot be reached stops the start once the root is mounted");
    std::fs::remove_file(dir.join("slept")).unwrap();
    std::fs::write(dir.join("tpm/tpm0/tpm_version_major"), "1\n").unwrap();
    assert!(run("init-bottom", &[]).1, "a TPM 1.2 chip has no tpmrm0 and gives no key: the start goes on");
    assert!(!dir.join("slept").exists(), "nothing switched off");
    std::fs::remove_dir_all(dir.join("tpm")).unwrap();
    assert!(run("init-bottom", &[]).1, "a computer without a chip starts");
    let (_, ended_well, said) = run("libexec", &["--system"]);
    assert!(!ended_well && said.contains("missing"), "{said}");
    std::fs::remove_dir_all(&dir).unwrap();

    let unit = read("system/systemd/trindle-chip-close.service");
    assert!(unit.contains("ExecStart=/usr/lib/trindle/libexec/trindle-chip-close --system") && unit.contains("DefaultDependencies=no"));
    assert!(unit.contains("ConditionPathExists=!/run/trindle-chip-closed") && unit.contains("Before=trindle-chip-start.service"));
    assert!(files.contains(r#""$here/system/systemd/trindle-chip-close-after-wake" "$dest/usr/lib/systemd/system-sleep/trindle-chip-close""#));
    let rule = read("system/udev/80-trindle-chip.rules");
    assert!(rule.contains(r#"SUBSYSTEM=="tpmrm", KERNEL=="tpmrm0""#) && rule.contains(r#"ENV{SYSTEMD_WANTS}+="trindle-chip-close.service""#));
    for installed in ["$dest$prefix/libexec/trindle-chip-close", "$dest/usr/lib/systemd/system/trindle-chip-close.service",
                      "$dest/usr/lib/udev/rules.d/80-trindle-chip.rules"] {
        assert!(files.contains(installed), "{installed} is not installed");
    }
}

#[test]
fn the_chip_s_way_runs_after_each_start_and_around_each_update() {
    let unit = read("system/systemd/trindle-chip-start.service");
    for kept in ["ProtectSystem=strict", "ReadWritePaths=/run -/swap", "TimeoutStopSec=15s", "ProtectKernelModules=yes", "RestrictNamespaces=yes",
                 "MemoryDenyWriteExecute=yes", "SystemCallArchitectures=native", "PrivateNetwork=yes", "ProtectHome=yes", "NoNewPrivileges=yes"] {
        assert!(unit.lines().any(|l| l == kept), "{kept}");
    }
    let hook = read("system/apt/80trindle-chip");
    let main = read("src/unlock/main.rs");
    for (text, step) in [(&unit, "--chip-started"), (&unit, "--chip-clock"), (&hook, "--chip-before-update"), (&hook, "--chip-after-update")] {
        assert!(text.contains(&format!("/usr/lib/trindle/bin/trindle-unlock {step}")), "{step} is not run");
        assert!(main.contains(&format!("\"{step}\" => return system::")), "{step} is not a step the program knows");
    }
    assert!(hook.contains("DPkg::Pre-Invoke") && hook.contains("DPkg::Post-Invoke"));
    let helper = read("src/admin/boot_menu.rs");
    for (step, does) in [("--chip-before-menu", "before_update(None)"), ("--chip-after-menu", "after_update(None)")] {
        assert!(helper.contains(&format!("&str = \"{step}\";")), "{step} is not run by the helper");
        assert!(main.contains(&format!("\"{step}\" => return system::{does},")), "{step} waits for a lock its caller holds");
    }
    assert!(!helper.contains("-update\"") && !hook.contains("-menu"), "each has its own steps");
    let files = read("tools/system-files.sh");
    for installed in ["trindle-chip-start.service", "apt.conf.d/80trindle-chip", "multi-user.target.wants/trindle-chip-start.service"] {
        assert!(files.contains(installed), "{installed} is not installed");
    }
}

#[test]
fn the_local_timers_never_contact_a_server() {
    for unit in ["trindle-read-only", "trindle-home-snapshots"] {
        for part in ["service", "timer"] {
            let text = read(&format!("system/systemd/{unit}.{part}"));
            let live: String = text.lines().filter(|l| !l.trim_start().starts_with('#')).collect::<Vec<_>>().join("\n");
            for network in ["network", "curl", "wget", "http", "apt", "fetch", "ssh"] {
                assert!(!live.contains(network), "{unit}.{part} names {network}");
            }
        }
        let run = read(&format!("system/systemd/{unit}.service"));
        assert!(run.lines().any(|l| l.starts_with("ExecStart=/usr/lib/trindle/libexec/trindle-admin ")), "{unit} runs one step of the helper");
    }
    for step in ["system-lock", "home-snapshots-daily"] {
        assert!(read("src/admin/mod.rs").contains(&format!("\"{step}\"")), "{step} is a step of the helper");
    }
}

#[test]
fn no_other_unit_touches_a_share_at_stop() {
    let mut seen = 0;
    for entry in std::fs::read_dir(root().join("system/systemd")).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(text) = std::fs::read_to_string(entry.path()) else { continue };
        for line in text.lines().filter(|l| l.trim_start().starts_with("ExecStop")) {
            seen += 1;
            let touches = ["smb-", "umount", "unmount", "shares", "cifs"].iter().any(|w| line.contains(w));
            assert_eq!(touches, name == "trindle-shares@.service", "{name}: {line}");
        }
    }
    assert!(seen >= 2, "the stop steps were not found");
}

#[test]
fn a_released_image_holds_no_way_in_over_the_network() {
    let look = |system: &Path| test_script::file(system, &root().join("tools/iso/no-way-in.sh")).arg(system).output();
    let fresh = |name: &str| {
        let r = scratch(&format!("no-way-in-{name}"));
        for d in ["var/lib/dpkg/info", "etc/systemd/system/multi-user.target.wants", "etc/skel", "home/trindle", "root"] {
            std::fs::create_dir_all(r.join(d)).unwrap();
        }
        r
    };
    let clean = fresh("clean");
    std::fs::create_dir_all(clean.join("root/.ssh")).unwrap();
    std::fs::create_dir_all(clean.join("etc/ssh")).unwrap();
    std::fs::write(clean.join("etc/ssh/ssh_config"), "x").unwrap();
    std::fs::write(clean.join("etc/skel/id_card.png"), "x").unwrap();
    assert!(look(&clean).status.success(), "a clean system passes: {}", String::from_utf8_lossy(&look(&clean).stderr));
    let ways: [(&str, &str); 17] = [
        ("server", "var/lib/dpkg/info/openssh-server.list"),
        ("unit", "etc/systemd/system/multi-user.target.wants/ssh.service"),
        ("sshd", "etc/systemd/system/sshd.service"),
        ("skel", "etc/skel/.ssh/authorized_keys"),
        ("home", "home/trindle/.ssh/authorized_keys"),
        ("root", "root/.ssh/authorized_keys"),
        ("dropbear", "var/lib/dpkg/info/dropbear-bin.list"),
        ("tinysshd", "var/lib/dpkg/info/tinysshd.list"),
        ("dropbear-unit", "usr/lib/systemd/system/dropbear.service"),
        ("tinysshd-unit", "etc/systemd/system/sockets.target.wants/tinysshd.socket"),
        ("ssh-own", "usr/lib/systemd/system/ssh.service"),
        ("root-ssh", "root/.ssh/config"),
        ("home-key", "home/trindle/.ssh/id_ed25519"),
        ("token-key", "root/.ssh/id_ed25519_sk"),
        ("loose-key", "opt/keys/id_rsa"),
        ("host-key", "etc/ssh/ssh_host_ed25519_key"),
        ("dropbear-key", "etc/dropbear/dropbear_rsa_host_key"),
    ];
    for (name, file) in ways {
        let r = fresh(name);
        std::fs::create_dir_all(r.join(file).parent().unwrap()).unwrap();
        std::fs::write(r.join(file), "x").unwrap();
        let out = look(&r);
        assert!(!out.status.success(), "{file} must stop the image");
        assert!(String::from_utf8_lossy(&out.stderr).contains(file), "the refusal names {file}");
        let _ = std::fs::remove_dir_all(&r);
    }
    let _ = std::fs::remove_dir_all(&clean);
    let build = read("tools/iso/build.sh");
    let gate = build.find("tools/iso/no-way-in.sh\" chroot").expect("the image build looks at the finished system");
    assert!(gate > build.find("lb build").unwrap() && gate < build.find("sha256sum \"$name\"").unwrap(), "after lb build, before the ISO is named");
    assert!(build.contains("[ \"${TRINDLE_ISO_TEST:-}\" = yes ] || sh \"$here/tools/iso/no-way-in.sh\" chroot"), "only a test image is let off");
}

#[test]
fn no_boot_menu_password_and_the_chips_lockout_is_never_changed() {
    let words = [["super", "users"].concat(), ["password", "_pbkdf2"].concat(), ["tpm2_", "dictionarylockout"].concat(),
                 ["tpm2_", "changeauth"].concat(), ["tpm2_", "clear"].concat(), ["tpm2_", "setprimarypolicy"].concat()];
    assert_eq!(names_a_word(&format!("set {}=\"root\"", words[0]), &words).as_deref(), Some(words[0].as_str()));
    let mut found = Vec::new();
    for dir in ["src", "system", "tools", "config"] {
        walk_text(&root().join(dir), &mut found, &words);
    }
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn the_package_version_is_the_number_and_a_test_build_sorts_below_its_release() {
    let version = env!("CARGO_PKG_VERSION");
    assert!(version.split('.').count() == 3 && version.chars().all(|c| c.is_ascii_digit() || c == '.'), "{version} is not a plain number");
    let build = read("tools/release/build-number");
    assert!(!build.trim().is_empty() && build.trim().chars().all(|c| c.is_ascii_digit()), "the build number is digits only");
    let deb = read("tools/deb/build.sh");
    assert!(deb.contains("version=\"$version~build$TRINDLE_BUILD\"") && deb.contains("TRINDLE_RELEASE"));
    for script in ["tools/build.sh", "tools/deb/build.sh", "tools/iso/build.sh"] {
        assert!(read(script).contains("tools/release/build-number.sh"), "{script} does not take the build number from its one home");
    }
    let dir = scratch("build-number");
    let sh = |code: &str, build: &str| test_script::text(&dir, code).source().env("TRINDLE_BUILD", build).env("here", root()).output().status.success();
    let take = ". \"$here/tools/release/build-number.sh\"";
    assert!(sh(take, "91") && !sh(take, "9x") && !sh(take, "-1"));
    let _ = std::fs::remove_dir_all(&dir);
    if Command::new("dpkg").arg("--version").output().is_err() {
        return;
    }
    let (release, test) = (format!("1:{version}"), format!("1:{version}~build{}", build.trim()));
    let older = ["1:0.9.1~beta4", "1:0.9.1~beta5+fix89", "1:0.9.0~beta11320+fix11", "1:0.9.0~beta11319"];
    for old in older {
        for new in [&release, &test] {
            let lt = |a: &str, b: &str| Command::new("dpkg").args(["--compare-versions", a, "lt", b]).status().unwrap().success();
            assert!(lt(old, new), "{new} must come after {old}");
        }
    }
    let lt = |a: &str, b: &str| Command::new("dpkg").args(["--compare-versions", a, "lt", b]).status().unwrap().success();
    assert!(lt(&test, &release) && lt("1:0.9.5~build99", "1:0.9.5~build100"));
}

#[test]
fn only_root_writes_the_radios_switch() {
    let rule = read("system/udev/72-trindle-rfkill.rules");
    let lines: Vec<&str> = rule.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    for part in ["KERNEL==\"rfkill\"", "SUBSYSTEM==\"misc\"", "TAG-=\"uaccess\"", "OWNER:=\"root\"", "GROUP:=\"root\"", "MODE:=\"0644\""] {
        assert!(lines[0].contains(part), "{part} is not in the rule: {}", lines[0]);
    }
    let systemd = Path::new("/usr/lib/udev/rules.d");
    if systemd.join("73-seat-late.rules").exists() {
        let tagged = std::fs::read_to_string(systemd.join("70-uaccess.rules")).unwrap_or_default();
        assert!(tagged.lines().any(|l| l.contains("KERNEL==\"rfkill\"") && l.contains("TAG+=\"uaccess\"")), "systemd no longer tags the switch where the rule expects");
        assert!(std::fs::read_to_string(systemd.join("73-seat-late.rules")).unwrap_or_default().contains("TAG==\"uaccess\""));
    }
    assert!(read("tools/system-files.sh").contains("system/udev/72-trindle-rfkill.rules\" \"$dest/usr/lib/udev/rules.d/72-trindle-rfkill.rules\""), "the rule is not installed");
    assert!(read("tools/deb/postinst").contains("udevadm trigger --action=change --subsystem-match=misc --sysname-match=rfkill"), "the switch stays writable until the next start");
    assert!(read("system/polkit/60-trindle.rules").contains("line == helper + \" radio-unblock bluetooth\" ||"), "switching Bluetooth on asks for a password");
    let mut stack = vec![root().join("src")];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let rel = path.strip_prefix(root().join("src")).unwrap().to_string_lossy().to_string();
            if rel.starts_with("admin/") || rel == "common/rfkill.rs" || rel == "shipped_tests.rs" || !rel.ends_with(".rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            assert!(!text.contains("rfkill::unblock") && !text.contains("rfkill::DEVICE"), "{rel} writes the radios' switch itself, not through root's step");
        }
    }
    let ring = read("src/ring/quick/bluetooth.rs");
    assert!(ring.contains("crate::common::run::bluetooth_power(on)"), "the ring switches Bluetooth on other than by root's step, which takes the block off");
}

#[test]
fn every_pam_file_stops_being_read_when_trindle_is_removed() {
    let names = |dir: &str| {
        let mut all: Vec<String> = std::fs::read_dir(root().join(dir)).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        all.sort();
        assert!(!all.is_empty());
        all
    };
    let (prerm, files) = (read("tools/deb/prerm"), read("tools/system-files.sh"));
    let line = prerm.lines().find(|l| l.contains("pam-auth-update --package --remove trindle-")).expect("prerm takes no PAM profile out");
    for name in names("system/pam-configs") {
        assert!(line.split_whitespace().any(|w| w == name), "prerm leaves the PAM profile {name} in the stacks");
    }
    for name in names("system/pam.d") {
        assert!(name.starts_with("trindle-"), "{name}: another program's stack");
        assert!(files.contains(&format!("\"$here/system/pam.d/{name}\" \"$dest/etc/pam.d/{name}\"")), "{name} is not installed");
    }
}

#[test]
fn every_update_grub_shipped_holds_dpkg_s_lock_then_the_boot_menu_s() {
    let menu = format!("flock -w 900 {} ", crate::common::boot_menu::LOCK);
    let both = format!("ExecStart=/usr/bin/flock --fcntl -w 900 /var/lib/dpkg/lock-frontend /usr/bin/{menu}/usr/sbin/update-grub");
    let lines = |file: &str| -> Vec<String> {
        read(file).lines().filter(|l| !l.trim_start().starts_with('#') && l.contains("update-grub")).map(str::to_string).collect()
    };
    let mut units = Vec::new();
    for unit in std::fs::read_dir(root().join("system/systemd")).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_file()) {
        let file = format!("system/systemd/{}", unit.file_name().unwrap().to_string_lossy());
        for line in lines(&file) {
            assert_eq!(line, both, "{file}");
            units.push(file.clone());
        }
    }
    units.sort();
    assert_eq!(units, ["system/systemd/trindle-snapshots-grub-after-restore.service", "system/systemd/trindle-snapshots-grub.service"]);
    assert!(read("tools/deb/build.sh").contains("depends=\"libc6 (>= $glibc), util-linux (>= 2.41), "), "the package does not ask for the flock its units need");
    let restored = read("system/systemd/trindle-snapshots-grub-after-restore.service");
    assert!(restored.contains("ExecStartPost=/bin/rm -f /var/lib/trindle/grub-refresh") && !restored.contains("ExecStopPost"));
    let asks = ["command -v ", "[ -x /usr/sbin/", "\"trindle: "];
    let mut steps = 0;
    for file in ["tools/deb/preinst", "tools/deb/postinst", "tools/deb/prerm", "tools/deb/postrm"] {
        for line in lines(file) {
            for (at, _) in line.match_indices("update-grub").filter(|(at, _)| !asks.iter().any(|ask| line[..*at].ends_with(ask))) {
                steps += 1;
                assert!(line[..at].ends_with(&menu), "{file}: update-grub without the lock: {line}");
            }
        }
    }
    assert_eq!(steps, 2, "the install step and the removal each remake the menu");
    let makers = [("src/admin/boot_menu.rs", Some("let _held = lock()?;")), ("src/admin/swap.rs", Some("let _held = super::boot_menu::lock()?;")),
                  ("src/admin/chip_repair.rs", Some("let _held = boot_menu::lock()?;")),
                  ("src/installer/steps.rs", None)];
    let mut folders = vec![root().join("src")];
    let mut found = Vec::new();
    while let Some(folder) = folders.pop() {
        for path in std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().path()) {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_dir() {
                folders.push(path);
            } else if name.ends_with(".rs") && name != "tests.rs" && !name.ends_with("_tests.rs") {
                let source = std::fs::read_to_string(&path).unwrap();
                if source.contains("\"update-grub\"") || source.contains("remake()") {
                    found.push(path.strip_prefix(root()).unwrap().to_string_lossy().into_owned());
                }
            }
        }
    }
    found.sort();
    let mut listed: Vec<&str> = makers.iter().map(|(file, _)| *file).collect();
    listed.sort();
    assert_eq!(found, listed, "a file that makes the menu is not on the list, or one on it no longer does");
    for (file, lock) in makers {
        if let Some(lock) = lock {
            assert!(read(file).contains(lock), "{file} makes the menu without the helper's lock");
        }
    }
    let lock = read("src/admin/boot_menu.rs");
    let (dpkg, ours) = (lock.find("taken(&dpkg, ").expect("dpkg's lock"), lock.find("taken(&at(LOCK), ").expect("the boot menu's lock"));
    assert!(dpkg < ours, "dpkg's lock is taken first, as the units take them");
}

const QUIET_SET: &str = "trindle-quiet-range.conf";
const INPUT_PATHS: &str = "/usr/share/trindle/input-paths/";
const MIXER: &str = "/usr/share/alsa-card-profile/mixer";

fn said(text: &str) -> Vec<&str> {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(['#', ';'])).collect()
}

fn pipewires(rel: &str) -> Option<String> {
    let text = std::fs::read_to_string(format!("{MIXER}/{rel}")).ok();
    if text.is_none() {
        eprintln!("{MIXER}/{rel} is not here, so Trindle's copy of it was not compared");
    }
    text
}

#[test]
fn only_a_new_card_with_an_implausible_capture_range_is_held_and_marked() {
    let seen = said_of("system/udev/77-trindle-card-seen.rules");
    assert_eq!(seen, [r#"ACTION=="add|change", SUBSYSTEM=="sound", KERNEL=="card*", IMPORT{db}="SOUND_INITIALIZED", ENV{.TRINDLE_CARD_SEEN}="1""#]);
    let rules = said_of("system/udev/91-trindle-quiet-range.rules");
    assert_eq!(rules.len(), 2, "{rules:?}");
    assert_eq!(rules[0], r#"ENV{.TRINDLE_CARD_SEEN}=="1", IMPORT{db}="ACP_PROFILE_SET""#);
    for part in [r#"ENV{.TRINDLE_CARD_SEEN}!="1""#, r#"ACTION=="change""#, r#"SUBSYSTEMS=="usb""#, r#"ENV{ACP_PROFILE_SET}=="""#,
                 r#"PROGRAM="/usr/lib/trindle/libexec/trindle-mic-range %n""#] {
        assert!(rules[1].contains(part), "{part} is not in {}", rules[1]);
    }
    assert!(rules[1].ends_with(&format!(r#"ENV{{ACP_PROFILE_SET}}="{QUIET_SET}""#)), "{}", rules[1]);
}

fn said_of(rel: &str) -> Vec<String> {
    said(&read(rel)).into_iter().map(String::from).collect()
}

#[test]
fn the_marked_cards_profile_set_is_the_default_one_but_for_its_input_paths() {
    let ours = read(&format!("system/alsa/{QUIET_SET}"));
    for line in said(&ours).iter().filter(|l| l.starts_with("paths-input")) {
        for path in line.split_once('=').unwrap().1.split_whitespace() {
            let name = path.strip_prefix(INPUT_PATHS).unwrap_or_else(|| panic!("{path} is not one of ours"));
            read(&format!("system/alsa/input-paths/{name}.conf"));
        }
    }
    let Some(default) = pipewires("profile-sets/default.conf") else { return };
    assert_eq!(said(&ours.replace(INPUT_PATHS, "")), said(&default));
}

#[test]
fn a_changed_copy_of_pipewires_keeps_its_notices() {
    let paths = std::fs::read_dir(root().join("system/alsa/input-paths")).unwrap().flatten()
        .map(|e| format!("input-paths/{}", e.file_name().into_string().unwrap()));
    for name in paths.chain([QUIET_SET.to_string()]) {
        let ours = read(&format!("system/alsa/{name}"));
        assert!(ours.starts_with("# This file is part of PulseAudio.") && ours.contains("version 2.1 of the") && ours.contains("Changed by Trindle, 2"), "{name}");
    }
}

#[test]
fn no_input_path_of_a_marked_card_writes_a_level_to_the_hardware() {
    let mut seen = 0;
    for entry in std::fs::read_dir(root().join("system/alsa/input-paths")).unwrap().flatten() {
        let name = entry.file_name().into_string().unwrap();
        let ours = read(&format!("system/alsa/input-paths/{name}"));
        assert!(said(&ours).iter().all(|l| !l.starts_with("volume ") || *l == "volume = ignore"), "{name}");
        seen += 1;
        let Some(theirs) = pipewires(&format!("paths/{name}")) else { continue };
        let expected: Vec<&str> = said(&theirs).into_iter()
            .filter(|l| !(name == "analog-input-mic.conf" && l.starts_with("required-any")))
            .map(|l| if l.starts_with("volume ") || l.starts_with("volume=") { "volume = ignore" } else { l })
            .collect();
        assert_eq!(said(&ours), expected, "{name}");
    }
    assert_eq!(seen, 17);
}

#[test]
fn everything_for_a_marked_card_is_installed() {
    let files = read("tools/system-files.sh");
    for put in ["$prefix/libexec/trindle-mic-range\"", "/usr/lib/udev/rules.d/77-trindle-card-seen.rules\"",
                "/usr/lib/udev/rules.d/91-trindle-quiet-range.rules\"",
                "/usr/share/alsa-card-profile/mixer/profile-sets/trindle-quiet-range.conf\"",
                "for file in \"$here\"/system/alsa/input-paths/*; do", "$dest/usr/share/trindle/input-paths/${file##*/}\""] {
        assert!(files.contains(put), "{put} is not installed");
    }
    assert!(!root().join("system/wireplumber").exists() && !files.contains("system/wireplumber"), "a setting nothing needs");
}
