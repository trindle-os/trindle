//! Each test run keeps its scratch files in one folder of its own, removed when the run ends, and is shut off from the person's own session before any test starts.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static RUN: OnceLock<(u32, PathBuf)> = OnceLock::new();

#[used]
#[link_section = ".init_array"]
static MAKE: extern "C" fn() = make;

#[allow(dead_code)]
pub(crate) fn var_tmp() -> PathBuf {
    let dir = var_tmp_of(std::process::id());
    assert!(own_folder(&dir), "{} is not this run's own", dir.display());
    dir
}

fn own_folder(dir: &Path) -> bool {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    match std::fs::DirBuilder::new().mode(0o700).create(dir) {
        Ok(()) => true,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => std::fs::symlink_metadata(dir).is_ok_and(|m| {
            // SAFETY: getuid cannot fail.
            m.is_dir() && m.uid() == unsafe { libc::getuid() } && m.mode() & 0o077 == 0
        }),
        Err(_) => false,
    }
}

fn var_tmp_of(pid: u32) -> PathBuf {
    Path::new(VAR_TMP).join(format!("t{pid}"))
}

fn run_of(pid: u32) -> PathBuf {
    PathBuf::from(format!("/tmp/t{pid}-run"))
}

extern "C" fn make() {
    if std::env::var_os("TRINDLE_TRY").is_some() {
        return;
    }
    let pid = std::process::id();
    let above = std::env::temp_dir();
    let dir = above.join(format!("t{pid}"));
    if std::fs::create_dir_all(&above).is_err() || !own_folder(&dir) {
        eprintln!("{} is not this run's own: no test runs", dir.display());
        // SAFETY: ends the process at once, before any test starts.
        unsafe { libc::_exit(1) };
    }
    std::env::set_var("TMPDIR", &dir);
    no_session(&dir, &above);
    let _ = RUN.set((pid, dir));
    // SAFETY: ignores one signal and changes nothing else.
    unsafe { libc::signal(libc::SIGIO, libc::SIG_IGN) };
    // SAFETY: registers a plain function with no arguments.
    unsafe { libc::atexit(remove) };
}

const SESSION: [&str; 4] = ["DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "DBUS_SESSION_BUS_ADDRESS"];
const STAND_INS: &str = "parts";
const MOST_DEPTH: usize = 64;
const VAR_TMP: &str = "/var/tmp";

fn no_session(dir: &Path, above: &Path) {
    // SAFETY: getuid cannot fail.
    let own = format!("/run/user/{}", unsafe { libc::getuid() });
    let runtime = std::env::var("XDG_RUNTIME_DIR").ok();
    if runtime.as_deref().is_none_or(|r| r.trim_end_matches('/') == own) {
        SESSION.iter().for_each(|v| std::env::remove_var(v));
        let run = run_of(std::process::id());
        if own_folder(&run) {
            std::env::set_var("XDG_RUNTIME_DIR", &run);
        } else {
            std::env::remove_var("XDG_RUNTIME_DIR");
        }
    }
    if std::env::var("DBUS_SESSION_BUS_ADDRESS").is_ok_and(|a| a.contains(&own)) {
        std::env::remove_var("DBUS_SESSION_BUS_ADDRESS");
    }
    std::env::remove_var("TRINDLE_COMPOSE_PID");
    stand_in_for_parts(&dir.join(STAND_INS), above);
}

fn stand_in_for_parts(at: &Path, above: &Path) {
    let Some(path) = std::env::var_os("PATH") else { return };
    let Some(nothing) = std::env::split_paths(&path).map(|d| d.join("true")).find(|p| p.is_file()) else { return };
    if std::fs::create_dir_all(at).is_err() {
        return;
    }
    let (scratch, installed): (Vec<PathBuf>, Vec<PathBuf>) =
        std::env::split_paths(&path).filter(|d| d != at).partition(|d| d.starts_with(above) || d.starts_with(VAR_TMP));
    for dir in &installed {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if is_part(&e.path(), &e.file_name().to_string_lossy()) {
                let _ = std::os::unix::fs::symlink(&nothing, at.join(e.file_name()));
            }
        }
    }
    if let Ok(joined) = std::env::join_paths(scratch.into_iter().chain(std::iter::once(at.to_path_buf())).chain(installed)) {
        std::env::set_var("PATH", joined);
    }
}

fn is_part(path: &Path, name: &str) -> bool {
    name.starts_with("trindle") || std::fs::read_link(path).is_ok_and(|to| to.file_name().is_some_and(|n| n.to_string_lossy().starts_with("trindle")))
}

#[allow(dead_code)]
pub(crate) fn ours(pid: i32) -> bool {
    let me = std::process::id() as i32;
    let mut at = pid.saturating_abs();
    for _ in 0..MOST_DEPTH {
        if at == me {
            return true;
        }
        match parent(at) {
            Some(up) if up > 1 => at = up,
            _ => return false,
        }
    }
    false
}

fn parent(pid: i32) -> Option<i32> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    stat.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse().ok()
}

extern "C" fn remove() {
    if let Some((pid, dir)) = RUN.get() {
        if *pid == std::process::id() {
            let _ = std::fs::remove_dir_all(dir);
            let _ = std::fs::remove_dir_all(var_tmp_of(*pid));
            let _ = std::fs::remove_dir_all(run_of(*pid));
        }
    }
}

#[allow(dead_code)]
pub(crate) fn write_program(path: impl AsRef<Path>, text: impl AsRef<[u8]>) {
    use std::os::unix::fs::PermissionsExt;
    let path = path.as_ref();
    std::fs::write(path, text).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    ready(path);
}

#[allow(dead_code)]
pub(crate) fn ready(path: impl AsRef<Path>) {
    let path = path.as_ref();
    use std::os::fd::AsRawFd;
    let file = std::fs::File::open(path).unwrap_or_else(|e| panic!("{} cannot be opened: {e}", path.display()));
    for _ in 0..super::test_clock::TURNS {
        // SAFETY: fcntl on a descriptor this function holds open.
        if unsafe { libc::fcntl(file.as_raw_fd(), libc::F_SETLEASE, libc::F_RDLCK) } == 0 {
            // SAFETY: as above.
            unsafe { libc::fcntl(file.as_raw_fd(), libc::F_SETLEASE, libc::F_UNLCK) };
            return;
        }
        if std::io::Error::last_os_error().raw_os_error() != Some(libc::EAGAIN) {
            return;
        }
        super::test_clock::let_pass(1);
    }
    panic!("{} stayed open for writing", path.display());
}

#[cfg(test)]
mod tests {
    use super::own_folder;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn a_runs_folder_is_its_own_or_refused() {
        let top = std::env::temp_dir().join("own-folder");
        std::fs::create_dir(&top).unwrap();
        let new = top.join("new");
        assert!(own_folder(&new));
        assert_eq!(std::fs::metadata(&new).unwrap().permissions().mode() & 0o777, 0o700);
        assert!(own_folder(&new), "this run's own, left from before");
        let link = top.join("link");
        std::os::unix::fs::symlink(&new, &link).unwrap();
        assert!(!own_folder(&link), "a link");
        let open = top.join("open");
        std::fs::create_dir(&open).unwrap();
        std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert!(!own_folder(&open), "open to others");
        std::fs::write(top.join("file"), "").unwrap();
        assert!(!own_folder(&top.join("file")), "a file");
        std::fs::remove_dir_all(&top).unwrap();
    }
}
