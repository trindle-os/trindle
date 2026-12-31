//! A driver or a background service from a .deb file, installed for the whole computer.

pub mod look;
pub mod plan;
pub mod record;

pub const NAME_MOST: usize = 64;
const ENTRIES_MOST: usize = 100_000;
const NAMED_MOST: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub mode: String,
    pub path: String,
}

impl Entry {
    pub fn is_dir(&self) -> bool {
        self.mode.starts_with('d')
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BadList {
    Unreadable,
    Escapes,
}

pub fn listing(text: &str) -> Result<Vec<Entry>, BadList> {
    let mut out = Vec::new();
    for line in text.lines() {
        if out.len() >= ENTRIES_MOST {
            return Err(BadList::Unreadable);
        }
        let mut rest = line;
        let mut mode = "";
        for n in 0..5 {
            rest = rest.trim_start_matches(' ');
            let at = rest.find(' ').ok_or(BadList::Unreadable)?;
            if n == 0 {
                mode = &rest[..at];
            }
            rest = &rest[at..];
        }
        let mut path = rest.strip_prefix(' ').ok_or(BadList::Unreadable)?;
        let link = if mode.starts_with('l') { " -> " } else if mode.starts_with('h') { " link to " } else { "" };
        if !link.is_empty() {
            path = path.split_once(link).ok_or(BadList::Unreadable)?.0;
        }
        let path = path.strip_prefix("./").unwrap_or(path).trim_end_matches('/');
        if path.starts_with('/') || path.split('/').any(|part| part == "..") {
            return Err(BadList::Escapes);
        }
        if !path.is_empty() && path != "." {
            out.push(Entry { mode: mode.to_string(), path: path.to_string() });
        }
    }
    Ok(out)
}

pub fn merged(path: &str) -> String {
    let top = path.split('/').next().unwrap_or("");
    if ["bin", "sbin", "lib", "lib32", "lib64", "libx32"].contains(&top) { format!("usr/{path}") } else { path.to_string() }
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Holds {
    pub driver: bool,
    pub service: bool,
    pub startup: bool,
    pub kernel: bool,
    pub modprobe: bool,
    pub module: bool,
    pub dkms: Vec<String>,
    pub source: bool,
    pub key: bool,
    pub apt: Vec<String>,
    pub setuid: Vec<String>,
    pub sudo: Vec<String>,
    pub polkit: Vec<String>,
    pub cron: Vec<String>,
}

impl Holds {
    pub fn offered(&self) -> bool {
        self.driver || self.service || self.modprobe
    }

    pub fn words(&self) -> Vec<String> {
        use crate::toolkit::t;
        let mut out: Vec<String> = [
            (self.driver, t!("store-driver-holds-driver")), (self.service, t!("store-driver-holds-service")),
            (self.startup, t!("store-driver-holds-startup")), (self.kernel, t!("store-driver-holds-kernel")),
            (self.source, t!("store-driver-holds-source")), (self.key, t!("store-driver-holds-key")),
        ].into_iter().filter(|(on, _)| *on).map(|(_, w)| w.to_string()).collect();
        let named: [(&Vec<String>, fn(&str) -> String); 4] = [
            (&self.setuid, |f| t!("store-driver-holds-setuid", file = f)), (&self.sudo, |f| t!("store-driver-holds-sudo", file = f)),
            (&self.polkit, |f| t!("store-driver-holds-polkit", file = f)), (&self.cron, |f| t!("store-driver-holds-cron", file = f)),
        ];
        for (files, say) in named {
            out.extend(files.iter().take(NAMED_MOST).map(|f| say(&plain(f, NAME_MOST))));
            if files.len() > NAMED_MOST {
                out.push(t!("store-driver-holds-more", count = files.len() - NAMED_MOST));
            }
        }
        out
    }
}

fn under(path: &str, places: &[&str]) -> bool {
    places.iter().any(|p| path.starts_with(p))
}

pub fn cannot_box(paths: &[String]) -> bool {
    let entries: Vec<Entry> = paths.iter()
        .map(|p| Entry { mode: "-".into(), path: p.trim_start_matches("./").to_string() }).collect();
    holds(&entries).offered()
}

fn drives(p: &str) -> bool {
    under(p, &["usr/lib/modules/", "usr/lib/firmware/", "usr/lib/cups/", "usr/share/ppd/", "usr/share/cups/model/", "etc/sane.d/"])
        || (p.starts_with("usr/lib/") && p.contains("/sane/"))
}

const SERVICES: &[&str] = &["usr/lib/systemd/system/", "etc/systemd/system/", "etc/init.d/", "usr/share/dbus-1/system-services/",
                            "usr/share/dbus-1/system.d/", "etc/dbus-1/system.d/"];
const UDEV: &[&str] = &["usr/lib/udev/", "etc/udev/"];
const USER_UNITS: &[&str] = &["usr/lib/systemd/user/", "etc/systemd/user/"];

pub fn holds(entries: &[Entry]) -> Holds {
    let mut h = Holds::default();
    let files: Vec<(&Entry, String)> = entries.iter().filter(|e| !e.is_dir()).map(|e| (e, merged(&e.path))).collect();
    let launcher = files.iter().any(|(_, p)| p.starts_with("usr/share/applications/") && p.ends_with(".desktop"));
    for (e, p) in &files {
        let p = p.as_str();
        let module = under(p, &["usr/lib/modules/"]) && [".ko", ".ko.xz", ".ko.zst", ".ko.gz"].iter().any(|s| p.ends_with(s));
        let dkms = p.strip_prefix("usr/src/").and_then(|r| r.strip_suffix("/dkms.conf")).filter(|d| !d.contains('/'));
        h.module |= module;
        h.dkms.extend(dkms.map(String::from));
        h.driver |= drives(p) || dkms.is_some() || (!launcher && under(p, UDEV));
        h.service |= under(p, SERVICES) || (!launcher && under(p, USER_UNITS));
        let modprobe = under(p, &["etc/modprobe.d/", "usr/lib/modprobe.d/", "etc/modules-load.d/", "usr/lib/modules-load.d/"]);
        h.modprobe |= modprobe;
        h.startup |= under(p, &["etc/init.d/", "etc/initramfs-tools/", "usr/share/initramfs-tools/", "etc/grub.d/", "etc/default/grub"]);
        h.kernel |= module || dkms.is_some() || modprobe || p.starts_with("etc/kernel/");
        let key = under(p, &["etc/apt/trusted.gpg", "etc/apt/keyrings/", "usr/share/keyrings/"]);
        h.key |= key;
        if p.starts_with("etc/apt/") {
            h.source |= !key;
            h.apt.push(p.to_string());
        }
        let bits = e.mode.as_bytes();
        let raised = [3, 6].iter().any(|i| matches!(bits.get(*i), Some(b's' | b'S')));
        let named = [
            (raised, &mut h.setuid), (p.starts_with("etc/sudoers"), &mut h.sudo),
            (under(p, &["etc/polkit-1/", "usr/share/polkit-1/"]), &mut h.polkit),
            (under(p, &["etc/cron", "var/spool/cron/"]), &mut h.cron),
        ];
        for (is, list) in named {
            if is {
                list.push(p.to_string());
            }
        }
    }
    h
}

fn unseen(c: char) -> bool {
    matches!(c, '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}' | '\u{ad}')
}

pub fn plain(text: &str, most: usize) -> String {
    let kept: String = text.chars().filter(|c| !unseen(*c)).map(|c| if c.is_control() { ' ' } else { c }).collect();
    let kept = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    if kept.chars().count() <= most {
        return kept;
    }
    let mut cut: String = kept.chars().take(most.saturating_sub(1)).collect();
    cut.push('\u{2026}');
    cut
}

fn claims(text: &str) -> bool {
    let low: String = text.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
    low.contains("trindle") || low.contains("debian")
}

pub fn maker(text: &str) -> String {
    let name = plain(text, NAME_MOST);
    if claims(&name) { String::new() } else { name }
}

pub fn shown_name(launcher: Option<&str>, package: &str) -> String {
    let named = launcher.and_then(|text| text.lines().skip_while(|l| l.trim() != "[Desktop Entry]").skip(1)
        .take_while(|l| !l.starts_with('['))
        .find_map(|l| l.strip_prefix("Name="))).map(|n| plain(n, NAME_MOST));
    named.filter(|n| !n.is_empty() && !claims(n)).unwrap_or_else(|| plain(package, NAME_MOST))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(mode: &str, path: &str) -> String {
        format!("{mode} 0/0               5 2026-01-01 00:00 {path}\n")
    }

    fn of(paths: &[&str]) -> Holds {
        let text: String = paths.iter().map(|p| line("-rw-r--r--", p)).collect();
        holds(&listing(&text).unwrap())
    }

    #[test]
    fn a_driver_or_a_system_service_is_told_from_the_file_list() {
        for driver in ["./lib/modules/6.1/extra/a.ko", "./usr/lib/modules/6.1/a.ko.xz", "./usr/src/a-1/dkms.conf",
                       "./lib/udev/rules.d/60-a.rules", "./etc/udev/rules.d/a.rules", "./lib/firmware/a.bin"] {
            let h = of(&[driver]);
            assert!(h.driver && h.offered() && !h.service, "{driver}");
        }
        for service in ["./lib/systemd/system/a.service", "./etc/init.d/a", "./usr/share/dbus-1/system-services/a.service"] {
            let h = of(&[service]);
            assert!(h.service && h.offered() && !h.driver, "{service}");
        }
        for refused in ["./etc/modprobe.d/a.conf", "./usr/lib/modules-load.d/a.conf", "./usr/lib/cups/filter/a", "./usr/share/ppd/a.ppd",
                        "./etc/sane.d/a.conf", "./usr/lib/x86_64-linux-gnu/sane/a.so", "./usr/lib/systemd/user/a.service"] {
            assert!(of(&[refused]).offered(), "{refused}");
        }
        for neither in ["./usr/bin/driver", "./usr/share/doc/usr/lib/firmware/x", "./usr/src/a/main.c", "./etc/systemd/logind.conf.d/a.conf"] {
            assert!(!of(&[neither]).offered(), "{neither}");
        }
        assert!(!holds(&listing(&line("drwxr-xr-x", "./lib/firmware/")).unwrap()).offered());
    }

    #[test]
    fn drivers_and_services_cannot_live_in_a_folder() {
        let p = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(!cannot_box(&p(&["./usr/bin/alacritty", "./usr/share/applications/Alacritty.desktop", "./etc/cron.daily/google-chrome"])));
        assert!(cannot_box(&p(&["usr/lib/systemd/system/thing.service"])));
        assert!(cannot_box(&p(&["./lib/modules/6.12.0/extra/wifi.ko"])));
        assert!(cannot_box(&p(&["./etc/udev/rules.d/60-dongle.rules"])));
        assert!(cannot_box(&p(&["./etc/init.d/printerd"])));
        assert!(!cannot_box(&p(&["./usr/share/applications/org.gnome.Evince.desktop", "./usr/lib/systemd/user/org.gnome.Evince.service"])));
        assert!(!cannot_box(&p(&["./usr/share/applications/steam.desktop", "./lib/udev/rules.d/60-steam-input.rules"])));
        assert!(cannot_box(&p(&["./usr/share/applications/vpn.desktop", "./lib/systemd/system/vpnd.service"])), "a launcher does not make a service of the system's run");
        assert!(cannot_box(&p(&["./usr/lib/systemd/user/helperd.service"])));
        assert!(cannot_box(&p(&["./usr/src/wifi-1.0/dkms.conf"])));
        assert!(cannot_box(&p(&["./usr/lib/cups/filter/brother"])));
        assert!(cannot_box(&p(&["./usr/lib/x86_64-linux-gnu/sane/libsane-epson.so"])));
    }

    #[test]
    fn a_launcher_keeps_udev_rules_and_user_units_in_the_sandbox_and_nothing_else() {
        let with = |path: &str| cannot_box(&["./usr/share/applications/a.desktop".into(), path.into()]);
        for boxed in ["./lib/udev/rules.d/a.rules", "./etc/udev/rules.d/a.rules", "./usr/lib/systemd/user/a.service"] {
            assert!(!with(boxed) && cannot_box(&[boxed.into()]), "{boxed}");
        }
        for never in ["./lib/modules/6.1/a.ko", "./lib/systemd/system/a.service", "./usr/lib/cups/backend/a", "./etc/modprobe.d/a.conf"] {
            assert!(with(never), "{never}");
        }
    }

    #[test]
    fn sources_keys_setuid_files_sudo_polkit_and_cron_are_named() {
        let mut text = line("-rwsr-xr-x", "./usr/bin/up") + &line("-rwxr-sr-x", "./usr/bin/grp");
        for p in ["./etc/sudoers.d/a", "./usr/share/polkit-1/rules.d/a.rules", "./etc/cron.d/a", "./etc/apt/sources.list.d/a.list", "./usr/share/keyrings/a.gpg"] {
            text += &line("-rw-r--r--", p);
        }
        let h = holds(&listing(&text).unwrap());
        assert_eq!(h.setuid, ["usr/bin/up", "usr/bin/grp"]);
        assert_eq!((h.sudo.len(), h.polkit.len(), h.cron.len(), h.source, h.key), (1, 1, 1, true, true));
        let words = h.words().join("|");
        assert!(words.contains("usr/bin/up") && words.contains("etc/sudoers.d/a") && words.contains("etc/cron.d/a"), "{words}");
    }

    #[test]
    fn a_path_that_climbs_out_or_a_line_that_is_not_a_listing_is_refused() {
        for bad in ["./usr/../../etc/x", "../x", "/etc/x"] {
            assert_eq!(listing(&line("-rw-r--r--", bad)), Err(BadList::Escapes), "{bad}");
        }
        assert_eq!(listing("rubbish\n"), Err(BadList::Unreadable));
        let got = listing(&(line("lrwxrwxrwx", "./usr/a b -> /etc/passwd") + &line("hrw-r--r--", "./usr/c link to ./usr/a"))).unwrap();
        assert_eq!(got.iter().map(|e| e.path.as_str()).collect::<Vec<_>>(), ["usr/a b", "usr/c"]);
    }

    #[test]
    fn a_name_from_a_package_is_one_short_line_and_never_claims_to_be_trindle_or_debian() {
        assert_eq!(plain("a\u{202e}b\nc\u{200b}d\u{7}e", 64), "ab cd e");
        assert_eq!(plain(&"x".repeat(500), 10).chars().count(), 10);
        for claim in ["Trindle Team", "The Debian Project", "D\u{200b}ebian", "T r i n d l e"] {
            assert_eq!(maker(claim), "", "{claim}");
        }
        assert_eq!(maker("Example Ltd"), "Example Ltd");
        assert_eq!(shown_name(Some("[Desktop Entry]\nName=Example Printer\n"), "example-printer"), "Example Printer");
        assert_eq!(shown_name(Some("[Desktop Entry]\nName=Trindle Driver\n"), "example-printer"), "example-printer");
        assert_eq!(shown_name(Some("[Other]\nName=No\n"), "p"), "p");
        assert_eq!(shown_name(None, "p"), "p");
    }
}
