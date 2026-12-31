//! What opens a link outside every box, by the person's own settings, and how it is started.

use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::link_rules::{self, Kind, Link};
use crate::common::apps::{self, Entry};
use crate::common::keyfile::{self, KeyFile};
use crate::store::loose;

pub const PART: &str = "trindle-open-link";
const STARTS_IN: Duration = Duration::from_secs(3);
const WORDS_MOST: u64 = 256 * 1024;

pub const HANDLES: &str = "x-scheme-handler/";

#[derive(Clone, Debug, PartialEq)]
pub struct Opener {
    pub name: String,
    pub argv: Vec<String>,
    pub folder: Option<PathBuf>,
    pub launcher: PathBuf,
    pub of_box: Option<PathBuf>,
}

pub fn chosen(link: &Link) -> Option<Opener> {
    let all = apps::entries_with_openers();
    opener(entry_for(&all, link)?, link)
}

fn entry_for<'a>(all: &'a [Entry], link: &Link) -> Option<&'a Entry> {
    let kind = format!("{HANDLES}{}", link.scheme);
    let picked = apps::kept_opener(all, &kind).or_else(|| match link.kind {
        Kind::Web => apps::chosen_of(&all.iter().filter(|a| apps::opens(a, "text/html")).cloned().collect::<Vec<_>>(), &kind),
        _ => apps::chosen_of(all, &kind),
    })?;
    all.iter().find(|a| a.id == picked.id)
}

fn opener(app: &Entry, link: &Link) -> Option<Opener> {
    let file = KeyFile::load(&app.path).ok()?;
    let (argv, folder) = apps::command_with(&file, &app.path, std::slice::from_ref(&link.text), None)?;
    if app.terminal || !argv.contains(&link.text) {
        return None;
    }
    Some(Opener { name: app.name.clone(), argv: apps::with_own_x11(argv), folder, launcher: app.path.clone(), of_box: box_of(&app.exec) })
}

fn box_of(exec: &str) -> Option<PathBuf> {
    let words = keyfile::command_words(exec)?;
    if Path::new(words.first()?).file_name()? != "trindle-boxed" {
        return None;
    }
    match words.get(1)?.as_str() {
        "--appimage" => loose::box_of_image(Path::new(words.get(2)?)),
        option if option.starts_with('-') => None,
        package => crate::store::deb::valid_name(package).then(|| super::folder(package)),
    }
}

pub fn kinds_not_of(at: &Path) -> Vec<String> {
    let all = apps::entries_with_openers();
    let mut kinds: Vec<&str> = all.iter().flat_map(|a| a.kinds.iter()).filter_map(|k| k.strip_prefix(HANDLES)).filter(|s| link_rules::may_go(s)).collect();
    kinds.extend(["http", "https", "mailto"]);
    kinds.sort_unstable();
    kinds.dedup();
    let own = |scheme: &str| {
        let link = Link { text: format!("{scheme}:x"), scheme: scheme.into(), kind: Kind::App };
        entry_for(&all, &link).is_some_and(|a| box_of(&a.exec).as_deref() == Some(at))
    };
    kinds.into_iter().filter(|s| matches!(*s, "http" | "https" | "mailto") || !own(s)).map(String::from).collect()
}

pub fn start(opener: &Opener, pass: &str) -> bool {
    let path = |p: &Path| p.to_string_lossy().into_owned();
    let mut words = vec![pass.to_string(), opener.folder.as_deref().map(path).unwrap_or_default(), path(&opener.launcher)];
    words.extend(opener.argv.iter().cloned());
    let Some(own) = super::run::own_program(PART) else { return false };
    let mut step = Command::new(own);
    step.arg0(PART).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
    // SAFETY: setsid and close_range are async-signal-safe and change the child alone. The files lent to the box are
    // left open for bubblewrap and must not reach a program outside it.
    unsafe {
        step.pre_exec(|| {
            libc::setsid();
            if libc::syscall(libc::SYS_close_range, 3, libc::c_uint::MAX, libc::CLOSE_RANGE_CLOEXEC) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let Ok(mut child) = step.spawn() else { return false };
    let told = child.stdin.take().is_some_and(|mut to| to.write_all(words.join("\0").as_bytes()).is_ok());
    child.wait().is_ok_and(|s| s.success()) && told
}

pub fn main() -> i32 {
    let mut told = String::new();
    if std::io::stdin().take(WORDS_MOST).read_to_string(&mut told).is_err() {
        return 1;
    }
    let words: Vec<&str> = told.split('\0').collect();
    let [pass, folder, launcher, program, args @ ..] = words.as_slice() else { return 1 };
    let mut c = Command::new(program);
    c.args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).env("GIO_LAUNCHED_DESKTOP_FILE", launcher)
        .env_remove("XDG_ACTIVATION_TOKEN").env_remove("DESKTOP_STARTUP_ID").current_dir(crate::common::files::home());
    if !pass.is_empty() {
        c.env("XDG_ACTIVATION_TOKEN", pass);
    }
    if !folder.is_empty() {
        c.current_dir(folder);
    }
    let Ok(mut child) = c.spawn() else { return 1 };
    let until = Instant::now() + STARTS_IN;
    while Instant::now() < until {
        match child.try_wait() {
            Ok(Some(ended)) => return i32::from(!ended.success()),
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(_) => return 1,
        }
    }
    0
}

#[cfg(test)]
#[path = "link_opener_tests.rs"]
mod tests;
