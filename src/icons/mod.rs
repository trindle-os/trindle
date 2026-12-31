//! trindle-icons.

pub mod appimages;

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use crate::common::apps::app_dirs;
use crate::common::files::{home, own_place, read_text, write_text};

const ELSEWHERE_WAIT: std::time::Duration = std::time::Duration::from_secs(1);

static ELSEWHERE_READS: crate::common::run::Slots = crate::common::run::Slots::new(2);

static GAVE_UP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

enum Seen {
    Is(Vec<u8>),
    Missing,
    Unknown,
}

fn alone_elsewhere() -> bool {
    use std::os::fd::AsRawFd;
    static HELD: std::sync::OnceLock<Option<std::fs::File>> = std::sync::OnceLock::new();
    HELD.get_or_init(|| {
        let dir = crate::common::files::cache_home().join("trindle");
        std::fs::create_dir_all(&dir).ok()?;
        let lock = std::fs::OpenOptions::new().write(true).create(true).truncate(false).open(dir.join("icons-elsewhere.lock")).ok()?;
        // SAFETY: lock is an open file this function owns; flock only
        // takes or refuses the lock on it, and does not wait.
        (unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0).then_some(lock)
    }).is_some()
}

fn elsewhere(file: &Path, read: fn(&Path) -> Option<Vec<u8>>, wait: std::time::Duration, may: fn() -> bool) -> Seen {
    use std::sync::atomic::Ordering::SeqCst;
    if GAVE_UP.load(SeqCst) || !may() {
        return Seen::Unknown;
    }
    let Some(place) = ELSEWHERE_READS.take() else { return Seen::Unknown };
    let (back, came) = std::sync::mpsc::channel();
    let file = file.to_path_buf();
    std::thread::spawn(move || {
        let _place = place;
        // Nobody is waiting any more when it took too long.
        let _ = back.send(read(&file));
    });
    match came.recv_timeout(wait) {
        Ok(Some(data)) => Seen::Is(data),
        Ok(None) => Seen::Missing,
        Err(_) => {
            GAVE_UP.store(true, SeqCst);
            Seen::Unknown
        }
    }
}

fn whole_file(file: &Path) -> Option<Vec<u8>> {
    file.is_file().then(|| std::fs::read(file).ok()).flatten()
}

fn picture(file: &Path) -> Seen {
    if own_place(file) {
        return whole_file(file).map_or(Seen::Missing, Seen::Is);
    }
    elsewhere(file, whole_file, ELSEWHERE_WAIT, alone_elsewhere)
}

fn stays_here(entry: &std::fs::DirEntry, folder: bool) -> bool {
    let Ok(kind) = entry.file_type() else { return false };
    if kind.is_symlink() {
        let path = entry.path();
        return own_place(&path) && if folder { path.is_dir() } else { path.is_file() };
    }
    if folder { kind.is_dir() } else { kind.is_file() }
}

pub(crate) const MARK: &str = "<!-- made by trindle-icons -->";
const MADE_BY: &[u8] = b"made by trindle-icons";
pub const THEME: &str = "Trindle";
pub use crate::common::own_look::{CIRCLES, SQUARES};
const SIZES: &[&str] = &["scalable", "512x512", "256x256", "192x192", "128x128", "96x96", "64x64", "48x48", "32x32"];
const PAPIRUS_SIZES: &[&str] = &["64x64", "128x128", "48x48", "32x32"];
fn theme_dir() -> PathBuf {
    home().join(".local/share/icons").join(THEME)
}

pub fn theme_made() -> bool {
    theme_dir().join("index.theme").is_file()
}

pub fn is_a_set(name: &str) -> bool {
    name == CIRCLES || name == SQUARES
}

pub fn chosen_set() -> &'static str {
    crate::common::own_look::chosen_icons()
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Shape {
    Disc,
    Square,
}

fn shape_of(set: &str) -> Shape {
    if set == SQUARES { Shape::Square } else { Shape::Disc }
}

fn data_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![home().join(".local/share")];
    let sys = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    dirs.extend(sys.split(':').filter(|s| !s.is_empty()).map(PathBuf::from));
    dirs.push(home().join(".local/share/flatpak/exports/share"));
    dirs.push(PathBuf::from("/var/lib/flatpak/exports/share"));
    dirs
}

fn names_in_set(set: &str, dirs: &[PathBuf]) -> HashSet<String> {
    let mut names = HashSet::new();
    for base in dirs {
        names.extend(app_names(&base.join("icons").join(set)));
    }
    names
}

fn app_names(root: &Path) -> HashSet<String> {
    let mut names = HashSet::new();
    if !own_place(&root.join("index.theme")) {
        return names;
    }
    let index = read_text(root.join("index.theme"));
    let Some(line) = index.lines().find_map(|l| l.strip_prefix("Directories=")) else { return names };
    for part in line.split(',').map(str::trim).filter(|p| p.ends_with("apps") && own_place(&root.join(p))) {
        for e in std::fs::read_dir(root.join(part)).into_iter().flatten().flatten() {
            let path = e.path();
            if !path.extension().is_some_and(|x| x == "svg" || x == "png") {
                continue;
            }
            let Some(name) = path.file_stem().map(|s| s.to_string_lossy().to_string()) else { continue };
            if !names.contains(&name) && stays_here(&e, false) {
                names.insert(name);
            }
        }
    }
    names
}

fn find_source(icon: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    let p = Path::new(icon);
    if p.is_absolute() {
        return Some(p.to_path_buf());
    }
    let papirus = dirs.iter().flat_map(|b| PAPIRUS_SIZES.iter().map(move |s| b.join("icons/Papirus").join(s).join("apps")));
    let hicolor = dirs.iter().flat_map(|b| SIZES.iter().map(move |s| b.join("icons/hicolor").join(s).join("apps")));
    let pixmaps = dirs.iter().map(|b| b.join("pixmaps"));
    papirus.chain(hicolor).chain(pixmaps)
        .flat_map(|d| ["svg", "png"].map(|e| d.join(format!("{icon}.{e}"))))
        .find(|f| own_place(f) && f.is_file())
}

fn base64(data: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len() * 4 / 3 + 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

fn nested(text: &str) -> Option<String> {
    let open = text.find("<svg")?;
    let close = text[open..].find('>')? + open;
    let head = &text[open..close];
    let body = text[close + 1..].rfind("</svg>").map(|e| &text[close + 1..close + 1 + e])?;
    let attr = |name: &str| {
        let at = head.find(&format!("{name}=\""))? + name.len() + 2;
        head[at..].find('"').map(|end| head[at..at + end].to_string())
    };
    let view = attr("viewBox").or_else(|| {
        let (w, h) = (attr("width")?, attr("height")?);
        let number = |v: String| v.trim_end_matches(|c: char| c.is_alphabetic()).parse::<f64>().ok();
        Some(format!("0 0 {} {}", number(w)?, number(h)?))
    })?;
    Some(format!("<svg x=\"10\" y=\"9\" width=\"28\" height=\"28\" viewBox=\"{view}\" \
                  preserveAspectRatio=\"xMidYMid meet\" xmlns=\"http://www.w3.org/2000/svg\" \
                  xmlns:xlink=\"http://www.w3.org/1999/xlink\">{body}</svg>"))
}

fn face(shape: Shape) -> &'static str {
    match shape {
        Shape::Disc => "<circle cx=\"24\" cy=\"23\" r=\"19.5\" fill=\"url(#face)\"/>\n\
                        <circle cx=\"24\" cy=\"23\" r=\"18.7\" fill=\"none\" stroke=\"#09090b\" stroke-opacity=\"0.32\" stroke-width=\"1.6\"/>",
        Shape::Square => "<rect x=\"5.25\" y=\"4.25\" width=\"37.5\" height=\"37.5\" rx=\"10.5\" fill=\"url(#face)\"/>\n\
                          <rect x=\"6.05\" y=\"5.05\" width=\"35.9\" height=\"35.9\" rx=\"9.7\" fill=\"none\" stroke=\"#09090b\" stroke-opacity=\"0.32\" stroke-width=\"1.6\"/>",
    }
}

fn badge(shape: Shape, data: &[u8]) -> String {
    let middle = nested(&String::from_utf8_lossy(data)).unwrap_or_else(|| {
        format!("<image x=\"10\" y=\"9\" width=\"28\" height=\"28\" preserveAspectRatio=\"xMidYMid meet\" \
                 href=\"data:image/svg+xml;base64,{}\"/>", base64(data))
    });
    drawing(shape, &middle)
}

const BADGE_SIDE: u32 = 256;

fn finished(shape: Shape, data: &[u8]) -> Option<Vec<u8>> {
    let tree = trindle_toolkit::picture::svg_tree(drawing(shape, "").as_bytes())?;
    let mut px = tiny_skia::Pixmap::new(BADGE_SIDE, BADGE_SIDE)?;
    let k = BADGE_SIDE as f32 / 48.0;
    resvg::render(&tree, tiny_skia::Transform::from_scale(k, k), &mut px.as_mut());
    let mut own = image::load_from_memory(data).ok()?.to_rgba8();
    for p in own.pixels_mut() {
        let a = p.0[3] as u32;
        for c in &mut p.0[..3] {
            *c = (*c as u32 * a / 255) as u8;
        }
    }
    let room = (28.0 * k) as u32;
    let own = image::DynamicImage::from(own).resize(room, room, image::imageops::FilterType::Lanczos3).to_rgba8();
    let (left, top) = ((24.0 * k) as u32 - own.width() / 2, (23.0 * k) as u32 - own.height() / 2);
    let under = px.data_mut();
    for (x, y, p) in own.enumerate_pixels() {
        let at = ((top + y) * BADGE_SIDE + left + x) as usize * 4;
        let a = p.0[3] as u32;
        for (to, c) in under[at..at + 4].iter_mut().zip(p.0) {
            *to = ((c as u32).min(a) + *to as u32 * (255 - a) / 255) as u8;
        }
    }
    let dots = px.pixels().iter().flat_map(|p| { let c = p.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }).collect();
    let mut png = Vec::new();
    image::RgbaImage::from_raw(BADGE_SIDE, BADGE_SIDE, dots)?.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).ok()?;
    let mut comment = b"tEXtComment\0".to_vec();
    comment.extend(MADE_BY);
    let mut sum = flate2::Crc::new();
    sum.update(&comment);
    let chunk = [&(comment.len() as u32 - 4).to_be_bytes()[..], &comment, &sum.sum().to_be_bytes()].concat();
    png.splice(33..33, chunk);
    Some(png)
}

fn ours(path: &Path) -> bool {
    std::fs::read(path).is_ok_and(|d| d.windows(MADE_BY.len()).any(|w| w == MADE_BY))
}

fn take_away(path: &Path) -> bool {
    ours(path) && std::fs::remove_file(path).is_ok()
}

fn drawing(shape: Shape, middle: &str) -> String {
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"48\" viewBox=\"0 0 48 48\">\n{MARK}\n\
             <defs>\n\
             <filter id=\"lift\" x=\"-30%\" y=\"-30%\" width=\"160%\" height=\"170%\">\n\
             <feDropShadow dx=\"0\" dy=\"1.6\" stdDeviation=\"1.5\" flood-color=\"#000000\" flood-opacity=\"0.45\"/>\n\
             </filter>\n\
             <linearGradient id=\"face\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\n\
             <stop offset=\"0\" stop-color=\"#ffffff\"/><stop offset=\"1\" stop-color=\"#e9e9ee\"/>\n\
             </linearGradient>\n\
             </defs>\n\
             <g filter=\"url(#lift)\">\n{}\n</g>\n{middle}\n</svg>\n", face(shape))
}

pub fn read_entry(path: &Path) -> BTreeMap<String, String> {
    let mut values = BTreeMap::new();
    let mut in_entry = false;
    for line in std::fs::read_to_string(path).unwrap_or_default().lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
        } else if in_entry {
            if let Some((k, v)) = line.split_once('=') {
                values.entry(k.trim().to_string()).or_insert_with(|| v.trim().to_string());
            }
        }
    }
    values
}

fn desktop_files() -> Vec<(String, PathBuf)> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for base in app_dirs() {
        let mut stack = vec![base.clone()];
        while let Some(dir) = stack.pop() {
            if !own_place(&dir) {
                continue;
            }
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for e in entries.flatten() {
                let p = e.path();
                if stays_here(&e, true) {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "desktop") && stays_here(&e, false) {
                    let id = p.strip_prefix(&base).map(|r| r.to_string_lossy().replace('/', "-")).unwrap_or_default();
                    if seen.insert(id.clone()) {
                        out.push((id, p));
                    }
                }
            }
        }
    }
    out
}

struct Launcher {
    key: String,
    icon: String,
}

fn launchers() -> Vec<Launcher> {
    let mut out = Vec::new();
    for (id, path) in desktop_files() {
        let e = read_entry(&path);
        if e.get("NoDisplay").map(String::as_str) == Some("true") || e.get("Hidden").map(String::as_str) == Some("true")
            || e.get("Type").map(String::as_str).unwrap_or("Application") != "Application"
        {
            continue;
        }
        let mut icon = e.get("Icon").cloned().unwrap_or_default();
        if !Path::new(&icon).is_absolute() {
            for ending in [".png", ".svg", ".xpm"] {
                if let Some(bare) = icon.strip_suffix(ending) {
                    icon = bare.to_string();
                }
            }
        }
        let key = id.strip_suffix(".desktop").unwrap_or(&id).to_string();
        out.push(Launcher { key, icon });
    }
    out
}

fn plan<'a>(apps: &'a [Launcher], covered: &HashSet<String>) -> BTreeMap<String, &'a Launcher> {
    let mut todo = BTreeMap::new();
    for app in apps {
        if app.icon.is_empty() || Path::new(&app.icon).is_absolute() {
            todo.insert(format!("trindle-app-{}.svg", app.key), app);
        } else if !covered.contains(&app.icon) {
            todo.insert(format!("{}.svg", app.icon), app);
        }
    }
    todo
}

fn index_for(set: &str) -> String {
    format!("[Icon Theme]\nName={THEME}\nComment=Icons Trindle makes for apps the Trindle sets do not draw\n\
             Inherits={set},Papirus,hicolor\nDirectories=scalable/apps\n\n\
             [scalable/apps]\nSize=48\nMinSize=8\nMaxSize=512\nType=Scalable\nContext=Applications\n")
}

fn write_index(set: &str) {
    let text = index_for(set);
    let file = theme_dir().join("index.theme");
    if read_text(&file) != text {
        let _ = write_text(&file, &text);
    }
}

pub fn main(args: Vec<String>) -> i32 {
    appimages::sync();
    let dirs = data_dirs();
    let set = chosen_set();
    let covered = names_in_set(set, &dirs);
    let out = theme_dir().join("scalable/apps");
    let _ = std::fs::create_dir_all(&out);
    write_index(set);
    let apps = launchers();
    let todo = plan(&apps, &covered);
    let made = draw_missing(&todo, &out, &dirs, shape_of(set));
    let removed = remove_gone(&todo, &out);
    remove_stand_ins();
    crate::common::look::spread();
    // Touch the theme so running GTK apps read it again.
    let _ = std::fs::File::open(theme_dir()).and_then(|f| f.set_modified(std::time::SystemTime::now()));
    if !args.iter().any(|a| a == "--quiet") {
        let missing = if covered.is_empty() { format!("{set} is not installed") } else { format!("{set} has {}", covered.len()) };
        println!("trindle-icons: {} applications, {missing}; {} made here, {made} drawn, {removed} removed",
                 apps.len(), todo.len());
    }
    0
}

fn draw_missing(todo: &BTreeMap<String, &Launcher>, out: &Path, dirs: &[PathBuf], shape: Shape) -> usize {
    let mut made = 0;
    for (file, app) in todo {
        let source = if app.icon.is_empty() { None } else { find_source(&app.icon, dirs) };
        let (svg, png) = (out.join(file), out.join(file).with_extension("png"));
        let seen = source.as_deref().map(|s| (s, picture(s)));
        let new = match seen {
            Some((_, Seen::Unknown)) if svg.is_file() || png.is_file() => continue,
            Some((s, Seen::Is(data))) if trindle_toolkit::icon::icon_draws(&data) => match s.extension().is_some_and(|e| e == "svg") {
                true => Some((&svg, &png, badge(shape, &data).into_bytes())),
                false => finished(shape, &data).map(|d| (&png, &svg, d)),
            },
            _ => None,
        };
        let Some((path, other, new)) = new else {
            take_away(&svg);
            take_away(&png);
            continue;
        };
        take_away(other);
        if std::fs::read(path).is_ok_and(|old| old == new) || (path.is_file() && !ours(path)) {
            continue;
        }
        if std::fs::write(path, &new).is_ok() {
            made += 1;
        }
    }
    made
}

fn remove_gone(todo: &BTreeMap<String, &Launcher>, out: &Path) -> usize {
    let mut removed = 0;
    if let Ok(entries) = std::fs::read_dir(out) {
        for e in entries.flatten() {
            let path = e.path();
            let planned = path.with_extension("svg").file_name().is_some_and(|n| todo.contains_key(&*n.to_string_lossy()));
            if !planned && path.extension().is_some_and(|x| x == "svg" || x == "png") && take_away(&path) {
                removed += 1;
            }
        }
    }
    removed
}

fn remove_stand_ins() {
    let old = home().join(".local/share/icons/hicolor/scalable/apps");
    if let Ok(entries) = std::fs::read_dir(&old) {
        for e in entries.flatten() {
            if std::fs::read_to_string(e.path()).is_ok_and(|t| t.contains(MARK)) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_on_a_share_that_has_stopped_answering_is_not_waited_for() {
        use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
        static READS: AtomicUsize = AtomicUsize::new(0);
        static STOPPED: std::sync::OnceLock<crate::common::test_clock::Gate> = std::sync::OnceLock::new();
        fn slow(_: &Path) -> Option<Vec<u8>> {
            READS.fetch_add(1, SeqCst);
            STOPPED.get_or_init(Default::default).wait();
            None
        }
        fn quick(file: &Path) -> Option<Vec<u8>> {
            READS.fetch_add(1, SeqCst);
            file.ends_with("there.svg").then(|| b"<svg/>".to_vec())
        }
        let (yes, no): (fn() -> bool, fn() -> bool) = (|| true, || false);
        let wait = std::time::Duration::from_millis(80);
        GAVE_UP.store(false, SeqCst);
        assert!(matches!(elsewhere(Path::new("/far/there.svg"), quick, wait, yes), Seen::Is(d) if d == b"<svg/>"));
        assert!(matches!(elsewhere(Path::new("/far/gone.svg"), quick, wait, yes), Seen::Missing));
        let before = READS.load(SeqCst);
        assert!(matches!(elsewhere(Path::new("/far/there.svg"), quick, wait, no), Seen::Unknown));
        assert_eq!(READS.load(SeqCst), before);
        let dead = crate::common::test_clock::prompt(20_000, move || matches!(elsewhere(Path::new("/far/dead.svg"), slow, wait, yes), Seen::Unknown));
        assert_eq!(dead, Some(true), "the read was waited for");
        let before = READS.load(SeqCst);
        assert!(matches!(elsewhere(Path::new("/far/there.svg"), quick, wait, yes), Seen::Unknown));
        assert_eq!(READS.load(SeqCst), before, "another read went out after one was late");
        GAVE_UP.store(false, SeqCst);
        assert_eq!(find_source("/far/anywhere/icon.png", &[]), Some(PathBuf::from("/far/anywhere/icon.png")));
        let code = crate::common::source::code(include_str!("mod.rs"));
        let code = code.split("\n#[cfg(test)]").next().unwrap();
        let body = |from: &str| {
            let rest = &code[code.find(from).unwrap_or_else(|| panic!("{from} is gone"))..];
            &rest[..rest.find("\n}\n").expect("the end of it")]
        };
        assert!(!body("\nfn badge(").contains("std::fs::"), "badge reads a picture for itself");
        let find = body("\nfn find_source(");
        assert_eq!((find.matches(".is_file()").count(), find.matches("own_place(f) && f.is_file()").count()), (1, 1));
        assert!(!body("\nfn desktop_files(").contains(".is_dir()") && !body("\nfn app_names(").contains(".exists()"));
        assert_eq!(code.matches("whole_file(").count(), 2, "a picture is read from somewhere but `picture`");
        let beside = std::env::current_exe().unwrap().ancestors().nth(2).unwrap().join("share").join(format!("trindle-icons-links-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&beside);
        std::fs::create_dir_all(&beside).unwrap();
        std::fs::write(beside.join("real.desktop"), "[Desktop Entry]\n").unwrap();
        std::os::unix::fs::symlink("real.desktop", beside.join("stays.desktop")).unwrap();
        std::os::unix::fs::symlink("/proc/version", beside.join("leaves.desktop")).unwrap();
        std::os::unix::fs::symlink("/proc/self", beside.join("leaves")).unwrap();
        let mut kept: Vec<String> = std::fs::read_dir(&beside).unwrap().flatten()
            .filter(|e| stays_here(e, false) || stays_here(e, true)).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        kept.sort();
        assert_eq!(kept, ["real.desktop", "stays.desktop"]);
        std::fs::remove_dir_all(&beside).unwrap();
    }

    fn app(key: &str, icon: &str) -> Launcher {
        Launcher { key: key.into(), icon: icon.into() }
    }

    #[test]
    fn an_app_with_no_picture_it_can_draw_gets_no_badge_and_an_old_one_is_taken_away() {
        let dir = std::env::current_exe().unwrap().ancestors().nth(2).unwrap().join("share").join(format!("trindle-icons-badges-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let out = dir.join("out");
        std::fs::create_dir_all(&out).unwrap();
        let png = |name: &str, colour: [u8; 4]| {
            let p = dir.join(name);
            image::RgbaImage::from_pixel(16, 16, image::Rgba(colour)).save(&p).unwrap();
            p
        };
        let good = png("good.png", [200, 10, 10, 255]);
        let clear = png("clear.png", [0, 0, 0, 0]);
        let white = png("white.png", [255, 255, 255, 255]);
        let mut big = std::fs::read(png("big.png", [200, 10, 10, 255])).unwrap();
        big.resize(5 << 20, 0);
        std::fs::write(dir.join("big.png"), big).unwrap();
        std::fs::write(dir.join("garbage.png"), "not a picture").unwrap();
        std::fs::write(dir.join("old.ico"), [0, 0, 1, 0, 1, 0, 16, 16, 0, 0, 1, 0, 32, 0, 0, 0, 0, 0, 22, 0, 0, 0]).unwrap();
        std::fs::write(dir.join("old.xpm"), "/* XPM */\nstatic char *x[] = {\"1 1 1 1\", \". c #ffffff\", \".\"};\n").unwrap();
        std::fs::write(dir.join("empty.svg"), "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\"/>").unwrap();
        let path = |n: &str| dir.join(n).to_string_lossy().into_owned();
        let apps = [app("good", &good.to_string_lossy()), app("clear", &clear.to_string_lossy()), app("white", &white.to_string_lossy()),
                    app("big", &path("big.png")), app("garbage", &path("garbage.png")), app("ico", &path("old.ico")), app("xpm", &path("old.xpm")),
                    app("emptysvg", &path("empty.svg")), app("gone", &path("gone.png")), app("none", ""), app("named", "no-such-icon-anywhere-xyz")];
        for old in ["trindle-app-none.svg", "no-such-icon-anywhere-xyz.svg"] {
            std::fs::write(out.join(old), format!("<svg>\n{MARK}\n<text x=\"24\" y=\"30\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"20\">N</text></svg>\n")).unwrap();
        }
        let todo = plan(&apps, &HashSet::new());
        draw_missing(&todo, &out, &[], Shape::Disc);
        let mut made: Vec<String> = std::fs::read_dir(&out).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        made.sort();
        assert_eq!(made, ["trindle-app-good.png"], "only an app whose picture draws something gets a badge; the rest are left to the generic icons");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn as_drawn(file: &Path) -> image::RgbaImage {
        let data = std::fs::read(file).unwrap();
        if file.extension().is_some_and(|e| e == "svg") {
            return trindle_toolkit::picture::svg(&data, 48).unwrap().to_rgba8();
        }
        image::load_from_memory(&data).unwrap().to_rgba8()
    }

    #[test]
    fn a_finished_badge_shows_the_apps_own_picture_whatever_kind_it_is() {
        let dir = std::env::current_exe().unwrap().ancestors().nth(2).unwrap().join("share").join(format!("trindle-icons-drawn-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let out = dir.join("out");
        std::fs::create_dir_all(&out).unwrap();
        for side in [16, 512] {
            image::RgbaImage::from_pixel(side, side, image::Rgba([200, 10, 10, 255])).save(dir.join(format!("p{side}.png"))).unwrap();
        }
        std::fs::write(dir.join("d.svg"), "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\"><rect width=\"16\" height=\"16\" fill=\"#c80a0a\"/></svg>").unwrap();
        let apps: Vec<Launcher> = ["p16.png", "p512.png", "d.svg"].iter().map(|n| app(n.split('.').next().unwrap(), &dir.join(n).to_string_lossy())).collect();
        let todo = plan(&apps, &HashSet::new());
        for shape in [Shape::Disc, Shape::Square] {
            draw_missing(&todo, &out, &[], shape);
            let files: Vec<PathBuf> = std::fs::read_dir(&out).unwrap().flatten().map(|e| e.path()).collect();
            assert_eq!(files.len(), 3, "one badge an app: {files:?}");
            for f in &files {
                let px = as_drawn(f);
                let at = |x: f32, y: f32| px.get_pixel((x / 48.0 * px.width() as f32) as u32, (y / 48.0 * px.height() as f32) as u32).0;
                let ([r, g, b, a], face) = (at(24.0, 23.0), at(24.0, 6.8));
                assert!(r > 180 && g < 40 && b < 40 && a > 250, "{} shows {:?} in its middle, not its own picture", f.display(), at(24.0, 23.0));
                assert!(face[..3].iter().all(|&c| c > 200) && face[3] > 250, "{} has no white face round the picture: {face:?}", f.display());
                assert!(at(1.0, 1.0)[3] < 20, "{} is not clear in its corner", f.display());
            }
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_older_hollow_badge_is_replaced_and_only_badges_made_here_are_taken_away() {
        let dir = std::env::current_exe().unwrap().ancestors().nth(2).unwrap().join("share").join(format!("trindle-icons-older-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let out = dir.join("out");
        std::fs::create_dir_all(&out).unwrap();
        image::RgbaImage::from_pixel(16, 16, image::Rgba([200, 10, 10, 255])).save(dir.join("a.png")).unwrap();
        let apps = [app("org.x.One", &dir.join("a.png").to_string_lossy()), app("two", &dir.join("a.png").to_string_lossy())];
        let names = || {
            let mut n: Vec<String> = std::fs::read_dir(&out).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
            n.sort();
            n
        };
        std::fs::write(out.join("trindle-app-org.x.One.svg"), drawing(Shape::Disc, "")).unwrap();
        std::fs::write(out.join("mine.png"), "a picture of the person's own").unwrap();
        let todo = plan(&apps, &HashSet::new());
        assert_eq!(draw_missing(&todo, &out, &[], Shape::Disc), 2);
        assert_eq!(names(), ["mine.png", "trindle-app-org.x.One.png", "trindle-app-two.png"]);
        assert_eq!(draw_missing(&todo, &out, &[], Shape::Disc), 0, "the same badge is not written again");
        assert_eq!(remove_gone(&plan(&apps[1..], &HashSet::new()), &out), 1);
        assert_eq!(names(), ["mine.png", "trindle-app-two.png"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn base64_matches_the_standard() {
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
    }

    #[test]
    fn only_the_apps_the_set_lacks_are_made() {
        let covered: HashSet<String> = ["firefox", "org.gnome.DiskUtility"].map(String::from).into();
        let apps = [app("firefox", "firefox"), app("org.example.Odd", "odd-app"),
                    app("appimage-thing", "/home/x/.appimage/thing.png"), app("bare", ""),
                    app("trindle-drives", "org.gnome.DiskUtility")];
        let todo: Vec<String> = plan(&apps, &covered).into_keys().collect();
        assert_eq!(todo, ["odd-app.svg", "trindle-app-appimage-thing.svg", "trindle-app-bare.svg"]);
    }

    #[test]
    fn a_set_is_read_from_its_app_folders_links_and_all() {
        let root = std::env::current_exe().unwrap().ancestors().nth(2).unwrap().join("share").join(format!("trindle-icons-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["48x48/apps", "48x48@2x/apps", "48x48/places"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::fs::write(root.join("index.theme"),
                       "[Icon Theme]\nName=T\nDirectories=48x48/apps,48x48@2x/apps,48x48/places\n").unwrap();
        std::fs::write(root.join("48x48/apps/firefox.svg"), "<svg/>").unwrap();
        std::fs::write(root.join("48x48@2x/apps/gimp.png"), "").unwrap();
        std::fs::write(root.join("48x48/places/folder.svg"), "<svg/>").unwrap();
        std::fs::write(root.join("48x48/apps/notes.txt"), "").unwrap();
        std::os::unix::fs::symlink("firefox.svg", root.join("48x48/apps/org.mozilla.firefox.svg")).unwrap();
        std::os::unix::fs::symlink("gone.svg", root.join("48x48/apps/broken.svg")).unwrap();
        let mut names: Vec<String> = app_names(&root).into_iter().collect();
        names.sort();
        assert_eq!(names, ["firefox", "gimp", "org.mozilla.firefox"]);
        std::fs::remove_dir_all(&root).unwrap();
        assert!(app_names(&root).is_empty());
    }

    #[test]
    fn squares_are_square_and_circles_round() {
        assert!(drawing(Shape::Square, "").contains("<rect x=\"5.25\""));
        assert!(!drawing(Shape::Square, "").contains("<circle"));
        assert!(drawing(Shape::Disc, "").contains("<circle"));
        assert_eq!(shape_of(SQUARES), Shape::Square);
        assert_eq!(shape_of(CIRCLES), Shape::Disc);
    }

    #[test]
    fn the_theme_falls_through_to_the_chosen_set_then_papirus() {
        assert!(index_for(CIRCLES).contains("\nInherits=Trindle-Circle,Papirus,hicolor\n"));
        assert!(index_for(SQUARES).contains("\nInherits=Trindle-Square,Papirus,hicolor\n"));
        assert!(is_a_set(CIRCLES) && is_a_set(SQUARES) && !is_a_set("Papirus") && !is_a_set("Numix-Circle"));
    }

    #[test]
    fn circles_are_the_default_everywhere() {
        assert_eq!(crate::common::files::default_setting("icon_source"), CIRCLES);
    }
}
