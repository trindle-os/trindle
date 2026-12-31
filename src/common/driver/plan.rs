//! The rules of what apt may be told to do for a driver.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::store::deb::fields;
use crate::toolkit::t;

pub const NEVER: &[&str] = &[
    "dbus*", "libc6", "libc-bin", "bash", "coreutils", "network-manager",
    "linux-image*", "linux-base", "linux-headers*",
    "grub*", "shim*", "initramfs-tools*", "systemd*", "libsystemd*", "udev", "libudev1", "init", "init-system-helpers", "efibootmgr",
    "greetd", "login", "login.defs", "passwd", "libpam*", "polkitd", "pkexec", "libpolkit*", "sudo*",
    "apt", "apt-*", "libapt*", "dpkg", "libdpkg*",
];

pub fn bare(name: &str) -> &str {
    name.split(':').next().unwrap_or(name)
}

fn listed(name: &str) -> bool {
    NEVER.iter().any(|n| match n.strip_suffix('*') {
        Some(stem) => name.starts_with(stem),
        None => name == *n,
    })
}

pub fn stays(name: &str, needed: &HashSet<String>) -> bool {
    let name = bare(name);
    listed(name) || crate::common::removal::trindle_own(name) || needed.contains(name)
}

const MOST_STATUS: u64 = 64 << 20;

pub fn status_in(dpkg: &Path) -> std::io::Result<String> {
    let mut status = crate::common::files::read_within(&dpkg.join("status"), MOST_STATUS)?;
    let mut since: Vec<PathBuf> = match std::fs::read_dir(dpkg.join("updates")) {
        Ok(found) => found.map(|e| e.map(|e| e.path())).collect::<Result<_, _>>()?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(e),
    };
    since.retain(|p| p.file_name().is_some_and(|n| n.as_encoded_bytes().iter().all(u8::is_ascii_digit)));
    since.sort_unstable();
    for note in since {
        let room = MOST_STATUS.saturating_sub(status.len() as u64);
        status.push_str("\n\n");
        status.push_str(&crate::common::files::read_within(&note, room)?);
    }
    Ok(status)
}

pub fn installed(status: &str) -> HashMap<String, HashMap<String, String>> {
    let mut found: HashMap<String, HashMap<String, String>> = HashMap::new();
    for f in status.split("\n\n").map(fields) {
        let (Some(name), Some(state)) = (f.get("Package").cloned(), f.get("Status").and_then(|s| s.split_whitespace().nth(2))) else { continue };
        if !["not-installed", "config-files"].contains(&state) {
            found.insert(name, f);
        } else if found.get(&name).is_some_and(|had| f.get("Architecture").is_none_or(|a| had.get("Architecture") == Some(a))) {
            found.remove(&name);
        }
    }
    found
}

fn asked(line: &str) -> impl Iterator<Item = &str> {
    line.split([',', '|']).filter_map(|a| a.split_whitespace().next()).map(bare)
}

fn closure(have: &HashMap<String, HashMap<String, String>>, from: Vec<&str>, also: &[&str]) -> HashSet<String> {
    let mut answers: HashMap<&str, Vec<&str>> = HashMap::new();
    for (name, f) in have {
        for v in f.get("Provides").into_iter().flat_map(|p| asked(p)) {
            answers.entry(v).or_default().push(name);
        }
    }
    let mut out = HashSet::new();
    let mut todo = from;
    while let Some(name) = todo.pop() {
        let Some(f) = have.get(name) else { continue };
        if !out.insert(name.to_string()) {
            continue;
        }
        for key in ["Depends", "Pre-Depends"].iter().chain(also) {
            for want in f.get(*key).into_iter().flat_map(|l| asked(l)) {
                todo.extend(have.get_key_value(want).map(|(n, _)| n.as_str()));
                todo.extend(answers.get(want).into_iter().flatten());
            }
        }
    }
    out
}

pub fn needed(status: &str) -> HashSet<String> {
    needed_without(status, "")
}

fn marked(essential: &str, protected: &str, priority: &str) -> bool {
    essential == "yes" || protected == "yes" || matches!(priority, "required" | "important")
}

pub fn needed_without(status: &str, gone: &str) -> HashSet<String> {
    let have = installed(status);
    let roots = have.iter().filter(|(n, f)| {
        let get = |k: &str| f.get(k).map(String::as_str).unwrap_or("");
        *n != gone && marked(get("Essential"), get("Protected"), get("Priority"))
            || *n == "trindle" || n.starts_with("trindle-")
    }).map(|(n, _)| n.as_str()).collect();
    closure(&have, roots, &[])
}

pub fn only_for_it(came: &[String], status: &str, gone: &str, chosen: &HashSet<String>) -> Vec<String> {
    let mut have = installed(status);
    have.remove(gone);
    let mut going: HashSet<&str> = came.iter().map(String::as_str).filter(|c| have.contains_key(*c) && !chosen.contains(*c)).collect();
    loop {
        let staying = have.keys().map(String::as_str).filter(|n| !going.contains(n)).collect();
        let used = closure(&have, staying, &["Recommends"]);
        let before = going.len();
        going.retain(|g| !used.contains(*g));
        if going.len() == before {
            break;
        }
    }
    let mut out: Vec<String> = going.into_iter().map(String::from).collect();
    out.sort();
    out
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Leaving {
    pub go: Vec<String>,
    pub stays: Vec<String>,
}

pub fn leaving(came: &[String], status: &str, gone: &str, chosen: &HashSet<String>, running: &str, another_driver: bool) -> Leaving {
    let needed = needed_without(status, gone);
    let running_headers = format!("linux-headers-{running}");
    let kept = |name: &&String| match name.starts_with("linux-headers") {
        true => another_driver || running.is_empty() || **name == running_headers || needed.contains(*name),
        false => stays(name, &needed),
    };
    let mut keep = chosen.clone();
    keep.extend(came.iter().filter(kept).cloned());
    let go = only_for_it(came, status, gone, &keep);
    let have = installed(status);
    let stays = came.iter().filter(|c| *c != gone && have.contains_key(*c) && !go.contains(c)).cloned().collect();
    Leaving { go, stays }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    NotOffered,
    Unreadable,
    Escapes,
    Arch(String),
    Trindle,
    Essential,
    DebianName(String),
    NoLists,
    Removes(String),
    Changes(String),
    Replaces(String),
    Downgrade,
    Elsewhere(String),
    Overwrites(String),
    Diverts,
    Apt(String),
}

impl Refusal {
    pub fn words(&self) -> String {
        use super::{plain, NAME_MOST};
        let n = |s: &str| plain(s, NAME_MOST);
        match self {
            Refusal::NotOffered => t!("store-driver-not-offered").into(),
            Refusal::Unreadable => t!("store-driver-unreadable").into(),
            Refusal::Escapes => t!("store-driver-bad-path").into(),
            Refusal::Arch(a) => t!("store-driver-arch", arch = n(a)),
            Refusal::Trindle => t!("store-driver-trindle").into(),
            Refusal::Essential => t!("store-driver-essential").into(),
            Refusal::DebianName(p) => t!("store-driver-debian-name", name = n(p)),
            Refusal::NoLists => t!("store-driver-no-lists").into(),
            Refusal::Removes(p) => t!("store-driver-removes-needed", name = n(p)),
            Refusal::Changes(p) => t!("store-driver-changes-needed", name = n(p)),
            Refusal::Replaces(p) => t!("store-driver-replaces", name = n(p)),
            Refusal::Downgrade => t!("store-driver-downgrade").into(),
            Refusal::Elsewhere(p) => t!("store-driver-elsewhere", name = n(p)),
            Refusal::Overwrites(f) => t!("store-driver-overwrites", file = n(f)),
            Refusal::Diverts => t!("store-driver-diverts").into(),
            Refusal::Apt(why) => t!("store-driver-apt", why = plain(why, 4 * NAME_MOST)),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub name: String,
    pub version: String,
    pub old: Option<String>,
    pub origin: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rehearsal {
    pub inst: Vec<Step>,
    pub remv: Vec<(String, String)>,
    pub downgrades: bool,
}

pub fn rehearsal(said: &str) -> Rehearsal {
    let mut out = Rehearsal::default();
    for line in said.lines() {
        out.downgrades |= line.starts_with("The following packages will be DOWNGRADED");
        let mut words = line.splitn(3, ' ');
        let (kind, name, rest) = (words.next().unwrap_or(""), words.next().unwrap_or(""), words.next().unwrap_or(""));
        let old = rest.strip_prefix('[').and_then(|r| r.split(']').next()).map(String::from);
        match kind {
            "Remv" | "Purg" => out.remv.push((bare(name).to_string(), old.unwrap_or_default())),
            "Inst" => {
                let inside = rest.split_once('(').map_or("", |(_, r)| r);
                let (version, from) = inside.split_once(' ').unwrap_or((inside, ""));
                let origin = from.split(" [").next().unwrap_or("").trim_end_matches(')').to_string();
                out.inst.push(Step { name: bare(name).to_string(), version: version.trim_end_matches(')').to_string(), old, origin });
            }
            _ => {}
        }
    }
    out
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Control {
    pub package: String,
    pub version: String,
    pub arch: String,
    pub replaces: Vec<String>,
    pub essential: bool,
}

pub fn control(text: &str) -> Control {
    let mut f = fields(text);
    let replaces = ["Replaces", "Provides"].iter().filter_map(|k| f.get(*k)).flat_map(|l| asked(l)).map(String::from).collect();
    let mut take = |k| f.remove(k).unwrap_or_default();
    let essential = marked(&take("Essential"), &take("Protected"), &take("Priority")) || take("Important") == "yes";
    Control { package: take("Package"), version: take("Version"), arch: take("Architecture"), replaces, essential }
}

pub fn refuse_control(c: &Control, arches: &[String], needed: &HashSet<String>) -> Result<(), Refusal> {
    if !crate::common::apt_choice::valid_name(&c.package) || c.version.is_empty()
        || !c.version.bytes().all(|b| b.is_ascii_alphanumeric() || b".+-~:".contains(&b)) {
        return Err(Refusal::Unreadable);
    }
    if c.arch != "all" && !arches.iter().any(|a| *a == c.arch) {
        return Err(Refusal::Arch(c.arch.clone()));
    }
    if crate::common::removal::trindle_own(&c.package) {
        return Err(Refusal::Trindle);
    }
    if stays(&c.package, needed) {
        return Err(Refusal::DebianName(c.package.clone()));
    }
    if c.essential {
        return Err(Refusal::Essential);
    }
    match c.replaces.iter().find(|r| stays(r, needed)) {
        Some(r) => Err(Refusal::Replaces(r.clone())),
        None => Ok(()),
    }
}

pub fn refuse_rehearsal(r: &Rehearsal, c: &Control, needed: &HashSet<String>) -> Result<(), Refusal> {
    if r.downgrades {
        return Err(Refusal::Downgrade);
    }
    if let Some((name, _)) = r.remv.iter().find(|(n, _)| stays(n, needed)) {
        return Err(Refusal::Removes(name.clone()));
    }
    for s in r.inst.iter().filter(|s| s.name != c.package) {
        if !s.origin.starts_with("Debian") {
            return Err(Refusal::Elsewhere(s.name.clone()));
        }
        if s.old.is_some() && stays(&s.name, needed) {
            return Err(Refusal::Changes(s.name.clone()));
        }
    }
    match r.inst.iter().filter(|s| s.name == c.package).collect::<Vec<_>>()[..] {
        [one] if one.version == c.version => Ok(()),
        _ => Err(Refusal::Unreadable),
    }
}

pub fn own_lists(policy: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut list: Option<String> = None;
    for line in policy.lines().map(str::trim) {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.len() >= 3 && words[0].bytes().all(|b| b.is_ascii_digit()) {
            list = Some(format!("{} {}", words[1], words[2]));
        } else if let Some(release) = line.strip_prefix("release ") {
            let debians = release.split(',').any(|f| matches!(f, "o=Debian" | "o=Debian Backports"));
            if let Some(l) = list.as_ref().filter(|l| debians || l.starts_with("https://apt.trindle.org")) {
                out.insert(l.clone());
            }
        }
    }
    out
}

pub fn from_own_lists(policy_of_name: &str, lists: &HashSet<String>) -> bool {
    policy_of_name.lines().map(|l| l.split_whitespace().collect::<Vec<_>>())
        .any(|w| w.len() >= 3 && lists.contains(&format!("{} {}", w[1], w[2])))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pkg(name: &str, extra: &str) -> String {
        format!("Package: {name}\nStatus: install ok installed\n{extra}\n")
    }

    fn c(name: &str) -> Control {
        control(&format!("Package: {name}\nVersion: 2.1\nArchitecture: amd64\n"))
    }

    const ITSELF: &str = "Inst printer-x (2.1 local-deb [amd64])\n";

    #[test]
    fn what_dpkg_noted_before_a_power_cut_counts_over_its_older_file() {
        let dir = std::env::temp_dir().join(format!("trindle-dpkg-status-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("updates")).unwrap();
        let of = |name: &str, state: &str| format!("Package: {name}\nStatus: install ok {state}\nArchitecture: amd64\nVersion: 1\n");
        std::fs::write(dir.join("status"), format!("{}\n{}", of("gone", "installed"), of("whole", "installed"))).unwrap();
        for (file, text) in [("0000", of("came", "half-installed")), ("0002", of("gone", "not-installed")), ("0001", of("gone", "half-configured")), ("tmp.i", of("half", "unpacked"))] {
            std::fs::write(dir.join("updates").join(file), text).unwrap();
        }
        let mut names: Vec<String> = installed(&status_in(&dir).unwrap()).into_keys().collect();
        names.sort();
        assert_eq!(names, ["came", "whole"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn each_name_on_the_list_is_never_removed() {
        let none = HashSet::new();
        for n in NEVER {
            let name = n.replace('*', "-x");
            let said = format!("{ITSELF}Remv {name} [1.0]\n");
            assert_eq!(refuse_rehearsal(&rehearsal(&said), &c("printer-x"), &none), Err(Refusal::Removes(name.clone())), "{n}");
            assert!(refuse_control(&c(&name), &["amd64".into()], &none).is_err(), "{n}: a file may not bear its name");
        }
        for trindles in ["trindle", "trindle-mcp"] {
            assert_eq!(refuse_control(&c(trindles), &["amd64".into()], &none), Err(Refusal::Trindle));
        }
        assert!(!stays("printer-x", &none));
    }

    #[test]
    fn what_trindle_needs_and_what_dpkg_marks_stay() {
        let status = [pkg("trindle", "Depends: libfoo (>= 1) | other, wm:any"), pkg("libfoo", "Depends: libbar"), pkg("libbar", ""),
                      pkg("wm", ""), pkg("base", "Priority: required"), pkg("ess", "Essential: yes"), pkg("loose", "")].join("\n");
        let needed = needed(&status);
        for n in ["libfoo", "libbar", "wm", "base", "ess", "trindle"] {
            assert!(needed.contains(n), "{n}");
        }
        assert!(!needed.contains("loose"));
    }

    #[test]
    fn a_rehearsal_is_read_and_held_to_the_rules() {
        let none = HashSet::new();
        let good = format!("Inst dkms (3.2-1 Debian:13.1/stable [all])\n{ITSELF}Remv old-x [1.0]\nConf dkms (3.2-1 Debian:13.1/stable [all])\n");
        let r = rehearsal(&good);
        assert_eq!(r.inst[0], Step { name: "dkms".into(), version: "3.2-1".into(), old: None, origin: "Debian:13.1/stable".into() });
        assert_eq!(r.remv, [("old-x".to_string(), "1.0".to_string())]);
        assert_eq!(refuse_rehearsal(&r, &c("printer-x"), &none), Ok(()));
        let refused = |said: String| refuse_rehearsal(&rehearsal(&said), &c("printer-x"), &none);
        assert_eq!(refused(format!("Inst libx (1 Example:1/stable [amd64])\n{ITSELF}")), Err(Refusal::Elsewhere("libx".into())));
        assert_eq!(refused(format!("Inst systemd [1] (2 Debian:13/stable [amd64])\n{ITSELF}")), Err(Refusal::Changes("systemd".into())));
        assert_eq!(refused(format!("The following packages will be DOWNGRADED:\n  a\n{ITSELF}")), Err(Refusal::Downgrade));
        assert_eq!(refused("Inst printer-x (9 local-deb [amd64])\n".into()), Err(Refusal::Unreadable));
        assert_eq!(refused(String::new()), Err(Refusal::Unreadable));
    }

    #[test]
    fn a_wrong_computer_or_a_taken_place_is_refused() {
        let none = HashSet::new();
        assert_eq!(refuse_control(&c("printer-x"), &["arm64".into()], &none), Err(Refusal::Arch("amd64".into())));
        let takes = control("Package: printer-x\nVersion: 1\nArchitecture: all\nReplaces: sudo (<< 9)\n");
        assert_eq!(refuse_control(&takes, &[], &none), Err(Refusal::Replaces("sudo".into())));
        let odd = control("Package: printer-x\nVersion: 1; rm\nArchitecture: all\n");
        assert_eq!(refuse_control(&odd, &[], &none), Err(Refusal::Unreadable));
    }

    #[test]
    fn a_debian_name_is_known_by_the_lists_apt_holds() {
        let policy = "Package files:\n 100 /var/lib/dpkg/status\n     release a=now\n 500 http://mirror.example/debian trixie/main amd64 Packages\n     release v=13,o=Debian,a=stable\n     origin mirror.example\n 500 https://apt.trindle.org stable/main amd64 Packages\n     release o=.\n 500 https://apt.example.com stable/main amd64 Packages\n     release o=Example\n";
        let lists = own_lists(policy);
        assert_eq!(lists.len(), 2, "{lists:?}");
        let of = |url: &str| format!("x:\n  Installed: (none)\n  Version table:\n     1.0 500\n        500 {url} amd64 Packages\n");
        assert!(from_own_lists(&of("http://mirror.example/debian trixie/main"), &lists));
        assert!(!from_own_lists(&of("https://apt.example.com stable/main"), &lists));
        assert!(!from_own_lists("x:\n  Installed: 1\n  Version table:\n *** 1 100\n        100 /var/lib/dpkg/status\n", &lists));
    }

    #[test]
    fn a_file_that_calls_itself_essential_is_refused() {
        for said in ["Essential: yes", "Protected: yes", "Important: yes", "Priority: required", "Priority: important"] {
            let text = format!("Package: printer-x\nVersion: 1\nArchitecture: all\n{said}\n");
            assert!(refuse_control(&control(&text), &[], &HashSet::new()).is_err(), "{said}");
        }
        let plain = control("Package: printer-x\nVersion: 1\nArchitecture: all\nPriority: optional\n");
        assert_eq!(refuse_control(&plain, &[], &HashSet::new()), Ok(()));
    }

    #[test]
    fn kernel_headers_go_with_their_driver_unless_running_or_still_used() {
        let status = [pkg("drv", "Depends: dkms"), pkg("dkms", ""), pkg("linux-headers-1-amd64", "Depends: linux-headers-1-common, linux-kbuild-1"),
                      pkg("linux-headers-1-common", ""), pkg("linux-kbuild-1", "")].join("\n");
        let came: Vec<String> = ["dkms", "linux-headers-1-amd64", "linux-headers-1-common", "linux-kbuild-1"].map(String::from).into();
        let none = HashSet::new();
        let of = |running: &str, other: bool| leaving(&came, &status, "drv", &none, running, other);
        assert_eq!(of("2-amd64", false), Leaving { go: came.clone(), stays: Vec::new() });
        for kept in [of("1-amd64", false), of("2-amd64", true), of("", false)] {
            assert_eq!(kept.go, ["dkms"], "{kept:?}");
            assert_eq!(kept.stays, came[1..], "{kept:?}");
        }
        let chosen: HashSet<String> = ["linux-headers-1-amd64".to_string()].into();
        assert_eq!(leaving(&came, &status, "drv", &chosen, "2-amd64", false).stays, came[1..]);
    }

    #[test]
    fn only_what_nothing_else_needs_goes_with_it() {
        let status = [pkg("drv", "Depends: dkms"), pkg("dkms", "Depends: make"), pkg("make", ""), pkg("shared", ""),
                      pkg("app", "Depends: shared"), pkg("picked", "")].join("\n");
        let came: Vec<String> = ["dkms", "make", "shared", "picked", "gone-already"].map(String::from).into();
        let chosen: HashSet<String> = ["picked".to_string()].into();
        assert_eq!(only_for_it(&came, &status, "drv", &chosen), ["dkms", "make"]);
        let held = status + "\n" + &pkg("other", "Recommends: dkms");
        assert!(only_for_it(&came, &held, "drv", &chosen).is_empty());
    }
}
