//! What the administrator's password box says it is for.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::common::refused::ADMIN_ACTION;
use crate::toolkit::t;

pub const FOR: &str = "--for";
const NAMES_KEPT: usize = 200;
const NAMES_SHOWN: usize = 6;
const NAME_LONGEST: usize = 64;
const COMMAND_LONGEST: usize = 80;

pub const STEP_ACTIONS: [(&str, &str); 19] = [("add-person", "add"), ("change-password", "password"), ("administrator", "admin"),
    ("sharing-password", "smb-password"), ("chip-new-password", "chip-new-password"), ("chip-move", "chip-move"), ("chip-reseal", "chip-reseal"),
    ("chip-code", "chip-code"), ("sharing-setup", "sharing-setup"), ("delete-person", "delete"), ("auto-login-on", "auto-login-on"),
    ("hands-keep", "hands-keep"), ("snapshot-delete", "snapshot-delete"), ("snapshot-restore", "snapshot-restore"),
    ("snapshot-forget-set-aside", "snapshot-forget-set-aside"), ("home-snapshots-clear", "home-snapshots-clear"),
    ("chip-repair", "chip-repair"), ("auto-update", "auto-update"), ("ask", "ask")];

pub fn step_fits(action: &str, step: &str) -> bool {
    match action.strip_prefix(ADMIN_ACTION) {
        Some("") => true,
        Some(rest) => rest.strip_prefix('.').is_some_and(|name| STEP_ACTIONS.contains(&(name, step))),
        None => false,
    }
}

static UPGRADES: Mutex<Vec<String>> = Mutex::new(Vec::new());
static DEVICES: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

pub fn remember_upgrades(names: &[String]) {
    if let Ok(mut held) = UPGRADES.lock() {
        *held = names.to_vec();
    }
}

pub fn remember_devices(devices: Vec<(String, String)>) {
    if let Ok(mut held) = DEVICES.lock() {
        *held = devices;
    }
}

pub fn with_names(args: &[&str]) -> Vec<String> {
    let mut all: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let names: Vec<String> = match args {
        ["apt-upgrade", ..] | ["apt-upgrade-debian"] => UPGRADES.lock().map(|u| u.clone()).unwrap_or_default(),
        ["firmware-update", ids @ ..] => DEVICES.lock().ok()
            .map(|d| ids.iter().filter_map(|id| d.iter().find(|(i, _)| i == id).map(|(_, n)| n.clone())).collect()).unwrap_or_default(),
        _ => Vec::new(),
    };
    if !names.is_empty() {
        all.push(FOR.into());
        all.extend(names.into_iter().take(NAMES_KEPT));
    }
    all
}

pub fn split_names(args: &[String]) -> (&[String], &[String]) {
    match args.iter().position(|a| a == FOR) {
        Some(at) => (&args[..at], &args[at + 1..]),
        None => (args, &[]),
    }
}

fn clean(word: &str) -> String {
    word.chars().filter(|c| !c.is_control()).take(NAME_LONGEST).collect::<String>().trim().to_string()
}

fn last_part(word: &str) -> String {
    clean(word.trim_end_matches('/').rsplit('/').next().unwrap_or(word))
}

fn upper_first(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

fn listed(names: &[String]) -> String {
    let shown = crate::common::words_list::names(&names[..names.len().min(NAMES_SHOWN)]);
    match names.len().saturating_sub(NAMES_SHOWN) {
        0 => shown,
        n => t!("polkit-names-more", names = shown, n = n),
    }
}

struct Step<'a> {
    args: &'a [String],
    name: Option<String>,
    on: bool,
    shown: usize,
    listed: String,
}

impl Step<'_> {
    fn arg(&self, i: usize) -> Option<String> {
        self.args.get(i).map(|a| clean(a)).filter(|a| !a.is_empty())
    }
}

pub fn said(step: &str, given: &[String]) -> Option<String> {
    let (args, names) = split_names(given);
    let names: Vec<String> = names.iter().map(|n| clean(n)).filter(|n| !n.is_empty()).collect();
    let called: Vec<String> = names.iter().enumerate().map(|(i, n)| if i < NAMES_SHOWN && STEPS_OF_PACKAGES.contains(&step) { app_called(n) } else { n.clone() }).collect();
    let s = Step { args, name: args.first().map(|a| clean(a)).filter(|a| !a.is_empty()), on: args.last().map(String::as_str) == Some("on"), shown: names.len(), listed: listed(&called) };
    let said = match said_accounts(step, &s).or_else(|| said_system(step, &s)).or_else(|| said_storage(step, &s)) {
        Some(said) => said,
        None if INTERNAL.contains(&step) => t!("polkit-step-internal").into(),
        None => return None,
    };
    if step == "apt-upgrade" && !args.is_empty() {
        return Some(format!("{said}\n{}", t!("polkit-step-firmware-update")));
    }
    Some(said.to_string())
}

fn said_accounts(step: &str, s: &Step) -> Option<String> {
    let (args, name, shown, listed) = (s.args, s.name.clone(), s.shown, s.listed.clone());
    Some(match step {
        "add" => t!("polkit-step-add", name = name?),
        "password" => t!("polkit-step-password", name = name?),
        "admin" if args.get(1).map(String::as_str) == Some("yes") => t!("polkit-step-admin-on", name = name?),
        "admin" => t!("polkit-step-admin-off", name = name?),
        "delete" => t!("polkit-step-delete", name = name?),
        "face" if args.get(1).map(String::as_str) == Some("remove") => t!("polkit-step-face-remove", name = name?),
        "face" => t!("polkit-step-face", name = name?),
        "hands-keep" | "hands-drop" if args.first().map(String::as_str) == Some(trindle_shared::hands_record::CLICKING_HELPER) => {
            if step == "hands-keep" { t!("polkit-step-hands-clicker") } else { t!("polkit-step-hands-clicker-off") }.into()
        }
        "hands-keep" if args.first().map(String::as_str) == Some(trindle_shared::hands_record::CONTROL_AND_CAPTURE) => {
            use crate::common::password_ask::Guard;
            let id = s.arg(1)?;
            format!("{}\n{}", Guard::Control.title(&id)?, Guard::Capture.title(&id)?)
        }
        "hands-keep" => t!("polkit-step-hands-plugin", name = s.arg(1)?),
        "hands-drop" => t!("polkit-step-hands-plugin-drop", name = s.arg(1)?),
        "auto-login-on" => t!("polkit-step-auto-login-on", name = name?),
        "auto-login" => t!("polkit-step-auto-login-off", name = name?),
        "ask" => crate::common::password_ask::Guard::of(&s.arg(0)?)?.title(&s.arg(1).unwrap_or_default())?,
        "chip-reseal" => t!("polkit-step-chip-reseal").into(),
        "chip-move" => t!("polkit-step-chip-move").into(),
        "chip-new-password" => t!("polkit-step-chip-new-password").into(),
        "chip-code" => t!("polkit-step-chip-code").into(),
        "chip-repair" => t!("polkit-step-chip-repair").into(),
        "locale" => t!("polkit-step-locale", name = clean(name?.split('.').next().unwrap_or_default())),
        "locale-remove" => t!("polkit-step-locale-remove", name = clean(name?.split('.').next().unwrap_or_default())),
        "hostname" => t!("polkit-step-hostname", name = name?),
        "driver-take" => t!("polkit-step-driver-take").into(),
        "driver-install" => {
            let file = crate::common::password_ask::shown_path(&crate::common::driver::plain(args.get(1)?, 4096));
            let code: String = s.arg(2)?.chars().take(12).collect();
            t!("polkit-step-driver-install", name = name?, file = file, code = code)
        }
        "driver-remove" => t!("polkit-step-driver-remove", name = name?),
        "apt-refresh" => t!("polkit-step-apt-refresh").into(),
        "apt-upgrade" if shown > 0 => t!("polkit-step-apt-upgrade-named", count = shown, names = listed),
        "apt-upgrade" => t!("polkit-step-apt-upgrade").into(),
        "apt-upgrade-debian" if shown > 0 => t!("polkit-step-apt-upgrade-debian-named", count = shown, names = listed),
        "apt-upgrade-debian" => t!("polkit-step-apt-upgrade-debian").into(),
        "apt-upgrade-trindle" => t!("polkit-step-apt-upgrade-trindle").into(),
        "source-add" => t!("polkit-step-source-add", name = source_name(&name?)),
        "source-custom" => t!("polkit-step-source-custom", name = clean(&host_of(&name?))),
        "source-remove" => t!("polkit-step-source-remove", name = source_name(&name?)),
        _ => return None,
    })
}

fn said_system(step: &str, s: &Step) -> Option<String> {
    let (name, on, shown, listed) = (s.name.clone(), s.on, s.shown, s.listed.clone());
    let (args, arg) = (s.args, |i: usize| s.arg(i));
    Some(match step {
        "charge-limit" if on => t!("polkit-step-charge-limit-on").into(),
        "charge-limit" => t!("polkit-step-charge-limit-off").into(),
        "boot-menu" if args.first().map(String::as_str) == Some(crate::common::boot_menu::SHOWN) => t!("polkit-step-boot-menu-shown").into(),
        "boot-menu" => t!("polkit-step-boot-menu-hidden").into(),
        "update-checks" if on => t!("polkit-step-update-checks-on").into(),
        "update-checks" => t!("polkit-step-update-checks-off").into(),
        "security-updates" if on => t!("polkit-step-security-updates-on").into(),
        "security-updates" => t!("polkit-step-security-updates-off").into(),
        "auto-update" if on => t!("polkit-step-auto-update-on").into(),
        "auto-update" => t!("polkit-step-auto-update-off").into(),
        "radio-unblock" if name.as_deref() == Some("bluetooth") => t!("polkit-step-radio-bluetooth").into(),
        "radio-unblock" => t!("polkit-step-radio-wifi").into(),
        "bt-power" if on => t!("polkit-step-radio-bluetooth").into(),
        "bt-power" => t!("polkit-step-bluetooth-off").into(),
        "bt-hide" => t!("polkit-step-bluetooth-hide").into(),
        "firewall-sharing" if on => t!("polkit-step-firewall-sharing-on").into(),
        "firewall-sharing" => t!("polkit-step-firewall-sharing-off").into(),
        "firewall" if on => t!("polkit-step-firewall-on").into(),
        "firewall" => t!("polkit-step-firewall-off").into(),
        "firewall-plugin" => t!("polkit-step-firewall-plugin", name = name?),
        "firewall-plugin-close" => t!("polkit-step-firewall-plugin-close", name = name?),
        "firewall-port" if name.as_deref() == Some("open") => t!("polkit-step-firewall-port-open", name = arg(1)?),
        "firewall-port" => t!("polkit-step-firewall-port-close", name = arg(1)?),
        "firmware-update" if shown > 0 => t!("polkit-step-firmware-update-named", names = listed),
        "firmware-update" => t!("polkit-step-firmware-update").into(),
        "tailscale-on" => t!("polkit-step-tailscale-on").into(),
        "tailscale-off" => t!("polkit-step-tailscale-off").into(),
        "app-remove" | "extra-remove" => t!("polkit-step-remove", name = app_called(&name?)),
        "extra-install" => t!("polkit-step-install", name = app_called(&name?)),
        "flatpak-on" => t!("polkit-step-flatpak-on").into(),
        "flatpak-off" => t!("polkit-step-flatpak-off").into(),
        "wifi-driver-install" => t!("polkit-step-wifi-driver-install").into(),
        "dns-on" => t!("polkit-step-dns-on").into(),
        "dns-off" => t!("polkit-step-dns-off").into(),
        "dns-allow" if name.as_deref() == Some("add") => t!("polkit-step-dns-allow", name = arg(1)?),
        "dns-allow" => t!("polkit-step-dns-block", name = arg(1)?),
        "dns-provider" => t!("polkit-step-dns-provider", name = upper_first(&name?)),
        "plugin-catalogue-restart" => t!("polkit-step-plugin-catalogue-restart").into(),
        _ => return None,
    })
}

fn said_storage(step: &str, s: &Step) -> Option<String> {
    let (name, on) = (s.name.clone(), s.on);
    let (args, arg) = (s.args, |i: usize| s.arg(i));
    Some(match step {
        "snapshot-create" => t!("polkit-step-snapshot-create").into(),
        "snapshot-create-drives" => t!("polkit-reason-drives-snapshot").into(),
        "snapshot-delete" => t!("polkit-step-snapshot-delete", name = name?),
        "snapshot-restore" => t!("polkit-step-snapshot-restore", name = name?),
        "snapshot-forget-set-aside" => t!("polkit-step-snapshot-forget").into(),
        "swap-off" => t!("polkit-reason-drives-swap-off").into(),
        "swap-on" => t!("polkit-reason-drives-swap-on").into(),
        "zram" if on => t!("polkit-step-zram-on").into(),
        "zram" => t!("polkit-step-zram-off").into(),
        "home-snapshots-on" => t!("polkit-step-home-snapshots-on").into(),
        "home-snapshots-off" => t!("polkit-step-home-snapshots-off").into(),
        "home-snapshots-keep" => t!("polkit-step-home-snapshots-keep").into(),
        "home-snapshots-clear" => t!("polkit-step-home-snapshots-clear").into(),
        "split-lock-slowing" if on => t!("polkit-step-split-lock-on").into(),
        "split-lock-slowing" => t!("polkit-step-split-lock-off").into(),
        "games-drive" => t!("polkit-step-games-drive").into(),
        "games-drive-forget" => t!("polkit-step-games-drive-forget").into(),
        "voice-install" => t!("polkit-step-voice-install").into(),
        "voice-remove" => t!("polkit-step-voice-remove").into(),
        "voice-tools-remove" => t!("polkit-step-voice-tools-remove").into(),
        "smb-mount" => t!("polkit-step-mount", name = arg(1)?),
        "nfs-mount" => t!("polkit-step-mount", name = last_part(args.get(1)?)),
        "smb-unmount" => t!("polkit-step-unmount", name = last_part(args.first()?)),
        "smb-unmount-all" => t!("polkit-step-unmount-all").into(),
        "sharing-setup" => t!("polkit-step-sharing-setup").into(),
        "smb-password" => t!("polkit-step-sharing-password").into(),
        "system-read-only" if on => t!("polkit-step-read-only-on").into(),
        "system-read-only" => t!("polkit-step-read-only-off").into(),
        _ => return None,
    })
}

pub const INTERNAL: &[&str] = &["security-update-end", "auto-update-run", "auto-update-end", "charge-apply", "firewall-apply", "firewall-adopt", "flatpak-keep", "flatpak-register", "install-wait",
    "snapshot-finish-restore", "snapshot-limits", "home-snapshots-daily", "sharing-apply", "system-lock", "system-run", "hands-carry", "bt-bonds"];

#[cfg(test)]
pub const STEPS: &[&str] = &["add", "ask", "chip-reseal", "chip-move", "chip-new-password", "chip-code", "chip-repair", "password", "admin", "delete", "face", "hands-keep", "hands-drop", "auto-login", "auto-login-on", "locale", "locale-remove", "hostname", "apt-refresh",
    "apt-upgrade", "apt-upgrade-debian", "apt-upgrade-trindle", "source-add", "source-custom", "source-remove", "charge-limit", "boot-menu",
    "update-checks", "security-updates", "auto-update", "radio-unblock", "bt-power", "bt-hide", "firewall-sharing", "firewall-plugin", "firewall-port", "firewall",
    "firewall-plugin-close", "firmware-update", "tailscale-on", "tailscale-off", "app-remove", "extra-install", "extra-remove",
    "flatpak-on", "flatpak-off", "wifi-driver-install", "driver-take", "driver-install", "driver-remove","dns-on", "dns-off", "dns-allow", "dns-provider",
    "plugin-catalogue-restart", "snapshot-create", "snapshot-create-drives", "swap-off", "zram", "swap-on", "snapshot-delete", "snapshot-restore",
    "snapshot-forget-set-aside", "home-snapshots-on", "home-snapshots-off", "home-snapshots-keep", "home-snapshots-clear", "split-lock-slowing",
    "games-drive", "games-drive-forget", "voice-install", "voice-remove", "voice-tools-remove", "smb-mount", "nfs-mount", "smb-unmount",
    "smb-unmount-all", "sharing-setup", "smb-password", "system-read-only", "security-update-end", "auto-update-run", "auto-update-end", "charge-apply", "firewall-apply",
    "firewall-adopt", "flatpak-keep", "flatpak-register", "install-wait", "snapshot-finish-restore", "snapshot-limits", "home-snapshots-daily", "sharing-apply", "system-lock", "hands-carry", "bt-bonds"];

const STEPS_OF_PACKAGES: [&str; 2] = ["apt-upgrade", "apt-upgrade-debian"];

const LIST_MOST: u64 = 1 << 20;

pub fn app_name(package: &str, root: &std::path::Path, lang: &str) -> String {
    use std::io::Read;
    let found = [format!("{package}.list"), format!("{package}:amd64.list"), format!("{package}:arm64.list")].iter().find_map(|file| {
        let mut text = String::new();
        std::fs::File::open(root.join("var/lib/dpkg/info").join(file)).ok()?.take(LIST_MOST).read_to_string(&mut text).ok()?;
        text.lines().find(|l| l.starts_with("/usr/share/applications/") && l.ends_with(".desktop") && !l.contains(".."))
            .map(|l| root.join(l.trim_start_matches('/')))
    });
    let short = lang.split(['_', '.', '@']).next().unwrap_or("");
    found.and_then(|path| crate::common::keyfile::KeyFile::load(&path).ok()).and_then(|k| {
        [lang.split('.').next().unwrap_or(""), short].iter().filter(|l| !l.is_empty())
            .find_map(|l| k.string("Desktop Entry", &format!("Name[{l}]"))).or_else(|| k.string("Desktop Entry", "Name"))
    }).map(|n| clean(&n)).filter(|n| !n.is_empty()).unwrap_or_else(|| clean(package))
}

fn app_called(package: &str) -> String {
    #[cfg(test)]
    return tests::HERE.with(|h| app_name(package, &h.borrow(), "C"));
    #[cfg(not(test))]
    app_name(package, std::path::Path::new("/"), &std::env::var("LANG").unwrap_or_default())
}

fn source_name(id: &str) -> String {
    crate::common::sources::known(id).map(|k| k.name.to_string()).unwrap_or_else(|| clean(id))
}

fn host_of(uri: &str) -> String {
    uri.split("://").last().unwrap_or(uri).split('/').next().unwrap_or(uri).to_string()
}

pub fn program_name(path: &str) -> String {
    last_part(path.trim())
}

fn plugin_of(path: &str) -> Option<String> {
    let (id, rest) = path.trim().strip_prefix("/usr/lib/trindle-")?.split_once('/')?;
    (!id.is_empty() && !rest.is_empty()).then(|| clean(id))
}

pub fn bare(message: &str) -> bool {
    let m = message.trim();
    m.is_empty() || !m.contains(char::is_whitespace)
}

pub fn asked_by(action: &str, details: &HashMap<String, String>, policies: &std::path::Path, lang: &str) -> Option<String> {
    if action == "org.freedesktop.policykit.exec" {
        let path = details.get("program")?;
        if let Some(plugin) = plugin_of(path) {
            return Some(t!("polkit-run-plugin", name = plugin).to_string());
        }
        let program = Some(program_name(path)).filter(|p| !p.is_empty())?;
        if program == "trindle-installer" {
            return Some(t!("polkit-run-installer").to_string());
        }
        let command = details.get("command_line").map(|line| line.trim()).filter(|line| !line.is_empty())
            .map(|line| match line.split_once(' ') {
                Some((first, rest)) => format!("{} {rest}", last_part(first)),
                None => last_part(line),
            })
            .map(|line| line.chars().filter(|c| !c.is_control()).take(COMMAND_LONGEST).collect::<String>())
            .filter(|line| !line.contains('/')).unwrap_or(program);
        return Some(t!("polkit-run-program", name = command).to_string());
    }
    let asker = details.get("polkit.caller-pid").and_then(|p| p.parse::<u32>().ok())
        .and_then(|pid| std::fs::read_to_string(format!("/proc/{pid}/comm")).ok()).map(|c| clean(&c));
    let what = description(policies, action, lang);
    match (what, asker) {
        (Some(what), Some(asker)) if !asker.is_empty() => Some(t!("polkit-asked-by", what = what, asker = asker).to_string()),
        (Some(what), _) => Some(what),
        (None, Some(asker)) if !asker.is_empty() => Some(t!("polkit-asked-only-by", asker = asker).to_string()),
        _ => None,
    }
}

pub fn description(dir: &std::path::Path, action: &str, lang: &str) -> Option<String> {
    let mut files: Vec<_> = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "policy")).collect();
    files.sort();
    for file in files {
        let Ok(text) = std::fs::read_to_string(&file) else { continue };
        if text.len() > 1 << 20 {
            continue;
        }
        let Some(start) = text.find(&format!("<action id=\"{action}\"")) else { continue };
        let block = &text[start..];
        let block = &block[..block.find("</action>").unwrap_or(block.len())];
        let short = lang.split(['_', '.', '@']).next().unwrap_or("");
        let pick = |tag: &str, lang_attr: Option<&str>| -> Option<String> {
            let open = match lang_attr {
                Some(l) => format!("<{tag} xml:lang=\"{l}\">"),
                None => format!("<{tag}>"),
            };
            let at = block.find(&open)? + open.len();
            let end = block[at..].find(&format!("</{tag}>"))?;
            Some(clean(&block[at..at + end])).filter(|s| !s.is_empty())
        };
        return [lang, short].iter().filter(|l| !l.is_empty()).find_map(|l| pick("description", Some(l)))
            .or_else(|| pick("description", None));
    }
    None
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    thread_local! {
        pub(crate) static HERE: std::cell::RefCell<std::path::PathBuf> = std::cell::RefCell::new("/nonexistent".into());
    }

    pub(crate) fn computer(apps: &[(&str, &str, &str)]) -> std::path::PathBuf {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let root = std::env::temp_dir().join(format!("trindle-apps-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        std::fs::create_dir_all(root.join("var/lib/dpkg/info")).unwrap();
        std::fs::create_dir_all(root.join("usr/share/applications")).unwrap();
        for (package, file, text) in apps {
            std::fs::write(root.join(format!("var/lib/dpkg/info/{package}.list")), format!("/usr\n/usr/bin/x\n/usr/share/applications/{file}\n")).unwrap();
            std::fs::write(root.join(format!("usr/share/applications/{file}")), text).unwrap();
        }
        root
    }

    fn given(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    fn plain(sentence: &str) -> bool {
        !sentence.contains('/') && !sentence.contains("trindle-admin") && !sentence.contains('\u{2014}') && !sentence.contains("pkexec") && sentence.chars().count() > 3
    }

    #[test]
    fn every_step_the_helper_has_is_listed_here_and_every_listed_step_is_the_helpers() {
        let mut theirs: Vec<&str> = crate::admin::HANDLERS.iter().map(|h| h.0).collect();
        theirs.retain(|v| !["dpkg-pre-invoke", "dpkg-post-invoke", "system-run", "chip-reseal-x"].contains(v));
        for verb in &theirs {
            assert!(STEPS.contains(verb) || INTERNAL.contains(verb), "{verb} is a step of the helper's with no words for its box");
        }
        for step in STEPS {
            assert!(theirs.contains(step), "{step} is not a step of the helper's");
        }
    }

    #[test]
    fn each_step_action_is_the_policys_and_none_of_trindles_keeps_an_answer() {
        use crate::common::shipped_policy::{actions, POLICY, RULES};
        let shipped = actions(POLICY);
        let own: Vec<(&str, &str)> = shipped.iter()
            .filter_map(|a| Some((a.id.strip_prefix(crate::common::refused::ADMIN_ACTION)?.strip_prefix('.')?, a.step.as_deref()?))).collect();
        assert_eq!(STEP_ACTIONS.to_vec(), own);
        for a in &shipped {
            for answer in [&a.allow_any, &a.allow_inactive, &a.allow_active] {
                assert!(!answer.contains("_keep"), "{}: {answer}", a.id);
            }
        }
        for rule in RULES.split("polkit.addRule(").skip(1).filter(|rule| rule.contains("_KEEP")) {
            assert!(!rule.contains(crate::common::refused::ADMIN_ACTION), "a rule keeps an answer for Trindle's own");
        }
    }

    #[test]
    fn each_step_names_the_action_and_the_thing_and_no_path() {
        let helper_path = "/usr/lib/trindle/libexec/trindle-admin";
        for step in STEPS {
            for args in [given(&["somebody", "yes"]), given(&["on"]), given(&["open", "tcp:80"]), given(&["add", "example.com"]),
                         given(&["shown"]), given(&["a", "b", FOR, "curl", "vlc"])] {
                let Some(words) = said(step, &args) else { continue };
                assert!(plain(&words), "{step}: {words}");
                assert!(!words.contains(helper_path), "{step}: {words}");
            }
            let words = said(step, &given(&["somebody", "yes", "b"]))
                .or_else(|| said(step, &given(&["on"]))).or_else(|| said(step, &given(&["open", "tcp:80"])))
                .or_else(|| said(step, &given(&["add", "example.com"]))).or_else(|| said(step, &given(&["/run/media/john/Media"])))
                .or_else(|| said(step, &given(&["shown"]))).or_else(|| said(step, &given(&["visible"])));
            assert!(words.is_some(), "{step} has no words for its box");
        }
        assert_eq!(said("hostname", &given(&["laptop"])), Some(t!("polkit-step-hostname", name = "laptop").to_string()));
        assert_eq!(said("not-a-step", &given(&["x"])), None);
        assert_eq!(said("app-remove", &[]), None, "no name, no sentence made up");
    }

    #[test]
    fn updates_name_the_packages_given_with_them() {
        let said_for = said("apt-upgrade-debian", &given(&[FOR, "claude-desktop", "vlc", "curl"])).unwrap();
        assert_eq!(said_for, "Update 3 Debian packages: claude-desktop, vlc, curl");
        assert_eq!(said("apt-upgrade-debian", &given(&[FOR, "vlc"])).unwrap(), "Update Debian package vlc");
        assert_eq!(said("apt-upgrade-debian", &[]).unwrap(), "Update Debian packages");
        assert_eq!(said("app-remove", &given(&["gimp"])).unwrap(), "Remove gimp");
        assert_eq!(said("smb-mount", &given(&["nas", "Media"])).unwrap(), "Mount Media share");
        let clicker = given(&[trindle_shared::hands_record::CLICKING_HELPER]);
        assert_eq!(said("hands-keep", &clicker).unwrap(), "Keep the clicking aid on at login");
        assert_eq!(said("hands-drop", &clicker).unwrap(), "Switch off the clicking aid");
        let both = said("hands-keep", &given(&["control+capture", "plug"])).unwrap();
        assert!(both.contains("control the keyboard") && both.contains("another computer") && both.matches("plug").count() == 2, "one question does not name both: {both}");
        let (keep, drop) = (said("hands-keep", &given(&["control", "plug"])).unwrap(), said("hands-drop", &given(&["control", "plug"])).unwrap());
        assert!(keep.contains("plug") && drop.contains("plug") && keep != drop, "keeping and dropping read differently: {keep} / {drop}");
        assert_eq!(said("extra-install", &given(&["trindle-mcp"])).unwrap(), "Install trindle-mcp");
        let many: Vec<String> = std::iter::once(FOR.to_string()).chain((1..=9).map(|n| format!("pkg{n}"))).collect();
        let long = said("apt-upgrade", &many).unwrap();
        assert!(long.contains("9") && long.contains("pkg6") && !long.contains("pkg7") && long.contains("3 more"), "{long}");
    }

    #[test]
    fn what_a_program_gives_is_cut_and_cleaned_before_it_is_shown() {
        let hostile = format!("{}\u{7}\n{}", "a".repeat(500), "b");
        let words = said("add", &given(&[&hostile])).unwrap();
        assert!(words.chars().count() < 120 && !words.contains('\u{7}') && !words.contains('\n'), "{words}");
        let both = given(&["x", FOR, "y"]);
        let (args, names) = split_names(&both);
        assert_eq!((args.len(), names.len()), (1, 1));
    }

    #[test]
    fn a_named_update_step_carries_the_names_to_the_box() {
        remember_upgrades(&["curl".to_string(), "vlc".to_string()]);
        let all = with_names(&["apt-upgrade-debian"]);
        assert_eq!(all, ["apt-upgrade-debian", FOR, "curl", "vlc"]);
        let (command, args) = crate::common::run::admin_command(format!("pkexec\0/usr/lib/trindle/libexec/trindle-admin\0{}\0", all.join("\0")).as_bytes()).unwrap();
        assert_eq!(said(&command, &args).unwrap(), "Update 2 Debian packages: curl, vlc");
        assert_eq!(with_names(&["apt-upgrade-trindle"]), ["apt-upgrade-trindle"], "nothing to name");
        assert_eq!(with_names(&["app-remove", "gimp"]), ["app-remove", "gimp"]);
        remember_devices(vec![("a".repeat(40), "ThinkPad dock".into())]);
        let fw = with_names(&["firmware-update", &"a".repeat(40)]);
        assert_eq!(said("firmware-update", &fw[1..]).unwrap(), "Update firmware of ThinkPad dock");
        let both = with_names(&["firmware-update", &"a".repeat(40), &"b".repeat(40)]);
        assert_eq!(said("firmware-update", &both[1..]).unwrap(), "Update firmware of ThinkPad dock", "an unnamed device is left out");
        let all = with_names(&["apt-upgrade", &"a".repeat(40)]);
        assert_eq!(said("apt-upgrade", &all[1..]).unwrap(), "Update 2 Debian packages and Trindle: curl, vlc\nUpdate firmware");
    }

    #[test]
    fn a_program_that_asks_directly_is_named_by_its_name_and_not_its_path() {
        assert_eq!(program_name("/usr/bin/gparted"), "gparted");
        assert_eq!(program_name("/usr/lib/trindle/libexec/trindle-admin"), "trindle-admin");
        let plugin = HashMap::from([("program".to_string(), "/usr/lib/trindle-flow/helper".to_string())]);
        assert_eq!(asked_by("org.freedesktop.policykit.exec", &plugin, std::path::Path::new("/nonexistent"), "C").unwrap(), "Run plugin flow as administrator");
        assert!(bare("/usr/bin/gparted") && bare("") && bare("  ") && !bare("Change the time."));
        let details = HashMap::from([("program".to_string(), "/usr/bin/gparted".to_string())]);
        let said = asked_by("org.freedesktop.policykit.exec", &details, std::path::Path::new("/nonexistent"), "C").unwrap();
        assert_eq!(said, "Run gparted as administrator");
        let typed = HashMap::from([("program".to_string(), "/usr/bin/apt-get".to_string()), ("command_line".to_string(), "/usr/bin/apt-get install vlc".to_string())]);
        assert_eq!(asked_by("org.freedesktop.policykit.exec", &typed, std::path::Path::new("/nonexistent"), "C").unwrap(), "Run apt-get install vlc as administrator");
        let installer = HashMap::from([("program".to_string(), "/usr/bin/trindle-installer".to_string())]);
        assert_eq!(asked_by("org.freedesktop.policykit.exec", &installer, std::path::Path::new("/nonexistent"), "C").unwrap(), "Install Trindle");
    }

    #[test]
    fn the_description_of_an_action_is_read_from_the_policy_files_in_the_language_asked() {
        let dir = std::env::temp_dir().join(format!("trindle-policies-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.policy"), "<policyconfig><action id=\"org.example.set-time\">\n<description>Change the time</description>\n<description xml:lang=\"de\">Die Zeit ändern</description>\n<message>/usr/bin/x</message></action><action id=\"org.example.other\"><description>Other</description></action></policyconfig>").unwrap();
        assert_eq!(description(&dir, "org.example.set-time", "C").as_deref(), Some("Change the time"));
        assert_eq!(description(&dir, "org.example.set-time", "de_DE.UTF-8").as_deref(), Some("Die Zeit ändern"));
        assert_eq!(description(&dir, "org.example.other", "de_DE.UTF-8").as_deref(), Some("Other"));
        assert_eq!(description(&dir, "org.example.none", "C"), None);
        let said = asked_by("org.example.set-time", &HashMap::new(), &dir, "C").unwrap();
        assert_eq!(said, "Change the time");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn every_action_trindle_ships_names_what_it_does_and_no_path_in_every_language() {
        let policy = include_str!("../../system/polkit/org.trindle.admin.policy");
        let mut seen = 0;
        for block in policy.split("<action ").skip(1) {
            for tag in ["description", "message"] {
                let open = format!("<{tag}>");
                let words = &block[block.find(&open).unwrap() + open.len()..];
                let words = &words[..words.find('<').unwrap()];
                assert!(words.split_whitespace().count() >= 3 && plain(words), "{block:.60}: {words}");
                assert!(words.chars().next().unwrap().is_uppercase() && !words.contains(".rs") && !words.contains("libexec"), "{words}");
            }
            seen += 1;
        }
        assert_eq!(seen, 22, "every action the policy file has was read");
        let samples = [given(&["somebody", "yes"]), given(&["on"]), given(&["open", "tcp:80"]), given(&["add", "example.com"]),
                       given(&["nas", "Media"]), given(&["shown"]), given(&["x", FOR, "curl", "vlc", "wget"]), given(&["/home/share/Media"]), given(&["visible"]), given(&["printer-x", "file.deb", "0123456789abcdef"])];
        for tag in crate::common::shipped_languages::tags() {
            crate::common::shipped_languages::in_language(&tag, || {
                for step in STEPS {
                    let words = samples.iter().find_map(|args| said(step, args)).unwrap_or_else(|| panic!("{tag}: {step} has no words for its box"));
                    assert!(plain(&words) && !words.contains('{') && !words.contains('$'), "{tag}: {step}: {words}");
                }
                let program = HashMap::from([("program".to_string(), "/usr/bin/gparted".to_string())]);
                let words = asked_by("org.freedesktop.policykit.exec", &program, std::path::Path::new("/nonexistent"), "C").unwrap();
                assert!(words.contains("gparted") && !words.contains('/') && !words.contains('{'), "{tag}: {words}");
            });
        }
    }

    #[test]
    fn an_app_is_named_by_its_desktop_file_and_a_package_without_one_by_its_own_name() {
        let root = computer(&[("gimp", "gimp.desktop", "[Desktop Entry]\nName=GIMP\nName[de]=GIMP Bildbearbeitung\n"),
                              ("vlc", "vlc.desktop", "[Desktop Entry]\nName=VLC media player\n")]);
        assert_eq!(app_name("gimp", &root, "C"), "GIMP");
        assert_eq!(app_name("gimp", &root, "de_DE.UTF-8"), "GIMP Bildbearbeitung");
        assert_eq!(app_name("curl", &root, "C"), "curl", "no desktop file, so the package's name");
        assert_eq!(app_name("gimp", std::path::Path::new("/nonexistent"), "C"), "gimp", "no list of files, so the package's name");
        HERE.with(|h| *h.borrow_mut() = root.clone());
        assert_eq!(said("app-remove", &given(&["gimp"])).unwrap(), "Remove GIMP");
        let list = said("apt-upgrade-debian", &given(&[FOR, "gimp", "vlc", "curl"])).unwrap();
        assert_eq!(list, "Update 3 Debian packages: GIMP, VLC media player, curl");
        let _ = std::fs::remove_dir_all(&root);
        HERE.with(|h| *h.borrow_mut() = "/nonexistent".into());
    }
}
