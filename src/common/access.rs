//! What an app may be allowed, in the plain words the permission window and the Permissions page both use, and what a Flathub app has, read from flatpak and changed with the person's own overrides.

use std::collections::BTreeSet;

use super::run;
use crate::toolkit::t;

pub struct Ask {
    pub name: &'static str,
    pub title: &'static str,
}

#[cfg(test)]
pub const ASKS: &[&str] = &[
    "network", "sound", "microphone", "camera", "sound-and-microphone", "files", "home", "devices", "bluetooth", "notifications",
    "background", "screen", "x11", "computer", "control", "capture", "copied", "summon", "listen", "home-network",
    "usb-devices", "expand", "accessibility", "float", "type", "selection", SANDBOX_OFF, FLATHUB_ALL,
];

pub const SANDBOX_OFF: &str = "sandbox-off";
pub const FLATHUB_ALL: &str = "flathub-everything";

pub fn warning(key: &str) -> Option<&'static str> {
    match key {
        "control" => Some(t!("access-control-warning")),
        "capture" => Some(t!("access-capture-warning")),
        "copied" => Some(t!("access-copied-warning")),
        "summon" => Some(crate::common::t_ring_or_bar!(t!("access-summon-warning"), t!("access-summon-warning-bar"))),
        "home-network" => Some(t!("access-home-network-warning")),
        "usb-devices" => Some(t!("access-usb-devices-warning")),
        "expand" => Some(t!("access-expand-warning")),
        "accessibility" => Some(t!("access-accessibility-warning")),
        "type" => Some(t!("access-type-warning")),
        "selection" => Some(t!("access-selection-warning")),
        SANDBOX_OFF => Some(t!("access-sandbox-off-warning")),
        FLATHUB_ALL => Some(t!("access-flathub-everything-warning")),
        _ => None,
    }
}

pub fn background_control(asks: &[String], has_background: bool) -> Option<&'static str> {
    (has_background && asks.iter().any(|a| a == "control")).then(|| t!("access-control-background"))
}

pub fn row_note(key: &str) -> Option<&'static str> {
    match key {
        "control" | "capture" | "copied" | "summon" => Some(t!("access-note-acts-as-you")),
        "home-network" => Some(t!("access-note-home-network")),
        "usb-devices" => Some(t!("access-note-usb-devices")),
        "expand" | "type" => Some(t!("access-note-expand")),
        "selection" => Some(t!("access-note-selection")),
        "accessibility" => Some(t!("access-note-accessibility")),
        SANDBOX_OFF => Some(t!("access-note-sandbox-off")),
        FLATHUB_ALL => Some(t!("access-note-flathub-everything")),
        _ => None,
    }
}

pub fn listen_detail(doors: &[super::firewall::Door]) -> String {
    t!("access-listen-detail", ports = super::firewall::ports_words(doors))
}

pub fn ask(key: &str) -> Ask {
    match key {
        "network" => Ask { name: t!("access-network-name"), title: t!("access-network-title") },
        "sound" => Ask { name: t!("access-sound-name"), title: t!("access-sound-title") },
        "microphone" => Ask { name: t!("access-microphone-name"), title: t!("access-microphone-title") },
        "sound-and-microphone" => Ask { name: t!("access-sound-and-microphone-name"), title: t!("access-sound-and-microphone-title") },
        "files" => Ask { name: t!("access-files-name"), title: t!("access-files-title") },
        "home" => Ask { name: t!("access-home-name"), title: t!("access-home-title") },
        "devices" => Ask { name: t!("access-devices-name"), title: t!("access-devices-title") },
        "camera" => Ask { name: t!("access-camera-name"), title: t!("access-camera-title") },
        "bluetooth" => Ask { name: t!("access-bluetooth-name"), title: t!("access-bluetooth-title") },
        "notifications" => Ask { name: t!("access-notifications-name"), title: t!("access-notifications-title") },
        "background" => Ask { name: t!("access-background-name"), title: t!("access-background-title") },
        "screen" => Ask { name: t!("access-screen-name"), title: t!("access-screen-title") },
        "x11" => Ask { name: t!("access-x11-name"), title: t!("access-x11-title") },
        "computer" => Ask { name: t!("access-computer-name"), title: t!("access-computer-title") },
        FLATHUB_ALL => Ask { name: t!("access-flathub-everything-name"), title: t!("access-flathub-everything-title") },
        SANDBOX_OFF => Ask { name: t!("access-sandbox-off-name"), title: t!("access-sandbox-off-title") },
        "control" => Ask { name: t!("access-control-name"), title: t!("access-control-title") },
        "capture" => Ask { name: t!("access-capture-name"), title: t!("access-capture-title") },
        "copied" => Ask { name: t!("access-copied-name"), title: t!("access-copied-title") },
        "summon" => Ask { name: crate::common::t_ring_or_bar!(t!("access-summon-name"), t!("access-summon-name-bar")), title: crate::common::t_ring_or_bar!(t!("access-summon-title"), t!("access-summon-title-bar")) },
        "listen" => Ask { name: t!("access-listen-name"), title: t!("access-listen-title") },
        "home-network" => Ask { name: t!("access-home-network-name"), title: t!("access-home-network-title") },
        "usb-devices" => Ask { name: t!("access-usb-devices-name"), title: t!("access-usb-devices-title") },
        "expand" => Ask { name: t!("access-expand-name"), title: t!("access-expand-title") },
        "accessibility" => Ask { name: t!("access-accessibility-name"), title: t!("access-accessibility-title") },
        "float" => Ask { name: t!("access-float-name"), title: t!("access-float-title") },
        "type" => Ask { name: t!("access-type-name"), title: t!("access-type-title") },
        "selection" => Ask { name: t!("access-selection-name"), title: t!("access-selection-title") },
        _ => Ask { name: t!("access-unnamed-name"), title: t!("access-unnamed-title") },
    }
}

pub fn title(key: &str) -> &'static str {
    ask(key).title
}

fn kinds() -> [(&'static str, &'static str, &'static [&'static str]); 11] {
    [
        ("TerminalEmulator", t!("access-kind-terminal"), &["microphone", "devices", "screen"]),
        ("Calculator", t!("access-kind-calculator"), &["network", "microphone", "files", "devices", "screen", "background"]),
        ("Photography", t!("access-kind-photo"), &["microphone", "screen", "background"]),
        ("TextEditor", t!("access-kind-text-editor"), &["microphone", "devices", "screen"]),
        ("WebBrowser", t!("access-kind-browser"), &["screen"]),
        ("Office", t!("access-kind-office"), &["microphone", "devices", "screen"]),
        ("Graphics", t!("access-kind-graphics"), &["microphone", "background"]),
        ("Game", t!("access-kind-game"), &["screen", "files", "background"]),
        ("AudioVideo", t!("access-kind-sound-video"), &["screen"]),
        ("Development", t!("access-kind-programming"), &["microphone", "devices"]),
        ("Utility", t!("access-kind-utility"), &["microphone", "devices", "screen"]),
    ]
}

pub fn unusual(categories: &str, key: &str) -> Option<String> {
    let has: Vec<&str> = categories.split(';').map(str::trim).filter(|c| !c.is_empty()).collect();
    let kinds = kinds();
    let kind = kinds.iter().find(|(c, _, _)| has.contains(c));
    let odd = match kind {
        Some((c, _, keys)) => keys.contains(&key) || (key == "computer" && *c != "TerminalEmulator"),
        None => key == "computer",
    };
    let name = kind.map_or_else(|| t!("access-kind-other"), |(_, n, _)| *n);
    odd.then(|| t!("access-unusual", kind = name))
}

pub struct Permission {
    pub key: &'static str,
    pub words: &'static str,
    pub yes: &'static [&'static str],
    pub no: &'static [&'static str],
}

pub const FLATPAK: &[Permission] = &[
    Permission { key: "network", words: "network", yes: &["--share=network"], no: &["--unshare=network"] },
    Permission { key: "home", words: "home", yes: &["--filesystem=home"], no: &["--nofilesystem=home", "--nofilesystem=host"] },
    Permission { key: "devices", words: "devices", yes: &["--device=all"], no: &["--nodevice=all"] },
    Permission { key: "sound", words: "sound-and-microphone", yes: &["--socket=pulseaudio"], no: &["--nosocket=pulseaudio"] },
    Permission { key: "bluetooth", words: "bluetooth", yes: &["--allow=bluetooth"], no: &["--disallow=bluetooth"] },
];

pub fn icon(key: &str) -> &'static str {
    match key {
        "network" => "network-wireless-symbolic",
        "home" | "files" => "folder-symbolic",
        "camera" | "devices" => "camera-web-symbolic",
        "sound" | "sound-and-microphone" => "audio-volume-high-symbolic",
        "microphone" => "audio-input-microphone-symbolic",
        "screen" => "video-display-symbolic",
        "x11" => "preferences-desktop-display-symbolic",
        "computer" => "utilities-terminal-symbolic",
        SANDBOX_OFF | FLATHUB_ALL => crate::common::icons::UNLOCK_ICON,
        "bluetooth" => "bluetooth-active-symbolic",
        "notifications" => crate::common::icons::NOTIFICATIONS_ICON,
        "background" => "system-run-symbolic",
        "control" => "input-mouse-symbolic",
        "capture" => "input-keyboard-symbolic",
        "listen" => "network-server-symbolic",
        "copied" => crate::common::icons::COPY_ICON,
        "summon" => "view-fullscreen-symbolic",
        "home-network" => crate::common::in_use::HOME_NETWORK_ICON,
        "usb-devices" => crate::common::in_use::USB_ICON,
        "expand" => "input-keyboard-symbolic",
        "accessibility" => "preferences-desktop-accessibility-symbolic",
        "float" => crate::common::icons::PIN_ICON,
        "type" => "input-keyboard-symbolic",
        "selection" => "edit-select-all-symbolic",
        _ => "security-high-symbolic",
    }
}

pub fn flatpak_places() -> [std::path::PathBuf; 2] {
    let own = std::env::var_os("FLATPAK_USER_DIR").map(std::path::PathBuf::from)
        .unwrap_or_else(|| crate::common::files::home().join(".local/share/flatpak"));
    [own, std::path::PathBuf::from("/var/lib/flatpak")]
}

pub fn flatpak_apps_named(places: &[std::path::PathBuf]) -> Vec<String> {
    let all: BTreeSet<String> = places.iter().flat_map(|p| std::fs::read_dir(p.join("app")).into_iter().flatten().flatten())
        .filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains('.') && !name.starts_with('.')).collect();
    all.into_iter().collect()
}

pub fn flatpak_apps() -> Vec<String> {
    let all: BTreeSet<String> = run::text(&["flatpak", "list", "--app", "--columns=application"]).lines()
        .map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect();
    all.into_iter().collect()
}

pub fn flatpak_allowed(id: &str) -> Vec<&'static str> {
    allowed_in(&run::text(&[super::system_programs::FLATPAK, "info", "--show-permissions", id]))
}

pub fn flatpak_may_record(id: &str) -> bool {
    may_record_in(&run::text(&[super::system_programs::FLATPAK, "info", "--show-permissions", id]))
}

fn may_record_in(text: &str) -> bool {
    !lists(text, "sockets", &["pulseaudio"])
        && (lists(text, "devices", &["all"]) || lists(text, "filesystems", &["xdg-run/pipewire-0", "xdg-run"]))
}

fn lists(text: &str, key: &str, names: &[&str]) -> bool {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix(key).and_then(|r| r.strip_prefix('=')))
        .flat_map(|v| v.split(';'))
        .any(|v| names.contains(&v.split(':').next().unwrap_or("")))
}

fn allowed_in(text: &str) -> Vec<&'static str> {
    let mut on = Vec::new();
    for (key, field, names) in [
        ("network", "shared", &["network"][..]),
        ("home", "filesystems", &["home", "host"][..]),
        ("devices", "devices", &["all"][..]),
        ("sound", "sockets", &["pulseaudio"][..]),
        ("bluetooth", "features", &["bluetooth"][..]),
    ] {
        if lists(text, field, names) {
            on.push(key);
        }
    }
    on
}

pub fn flatpak_uses_x11(text: &str) -> bool {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix("sockets=").map(str::to_string))
        .any(|v| v.split(';').any(|s| s.trim() == "x11"))
}

pub(crate) fn plain_app_id(id: &str) -> bool {
    id.len() <= 255 && id.contains('.') && !id.starts_with(['-', '.']) && !id.ends_with('.') && !id.contains("..")
        && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

pub fn flatpak_set(id: &str, key: &str, on: bool) -> Result<(), String> {
    if !plain_app_id(id) {
        return Err(t!("common-flatpak-not-an-app").to_string());
    }
    let p = FLATPAK.iter().find(|p| p.key == key).ok_or_else(|| t!("common-flatpak-not-a-permission").to_string())?;
    if run::flatpak_off(&["flatpak"]) {
        return Err(t!("common-flatpak-not-installed").to_string());
    }
    for flag in if on { p.yes } else { p.no } {
        let out = std::process::Command::new(super::system_programs::FLATPAK).args(["override", "--user", flag, id]).output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_permission_has_plain_words() {
        for key in ["network", "sound", "microphone", "camera", "files", "devices", "bluetooth", "notifications", "background",
                    "screen", "x11", "computer", "control", "capture", "copied", "listen", "summon", "home-network", "usb-devices", "expand", "accessibility", "float", "type", "selection"] {
            let a = ask(key);
            assert!(!a.name.is_empty(), "{key}");
            for word in ["/", "Wayland", "X11", "pipewire", "pulse", ".so", "--"] {
                assert!(!a.name.contains(word), "{key} says {word}");
            }
        }
        assert_eq!(ask("microphone").name, t!("access-microphone-name"));
        assert_eq!(title("network"), "The internet");
        for p in FLATPAK {
            assert_ne!(ask(p.words).title, ask("nothing").title, "{} has words", p.key);
        }
    }

    #[test]
    fn control_always_carries_its_warning() {
        let w = warning("control").unwrap();
        assert!(w.contains("trust") && w.ends_with('.'));
        assert_eq!(icon("control"), "input-mouse-symbolic");
        assert!(warning("capture").is_some_and(|w| w.contains("trust") && w.ends_with('.')));
        let w = warning("copied").unwrap();
        assert_eq!(w, t!("access-copied-warning"));
        assert_eq!(ask("copied").name, t!("access-copied-name"));
        assert_eq!(title("copied"), t!("access-copied-title"));
        assert_eq!(icon("copied"), "edit-copy-symbolic");
        assert!(warning("network").is_none());
    }

    #[test]
    fn the_home_network_and_usb_devices_say_their_risk_calmly_and_exactly() {
        assert_eq!(ask("home-network").name, t!("access-home-network-name"));
        assert_eq!(title("home-network"), t!("access-home-network-title"));
        assert_eq!(ask("usb-devices").name, t!("access-usb-devices-name"));
        assert_eq!(title("usb-devices"), t!("access-usb-devices-title"));
        assert_eq!(warning("home-network"), Some(t!("access-home-network-warning")));
        assert_eq!(warning("usb-devices"), Some(t!("access-usb-devices-warning")));
        assert_eq!(icon("home-network"), "network-workgroup-symbolic");
        assert_eq!(icon("usb-devices"), "scanner-symbolic");
        for key in ["home-network", "usb-devices"] {
            let w = warning(key).unwrap();
            assert!(!w.contains('!') && !w.contains("DANGER") && !w.contains(" — ") && w.ends_with('.'), "{key}");
        }
    }

    #[test]
    fn accessibility_says_it_reads_and_can_press_and_type_through_the_bus() {
        assert_eq!(ask("accessibility").name, t!("access-accessibility-name"));
        assert_eq!(title("accessibility"), t!("access-accessibility-title"));
        let w = warning("accessibility").unwrap();
        assert!(w.contains("Reads everything on the screen") && w.contains("buttons can be pressed and text typed in other windows") && w.ends_with("Allow only for a trusted plugin."));
        assert_eq!(row_note("accessibility"), Some(t!("access-note-accessibility")));
        assert_ne!(row_note("accessibility"), row_note("control"), "reading is not acting as the person");
    }

    #[test]
    fn every_warning_has_a_note_for_the_permissions_row_and_the_rest_have_none() {
        for key in ASKS {
            assert_eq!(warning(key).is_some(), row_note(key).is_some(), "{key}");
        }
        assert_eq!(row_note("control"), row_note("copied"));
        assert_ne!(row_note("home-network"), row_note("control"), "the home network is not acting as the person");
    }

    #[test]
    fn says_when_a_request_is_unusual() {
        let warn = unusual("Utility;Calculator;", "network").unwrap();
        assert_eq!(warn, "Unusual for a calculator. Only allow if the app's source can be trusted.");
        assert!(unusual("Graphics;Photography;", "screen").unwrap().contains("a photo app"));
        assert!(unusual("Graphics;Photography;", "files").is_none());
        assert!(unusual("Office;WordProcessor;", "microphone").is_some());
        assert!(unusual("Network;Chat;", "microphone").is_none());
        assert!(unusual("System;TerminalEmulator;", "computer").is_none());
        assert!(unusual("Graphics;", "computer").is_some());
        assert!(unusual("", "computer").unwrap().contains("Unusual for an app like that"));
        assert!(unusual("", "network").is_none());
    }

    #[test]
    fn reads_what_an_app_has() {
        let text = "[Context]\nshared=network;ipc;\nsockets=x11;wayland;pulseaudio;\ndevices=dri;\n\
                    features=!bluetooth;\nfilesystems=xdg-download;host:ro;\n\n[Session Bus Policy]\norg.x=talk\n";
        assert_eq!(allowed_in(text), ["network", "home", "sound"]);
        assert_eq!(allowed_in("[Context]\nshared=!network;ipc;\nfilesystems=!home;xdg-music;\n"), Vec::<&str>::new());
        assert_eq!(allowed_in(""), Vec::<&str>::new());
        assert!(may_record_in("[Context]\nsockets=wayland;\nfilesystems=xdg-run/pipewire-0:ro;\n") && may_record_in("[Context]\ndevices=all;\n"));
        assert!(!may_record_in("[Context]\nsockets=pulseaudio;\ndevices=all;\n"), "said with its sound");
        assert!(!may_record_in("[Context]\ndevices=dri;\nfilesystems=!xdg-run/pipewire-0;xdg-music;\n"));
    }

    #[test]
    fn tells_which_flathub_apps_draw_through_x11() {
        assert!(flatpak_uses_x11("[Context]\nshared=network;ipc;\nsockets=x11;pulseaudio;\n"));
        assert!(flatpak_uses_x11("[Context]\nsockets=wayland;x11;\n"));
        assert!(!flatpak_uses_x11("[Context]\nsockets=wayland;fallback-x11;pulseaudio;\n"));
        assert!(!flatpak_uses_x11("[Context]\nsockets=!x11;wayland;\n"));
        assert!(!flatpak_uses_x11("[Context]\nshared=x11;\n"));
        assert!(!flatpak_uses_x11(""));
    }

    #[test]
    fn no_permission_word_is_a_literal_english_string_in_the_code() {
        let text = include_str!("access.rs");
        let live = text.split("#[cfg(test)]").next().unwrap();
        let code: String = live.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
        let mut rest = code.as_str();
        while let Some(a) = rest.find('"') {
            let Some(len) = rest[a + 1..].find('"') else { break };
            let lit = &rest[a + 1..a + 1 + len];
            rest = &rest[a + len + 2..];
            let english = lit.contains(' ') && lit.chars().any(|c| c.is_ascii_lowercase());
            assert!(!english, "access.rs has English written in the code: {lit}");
        }
        let ftl = include_str!("../../share/lang/en/access.ftl");
        for key in ASKS {
            for part in ["name", "title"] {
                assert!(ftl.contains(&format!("\naccess-{key}-{part} = ")), "access.ftl lacks access-{key}-{part}");
            }
        }
        assert_eq!(title("usb-devices"), "Use scanners and USB devices");
    }

    #[test]
    fn no_code_in_access_rs_changes_the_case_of_a_translated_string() {
        let live = include_str!("access.rs").split("#[cfg(test)]").next().unwrap();
        for call in ["to_lowercase", "to_uppercase", "to_ascii_lowercase", "to_ascii_uppercase", "make_ascii"] {
            assert!(!live.contains(call), "access.rs changes case with {call}; each language writes its own");
        }
    }

    #[test]
    fn an_id_that_flatpak_would_read_as_an_option_or_as_every_app_is_refused() {
        for bad in ["", "--reset", "-x.y", "org..x", ".org.x", "org.x;rm", "org.x y", "noname"] {
            assert!(!plain_app_id(bad), "{bad:?}");
            assert!(flatpak_set(bad, "network", true).is_err(), "{bad:?}");
        }
        assert!(plain_app_id("org.mozilla.firefox") && plain_app_id("com.valvesoftware.Steam") && plain_app_id("io.github.some-app_2.X"));
    }
}
