//! AppImages in ~/.appimage, ~/Applications and ~/AppImages, each given a launcher named and iconed from its embedded .desktop and .DirIcon.

use crate::toolkit::t;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::common::copies::{Put, Taken};
use crate::common::files::home;

const PREFIX: &str = "trindle-appimage-";
pub const MARK: &str = "X-Trindle-AppImage=";
const LAUNCHER_FORM: u32 = 4;

pub fn store() -> PathBuf {
    home().join(".appimage")
}

fn folders() -> [PathBuf; 3] {
    [store(), home().join("Applications"), home().join("AppImages")]
}

fn launchers() -> PathBuf {
    home().join(".local/share/applications")
}

fn icons() -> PathBuf {
    home().join(".local/share/trindle/appimage-icons")
}

pub fn nice_name(filename: &str) -> String {
    let name = crate::common::apps::appimage_stem(filename).replace(['_', '-'], " ").trim().to_string();
    let mut chars = name.chars();
    match chars.next() {
        Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
        None => filename.to_string(),
    }
}

pub fn slug(name: &str) -> String {
    let s: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    if s.is_empty() { "app".into() } else { s }
}

pub fn found() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for folder in folders() {
        let Ok(entries) = std::fs::read_dir(&folder) else { continue };
        let mut v: Vec<PathBuf> = entries.flatten().map(|e| e.path())
            .filter(|p| p.is_file() && p.to_string_lossy().to_lowercase().ends_with(".appimage")).collect();
        v.sort_by_key(|p| p.to_string_lossy().to_lowercase());
        out.extend(v);
    }
    out
}

type Reader<'a> = &'a dyn Fn(&Path, &str, &Path) -> Option<Command>;

fn boxed_reader(path: &Path, pattern: &str, into: &Path) -> Option<Command> {
    let mut reader = Command::new(crate::common::run::find("trindle-boxed")?);
    reader.arg("--appimage-read").arg(path).arg(into).arg(pattern);
    Some(reader)
}

fn run_reader(mut reader: Command) {
    let asker = std::process::id();
    // SAFETY: between fork and exec only prctl and getppid are called, both safe there.
    unsafe {
        reader.pre_exec(move || {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            if libc::getppid() as u32 != asker {
                return Err(std::io::ErrorKind::Interrupted.into());
            }
            Ok(())
        });
    }
    let child = reader.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    if let Ok(mut c) = child {
        for _ in 0..200 {
            if let Ok(Some(_)) = c.try_wait() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let _ = c.kill();
        let _ = c.wait();
    }
}

fn extract(read: Reader, path: &Path, pattern: &str, into: &Path) {
    if let Some(reader) = read(path, pattern, into) {
        run_reader(reader);
    }
}

fn real(read: Reader, path: &Path, entry: &Path, tmp: &Path) -> Option<PathBuf> {
    let inside = std::fs::canonicalize(tmp).ok()?;
    if let Ok(target) = std::fs::read_link(entry) {
        if target.is_relative() {
            extract(read, path, &target.to_string_lossy(), tmp);
        }
        let r = std::fs::canonicalize(entry).ok()?;
        return (r.starts_with(&inside) && r.is_file()).then_some(r);
    }
    let r = std::fs::canonicalize(entry).ok()?;
    (r.starts_with(&inside) && r.is_file()).then_some(r)
}

pub struct Inside {
    pub name: String,
    pub icon: Option<PathBuf>,
    pub terminal: bool,
    pub categories: String,
    pub window: Option<String>,
}

fn window_name(file: &str, wm_class: Option<&String>) -> Option<String> {
    let fits = |c: &&str| !c.is_empty() && !c.contains(['\n', '\r']);
    let own = wm_class.map(|c| c.trim()).filter(fits);
    own.or_else(|| file.strip_suffix(".desktop").filter(fits)).map(str::to_string)
}

fn icon_kind(data: &[u8]) -> Option<&'static str> {
    let kind = if data.starts_with(b"\x89PNG") { "png" } else if data.windows(4).take(512).any(|w| w == b"<svg") { "svg" } else { return None };
    trindle_toolkit::icon::icon_draws(data).then_some(kind)
}

pub fn read_inside(path: &Path) -> Inside {
    read_inside_by(&boxed_reader, path)
}

fn read_inside_by(read: Reader, path: &Path) -> Inside {
    let mut inside = Inside {
        name: nice_name(&path.file_name().unwrap_or_default().to_string_lossy()),
        icon: None,
        terminal: false,
        categories: "Utility;".to_string(),
        window: None,
    };
    let name = &mut inside.name;
    let icon = &mut inside.icon;
    let Ok(tmp) = crate::common::files::private_temp("trindle-appimage") else { return inside };
    extract(read, path, "*.desktop", &tmp);
    extract(read, path, ".DirIcon", &tmp);
    let root = tmp.join("squashfs-root");
    let mut entries: Vec<String> = std::fs::read_dir(&root).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
    entries.sort();
    if let Some(d) = entries.iter().find(|f| f.ends_with(".desktop")) {
        if let Some(r) = real(read, path, &root.join(d), &tmp) {
            let e = super::read_entry(&r);
            if let Some(n) = e.get("Name").filter(|n| !n.is_empty()) {
                *name = n.clone();
            }
            inside.terminal = e.get("Terminal").map(String::as_str) == Some("true");
            inside.window = window_name(d, e.get("StartupWMClass"));
            if let Some(c) = e.get("Categories").filter(|c| !c.is_empty()) {
                inside.categories = c.clone();
            }
        }
    }
    if entries.iter().any(|f| f == ".DirIcon") {
        if let Some(r) = real(read, path, &root.join(".DirIcon"), &tmp) {
            let mut data = Vec::new();
            let read = std::fs::File::open(&r).and_then(|f| std::io::Read::read_to_end(&mut std::io::Read::take(f, trindle_toolkit::icon::ICON_MOST_BYTES + 1), &mut data));
            if let (Ok(_), Some(kind)) = (read, icon_kind(&data)) {
                let _ = std::fs::create_dir_all(icons());
                let p = icons().join(format!("{}.{kind}", slug(name)));
                if std::fs::write(&p, &data).is_ok() {
                    *icon = Some(p);
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
    inside
}

pub fn exec_line(path: &Path) -> String {
    format!("trindle-boxed --appimage \"{}\" %U", path.display())
}

pub fn start_words(path: &Path) -> [String; 3] {
    ["trindle-boxed".into(), "--appimage".into(), path.display().to_string()]
}

pub fn launcher_for(path: &Path) -> PathBuf {
    launchers().join(format!("{PREFIX}{}.desktop", slug(&path.file_name().unwrap_or_default().to_string_lossy())))
}

pub fn sync() -> usize {
    let _ = std::fs::create_dir_all(launchers());
    let mut wanted = std::collections::HashSet::new();
    for path in found() {
        let target = launcher_for(&path);
        wanted.insert(target.file_name().unwrap_or_default().to_string_lossy().to_string());
        let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
        let stamp = format!("{MARK}{}|{mtime}|{LAUNCHER_FORM}", path.display());
        if std::fs::read_to_string(&target).is_ok_and(|t| t.contains(&stamp)) {
            continue;
        }
        let inside = read_inside(&path);
        let icon = inside.icon.map(|p| format!("Icon={}\n", p.display())).unwrap_or_default();
        let class = inside.window.map(|w| format!("StartupWMClass={w}\n")).unwrap_or_default();
        let entry = format!("[Desktop Entry]\nType=Application\nName={}\nExec={}\n{icon}\
                             Categories={}\nTerminal={}\n{class}{stamp}\n",
                            inside.name, exec_line(&path), inside.categories, inside.terminal);
        let _ = std::fs::write(&target, entry);
    }
    if let Ok(entries) = std::fs::read_dir(launchers()) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with(PREFIX) && !wanted.contains(&name)
                && std::fs::read_to_string(e.path()).is_ok_and(|t| t.contains(MARK))
            {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    wanted.len()
}

pub fn add(source: &Path) -> std::io::Result<Put> {
    std::fs::create_dir_all(store())?;
    let name = source.file_name().unwrap_or_default();
    let dest = store().join(name);
    let file = crate::store::dropped::open_checked(source).map_err(std::io::Error::other)?;
    let put = if std::fs::canonicalize(source).ok() == std::fs::canonicalize(&dest).ok() {
        Put::Already(dest)
    } else {
        crate::common::copies::copy_in_file(file, source, &store(), name)?
    };
    if matches!(put, Put::Made(_) | Put::Already(_)) {
        sync();
    }
    Ok(put)
}

pub fn replace(taken: &Taken) -> std::io::Result<PathBuf> {
    let file = crate::store::dropped::open_checked(&taken.from).map_err(std::io::Error::other)?;
    crate::common::copies::replace_file(file, taken)?;
    sync();
    Ok(taken.there.clone())
}

pub fn box_of(path: &Path) -> String {
    crate::store::loose::id_for(crate::common::apps::appimage_stem(&path.file_name().unwrap_or_default().to_string_lossy()))
}

pub fn added_ids() -> Vec<String> {
    found().iter().map(|f| box_of(f)).collect()
}

pub fn remove(path: &Path) -> std::io::Result<()> {
    if path.parent().and_then(|p| std::fs::canonicalize(p).ok()) != std::fs::canonicalize(store()).ok() {
        return Err(std::io::Error::other(t!("icons-only-appimages")));
    }
    crate::common::removal::stop_boxed("--appimage", Some(path));
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    sync();
    let box_id = box_of(path);
    let id = launcher_for(path).file_name().unwrap_or_default().to_string_lossy().into_owned();
    forget(&box_id, !added_ids().contains(&box_id), &crate::store::loose::root(), &crate::common::favourites::file(), &id)
}

fn forget(box_id: &str, last_copy: bool, loose: &Path, pins: &Path, launcher: &str) -> std::io::Result<()> {
    let boxed = if last_copy {
        crate::store::loose::forget_appimage(loose, box_id)
            .map(|gone| crate::store::boxed::forget_images(&gone.into_iter().collect::<Vec<_>>()))
    } else {
        Ok(())
    };
    let _ = crate::common::favourites::unpin_app(pins, launcher);
    boxed
}

#[cfg(test)]
mod tests {
    use super::{exec_line, icon_kind, nice_name, window_name};
    use std::path::{Path, PathBuf};
    use std::process::Command;

    #[test]
    fn an_appimages_icon_is_kept_only_when_it_draws_something() {
        let png = |colour: [u8; 4]| {
            let mut out = std::io::Cursor::new(Vec::new());
            image::RgbaImage::from_pixel(16, 16, image::Rgba(colour)).write_to(&mut out, image::ImageFormat::Png).unwrap();
            out.into_inner()
        };
        assert_eq!(icon_kind(&png([200, 10, 10, 255])), Some("png"));
        assert_eq!(icon_kind(&png([0, 0, 0, 0])), None, "a clear picture");
        assert_eq!(icon_kind(&png([255, 255, 255, 255])), None, "a plain white one");
        let mut big = png([200, 10, 10, 255]);
        big.resize(5 << 20, 0);
        assert_eq!(icon_kind(&big), None, "a file past the most");
        assert_eq!(icon_kind(b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\"><rect width=\"8\" height=\"8\" fill=\"#c00\"/></svg>"), Some("svg"));
        assert_eq!(icon_kind(b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\"/>"), None, "a drawing of nothing");
        assert_eq!(icon_kind(b"<svg"), None, "a broken one");
        assert_eq!(icon_kind(&[0, 0, 1, 0, 1, 0, 16, 16, 0, 0, 1, 0, 32, 0, 0, 0, 0, 0, 22, 0, 0, 0]), None, "an .ico");
    }

    #[test]
    fn an_appimages_launcher_starts_it_in_its_box() {
        let line = exec_line(std::path::Path::new("/home/john/.appimage/Obsidian-1.6.7-x86_64.AppImage"));
        assert_eq!(line, "trindle-boxed --appimage \"/home/john/.appimage/Obsidian-1.6.7-x86_64.AppImage\" %U");
        let words = crate::common::keyfile::command_words(&line).unwrap();
        assert_eq!(words[..2], ["trindle-boxed", "--appimage"]);
        assert_eq!(words[2], "/home/john/.appimage/Obsidian-1.6.7-x86_64.AppImage");
    }

    #[test]
    fn open_starts_the_file_in_its_box() {
        let words = super::start_words(std::path::Path::new("/home/john/.appimage/A.AppImage"));
        assert_eq!(words, ["trindle-boxed", "--appimage", "/home/john/.appimage/A.AppImage"]);
    }

    #[test]
    fn a_box_that_stays_does_not_keep_its_ring_entry() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("trindle-forget-appimage-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let boxed = dir.join("loose/appimage-krita");
        std::fs::create_dir_all(&boxed).unwrap();
        std::fs::write(boxed.join("note"), "x").unwrap();
        std::fs::set_permissions(&boxed, std::fs::Permissions::from_mode(0o500)).unwrap();
        let pins = dir.join("favourites");
        std::fs::write(&pins, "krita.desktop\nother.desktop\n").unwrap();
        let stuck = std::fs::remove_dir_all(&boxed).is_err();
        let result = super::forget("krita", true, &dir.join("loose"), &pins, "krita.desktop");
        let kept = crate::common::favourites::from_text(&std::fs::read_to_string(&pins).unwrap());
        std::fs::set_permissions(&boxed, std::fs::Permissions::from_mode(0o700)).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        if stuck {
            assert!(result.is_err());
        }
        assert!(!kept.iter().any(|k| k == "krita.desktop") && kept.iter().any(|k| k == "other.desktop"), "{kept:?}");
    }

    #[test]
    fn names() {
        assert_eq!(nice_name("Obsidian-1.6.7-x86_64.AppImage"), "Obsidian");
        assert_eq!(nice_name("Waveframe_x86_64.AppImage"), "Waveframe");
        assert_eq!(nice_name("krita-5.2.3-x86_64.appimage"), "Krita");
    }

    #[test]
    fn its_windows_name_comes_from_the_launcher_inside() {
        assert_eq!(window_name("obsidian.desktop", Some(&"obsidian".to_string())).as_deref(), Some("obsidian"));
        assert_eq!(window_name("org.kde.krita.desktop", None).as_deref(), Some("org.kde.krita"));
        assert_eq!(window_name("x.desktop", Some(&"  ".to_string())).as_deref(), Some("x"));
        assert_eq!(window_name("y.desktop", Some(&"a\nExec=evil".to_string())).as_deref(), Some("y"));
    }

    const ROLE: &str = "TRINDLE_APPIMAGE_ROLE";

    #[test]
    fn as_the_reader() {
        let Ok(role) = std::env::var(ROLE) else { return };
        let [file, out, pattern] = ["FILE", "OUT", "PATTERN"].map(|k| std::env::var(format!("{ROLE}_{k}")).unwrap());
        match role.as_str() {
            "reader" => std::process::exit(crate::store::loose::appimage_read(file.as_ref(), out.as_ref(), &pattern)),
            _ => super::run_reader(reader(file.as_ref(), &pattern, out.as_ref()).unwrap()),
        }
    }

    fn part(role: &str, file: &Path, pattern: &str, into: &Path) -> Command {
        let (_, module) = module_path!().split_once("::").unwrap();
        let mut c = Command::new(std::env::current_exe().unwrap());
        c.args(["--exact", &format!("{module}::as_the_reader"), "--nocapture"]).env(ROLE, role).env(format!("{ROLE}_FILE"), file)
            .env(format!("{ROLE}_OUT"), into).env(format!("{ROLE}_PATTERN"), pattern).env_remove("WAYLAND_DISPLAY").env_remove("WAYLAND_SOCKET");
        c
    }

    fn reader(path: &Path, pattern: &str, into: &Path) -> Option<Command> {
        Some(part("reader", path, pattern, into))
    }

    fn made_up(dir: &Path, script: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let file = dir.join("made-up.AppImage");
        std::fs::write(&file, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).unwrap();
        file
    }

    #[test]
    fn a_name_and_an_icon_come_through_the_reader() {
        crate::common::needs::programs(&["sh", "mkdir"]);
        if crate::common::scratch_home::inside().is_none() {
            return crate::common::scratch_home::rerun(module_path!(), "a_name_and_an_icon_come_through_the_reader");
        }
        let dir = crate::common::files::private_temp("appimage-read-test").unwrap();
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="8" height="8" fill="#c00"/></svg>"##;
        let file = made_up(&dir, &format!(r##"[ "$1" = --appimage-extract ] || exit 1
mkdir -p squashfs-root
case "$2" in
  .DirIcon) printf '%s' '{svg}' > squashfs-root/.DirIcon ;;
  *) printf '[Desktop Entry]\nName=Paint Box\n' > squashfs-root/paint.desktop ;;
esac"##));
        let inside = super::read_inside_by(&reader, &file);
        let icon = inside.icon.as_ref().map(|p| std::fs::read_to_string(p).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!((inside.name.as_str(), icon.as_deref()), ("Paint Box", Some(svg)));
    }

    fn sleeping(figure: &str) -> bool {
        let want = format!("sleep\0{figure}\0").into_bytes();
        std::fs::read_dir("/proc").unwrap().flatten().any(|e| std::fs::read(e.path().join("cmdline")).is_ok_and(|c| c == want))
    }

    #[test]
    fn the_reader_ends_with_whoever_asked() {
        crate::common::needs::programs(&["sh", "sleep"]);
        let dir = crate::common::files::private_temp("appimage-stays-test").unwrap();
        let figure = format!("120.{}", std::process::id());
        let file = made_up(&dir, &format!("exec sleep {figure}"));
        let mut asker = part("asker", &file, "*.desktop", &dir).stdout(std::process::Stdio::null()).spawn().unwrap();
        let started = crate::common::test_clock::until(15_000, || sleeping(&figure));
        asker.kill().unwrap();
        asker.wait().unwrap();
        let gone = crate::common::test_clock::until(1_000, || !sleeping(&figure));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(started, "the image never ran");
        assert!(gone, "the image is still running after its asker");
    }
}

#[cfg(test)]
mod language_tests {
    use crate::toolkit::lang::{english, with_catalogue, Bundle, Catalogue};
    use crate::toolkit::t;

    #[test]
    fn the_appimage_words_follow_the_language() {
        let french = "icons-only-appimages = Seulement les AppImages.\n";
        with_catalogue(Catalogue::new(Bundle::from_text("fr", french), english()), || {
            assert_eq!(t!("icons-only-appimages"), "Seulement les AppImages.");
        });
    }
}
