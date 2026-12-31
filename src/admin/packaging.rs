//! Tests of the package's own files.

#[cfg(test)]
mod tests {
    #[test]
    fn the_system_names_itself_trindle_based_on_debian_and_apt_still_sees_debian() {
        let field = |k: &str| include_str!("../../system/identity/os-release").lines()
            .find_map(|l| l.strip_prefix(k)?.strip_prefix('=')).map(|v| v.trim_matches('"').to_string()).unwrap_or_default();
        assert_eq!((field("NAME"), field("ID"), field("ID_LIKE"), field("VERSION_CODENAME")), ("Trindle".into(), "trindle".into(), "debian".into(), "trixie".into()));
        assert!(field("PRETTY_NAME").starts_with("Trindle @VERSION@ (based on Debian") && field("VERSION_ID") == "@VERSION@");
        assert!(field("HOME_URL").contains("trindle.org") && field("BUG_REPORT_URL").contains("trindle"));
        assert!(include_str!("../../system/identity/issue").starts_with("Trindle \\n \\l"));
        assert_eq!(include_str!("../../system/identity/issue.net").trim(), "Trindle");
        let (pre, rm, files) = (include_str!("../../tools/deb/preinst"), include_str!("../../tools/deb/postrm"), include_str!("../../tools/system-files.sh"));
        assert!(!include_str!("../../tools/deb/prerm").contains("/etc/issue"), "the divert comes off after our copies are removed, never before");
        for f in ["/usr/lib/os-release", "/etc/issue", "/etc/issue.net"] {
            assert!(pre.contains(&format!("--divert {f}.distrib {f}")) && rm.contains(f), "{f} is diverted and given back");
        }
        assert!(files.contains("$dest/usr/lib/os-release") && files.contains("$dest/etc/issue.net"));
        assert!(pre.contains("\"$id\" != trindle"), "an installed Trindle is not warned about");
        for apt in ["system/apt/trindle.sources", "system/apt/trindle-backports.sources", "system/apt/contrib-sources"] {
            let text = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(apt)).unwrap();
            assert!(!text.contains("ID=trindle") && !text.contains("os-release"), "{apt} never reads the system's ID");
        }
    }

    #[test]
    fn debians_contrib_section_is_added_only_for_the_suites_the_computer_lacks() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let script = root.join("system/apt/contrib-sources");
        let made = |apt: Option<&str>| -> Option<String> {
            static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let n = RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!("trindle-contrib-{}-{n}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            let bin = dir.join("bin");
            std::fs::create_dir_all(&bin).unwrap();
            let fake = match apt {
                Some(lines) => format!("#!/bin/sh\nprintf '%s' '{lines}'\n"),
                None => "#!/bin/sh\nexit 100\n".into(),
            };
            crate::common::test_tmp::write_program(bin.join("apt-get"), fake);
            let out = dir.join("trindle-contrib.sources");
            std::fs::write(&out, "old").unwrap();
            let ran = crate::common::test_script::file(&dir, &script).arg(&out).stubs(&bin).env("LC_ALL", "C").output();
            assert!(ran.status.success());
            assert!(!dir.join("trindle-contrib.sources.new").exists());
            let text = std::fs::read_to_string(&out).ok();
            let _ = std::fs::remove_dir_all(&dir);
            text
        };
        const DEBIAN: &str = "http://deb.debian.org/debian";
        const SECURITY: &str = "http://security.debian.org/debian-security";
        let all = format!("{DEBIAN} trixie main Packages\n{DEBIAN} trixie contrib Packages\nhttps://ftp.uk.debian.org/debian trixie-updates contrib Packages\n{SECURITY} trixie-security contrib Packages\n");
        assert_eq!(made(Some(&all)), None, "all there: no file, and the old one goes");
        let some = made(Some(&format!("{DEBIAN} trixie main Packages\n{DEBIAN} trixie contrib Packages\n{DEBIAN} trixie-updates contrib Sources\n{SECURITY} trixie-security main Packages\n"))).unwrap();
        assert!(some.contains("Suites: trixie-updates\n") && some.contains("Suites: trixie-security\n") && !some.contains("Suites: trixie "));
        let others = made(Some(&format!("{DEBIAN} trixie main Packages\nhttps://apt.example.com/debian trixie contrib Packages\nhttp://debian.org.example.com/debian trixie-updates contrib Packages\nhttp://example.com/debian-security trixie-security contrib Packages\n"))).unwrap();
        assert!(others.contains("Suites: trixie trixie-updates\n") && others.contains("Suites: trixie-security\n"), "{others}");
        for text in [made(Some("")).unwrap(), made(None).unwrap()] {
            assert!(text.contains("Suites: trixie trixie-updates\n") && text.contains("Suites: trixie-security\n"), "{text}");
            for stanza in text.split("\n\n") {
                let components: Vec<&str> = stanza.lines().filter(|l| l.starts_with("Components:")).collect();
                assert_eq!(components, ["Components: contrib"], "only contrib, so a computer that has non-free is not told twice");
                assert!(stanza.contains("Signed-By: /usr/share/keyrings/debian-archive-keyring.pgp") && stanza.contains("debian.org/debian"));
            }
            assert_eq!(text.matches("Types: deb\n").count(), 2, "Debian and its security updates");
        }
        assert!(include_str!("../../system/apt/contrib-sources").contains("--format '$(SITE) $(RELEASE) $(COMPONENT) $(IDENTIFIER)'"));
        assert!(include_str!("../../tools/system-files.sh").contains("system/apt/contrib-sources\" \"$dest/usr/lib/trindle/contrib-sources"));
        assert!(include_str!("../../tools/deb/postinst").contains("/usr/lib/trindle/contrib-sources ||"));
        assert!(include_str!("../../tools/deb/postrm").contains("rm -f /etc/apt/sources.list.d/trindle-contrib.sources"));
    }

    #[test]
    fn the_kernel_hooks_run_debians_and_never_fail_and_the_package_diverts_them() {
        let (pre, post, rm) = (include_str!("../../tools/deb/preinst"), include_str!("../../tools/deb/postinst"), include_str!("../../tools/deb/prerm"));
        assert!(include_str!("../../tools/system-files.sh").contains("system/kernel/dkms-hook"));
        assert!(rm.contains("dpkg-divert --package trindle --quiet --remove --rename \"$hook\""));
        for place in ["postinst.d", "header_postinst.d"] {
            let hook = format!("/etc/kernel/{place}/dkms");
            assert!(pre.contains(&format!("--divert {hook}.distrib {hook} ||")), "{hook}");
            assert!(rm.contains(&hook) && post.contains(&format!("/etc/kernel/{place}")), "{hook}");
            the_hook_never_fails(place);
        }
    }

    fn the_hook_never_fails(place: &str) {
        let dir = std::env::temp_dir().join(format!("trindle-dkms-hook-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["postinst.d", "header_postinst.d", "state"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        let (at, state) = (dir.join(place), dir.join("state/dkms-failed"));
        let mut script = include_str!("../../system/kernel/dkms-hook").to_string();
        for (from, to) in [
            ("/etc/kernel", dir.to_str().unwrap()),
            ("/var/lib/trindle", dir.join("state").to_str().unwrap()),
            ("dkms status -k \"$1\"", "printf 'v4l2loopback/0.15.0, 7.2.9, x86_64: built\nother/1, 7.2.9, x86_64: installed\n'"),
        ] {
            assert!(script.contains(from), "the hook no longer has {from}: the test would run its real paths");
            script = script.replace(from, to);
        }
        crate::common::test_tmp::write_program(at.join("dkms"), script);
        let ends_well = || crate::common::test_script::file(&dir, &at.join("dkms")).arg("7.2.9").output().status.success();
        crate::common::test_tmp::write_program(at.join("dkms.distrib"), "#!/bin/sh\nexit 11\n");
        assert!(ends_well(), "a driver that will not build must not fail the update");
        assert_eq!(std::fs::read_to_string(&state).unwrap().trim(), "v4l2loopback");
        crate::common::test_tmp::write_program(at.join("dkms.distrib"), "#!/bin/sh\nexit 0\n");
        assert!(ends_well() && !state.exists(), "cleared once all the drivers build");
        std::fs::write(&state, "v4l2loopback\n").unwrap();
        std::fs::remove_file(at.join("dkms.distrib")).unwrap();
        assert!(ends_well() && !state.exists(), "an old failure outlived the hook it came from");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn login_screen_step(dir: &std::path::Path, link_to: &std::path::Path) -> (Vec<String>, String) {
        let postinst = include_str!("../../tools/deb/postinst");
        let lines: Vec<&str> = postinst.lines().collect();
        let at = lines.iter().position(|l| l.contains("/etc/systemd/system/display-manager.service")).expect("a login-screen step");
        let start = (0..at).rev().find(|&i| lines[i] == "if [ -d /run/systemd/system ]; then").expect("its systemd check");
        let end = (at..lines.len()).find(|&i| lines[i] == "fi").expect("its end");
        let log = dir.join("calls");
        let dm = dir.join("display-manager.service");
        for old in [&log, &dm] {
            let _ = std::fs::remove_file(old);
        }
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::create_dir_all(dir.join("run")).unwrap();
        for tool in ["systemctl", "deb-systemd-invoke", "invoke-rc.d", "service", "loginctl", "pkill", "kill"] {
            let f = bin.join(tool);
            crate::common::test_tmp::write_program(&f, format!("#!/bin/sh\necho \"{tool} $*\" >> '{}'\n", log.display()));
        }
        std::os::unix::fs::symlink(link_to, &dm).unwrap();
        let mut script = lines[start..=end].join("\n");
        for (from, to) in [("/etc/systemd/system/display-manager.service", dm.display().to_string()), ("/run/systemd/system", dir.join("run").display().to_string())] {
            script = script.replace(from, &to);
        }
        assert!(!script.contains("/etc/systemd") && !script.contains("/run/systemd"), "a real path is left in the step under test");
        let out = crate::common::test_script::text(dir, &format!("set -e\n{script}")).stubs(&bin).output();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let calls = std::fs::read_to_string(&log).unwrap_or_default().lines().map(String::from).collect();
        (calls, String::from_utf8_lossy(&out.stderr).into_owned())
    }

    #[test]
    fn another_login_screen_is_switched_for_the_next_start_and_never_stopped() {
        let dir = std::env::temp_dir().join(format!("trindle-dm-switch-{}", std::process::id()));
        let unit = dir.join("lightdm.service");
        std::fs::create_dir_all(&dir).unwrap();
        let (calls, said) = login_screen_step(&dir, &unit);
        assert_eq!(calls, ["systemctl enable greetd.service"]);
        assert!(said.is_empty() && !dir.join("display-manager.service").exists(), "{said}");
        std::fs::write(&unit, "").unwrap();
        let (calls, said) = login_screen_step(&dir, &unit);
        assert!(!calls.iter().any(|c| ["stop", "restart", "kill", "isolate", "terminate"].iter().any(|w| c.contains(w))), "a running login screen was stopped: {calls:?}");
        assert!(calls.contains(&"systemctl disable lightdm.service".to_string()), "{calls:?}");
        assert!(calls.contains(&"systemctl enable greetd.service".to_string()), "{calls:?}");
        assert!(said.contains("trindle: lightdm.service keeps running until the computer restarts"), "the person is not told: {said}");
        let greetd = dir.join("greetd.service");
        std::fs::write(&greetd, "").unwrap();
        let (calls, said) = login_screen_step(&dir, &greetd);
        assert_eq!(calls, ["systemctl enable greetd.service"]);
        assert!(said.is_empty(), "{said}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_package_scripts_stop_and_restart_only_trindles_own_services() {
        for (name, text) in [
            ("preinst", include_str!("../../tools/deb/preinst")),
            ("postinst", include_str!("../../tools/deb/postinst")),
            ("prerm", include_str!("../../tools/deb/prerm")),
            ("postrm", include_str!("../../tools/deb/postrm")),
        ] {
            for line in text.lines().map(str::trim).filter(|l| !l.starts_with('#')) {
                let words: Vec<&str> = line.split_whitespace().collect();
                for (i, w) in words.iter().enumerate() {
                    if !["systemctl", "deb-systemd-invoke", "invoke-rc.d", "service"].contains(w) {
                        continue;
                    }
                    let Some(verb) = words.get(i + 1) else { continue };
                    if ["stop", "restart", "try-restart", "reload-or-restart", "kill", "isolate"].contains(verb) {
                        let unit = words.get(i + 2).copied().unwrap_or("");
                        let masked_timer = *verb == "stop" && unit.ends_with(".timer") && text.contains(&format!("systemctl mask {unit}"));
                        assert!(unit.starts_with("trindle-") || unit == "systemd-journald" || masked_timer, "{name} stops or restarts {unit}: {line}");
                    }
                }
            }
        }
    }
}
