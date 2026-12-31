//! What a box may do with the microphone.

use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::Arc;

use crate::store::pulse_guard::{self, Key, Mic};
use crate::store::{loose, mic_ask};
use super::unboxed;

pub const MICROPHONE: &str = "microphone";
const SOUND: &str = "sound";

fn package_of(at: &Path) -> Option<String> {
    let name = at.file_name()?.to_str()?;
    let own = at.parent()? == loose::root();
    Some(if own { name.to_string() } else { format!("deb-{name}") })
}

fn tie(at: &Path) -> Option<String> {
    if at.parent()? != loose::root() {
        return unboxed::package_tie(at);
    }
    let from = std::fs::read_to_string(at.join("from")).ok()?;
    let file = std::fs::canonicalize(from.trim_end_matches('\n')).ok()?;
    let held = super::opened::held(&file, std::fs::Metadata::is_file)?;
    unboxed::image_tie(&held.into())
}

pub fn key(at: &Path) -> Option<Key> {
    Some(Key { package: package_of(at)?, source: tie(at)? })
}

pub fn kept(at: &Path) -> bool {
    package_of(at).is_some_and(|p| pulse_guard::given(&p) || pulse_guard::may_now(&p))
}

pub fn is_on(at: &Path) -> bool {
    let Some(package) = package_of(at) else { return false };
    pulse_guard::may_now(&package) || kept(at) && key(at).is_some_and(|k| pulse_guard::is_on(&k))
}

pub fn settled(at: &Path) -> Option<bool> {
    if is_on(at) {
        return Some(true);
    }
    let never = pulse_guard::answered(&package_of(at)?) && pulse_guard::is_never(&key(at)?);
    never.then_some(false)
}

pub fn turn(at: &Path, on: bool) -> std::io::Result<()> {
    let unknown = || std::io::Error::from(std::io::ErrorKind::NotFound);
    if !on {
        return pulse_guard::switch_off(&package_of(at).ok_or_else(unknown)?);
    }
    pulse_guard::switch_on(&key(at).ok_or_else(unknown)?)
}

pub fn forget(package: &str) {
    if let Err(e) = pulse_guard::forget(package) {
        eprintln!("trindle-boxed: {package}: the answer about the microphone could not be forgotten: {e}");
    }
}

pub fn before(mut kept: Vec<String>) -> Vec<String> {
    let had = kept.len();
    kept.retain(|k| k != MICROPHONE);
    if kept.len() != had && !kept.iter().any(|k| k == SOUND) {
        kept.push(SOUND.to_string());
    }
    kept
}

pub struct Running {
    file: File,
    stood: Stood,
}

#[derive(Clone, Copy, PartialEq)]
struct Stood {
    place: (u64, u64),
    size: u64,
    changed: (i64, i64),
}

impl Stood {
    fn of(of: &std::fs::Metadata) -> Stood {
        Stood { place: (of.dev(), of.ino()), size: of.len(), changed: (of.ctime(), of.ctime_nsec()) }
    }
}

const KEEPS_CHANGE_TIME: [i64; 5] = [0xEF53, 0x9123_683E, 0x5846_5342, 0xF2F5_2010, 0x0102_1994];
const F_SETSIG: libc::c_int = 10;

fn keeps_change_time(file: &File) -> bool {
    // SAFETY: statfs is plain numbers, filled by fstatfs for a descriptor held open here.
    unsafe {
        let mut on: libc::statfs = std::mem::zeroed();
        libc::fstatfs(file.as_raw_fd(), &mut on) == 0 && KEEPS_CHANGE_TIME.contains(&on.f_type)
    }
}

fn still(file: &File) -> Option<Stood> {
    if !keeps_change_time(file) {
        return None;
    }
    let of = file.metadata().ok()?;
    if of.uid() == 0 && of.mode() & 0o022 == 0 {
        return Some(Stood::of(&of));
    }
    let fd = file.as_raw_fd();
    // SAFETY: these change only the lease on, and the signal of, a descriptor held open here. A broken lease is told
    // with SIGIO, which ends a program; SIGURG is ignored.
    unsafe {
        if libc::fcntl(fd, F_SETSIG, libc::SIGURG) != 0 || libc::fcntl(fd, libc::F_SETLEASE, libc::F_RDLCK) != 0 {
            return None;
        }
    }
    let stood = file.metadata().ok().map(|of| Stood::of(&of));
    // SAFETY: as above.
    unsafe { libc::fcntl(fd, libc::F_SETLEASE, libc::F_UNLCK) };
    stood
}

impl Running {
    pub fn of(held: &impl AsRawFd) -> Option<Running> {
        let file = File::open(format!("/proc/self/fd/{}", held.as_raw_fd())).ok()?;
        let stood = still(&file)?;
        Some(Running { file, stood })
    }

    fn tie(&self) -> Option<String> {
        let stands = || self.file.metadata().is_ok_and(|of| Stood::of(&of) == self.stood);
        stands().then(|| unboxed::image_tie(&self.file)).flatten().filter(|_| stands())
    }
}

pub struct Asks {
    at: std::path::PathBuf,
    name: String,
    icons: Vec<String>,
    running: Option<Arc<Running>>,
}

impl Asks {
    pub fn of(at: &Path, app_id: &str, running: Option<Running>) -> Asks {
        let (name, icons) = super::opening::face_at(at, app_id);
        Asks { at: at.to_path_buf(), name, icons, running: running.map(Arc::new) }
    }

    fn key(&self) -> Option<Key> {
        if self.at.parent()? != loose::root() {
            return key(&self.at);
        }
        Some(Key { package: package_of(&self.at)?, source: self.running.as_ref()?.tie()? })
    }

    pub fn mic(&self) -> Mic {
        let asks = Asks { at: self.at.clone(), name: String::new(), icons: Vec::new(), running: self.running.clone() };
        Mic::new(package_of(&self.at).unwrap_or_default(), Arc::new(move || asks.key()), self.name.clone(), self.icons.clone(), Box::new(mic_ask::ask))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(all: &[&str]) -> Vec<String> {
        all.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_microphone_allowed_before_the_question_leaves_only_sound() {
        assert_eq!(before(v(&["network", "microphone"])), ["network", "sound"]);
        assert_eq!(before(v(&["sound", "microphone", "files"])), ["sound", "files"]);
        assert_eq!(before(v(&["files"])), ["files"]);
    }

    #[test]
    fn the_answer_is_tied_to_the_program_that_was_started() {
        let dir = std::env::temp_dir().join(format!("tmic-running-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("p.AppImage");
        let held = || std::fs::File::open(&file).unwrap();
        let genuine = {
            std::fs::write(&file, "genuine").unwrap();
            unboxed::image_tie(&held()).unwrap()
        };
        assert_eq!(Running::of(&held()).unwrap().tie(), Some(genuine.clone()), "an unchanged file has its own sum");
        std::fs::write(&file, "something else").unwrap();
        let written_back = Running::of(&held()).unwrap();
        std::fs::write(&file, "genuine").unwrap();
        assert_eq!(written_back.tie(), None, "the genuine bytes were written back over what runs");
        std::fs::write(&file, "something else").unwrap();
        let moved_over = Running::of(&held()).unwrap();
        std::fs::write(dir.join("new"), "genuine").unwrap();
        std::fs::rename(dir.join("new"), &file).unwrap();
        assert_ne!(moved_over.tie(), Some(genuine.clone()), "another file was put where it was");

        let writer = std::fs::OpenOptions::new().read(true).write(true).open(&file).unwrap();
        assert_eq!(Running::of(&held()).and_then(|r| r.tie()), None, "it is open for writing");
        // SAFETY: a shared mapping of the file's first bytes, unmapped below and never read or written.
        let map = unsafe { libc::mmap(std::ptr::null_mut(), 4, libc::PROT_WRITE, libc::MAP_SHARED, writer.as_raw_fd(), 0) };
        assert_ne!(map, libc::MAP_FAILED);
        drop(writer);
        assert_eq!(Running::of(&held()).and_then(|r| r.tie()), None, "it is still mapped for writing");
        // SAFETY: the mapping made above, of that length.
        unsafe { libc::munmap(map, 4) };
        assert_eq!(Running::of(&held()).unwrap().tie(), Some(genuine));

        let system = std::fs::File::open("/usr/bin/true").unwrap();
        assert_eq!(Running::of(&system).unwrap().tie(), unboxed::image_tie(&system));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_box_of_a_loose_program_is_never_tied_to_the_file_on_the_disk() {
        let at = loose::root().join("appimage-probe-running");
        std::fs::create_dir_all(&at).unwrap();
        let file = at.join("p.AppImage");
        std::fs::write(&file, "genuine").unwrap();
        std::fs::write(at.join("from"), format!("{}\n", file.display())).unwrap();
        let other = at.join("running");
        std::fs::write(&other, "what really runs").unwrap();
        let held = std::fs::File::open(&other).unwrap();
        let asks = |running| Asks { at: at.clone(), name: String::new(), icons: Vec::new(), running };
        let key_of_running = asks(Running::of(&held).map(Arc::new)).key().unwrap();
        assert_eq!(Some(key_of_running.source), unboxed::image_tie(&held));
        assert_eq!(key_of_running.package, "appimage-probe-running");
        assert_eq!(asks(None).key(), None);
        std::fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn what_is_off_or_never_shows_off_at_the_first_look() {
        let image = loose::root().join("appimage-probe-off");
        std::fs::create_dir_all(&image).unwrap();
        let file = image.join("Probe.AppImage");
        std::fs::write(&file, "one").unwrap();
        std::fs::write(image.join("from"), format!("{}\n", file.display())).unwrap();
        let shown = || super::super::allowed_as_kept(&image).iter().any(|k| k == MICROPHONE);
        turn(&image, true).unwrap();
        assert!(shown());
        turn(&image, false).unwrap();
        assert!(!shown(), "off shows on");
        forget("appimage-probe-off");
        pulse_guard::set(&pulse_guard::answers_file(), &key(&image).unwrap(), pulse_guard::Standing::Never).unwrap();
        assert!(!shown(), "never shows on");
        forget("appimage-probe-off");
        assert!(!pulse_guard::answered("appimage-probe-off"), "a line was left");
        std::fs::remove_dir_all(&image).unwrap();
    }

    #[test]
    fn an_answer_is_tied_to_the_kind_the_name_and_the_source() {
        let image = loose::root().join("appimage-probe-tie");
        assert_eq!(package_of(&image).as_deref(), Some("appimage-probe-tie"));
        assert_eq!(package_of(&super::super::folder("appimage-probe-tie")).as_deref(), Some("deb-appimage-probe-tie"));
        std::fs::create_dir_all(&image).unwrap();
        let file = image.join("Probe.AppImage");
        std::fs::write(image.join("from"), format!("{}\n", file.display())).unwrap();
        assert!(key(&image).is_none(), "a file that is gone has a key");
        std::fs::write(&file, "one").unwrap();
        turn(&image, true).unwrap();
        assert!(is_on(&image));
        std::fs::write(&file, "two").unwrap();
        assert!(!is_on(&image), "another file took over the answer");
        std::fs::write(&file, "one").unwrap();
        turn(&image, false).unwrap();
        assert!(!is_on(&image));
        turn(&image, true).unwrap();
        std::fs::remove_file(&file).unwrap();
        turn(&image, false).expect("a program whose file is gone cannot be switched off");
        std::fs::write(&file, "one").unwrap();
        assert!(!is_on(&image));
        turn(&image, true).unwrap();
        forget("appimage-probe-tie");
        assert!(!pulse_guard::answered("appimage-probe-tie") && !is_on(&image));
        std::fs::remove_dir_all(&image).unwrap();
    }
}
