//! Broadcom's Wi-Fi driver (wl) put in from the packages the image carries, with apt shown no source but those files, so nothing is fetched.

use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use zeroize::Zeroizing;

use super::packages::{installed_version, simulated, taken_away};
use super::updates::{no_questions, APT_QUIET, KEEP_ALL};
use super::{apt_run, at, reading, run, Outcome};
use crate::common::key_enrolment;
use crate::common::no_driver::wl;
use crate::toolkit::t;

pub(crate) const MOST_FILES: usize = 200;
pub(crate) const NO_SOURCES: [&str; 4] = ["-o", "Dir::Etc::SourceList=/dev/null", "-o", "Dir::Etc::SourceParts=/dev/null"];
const IN_ITS_WAY: [&str; 4] = ["b43", "b43legacy", "bcma", "ssb"];

fn owned(path: &Path, folder: bool) -> Outcome {
    let m = std::fs::symlink_metadata(path).map_err(|_| t!("admin-wl-missing").to_string())?;
    let kind = if folder { m.is_dir() } else { m.is_file() };
    // SAFETY: asks the kernel for this process's own effective user id. It reads nothing and cannot fail.
    let me = unsafe { libc::geteuid() };
    if !kind || m.uid() != me || m.mode() & 0o022 != 0 {
        return Err(t!("admin-wl-not-trusted", path = path.display().to_string()));
    }
    Ok(())
}

pub(crate) fn plain_file(name: &str) -> bool {
    name.len() < 200 && name.ends_with(".deb") && name.split('_').count() == 3
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._+~%-".contains(&b))
}

pub(crate) fn package_of(file: &Path) -> String {
    file.file_name().map(|n| n.to_string_lossy().split('_').next().unwrap_or_default().to_string()).unwrap_or_default()
}

fn listed(dir: &Path) -> Result<Vec<PathBuf>, String> {
    owned(dir, true)?;
    let list = dir.join(wl::LISTED);
    owned(&list, false)?;
    let text = super::kept(&list)?;
    let names: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if names.is_empty() || names.len() > MOST_FILES || !names.iter().all(|n| plain_file(n)) {
        return Err(t!("admin-wl-list-bad").into());
    }
    let files: Vec<PathBuf> = names.iter().map(|n| dir.join(n)).collect();
    for f in &files {
        owned(f, false)?;
    }
    if !files.iter().any(|f| package_of(f) == wl::PACKAGE) {
        return Err(t!("admin-wl-list-bad").into());
    }
    Ok(files)
}

fn rehearsed(files: &[PathBuf]) -> Outcome {
    let paths: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
    let mut argv = vec!["apt-get", "-s", "-q", "--no-install-recommends"];
    argv.extend(NO_SOURCES);
    argv.push("install");
    argv.extend(paths.iter().map(String::as_str));
    let said = simulated(&argv)?;
    let going = taken_away(&said);
    if !going.is_empty() {
        return Err(t!("admin-install-would-remove", list = crate::common::words_list::names(&going)));
    }
    let names: Vec<String> = files.iter().map(|f| package_of(f)).collect();
    let other: Vec<&str> = said.lines().filter_map(|l| l.strip_prefix("Inst ")).filter_map(|l| l.split_whitespace().next())
        .filter(|n| !names.iter().any(|m| m == n.split(':').next().unwrap_or(n))).collect();
    if !other.is_empty() {
        return Err(t!("admin-wl-unlisted", list = crate::common::words_list::names(&other)));
    }
    Ok(())
}

fn taken_back(why: String, put_in: &[PathBuf]) -> String {
    if put_in.is_empty() {
        return why;
    }
    let names: Vec<String> = put_in.iter().map(|f| package_of(f)).collect();
    let mut argv = vec!["dpkg", "--purge"];
    argv.extend(names.iter().map(String::as_str));
    super::and_undone(why, run(&argv, None))
}

pub(super) fn install(args: &[String]) -> Outcome {
    if !args.is_empty() {
        return Err("usage: trindle-admin wifi-driver-install".into());
    }
    install_with(key_enrolment::secure_boot(), crate::common::boot::from_stick(), &mut std::io::stdin())
}

fn install_with(secure: bool, stick: bool, input: &mut impl Read) -> Outcome {
    if secure && stick {
        return Err(t!("admin-wl-stick-secure-boot").into());
    }
    let password = if secure { Some(blue_screen_password(input)?) } else { None };
    let dir = at(wl::OFFLINE);
    let kernel = wl::running_kernel();
    if !wl::offline_for(&dir, &kernel) {
        return Err(t!("admin-wl-other-kernel").into());
    }
    let files: Vec<PathBuf> = listed(&dir)?.into_iter().filter(|f| installed_version(&package_of(f)).is_none()).collect();
    if !files.is_empty() {
        rehearsed(&files)?;
        no_questions();
        let paths: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
        let mut argv = APT_QUIET.to_vec();
        argv.extend(KEEP_ALL);
        argv.extend(NO_SOURCES);
        argv.push("install");
        argv.extend(paths.iter().map(String::as_str));
        apt_run(&argv).map_err(|why| taken_back(why, &files))?;
    }
    let built = reading(&["dkms", "status", "-m", wl::MODULE, "-k", &kernel]);
    if !built.lines().any(|l| l.trim_end().ends_with(": installed")) {
        return Err(taken_back(t!("admin-wl-not-built").into(), &files));
    }
    match password {
        Some(password) => queue_key(&password),
        None => {
            start_now();
            Ok(())
        }
    }
}

fn start_now() {
    let loaded = std::fs::read_to_string("/proc/modules").unwrap_or_default();
    for m in IN_ITS_WAY.iter().filter(|m| loaded.lines().any(|l| l.split(' ').next() == Some(**m))) {
        // One still in use stays until the restart, which loads wl in its place.
        let _ = run(&["modprobe", "-r", m], None);
    }
    // Not loading now is no failure: the next start loads it.
    let _ = run(&["modprobe", "wl"], None);
}

fn blue_screen_password(input: &mut impl Read) -> Result<Zeroizing<String>, String> {
    let mut bytes = Zeroizing::new(Vec::new());
    input.take(256).read_to_end(&mut bytes).map_err(|_| t!("admin-password-none"))?;
    let line = Zeroizing::new(String::from_utf8_lossy(&bytes).into_owned());
    let password = Zeroizing::new(line.lines().next().unwrap_or_default().trim_end_matches(['\n', '\r']).to_string());
    if !key_enrolment::fits_blue_screen(&password) {
        return Err(t!("admin-wl-key-password").into());
    }
    Ok(password)
}

fn queue_key(password: &str) -> Outcome {
    let key = at(key_enrolment::DKMS_KEY);
    owned(&key, false).map_err(|_| t!("admin-wl-key-missing").to_string())?;
    let key = key.display().to_string();
    if reading(&key_enrolment::test_command(&key)).contains("is already enrolled") {
        return Ok(());
    }
    let twice = Zeroizing::new(format!("{password}\n{password}\n"));
    run(&key_enrolment::queue_command(&key), Some(&twice))
}

#[cfg(test)]
mod tests;
