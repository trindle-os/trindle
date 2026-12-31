//! One package file read, and apt asked what installing it would do.

use std::collections::HashSet;
use std::path::Path;

use sha2::Digest;

use super::plan::{self, Control, Refusal};
use super::record::Installed;
use super::{holds, listing, merged, shown_name, BadList, Entry, Holds};

pub type Ask<'a> = dyn FnMut(&[&str]) -> Result<String, String> + 'a;

pub struct Computer<'a> {
    pub status: &'a str,
    pub info: &'a Path,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub package: String,
    pub version: String,
    pub name: String,
    pub holds: Holds,
    pub also: Vec<(String, String)>,
    pub removes: Vec<(String, String)>,
    pub headers: Option<String>,
}

impl Plan {
    pub fn fingerprint(&self, sha: &str) -> String {
        let mut lines: Vec<String> = self.also.iter().map(|(n, v)| format!("+{n}={v}"))
            .chain(self.removes.iter().map(|(n, v)| format!("-{n}={v}"))).collect();
        lines.sort();
        let all = format!("{sha}\n{}={}\n{}", self.package, self.version, lines.join("\n"));
        trindle_shared::chip_pin::approve::hex(&sha2::Sha256::digest(all.as_bytes()))
    }
}

pub(crate) const LIST: &str = r#"dpkg-deb --fsys-tarfile "$1" | tar --numeric-owner --quoting-style=escape -tvf - | head -c 33554432"#;
const LIST_MOST: usize = 33_554_432;
pub(crate) const ONE: &str = r#"dpkg-deb --fsys-tarfile "$1" | tar -xOf - -- "$2" | { head -c 65536; cat > /dev/null; }"#;
pub(crate) const DIVERTS: &str = r#"dpkg-deb --ctrl-tarfile "$1" | tar -xOf - | { grep -a -c dpkg-divert || [ $? = 1 ]; }"#;
const READ_SECONDS: &str = "120";

fn shell(ask: &mut Ask, script: &str, args: &[&str]) -> Result<String, Refusal> {
    let mut argv = vec!["timeout", READ_SECONDS, "bash", "-o", "pipefail", "-c", script, "bash"];
    argv.extend(args);
    ask(&argv).map_err(|_| Refusal::Unreadable)
}

fn contents(ask: &mut Ask, file: &str) -> Result<Vec<Entry>, Refusal> {
    let said = shell(ask, LIST, &[file])?;
    if said.len() >= LIST_MOST {
        return Err(Refusal::Unreadable);
    }
    listing(&said).map_err(|bad| match bad {
        BadList::Unreadable => Refusal::Unreadable,
        BadList::Escapes => Refusal::Escapes,
    })
}

fn overwritten(entries: &[Entry], info: &Path, own: &str) -> Option<String> {
    let ours: HashSet<String> = entries.iter().filter(|e| !e.is_dir()).map(|e| merged(&e.path)).collect();
    let lists = std::fs::read_dir(info).ok()?.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "list"));
    for list in lists {
        let owner = list.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        if plan::bare(&owner) == own {
            continue;
        }
        let text = std::fs::read_to_string(&list).unwrap_or_default();
        if let Some(hit) = text.lines().map(|l| merged(l.trim_start_matches('/'))).find(|l| ours.contains(l)) {
            return Some(hit);
        }
    }
    None
}

fn headers(ask: &mut Ask, h: &Holds, status: &str) -> Result<Option<String>, Refusal> {
    if h.dkms.is_empty() {
        return Ok(None);
    }
    let release = ask(&["uname", "-r"]).map_err(Refusal::Apt)?;
    let name = format!("linux-headers-{}", release.trim());
    if !crate::common::apt_choice::valid_name(&name) {
        return Err(Refusal::Unreadable);
    }
    Ok((!plan::installed(status).contains_key(&name)).then_some(name))
}

pub fn install_words<'a>(file: &'a str, headers: Option<&'a str>) -> Vec<&'a str> {
    let mut words = vec!["--no-install-recommends", "install", "--", file];
    words.extend(headers);
    words
}

fn rehearse(ask: &mut Ask, file: &str, headers: Option<&str>) -> Result<plan::Rehearsal, Refusal> {
    let mut argv = vec!["apt-get", "-s", "-q"];
    argv.extend(install_words(file, headers));
    ask(&argv).map(|said| plan::rehearsal(&said)).map_err(Refusal::Apt)
}

fn launcher(ask: &mut Ask, file: &str, entries: &[Entry]) -> Option<String> {
    let found: Vec<&Entry> = entries.iter()
        .filter(|e| e.mode.starts_with('-') && e.path.starts_with("usr/share/applications/") && e.path.ends_with(".desktop")).collect();
    let [one] = found[..] else { return None };
    shell(ask, ONE, &[file, &format!("./{}", one.path)]).ok()
}

fn read(ask: &mut Ask, file: &str, needed: &HashSet<String>) -> Result<(Control, Vec<Entry>, Holds), Refusal> {
    let text = ask(&["dpkg-deb", "-f", file]).map_err(|_| Refusal::Unreadable)?;
    let control = plan::control(&text);
    let mut arches = Vec::new();
    for which in ["--print-architecture", "--print-foreign-architectures"] {
        arches.extend(ask(&["dpkg", which]).map_err(Refusal::Apt)?.lines().map(|l| l.trim().to_string()));
    }
    plan::refuse_control(&control, &arches, needed)?;
    let entries = contents(ask, file)?;
    let held = holds(&entries);
    if !held.offered() {
        return Err(Refusal::NotOffered);
    }
    Ok((control, entries, held))
}

pub fn look(ask: &mut Ask, file: &str, computer: &Computer) -> Result<Plan, Refusal> {
    let needed = plan::needed(computer.status);
    let (control, entries, held) = read(ask, file, &needed)?;
    let lists = plan::own_lists(&ask(&["apt-cache", "policy"]).map_err(Refusal::Apt)?);
    if lists.is_empty() {
        return Err(Refusal::NoLists);
    }
    let named = ask(&["apt-cache", "policy", "--", &control.package]).map_err(Refusal::Apt)?;
    if plan::from_own_lists(&named, &lists) {
        return Err(Refusal::DebianName(control.package));
    }
    if shell(ask, DIVERTS, &[file])?.trim() != "0" {
        return Err(Refusal::Diverts);
    }
    if let Some(hit) = overwritten(&entries, computer.info, &control.package) {
        return Err(Refusal::Overwrites(hit));
    }
    let headers = headers(ask, &held, computer.status)?;
    let said = rehearse(ask, file, headers.as_deref())?;
    plan::refuse_rehearsal(&said, &control, &needed)?;
    let name = shown_name(launcher(ask, file, &entries).as_deref(), &control.package);
    let also = said.inst.iter().filter(|s| s.name != control.package).map(|s| (s.name.clone(), s.version.clone())).collect();
    Ok(Plan { package: control.package, version: control.version, name, holds: held, also, removes: said.remv, headers })
}

pub fn leaving_now(ask: &mut Ask, entry: &Installed, status: &str, sources: &Path) -> plan::Leaving {
    let chosen = match ask(&["apt-mark", "showmanual"]) {
        Ok(said) => said.lines().map(|l| plan::bare(l.trim()).to_string()).collect(),
        Err(_) => entry.came.iter().cloned().collect(),
    };
    let running = ask(&["uname", "-r"]).map(|r| r.trim().to_string()).unwrap_or_default();
    plan::leaving(&entry.came, status, &entry.package, &chosen, &running, another_driver(sources, &entry.holds.dkms))
}

fn another_driver(sources: &Path, own: &[String]) -> bool {
    match std::fs::read_dir(sources) {
        Ok(found) => found.flatten().any(|e| e.path().join("dkms.conf").exists() && !own.iter().any(|o| e.file_name() == o.as_str())),
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SecureBoot {
    KeyNotApproved,
    MayNotLoad,
}

pub fn secure_boot(on: bool, h: &Holds, key_approved: bool) -> Option<SecureBoot> {
    if !on {
        None
    } else if h.module {
        Some(SecureBoot::MayNotLoad)
    } else {
        (!h.dkms.is_empty() && !key_approved).then_some(SecureBoot::KeyNotApproved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn looked(tag: &str, change: &[(&str, &str)]) -> Result<Plan, Refusal> {
        let info = std::env::temp_dir().join(format!("trindle-driver-look-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&info).unwrap();
        std::fs::write(info.join("other:amd64.list"), "/lib/systemd/system/other.service\n").unwrap();
        let normal = [
            ("dpkg-deb -f", "Package: printer-x\nVersion: 2.1\nArchitecture: amd64\n"),
            ("dpkg --print-architecture", "amd64\n"), ("dpkg --print-foreign-architectures", ""),
            (LIST, "-rw-r--r-- 0/0 5 2026-01-01 00:00 ./usr/lib/systemd/system/printer-x.service\n"),
            ("apt-cache policy --", ""),
            ("apt-cache policy", " 500 http://deb.debian.org/debian trixie/main amd64 Packages\n     release v=13,o=Debian\n"),
            (DIVERTS, "0\n"), ("apt-get -s", "Inst printer-x (2.1 local-deb [amd64])\n"),
        ];
        let mut ask = |argv: &[&str]| {
            let line = argv.join(" ");
            change.iter().chain(&normal).find(|(part, _)| line.contains(part)).map(|(_, said)| said.to_string()).ok_or(line)
        };
        let found = look(&mut ask, "held.deb", &Computer { status: "", info: &info });
        let _ = std::fs::remove_dir_all(&info);
        found
    }

    #[test]
    fn made_up_bad_packages_are_each_refused() {
        assert_eq!(looked("good", &[]).map(|p| p.package), Ok("printer-x".into()));
        let theirs = "-rw-r--r-- 0/0 5 2026-01-01 00:00 ./lib/systemd/system/other.service\n";
        assert_eq!(looked("over", &[(LIST, theirs)]), Err(Refusal::Overwrites("usr/lib/systemd/system/other.service".into())));
        assert_eq!(looked("divert", &[(DIVERTS, "1\n")]), Err(Refusal::Diverts));
        let trindle = "Package: trindle-x\nVersion: 1\nArchitecture: amd64\n";
        assert_eq!(looked("own", &[("dpkg-deb -f", trindle)]), Err(Refusal::Trindle));
        let arm = "Package: printer-x\nVersion: 2.1\nArchitecture: arm64\n";
        assert_eq!(looked("arch", &[("dpkg-deb -f", arm)]), Err(Refusal::Arch("arm64".into())));
        let elsewhere = "Inst helper (1 Sly:1/stable [all])\nInst printer-x (2.1 local-deb [amd64])\n";
        assert_eq!(looked("else", &[("apt-get -s", elsewhere)]), Err(Refusal::Elsewhere("helper".into())));
        let sudo = "Remv sudo [1.9]\nInst printer-x (2.1 local-deb [amd64])\n";
        assert_eq!(looked("sudo", &[("apt-get -s", sudo)]), Err(Refusal::Removes("sudo".into())));
        assert_eq!(looked("lists", &[("apt-cache policy", "")]), Err(Refusal::NoLists));
    }

    fn reading_with(tag: &str, ends: u8, size: usize) -> (std::path::PathBuf, impl FnMut(&[&str]) -> Result<String, String>) {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("trindle-driver-pipe-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("f"), "x\n".repeat(size / 2)).unwrap();
        let stub = dir.join("dpkg-deb");
        std::fs::write(&stub, format!("#!/bin/sh\ntar -cf - -C '{}' f\nexit {ends}\n", dir.display())).unwrap();
        std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = format!("{}:/usr/bin:/bin", dir.display());
        let ask = move |argv: &[&str]| {
            let out = std::process::Command::new(argv[0]).args(&argv[1..]).env("PATH", &path).output().map_err(|e| e.to_string())?;
            if out.status.success() { Ok(String::from_utf8_lossy(&out.stdout).into_owned()) } else { Err("failed".into()) }
        };
        (dir, ask)
    }

    #[test]
    fn a_pipe_that_fails_part_way_is_unreadable() {
        let (dir, mut ask) = reading_with("fails", 2, 10);
        assert_eq!(contents(&mut ask, "x.deb"), Err(Refusal::Unreadable));
        assert_eq!(shell(&mut ask, ONE, &["x.deb", "f"]), Err(Refusal::Unreadable));
        assert_eq!(shell(&mut ask, DIVERTS, &["x.deb"]), Err(Refusal::Unreadable));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_whole_pipe_is_read_and_the_first_part_of_a_long_file_is_no_failure() {
        let (dir, mut ask) = reading_with("whole", 0, 400_000);
        assert_eq!(contents(&mut ask, "x.deb").map(|e| e.len()), Ok(1));
        assert_eq!(shell(&mut ask, ONE, &["x.deb", "f"]).map(|t| t.len()), Ok(65536));
        assert_eq!(shell(&mut ask, DIVERTS, &["x.deb"]).map(|t| t.trim().to_string()), Ok("0".into()));
        let _ = std::fs::remove_dir_all(dir);
    }
}
