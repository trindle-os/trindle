//! Installing a .deb that holds a driver or a background service on the whole computer, and taking it off.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::File;
use std::io::Read;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use sha2::Digest;

use super::packages::{installed_version, simulated};
use super::updates::{no_questions, APT_QUIET, KEEP_ALL};
use super::{at, held, reading, replace, run, Outcome};
use crate::common::driver::look::{install_words, leaving_now, look, Computer, Plan};
use crate::common::driver::record::{self, Installed};
use crate::common::driver::{plain, plan, Holds};
use crate::common::gentle;
use crate::toolkit::t;

const MOST_DEB: u64 = 1 << 30;
const MOST_APT_FILES: usize = 2000;
const MOST_APT_BYTES: u64 = 16 << 20;
const INSTALL_SECONDS: &str = "2700";
const REMOVE_SECONDS: &str = "900";
pub const AGAIN: &str = "trindle-driver-again";
pub const NO_SNAPSHOT: &str = "trindle-driver-no-snapshot";
pub const LEFT: &str = "trindle-driver-left";
const SNAPPER: &str = "/etc/snapper/configs/root";
const APT_DIR: &str = "/etc/apt";
const DPKG: &str = "/var/lib/dpkg";
const INFO: &str = "/var/lib/dpkg/info";
const SOURCES: &str = "/usr/src";
const BUILD_FAILED: &str = "Error!";
const BUILDS: &str = "/var/lib/dkms";
const SIGNING: [&str; 2] = ["/var/lib/dkms/mok.key", "/var/lib/dkms/mok.pub"];
const BUILDER: &str = "/usr/sbin/dkms";

fn asker() -> Result<u32, String> {
    std::env::var("PKEXEC_UID").ok().and_then(|u| u.parse().ok()).ok_or_else(|| t!("admin-pkexec-only").into())
}

fn folder() -> Result<File, String> {
    let dir = at(record::FOLDER);
    std::fs::DirBuilder::new().recursive(true).mode(0o755).create(&dir).map_err(|e| e.to_string())?;
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    super::folder_kept(&dir)?;
    held(&dir.join("lock")).map_err(|e| e.to_string())
}

fn sha_of(file: &Path) -> Result<String, String> {
    let from = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW).open(file).map_err(|_| t!("store-driver-not-same").to_string())?;
    let mut sum = sha2::Sha256::new();
    std::io::copy(&mut gentle::In::new(from), &mut sum).map_err(|e| e.to_string())?;
    Ok(trindle_shared::chip_pin::approve::hex(&sum.finalize()))
}

pub(super) fn take(args: &[String]) -> Outcome {
    if !args.is_empty() {
        return Err("usage: trindle-admin driver-take < FILE".into());
    }
    let uid = asker()?;
    let input = std::os::fd::AsFd::as_fd(&std::io::stdin()).try_clone_to_owned().map_err(|e| e.to_string())?;
    println!("{}", take_from(File::from(input), uid, MOST_DEB)?);
    Ok(())
}

fn copy_at_most(input: File, out: &File, most: u64) -> std::io::Result<u64> {
    let mut to = gentle::Out::new(out.try_clone()?, &|_| {});
    let copied = gentle::pour(&mut gentle::In::rest(input)?.take(most), &mut to, &mut || true)?;
    to.finish_now()?;
    out.sync_all()?;
    Ok(copied)
}

fn take_from(input: File, uid: u32, most: u64) -> Result<String, String> {
    use std::os::fd::AsRawFd;
    let found = input.metadata().map_err(|_| t!("store-driver-not-regular").to_string())?;
    if !found.is_file() {
        return Err(t!("store-driver-not-regular").into());
    }
    if found.len() > most {
        return Err(t!("store-driver-too-big").into());
    }
    let place = std::fs::read_link(format!("/proc/self/fd/{}", input.as_raw_fd())).map_err(|_| t!("store-driver-not-regular").to_string())?;
    let _held = folder()?;
    let (deb, from) = record::held(uid);
    let (deb, part) = (at(deb), at(format!("{}/held-{uid}.part", record::FOLDER)));
    super::gone(&part)?;
    super::gone(&deb)?;
    let out = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o644).open(&part).map_err(|e| e.to_string())?;
    let copied = copy_at_most(input, &out, most + 1);
    match copied {
        Ok(n) if n <= most => {}
        other => {
            super::gone(&part)?;
            return Err(other.map_or_else(|e| e.to_string(), |_| t!("store-driver-too-big").into()));
        }
    }
    out.set_permissions(std::fs::Permissions::from_mode(0o644)).map_err(|e| e.to_string())?;
    replace(&at(from), place.to_string_lossy().as_bytes(), 0o644)?;
    std::fs::rename(&part, &deb).map_err(|e| e.to_string())?;
    sha_of(&deb)
}

fn status() -> Result<String, String> {
    plan::status_in(&at(DPKG)).map_err(|e| t!("admin-file-not-read", why = e.to_string(), path = DPKG.to_string()))
}

fn list() -> Result<Vec<Installed>, String> {
    record::read(&at(record::LIST)).map_err(|e| t!("admin-file-not-read", why = e.to_string(), path = record::LIST.to_string()))
}

fn note(package: &str, entry: Option<Installed>) -> Outcome {
    let mut all = list()?;
    all.retain(|i| i.package != package);
    all.extend(entry);
    let text = serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?;
    replace(&at(record::LIST), text.as_bytes(), 0o644)
}

struct Wanted<'a> {
    package: &'a str,
    place: &'a str,
    sha: &'a str,
    plan: &'a str,
    no_snapshot: bool,
}

fn wanted(args: &[String]) -> Result<Wanted<'_>, String> {
    let usage = || "usage: trindle-admin driver-install PACKAGE FILE SUM PLAN [no-snapshot]".to_string();
    let [package, place, sha, plan, rest @ ..] = args else { return Err(usage()) };
    let no_snapshot = match rest {
        [] => false,
        [word] if word == "no-snapshot" => true,
        _ => return Err(usage()),
    };
    Ok(Wanted { package, place, sha, plan, no_snapshot })
}

pub(super) fn install(args: &[String]) -> Outcome {
    let wanted = wanted(args)?;
    install_for(asker()?, &wanted)
}

fn checked(uid: u32, w: &Wanted) -> Result<(PathBuf, Plan), String> {
    let (deb, from) = record::held(uid);
    let deb = at(deb);
    let place = super::kept(&at(from))?;
    if sha_of(&deb)? != w.sha || plain(&place, 4096) != plain(w.place, 4096) {
        return Err(t!("store-driver-not-same").into());
    }
    let status = status()?;
    let computer = Computer { status: &status, info: &at(INFO) };
    let file = deb.display().to_string();
    let plan = look(&mut |argv| simulated(argv), &file, &computer).map_err(|no| no.words())?;
    if plan.package != w.package || plan.fingerprint(w.sha) != w.plan {
        println!("{AGAIN}");
        return Err(t!("store-driver-changed").into());
    }
    Ok((deb, plan))
}

fn snapshot(name: &str) -> Outcome {
    if !at(SNAPPER).exists() {
        return Ok(());
    }
    super::snapshots::create(&[t!("store-driver-snapshot-name", name = name)]).map_err(|why| {
        println!("{NO_SNAPSHOT}");
        format!("{} {why}", t!("store-driver-snapshot-failed"))
    })
}

fn install_for(uid: u32, w: &Wanted) -> Outcome {
    let _held = folder()?;
    let (deb, plan) = checked(uid, w)?;
    if !w.no_snapshot {
        snapshot(&plan.name)?;
    }
    super::install_gap::wait_for_dpkg();
    let before = Before::of(&plan)?;
    let was = list()?.into_iter().find(|i| i.package == plan.package);
    let there = others_things(&before, was.as_ref());
    let mut came: BTreeSet<String> = was.iter().flat_map(|i| i.came.clone()).collect();
    came.extend(plan.also.iter().map(|(n, _)| n.clone()).filter(|n| !before.packages.contains(n)));
    let mut entry = Installed { package: plan.package.clone(), version: plan.version.clone(), name: plan.name.clone(),
                                holds: plan.holds.clone(), came: came.into_iter().collect(), done: false,
                                there: Some(there.clone()) };
    note(&plan.package, Some(entry.clone()))?;
    let done = apt_install(&deb, &plan).map_err(|why| (not_installed(&plan.name, &why), why))
        .and_then(|()| built(&plan.holds).and_then(|()| before.same_diversions(&plan.name)).map_err(|said| (said, String::new())))
        .and_then(|()| marked_as_brought(&plan).map_err(|why| (not_installed(&plan.name, &why), why)));
    let tidied = before.put_back(&plan);
    match done {
        Ok(()) => {
            entry.done = true;
            note(&plan.package, Some(entry))?;
            let (deb, from) = record::held(uid);
            tidied.and(super::gone(&at(deb))).and(super::gone(&at(from)))
        }
        Err((said, why)) => Err(match taken_off(&plan, &before, &there, was) {
            Ok(left) => super::and_undone(with_removed([said, why, left].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "), &plan), tidied),
            Err(stuck) => with_removed(format!("{stuck} {why}").trim().to_string(), &plan),
        }),
    }
}

fn not_installed(name: &str, why: &str) -> String {
    if why.starts_with(BUILD_FAILED) { t!("store-driver-build").into() } else { t!("store-driver-failed", name = name) }
}

fn marked_as_brought(plan: &Plan) -> Outcome {
    match &plan.headers {
        Some(headers) => run(&["apt-mark", "auto", headers], None),
        None => Ok(()),
    }
}

fn with_removed(why: String, plan: &Plan) -> String {
    let have = match status() {
        Ok(status) => plan::installed(&status),
        Err(also) => return format!("{why} {also}"),
    };
    let gone: Vec<&str> = plan.removes.iter().map(|(n, _)| n.as_str()).filter(|n| !have.contains_key(*n)).collect();
    match gone.is_empty() {
        true => why,
        false => format!("{why} {}", t!("store-driver-removed", what = gone.join(", "))),
    }
}

fn apt_install(deb: &Path, plan: &Plan) -> Outcome {
    no_questions();
    let file = deb.display().to_string();
    let mut args = APT_QUIET.to_vec();
    args.extend(["-o", "Dpkg::Use-Pty=0"]);
    if plan.removes.is_empty() {
        args.extend(KEEP_ALL.iter().filter(|w| **w == "--no-remove"));
    }
    args.extend(install_words(&file, plan.headers.as_deref()));
    apt(INSTALL_SECONDS, &args)
}

const STATUS_APART: &str = r#"exec timeout "$@" 3>&1 1>&2"#;

fn apt_command(seconds: &str, args: &[&str]) -> std::process::Command {
    let mut limited = std::process::Command::new("sh");
    limited.args(["-c", STATUS_APART, "sh", "--kill-after=30", seconds, "apt-get", "-o", "APT::Status-Fd=3", "-o", super::LOCK_WAIT]).args(args).env("LC_ALL", "C");
    limited
}

fn apt(seconds: &str, args: &[&str]) -> Outcome {
    super::install_gap::wait_for_dpkg();
    #[cfg(test)]
    if let Some(answer) = super::stand_in::run(&[&["apt-get"][..], args].concat()) {
        return answer;
    }
    super::gentle();
    super::said::heard(apt_command(seconds, args), "apt-get")
}

fn dpkg(args: &[&str]) -> Outcome {
    let held = super::install_gap::dpkg_lock();
    let argv = [&["timeout", "--kill-after=30", REMOVE_SECONDS, "dpkg"][..], args].concat();
    #[cfg(test)]
    if let Some(answer) = super::stand_in::run(&argv) {
        return answer;
    }
    let mut limited = std::process::Command::new(argv[0]);
    limited.args(&argv[1..]).env("LC_ALL", "C");
    if held.is_some() {
        limited.env("DPKG_FRONTEND_LOCKED", "true");
    }
    super::said::heard(limited, "dpkg")
}

fn built(holds: &Holds) -> Outcome {
    if holds.dkms.is_empty() {
        return Ok(());
    }
    let release = reading(&["uname", "-r"]);
    let said = reading(&["dkms", "status", "-k", release.trim()]);
    let ready: HashSet<String> = said.lines().filter(|l| l.trim_end().ends_with(": installed"))
        .filter_map(|l| l.split(',').next()).map(|m| m.trim().replacen('/', "-", 1)).collect();
    if holds.dkms.iter().all(|d| ready.contains(d)) { Ok(()) } else { Err(t!("store-driver-build").into()) }
}

#[derive(PartialEq)]
enum Was {
    File(Vec<u8>, u32),
    Link(PathBuf),
}

fn apt_files() -> Result<BTreeMap<PathBuf, Was>, String> {
    let top = at(APT_DIR);
    let mut out = BTreeMap::new();
    let (mut todo, mut bytes) = (vec![top.clone()], 0u64);
    while let Some(dir) = todo.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            other => other.map_err(|e| e.to_string())?,
        };
        for e in entries {
            let path = e.map_err(|e| e.to_string())?.path();
            let meta = std::fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
            let name = path.strip_prefix(&top).map_err(|e| e.to_string())?.to_path_buf();
            if meta.is_dir() {
                todo.push(path);
                continue;
            }
            bytes += meta.len();
            if out.len() >= MOST_APT_FILES || bytes > MOST_APT_BYTES {
                return Err(t!("admin-file-not-read", why = t!("store-driver-too-big"), path = APT_DIR.to_string()));
            }
            let was = if meta.is_symlink() {
                Was::Link(std::fs::read_link(&path).map_err(|e| e.to_string())?)
            } else {
                Was::File(std::fs::read(&path).map_err(|e| e.to_string())?, meta.permissions().mode() & 0o7777)
            };
            out.insert(name, was);
        }
    }
    Ok(out)
}

struct Before {
    apt: BTreeMap<PathBuf, Was>,
    diversions: String,
    keys: String,
    packages: HashSet<String>,
    signing_key: bool,
    there: Vec<String>,
    version: Option<String>,
}

impl Before {
    fn of(plan: &Plan) -> Result<Before, String> {
        Ok(Before {
            apt: apt_files()?,
            diversions: reading(&["dpkg-divert", "--list"]),
            keys: reading(&crate::common::key_enrolment::pending_command()),
            signing_key: at(SIGNING[0]).exists(),
            there: there_now(&plan.holds)?,
            packages: plan::installed(&status()?).into_keys().collect(),
            version: installed_version(&plan.package),
        })
    }

    fn same_diversions(&self, name: &str) -> Outcome {
        let had: HashSet<&str> = self.diversions.lines().collect();
        match reading(&["dpkg-divert", "--list"]).lines().all(|l| had.contains(l)) {
            true => Ok(()),
            false => Err(t!("store-driver-diverted", name = name)),
        }
    }

    fn put_back(&self, plan: &Plan) -> Outcome {
        let mut told: HashSet<PathBuf> = plan.holds.apt.iter().map(PathBuf::from).collect();
        for (name, _) in &plan.also {
            for list in [format!("{INFO}/{name}.list"), format!("{INFO}/{name}:amd64.list")] {
                told.extend(std::fs::read_to_string(at(list)).unwrap_or_default().lines().map(|l| PathBuf::from(l.trim_start_matches('/'))));
            }
        }
        let told = |below: &Path| told.contains(&Path::new("etc/apt").join(below));
        let now = apt_files()?;
        let mut done = Ok(());
        for below in now.keys().filter(|p| !self.apt.contains_key(*p) && !told(p)) {
            done = done.and(super::gone(&at(APT_DIR).join(below)));
        }
        for (below, was) in self.apt.iter().filter(|(p, was)| now.get(*p) != Some(*was) && !told(p)) {
            done = done.and(put(&at(APT_DIR).join(below), was));
        }
        use crate::common::key_enrolment::{pending_command, revoke_command};
        if self.keys.trim().is_empty() && !reading(&pending_command()).trim().is_empty() {
            done = done.and(run(&revoke_command(), None));
        }
        done
    }
}

fn put(path: &Path, was: &Was) -> Outcome {
    super::gone(path)?;
    match was {
        Was::File(bytes, mode) => replace(path, bytes, *mode),
        Was::Link(to) => std::os::unix::fs::symlink(to, path).map_err(|e| e.to_string()),
    }
}

fn taken_off(plan: &Plan, before: &Before, there: &[String], was: Option<Installed>) -> Result<String, String> {
    let kept = before.version.is_some() && installed_version(&plan.package) == before.version;
    let there = if kept { &before.there[..] } else { there };
    let now = plan::installed(&status()?);
    let mut names: Vec<String> = plan.also.iter().map(|(n, _)| n.clone())
        .filter(|n| !before.packages.contains(n) && now.contains_key(n) && *n != plan.package).collect();
    names.sort_unstable();
    if !kept && now.contains_key(&plan.package) {
        names.insert(0, plan.package.clone());
    }
    let stuck = |why| format!("{} {why}", t!("store-driver-stuck", name = &plan.name));
    for (folder, _) in own(&plan.holds, Some(there), &names).map_err(stuck)?.builds {
        super::said::build(&folder.join("build/make.log"));
    }
    let mut left = String::new();
    if !names.is_empty() {
        no_questions();
        if let Skipped::Yes = off_by_dpkg(&plan.package, &plan.holds, Some(there), &names).map_err(stuck)? {
            left = t!("store-driver-left").into();
        }
    }
    if !kept {
        own(&plan.holds, Some(there), &[]).and_then(|own| builds_gone(&own)).map_err(stuck)?;
        for half in SIGNING.iter().filter(|_| !before.signing_key) {
            super::gone(&at(half)).map_err(stuck)?;
        }
    }
    note(&plan.package, was.filter(|_| kept))?;
    Ok(left)
}

enum Skipped {
    No,
    Yes,
}

fn off_by_dpkg(package: &str, holds: &Holds, there: Option<&[String]>, names: &[String]) -> Result<Skipped, String> {
    let mut argv = vec!["--purge"];
    argv.extend(names.iter().map(String::as_str));
    if dpkg(&argv).is_ok() {
        return Ok(Skipped::No);
    }
    without_scripts(package, holds, there, names).map(|()| Skipped::Yes)
}

pub(super) fn remove(args: &[String]) -> Outcome {
    let [package] = args else { return Err("usage: trindle-admin driver-remove PACKAGE".into()) };
    asker()?;
    remove_listed(package)
}

fn going(entry: &Installed, status: &str) -> Result<Vec<String>, String> {
    let have = plan::installed(status);
    let version = have.get(&entry.package).and_then(|f| f.get("Version"));
    if let Some(now) = version.filter(|now| entry.done && **now != entry.version) {
        run(&["dpkg", "--compare-versions", now, "ge", &entry.version], None).map_err(|_| t!("store-driver-other-version").to_string())?;
    }
    if plan::stays(&entry.package, &plan::needed_without(status, &entry.package)) {
        return Err(plan::Refusal::Removes(entry.package.clone()).words());
    }
    let mut names = leaving_now(&mut |argv| simulated(argv), entry, status, &at(SOURCES)).go;
    if version.is_some() {
        names.insert(0, entry.package.clone());
    }
    Ok(names)
}

fn remove_listed(package: &str) -> Outcome {
    let _held = folder()?;
    let entry = list()?.into_iter().find(|i| i.package == package).ok_or_else(|| t!("store-driver-not-listed").to_string())?;
    let status = status()?;
    let names = going(&entry, &status)?;
    if !names.is_empty() {
        purge(&entry, &names)?;
    }
    if plan::installed(&status).contains_key(&entry.package) {
        builds_gone(&own(&entry.holds, entry.there.as_deref(), &[])?)?;
    }
    if !entry.done && !reading(&["dpkg", "--audit"]).trim().is_empty() {
        no_questions();
        dpkg(&["--configure", "-a"])?;
    }
    if entry.holds.kernel || entry.holds.driver {
        run(&["update-initramfs", "-u"], None)?;
    }
    note(package, None)
}

fn purge(entry: &Installed, names: &[String]) -> Outcome {
    let mut sim = vec!["apt-get", "-s", "-q", "purge", "--"];
    sim.extend(names.iter().map(String::as_str));
    let why = match simulated(&sim) {
        Ok(said) => {
            if let Some(more) = crate::common::removal::taken_by(&said).into_iter().find(|p| !names.contains(p)) {
                return Err(t!("store-driver-takes-more", name = more));
            }
            no_questions();
            let mut args = vec!["-q", "-y", "-o", "Dpkg::Use-Pty=0", "purge", "--"];
            args.extend(names.iter().map(String::as_str));
            match apt(REMOVE_SECONDS, &args) {
                Ok(()) => return Ok(()),
                Err(why) => why,
            }
        }
        Err(why) => why,
    };
    match off_by_dpkg(&entry.package, &entry.holds, entry.there.as_deref(), names) {
        Ok(Skipped::No) => Ok(()),
        Ok(Skipped::Yes) => {
            println!("{LEFT}");
            Ok(())
        }
        Err(then) => {
            let noted = note(&entry.package, Some(Installed { done: false, ..entry.clone() }));
            Err(super::and_undone(format!("{} {why} {then}", t!("store-driver-stuck", name = &entry.name)), noted))
        }
    }
}

fn without_scripts(package: &str, holds: &Holds, there: Option<&[String]>, names: &[String]) -> Outcome {
    unbuilt(&own(holds, there, names)?.builds)?;
    for step in ["preinst", "postinst", "prerm", "postrm"] {
        for name in [format!("{package}.{step}"), format!("{package}:amd64.{step}")] {
            super::gone(&at(format!("{INFO}/{name}")))?;
        }
    }
    let mut argv = vec!["--purge", "--force-remove-reinstreq"];
    argv.extend(names.iter().map(String::as_str));
    dpkg(&argv)
}

fn builds(holds: &Holds) -> Result<Vec<(PathBuf, String)>, String> {
    let mut out = Vec::new();
    for driver in folders(&at(BUILDS))? {
        for version in folders(&at(BUILDS).join(&driver))? {
            if holds.dkms.contains(&format!("{driver}-{version}")) {
                out.push((at(BUILDS).join(&driver).join(&version), format!("{driver}/{version}")));
            }
        }
    }
    Ok(out)
}

fn folders(dir: &Path) -> Result<Vec<String>, String> {
    let failed = |e: std::io::Error| t!("admin-file-not-read", why = e.to_string(), path = dir.display().to_string());
    let mut out = Vec::new();
    let found = match std::fs::read_dir(dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(out),
        other => other.map_err(failed)?,
    };
    for e in found {
        let e = e.map_err(failed)?;
        if e.file_type().map_err(failed)?.is_dir() {
            out.push(e.file_name().to_string_lossy().into_owned());
        }
    }
    Ok(out)
}

fn sources(holds: &Holds) -> impl Iterator<Item = String> + '_ {
    holds.dkms.iter().filter(|d| !d.is_empty() && !d.contains('/') && *d != ".." && *d != ".").map(|d| format!("{SOURCES}/{d}"))
}

fn there_now(holds: &Holds) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = builds(holds)?.into_iter().map(|(_, driver)| format!("{BUILDS}/{driver}")).collect();
    for place in sources(holds) {
        match std::fs::symlink_metadata(at(&place)) {
            Ok(_) => out.push(place),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(t!("admin-file-not-read", why = e.to_string(), path = place)),
        }
    }
    Ok(out)
}

fn others_things(before: &Before, was: Option<&Installed>) -> Vec<String> {
    let earlier = was.filter(|w| before.packages.contains(&w.package)).and_then(|w| Some((w, w.there.as_ref()?)));
    before.there.iter().filter(|place| !earlier.is_some_and(|(was, had)| {
        let build = |d: &String| place.strip_prefix(BUILDS).is_some_and(|b| b[1..].replacen('/', "-", 1) == *d);
        !had.contains(place) && (was.holds.dkms.iter().any(build) || sources(&was.holds).any(|s| s == **place))
    })).cloned().collect()
}

#[derive(Default)]
struct Own {
    builds: Vec<(PathBuf, String)>,
    sources: Vec<String>,
}

fn own(holds: &Holds, there: Option<&[String]>, going: &[String]) -> Result<Own, String> {
    let Some(there) = there else { return Ok(Own::default()) };
    let anothers = |source: &str| reading(&["dpkg-query", "-S", source]).lines().filter_map(|l| l.rsplit_once(": "))
        .flat_map(|(owners, _)| owners.split(", ")).any(|o| !going.iter().any(|g| plan::bare(g) == plan::bare(o)));
    let source_of = |driver: &str| format!("{SOURCES}/{}", driver.replacen('/', "-", 1));
    let (stay, builds): (Vec<_>, Vec<_>) = builds(holds)?.into_iter()
        .partition(|(_, driver)| there.contains(&format!("{BUILDS}/{driver}")) || anothers(&source_of(driver)));
    let sources = sources(holds).filter(|s| !there.contains(s) && !stay.iter().any(|(_, d)| source_of(d) == *s) && !anothers(s)).collect();
    Ok(Own { builds, sources })
}

fn unbuilt(builds: &[(PathBuf, String)]) -> Outcome {
    for (_, driver) in builds.iter().filter(|_| at(BUILDER).exists()) {
        run(&["timeout", "--kill-after=30", REMOVE_SECONDS, "dkms", "remove", driver, "--all"], None)?;
    }
    Ok(())
}

fn builds_gone(own: &Own) -> Outcome {
    unbuilt(&own.builds)?;
    for (folder, _) in &own.builds {
        folder_gone(folder)?;
        // Another version of it may be there, and then it stays.
        let _ = folder.parent().map(std::fs::remove_dir);
    }
    own.sources.iter().try_for_each(|source| folder_gone(&at(source)))
}

fn folder_gone(folder: &Path) -> Outcome {
    match std::fs::remove_dir_all(folder) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(t!("admin-file-not-removed", path = folder.display().to_string(), why = e.to_string())),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests;
