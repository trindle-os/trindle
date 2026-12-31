//! Auto update takes packages only from Debian's own archives, and Trindle's own packages only from Trindle's.

use super::{at, reading};
use crate::toolkit::t;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const PINS: &str = "/run/trindle-auto-update.pref";
const PREFERENCES: &str = "/etc/apt/preferences";
const APT: &str = "/etc/apt";

#[derive(Debug, Default)]
pub(super) struct Trusted {
    debian: BTreeSet<String>,
    trindle: BTreeSet<String>,
}

impl Trusted {
    fn allowed(&self, host: &str) -> bool {
        self.debian.contains(host) || self.trindle.contains(host)
    }

    fn serves_trindle(&self, host: &str) -> bool {
        self.trindle.contains(host) && !self.debian.contains(host)
    }
}

fn host_of(uri: &str) -> Option<String> {
    let (scheme, rest) = uri.split_once(':')?;
    if scheme.eq_ignore_ascii_case("file") {
        return Some(String::new());
    }
    let authority = rest.strip_prefix("//")?.split('/').next()?;
    let host = authority.rsplit('@').next()?;
    let host = if host.starts_with('[') { host.split_inclusive(']').next()? } else { host.split(':').next()? };
    (!host.is_empty() && sane_host(host)).then(|| host.to_ascii_lowercase())
}

fn sane_host(host: &str) -> bool {
    host.len() <= 200 && host.chars().all(|c| c.is_ascii_alphanumeric() || ".-_[]:%".contains(c))
}

fn hosts_in(text: &str) -> BTreeSet<String> {
    let mut hosts = BTreeSet::new();
    for stanza in text.split("\n\n") {
        let off = stanza.lines().any(|l| l.trim().to_ascii_lowercase().replace(' ', "") == "enabled:no");
        for line in stanza.lines().map(str::trim) {
            let uris: Vec<&str> = if let Some(rest) = line.strip_prefix("URIs:") {
                rest.split_whitespace().collect()
            } else if let Some(rest) = line.strip_prefix("deb ").or_else(|| line.strip_prefix("deb-src ")) {
                let rest = rest.trim_start();
                let rest = if rest.starts_with('[') { rest.split_once(']').map_or("", |(_, after)| after) } else { rest };
                rest.split_whitespace().take(1).collect()
            } else {
                Vec::new()
            };
            if !off {
                hosts.extend(uris.into_iter().filter_map(host_of));
            }
        }
    }
    hosts
}

const DEBIANS: [&str; 3] = ["debian.sources", "trindle-backports.sources", "trindle-contrib.sources"];

const TRINDLES: &str = "trindle.sources";

pub(super) fn trusted_in(apt: &Path) -> Option<Trusted> {
    let (mut trusted, mut own) = (Trusted::default(), false);
    let parts = apt.join("sources.list.d");
    for entry in std::fs::read_dir(&parts).ok()? {
        let name = entry.ok()?.file_name().to_string_lossy().into_owned();
        if DEBIANS.contains(&name.as_str()) {
            let hosts = hosts_in(&std::fs::read_to_string(parts.join(&name)).ok()?);
            own |= name == DEBIANS[0] && !hosts.is_empty();
            trusted.debian.extend(hosts);
        } else if name == TRINDLES {
            trusted.trindle.extend(hosts_in(&std::fs::read_to_string(parts.join(&name)).ok()?));
        }
    }
    if apt.join("sources.list").exists() {
        let hosts = hosts_in(&std::fs::read_to_string(apt.join("sources.list")).ok()?);
        own |= !hosts.is_empty();
        trusted.debian.extend(hosts);
    }
    own.then_some(trusted)
}

pub(super) fn preferences_for(policy: &str, existing: &str, trusted: &Trusted) -> Option<String> {
    let mut out = existing.trim_end().to_string();
    if !out.is_empty() {
        out.push_str("\n\n");
    }
    out.push_str("# Auto update: only Debian's own sources and Trindle's, by their hosts, for this run.\n");
    let mut sources: Vec<(bool, String)> = Vec::new();
    for line in policy.lines().map(str::trim) {
        if line.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
            sources.push((false, String::new()));
        } else if let Some(last) = sources.last_mut() {
            if line.starts_with("release a=now") {
                last.0 = true;
            } else if let Some(host) = line.strip_prefix("origin ") {
                last.1 = host.trim().to_ascii_lowercase();
            }
        }
    }
    if sources.is_empty() {
        return None;
    }
    let mut stanzas: Vec<String> = Vec::new();
    for (_, host) in sources.iter().filter(|(status, _)| !status) {
        if !sane_host(host) {
            return None;
        }
        let pin = ["origin\u{20}\"", host.as_str(), "\""].concat();
        let stanza = if !trusted.allowed(host) {
            stanza("*", &pin)
        } else if !trusted.serves_trindle(host) {
            stanza(TRINDLE_PACKAGES, &pin)
        } else {
            continue;
        };
        if !stanzas.contains(&stanza) {
            stanzas.push(stanza);
        }
    }
    out.push_str(&stanzas.join("\n"));
    Some(out)
}

const TRINDLE_PACKAGES: &str = "trindle*";

fn stanza(package: &str, pin: &str) -> String {
    ["Package:\u{20}", package, "\nPin:\u{20}", pin, "\nPin-Priority:\u{20}-1\n"].concat()
}

pub(super) struct Pins(PathBuf);

impl Pins {
    pub(super) fn args(&self) -> Vec<String> {
        vec!["-o".into(), format!("Dir::Etc::Preferences={}", self.0.display())]
    }
}

impl Drop for Pins {
    fn drop(&mut self) {
        // A temporary: one that cannot be removed is written afresh by the next run.
        let _ = std::fs::remove_file(&self.0);
    }
}

pub(super) fn pin() -> Result<Pins, String> {
    let policy = reading(&["apt-cache", "policy"]);
    let existing = std::fs::read_to_string(at(PREFERENCES)).unwrap_or_default();
    let file = at(PINS);
    let said = || t!("admin-update-sources-unknown").to_string();
    let trusted = trusted_in(&at(APT)).ok_or_else(said)?;
    let pins = preferences_for(&policy, &existing, &trusted).ok_or_else(said)?;
    std::fs::create_dir_all(file.parent().ok_or_else(said)?).and_then(|()| std::fs::write(&file, pins)).map_err(|_| said())?;
    Ok(Pins(file))
}

pub(super) fn with_pins<'a>(pins: &'a [String], words: &[&'a str]) -> Vec<&'a str> {
    pins.iter().map(String::as_str).chain(words.iter().copied()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn trusted(debian: &[&str], trindle: &[&str]) -> Trusted {
        Trusted { debian: debian.iter().map(|h| h.to_string()).collect(), trindle: trindle.iter().map(|h| h.to_string()).collect() }
    }

    const POLICY: &str = "Package files:\n 100 /var/lib/dpkg/status\n     release a=now\n 500 https://third.example/apt stable/main amd64 Packages\n     release o=Debian,a=stable,n=stable,l=Debian,c=main,b=amd64\n     origin third.example\n 500 http://deb.debian.org/debian trixie/main amd64 Packages\n     release o=Debian,a=stable,n=trixie,l=Debian,c=main,b=amd64\n     origin deb.debian.org\n 500 https://apt.trindle.org stable/main amd64 Packages\n     release o=Trindle,a=stable,n=stable,l=Trindle,c=main,b=amd64\n     origin apt.trindle.org\n 500 file:/var/tmp/x ./ Packages\n     release a=stable\nPinned packages:\n";

    #[test]
    fn a_source_is_pinned_off_by_its_host_never_by_the_origin_it_claims() {
        let t = trusted(&["deb.debian.org"], &["apt.trindle.org", "deb.debian.org"]);
        let p = preferences_for(POLICY, "Package: foo\nPin: version 1\nPin-Priority: 900\n", &t).unwrap();
        assert!(p.starts_with("Package: foo\nPin: version 1\nPin-Priority: 900\n"), "{p}");
        assert!(p.contains("Package: *\nPin: origin \"third.example\"\nPin-Priority: -1"), "claims Origin: Debian and is off all the same: {p}");
        assert!(p.contains("Package: *\nPin: origin \"\"\nPin-Priority: -1"), "a file on this computer is not trusted unless a list says so: {p}");
        assert!(p.contains("Package: trindle*\nPin: origin \"deb.debian.org\"\nPin-Priority: -1"), "Trindle's packages come only from Trindle's host: {p}");
        assert!(!p.contains("\"apt.trindle.org\""), "{p}");
        assert!(!p.contains("Package: *\nPin: origin \"deb.debian.org\"") && !p.contains("release"), "the trusted stay and the installed versions are not pinned: {p}");
        assert!(!p.contains("Origin"), "the claimed origin is never read");
        let odd = " 500 https://a$b.example/x s/m amd64 Packages\n     release a=stable\n     origin a$b.example\n";
        assert_eq!(preferences_for(odd, "", &t), None, "a source that cannot be pinned off stops the run");
        assert_eq!(preferences_for("Package files:\n", "", &t), None, "no sources read, no run");
    }

    #[test]
    fn the_hosts_come_from_the_sources_trindle_ships_and_debians_own_list_only() {
        let dir = std::env::temp_dir().join(format!("trindle-trusted-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let parts = dir.join("sources.list.d");
        std::fs::create_dir_all(&parts).unwrap();
        std::fs::write(parts.join("debian.sources"), "Types: deb\nURIs: http://deb.debian.org/debian https://Security.Debian.org/\nSuites: trixie\n\nTypes: deb\nURIs: http://disabled.example/\nEnabled: no\n").unwrap();
        std::fs::write(parts.join("trindle.sources"), "Types: deb\nURIs: https://apt.trindle.org\nSuites: stable\n").unwrap();
        std::fs::write(parts.join("trindle-backports.sources"), "Types: deb\nURIs: http://deb.debian.org/debian\n").unwrap();
        std::fs::write(parts.join("someone-else.sources"), "Types: deb\nURIs: https://evil.example\n").unwrap();
        for id in ["claude", "custom-evil3-example-stable"] {
            let file = crate::common::sources::file_for(id);
            std::fs::write(parts.join(file.file_name().unwrap()), format!("Types: deb\nURIs: https://{id}.example\n")).unwrap();
        }
        std::fs::write(parts.join("evil.list"), "deb https://evil2.example/ stable main\n").unwrap();
        std::fs::write(dir.join("sources.list"), "# a comment\ndeb [signed-by=/x y] http://mirror.example/debian trixie main\ndeb-src http://mirror.example/debian trixie main\n").unwrap();
        let t = trusted_in(&dir).unwrap();
        assert_eq!(t.debian.iter().map(String::as_str).collect::<Vec<_>>(), ["deb.debian.org", "mirror.example", "security.debian.org"]);
        assert_eq!(t.trindle.iter().map(String::as_str).collect::<Vec<_>>(), ["apt.trindle.org"]);
        assert!(!t.allowed("claude.example") && !t.allowed("custom-evil3-example-stable.example"), "an added source, though written as trindle-*.sources, is never trusted");
        assert!(!t.allowed("evil.example") && !t.allowed("evil2.example") && !t.allowed("disabled.example"), "only those two places are read");
        assert!(t.serves_trindle("apt.trindle.org") && !t.serves_trindle("deb.debian.org"), "Debian's own host is not Trindle's");
        assert_eq!(host_of("https://user:pw@Host.Example:8443/x").as_deref(), Some("host.example"));
        assert_eq!(host_of("file:///var/x").as_deref(), Some(""));
        assert_eq!(host_of("not a uri"), None);
        std::fs::remove_file(parts.join("debian.sources")).unwrap();
        std::fs::remove_file(dir.join("sources.list")).unwrap();
        assert!(trusted_in(&dir).is_none(), "with Debian's own list unread nothing runs");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_third_party_that_claims_debians_or_trindles_origin_never_wins_by_a_higher_version() {
        if Command::new("apt-cache").arg("--version").output().is_err() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("trindle-pins-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("st/lists/partial")).unwrap();
        std::fs::create_dir_all(dir.join("cache/archives/partial")).unwrap();
        let mut sources = String::new();
        let offers = [("debian.test", "Debian", [("libc6", "1.0"), ("trindle", "5.0")]), ("trindle.test", "Trindle", [("trindle", "1.0"), ("trindle-extra", "1.0")]),
                      ("third.test", "Debian", [("libc6", "9.0"), ("trindle", "9.0")]), ("fourth.test", "Trindle", [("trindle", "8.0"), ("trindle-extra", "8.0")])];
        for (host, origin, packages) in offers {
            sources.push_str(&format!("deb [trusted=yes] http://{host}/ ./\n"));
            let text = packages.iter().fold(String::new(), |mut all, (p, v)| {
                all.push_str(&format!("Package: {p}\nVersion: {v}\nArchitecture: all\nMaintainer: x <x@example.com>\nFilename: a.deb\nSize: 1\nSHA256: 00\nDescription: d\n\n"));
                all
            });
            std::fs::write(dir.join(format!("st/lists/{host}_._Packages")), text).unwrap();
            std::fs::write(dir.join(format!("st/lists/{host}_._Release")), format!("Origin: {origin}\nLabel: {origin}\nSuite: stable\nCodename: stable\nComponents: main\nArchitectures: all\nDate: Sat, 05 Dec 2026 00:00:00 UTC\n")).unwrap();
        }
        std::fs::write(dir.join("sources.list"), sources).unwrap();
        std::fs::write(dir.join("empty"), "").unwrap();
        std::fs::write(dir.join("prefs"), "").unwrap();
        let opts: Vec<String> = [("State", dir.join("st")), ("Cache", dir.join("cache")), ("Etc::SourceList", dir.join("sources.list")), ("Etc::SourceParts", dir.join("none")),
            ("Etc::Preferences", dir.join("prefs")), ("Etc::PreferencesParts", dir.join("none")), ("State::status", dir.join("empty"))]
            .iter().flat_map(|(k, v)| ["-o".to_string(), format!("Dir::{k}={}", v.display())]).collect();
        let cache = |opts: &[String], args: &[&str]| String::from_utf8_lossy(&Command::new("apt-cache").args(opts).args(args).output().unwrap().stdout).into_owned();
        let candidate = |opts: &[String], package: &str| cache(opts, &["policy", package]).lines().find_map(|l| l.trim().strip_prefix("Candidate: ").map(String::from)).unwrap_or_default();
        assert_eq!(candidate(&opts, "libc6"), "9.0", "without the pins the third party's higher version would be taken");
        assert_eq!(candidate(&opts, "trindle"), "9.0");
        assert_eq!(candidate(&opts, "trindle-extra"), "8.0");
        let policy = cache(&opts, &["policy"]);
        let apt = dir.join("apt");
        std::fs::create_dir_all(apt.join("sources.list.d")).unwrap();
        for (file, host) in [("debian.sources".into(), "debian.test"), ("trindle.sources".into(), "trindle.test"),
                             (crate::common::sources::file_for("custom-third-test-stable"), "third.test"), (crate::common::sources::file_for("claude"), "fourth.test")] {
            let file: std::path::PathBuf = file;
            std::fs::write(apt.join("sources.list.d").join(file.file_name().unwrap()), format!("Types: deb\nURIs: http://{host}/\nSuites: ./\n")).unwrap();
        }
        let pins = preferences_for(&policy, "", &trusted_in(&apt).unwrap()).unwrap();
        std::fs::write(dir.join("pins"), pins).unwrap();
        let mut pinned = opts.clone();
        pinned.extend(["-o".to_string(), format!("Dir::Etc::Preferences={}", dir.join("pins").display())]);
        assert_eq!(candidate(&pinned, "libc6"), "1.0", "a host that claims Origin: Debian loses to Debian's own");
        assert_eq!(candidate(&pinned, "trindle"), "1.0", "only Trindle's host gives trindle, whoever claims what and however high");
        assert_eq!(candidate(&pinned, "trindle-extra"), "1.0", "and every other trindle package");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
