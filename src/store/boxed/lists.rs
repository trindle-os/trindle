//! The lists a package's install step would make of its files, which a box makes for itself as it starts.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::start::{LIB_DIRS_MOST, LIBS_AT};
use super::walls::real_dir;

const AT: &str = "/run/trindle-lists";
const SCHEMAS_WORD: &str = "GSETTINGS_SCHEMA_DIR";
const LOADERS_WORD: &str = "GDK_PIXBUF_MODULE_FILE";
const SCHEMAS: &str = "usr/share/glib-2.0/schemas";

const LONGEST: Duration = Duration::from_secs(5);
const BIGGEST: libc::rlim_t = 32 * 1024 * 1024;

fn loaders() -> String {
    format!("usr/lib/{}/gdk-pixbuf-2.0", crate::store::parts::triplet())
}

fn loaders_file() -> String {
    format!("{AT}/loaders.cache")
}

pub fn asked(files: &Path) -> Vec<String> {
    let mut a = Vec::new();
    let mut ask = |word: &str, at: String| a.extend(["--setenv".to_string(), word.to_string(), at]);
    if real_dir(&files.join(SCHEMAS)) {
        ask(SCHEMAS_WORD, AT.into());
    }
    if real_dir(&files.join(loaders())) {
        ask(LOADERS_WORD, loaders_file());
    }
    a
}

fn compiler() -> Option<Command> {
    let folders: Vec<PathBuf> = (0..LIB_DIRS_MOST).map(|i| Path::new(LIBS_AT).join(i.to_string())).filter(|p| p.is_dir()).collect();
    let tool = folders.iter().map(|f| f.join("glib-2.0/glib-compile-schemas")).find(|p| p.is_file())?;
    let loader = folders.first()?.join(Path::new(super::run::loader()).file_name()?);
    let libraries = folders.iter().map(|f| f.to_string_lossy()).collect::<Vec<_>>().join(":");
    let mut c = Command::new(loader);
    c.arg("--library-path").arg(libraries).arg(tool).arg(format!("--targetdir={AT}")).arg(format!("/{SCHEMAS}"));
    Some(c)
}

fn done(mut c: Command, out: Stdio) -> bool {
    use std::os::unix::process::CommandExt;
    c.stdin(Stdio::null()).stdout(out).stderr(Stdio::null()).process_group(0);
    // SAFETY: setrlimit is async-signal-safe and changes the child alone.
    unsafe {
        c.pre_exec(|| {
            libc::setrlimit(libc::RLIMIT_FSIZE, &libc::rlimit { rlim_cur: BIGGEST, rlim_max: BIGGEST });
            Ok(())
        });
    }
    let Ok(mut child) = c.spawn() else { return false };
    let until = Instant::now() + LONGEST;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if Instant::now() < until => std::thread::sleep(Duration::from_millis(2)),
            _ => {
                // SAFETY: the group is the one just made for this child, which has not been collected.
                unsafe { libc::kill(-(child.id() as i32), libc::SIGKILL) };
                let _ = child.wait();
                return false;
            }
        }
    }
}

fn schemas() -> bool {
    compiler().is_some_and(|c| done(c, Stdio::null())) && Path::new(AT).join("gschemas.compiled").is_file()
}

fn pictures() -> bool {
    let Ok(out) = std::fs::File::create(loaders_file()) else { return false };
    done(Command::new(format!("/{}/gdk-pixbuf-query-loaders", loaders())), out.into())
}

pub fn made_in(files: &Path, to: &Path, within: impl Fn(&[String]) -> Command) -> Vec<(String, String)> {
    let mut told = Vec::new();
    let at = to.to_string_lossy();
    if real_dir(&files.join(SCHEMAS)) {
        let tool = format!("/usr/lib/{}/glib-2.0/glib-compile-schemas", crate::store::parts::triplet());
        if done(within(&[tool, format!("--targetdir={at}"), format!("/{SCHEMAS}")]), Stdio::null()) && to.join("gschemas.compiled").is_file() {
            told.push((SCHEMAS_WORD.to_string(), at.to_string()));
        }
    }
    if real_dir(&files.join(loaders())) {
        let list = to.join("loaders.cache");
        let made = std::fs::File::create(&list).is_ok_and(|out| done(within(&[format!("/{}/gdk-pixbuf-query-loaders", loaders())]), out.into()));
        if made {
            told.push((LOADERS_WORD.to_string(), list.to_string_lossy().into_owned()));
        }
    }
    told
}

pub fn make(program: &mut Command) {
    let is = |word: &str, at: &str| std::env::var_os(word).is_some_and(|v| v == at);
    let (settings, icons) = (is(SCHEMAS_WORD, AT), is(LOADERS_WORD, &loaders_file()));
    let ready = (settings || icons) && std::fs::create_dir_all(AT).is_ok();
    for (word, wanted, made) in [(SCHEMAS_WORD, settings, schemas as fn() -> bool), (LOADERS_WORD, icons, pictures)] {
        if wanted && !(ready && made()) {
            eprintln!("{}: the list for {word} could not be made", super::start::STARTER);
            program.env_remove(word);
        }
    }
}
