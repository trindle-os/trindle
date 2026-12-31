//! The helper's update of the system.

use super::{apt_run, auto_pins, run, Outcome, at, reading};
use super::packages::{installed_version, tidy};
use crate::toolkit::t;

pub(super) fn apt_upgrade() -> Outcome {
    apt_upgrade_keeping(None, &[])
}

pub(super) fn apt_upgrade_and(args: &[String]) -> Outcome {
    system_then_devices(apt_upgrade, args)
}

fn system_then_devices(system: impl FnOnce() -> Outcome, args: &[String]) -> Outcome {
    let ids = super::packages::devices(args)?;
    let done = system();
    if !ids.is_empty() {
        // Each device's outcome is said on its own line as it ends (`FIRMWARE_SAID`).
        let _ = super::packages::firmware_each(ids);
    }
    done
}

pub(super) fn no_questions() {
    #[cfg(not(test))]
    std::env::set_var("DEBIAN_FRONTEND", "noninteractive");
}

const TRINDLE: &str = "trindle";
pub(super) const APT_QUIET: [&str; 6] = ["-q", "-y", "-o", "Dpkg::Options::=--force-confdef", "-o", "Dpkg::Options::=--force-confold"];

pub(super) const KEEP_ALL: [&str; 2] = ["--no-install-recommends", "--no-remove"];

pub(super) fn apt_upgrade_debian() -> Outcome {
    apt_upgrade_debian_at(installed_version(TRINDLE))
}

fn apt_upgrade_debian_at(version: Option<String>) -> Outcome {
    apt_upgrade_debian_pinned(version, &[])
}

fn apt_upgrade_debian_pinned(version: Option<String>, pins: &[String]) -> Outcome {
    if version.is_none() {
        return Err(t!("admin-update-version-unknown").into());
    }
    apt_upgrade_keeping(version, pins)
}

fn headers_for_drivers(pins: &[String]) -> Outcome {
    let Some(headers) = headers_package(&reading(&["dpkg", "--print-architecture"])) else { return Ok(()) };
    if headers_wanted(installed_version("dkms"), installed_version(&headers)) {
        let mut argv = auto_pins::with_pins(pins, &APT_QUIET);
        argv.extend(["install", &headers]);
        apt_run(&argv)?;
    }
    Ok(())
}

fn headers_package(architecture: &str) -> Option<String> {
    let kind = architecture.trim();
    (!kind.is_empty() && kind.chars().all(|c| c.is_ascii_alphanumeric())).then(|| format!("linux-headers-{kind}"))
}

fn headers_wanted(dkms: Option<String>, headers: Option<String>) -> bool {
    dkms.is_some() && headers.is_none()
}

fn apt_upgrade_keeping(trindle_at: Option<String>, pins: &[String]) -> Outcome {
    use crate::common::filling::step_line;
    no_questions();
    println!("{}", step_line(1, 2, t!("admin-step-installing-updates")));
    let headers = headers_for_drivers(pins);
    let keep = trindle_at.map(|v| format!("{TRINDLE}={v}"));
    let mut argv = auto_pins::with_pins(pins, &APT_QUIET);
    argv.extend(["--with-new-pkgs", "upgrade"]);
    argv.extend(keep.as_deref());
    apt_run(&argv)?;
    let kept = kept_back(&argv, keep.is_some());
    tidy_after([headers, kept])
}

fn tidy_after(earlier: [Outcome; 2]) -> Outcome {
    use crate::common::filling::step_line;
    println!("{}", step_line(2, 2, t!("admin-step-tidying")));
    let back = super::flatpak_kept::put_back();
    let tidied = tidy();
    let driver = driver_off();
    let said: Vec<String> = earlier.into_iter().chain([back, tidied, driver]).filter_map(Result::err).collect();
    if said.is_empty() { Ok(()) } else { Err(said.join(" ")) }
}

const DRIVERS_FAILED: &str = crate::common::no_driver::wl::DKMS_FAILED;

fn driver_feature(driver: &str) -> Option<String> {
    if driver == crate::common::no_driver::wl::MODULE {
        return Some(t!("admin-driver-wifi").to_string());
    }
    driver.starts_with("v4l2loopback").then(|| t!("admin-driver-virtual-camera").to_string())
}

fn driver_off() -> Outcome {
    let text = std::fs::read_to_string(at(DRIVERS_FAILED)).unwrap_or_default();
    let names: Vec<&str> = text.lines().map(str::trim)
        .filter(|n| n.len() < 64 && n.starts_with(|c: char| c.is_ascii_alphanumeric()) && n.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.+".contains(&b))).collect();
    let known = reading(&["dkms", "status"]);
    let names: Vec<&str> = names.into_iter().filter(|n| *n == "dkms" || known.lines().any(|l| l.split(['/', ',', ':']).next().is_some_and(|d| d.trim() == *n))).collect();
    if names.is_empty() {
        return Ok(());
    }
    let mut said: Vec<String> = names.iter().map(|n| match driver_feature(n) {
        Some(feature) => t!("admin-driver-off-known", driver = *n, feature = feature).to_string(),
        None => t!("admin-driver-off", driver = *n).to_string(),
    }).collect();
    said.push(t!("admin-driver-off-rest").to_string());
    Err(said.join(" "))
}

fn kept_back(upgrade_args: &[&str], keeps_trindle: bool) -> Outcome {
    let said = reading;
    let mut left = kept_back_in(&said(&kept_back_words(upgrade_args)));
    if left.is_empty() {
        return Ok(());
    }
    let held = said(&["apt-mark", "showhold"]);
    left.retain(|p| !(held.split_whitespace().any(|h| h == p) || (keeps_trindle && p == TRINDLE)));
    if left.is_empty() { Ok(()) } else { Err(t!("admin-update-kept-back", list = crate::common::words_list::names(&left))) }
}

fn kept_back_words<'a>(upgrade_args: &[&'a str]) -> Vec<&'a str> {
    let mut argv = vec!["apt-get", "-s"];
    argv.extend(upgrade_args.iter().filter(|a| !a.starts_with("trindle=")));
    argv
}

pub fn kept_back_in(said: &str) -> Vec<String> {
    let mut lines = said.lines().skip_while(|l| !l.starts_with("The following packages have been kept back"));
    lines.next();
    lines.take_while(|l| l.starts_with(' ')).flat_map(|l| l.split_whitespace()).map(String::from)
        .filter(|n| n.bytes().all(|b| b.is_ascii_alphanumeric() || b"+-.:".contains(&b))).collect()
}

pub(super) fn apt_upgrade_trindle() -> Outcome {
    apt_upgrade_trindle_with(&[], &[])
}

fn apt_upgrade_trindle_with(pins: &[String], more: &[&str]) -> Outcome {
    use crate::common::filling::step_line;
    no_questions();
    println!("{}", step_line(1, 2, t!("admin-step-installing-trindle")));
    let mut argv = auto_pins::with_pins(pins, &APT_QUIET);
    argv.extend(["--only-upgrade", "--no-install-recommends"]);
    argv.extend(more);
    argv.extend(["install", TRINDLE]);
    apt_run(&argv)?;
    println!("{}", step_line(2, 2, t!("admin-step-tidying")));
    let back = super::flatpak_kept::put_back();
    tidy().and(back)
}

fn auto_update_allowed() -> bool {
    use crate::common::{auto_update, update_checks};
    !std::path::Path::new(&at(auto_update::APT_OFF)).exists() && !std::path::Path::new(&at(update_checks::APT_OFF)).exists()
}

const ARCHIVES: &str = "/var/cache/apt/archives";
const SUPPLIES: &str = "/sys/class/power_supply";

pub(super) fn auto_update_run() -> Outcome {
    if !auto_update_allowed() || !power_ok() {
        return Ok(());
    }
    let pins = auto_pins::pin()?;
    let args = pins.args();
    let repaired = repair_interrupted();
    let listed = super::packages::apt_refresh();
    let debian =apt_upgrade_debian_pinned(installed_version(TRINDLE), &args);
    no_questions();
    let mut argv = auto_pins::with_pins(&args, &APT_QUIET);
    argv.extend(["--only-upgrade", "--no-install-recommends", "--download-only", "install", TRINDLE]);
    let fetched = apt_run(&argv);
    let said: Vec<String> = [repaired, listed, debian, fetched].into_iter().filter_map(Result::err).collect();
    if said.is_empty() { Ok(()) } else { Err(said.join(" ")) }
}

fn repair_interrupted() -> Outcome {
    if reading(&["dpkg", "--audit"]).trim().is_empty() {
        return Ok(());
    }
    no_questions();
    run(&["dpkg", "--configure", "-a"], None)
}

pub(super) fn auto_update_end() -> Outcome {
    if !auto_update_allowed() || !power_ok() || !staged_trindle_is_newer() {
        return Ok(());
    }
    let pins = auto_pins::pin()?;
    apt_upgrade_trindle_with(&pins.args(), &["--no-download"])
}

fn power_ok() -> bool {
    use crate::common::{auto_update, charge};
    let root = at(SUPPLIES);
    auto_update::power_allows(charge::on_battery_in(&root), charge::percent_in(&root))
}

fn staged_trindle_is_newer() -> bool {
    let Some(installed) = installed_version(TRINDLE) else { return false };
    let Ok(dir) = std::fs::read_dir(at(ARCHIVES)) else { return false };
    dir.flatten().filter_map(|e| e.file_name().into_string().ok()).filter_map(|n| staged_version(&n))
        .any(|v| run(&["dpkg", "--compare-versions", &v, "gt", &installed], None).is_ok())
}

fn staged_version(file: &str) -> Option<String> {
    let version = file.strip_prefix("trindle_")?.strip_suffix(".deb")?.split('_').next()?.replace("%3a", ":");
    (!version.is_empty() && version.bytes().all(|b| b.is_ascii_alphanumeric() || b".+-~:".contains(&b))).then_some(version)
}

#[cfg(test)]
mod tests {
    use crate::admin::stand_in::StandIn;

    #[test]
    fn packages_apt_keeps_back_are_named_and_never_a_silent_success() {
        let said = "Reading package lists...\nThe following packages have been kept back:\n  firmware-amd-graphics firmware-misc-nonfree\n  linux-image-amd64 trindle\nThe following packages will be upgraded:\n  libfoo\n0 upgraded, 0 newly installed";
        assert_eq!(super::kept_back_in(said), ["firmware-amd-graphics", "firmware-misc-nonfree", "linux-image-amd64", "trindle"]);
        assert!(super::kept_back_in("0 upgraded, 0 newly installed").is_empty());
        let stand = StandIn::all_well("kept-back");
        stand.prints("apt-get -s -q -q", "");
        stand.prints("apt-get -s -q -y", said);
        stand.prints("apt-mark showhold", "firmware-misc-nonfree\n");
        let err = super::apt_upgrade_debian_at(Some("1.0".into())).unwrap_err();
        assert_eq!(err, crate::toolkit::t!("admin-update-kept-back", list = "firmware-amd-graphics, linux-image-amd64"));
        assert!(stand.ran().iter().any(|c| c.contains("NeverAutoRemove")), "the tidy-up still runs");
        assert!(crate::common::help_pages::classify(&err).is_some(), "the words open their own help");
    }

    #[test]
    fn the_kernel_headers_come_with_the_first_update_after_a_driver_is_built_by_dkms() {
        let v = || Some("1".to_string());
        assert!(super::headers_wanted(v(), None));
        assert!(!super::headers_wanted(None, None), "no driver to build, no headers");
        assert!(!super::headers_wanted(v(), v()), "already there");
    }

    #[test]
    fn the_headers_package_is_named_for_this_computers_kind() {
        assert_eq!(super::headers_package("arm64\n").as_deref(), Some("linux-headers-arm64"));
        assert_eq!(super::headers_package("amd64").as_deref(), Some("linux-headers-amd64"));
        assert_eq!(super::headers_package(""), None);
        assert_eq!(super::headers_package("a b; rm"), None);
    }

    #[test]
    fn the_update_installs_the_headers_only_for_a_driver_and_goes_on_without_them() {
        let installs = |s: &StandIn| s.ran().iter().filter(|c| c.contains("install linux-headers-amd64")).count();
        let quiet = "0 upgraded, 0 newly installed, 0 to remove and 0 not upgraded.\n";
        let s = StandIn::all_well("headers-wanted");
        s.prints("dpkg --print-architecture", "amd64\n");
        s.prints("dpkg-query -W dkms", "ii \t1:3.0");
        s.prints("apt-get -s", quiet);
        assert_eq!(super::apt_upgrade(), Ok(()));
        assert_eq!(installs(&s), 1, "{:?}", s.ran());
        drop(s);
        let s = StandIn::all_well("headers-not-wanted");
        s.prints("dpkg --print-architecture", "amd64\n");
        s.prints("dpkg-query -W dkms", "ii \t1:3.0");
        s.prints("dpkg-query -W linux-headers-amd64", "ii \t6.12");
        s.prints("apt-get -s", quiet);
        assert_eq!(super::apt_upgrade(), Ok(()));
        assert_eq!(installs(&s), 0, "they were there already");
        drop(s);
        let s = StandIn::all_well("headers-no-driver");
        s.prints("dpkg --print-architecture", "amd64\n");
        s.prints("apt-get -s", quiet);
        assert_eq!(super::apt_upgrade(), Ok(()));
        assert_eq!(installs(&s), 0, "no driver, no headers");
        drop(s);
        let s = StandIn::new("headers-fail", |argv| {
            if argv.contains(&"linux-headers-amd64") { Err("E: Unable to locate package linux-headers-amd64".into()) } else { Ok(()) }
        });
        s.prints("dpkg --print-architecture", "amd64\n");
        s.prints("dpkg-query -W dkms", "ii \t1:3.0");
        s.prints("apt-get -s", quiet);
        let err = super::apt_upgrade().unwrap_err();
        assert!(err.contains("linux-headers-amd64"), "{err}");
        assert!(s.ran().iter().any(|c| c.contains("upgrade")), "the upgrade went on: {:?}", s.ran());
        assert!(s.ran().iter().any(|c| c.contains("NeverAutoRemove")), "{:?}", s.ran());
    }

    #[test]
    fn a_tidy_up_that_fails_does_not_hide_the_other_news() {
        let s = StandIn::new("tidy-fails", |argv| {
            if argv.contains(&"autoremove") && !argv.contains(&"-s") { Err("E: the tidy-up broke".into()) } else { Ok(()) }
        });
        s.write(super::DRIVERS_FAILED, b"v4l2loopback\n");
        s.prints("dkms status", "v4l2loopback/0.15.0, 7.2.9, x86_64: built\n");
        s.prints("apt-get -s", "The following packages have been kept back:\n  firmware-misc-nonfree\n0 upgraded");
        let err = super::apt_upgrade().unwrap_err();
        assert!(err.contains("the tidy-up broke"), "{err}");
        assert!(err.contains("v4l2loopback") && err.contains("firmware-misc-nonfree"), "the other news was dropped: {err}");
    }

    #[test]
    fn an_update_that_keeps_nothing_back_is_quiet() {
        let stand = StandIn::all_well("kept-back-none");
        stand.prints("apt-get -s", "0 upgraded, 0 newly installed, 0 to remove and 0 not upgraded.\n");
        assert_eq!(super::apt_upgrade(), Ok(()));
    }

    #[test]
    fn a_driver_that_will_not_build_never_stops_the_update_and_is_named_with_its_feature() {
        let stand = StandIn::all_well("dkms-off");
        stand.write(super::DRIVERS_FAILED, b"v4l2loopback\nnvidia-current\nbroadcom-sta\n--bad\ngone-since\n");
        stand.prints("dkms status", "v4l2loopback/0.15.0, 7.2.9, x86_64: built\nnvidia-current/1, 7.2.9, x86_64: built\nbroadcom-sta/6.30.223.271, 7.2.9, x86_64: built\n");
        stand.prints("apt-get -s", "0 upgraded, 0 newly installed, 0 to remove and 0 not upgraded.\n");
        let err = super::apt_upgrade().unwrap_err();
        assert!(err.contains("virtual camera") && err.contains("v4l2loopback") && err.contains("nvidia-current"), "{err}");
        assert!(err.contains("The Wi-Fi is off") && err.contains("broadcom-sta"), "{err}");
        assert!(!err.contains("--bad"), "{err}");
        assert!(!err.contains("gone-since"), "a driver DKMS no longer has is not one that would not build: {err}");
        assert!(stand.ran().iter().any(|c| c.contains("NeverAutoRemove")), "the tidy-up and the rest still ran");
        assert!(crate::common::help_pages::classify(&err).is_some(), "the words open their own help");
        stand.write(super::DRIVERS_FAILED, b"");
        assert_eq!(super::apt_upgrade(), Ok(()));
    }

    #[test]
    fn debians_updates_alone_are_not_begun_without_knowing_trindles_version() {
        let s = StandIn::all_well("debian");
        let said = super::apt_upgrade_debian_at(None).unwrap_err();
        assert!(said.starts_with("Nothing was updated"), "{said}");
        assert!(s.ran().is_empty(), "apt was run though Trindle could not be held back");
        assert!(super::apt_upgrade_debian_at(Some("1.0".into())).is_ok());
        assert!(s.ran()[0].ends_with("--with-new-pkgs upgrade trindle=1.0"), "{:?}", s.ran());
    }

    const POLICY: &str = "Package files:\n 500 https://third.example/apt stable/main amd64 Packages\n     release o=Third Party,a=stable\n     origin third.example\n 500 http://deb.debian.org/debian trixie/main amd64 Packages\n     release o=Debian,a=stable\n     origin deb.debian.org\n";

    fn on_with_sources(tag: &str) -> StandIn {
        let on = StandIn::all_well(tag);
        on.prints("dpkg-query -W trindle", "ii \t1.0");
        on.prints("apt-cache policy", POLICY);
        on.write("/etc/apt/sources.list.d/debian.sources", b"Types: deb\nURIs: http://deb.debian.org/debian\nSuites: trixie\n");
        on.prints("apt-get -s", "0 upgraded, 0 newly installed, 0 to remove and 0 not upgraded.\n");
        on
    }

    #[test]
    fn install_all_is_one_step_the_system_then_every_device() {
        use std::cell::Cell;
        let s = StandIn::all_well("system-then-devices");
        let (a, b) = ("a".repeat(40), "b".repeat(40));
        let system = Cell::new(0);
        let failed = || { system.set(system.get() + 1); Err::<(), String>("held".into()) };
        assert_eq!(super::system_then_devices(failed, &[a.clone(), b.clone()]), Err("held".into()));
        assert_eq!(system.get(), 1);
        assert_eq!(s.ran().iter().filter(|c| c.starts_with("fwupdmgr update")).count(), 2, "{:?}", s.ran());
        assert!(super::system_then_devices(|| { system.set(9); Ok(()) }, &["nope".into()]).is_err());
        assert_eq!(system.get(), 1, "nothing went in");
    }

    #[test]
    fn the_systems_auto_update_runs_only_when_on_and_never_installs_trindle_or_firmware() {
        use crate::common::{auto_update, update_checks};
        let on = on_with_sources("auto-on");
        assert_eq!(super::auto_update_run(), Ok(()));
        let ran = on.ran();
        let fetched = ran.iter().position(|c| c.starts_with("apt-get") && c.ends_with(" update")).unwrap_or_else(|| panic!("the lists are fetched first: {ran:?}"));
        let upgraded = ran.iter().position(|c| c.contains("upgrade trindle=1.0")).unwrap_or_else(|| panic!("Debian's, with Trindle held: {ran:?}"));
        assert!(fetched < upgraded, "{ran:?}");
        assert!(include_str!("../../system/systemd/trindle-auto-update.timer").contains("OnBootSec="), "a new install checks soon after its first start, not at the next 4:00");
        assert!(ran.iter().any(|c| c.contains("--download-only") && c.ends_with("install trindle")), "Trindle's is only fetched: {ran:?}");
        assert!(!ran.iter().any(|c| c.contains("fwupd") || c.contains("firmware-update") || c.contains("pkexec")), "{ran:?}");
        drop(on);
        for marker in [auto_update::APT_OFF, update_checks::APT_OFF] {
            let off = StandIn::all_well("auto-off");
            off.write(marker, b"//\n");
            assert_eq!(super::auto_update_run(), Ok(()));
            assert_eq!(super::auto_update_end(), Ok(()));
            assert!(off.ran().is_empty(), "{marker}: switched off, nothing runs: {:?}", off.ran());
        }
        let code = crate::common::source::code(include_str!("updates.rs"));
        let code = code.split_once("pub(super) fn auto_update_run").unwrap().1.split_once("#[cfg(test)]").unwrap().0;
        for never in ["pkexec", "polkit", "fwupd", "firmware"] {
            assert!(!code.contains(never), "Auto update has no {never}");
        }
    }

    #[test]
    fn the_daily_run_never_takes_a_program_away_or_restarts_anything() {
        let on = on_with_sources("auto-never-away");
        assert_eq!(super::auto_update_run(), Ok(()));
        let ran = on.ran();
        assert!(ran.iter().any(|c| c.contains("--with-new-pkgs upgrade")), "{ran:?}");
        let root = on.path("/").to_string_lossy().into_owned();
        for c in ran.iter().filter(|c| c.starts_with("apt-get") || c.starts_with("dpkg ") || c.starts_with("apt-mark")).map(|c| c.replace(root.trim_end_matches('/'), "")) {
            for never in ["full-upgrade", "dist-upgrade", "purge", "apt-get remove", " remove ", "reboot", "shutdown", "poweroff",
                          "systemctl", "needrestart", "ki\u{6c}l", "restart"] {
                assert!(!c.contains(never), "{never} in {c}");
            }
            if c.contains("autoremove") {
                assert!(c.contains("NeverAutoRemove"), "a clearing out that spares nothing: {c}");
            }
        }
    }

    #[test]
    fn every_unattended_apt_step_carries_the_pins_and_none_runs_without_them() {
        let on = on_with_sources("auto-pins");
        on.prints("dpkg --print-architecture", "amd64\n");
        on.prints("dpkg-query -W dkms", "ii \t1:3.0");
        assert_eq!(super::auto_update_run(), Ok(()));
        let installs: Vec<String> = on.ran().into_iter().filter(|c| c.starts_with("apt-get") && (c.contains(" upgrade") || c.contains(" install"))).collect();
        assert!(installs.len() >= 3, "the headers, the upgrade and the fetch: {installs:?}");
        for c in &installs {
            assert!(c.contains("Dir::Etc::Preferences="), "{c}");
        }
        let pins = std::fs::read_to_string(on.path("/run/trindle-auto-update.pref")).err();
        assert!(pins.is_some(), "the pins are removed when the run ends");
        drop(on);
        let blind = StandIn::all_well("auto-blind");
        blind.prints("dpkg-query -W trindle", "ii \t1.0");
        let said = super::auto_update_run().unwrap_err();
        assert_eq!(said, crate::toolkit::t!("admin-update-sources-unknown").to_string());
        assert!(!blind.ran().iter().any(|c| c.starts_with("apt-get")), "{:?}", blind.ran());
        let manual = StandIn::all_well("manual");
        manual.prints("dpkg-query -W trindle", "ii \t1.0");
        manual.prints("apt-get -s", "0 upgraded, 0 newly installed, 0 to remove and 0 not upgraded.\n");
        assert_eq!(super::apt_upgrade_debian(), Ok(()));
        assert!(!manual.ran().iter().any(|c| c.contains("Dir::Etc::Preferences")), "{:?}", manual.ran());
    }

    #[test]
    fn the_next_run_finishes_an_install_that_was_stopped_part_way() {
        let stopped = on_with_sources("auto-audit");
        stopped.prints("dpkg --audit", "The following packages are only half configured:\n trindle\n");
        assert_eq!(super::auto_update_run(), Ok(()));
        let ran = stopped.ran();
        let configure = ran.iter().position(|c| c == "dpkg --configure -a").unwrap_or_else(|| panic!("{ran:?}"));
        let first_apt = ran.iter().position(|c| c.starts_with("apt-get")).unwrap();
        assert!(configure < first_apt, "before any apt step: {ran:?}");
        drop(stopped);
        let whole = on_with_sources("auto-audit-clean");
        assert_eq!(super::auto_update_run(), Ok(()));
        assert!(!whole.ran().iter().any(|c| c == "dpkg --configure -a"), "nothing to finish, nothing run: {:?}", whole.ran());
        drop(whole);
        let unit = include_str!("../../system/systemd/trindle-auto-update-end.service");
        assert!(unit.lines().any(|l| l == "TimeoutStartSec=5min"));
        assert!(unit.contains("dpkg --configure -a"), "the unit says what a stop leaves behind");
    }

    #[test]
    fn trindles_update_is_fetched_though_debians_failed_and_both_are_said() {
        let s = StandIn::failing("auto-both", "apt-get -o Dir::Etc::Preferences=", "x");
        s.prints("dpkg-query -W trindle", "ii \t1.0");
        s.prints("apt-cache policy", POLICY);
        s.write("/etc/apt/sources.list.d/debian.sources", b"Types: deb\nURIs: http://deb.debian.org/debian\n");
        let said = super::auto_update_run().unwrap_err();
        assert!(said.contains("x x"), "both are said: {said}");
        let ran = s.ran();
        assert!(ran.iter().any(|c| c.contains("upgrade trindle=1.0")), "{ran:?}");
        assert!(ran.iter().any(|c| c.contains("--download-only") && c.ends_with("install trindle")), "the fetch ran after the failure: {ran:?}");
    }

    fn stage(s: &StandIn, name: &str) {
        s.write(&format!("/var/cache/apt/archives/{name}"), b"deb");
    }

    #[test]
    fn trindles_own_update_goes_in_from_what_was_fetched_and_never_fetches() {
        let none = on_with_sources("auto-end-none");
        assert_eq!(super::auto_update_end(), Ok(()));
        assert!(none.ran().is_empty(), "nothing fetched, nothing done: {:?}", none.ran());
        drop(none);
        let on = on_with_sources("auto-end");
        stage(&on, "trindle_1.1-1_amd64.deb");
        assert_eq!(super::auto_update_end(), Ok(()));
        let ran = on.ran();
        let install = ran.iter().find(|c| c.ends_with("install trindle")).unwrap_or_else(|| panic!("{ran:?}"));
        assert!(install.contains("--no-download") && install.contains("--only-upgrade") && !install.contains("--download-only"), "{install}");
        assert!(install.contains("Dir::Etc::Preferences="), "{install}");
        assert!(ran.iter().any(|c| c.starts_with("dpkg --compare-versions 1.1-1 gt 1.0")), "{ran:?}");
        drop(on);
        let old = StandIn::failing("auto-end-old", "dpkg --compare-versions", "not newer");
        old.prints("dpkg-query -W trindle", "ii \t1.0");
        stage(&old, "trindle_0.9-1_amd64.deb");
        assert_eq!(super::auto_update_end(), Ok(()));
        assert!(!old.ran().iter().any(|c| c.starts_with("apt-get")), "{:?}", old.ran());
        assert_eq!(super::staged_version("trindle_1%3a2.0~b1-1_amd64.deb").as_deref(), Some("1:2.0~b1-1"));
        assert_eq!(super::staged_version("trindle-welcome_1.0_all.deb"), None);
        assert_eq!(super::staged_version("trindle_$(x)_amd64.deb"), None);
    }

    #[test]
    fn the_install_is_a_boot_unit_before_the_login_screen_and_not_a_shutdown_step() {
        let unit = include_str!("../../system/systemd/trindle-auto-update-end.service").lines().filter(|l| !l.starts_with('#')).collect::<Vec<_>>().join("\n");
        let line = |key: &str| unit.lines().find_map(|l| l.strip_prefix(key)).unwrap_or_else(|| panic!("{key}")).to_string();
        assert_eq!(line("Before="), "greetd.service");
        assert_eq!(line("Type="), "oneshot");
        assert!(unit.contains("ExecStart=/usr/lib/trindle/libexec/trindle-admin auto-update-end"));
        assert!(!unit.contains("ExecStop") && !unit.contains("RemainAfterExit"), "nothing happens as the computer goes off");
        assert!(!unit.contains("network") && !unit.contains("Wants=") && !unit.contains("Requires="), "no network is waited for");
        assert!(unit.contains("ConditionPathExistsGlob=/var/cache/apt/archives/trindle_*.deb"), "nothing runs unless something was fetched");
        assert!(line("TimeoutStartSec=").ends_with("min"), "a stuck install never holds the login screen for ever");
        assert!(unit.contains("WantedBy=multi-user.target"));
        let postinst = include_str!("../../tools/deb/postinst");
        assert!(!postinst.contains("start trindle-auto-update-end"), "the install of a package never starts the install unit inside itself");
    }

    #[test]
    fn the_package_scripts_never_wait_on_a_job_while_the_install_is_part_of_the_boot() {
        let unit = include_str!("../../system/systemd/trindle-auto-update-end.service");
        assert!(unit.lines().any(|l| l == "Environment=TRINDLE_BOOT_INSTALL=1"), "the unit tells the scripts");
        for (name, script) in [("postinst", include_str!("../../tools/deb/postinst")), ("prerm", include_str!("../../tools/deb/prerm"))] {
            let (before, after) = script.split_once("systemctl() {").unwrap_or_else(|| panic!("{name} has no wrapper"));
            assert!(before.contains("TRINDLE_BOOT_INSTALL") && before.contains("is-system-running") && before.contains("= starting"), "{name}: both ways to know");
            assert!(!before.lines().any(|l| !l.trim_start().starts_with('#') && l.contains("systemctl ") && !l.contains("is-system-running")), "{name}: no systemctl before the wrapper");
            for word in ["start", "restart", "try-restart", "reload", "stop"] {
                assert!(after.contains(word), "{name}: {word} is queued");
            }
            assert!(after.contains("command systemctl --no-block \"$verb\""));
            assert!(!script.contains("--now") && !script.contains("invoke-rc.d") && !script.contains("deb-systemd-invoke") && !script.contains("systemd-run"), "{name}: nothing else waits on a job");
        }
        let dir = std::env::temp_dir().join(format!("trindle-boot-snippet-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fake = dir.join("systemctl");
        crate::common::test_tmp::write_program(&fake, "#!/bin/sh\necho \"$*\" >> \"$LOG\"\n");
        let wrapper = {
            let post = include_str!("../../tools/deb/postinst");
            let start = post.find("if [ -n \"$TRINDLE_BOOT_INSTALL\" ]").unwrap();
            post[start..post.find("\nfi\n").unwrap() + 4].to_string()
        };
        let run = |boot: Option<&str>| {
            let log = dir.join("log");
            let _ = std::fs::remove_file(&log);
            let script = format!("{wrapper}\nsystemctl start a\nsystemctl restart b c\nsystemctl stop d\nsystemctl enable e\nsystemctl daemon-reload\nsystemctl try-restart f\n");
            let mut cmd = crate::common::test_script::text(&dir, &script).env("PATH", &dir).env("LOG", &log);
            if let Some(v) = boot {
                cmd = cmd.env("TRINDLE_BOOT_INSTALL", v);
            }
            assert!(cmd.output().status.success());
            std::fs::read_to_string(&log).unwrap_or_default()
        };
        let queued = run(Some("1"));
        assert_eq!(queued, "--no-block start a\n--no-block restart b c\n--no-block stop d\nenable e\ndaemon-reload\n--no-block try-restart f\n");
        let plain = run(None);
        assert!(plain.starts_with("is-system-running\nstart a\nrestart b c\n"), "outside a boot nothing changes: {plain}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn both_steps_open_the_system_and_the_install_waits_for_mains_or_a_full_enough_battery() {
        for verb in ["auto-update-run", "auto-update-end"] {
            assert!(super::super::read_only::CHANGES.contains(&verb), "{verb}");
        }
        let on = on_with_sources("auto-battery");
        stage(&on, "trindle_1.1-1_amd64.deb");
        for (capacity, ac, runs) in [("30", "0", false), ("80", "0", true), ("30", "1", true)] {
            on.write("/sys/class/power_supply/BAT0/type", b"Battery\n");
            on.write("/sys/class/power_supply/BAT0/capacity", format!("{capacity}\n").as_bytes());
            on.write("/sys/class/power_supply/AC/type", b"Mains\n");
            on.write("/sys/class/power_supply/AC/online", format!("{ac}\n").as_bytes());
            let before = on.ran().len();
            assert_eq!(super::auto_update_end(), Ok(()));
            assert_eq!(on.ran().len() > before, runs, "{capacity}% on mains {ac}: {:?}", on.ran());
            let before = on.ran().len();
            assert_eq!(super::auto_update_run(), Ok(()));
            assert_eq!(on.ran().len() > before, runs, "the daily run follows the same rule");
        }
    }
}
