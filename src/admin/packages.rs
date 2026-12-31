//! The helper's steps for programs.

use std::process::{Command, Stdio};

use super::{apt_run, Outcome, protected, run};
use super::updates::{no_questions, APT_QUIET, KEEP_ALL};
use crate::toolkit::t;

pub(super) fn apt_refresh() -> Outcome {
    run(&["apt-get", "-q", "update"], None)
}

pub(crate) const REPLACED: &[&str] = &["labwc", "cage", "swaybg", "swayidle", "wlopm", "brightnessctl", "wlsunset",
                            "wl-clipboard", "wlr-randr", "grim",
                            "file-roller", "7zip", "zip", "unrar-free",
                            "rfkill",
                            "xdg-terminal-exec"];

pub(super) fn tidy() -> Outcome {
    let installed = protected::installed_among(REPLACED)?;
    if !installed.is_empty() {
        let mut argv = vec!["apt-mark", "auto"];
        argv.extend(installed.iter().map(String::as_str));
        // A program still marked as chosen only stays.
        let _ = run(&argv, None);
    }
    protected::mark_chosen()?;
    super::flatpak_kept::keep(&[])?;
    let simulate = protected::autoremove_argv(true);
    let simulate: Vec<&str> = simulate.iter().map(String::as_str).collect();
    let going = protected::would_go(&protected::capture(&simulate)?);
    let argv = protected::autoremove_argv(false);
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    run(&argv, None)?;
    if !going.is_empty() {
        println!("{}", t!("admin-tidied-away", list = crate::common::words_list::names(&going)));
    }
    Ok(())
}

pub(super) fn installed_version(package: &str) -> Option<String> {
    #[cfg(test)]
    if let Some(answer) = super::stand_in::said(&["dpkg-query", "-W", package]) {
        return installed_version_in(&answer.unwrap_or_default());
    }
    let out = Command::new("dpkg-query").args(["-W", "-f=${db:Status-Abbrev}\t${Version}", package]).env("LC_ALL", "C")
        .stderr(Stdio::null()).output().ok().filter(|o| o.status.success())?;
    installed_version_in(&String::from_utf8_lossy(&out.stdout))
}

fn installed_version_in(said: &str) -> Option<String> {
    let (state, version) = said.split_once('\t')?;
    let version = version.trim();
    let plain = !version.is_empty() && version.bytes().all(|b| b.is_ascii_alphanumeric() || b".+-~:".contains(&b));
    (state.starts_with("ii") && plain).then(|| version.to_string())
}

pub(super) fn app_remove(args: &[String]) -> Outcome {
    use crate::common::removal;
    let [package] = args else { return Err("usage: trindle-admin app-remove PACKAGE".into()) };
    if !crate::store::deb::valid_name(package) {
        return Err(t!("admin-package-invalid").into());
    }
    if !is_installed(package) {
        return Err(t!("admin-package-not-installed").into());
    }
    let sim = Command::new("apt-get").args(["-s", "-q", "purge", "--", package]).env("LC_ALL", "C").output().map_err(|e| t!("admin-tool-error", tool = "apt-get", why = e.to_string()))?;
    if !sim.status.success() {
        let err = String::from_utf8_lossy(&sim.stderr).trim().to_string();
        return Err(if err.is_empty() { t!("admin-tool-failed", tool = "apt-get") } else { err });
    }
    if let Some(why) = removal::refusal_of_all(package, &String::from_utf8_lossy(&sim.stdout), removal::facts) {
        return Err(why.into());
    }
    no_questions();
    apt_run(&["-q", "-y", "purge", "--", package])
}

pub(super) fn install_taking_nothing_away(packages: &[&str]) -> Outcome {
    let mut sim = vec!["apt-get", "-s", "-q", "--no-install-recommends", "install", "--"];
    sim.extend(packages);
    let going = taken_away(&knowing_the_lists(|| simulated(&sim), apt_refresh)?);
    if !going.is_empty() {
        return Err(t!("admin-install-would-remove", list = crate::common::words_list::names(&going)));
    }
    let mut args = vec!["--"];
    args.extend(packages);
    apt_install(&args)
}

const UNKNOWN_TO_APT: &str = "Unable to locate package";

fn knowing_the_lists(mut ask: impl FnMut() -> Result<String, String>, refresh: impl FnOnce() -> Outcome) -> Result<String, String> {
    match ask() {
        Err(why) if why.contains(UNKNOWN_TO_APT) => {
            refresh()?;
            ask()
        }
        other => other,
    }
}

pub const EXTRAS: &[&str] = &["trindle-mcp"];

pub(super) fn extra_install(args: &[String]) -> Outcome {
    let package = an_extra(args, "extra-install")?;
    if installed_version(package).is_some() {
        return Ok(());
    }
    install_taking_nothing_away(&[package])
}

pub(super) fn extra_remove(args: &[String]) -> Outcome {
    let package = an_extra(args, "extra-remove")?;
    if installed_version(package).is_none() {
        return Err(t!("admin-package-not-installed").into());
    }
    let going = taken_away(&simulated(&["apt-get", "-s", "-q", "purge", "--", package])?);
    if going.iter().any(|g| g != package) {
        return Err(t!("admin-extra-would-remove", list = crate::common::words_list::names(&going)));
    }
    no_questions();
    apt_run(&["-q", "-y", "purge", "--", package])
}

fn an_extra<'a>(args: &'a [String], verb: &str) -> Result<&'a str, String> {
    let [package] = args else { return Err(format!("usage: trindle-admin {verb} PACKAGE")) };
    if !EXTRAS.contains(&package.as_str()) {
        return Err(t!("admin-extra-not-offered").into());
    }
    Ok(package)
}

pub(super) fn simulated(argv: &[&str]) -> Result<String, String> {
    #[cfg(test)]
    if let Some(answer) = super::stand_in::said(argv) {
        return answer;
    }
    let out = Command::new(argv[0]).args(&argv[1..]).env("LC_ALL", "C").output()
        .map_err(|e| t!("admin-tool-error", tool = argv[0], why = e.to_string()))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() { t!("admin-tool-failed", tool = argv[0]) } else { err });
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub(super) fn taken_away(simulated: &str) -> Vec<String> {
    crate::common::removal::taken_by(simulated)
}

fn is_installed(package: &str) -> bool {
    std::process::Command::new("dpkg").args(["-s", package]).stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
}

pub fn valid_device_id(id: &str) -> bool {
    id.len() == 40 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub const FIRMWARE_SAID: &str = "trindle-firmware";
const MOST_DEVICES: usize = 64;

pub(super) fn devices(args: &[String]) -> Result<&[String], String> {
    if args.len() > MOST_DEVICES || !args.iter().all(|id| valid_device_id(id)) {
        return Err(t!("admin-device-invalid").into());
    }
    Ok(args)
}

pub(super) fn firmware_update(args: &[String]) -> Outcome {
    if args.is_empty() {
        return Err("usage: trindle-admin firmware-update DEVICE_ID...".into());
    }
    firmware_each(devices(args)?)
}

fn firmware_argv(id: &str) -> [&str; 7] {
    [
        "fwupdmgr", "update", id,
        "--assume-yes",
        "--no-reboot-check",
        "--no-unreported-check",
        "--no-security-fix",
    ]
}

pub(super) fn firmware_each(ids: &[String]) -> Outcome {
    let mut first = Ok(());
    for id in ids {
        let done = run(&firmware_argv(id), None);
        match &done {
            Ok(()) => println!("{FIRMWARE_SAID} {id} done"),
            Err(why) => println!("{FIRMWARE_SAID} {id} failed {}", why.lines().last().unwrap_or_default()),
        }
        first = first.and(done);
    }
    first
}

pub(super) fn apt_install(what: &[&str]) -> Outcome {
    no_questions();
    let mut argv = APT_QUIET.to_vec();
    argv.extend(KEEP_ALL);
    argv.push("install");
    argv.extend(what);
    apt_run(&argv).or_else(|first| {
        apt_refresh().map_err(|lists| t!("admin-install-and-lists", first = &first, lists = lists))?;
        apt_run(&argv)
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_device_goes_in_in_one_step_and_each_is_said() {
        use super::super::stand_in::StandIn;
        let (a, b) = ("a".repeat(40), "b".repeat(40));
        let first = format!("fwupdmgr update {a}");
        let s = StandIn::new("firmware-each", move |argv| if argv.join(" ").starts_with(&first) { Err("no power".into()) } else { Ok(()) });
        assert_eq!(super::firmware_update(&[a.clone(), b.clone()]), Err("no power".into()));
        let ran = s.ran();
        assert!(ran.iter().any(|c| c.contains(&a)) && ran.iter().any(|c| c.contains(&b)), "{ran:?}");
        assert!(super::firmware_update(&[a.clone(), "x".into()]).is_err(), "a word that is no device stops it before anything");
        assert!(super::firmware_update(&[]).is_err());
    }

    #[test]
    fn firmware_goes_in_with_every_check_left_on() {
        use super::super::stand_in::StandIn;
        let id = "c".repeat(40);
        let s = StandIn::new("firmware-checks", |_| Ok(()));
        assert_eq!(super::firmware_update(std::slice::from_ref(&id)), Ok(()));
        let ran = s.ran();
        let line = ran.iter().find(|c| c.starts_with("fwupdmgr update")).expect("fwupdmgr was run");
        let options: Vec<&str> = line.split(' ').filter(|w| w.starts_with('-')).collect();
        assert_eq!(options, ["--assume-yes", "--no-reboot-check", "--no-unreported-check", "--no-security-fix"], "{line}");
        for never in ["--no-metadata-check", "--no-remote-check", "--force", "--allow-", "--ignore-", "--disable-ssl"] {
            assert!(!line.contains(never), "{never} in {line}");
        }
    }

    #[test]
    fn a_package_apt_does_not_know_is_asked_for_again_once_the_lists_are_fetched() {
        use std::cell::Cell;
        let unknown = || Err::<String, String>("E: Unable to locate package flatpak".into());
        let (asked, fetched) = (Cell::new(0), Cell::new(0));
        let answer = super::knowing_the_lists(
            || { asked.set(asked.get() + 1); if fetched.get() == 0 { unknown() } else { Ok("Inst flatpak".into()) } },
            || { fetched.set(fetched.get() + 1); Ok(()) });
        assert_eq!((answer, asked.get(), fetched.get()), (Ok("Inst flatpak".to_string()), 2, 1));
        for first in [Ok("Inst flatpak".to_string()), Err("E: Could not get lock".to_string())] {
            let fetched = Cell::new(false);
            assert_eq!(super::knowing_the_lists(|| first.clone(), || { fetched.set(true); Ok(()) }), first);
            assert!(!fetched.get());
        }
        let asked = Cell::new(0);
        assert!(super::knowing_the_lists(|| { asked.set(asked.get() + 1); unknown() }, || Ok(())).unwrap_err().contains("Unable to locate"));
        assert_eq!(asked.get(), 2);
        assert_eq!(super::knowing_the_lists(unknown, || Err("no network".into())), Err("no network".into()));
    }

    use super::valid_device_id;
    use crate::admin::stand_in::StandIn;

    #[test]
    fn the_version_to_keep_is_only_ever_a_whole_installed_one() {
        use super::installed_version_in as read;
        assert_eq!(read("ii \t1:0.9.0~beta1+fix2"), Some("1:0.9.0~beta1+fix2".into()));
        assert_eq!(read("ii \t1.0.16\n"), Some("1.0.16".into()));
        assert_eq!(read("rc \t1.0.16"), None, "removed, with only its settings left");
        assert_eq!(read("iU \t1.0.16"), None, "half put in");
        assert_eq!(read("ii \t"), None);
        assert_eq!(read("ii \t1.0 --allow-downgrades"), None, "nothing but a version reaches apt");
        assert_eq!(read(""), None);
    }

    #[test]
    fn device_ids() {
        assert!(valid_device_id("1e4fa9cea0b89e613370cf9657ffa0b6d3f37fec"));
        assert!(!valid_device_id("1E4FA9CEA0B89E613370CF9657FFA0B6D3F37FEC"));
        assert!(!valid_device_id("1e4fa9cea0b89e613370cf9657ffa0b6d3f37fe"));
        assert!(!valid_device_id("1e4fa9cea0b89e613370cf9657ffa0b6d3f37fec0"));
        assert!(!valid_device_id("b5f7dcc1-568c-50f8-a4dd-e39d1f93fda1"));
        assert!(!valid_device_id("--allow-older-000000000000000000000000000"));
        assert!(!valid_device_id("1e4fa9cea0b89e613370cf9657ffa0b6d3f37fe "));
        assert!(!valid_device_id("1e4fa9cea0b89e613370cf9657ffa0b6d3f37f\n"));
        assert!(!valid_device_id(""));
    }

    #[test]
    fn only_a_named_extra_is_put_in_or_taken_off() {
        let put = |name: &str| super::extra_install(&[name.to_string()]);
        let take = |name: &str| super::extra_remove(&[name.to_string()]);
        let s = StandIn::all_well("extra-refused");
        for bad in ["trindle", "trindle-mcp-", "--purge", "trindle-mcp;ls", "Trindle-mcp", "gimp", ""] {
            assert_eq!(put(bad), Err(crate::toolkit::t!("admin-extra-not-offered").to_string()), "{bad}");
            assert_eq!(take(bad), Err(crate::toolkit::t!("admin-extra-not-offered").to_string()), "{bad}");
        }
        assert!(super::extra_install(&[]).is_err() && super::extra_remove(&["trindle-mcp".into(), "trindle".into()]).is_err());
        assert!(s.ran().is_empty(), "nothing ran for a refusal: {:?}", s.ran());
        drop(s);
        let s = StandIn::all_well("extra-in");
        s.prints("apt-get -s", "Inst trindle-mcp (1:0.9 Trindle)\n");
        assert_eq!(put("trindle-mcp"), Ok(()));
        let ran = s.ran();
        assert!(ran.last().is_some_and(|r| r.starts_with("apt-get -q -y") && r.contains("--no-install-recommends --no-remove") && r.ends_with("install -- trindle-mcp")), "{ran:?}");
        drop(s);
        let s = StandIn::all_well("extra-already");
        s.prints("dpkg-query -W trindle-mcp", "ii \t1:0.9");
        assert_eq!(put("trindle-mcp"), Ok(()));
        assert!(s.ran().is_empty(), "already in: {:?}", s.ran());
        drop(s);
        let s = StandIn::all_well("extra-out-missing");
        assert_eq!(take("trindle-mcp"), Err(crate::toolkit::t!("admin-package-not-installed").to_string()));
        drop(s);
        let s = StandIn::all_well("extra-out-more");
        s.prints("dpkg-query -W trindle-mcp", "ii \t1:0.9");
        s.prints("apt-get -s", "Purg trindle-mcp [1:0.9]\nPurg trindle [1:0.9]\n");
        assert!(take("trindle-mcp").unwrap_err().contains("trindle-mcp, trindle"));
        assert!(s.ran().is_empty(), "{:?}", s.ran());
        drop(s);
        let s = StandIn::all_well("extra-out");
        s.prints("dpkg-query -W trindle-mcp", "ii \t1:0.9");
        s.prints("apt-get -s", "Purg trindle-mcp [1:0.9]\n");
        assert_eq!(take("trindle-mcp"), Ok(()));
        assert!(s.ran().last().is_some_and(|r| r.ends_with("purge -- trindle-mcp")), "{:?}", s.ran());
    }

    #[test]
    fn an_install_refused_twice_says_why_it_was_refused_first() {
        let s = StandIn::new("apt-install", |argv| {
            if argv.contains(&"install") { Err("E: Unable to locate package made-up-package".into()) } else { Err("E: The lists could not be fetched.".into()) }
        });
        assert_eq!(super::apt_install(&["made-up-package"]), Err("E: Unable to locate package made-up-package; E: The lists could not be fetched.".to_string()));
        assert_eq!(s.ran().len(), 2, "{:?}", s.ran());
        drop(s);
        let mut tries = 0;
        let s = StandIn::new("apt-install-again", move |argv| {
            tries += usize::from(argv.contains(&"install"));
            if argv.contains(&"install") && tries == 1 { Err("E: Unable to locate package made-up-package".into()) } else { Ok(()) }
        });
        assert_eq!(super::apt_install(&["made-up-package"]), Ok(()));
        assert_eq!(s.ran().len(), 3);
    }
}
