//! Files another program lets go on the Apps window, and which of them it takes.

use std::io::Read;
use std::path::{Path, PathBuf};

use crate::toolkit::dnd::Given;
use crate::toolkit::t;
use crate::toolkit::widget::Tone;
use super::{came_from, pages, Store};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Deb,
    AppImage,
    FlatpakRef,
}

const REF_MOST: u64 = 64 * 1024;

pub fn only() -> &'static str {
    t!("store-dropped-only")
}

fn ending(file: &Path, want: &str) -> bool {
    file.extension().is_some_and(|e| e.eq_ignore_ascii_case(want))
}

fn head(file: &Path, n: usize) -> Vec<u8> {
    let mut got = Vec::new();
    if let Ok(f) = std::fs::File::open(file) {
        let _ = f.take(n as u64).read_to_end(&mut got);
    }
    got
}

pub fn kind_of(file: &Path) -> Option<Kind> {
    let meta = std::fs::metadata(file).ok().filter(|m| m.is_file())?;
    if ending(file, "deb") {
        return Some(Kind::Deb);
    }
    if ending(file, "appimage") {
        return (!is_link(file) && head(file, 4).starts_with(b"\x7fELF")).then_some(Kind::AppImage);
    }
    if ending(file, "flatpakref") {
        return (meta.len() <= REF_MOST && reference(file).is_some()).then_some(Kind::FlatpakRef);
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Machine {
    Intel64,
    Arm64,
    Other,
}

pub fn here() -> Machine {
    match std::env::consts::ARCH {
        "x86_64" => Machine::Intel64,
        "aarch64" => Machine::Arm64,
        _ => Machine::Other,
    }
}

const ELF_HEAD: usize = 20;
const EM_386: u16 = 3;
const EM_ARM: u16 = 40;
const EM_X86_64: u16 = 62;
const EM_AARCH64: u16 = 183;

fn is_link(file: &Path) -> bool {
    std::fs::symlink_metadata(file).is_ok_and(|m| m.file_type().is_symlink())
}

fn open_failure(e: &std::io::Error) -> &'static str {
    match e.raw_os_error() {
        Some(libc::ELOOP) => t!("store-add-link"),
        Some(_) => t!("store-add-unreadable"),
        None => t!("store-add-not-appimage"),
    }
}

pub fn open_checked(file: &Path) -> Result<std::fs::File, &'static str> {
    let mut opened = crate::common::copies::open_plain(file).map_err(|e| open_failure(&e))?;
    let mut got = Vec::new();
    if (&mut opened).take(ELF_HEAD as u64).read_to_end(&mut got).is_err() {
        return Err(t!("store-add-unreadable"));
    }
    match refusal_in(&got, here()) {
        Some(why) => Err(why),
        None => Ok(opened),
    }
}

pub fn refusal(file: &Path) -> Option<&'static str> {
    open_checked(file).err()
}

pub fn refusal_in(head: &[u8], on: Machine) -> Option<&'static str> {
    let not = Some(t!("store-add-not-appimage"));
    if head.len() < ELF_HEAD || !head.starts_with(b"\x7fELF") || !matches!(head[4], 1 | 2) {
        return not;
    }
    let pair = [head[18], head[19]];
    let machine = match head[5] {
        1 => u16::from_le_bytes(pair),
        2 => u16::from_be_bytes(pair),
        _ => return not,
    };
    let same = match machine {
        EM_X86_64 => on == Machine::Intel64,
        EM_AARCH64 => on == Machine::Arm64,
        _ => false,
    };
    if same {
        return None;
    }
    Some(match machine {
        EM_X86_64 => t!("store-add-intel"),
        EM_AARCH64 | EM_ARM => t!("store-add-arm"),
        EM_386 => t!("store-add-32bit"),
        _ => t!("store-add-other-machine"),
    })
}

pub(super) fn refused(s: &mut Store, file: &Path) -> bool {
    let Some(why) = refusal(file) else { return false };
    s.top = Some((why.into(), Tone::Problem));
    true
}

pub fn taken(files: &[PathBuf], most: usize) -> Vec<(Kind, PathBuf)> {
    files.iter().filter_map(|f| kind_of(f).map(|k| (k, f.clone()))).take(most).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    pub name: String,
    pub host: String,
    pub url: String,
    pub branch: Option<String>,
    pub gpg_key: Option<String>,
    pub runtime_repo: Option<String>,
}

impl Reference {
    pub fn written(&self) -> String {
        let mut out = format!("[Flatpak Ref]\nName={}\nUrl={}\nIsRuntime=false\n", self.name, self.url);
        for (key, value) in [("Branch", &self.branch), ("GPGKey", &self.gpg_key), ("RuntimeRepo", &self.runtime_repo)] {
            if let Some(v) = value {
                out.push_str(&format!("{key}={v}\n"));
            }
        }
        out
    }
}

const KEY_MOST: usize = 16 * 1024;

pub fn reference(file: &Path) -> Option<Reference> {
    let text = String::from_utf8(head(file, REF_MOST as usize)).ok()?;
    parse(&text)
}

fn parse(text: &str) -> Option<Reference> {
    let mut lines = text.trim_start_matches('\u{feff}').lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    if lines.next()? != "[Flatpak Ref]" {
        return None;
    }
    let (mut name, mut url, mut runtime, mut branch, mut key, mut repo) = (None, None, false, None, None, None);
    for line in lines {
        if line.starts_with('[') {
            break;
        }
        let Some((k, value)) = line.split_once('=') else { continue };
        let value = Some(value.trim().to_string());
        match k.trim() {
            "Name" => name = value,
            "Url" => url = value,
            "Branch" => branch = value,
            "GPGKey" => key = value,
            "RuntimeRepo" => repo = value,
            "IsRuntime" => runtime = value.is_some_and(|v| v.eq_ignore_ascii_case("true")),
            _ => {}
        }
    }
    let name = name.filter(|n| plain(n) && n.starts_with(|c: char| c.is_ascii_alphanumeric()) && !crate::store::boxed::docs::is_ours(n))?;
    let branch = match branch {
        Some(b) if plain(&b) && b.len() <= 64 && b.starts_with(|c: char| c.is_ascii_alphanumeric()) => Some(b),
        Some(_) => return None,
        None => None,
    };
    let gpg_key = match key {
        Some(k) if !k.is_empty() && k.len() <= KEY_MOST && k.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=')) => Some(k),
        Some(_) => return None,
        None => None,
    };
    let runtime_repo = match repo {
        Some(r) if https_host(&r).is_some() => Some(r),
        Some(_) => return None,
        None => None,
    };
    let url = url?;
    let host = https_host(&url)?;
    (!runtime).then_some(Reference { name, host, url, branch, gpg_key, runtime_repo })
}

pub fn https_host(url: &str) -> Option<String> {
    if url.len() > 2048 || !url.chars().all(|c| c.is_ascii_graphic()) {
        return None;
    }
    let host = url.strip_prefix("https://")?.split(['/', '?', '#']).next()?;
    (!host.is_empty() && !host.contains('@')).then(|| host.to_string())
}

pub fn is_bundle(file: &Path) -> bool {
    ending(file, "flatpak") && std::fs::metadata(file).is_ok_and(|m| m.is_file())
}

fn plain(word: &str) -> bool {
    !word.is_empty() && word.len() <= 255 && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-')
}

pub fn install_argv(file: &Path) -> Vec<String> {
    let from = format!("--from={}", file.display());
    crate::common::gentle::argv(&["flatpak", "install", "--user", "--noninteractive", "-y", &from]).into_iter().map(String::from).collect()
}

const DROPPED_MOST: usize = 4;

impl Store {
    pub(super) fn dropped(&mut self, given: Given) {
        #[cfg(test)]
        if let Given::Files(files) = &given {
            GIVEN.with_borrow_mut(|g| g.extend(files.iter().cloned()));
        }
        let files = match given {
            Given::Files(files) => files,
            Given::Text(_) | Given::Typed(..) => return,
            Given::Nothing(why) => return self.top = Some((why.words().into(), Tone::Problem)),
        };
        let linked = files.iter().any(|f| ending(f, "appimage") && is_link(f));
        let files = taken(&files, DROPPED_MOST);
        if files.is_empty() {
            self.top = Some(if linked { (t!("store-add-link").into(), Tone::Problem) } else { (only().into(), Tone::Plain) });
            return;
        }
        self.top = None;
        for (kind, file) in files {
            if self.installs_full() {
                break;
            }
            arrived(self, kind, file);
        }
    }
}

fn arrived(s: &mut Store, kind: Kind, file: PathBuf) {
    match kind {
        Kind::Deb => pages::add_file::open_deb(s, file, crate::store::boxed::unboxed::Source::File),
        Kind::AppImage if refused(s, &file) => {}
        Kind::AppImage => pages::appimage_warning::before_arriving(s, move |s| pages::add_file::add_appimage_file(s, file, true, came_from::CameFrom::NotKnown)),
        Kind::FlatpakRef => pages::flatpak_page::offer_ref(s, file),
    }
}

pub(super) fn given_by_command(s: &mut Store, file: PathBuf) {
    if let Some(kind) = kind_of(&file) {
        arrived(s, kind, file);
    } else if is_bundle(&file) {
        pages::flatpak_page::offer_opened_bundle(s, file);
    } else if !(ending(&file, "appimage") && refused(s, &file)) {
        s.top = Some((only().into(), Tone::Plain));
    }
}

#[cfg(test)]
thread_local! {
    pub(crate) static GIVEN: std::cell::RefCell<Vec<PathBuf>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(test)]
pub(crate) fn elf_for(machine: u16) -> Vec<u8> {
    let mut head = b"\x7fELF\x02\x01\x01".to_vec();
    head.resize(18, 0);
    head.extend(machine.to_le_bytes());
    head.extend([1, 0, 0, 0]);
    head
}

#[cfg(test)]
pub(crate) fn elf_here() -> Vec<u8> {
    elf_for(if here() == Machine::Arm64 { EM_AARCH64 } else { EM_X86_64 })
}

#[cfg(test)]
mod window_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str, bytes: &[u8]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("trindle-dropped-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join(name);
        std::fs::write(&p, bytes).unwrap();
        p
    }

    #[test]
    fn a_reference_is_read_and_a_strangers_odd_one_is_turned_away() {
        let good = "[Flatpak Ref]\nName=org.example.App\nBranch=stable\nUrl=https://dl.example.com/repo/\n";
        assert_eq!(parse(good), Some(Reference { name: "org.example.App".into(), host: "dl.example.com".into(), url: "https://dl.example.com/repo/".into(), branch: Some("stable".into()), gpg_key: None, runtime_repo: None }));
        assert_eq!(parse("[Flatpak Ref]\nName=org.example.App\nUrl=https://x.example.com/\n").map(|r| r.branch), Some(None));
        assert!(parse("[Flatpak Ref]\nName=org.example.App\nBranch=--x\nUrl=https://x.example.com/\n").is_none(), "a branch that reads as an option");
        assert!(parse("[Flatpak Ref]\nName=org.example.App\nBranch=a b\nUrl=https://x.example.com/\n").is_none(), "an odd branch");
        assert!(parse("[Flatpak Ref]\nName=-org.example.App\nUrl=https://x.example.com/\n").is_none(), "a name that reads as an option");
        assert!(parse("[Flatpak Ref]\nName=org.example.App\nUrl=https://x.example.com/a b\n").is_none(), "a space in the address");
        assert!(parse(&format!("[Flatpak Ref]\nName=org.example.App\nUrl=https://x.example.com/{}\n", "a".repeat(3000))).is_none(), "an address too long");
        assert!(parse("[Flatpak Ref]\nName=org.example.App\nUrl=http://dl.example.com/\n").is_none(), "not https");
        assert!(parse("[Flatpak Ref]\nName=org.example.App\nUrl=https://x.example.com/\nIsRuntime=true\n").is_none(), "a runtime");
        assert!(parse("[Flatpak Ref]\nName=a b\nUrl=https://x.example.com/\n").is_none(), "an odd name");
        assert!(parse("[Flatpak Ref]\nName=org.example.App\n").is_none(), "no address");
        assert!(parse("[Flatpak Ref]\nName=org.trindle.box.probe_0a1b\nUrl=https://x.example.com/\n").is_none(), "a box's name at the portals");
        assert!(parse("[Flatpak Ref]\nName=org.example.App\nUrl=https://flathub.org@dl.example.com/x\n").is_none(), "a host that only reads as a familiar one");
        assert!(parse("[Desktop Entry]\nName=org.example.App\nUrl=https://x.example.com/\n").is_none(), "wrong group");
        assert!(parse("").is_none());
    }

    #[test]
    fn only_what_is_read_is_written_again_and_an_odd_key_or_second_source_is_turned_away() {
        let text = "[Flatpak Ref]\nName=org.example.App\nUrl=https://dl.example.com/repo/\nGPGKey=mQINBF+/x=\nRuntimeRepo=https://other.example.org/x.flatpakrepo\nSuggestRemoteName=flathub\nDeployCollectionID=x\n[Extra]\nUrl=https://evil.example.com/\n";
        let read = parse(text).unwrap();
        assert_eq!(read.gpg_key.as_deref(), Some("mQINBF+/x="), "kept, so the signature is still checked");
        assert_eq!(read.runtime_repo.as_deref(), Some("https://other.example.org/x.flatpakrepo"));
        let again = read.written();
        assert!(!again.contains("SuggestRemoteName") && !again.contains("DeployCollectionID") && !again.contains("evil"), "{again}");
        assert_eq!(parse(&again), Some(read), "the copy says what was shown and nothing else");
        for bad in ["GPGKey=a b", "GPGKey=", "RuntimeRepo=http://other.example.org/x", "RuntimeRepo=https://a@b.example.org/x", "RuntimeRepo=https://"] {
            assert!(parse(&format!("[Flatpak Ref]\nName=org.example.App\nUrl=https://dl.example.com/\n{bad}\n")).is_none(), "{bad}");
        }
    }

    #[test]
    fn a_name_alone_is_not_believed() {
        let elf = scratch("a.AppImage", &elf_here());
        let text = scratch("b.AppImage", b"#!/bin/sh\nrm -rf x\n");
        let good = scratch("c.flatpakref", b"[Flatpak Ref]\nName=org.example.App\nUrl=https://x.example.com/\n");
        let bad = scratch("d.flatpakref", b"echo hi");
        let big = scratch("e.flatpakref", &vec![b'#'; REF_MOST as usize + 1]);
        let deb = scratch("f.DEB", b"x");
        let other = scratch("g.txt", b"x");
        assert_eq!(kind_of(&elf), Some(Kind::AppImage));
        assert_eq!(kind_of(&text), None);
        assert_eq!(kind_of(&good), Some(Kind::FlatpakRef));
        assert_eq!(kind_of(&bad), None);
        assert_eq!(kind_of(&big), None);
        assert_eq!(kind_of(&deb), Some(Kind::Deb));
        assert_eq!(kind_of(&other), None);
        assert_eq!(kind_of(Path::new("/nonexistent/x.deb")), None);
        let all = [elf.clone(), text, good.clone(), bad, deb.clone(), other];
        assert_eq!(taken(&all, 2), vec![(Kind::AppImage, elf), (Kind::FlatpakRef, good)]);
        assert_eq!(taken(&all, 9).last().map(|t| t.1.clone()), Some(deb));
    }

    #[test]
    fn an_appimage_for_another_computer_is_refused_by_its_header() {
        let (intel, arm, old, arm32) = (elf_for(62), elf_for(183), elf_for(3), elf_for(40));
        assert_eq!(refusal_in(&intel, Machine::Intel64), None);
        assert_eq!(refusal_in(&arm, Machine::Intel64), Some(t!("store-add-arm")));
        assert_eq!(refusal_in(&arm32, Machine::Intel64), Some(t!("store-add-arm")));
        assert_eq!(refusal_in(&old, Machine::Intel64), Some(t!("store-add-32bit")));
        assert_eq!(refusal_in(&arm, Machine::Arm64), None);
        assert_eq!(refusal_in(&intel, Machine::Arm64), Some(t!("store-add-intel")));
        assert_eq!(refusal_in(&elf_for(8), Machine::Intel64), Some(t!("store-add-other-machine")));
        let mut big = arm.clone();
        big[5] = 2;
        big[18..20].copy_from_slice(&183u16.to_be_bytes());
        assert_eq!(refusal_in(&big, Machine::Intel64), Some(t!("store-add-arm")), "big-endian read as such");
        for odd in [&b"#!/bin/sh\nrm -rf x\n"[..], b"\x7fELF", b"", &intel[..19]] {
            assert_eq!(refusal_in(odd, Machine::Intel64), Some(t!("store-add-not-appimage")), "{odd:?}");
        }
        let mut bad_order = intel.clone();
        bad_order[5] = 9;
        assert_eq!(refusal_in(&bad_order, Machine::Intel64), Some(t!("store-add-not-appimage")));
        let mut long = arm.clone();
        long.extend(vec![0u8; 1 << 16]);
        let file = scratch("photocraft-aarch64.AppImage", &long);
        assert_eq!(refusal(&file).is_some(), here() != Machine::Arm64);
        assert_eq!(refusal(file.parent().unwrap()), Some(t!("store-add-not-appimage")));
        assert_eq!(refusal(Path::new("/nonexistent/x.AppImage")), Some(t!("store-add-unreadable")));
    }

    #[test]
    fn a_file_that_cannot_be_read_says_so_and_is_not_called_no_appimage() {
        use std::os::unix::fs::PermissionsExt;
        let file = scratch("locked.AppImage", &elf_here());
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o0)).unwrap();
        let denied = std::fs::File::open(&file).is_err();
        assert_eq!(refusal(&file), if denied { Some(t!("store-add-unreadable")) } else { None });
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(refusal(&file), None);
        for number in [libc::EACCES, libc::EPERM, libc::EIO, libc::ENOENT] {
            assert_eq!(open_failure(&std::io::Error::from_raw_os_error(number)), t!("store-add-unreadable"));
        }
        assert_eq!(open_failure(&std::io::Error::from_raw_os_error(libc::ELOOP)), t!("store-add-link"));
        assert_eq!(open_failure(&std::io::Error::other("it is not an ordinary file")), t!("store-add-not-appimage"));
        assert_ne!(t!("store-add-unreadable"), t!("store-add-not-appimage"));
        assert_eq!(t!("store-add-unreadable"), "Can't read the file.", "one neutral line for every read failure, with no advice");
        assert_eq!(refusal(Path::new("/nonexistent/x.AppImage")), Some(t!("store-add-unreadable")));
    }

    #[test]
    fn a_link_to_an_appimage_is_refused_whatever_it_reaches() {
        let real = scratch("linked-target.AppImage", &elf_here());
        let link = real.with_file_name("linked.AppImage");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&real, &link).unwrap();
        assert_eq!(kind_of(&real), Some(Kind::AppImage), "the file itself is still taken");
        assert_eq!(kind_of(&link), None, "a link is not taken from a drop");
        assert_eq!(refusal(&link), Some(t!("store-add-link")), "a link is refused even when it reaches a good AppImage, with its own reason");
        let events = crate::toolkit::event::Loop::new();
        let mut s = Store::new(&events, events.post(|_: crate::store::Do| {}), None);
        s.dropped(Given::Files(vec![link.clone()]));
        assert_eq!(s.top, Some((t!("store-add-link").into(), Tone::Problem)), "one red line says why");
        assert!(!pages::appimage_warning::showing(&s));
        assert_eq!(refusal(&real), None);
    }

    #[test]
    fn a_wrong_computer_appimage_gives_a_red_line_and_no_install_card() {
        let events = crate::toolkit::event::Loop::new();
        let mut s = Store::new(&events, events.post(|_: crate::store::Do| {}), None);
        let wrong = if here() == Machine::Arm64 { elf_for(EM_X86_64) } else { elf_for(EM_AARCH64) };
        let file = scratch("wrong-computer.AppImage", &wrong);
        let why = refusal(&file).expect("refused");
        s.dropped(Given::Files(vec![file.clone()]));
        assert_eq!(s.top, Some((why.into(), Tone::Problem)));
        assert!(!pages::appimage_warning::showing(&s), "no card, so nothing to press to install");
        s.top = None;
        s.apply(super::super::opts::Opts { appimage: Some(file.clone()), ..Default::default() });
        assert_eq!(s.top, Some((why.into(), Tone::Problem)));
        assert!(!pages::appimage_warning::showing(&s));
        s.top = None;
        s.owned.adding = None;
        pages::add_file::add_appimage_file(&mut s, file, false, came_from::CameFrom::NotKnown);
        assert_eq!(s.owned.adding, Some((why.into(), Tone::Problem)));
        assert_eq!(s.working, 0, "nothing was started");
        let good = scratch("this-computer.AppImage", &elf_here());
        s.dropped(Given::Files(vec![good]));
        assert!(pages::appimage_warning::showing(&s) && s.top.is_none(), "one for this computer asks as before");
    }

    #[test]
    fn the_path_is_never_read_as_an_option() {
        let argv = install_argv(Path::new("/tmp/--user.flatpakref"));
        assert_eq!(argv.last().unwrap(), "--from=/tmp/--user.flatpakref");
        assert_eq!(argv.iter().filter(|a| a.starts_with("--from")).count(), 1);
    }
}
