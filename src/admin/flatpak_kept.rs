//! Flatpak that an older Trindle brought with it stays through an upgrade, and comes back where its apps are still there.

use std::path::Path;

use super::{at, flatpak, gone, packages, reading, replace, Outcome};

struct Kept {
    file: &'static str,
    text: &'static str,
    names: &'static [&'static str],
}

pub const KEEP: &str = "/etc/apt/apt.conf.d/54trindle-keep-flatpak";
const FLATPAK: Kept = Kept { file: KEEP, text: include_str!("../../system/apt/54trindle-keep-flatpak"), names: &[flatpak::PACKAGES[0], "gvfs-fuse", "gvfs-backends"] };
const TERMINAL: Kept = Kept { file: "/etc/apt/apt.conf.d/55trindle-keep-terminal", text: include_str!("../../system/apt/55trindle-keep-terminal"), names: &["gnome-terminal"] };
const ALL: [&Kept; 2] = [&FLATPAK, &TERMINAL];
const AUTO: [&str; 2] = ["apt-mark", "showauto"];
const SYSTEM_APPS: &str = "/var/lib/flatpak/app";
const HOME_APPS: &str = ".local/share/flatpak/app";
pub const LOOKED: &str = "/var/lib/trindle/flatpak-looked";

fn brought(auto: &str, names: &[&str]) -> bool {
    auto.lines().any(|l| names.contains(&l.trim()))
}

pub(super) fn keep(args: &[String]) -> Outcome {
    if !args.is_empty() {
        return Err("usage: trindle-admin flatpak-keep".into());
    }
    for kept in ALL {
        let mut ask = AUTO.to_vec();
        ask.extend(kept.names);
        if packages::installed_version(kept.names[0]).is_some() && brought(&reading(&ask), kept.names) {
            replace(&at(kept.file), kept.text.as_bytes(), 0o644)?;
        }
    }
    Ok(())
}

pub(super) fn let_go() -> Outcome {
    gone(&at(KEEP))
}

fn holds_something(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|mut entries| entries.next().is_some())
}

fn apps_here() -> bool {
    holds_something(&at(SYSTEM_APPS)) || flatpak::homes().iter().any(|home| holds_something(&at(home).join(HOME_APPS)))
}

pub(super) fn looked() -> Outcome {
    let mark = at(LOOKED);
    if let Some(dir) = mark.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    replace(&mark, b"", 0o644)
}

pub(super) fn put_back() -> Outcome {
    if at(LOOKED).exists() {
        return Ok(());
    }
    if packages::installed_version(FLATPAK.names[0]).is_none() && apps_here() {
        let with_it: Vec<&str> = FLATPAK.names[1..].iter().copied().filter(|n| packages::installed_version(n).is_none()).collect();
        if !with_it.is_empty() {
            packages::install_taking_nothing_away(&with_it)?;
        }
        flatpak::on(&[])?;
    }
    looked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::admin::stand_in::StandIn;

    const HERE: &str = "ii \t1.16.6-1";

    #[test]
    fn flatpak_an_older_trindle_brought_is_kept_and_one_chosen_or_absent_is_left_alone() {
        let s = StandIn::all_well("flatpak-keep-brought");
        std::fs::create_dir_all(s.path(KEEP).parent().unwrap()).unwrap();
        s.prints("dpkg-query -W flatpak", HERE);
        s.prints("apt-mark showauto", "flatpak\ngvfs-fuse\n");
        assert_eq!(keep(&[]), Ok(()));
        let text = std::fs::read_to_string(s.path(KEEP)).expect("the setting was written");
        for name in FLATPAK.names {
            assert!(text.contains(&format!("APT::NeverAutoRemove:: \"^{name}$\";")), "{text}");
        }
        assert!(text.starts_with("//") && text.lines().count() == 1 + FLATPAK.names.len(), "{text}");
        assert!(!s.path(TERMINAL.file).exists(), "a terminal that is not here was kept");
        assert_eq!(let_go(), Ok(()));
        assert!(!s.path(KEEP).exists());
        assert_eq!(let_go(), Ok(()), "taking away what is not there is no fault");
        assert!(keep(&["x".to_string()]).is_err());
    }

    #[test]
    fn what_came_with_a_flatpak_the_person_chose_is_kept_too() {
        let s = StandIn::all_well("flatpak-keep-chosen-with-friends");
        std::fs::create_dir_all(s.path(KEEP).parent().unwrap()).unwrap();
        s.prints("dpkg-query -W flatpak", HERE);
        s.prints("apt-mark showauto", "gvfs-fuse\n");
        assert_eq!(keep(&[]), Ok(()));
        assert!(std::fs::read_to_string(s.path(KEEP)).is_ok_and(|t| t.contains("^gvfs-fuse$")), "gvfs-fuse was left to the tidy-up");
    }

    #[test]
    fn the_terminal_an_older_trindle_brought_is_kept_and_one_the_person_installed_is_theirs() {
        let s = StandIn::all_well("terminal-keep-brought");
        std::fs::create_dir_all(s.path(TERMINAL.file).parent().unwrap()).unwrap();
        s.prints("dpkg-query -W gnome-terminal", HERE);
        s.prints("apt-mark showauto gnome-terminal", "gnome-terminal\n");
        assert_eq!(keep(&[]), Ok(()));
        let text = std::fs::read_to_string(s.path(TERMINAL.file)).expect("the setting was written");
        assert!(text.contains("APT::NeverAutoRemove:: \"^gnome-terminal$\";") && text.lines().count() == 2, "{text}");
        assert!(!s.path(KEEP).exists(), "Flatpak that is not here was kept");
        drop(s);
        let s = StandIn::all_well("terminal-keep-chosen");
        s.prints("dpkg-query -W gnome-terminal", HERE);
        s.prints("apt-mark showauto gnome-terminal", "");
        assert_eq!(keep(&[]), Ok(()));
        assert!(!s.path(TERMINAL.file).exists(), "the setting was written for a terminal the person installed");
    }

    #[test]
    fn the_package_asks_the_rule_as_it_is_set_up_and_the_tidy_up_asks_it_first() {
        let script = include_str!("../../tools/deb/postinst");
        assert!(script.contains("trindle-admin flatpak-keep ||"), "the package no longer keeps Flatpak through an upgrade");
        let tidy = crate::common::source::code(include_str!("packages.rs"));
        let (keep, remove) = (tidy.find("flatpak_kept::keep(&[])?").expect("the tidy-up asks the rule"), tidy.find("protected::autoremove_argv(false)").expect("the tidy-up"));
        assert!(keep < remove, "the tidy-up ran before the rule");
    }

    #[test]
    fn nothing_is_written_for_a_flatpak_the_person_chose_or_on_a_computer_without_it() {
        for (tag, installed, auto) in [("flatpak-keep-chosen", HERE, ""), ("flatpak-keep-none", "", "flatpak\n"),
                                       ("flatpak-keep-removed", "rc \t1.16.6-1", "flatpak\n"), ("flatpak-keep-lookalike", HERE, "flatpak-builder\nxflatpak\n")] {
            let s = StandIn::all_well(tag);
            s.prints("dpkg-query -W flatpak", installed);
            s.prints("apt-mark showauto", auto);
            assert_eq!(keep(&[]), Ok(()), "{tag}");
            assert!(!s.path(KEEP).exists(), "{tag}: the setting was written");
        }
    }

    fn installs(s: &StandIn) -> bool {
        s.ran().iter().any(|c| c.contains("install") && c.contains("flatpak"))
    }

    fn hit(tag: &str, place: &str) -> StandIn {
        let s = StandIn::all_well(tag);
        s.write("/etc/passwd", b"john:x:1000:1000::/home/john:/bin/bash\n");
        s.prints("dpkg-query -W -f=${Package}", "bash\tii \n");
        s.prints("dpkg-query -W", "");
        s.prints("apt-get -s", "Inst flatpak (1.16 Debian)\nInst p11-kit (0.25 Debian)\n");
        s.write(place, b"x");
        s
    }

    const JOHNS: &str = "/home/john/.local/share/flatpak/app/org.example.App/x";

    #[test]
    fn flatpak_comes_back_once_where_its_apps_are_and_it_is_not() {
        for place in [JOHNS, "/var/lib/flatpak/app/org.example.App/x"] {
            let s = hit("flatpak-back-apps", place);
            assert_eq!(put_back(), Ok(()), "{place}");
            assert!(installs(&s), "{place}: Flatpak was not put back: {:?}", s.ran());
            assert!(s.ran().iter().any(|c| c.contains("install") && c.ends_with("-- gvfs-fuse gvfs-backends")), "{place}: what came with Flatpak was not put back: {:?}", s.ran());
            assert!(s.path(LOOKED).exists(), "{place}: the look was not marked as made");
            let ran = s.ran().len();
            assert_eq!(put_back(), Ok(()));
            assert_eq!(s.ran().len(), ran, "{place}: a second update looked again");
        }
    }

    #[test]
    fn nothing_comes_back_with_no_app_or_with_flatpak_here_and_the_look_is_made_once() {
        let s = StandIn::all_well("flatpak-back-empty");
        s.write("/etc/passwd", b"john:x:1000:1000::/home/john:/bin/bash\n");
        s.prints("dpkg-query -W flatpak", "");
        std::fs::create_dir_all(s.path("/home/john/.local/share/flatpak/app")).unwrap();
        std::fs::create_dir_all(s.path("/var/lib/flatpak/app")).unwrap();
        assert_eq!(put_back(), Ok(()));
        assert!(!installs(&s) && s.path(LOOKED).exists(), "empty folders counted as apps, or the look was not marked: {:?}", s.ran());
        s.write(JOHNS, b"x");
        assert_eq!(put_back(), Ok(()));
        assert!(!installs(&s), "a folder made after the look had Flatpak installed: {:?}", s.ran());
        drop(s);

        let s = StandIn::all_well("flatpak-back-here");
        s.write("/etc/passwd", b"john:x:1000:1000::/home/john:/bin/bash\n");
        s.prints("dpkg-query -W flatpak", HERE);
        s.write(JOHNS, b"x");
        assert_eq!(put_back(), Ok(()));
        assert!(!installs(&s) && s.path(LOOKED).exists(), "Flatpak that is here was installed again: {:?}", s.ran());
    }

    #[test]
    fn a_home_that_is_no_accounts_brings_nothing_back() {
        let s = hit("flatpak-back-stray", "/home/gone/.local/share/flatpak/app/org.example.App/x");
        assert_eq!(put_back(), Ok(()));
        assert!(!installs(&s), "a home with no account had Flatpak installed: {:?}", s.ran());
    }

    #[test]
    fn flatpak_the_person_removed_stays_removed() {
        let s = hit("flatpak-back-switched-off", JOHNS);
        assert_eq!(looked(), Ok(()), "what switching Flatpak off does");
        assert_eq!(put_back(), Ok(()));
        assert!(!installs(&s), "Flatpak came back after it was switched off: {:?}", s.ran());
        drop(s);

        let s = hit("flatpak-back-by-hand", JOHNS);
        assert_eq!(put_back(), Ok(()));
        let ran = s.ran().len();
        assert_eq!(put_back(), Ok(()));
        assert_eq!(s.ran().len(), ran, "Flatpak removed by hand came back at the next update");
        let off = crate::common::source::code(include_str!("flatpak.rs"));
        assert!(off.contains("super::flatpak_kept::looked()?;"), "switching Flatpak off no longer marks the look as made");
    }

    #[test]
    fn what_came_with_flatpak_goes_in_before_flatpak_itself() {
        let s = hit("flatpak-back-order", JOHNS);
        assert_eq!(put_back(), Ok(()));
        let ran = s.ran();
        let at = |ends: &str| ran.iter().position(|c| c.contains("install") && c.ends_with(ends)).unwrap_or_else(|| panic!("{ends} was not installed: {ran:?}"));
        assert!(at("-- gvfs-fuse gvfs-backends") < at("-- flatpak p11-kit"), "Flatpak went in first: {ran:?}");
    }

    #[test]
    fn an_install_that_failed_is_tried_at_the_next_update() {
        let s = StandIn::failing("flatpak-back-offline", "apt-get", "E: no network");
        s.write("/etc/passwd", b"john:x:1000:1000::/home/john:/bin/bash\n");
        s.prints("dpkg-query -W -f=${Package}", "bash\tii \n");
        s.prints("dpkg-query -W", "");
        s.prints("apt-get -s", "Inst flatpak (1.16 Debian)\n");
        s.write(JOHNS, b"x");
        assert!(put_back().is_err());
        assert!(!s.path(LOOKED).exists(), "a failed install was marked as the look made, so it would never be tried again");
    }
}
