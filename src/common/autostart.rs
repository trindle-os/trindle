//! Login autostart entries in ~/.config/autostart with a per-entry delay (X-Trindle-Delay, falling back to X-GNOME-Autostart-Delay), and the system's own list in /etc/xdg/autostart, each of which can be switched off by a note of the person's own beside the person's entries.

use std::path::{Path, PathBuf};

use super::files::home;
use super::keyfile::KeyFile;

const GROUP: &str = "Desktop Entry";
const GNOME_ENABLED: &str = "X-GNOME-Autostart-enabled";

pub const DELAYS: &[u32] = &[0, 5, 10, 20, 30, 60, 120];

#[cfg(not(test))]
const SYSTEM: &str = "/etc/xdg/autostart";
const MOST_SYSTEM: usize = 400;
const SWITCHED_OFF: &str = "X-Trindle-Switched-Off";

pub fn folder() -> PathBuf {
    home().join(".config/autostart")
}

fn system_folder() -> PathBuf {
    #[cfg(test)]
    return home().join("system-autostart");
    #[cfg(not(test))]
    PathBuf::from(SYSTEM)
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub icon: String,
    pub exec: String,
    pub delay: u32,
    pub enabled: bool,
    pub system: bool,
}

fn delay_of(entry: &KeyFile) -> u32 {
    entry.string(GROUP, "X-Trindle-Delay").or_else(|| entry.string(GROUP, "X-GNOME-Autostart-Delay"))
        .and_then(|v| v.trim().parse().ok()).unwrap_or(0)
}

fn entry_of(path: PathBuf, v: &KeyFile, enabled: bool, system: bool) -> Entry {
    Entry {
        name: v.string(GROUP, "Name").unwrap_or_else(|| path.file_stem().unwrap_or_default().to_string_lossy().to_string()),
        icon: v.string(GROUP, "Icon").unwrap_or_default(),
        exec: v.string(GROUP, "Exec").unwrap_or_default(),
        delay: delay_of(v),
        enabled,
        system,
        path,
    }
}

fn desktop_files(dir: &Path, most: usize) -> Vec<PathBuf> {
    std::fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "desktop")).take(most).collect())
        .unwrap_or_default()
}

fn meant_for(v: &KeyFile, desktops: &[String]) -> bool {
    let yes = |key: &str| v.string(GROUP, key).is_some_and(|x| x == "true");
    let in_list = |key: &str| v.list(GROUP, key).map(|l| l.iter().any(|d| desktops.iter().any(|x| x.eq_ignore_ascii_case(d))));
    v.string(GROUP, "Type").as_deref() == Some("Application") && !yes("Hidden") && v.string(GROUP, GNOME_ENABLED).as_deref() != Some("false")
        && in_list("OnlyShowIn") != Some(false) && in_list("NotShowIn") != Some(true)
        && v.string(GROUP, "TryExec").filter(|t| !t.is_empty()).is_none_or(|t| super::apps::on_path(&t))
        && v.string(GROUP, "Exec").is_some_and(|e| !e.is_empty())
}

fn list_in(own: &Path, system: &Path, desktops: &[String]) -> Vec<Entry> {
    let mut out = Vec::new();
    let mut hiding = Vec::new();
    for path in desktop_files(own, 4 * MOST_SYSTEM) {
        let v = KeyFile::load_or_empty(&path);
        if v.string(GROUP, SWITCHED_OFF).as_deref() == Some("true") && system.join(path.file_name().unwrap_or_default()).is_file() {
            hiding.push(path.file_name().unwrap_or_default().to_owned());
            continue;
        }
        let enabled = v.string(GROUP, "Hidden").as_deref() != Some("true") && v.string(GROUP, GNOME_ENABLED).as_deref() != Some("false");
        out.push(entry_of(path, &v, enabled, false));
    }
    let own_names: Vec<_> = out.iter().filter_map(|e| e.path.file_name().map(|n| n.to_owned())).collect();
    for path in desktop_files(system, MOST_SYSTEM) {
        let name = path.file_name().unwrap_or_default().to_owned();
        let Ok(v) = KeyFile::load(&path) else { continue };
        if own_names.contains(&name) || !path.is_file() || !meant_for(&v, desktops) {
            continue;
        }
        out.push(entry_of(path, &v, !hiding.contains(&name), true));
    }
    out.sort_by_key(|e| e.name.to_lowercase());
    out
}

pub fn list() -> Vec<Entry> {
    list_in(&folder(), &system_folder(), &super::apps::current_desktops())
}

fn free_name(stem: &str) -> PathBuf {
    let clean: String = stem.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '-' }).collect();
    let clean = if clean.is_empty() { "start".to_string() } else { clean };
    let mut path = folder().join(format!("{clean}.desktop"));
    let mut n = 2;
    while path.exists() {
        path = folder().join(format!("{clean}-{n}.desktop"));
        n += 1;
    }
    path
}

pub fn add_app(launcher: &Path, delay: u32) -> std::io::Result<()> {
    std::fs::create_dir_all(folder())?;
    let mut entry = KeyFile::load(launcher)?;
    entry.set(GROUP, "Hidden", "false");
    entry.set(GROUP, "NoDisplay", "false");
    entry.set(GROUP, "X-Trindle-Delay", &delay.to_string());
    let stem = launcher.file_stem().unwrap_or_default().to_string_lossy().to_string();
    super::files::write_text(&free_name(&stem), &entry.text())
}

pub fn of_launcher(launcher: &Path) -> Option<Entry> {
    let exec = KeyFile::load_or_empty(launcher).string(GROUP, "Exec")?;
    list().into_iter().find(|e| !e.system && e.exec == exec)
}

pub fn toggle_app(launcher: &Path) -> std::io::Result<bool> {
    match of_launcher(launcher) {
        Some(e) => remove(&e.path).map(|()| false),
        None => add_app(launcher, 0).map(|()| true),
    }
}

pub fn add_command(command: &str, delay: u32) -> std::io::Result<()> {
    std::fs::create_dir_all(folder())?;
    let first = command.split_whitespace().next().unwrap_or("command");
    let name = Path::new(first).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| first.to_string());
    let mut entry = KeyFile::default();
    for (key, value) in [("Type", "Application"), ("Name", name.as_str()), ("Exec", &command.replace('\n', " ")),
                         ("X-Trindle-Delay", &delay.to_string()), ("X-Trindle-Command", "true")] {
        entry.set(GROUP, key, value);
    }
    super::files::write_text(&free_name(&name), &entry.text())
}

fn change(path: &Path, edit: impl FnOnce(&mut KeyFile)) -> std::io::Result<()> {
    let mut entry = KeyFile::load_kept(path)?;
    edit(&mut entry);
    super::files::write_text(path, &entry.text())
}

pub fn set_delay(path: &Path, delay: u32) -> std::io::Result<()> {
    change(path, |e| e.set(GROUP, "X-Trindle-Delay", &delay.to_string()))
}

pub fn set_enabled(path: &Path, on: bool) -> std::io::Result<()> {
    if path.parent() == Some(system_folder().as_path()) {
        return switch_system(path, on);
    }
    change(path, |e| {
        e.set(GROUP, "Hidden", if on { "false" } else { "true" });
        if on && e.string(GROUP, GNOME_ENABLED).is_some() {
            e.set(GROUP, GNOME_ENABLED, "true");
        }
    })
}

fn switch_system(path: &Path, on: bool) -> std::io::Result<()> {
    let note = folder().join(path.file_name().ok_or_else(|| std::io::Error::other("It has no name."))?);
    if on {
        return match KeyFile::load_or_empty(&note).string(GROUP, SWITCHED_OFF).as_deref() {
            Some("true") => std::fs::remove_file(&note),
            _ => Ok(()),
        };
    }
    if note.exists() {
        return Err(std::io::Error::other("A launcher of the same name is already there."));
    }
    std::fs::create_dir_all(folder())?;
    let mut entry = KeyFile::default();
    for (key, value) in [("Type", "Application"), ("Hidden", "true"), (SWITCHED_OFF, "true")] {
        entry.set(GROUP, key, value);
    }
    super::files::write_text(&note, &entry.text())
}

pub fn remove(path: &Path) -> std::io::Result<()> {
    if path.parent() != Some(folder().as_path()) {
        return Err(std::io::Error::other("Only launchers in ~/.config/autostart are removed here."));
    }
    std::fs::remove_file(path)
}

pub const SETTLE: std::time::Duration = std::time::Duration::from_secs(10);
pub const AT_ONCE: std::time::Duration = std::time::Duration::from_secs(3);
const RETRY_WAITS: [std::time::Duration; 2] = [std::time::Duration::from_secs(5), std::time::Duration::from_secs(20)];
const MOST_RECORD: u64 = 64 * 1024;
const MOST_LINES: usize = 200;
const MOST_LINE: usize = 300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Exit(i32),
    Signal(i32),
    Missing,
}

impl std::fmt::Display for Reason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Reason::Exit(n) => write!(f, "exit {n}"),
            Reason::Signal(n) => write!(f, "signal {n}"),
            Reason::Missing => f.write_str("missing"),
        }
    }
}

impl Reason {
    fn parse(word: &str) -> Option<Reason> {
        let number = |text: &str, most: i32| text.parse::<i32>().ok().filter(|n| (1..=most).contains(n));
        match word.split_once(' ') {
            Some(("exit", n)) => number(n, 255).map(Reason::Exit),
            Some(("signal", n)) => number(n, 64).map(Reason::Signal),
            None if word == "missing" => Some(Reason::Missing),
            _ => None,
        }
    }

    fn of(status: std::process::ExitStatus) -> Option<Reason> {
        use std::os::unix::process::ExitStatusExt;
        match (status.code(), status.signal()) {
            (Some(0), _) => None,
            (Some(n), _) => Some(Reason::Exit(n)),
            (None, Some(n)) => Some(Reason::Signal(n)),
            (None, None) => None,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Started {
    Good,
    Ended(Reason, bool),
    NotRun,
}

fn run_watched(mut try_start: impl FnMut() -> Started, mut wait: impl FnMut(std::time::Duration)) -> Result<(), Reason> {
    let mut waits = RETRY_WAITS.iter();
    loop {
        match try_start() {
            Started::Good => return Ok(()),
            Started::NotRun => return Err(Reason::Missing),
            Started::Ended(reason, false) => return Err(reason),
            Started::Ended(reason, true) => match waits.next() {
                Some(pause) => wait(*pause),
                None => return Err(reason),
            },
        }
    }
}

fn tried_again(why: Reason, after: std::time::Duration) -> bool {
    matches!(why, Reason::Exit(_)) && after <= AT_ONCE
}

static WATCHED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

struct Watching;

impl Watching {
    fn begin() -> Watching {
        WATCHED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Watching
    }
}

impl Drop for Watching {
    fn drop(&mut self) {
        WATCHED.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

pub fn watching() -> bool {
    WATCHED.load(std::sync::atomic::Ordering::SeqCst) > 0
}

fn try_launcher(path: &Path, name: &str) -> Started {
    let _watching = Watching::begin();
    let mut child = match super::apps::start_file_child(path, std::process::Stdio::inherit()) {
        Ok(child) => child,
        Err(err) => {
            eprintln!("trindle-autostart: could not start {name}: {err}");
            return Started::NotRun;
        }
    };
    let (tell, hear) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tell.send(child.wait());
    });
    let since = std::time::Instant::now();
    match hear.recv_timeout(SETTLE) {
        Ok(Ok(status)) => Reason::of(status).map_or(Started::Good, |why| Started::Ended(why, tried_again(why, since.elapsed()))),
        _ => Started::Good,
    }
}

fn line_of(name: &str, reason: Reason) -> Option<String> {
    let line = format!("{name}\t{reason}");
    (!name.is_empty() && !name.chars().any(char::is_control) && line.len() <= MOST_LINE).then_some(line)
}

fn record_file() -> PathBuf {
    super::files::state_home().join("trindle/autostart-failed")
}

fn failed_in(file: &Path) -> Vec<(String, Reason)> {
    let text = super::files::read_within(file, MOST_RECORD).unwrap_or_default();
    text.lines().take(MOST_LINES).filter_map(|l| {
        let (name, reason) = l.split_once('\t')?;
        let reason = Reason::parse(reason)?;
        line_of(name, reason).map(|_| (name.to_string(), reason))
    }).collect()
}

pub fn failed() -> Vec<(String, Reason)> {
    failed_in(&record_file())
}

fn store_in(file: &Path, failed: &[(String, Reason)]) -> std::io::Result<()> {
    let text: String = failed.iter().filter_map(|(n, r)| line_of(n, *r)).take(MOST_LINES).map(|l| l + "\n").collect();
    if text.is_empty() {
        return match std::fs::remove_file(file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    super::files::write_text(file, &text)
}

fn add_failed_in(file: &Path, name: &str, reason: Reason) -> std::io::Result<()> {
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _held = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = failed_in(file);
    all.retain(|(n, _)| n != name);
    all.push((name.to_string(), reason));
    store_in(file, &all)
}

pub fn start_all() -> Vec<std::thread::JoinHandle<()>> {
    let file = record_file();
    if let Err(err) = store_in(&file, &[]) {
        eprintln!("trindle-autostart: could not clear the record of failed starts: {err}");
    }
    list().into_iter().filter(|e| e.enabled).map(|e| {
        let file = file.clone();
        std::thread::spawn(move || {
            if e.delay > 0 {
                std::thread::sleep(std::time::Duration::from_secs(e.delay as u64));
            }
            let Err(reason) = run_watched(|| try_launcher(&e.path, &e.name), std::thread::sleep) else { return };
            eprintln!("trindle-autostart: could not start {}: {reason}", e.name);
            let name = e.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if let Err(err) = add_failed_in(&file, &name, reason) {
                eprintln!("trindle-autostart: could not record that {} failed: {err}", e.name);
            }
        })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::{Reason, Started};
    use std::time::Duration;

    fn tries(script: Vec<Started>) -> (Result<(), Reason>, usize, Vec<Duration>) {
        let mut script = script.into_iter();
        let (mut n, mut waited) = (0, Vec::new());
        let out = super::run_watched(|| { n += 1; script.next().expect("tried more often than allowed") }, |d| waited.push(d));
        (out, n, waited)
    }

    #[test]
    fn a_start_that_fails_once_then_works_is_tried_again_and_counts_as_started() {
        let (out, n, waited) = tries(vec![Started::Ended(Reason::Exit(1), true), Started::Good]);
        assert_eq!((out, n, waited), (Ok(()), 2, vec![Duration::from_secs(5)]));
    }

    #[test]
    fn a_start_that_always_fails_is_tried_three_times_with_two_waits_and_says_the_last_failure() {
        let (out, n, waited) = tries(vec![Started::Ended(Reason::Exit(1), true), Started::Ended(Reason::Exit(7), true), Started::Ended(Reason::Exit(2), true)]);
        assert_eq!((out, n), (Err(Reason::Exit(2)), 3));
        assert_eq!(waited, [Duration::from_secs(5), Duration::from_secs(20)]);
    }

    #[test]
    fn a_good_first_start_is_never_tried_again_and_never_waits() {
        assert_eq!(tries(vec![Started::Good]), (Ok(()), 1, vec![]));
    }

    #[test]
    fn a_program_stopped_by_a_signal_or_ending_later_is_said_and_not_opened_again() {
        use super::{tried_again, AT_ONCE, SETTLE};
        assert!(!tried_again(Reason::Signal(15), Duration::ZERO) && !tried_again(Reason::Signal(9), AT_ONCE));
        assert!(tried_again(Reason::Exit(1), Duration::ZERO) && tried_again(Reason::Exit(1), AT_ONCE));
        assert!(!tried_again(Reason::Exit(1), AT_ONCE + Duration::from_millis(1)) && !tried_again(Reason::Exit(1), SETTLE));
        assert!(AT_ONCE < SETTLE);
        for end in [Reason::Signal(15), Reason::Exit(1)] {
            let (out, n, waited) = tries(vec![Started::Ended(end, false), Started::Good]);
            assert_eq!((out, n, waited), (Err(end), 1, vec![]), "it is still recorded, so Settings says it did not start");
        }
    }

    #[test]
    fn a_watch_is_counted_while_it_lasts_and_no_longer() {
        use super::{Watching, WATCHED};
        use std::sync::atomic::Ordering::SeqCst;
        let before = WATCHED.load(SeqCst);
        let (one, two) = (Watching::begin(), Watching::begin());
        assert!(super::watching() && WATCHED.load(SeqCst) >= before + 2);
        drop(one);
        assert!(super::watching(), "the other is still watched");
        drop(two);
        let code = include_str!("autostart.rs");
        let real = code.split("fn try_launcher(").nth(1).and_then(|c| c.split("\n}\n").next()).expect("the real try");
        assert!(real.trim_start().contains("let _watching = Watching::begin();"), "held for the whole try: {real}");
    }

    #[test]
    fn a_program_that_cannot_be_run_is_not_tried_again() {
        assert_eq!(tries(vec![Started::NotRun]), (Err(Reason::Missing), 1, vec![]));
    }

    #[test]
    fn an_end_is_a_failure_only_by_an_error_or_a_signal() {
        use std::os::unix::process::ExitStatusExt;
        let of = |raw| Reason::of(std::process::ExitStatus::from_raw(raw));
        assert_eq!((of(0), of(256), of(3 << 8), of(9)), (None, Some(Reason::Exit(1)), Some(Reason::Exit(3)), Some(Reason::Signal(9))));
    }

    #[test]
    fn reasons_read_back_with_bounds() {
        for r in [Reason::Exit(1), Reason::Exit(255), Reason::Signal(9), Reason::Missing] {
            assert_eq!(Reason::parse(&r.to_string()), Some(r));
        }
        for bad in ["", "exit", "exit 0", "exit 256", "exit -1", "exit x", "signal 65", "signal 0", "missing 1", "gone", "exit 1 2"] {
            assert_eq!(Reason::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_record_of_failed_starts_is_kept_whole_and_read_with_care() {
        let Some(home) = crate::common::scratch_home::inside() else {
            return crate::common::scratch_home::rerun(module_path!(), "the_record_of_failed_starts_is_kept_whole_and_read_with_care");
        };
        let file = home.join("state/trindle/autostart-failed");
        assert!(super::failed_in(&file).is_empty());
        super::add_failed_in(&file, "a.desktop", Reason::Exit(1)).unwrap();
        super::add_failed_in(&file, "b.desktop", Reason::Missing).unwrap();
        super::add_failed_in(&file, "a.desktop", Reason::Signal(9)).unwrap();
        assert_eq!(super::failed_in(&file), [("b.desktop".to_string(), Reason::Missing), ("a.desktop".to_string(), Reason::Signal(9))]);
        super::add_failed_in(&file, "bad\tname.desktop", Reason::Missing).unwrap();
        super::add_failed_in(&file, &"x".repeat(300), Reason::Missing).unwrap();
        assert_eq!(super::failed_in(&file).len(), 2, "a name with a tab and a line over 300 bytes are skipped");
        std::fs::write(&file, "ok.desktop\texit 2\nodd.desktop\tfizz\nno tab\n\ttab first\nctl\u{7}.desktop\tmissing\n").unwrap();
        assert_eq!(super::failed_in(&file), [("ok.desktop".to_string(), Reason::Exit(2))]);
        std::fs::write(&file, "a.desktop\tmissing\n".repeat(300)).unwrap();
        assert_eq!(super::failed_in(&file).len(), 200, "no more than 200 lines");
        std::fs::write(&file, "a.desktop\tmissing\n".repeat(4000)).unwrap();
        assert!(super::failed_in(&file).is_empty(), "a file over 64 KiB is refused");
        super::store_in(&file, &[]).unwrap();
        assert!(!file.exists(), "nothing failed: no file");
        super::store_in(&file, &[]).unwrap();
    }

    #[test]
    fn keys_are_changed_in_place() {
        let dir = std::env::temp_dir().join(format!("trindle-autostart-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("a.desktop");
        std::fs::write(&f, "[Desktop Entry]\nName=A\nExec=a\n[Desktop Action x]\nName=X\n").unwrap();
        super::set_delay(&f, 20).unwrap();
        super::set_delay(&f, 30).unwrap();
        let text = std::fs::read_to_string(&f).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(text.matches("X-Trindle-Delay").count(), 1);
        assert!(text.contains("X-Trindle-Delay=30\n[Desktop Action x]"));
    }

    #[test]
    fn a_launcher_is_whole_as_it_was_when_a_change_cannot_be_written() {
        use crate::common::files::FULL;
        let dir = std::env::temp_dir().join(format!("trindle-autostart-whole-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("a.desktop");
        let was = "[Desktop Entry]\nName=A\nExec=a\nX-Trindle-Delay=20\n";
        std::fs::write(&f, was).unwrap();
        FULL.set(true);
        let (delay, enabled) = (super::set_delay(&f, 30), super::set_enabled(&f, false));
        FULL.set(false);
        let (text, left) = (std::fs::read_to_string(&f).unwrap(), std::fs::read_dir(&dir).unwrap().count());
        let _ = std::fs::remove_dir_all(&dir);
        assert!(delay.is_err() && enabled.is_err());
        assert_eq!((text.as_str(), left), (was, 1), "the launcher as it was, and nothing left beside it");
    }

    #[test]
    fn a_launcher_another_desktop_switched_off_can_be_switched_on() {
        let dir = std::env::temp_dir().join(format!("trindle-autostart-gnome-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("a.desktop");
        std::fs::write(&f, "[Desktop Entry]\nName=A\nExec=a\nX-GNOME-Autostart-enabled=false\n").unwrap();
        let off = super::KeyFile::load_or_empty(&f);
        assert_eq!(off.string("Desktop Entry", "X-GNOME-Autostart-enabled").as_deref(), Some("false"));
        super::set_enabled(&f, true).unwrap();
        let on = super::KeyFile::load_or_empty(&f);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(on.string("Desktop Entry", "X-GNOME-Autostart-enabled").as_deref(), Some("true"));
        assert_eq!(on.string("Desktop Entry", "Hidden").as_deref(), Some("false"));
    }

    #[test]
    fn a_command_with_a_backslash_runs_as_typed() {
        let home = std::env::temp_dir().join(format!("trindle-autostart-command-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let mut entry = super::KeyFile::default();
        let typed = "sh -c 'echo a\\nb \\ c'";
        entry.set("Desktop Entry", "Exec", typed);
        let back = super::KeyFile::parse(&entry.text());
        assert_eq!(back.string("Desktop Entry", "Exec").as_deref(), Some(typed));
    }

    #[test]
    fn the_systems_launchers_are_listed_when_meant_for_this_desktop_and_switched_by_a_note() {
        let Some(home) = crate::common::scratch_home::inside() else {
            return crate::common::scratch_home::rerun(module_path!(), "the_systems_launchers_are_listed_when_meant_for_this_desktop_and_switched_by_a_note");
        };
        let system = super::system_folder();
        std::fs::create_dir_all(&system).unwrap();
        let make = |name: &str, extra: &str| std::fs::write(system.join(name), format!("[Desktop Entry]\nType=Application\nName={name}\nExec=/bin/true\n{extra}")).unwrap();
        make("plain.desktop", "");
        make("gnome-only.desktop", "OnlyShowIn=GNOME;\n");
        make("not-here.desktop", "NotShowIn=Trindle;\n");
        make("here.desktop", "OnlyShowIn=KDE;Trindle;\n");
        make("hidden.desktop", "Hidden=true\n");
        make("no-program.desktop", "TryExec=/nowhere/at/all\n");
        make("shadowed.desktop", "");
        std::fs::create_dir_all(super::folder()).unwrap();
        std::fs::write(super::folder().join("shadowed.desktop"), "[Desktop Entry]\nType=Application\nName=Mine\nExec=mine\n").unwrap();
        let names = |all: &[super::Entry]| all.iter().map(|e| e.path.file_name().unwrap().to_string_lossy().to_string()).collect::<Vec<_>>();
        let desktops = ["Trindle".to_string()];
        let all = super::list_in(&super::folder(), &system, &desktops);
        let mut got = names(&all);
        got.sort();
        assert_eq!(got, ["here.desktop", "plain.desktop", "shadowed.desktop"], "only what is meant for this desktop, and the person's own in place of the system's");
        let (plain, mine) = (all.iter().find(|e| e.name == "plain.desktop").unwrap(), all.iter().find(|e| e.name == "Mine").unwrap());
        assert!(plain.system && plain.enabled && !mine.system);
        let before = std::fs::read_to_string(&plain.path).unwrap();
        super::set_enabled(&plain.path, false).unwrap();
        assert_eq!(std::fs::read_to_string(&plain.path).unwrap(), before);
        let all = super::list_in(&super::folder(), &system, &desktops);
        assert_eq!(all.len(), 3, "the note is not a second line");
        assert!(!all.iter().find(|e| e.name == "plain.desktop").unwrap().enabled);
        super::set_enabled(&plain.path, true).unwrap();
        assert!(super::list_in(&super::folder(), &system, &desktops).iter().find(|e| e.name == "plain.desktop").unwrap().enabled);
        assert!(!super::folder().join("plain.desktop").exists(), "on again takes the note away");
        super::set_enabled(&system.join("shadowed.desktop"), true).unwrap();
        assert!(super::folder().join("shadowed.desktop").exists());
        assert!(super::remove(&plain.path).is_err(), "a system launcher is never removed");
        assert!(home.is_dir());
    }
}
