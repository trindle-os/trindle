//! Auto update for the person's own apps and plugins (common/auto_update.rs), run once a day by the person's timer as `trindle-boxed --auto-update`.

use crate::common::stopping::Stop;
use crate::common::updating::{self, Hold, Who};
use crate::common::{auto_update, held::Held, run, update_checks};
use crate::plugins::{self, catalogue};

const WAIT_FOR_TURN: std::time::Duration = std::time::Duration::from_secs(3600);

const FLATPAK: [&str; 5] = ["flatpak", "update", "--user", "-y", "--noninteractive"];

fn runs(switch_on: bool, checks_on: bool) -> bool {
    switch_on && checks_on
}

pub fn main() -> i32 {
    if !runs(auto_update::on(), update_checks::on()) {
        return 0;
    }
    let Some(hold) = updating::begin_waiting(Who::Boxes, WAIT_FOR_TURN) else {
        eprintln!("trindle-boxed: other updates were still going in, so today's auto update is left for tomorrow");
        return 0;
    };
    if crate::common::flatpak_on::installed() {
        run::text(&FLATPAK);
    }
    plugins_in(hold);
    0
}

fn plugins_in(hold: Hold) {
    let installed = plugins::installed();
    if installed.is_empty() {
        return;
    }
    let held = Held::read();
    let offers = catalogue::offers_to_count(catalogue::INDEX_FRESH);
    for (mine, offer) in catalogue::updates_for(&installed, &offers) {
        if held.plugin(&mine.id) || !catalogue::said_to_ask_more(&mine, &offer).is_empty() {
            continue;
        }
        let offer = catalogue::freshest(offer);
        // A failure is silent: the next day tries again, and Apps still shows what waits.
        let _ = catalogue::fetch_update_unseen(&offer, &plugins::folders(), &Stop::default());
    }
    drop(hold);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_runs_only_with_the_switch_on_and_checking_allowed() {
        assert!(runs(true, true));
        assert!(!runs(false, true), "switched off: nothing runs");
        assert!(!runs(true, false), "Check for updates off: nothing is asked of the network by itself");
    }

    #[test]
    fn it_asks_for_no_password_and_never_touches_firmware_debian_or_trindle() {
        let code = crate::common::source::code(include_str!("auto_update.rs"));
        let code = code.split_once("#[cfg(test)]").unwrap().0;
        for never in ["pkexec", "polkit", "sudo", "fwupd", "firmware", "apt", "dpkg", "admin_helper", "Dial", "begin(Who::Apps)"] {
            assert!(!code.contains(never), "the person's auto update has no {never}");
        }
        assert!(FLATPAK.contains(&"--user") && FLATPAK.contains(&"--noninteractive"), "{FLATPAK:?}: her own installation, with no question");
        assert!(code.contains("begin_waiting(Who::Boxes"), "it takes Apps' one turn first");
        assert!(code.contains("held.plugin(") && code.contains("said_to_ask_more"), "held and plugins that ask for more are left");
    }

    #[test]
    fn the_timer_runs_it_quietly_and_only_when_the_person_is_there() {
        let service = include_str!("../../system/systemd/trindle-auto-update-user.service");
        assert!(service.contains("ExecStart=/usr/bin/trindle-boxed --auto-update") && service.contains("Nice=19") && service.contains("IOSchedulingClass=idle"));
        assert!(include_str!("boxed/first_apps.rs").contains("\"--auto-update\" => return crate::store::auto_update::main()"));
    }

    #[test]
    fn switching_it_has_its_own_action_and_its_words_in_every_language() {
        let policy = include_str!("../../system/polkit/org.trindle.admin.policy");
        let block = policy.split("<action ").find(|b| b.starts_with("id=\"org.trindle.admin.auto-update\"")).expect("its own action");
        assert!(block.contains("exec.argv1\">auto-update<") && block.contains("<allow_any>no</allow_any>") && block.contains("<allow_inactive>no</allow_inactive>"), "{block}");
        let lang = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("share/lang");
        let mut seen = 0;
        for dir in std::fs::read_dir(&lang).unwrap().flatten() {
            let name = dir.file_name().to_string_lossy().into_owned();
            if name == "en-US" || name == "en-GB-oxendict" {
                continue;
            }
            let text = std::fs::read_to_string(dir.path().join("polkit.ftl")).unwrap();
            for key in ["polkit-step-auto-update-on", "polkit-step-auto-update-off"] {
                let line = text.lines().find(|l| l.starts_with(&format!("{key} = "))).unwrap_or_else(|| panic!("{name}: {key}"));
                assert!(line.len() > key.len() + 5 && !line.contains('\u{2014}'), "{name}: {line}");
            }
            let store = std::fs::read_to_string(dir.path().join("store-updates.ftl")).unwrap();
            for key in ["store-upd-card-auto", "store-upd-auto-off"] {
                assert!(store.lines().any(|l| l.starts_with(&format!("{key} = "))), "{name}: {key}");
            }
            let keys = |t: &str| t.lines().filter_map(|l| l.split_once(" =").filter(|(k, _)| k.starts_with("polkit-")).map(|(k, _)| k.to_string())).collect::<std::collections::BTreeSet<_>>();
            let english = keys(&std::fs::read_to_string(lang.join("en/polkit.ftl")).unwrap());
            let have = keys(&text);
            let missing: Vec<_> = english.difference(&have).collect();
            assert!(missing.is_empty(), "{name} lacks polkit words: {missing:?}");
            seen += 1;
        }
        assert_eq!(seen, 17, "English and the sixteen others");
    }
}
