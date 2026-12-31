//! Approving a driver's key.

use crate::toolkit::t;

pub const HELP: &str = "secure-boot-key";

pub const DKMS_KEY: &str = "/var/lib/dkms/mok.pub";

pub fn secure_boot() -> bool {
    std::fs::read("/sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c")
        .ok().and_then(|b| b.last().copied()) == Some(1)
}

pub fn fits_blue_screen(password: &str) -> bool {
    (1..=64).contains(&password.len()) && password.bytes().all(|b| b.is_ascii_alphanumeric())
}

pub fn test_command(key: &str) -> [&str; 3] {
    ["mokutil", "--test-key", key]
}

pub fn queue_command(key: &str) -> [&str; 3] {
    ["mokutil", "--import", key]
}

pub fn pending_command() -> [&'static str; 2] {
    ["mokutil", "--list-new"]
}

pub fn revoke_command() -> [&'static str; 2] {
    ["mokutil", "--revoke-import"]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lead {
    Nvidia,
    AddOnDriver,
}

pub struct Notice {
    pub why: &'static str,
    pub steps: Vec<&'static str>,
    pub missed: &'static str,
}

pub fn steps() -> Vec<&'static str> {
    vec![t!("key-enrol-step1"), t!("key-enrol-step2"), t!("key-enrol-step3"), t!("key-enrol-step4"), t!("key-enrol-step5")]
}

pub fn before_restart(lead: Lead) -> Notice {
    let why = match lead {
        Lead::Nvidia => t!("key-enrol-why-nvidia"),
        Lead::AddOnDriver => t!("key-enrol-why-addon"),
    };
    Notice { why, steps: steps(), missed: t!("key-enrol-missed") }
}

#[cfg(test)]
pub const LEADS: [Lead; 2] = [Lead::Nvidia, Lead::AddOnDriver];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_path_gives_the_same_steps_first_in_the_screens_order() {
        for lead in LEADS {
            let n = before_restart(lead);
            assert_eq!(n.steps.len(), 5, "{lead:?}");
            assert!(n.why.contains("before restarting"), "{lead:?}");
            let all = n.steps.join(" ");
            assert!(all.contains("letters and numbers"));
            assert!(all.contains("American keyboard"));
            assert!(all.contains("about 10 seconds"));
            let at = |w: &str| all.find(w).unwrap_or_else(|| panic!("{w}"));
            assert!(at("Enroll MOK") < at("Continue") && at("Continue") < at("Yes") && at("Yes") < at("type the password") && at("type the password") < at("Reboot"));
            assert!(!n.steps[0].to_lowercase().contains("restart"), "the password comes before the restart");
            assert!(n.steps[1].starts_with("Restart"));
        }
        let why: Vec<_> = LEADS.iter().map(|l| before_restart(*l).why).collect();
        assert_ne!(why[0], why[1]);
    }

    #[test]
    fn nothing_but_this_module_and_its_words_names_mokutil() {
        fn scan(dir: &std::path::Path, hits: &mut Vec<String>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    scan(&p, hits);
                } else if matches!(p.extension().and_then(|x| x.to_str()), Some("rs" | "ftl" | "sh")) {
                    let name = p.file_name().unwrap().to_string_lossy().to_string();
                    if name != "key_enrolment.rs" && name != "key-enrolment.ftl" && std::fs::read_to_string(&p).unwrap_or_default().contains("mokutil") {
                        hits.push(p.display().to_string());
                    }
                }
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut hits = Vec::new();
        for d in ["src", "share/lang/en", "tools", "system"] {
            scan(&root.join(d), &mut hits);
        }
        assert!(hits.is_empty(), "these lead to a key without the steps first: {hits:?}");
    }
}
