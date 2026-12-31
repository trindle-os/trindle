//! The steps run whole against a made-up computer.

use std::cell::RefCell;
use std::rc::Rc;

use super::super::stand_in::StandIn;
use super::*;
use crate::common::driver::look::{DIVERTS, LIST};

const STATUS: &str = "/var/lib/dpkg/status";
const NAME: &str = "printer-x";
const PLACE: &str = "home/someone/printer-x.deb";
const BASE: &str = "Package: trindle\nStatus: install ok installed\nDepends: wm\n\nPackage: wm\nStatus: install ok installed\n";
const POLICY: &str = " 500 http://deb.debian.org/debian trixie/main amd64 Packages\n     release v=13,o=Debian,a=stable\n";
const SIM: &str = "Inst dkms (3 Debian:13/stable [all])\nInst printer-x (2.1 local-deb [amd64])\n";

fn installed(name: &str, version: &str) -> String {
    format!("\n\nPackage: {name}\nStatus: install ok installed\nVersion: {version}\n")
}

struct Case {
    s: Rc<StandIn>,
    sha: String,
}

type Apt = Box<dyn FnMut(&StandIn, &str) -> Outcome>;

fn case(tag: &str, files: &str, simulation: &str, mut apt: Apt) -> Case {
    let here: Rc<RefCell<std::rc::Weak<StandIn>>> = Rc::default();
    let seen = here.clone();
    let s = Rc::new(StandIn::new(tag, move |argv| {
        let line = argv.join(" ");
        match seen.borrow().upgrade() {
            Some(s) if line.starts_with("apt-get") || line.starts_with("snapper") || line.starts_with("dpkg --compare-versions") || line.contains(" dpkg --purge") => apt(&s, &line),
            _ => Ok(()),
        }
    }));
    *here.borrow_mut() = Rc::downgrade(&s);
    s.write(STATUS, BASE.as_bytes());
    std::fs::create_dir_all(s.path(INFO)).unwrap();
    std::fs::create_dir_all(s.path(APT_DIR)).unwrap();
    s.write("/etc/apt/sources.list", b"deb http://deb.debian.org/debian trixie main\n");
    let (deb, from) = record::held(1000);
    s.write(&deb, b"package bytes");
    s.write(&from, PLACE.as_bytes());
    let file = s.path(&deb).display().to_string();
    s.prints(&format!("dpkg-deb -f {file}"), "Package: printer-x\nVersion: 2.1\nArchitecture: amd64\n");
    s.prints("dpkg --print-architecture", "amd64\n");
    s.prints("dpkg --print-foreign-architectures", "");
    s.prints(&format!("timeout 120 bash -o pipefail -c {LIST}"), files);
    s.prints("apt-cache policy -- ", "printer-x:\n  Installed: (none)\n");
    s.prints("apt-cache policy", POLICY);
    s.prints(&format!("timeout 120 bash -o pipefail -c {DIVERTS}"), "0\n");
    s.prints("apt-get -s -q --no-install-recommends install", simulation);
    s.prints("apt-mark showmanual", "");
    let sha = sha_of(&s.path(&deb)).unwrap();
    Case { s, sha }
}

fn files(paths: &[&str]) -> String {
    paths.iter().flat_map(|p| ["-rw-r--r-- 0/0   5 2026-01-01 00:00 ./", p, "\n"]).collect()
}

fn service() -> String {
    files(&["usr/lib/systemd/system/printer-x.service"])
}

impl Case {
    fn plan(&self) -> String {
        let status = status().unwrap();
        let file = at(record::held(1000).0).display().to_string();
        let computer = Computer { status: &status, info: &at(INFO) };
        look(&mut |argv| simulated(argv), &file, &computer).expect("the plan").fingerprint(&self.sha)
    }

    fn install(&self, plan: &str) -> Outcome {
        install_for(1000, &Wanted { package: NAME, place: PLACE, sha: &self.sha, plan, no_snapshot: false })
    }

    fn real_runs(&self) -> Vec<String> {
        self.s.ran().into_iter().filter(|c| c.starts_with("apt-get") || c.contains("dpkg --")).collect()
    }
}

fn well() -> Apt {
    Box::new(|s, line| {
        if line.contains(" install ") {
            s.write(STATUS, format!("{BASE}{}{}", installed(NAME, "2.1"), installed("dkms", "3")).as_bytes());
        }
        Ok(())
    })
}

fn recorded() -> Vec<Installed> {
    list().unwrap()
}

#[test]
fn a_service_goes_in_from_the_kept_copy_and_is_put_on_record() {
    let c = case("drv-well", &service(), SIM, well());
    let plan = c.plan();
    assert_eq!(c.install(&plan), Ok(()));
    let apt = &c.real_runs()[0];
    assert!(apt.contains("--no-remove") && apt.contains("--no-install-recommends") && apt.contains("force-confold"), "{apt}");
    for never in ["--force-yes", "--allow", "--force-remove"] {
        assert!(!apt.contains(never), "{apt}");
    }
    assert!(apt.ends_with(&at(record::held(1000).0).display().to_string()), "{apt}");
    let all = recorded();
    assert!(all.len() == 1 && all[0].done && all[0].came == ["dkms"] && all[0].holds.service, "{all:?}");
    assert!(!at(record::held(1000).0).exists(), "the copy is not left lying");
}

#[test]
fn a_copy_that_is_not_the_one_shown_is_not_installed() {
    let c = case("drv-swap", &service(), SIM, well());
    let plan = c.plan();
    c.s.write(&record::held(1000).0, b"another file");
    assert_eq!(c.install(&plan), Err(t!("store-driver-not-same").to_string()));
    assert!(c.real_runs().is_empty() && recorded().is_empty());
}

#[test]
fn a_plan_that_has_changed_since_it_was_shown_stops_and_is_shown_again() {
    let c = case("drv-again", &service(), SIM, well());
    assert_eq!(c.install("an older plan"), Err(t!("store-driver-changed").to_string()));
    assert!(c.real_runs().is_empty());
}

#[test]
fn one_that_wants_the_desktop_gone_is_refused() {
    let gone = format!("{SIM}Remv wm [1.0]\n");
    let c = case("drv-desktop", &service(), &gone, well());
    assert_eq!(c.install("x"), Err(plan::Refusal::Removes("wm".into()).words()));
    assert!(c.real_runs().is_empty());
}

#[test]
fn one_bearing_debians_name_is_refused() {
    let c = case("drv-name", &service(), SIM, well());
    let status = status().unwrap();
    let computer = Computer { status: &status, info: &at(INFO) };
    let debian = "printer-x:\n  Version table:\n     1 500\n        500 http://deb.debian.org/debian trixie/main amd64 Packages\n";
    let file = at(record::held(1000).0).display().to_string();
    let no = look(&mut |argv| if argv.starts_with(&["apt-cache", "policy", "--"]) { Ok(debian.into()) } else { simulated(argv) }, &file, &computer);
    assert_eq!(no, Err(plan::Refusal::DebianName(NAME.into())));
    drop(c);
}

#[test]
fn one_that_holds_no_driver_or_service_is_refused_by_the_helper_too() {
    let c = case("drv-nothing", &files(&["usr/bin/printer-x"]), SIM, well());
    assert_eq!(c.install("x"), Err(plan::Refusal::NotOffered.words()));
    assert!(c.real_runs().is_empty());
}

#[test]
fn a_script_that_fails_leaves_nothing_installed_or_on_record() {
    let c = case("drv-fails", &service(), SIM, Box::new(|s, line| {
        if line.contains(" install ") {
            s.write(STATUS, format!("{BASE}{}{}", installed(NAME, "2.1"), installed("dkms", "3")).as_bytes());
            return Err("postinst returned 1".into());
        }
        s.write(STATUS, BASE.as_bytes());
        Ok(())
    }));
    let plan = c.plan();
    let said = c.install(&plan).unwrap_err();
    assert!(said.contains(NAME) && said.contains("postinst returned 1"), "{said}");
    assert!(c.real_runs().iter().any(|r| r.ends_with("dpkg --purge printer-x dkms")), "{:?}", c.real_runs());
    assert!(recorded().is_empty());
}

#[test]
fn a_script_that_never_ends_is_ended_and_the_row_stays() {
    let c = case("drv-hangs", &service(), SIM, Box::new(|s, line| {
        if line.contains(" install ") {
            s.write(STATUS, format!("{BASE}{}", installed(NAME, "2.1")).as_bytes());
        }
        Err("ended".into())
    }));
    let plan = c.plan();
    assert!(c.install(&plan).unwrap_err().contains(&t!("store-driver-stuck", name = NAME)));
    let all = recorded();
    assert!(all.len() == 1 && !all[0].done, "{all:?}");
    let source = crate::common::source::code(include_str!("../driver.rs"));
    assert!(source.contains(r#""sh", "--kill-after=30", seconds, "apt-get""#) && STATUS_APART.starts_with("exec timeout "));
}

#[test]
fn a_source_added_without_being_shown_is_taken_out_again_and_a_shown_one_stays() {
    let adds: fn() -> Apt = || Box::new(|s, line| {
        if line.contains(" install ") {
            s.write("/etc/apt/sources.list.d/sly.list", b"deb http://example.com x main\n");
            s.write("/etc/apt/sources.list.d/told.list", b"deb http://example.com y main\n");
            s.write("/etc/apt/sources.list", b"changed\n");
            s.write(STATUS, format!("{BASE}{}{}", installed(NAME, "2.1"), installed("dkms", "3")).as_bytes());
        }
        Ok(())
    });
    let shown = service() + &files(&["etc/apt/sources.list.d/told.list"]);
    let c = case("drv-source", &shown, SIM, adds());
    let plan = c.plan();
    assert_eq!(c.install(&plan), Ok(()));
    assert!(!c.s.path("/etc/apt/sources.list.d/sly.list").exists(), "a source nobody was told of is left");
    assert!(c.s.path("/etc/apt/sources.list.d/told.list").exists());
    assert_eq!(std::fs::read(c.s.path("/etc/apt/sources.list")).unwrap(), b"deb http://deb.debian.org/debian trixie main\n");
}

#[test]
fn a_failed_snapshot_stops_before_apt_and_is_said() {
    let c = case("drv-snap", &service(), SIM, Box::new(|_, line| if line.starts_with("snapper") { Err("no space".into()) } else { Ok(()) }));
    c.s.write(SNAPPER, b"");
    let plan = c.plan();
    let said = c.install(&plan).unwrap_err();
    assert!(said.starts_with(&*t!("store-driver-snapshot-failed")) && said.contains("no space"), "{said}");
    assert!(c.real_runs().is_empty() && recorded().is_empty());
}

#[test]
fn a_driver_that_will_not_build_is_taken_off_again() {
    let dkms = files(&["usr/src/printer-x-2.1/dkms.conf"]);
    let c = case("drv-build", &dkms, SIM, Box::new(|s, line| {
        let status = if line.contains(" install ") { format!("{BASE}{}", installed(NAME, "2.1")) } else { BASE.into() };
        s.write(STATUS, status.as_bytes());
        Ok(())
    }));
    c.s.prints("uname -r", "6.12.0\n");
    c.s.prints("dkms status", "printer-x/2.1, 6.12.0, amd64: added\n");
    let plan = c.plan();
    let said = c.install(&plan).unwrap_err();
    assert!(said.contains(&*t!("store-driver-build")), "{said}");
    assert!(c.real_runs()[0].contains("linux-headers-6.12.0"), "{:?}", c.real_runs());
    assert!(recorded().is_empty());
}

#[test]
fn uninstall_takes_only_what_is_listed_and_what_came_for_it_alone() {
    let c = case("drv-remove", &service(), SIM, well());
    let plan = c.plan();
    c.install(&plan).unwrap();
    assert_eq!(remove_listed("wm"), Err(t!("store-driver-not-listed").to_string()));
    c.s.prints("apt-get -s -q purge", "Purg printer-x [2.1]\nPurg dkms [3]\n");
    assert_eq!(remove_listed(NAME), Ok(()));
    let last = c.real_runs().pop().unwrap();
    assert!(last.ends_with("purge -- printer-x dkms"), "{last}");
    assert!(recorded().is_empty());
}

fn failing_beside(extra: &'static str) -> Apt {
    Box::new(move |s, line| {
        if line.contains(" install ") {
            s.write(STATUS, format!("{BASE}{}{}{extra}", installed(NAME, "2.1"), installed("dkms", "3")).as_bytes());
            return Err("postinst returned 1".into());
        }
        s.write(STATUS, format!("{BASE}{extra}").as_bytes());
        Ok(())
    })
}

#[test]
fn a_failed_install_takes_off_only_what_it_brought_not_another_installs() {
    let c = case("drv-other", &service(), SIM, failing_beside("\n\nPackage: someone-elses\nStatus: install ok installed\n"));
    let plan = c.plan();
    c.install(&plan).unwrap_err();
    let purge = c.real_runs().pop().unwrap();
    assert!(purge.ends_with("dpkg --purge printer-x dkms"), "{purge}");
    let source = crate::common::source::code(include_str!("../driver.rs"));
    let body = &source[source.find("fn install_for").unwrap()..source.find("fn apt_install").unwrap()];
    assert!(body.find("wait_for_dpkg()").is_some_and(|wait| wait < body.find("Before::of").unwrap()), "what was there is read once the lock is free");
}

#[test]
fn a_failed_install_that_removed_a_package_names_it() {
    let sim = "Remv old-x [1.0]\nInst dkms (3 Debian:13/stable [all])\nInst printer-x (2.1 local-deb [amd64])\n";
    let c = case("drv-removed", &service(), sim, failing_beside(""));
    c.s.write(STATUS, format!("{BASE}{}", installed("old-x", "1.0")).as_bytes());
    let plan = c.plan();
    let said = c.install(&plan).unwrap_err();
    assert!(said.contains("Removed: old-x"), "{said}");
}

#[test]
fn a_failed_install_says_why_even_when_dpkgs_list_cannot_be_read_after_it() {
    let apt: Apt = Box::new(|s, line| {
        if line.contains(" install ") {
            s.write(STATUS, format!("{BASE}{}", installed(NAME, "2.1")).as_bytes());
            return Err("postinst returned 1".into());
        }
        s.write(STATUS, b"\xff");
        Ok(())
    });
    let c = case("drv-unread", &service(), SIM, apt);
    let plan = c.plan();
    let said = c.install(&plan).unwrap_err();
    assert!(said.contains("postinst returned 1"), "{said}");
}

#[test]
fn uninstall_stops_when_it_would_take_more() {
    let c = case("drv-more", &service(), SIM, well());
    let plan = c.plan();
    c.install(&plan).unwrap();
    c.s.prints("apt-get -s -q purge", "Purg printer-x [2.1]\nPurg wm [1]\n");
    assert_eq!(remove_listed(NAME), Err(t!("store-driver-takes-more", name = "wm")));
    assert_eq!(recorded().len(), 1);
}

#[test]
fn uninstall_takes_a_newer_version_its_own_source_brought_and_not_an_older_one() {
    for (newer, tag) in [(true, "drv-newer"), (false, "drv-older")] {
        let c = case(tag, &service(), SIM, Box::new(move |s, line| {
            if line.contains(" install ") {
                s.write(STATUS, format!("{BASE}{}{}", installed(NAME, "2.1"), installed("dkms", "3")).as_bytes());
            }
            if line.starts_with("dpkg --compare-versions") && !newer { Err("older".into()) } else { Ok(()) }
        }));
        let plan = c.plan();
        c.install(&plan).unwrap();
        c.s.write(STATUS, format!("{BASE}{}{}", installed(NAME, "9"), installed("dkms", "3")).as_bytes());
        c.s.prints("apt-get -s -q purge", "Purg printer-x [9]\n");
        assert_eq!(remove_listed(NAME).is_ok(), newer, "{tag}");
    }
}

#[test]
fn a_listed_package_that_now_calls_itself_important_still_comes_off() {
    let c = case("drv-important", &service(), SIM, well());
    let plan = c.plan();
    c.install(&plan).unwrap();
    let important = format!("{BASE}\n\nPackage: printer-x\nStatus: install ok installed\nVersion: 2.1\nPriority: important\n{}", installed("dkms", "3"));
    c.s.write(STATUS, important.as_bytes());
    c.s.prints("apt-get -s -q purge", "Purg printer-x [2.1]\n");
    assert_eq!(remove_listed(NAME), Ok(()));
}

#[test]
fn only_a_plain_file_within_the_limit_is_taken_in() {
    let s = StandIn::all_well("drv-take");
    let file = s.path("/theirs.deb");
    s.write("/theirs.deb", b"0123456789");
    let sha = take_from(File::open(&file).unwrap(), 1000, 100).unwrap();
    assert_eq!(sha, sha_of(&s.path(&record::held(1000).0)).unwrap());
    assert_eq!(std::fs::read_to_string(s.path(&record::held(1000).1)).unwrap(), file.display().to_string());
    assert_eq!(take_from(File::open(&file).unwrap(), 1000, 5), Err(t!("store-driver-too-big").to_string()));
    assert_eq!(take_from(File::open("/dev/null").unwrap(), 1000, 5), Err(t!("store-driver-not-regular").to_string()));
}

#[test]
fn headers_brought_for_a_driver_are_marked_as_brought() {
    let dkms = files(&["usr/src/printer-x-2.1/dkms.conf"]);
    let sim = "Inst linux-headers-6.12.0 (6 Debian:13/stable [amd64])\nInst printer-x (2.1 local-deb [amd64])\n";
    let c = case("drv-headers", &dkms, sim, Box::new(|s, line| {
        if line.contains(" install ") {
            s.write(STATUS, format!("{BASE}{}{}", installed(NAME, "2.1"), installed("linux-headers-6.12.0", "6")).as_bytes());
        }
        Ok(())
    }));
    c.s.prints("uname -r", "6.12.0\n");
    c.s.prints("dkms status", "printer-x/2.1, 6.12.0, amd64: installed\n");
    let plan = c.plan();
    assert_eq!(c.install(&plan), Ok(()));
    assert!(c.s.ran().iter().any(|r| r == "apt-mark auto linux-headers-6.12.0"), "{:?}", c.s.ran());
}

#[test]
fn headers_brought_for_a_driver_go_with_it_once_another_kernel_runs() {
    let c = case("drv-old-headers", &service(), SIM, well());
    c.s.write(STATUS, format!("{BASE}{}{}", installed(NAME, "2.1"), installed("linux-headers-6.12.0", "6")).as_bytes());
    let entry = Installed { package: NAME.into(), version: "2.1".into(), came: vec!["linux-headers-6.12.0".into()], done: true, ..Default::default() };
    std::fs::create_dir_all(c.s.path(record::FOLDER)).unwrap();
    note(NAME, Some(entry)).unwrap();
    c.s.prints("uname -r", "6.13.0\n");
    c.s.prints("apt-get -s -q purge", "Purg printer-x [2.1]\nPurg linux-headers-6.12.0 [6]\n");
    assert_eq!(remove_listed(NAME), Ok(()));
    let last = c.real_runs().pop().unwrap();
    assert!(last.ends_with("purge -- printer-x linux-headers-6.12.0"), "{last}");
}

#[test]
fn a_package_s_script_can_speak_while_apt_reports_its_progress() {
    let dir = std::env::temp_dir().join(format!("trindle-drv-status-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let apt = "#!/bin/sh\nfor w; do case $w in APT::Status-Fd=*) fd=${w#*=};; esac; done\n\
               eval \"echo pmstatus:x:50:working >&$fd; sh -c 'echo Loading new files... || exit 1' $fd>&-\"\n";
    std::fs::write(dir.join("apt-get"), apt).unwrap();
    std::fs::set_permissions(dir.join("apt-get"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut run = apt_command("20", &["install"]);
    let out = run.env("PATH", format!("{}:/usr/bin:/bin", dir.display())).output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let (said, words) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "the script could not speak: {words}");
    assert_eq!((&*said, &*words), ("pmstatus:x:50:working\n", "Loading new files...\n"));
}

#[test]
fn the_record_is_on_the_disk_before_apt_starts() {
    let c = case("drv-record", &service(), SIM, Box::new(|s, line| {
        if line.contains(" install ") {
            assert!(s.synced(record::FOLDER), "a power cut now would lose the record");
            let all = recorded();
            assert!(all.len() == 1 && !all[0].done, "{all:?}");
            s.write(STATUS, format!("{BASE}{}", installed(NAME, "2.1")).as_bytes());
        }
        Ok(())
    }));
    let plan = c.plan();
    assert!(!c.s.synced(record::FOLDER));
    assert_eq!(c.install(&plan), Ok(()));
}

fn left_behind(s: &StandIn) {
    s.write("/var/lib/dkms/printer-x/2.1/build/make.log", b"error");
    s.write(SIGNING[0], b"");
    s.write(SIGNING[1], b"");
    s.write("/var/lib/dkms/other/1/source", b"");
    s.write("/usr/src/printer-x-2.1/extra.h", b"");
    s.write(BUILDER, b"");
    s.prints("uname -r", "6.12.0\n");
}

#[test]
fn a_failed_driver_whose_own_removal_fails_leaves_nothing_and_says_so() {
    let c = case("drv-prerm", &files(&["usr/src/printer-x-2.1/dkms.conf"]), SIM, Box::new(|s, line| {
        if line.contains(" install ") {
            left_behind(s);
            s.write(STATUS, format!("{BASE}{}{}", installed(NAME, "2.1"), installed("dkms", "3")).as_bytes());
            return Err("Error! Bad return status for module build".into());
        }
        if !line.contains("--force-remove-reinstreq") {
            return Err("the removal step failed".into());
        }
        s.write(STATUS, BASE.as_bytes());
        Ok(())
    }));
    c.s.prints("uname -r", "6.12.0\n");
    let plan = c.plan();
    let said = c.install(&plan).unwrap_err();
    assert_eq!(said, format!("{} Error! Bad return status for module build {}", t!("store-driver-build"), t!("store-driver-left")));
    assert!(recorded().is_empty());
    let ran = c.s.ran();
    let at = |what: &str| ran.iter().position(|r| r.contains(what)).unwrap_or_else(|| panic!("{what}: {ran:?}"));
    assert!(at("dkms remove printer-x/2.1 --all") < at("--force-remove-reinstreq"), "{ran:?}");
    assert!(!c.s.path("/var/lib/dkms/printer-x").exists() && !c.s.path("/usr/src/printer-x-2.1").exists());
    assert!(SIGNING.iter().all(|half| !c.s.path(half).exists()), "a key made in the failed run is left");
    assert!(at("systemd-cat") < at("dkms remove"), "the build's own words are kept before they go");
    assert!(c.s.path("/var/lib/dkms/other/1").exists(), "another driver's build is left alone");
}

#[test]
fn one_that_cannot_be_taken_off_is_not_said_to_have_been() {
    let c = case("drv-stuck", &service(), SIM, Box::new(|s, line| {
        if line.contains(" install ") {
            s.write(STATUS, format!("{BASE}{}", installed(NAME, "2.1")).as_bytes());
        }
        Err("postinst returned 1".into())
    }));
    let plan = c.plan();
    let said = c.install(&plan).unwrap_err();
    assert!(said.starts_with(&t!("store-driver-stuck", name = NAME)) && said.contains("postinst returned 1"), "{said}");
    assert!(!said.contains(&t!("store-driver-failed", name = NAME)), "{said}");
    assert!(recorded().iter().any(|i| i.package == NAME && !i.done));
}

#[test]
fn uninstall_after_a_power_cut_finishes_what_stays() {
    let c = case("drv-cut", &service(), SIM, Box::new(|s, line| {
        if line.contains("--purge") {
            s.write(STATUS, BASE.as_bytes());
        }
        if line.starts_with("apt-get") { Err("E: dpkg was interrupted".into()) } else { Ok(()) }
    }));
    c.s.write(STATUS, format!("{BASE}{}", installed(NAME, "2.1")).as_bytes());
    std::fs::create_dir_all(c.s.path(record::FOLDER)).unwrap();
    note(NAME, Some(Installed { package: NAME.into(), version: "2.1".into(), ..Default::default() })).unwrap();
    c.s.prints("apt-get -s -q purge", "Purg printer-x [2.1]\n");
    c.s.prints("dpkg --audit", "gcc is not configured\n");
    assert_eq!(remove_listed(NAME), Ok(()));
    let ran = c.s.ran();
    assert!(ran.iter().any(|r| r.ends_with("dpkg --purge printer-x")), "{ran:?}");
    assert!(ran.iter().any(|r| r.ends_with("dpkg --configure -a")), "{ran:?}");
    assert!(recorded().is_empty());
}

const BUILD: &str = "/var/lib/dkms/printer-x/2.1";
const SOURCE: &str = "/usr/src/printer-x-2.1";

fn driver() -> String {
    files(&["usr/src/printer-x-2.1/dkms.conf"])
}

fn untouched(s: &StandIn) {
    assert!(s.path(&format!("{BUILD}/build/make.log")).exists() && s.path(&format!("{SOURCE}/extra.h")).exists(), "the driver that was there is gone");
    assert!(!s.ran().iter().any(|r| r.contains("dkms remove")), "{:?}", s.ran());
}

fn listed(entry: Installed) {
    std::fs::create_dir_all(at(record::FOLDER)).unwrap();
    note(NAME, Some(entry)).unwrap();
}

fn ours(version: &str, there: Option<Vec<String>>) -> Installed {
    let holds = Holds { dkms: vec!["printer-x-2.1".into()], ..Default::default() };
    Installed { package: NAME.into(), version: version.into(), name: NAME.into(), holds, done: true, there, ..Default::default() }
}

#[test]
fn a_driver_built_by_hand_stays_when_apt_ends_before_dpkg_starts() {
    let c = case("drv-by-hand", &driver(), SIM, Box::new(|_, line| if line.contains(" install ") { Err("no network".into()) } else { Ok(()) }));
    left_behind(&c.s);
    let plan = c.plan();
    assert!(c.install(&plan).unwrap_err().contains("no network"));
    untouched(&c.s);
    assert!(SIGNING.iter().all(|half| c.s.path(half).exists()), "its signing key is gone");
    assert!(recorded().is_empty());
}

#[test]
fn another_packages_driver_stays_when_its_file_stops_ours_even_with_the_steps_set_aside() {
    let c = case("drv-debians", &driver(), SIM, Box::new(|s, line| {
        if line.contains(" install ") {
            s.write(STATUS, format!("{BASE}{}{}", installed("printer-x-dkms", "2.1"), installed(NAME, "2.1")).as_bytes());
            return Err("trying to overwrite a file".into());
        }
        if line.contains("--force-remove-reinstreq") { Ok(()) } else { Err("the removal step failed".into()) }
    }));
    left_behind(&c.s);
    c.s.write(STATUS, format!("{BASE}{}", installed("printer-x-dkms", "2.1")).as_bytes());
    let plan = c.plan();
    assert!(c.install(&plan).unwrap_err().contains("trying to overwrite"));
    assert!(c.real_runs().iter().any(|r| r.contains("--force-remove-reinstreq")), "{:?}", c.real_runs());
    untouched(&c.s);
}

#[test]
fn an_update_that_fails_leaves_the_earlier_versions_build_whole() {
    let c = case("drv-update", &driver(), SIM, Box::new(|s, line| {
        if line.contains(" install ") {
            s.write(STATUS, format!("{BASE}{}{}", installed(NAME, "2.0"), installed("dkms", "3")).as_bytes());
            return Err("no network".into());
        }
        if line.contains("--force-remove-reinstreq") { Ok(()) } else { Err("the removal step failed".into()) }
    }));
    left_behind(&c.s);
    c.s.write(STATUS, format!("{BASE}{}", installed(NAME, "2.0")).as_bytes());
    c.s.prints("dpkg-query -W printer-x", "ii \t2.0");
    listed(ours("2.0", Some(Vec::new())));
    let plan = c.plan();
    assert!(c.install(&plan).unwrap_err().contains("no network"));
    untouched(&c.s);
    assert_eq!(recorded(), [ours("2.0", Some(Vec::new()))]);
}

#[test]
fn an_update_keeps_what_was_noted_before_the_first_one_and_its_own_build_still_goes() {
    let c = case("drv-carried", &driver(), SIM, Box::new(|s, line| {
        let now = if line.contains(" install ") { format!("{BASE}{}{}", installed(NAME, "2.1"), installed("dkms", "3")) } else { BASE.into() };
        s.write(STATUS, now.as_bytes());
        Ok(())
    }));
    left_behind(&c.s);
    c.s.write(STATUS, format!("{BASE}{}", installed(NAME, "2.0")).as_bytes());
    c.s.prints("dkms status", "printer-x/2.1, 6.12.0, x86_64: installed\n");
    c.s.prints("apt-get -s -q purge", "Purg printer-x [2.1]\n");
    for there in [Some(vec![SOURCE.to_string()]), Some(Vec::new())] {
        listed(ours("2.0", there.clone()));
        let plan = c.plan();
        assert_eq!(c.install(&plan), Ok(()));
        assert_eq!(recorded()[0].there, there);
        let (deb, from) = record::held(1000);
        c.s.write(&deb, b"package bytes");
        c.s.write(&from, PLACE.as_bytes());
        c.s.write(STATUS, format!("{BASE}{}", installed(NAME, "2.0")).as_bytes());
    }
    assert_eq!(remove_listed(NAME), Ok(()));
    assert!(!c.s.path(BUILD).exists() && !c.s.path(SOURCE).exists(), "what it built is left");
}

#[test]
fn uninstall_after_a_power_cut_leaves_what_was_there_before() {
    let c = case("drv-cut-there", &driver(), SIM, Box::new(|s, line| {
        if line.contains(" install ") {
            s.write("/cut", &std::fs::read(s.path(record::LIST)).unwrap());
            return Err("cut".into());
        }
        s.write(STATUS, BASE.as_bytes());
        Ok(())
    }));
    left_behind(&c.s);
    let plan = c.plan();
    c.install(&plan).unwrap_err();
    c.s.write(record::LIST, &std::fs::read(c.s.path("/cut")).unwrap());
    c.s.write(STATUS, format!("{BASE}{}", installed(NAME, "2.1")).as_bytes());
    c.s.prints("apt-get -s -q purge", "Purg printer-x [2.1]\n");
    assert_eq!(remove_listed(NAME), Ok(()));
    untouched(&c.s);
    assert!(recorded().is_empty());
}

fn uninstalled(tag: &str, there: Option<Vec<String>>, owner: &str) -> Case {
    let c = case(tag, &driver(), SIM, Box::new(|s, _| {
        s.write(STATUS, BASE.as_bytes());
        Ok(())
    }));
    left_behind(&c.s);
    c.s.write(STATUS, format!("{BASE}{}", installed(NAME, "2.1")).as_bytes());
    c.s.prints("apt-get -s -q purge", "Purg printer-x [2.1]\n");
    c.s.prints(&format!("dpkg-query -S {SOURCE}"), owner);
    listed(ours("2.1", there));
    assert_eq!(remove_listed(NAME), Ok(()));
    c
}

#[test]
fn uninstall_leaves_a_build_whose_source_another_package_owns() {
    untouched(&uninstalled("drv-owned", Some(Vec::new()), &format!("printer-x-dkms: {SOURCE}\n")).s);
}

#[test]
fn a_list_that_does_not_say_what_was_there_keeps_it() {
    let old: Installed = serde_json::from_str(&serde_json::to_string(&ours("2.1", None)).unwrap().replace(",\"there\":null", "")).unwrap();
    assert_eq!(old.there, None);
    untouched(&uninstalled("drv-old-list", old.there, "").s);
}
