//! The one switch "Auto update", kept in trindle.conf as "yes" or "no" and on for every new install.

use std::path::Path;

use super::files::{default_setting, read_env, trindle_conf, update_env};
use super::update_checks::enabled;

pub const KEY: &str = "auto_update";

pub const APT_OFF: &str = "/etc/apt/apt.conf.d/55trindle-no-auto-update";

pub const APT_OFF_TEXT: &str = "// Auto update is off in Trindle. Debian's security updates are not affected.\n";

pub fn on() -> bool {
    on_with(on_in(&trindle_conf()), !Path::new(APT_OFF).exists(), super::update_checks::on_system_wide())
}

pub fn on_with(setting: bool, marker_absent: bool, checks_on: bool) -> bool {
    setting && marker_absent && checks_on
}

pub const SAFE_BATTERY: u32 = 50;

pub fn power_allows(on_battery: bool, percent: Option<u32>) -> bool {
    !on_battery || percent.is_some_and(|p| p >= SAFE_BATTERY)
}

pub fn on_in(conf: &Path) -> bool {
    enabled(read_env(conf).get(KEY).map_or(default_setting(KEY), String::as_str))
}

pub fn set(on: bool) -> std::io::Result<()> {
    set_in(&trindle_conf(), on)
}

pub fn set_in(conf: &Path, on: bool) -> std::io::Result<()> {
    update_env(conf, &[(KEY, Some(if on { "yes" } else { "no" }))])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_for_a_new_install_and_off_with_its_own_switch() {
        let dir = std::env::temp_dir().join(format!("trindle-auto-update-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let conf = dir.join("trindle.conf");
        let _ = std::fs::remove_file(&conf);
        assert!(on_in(&conf), "on by default");
        set_in(&conf, false).unwrap();
        assert!(!on_in(&conf));
        assert_eq!(read_env(&conf).get(KEY).map(String::as_str), Some("no"));
        set_in(&conf, true).unwrap();
        assert!(on_in(&conf));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_card_is_on_only_when_the_systems_part_is_too() {
        assert!(on_with(true, true, true));
        assert!(!on_with(true, false, true), "the system's marker says off");
        assert!(!on_with(true, true, false), "Check for updates is off for the system");
        assert!(!on_with(false, true, true));
        let code = crate::common::source::code(include_str!("auto_update.rs"));
        assert!(code.contains("!Path::new(APT_OFF).exists()") && code.contains("on_system_wide()"), "the card reads the system's markers");
    }

    #[test]
    fn nothing_installs_on_a_low_battery_and_anything_does_on_mains() {
        assert!(power_allows(false, None) && power_allows(false, Some(3)));
        assert!(power_allows(true, Some(SAFE_BATTERY)) && power_allows(true, Some(100)));
        assert!(!power_allows(true, Some(SAFE_BATTERY - 1)));
        assert!(!power_allows(true, None), "a battery that cannot be read is not trusted");
    }

    #[test]
    fn it_is_not_the_security_switch_or_the_check_switch() {
        let dir = std::env::temp_dir().join(format!("trindle-auto-update-other-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let conf = dir.join("trindle.conf");
        let _ = std::fs::remove_file(&conf);
        set_in(&conf, false).unwrap();
        assert!(super::super::security_updates::switch_on_in(&conf), "security fixes stay on");
        assert!(super::super::update_checks::on_in(&conf));
        super::super::security_updates::set_in(&conf, false).unwrap();
        assert!(!on_in(&conf), "and the other way round");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_marker_is_read_after_the_others_and_changes_only_this_switch() {
        assert_eq!(APT_OFF_TEXT.lines().count(), 1);
        assert!(APT_OFF_TEXT.starts_with("//"), "a comment: apt's own jobs and the security fixes run on");
        assert!(APT_OFF > super::super::security_updates::APT_OFF);
        assert_ne!(APT_OFF, super::super::update_checks::APT_OFF);
        let shipped = include_str!("../../tools/system-files.sh");
        assert!(!shipped.contains("55trindle-no-auto-update"), "nothing ships the marker: new installs have it on");
    }
}
