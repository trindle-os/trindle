//! Takes back the files handed to the box of an app that is gone.

use std::fs::OpenOptions;
use std::io::{Error, Read};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::Stdio;

use super::docs;
use crate::common::file_ask;

pub const STEP: &str = "take-back";
pub const PART: &str = "trindle-take-back";
const LIST: &str = "names-to-take-back";
const MOST: usize = 64;
const MOST_BYTES: u64 = 16 << 10;

fn names(kept: &Path) -> Vec<String> {
    let mut text = String::new();
    let file = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(kept.join(LIST));
    if file.and_then(|f| f.take(MOST_BYTES).read_to_string(&mut text)).is_err() {
        return Vec::new();
    }
    text.lines().filter(|name| docs::is_made(name)).map(String::from).collect()
}

fn change(kept: &Path, by: impl FnOnce(&mut Vec<String>)) -> std::io::Result<()> {
    let held = OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW).open(kept)?;
    // SAFETY: flock only takes the lock on the descriptor it is given.
    if unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(Error::last_os_error());
    }
    let mut all = names(kept);
    by(&mut all);
    let skip = all.len().saturating_sub(MOST);
    let path = kept.join(LIST);
    super::gone(std::fs::remove_file(&path))?;
    if all.is_empty() {
        return Ok(());
    }
    crate::common::files::write_whole_private(&path, (all[skip..].join("\n") + "\n").as_bytes())
}

pub(super) fn note(boxes: &Path, name: &str) {
    let Some(kept) = boxes.parent() else { return };
    if let Err(e) = change(kept, |all| all.push(name.to_string())) {
        eprintln!("trindle: {name}: not noted, so files handed to it may stay with the document portal: {e}");
    }
}

pub fn settle(boxes: &Path) {
    let Some(kept) = boxes.parent() else { return };
    for name in names(kept).iter().rev() {
        let ended = file_ask::bare(&file_ask::program(), STEP).arg(name).stdin(Stdio::null()).stdout(Stdio::null()).status();
        match ended {
            Ok(s) if s.success() => {
                if let Err(e) = change(kept, |all| all.retain(|n| n != name)) {
                    eprintln!("trindle: {name}: its files were taken back, and will be asked for again: {e}");
                }
            }
            Ok(s) if s.code().is_some() => eprintln!("trindle: {name}: files handed to it were not taken back, and will be asked for again"),
            Ok(_) => return eprintln!("trindle: {name}: the document portal did not answer in time, and will be asked again"),
            Err(e) => return eprintln!("trindle: the step that takes files back did not start: {e}"),
        }
    }
}

pub fn step(args: &[String]) -> i32 {
    let [_, name] = args else { return 2 };
    if !docs::is_made(name) {
        return 2;
    }
    // SAFETY: puts the signal's own ending back, which a program that starts another may have changed, and sets this
    // program's one timer.
    unsafe {
        libc::signal(libc::SIGALRM, libc::SIG_DFL);
        libc::alarm(docs::WAIT.as_secs() as libc::c_uint);
    }
    match docs::session().and_then(|bus| docs::forget_on(&bus, name)) {
        Ok(_) => 0,
        Err(e) => {
            eprintln!("trindle: the document portal: {e}");
            1
        }
    }
}

#[cfg(test)]
pub unsafe extern "C" fn as_test_program(argc: libc::c_int, argv: *const *const libc::c_char, _env: *const *const libc::c_char) {
    // SAFETY: glibc passes argc and argv as main gets them.
    let words: Vec<String> = (0..argc as usize).map(|n| unsafe { std::ffi::CStr::from_ptr(*argv.add(n)) }.to_string_lossy().into_owned()).collect();
    if words.get(1).is_some_and(|w| w == STEP) {
        let code = step(&words[1..]);
        // SAFETY: ends the process before the test harness runs, its scratch folder taken away as it ends.
        unsafe { libc::exit(code) };
    }
}

#[cfg(test)]
#[path = "take_back_tests.rs"]
mod tests;
