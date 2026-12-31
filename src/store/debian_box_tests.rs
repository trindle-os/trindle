//! Tests.

use super::*;
use std::cell::{Cell, RefCell};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("trindle-debian-box-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

const SIZE: u64 = 5;

struct Fake {
    offer: Offer,
    boxed: bool,
    candidate: Option<Candidate>,
    room: Cell<Option<u64>>,
    fetch: Box<dyn Fn(&Path) -> Result<(), Fetched>>,
    control: String,
    put: Result<(), String>,
    log: RefCell<Vec<String>>,
}

fn good_file(folder: &Path) -> Result<(), Fetched> {
    std::fs::write(folder.join("gimp_1.0_amd64.deb"), b"12345").unwrap();
    Ok(())
}

impl Fake {
    fn new() -> Fake {
        Fake {
            offer: Offer::Yes, boxed: false, candidate: Some(Candidate { version: "1.0".into(), size: SIZE }), room: Cell::new(None),
            fetch: Box::new(good_file), control: "Package: gimp\nVersion: 1.0\nArchitecture: amd64\n".into(), put: Ok(()), log: RefCell::new(Vec::new()),
        }
    }

    fn ran(&self) -> Vec<String> {
        self.log.borrow().clone()
    }
}

impl World for Fake {
    fn offer(&self, package: &str) -> Offer {
        self.log.borrow_mut().push(format!("offer {package}"));
        self.offer
    }
    fn boxed(&self, _: &str) -> bool {
        self.boxed
    }
    fn candidate(&self, _: &str) -> Option<Candidate> {
        self.candidate.clone()
    }
    fn room(&self, _: &Path) -> Option<u64> {
        self.room.get()
    }
    fn fetch(&self, package: &str, into: &Path) -> Result<(), Fetched> {
        self.log.borrow_mut().push(format!("fetch {package}"));
        (self.fetch)(into)
    }
    fn control(&self, _: &Path) -> String {
        self.control.clone()
    }
    fn put_in(&self, deb: &Path) -> Result<Installed, String> {
        let there = deb.is_file() && deb.starts_with(std::env::temp_dir());
        self.log.borrow_mut().push(format!("put_in {} {there}", deb.file_name().unwrap().to_string_lossy()));
        self.put.clone().map(|()| Installed { name: "gimp".into(), missing: Vec::new(), left: Vec::new(), ask: false })
    }
}

fn try_it(world: &Fake, name: &str) -> (Result<Option<Installed>, Not>, PathBuf) {
    let at = scratch(name).join("debs").join(FETCHING);
    (install_with(world, "gimp", "GIMP", false, &at), at)
}

fn gone(at: &Path) {
    assert!(!at.exists(), "the download folder is still there");
}

fn said(r: Result<Option<Installed>, Not>) -> Not {
    r.map(|_| ()).expect_err("it should have been refused")
}

#[test]
fn a_library_name_is_refused_before_anything_is_reached() {
    for name in ["libgtk-3-0", "libssl3", "libc6"] {
        let mut w = Fake::new();
        w.offer = Offer::No;
        let at = scratch("library").join("debs").join(FETCHING);
        let not = said(install_with(&w, name, "Library", false, &at));
        assert_eq!(not.words, t!("store-debian-not-listed"));
        assert_eq!(w.ran(), [format!("offer {name}")], "nothing but the lists were asked");
        assert!(!at.exists() && !at.parent().unwrap().exists(), "no folder was made");
    }
    let w = Fake::new();
    for bad in ["-rf", "gimp-", "a b", "", "../x", "Gimp"] {
        let at = scratch("bad").join(FETCHING);
        assert_eq!(said(install_with(&w, bad, "Bad", false, &at)).words, t!("store-debian-not-listed"), "{bad}");
    }
    assert!(w.ran().is_empty(), "a name apt could mistake for an option is never looked up: {:?}", w.ran());
}

#[test]
fn lists_that_are_not_on_the_computer_are_said() {
    let mut w = Fake::new();
    w.offer = Offer::NoLists;
    let (r, at) = try_it(&w, "no-lists");
    assert_eq!(said(r).words, t!("store-debian-no-lists"));
    assert_eq!(w.ran(), ["offer gimp"]);
    gone(&at);
}

#[test]
fn a_name_the_lists_offer_that_apt_does_not_know_is_not_installed() {
    let mut w = Fake::new();
    w.candidate = None;
    let (r, at) = try_it(&w, "no-candidate");
    assert_eq!(said(r).words, t!("store-debian-not-listed"));
    assert!(!w.ran().iter().any(|l| l.starts_with("fetch")));
    gone(&at);
}

#[test]
fn an_app_already_boxed_is_left_alone() {
    let mut w = Fake::new();
    w.boxed = true;
    let (r, at) = try_it(&w, "already");
    assert!(matches!(r, Ok(None)));
    assert_eq!(w.ran(), ["offer gimp"]);
    gone(&at);
}

#[test]
fn a_large_download_is_said_before_it_starts_and_goes_on_when_asked_for_again() {
    let mut w = Fake::new();
    w.candidate = Some(Candidate { version: "1.0".into(), size: LARGE + 1 });
    let (r, at) = try_it(&w, "too-big");
    let why = said(r);
    assert!(why.large);
    assert_eq!(why.words, t!("store-debian-large", name = "GIMP", size = super::super::github::size_text(LARGE + 1)));
    assert!(!w.ran().iter().any(|l| l.starts_with("fetch")));
    gone(&at);
    w.fetch = Box::new(|_| Err(Fetched::Failed));
    let again = said(install_with(&w, "gimp", "GIMP", true, &at));
    assert!(!again.large && w.ran().iter().any(|l| l.starts_with("fetch")), "{again:?}");
    let mut w = Fake::new();
    w.candidate = Some(Candidate { version: "1.0".into(), size: LARGE });
    w.fetch = Box::new(|_| Err(Fetched::Failed));
    assert_eq!(said(try_it(&w, "just-fits").0).words, t!("store-debian-not-fetched", name = "GIMP"), "one of just that size is not large");
}

#[test]
fn a_full_disk_is_said_before_and_during() {
    let w = Fake::new();
    w.room.set(Some(ROOM_FLOOR));
    let (r, at) = try_it(&w, "no-room");
    assert_eq!(said(r).words, t!("store-debian-disk-full", name = "GIMP"));
    assert!(!w.ran().iter().any(|l| l.starts_with("fetch")), "{:?}", w.ran());
    gone(&at);
    let mut w = Fake::new();
    w.room.set(Some(ROOM_FLOOR + SIZE * ROOM_PER_BYTE));
    w.fetch = Box::new(|_| Err(Fetched::Failed));
    assert_eq!(said(try_it(&w, "room-left").0).words, t!("store-debian-not-fetched", name = "GIMP"));
    let mut w = Fake::new();
    w.put = Err("write failed".into());
    w.room.set(Some(FULL_BELOW - 1));
    assert_eq!(said(try_it(&w, "box-fills").0).words, t!("store-debian-disk-full", name = "GIMP"), "the box could not be written");
    let mut w = Fake::new();
    w.put = Err("write failed".into());
    assert_eq!(said(try_it(&w, "box-fails").0).words, "write failed");
}

#[test]
fn no_internet_is_said_in_its_own_words() {
    let mut w = Fake::new();
    w.fetch = Box::new(|_| Err(Fetched::Offline));
    let (r, at) = try_it(&w, "offline");
    let not = said(r);
    assert_eq!((not.words.as_str(), not.page), (t!("store-debian-offline"), help::OFFLINE));
    gone(&at);
    assert!(offline_in("Err:1 http://deb.debian.org/debian trixie/main amd64 gimp\n  Could not resolve 'deb.debian.org'"));
    assert!(offline_in("W: Temporary failure resolving 'deb.debian.org'"));
    assert!(offline_in("Could not connect to 127.0.0.1:9 (127.0.0.1). - connect (111: Connection refused)"));
    assert!(!offline_in("E: Unable to locate package gimp\nE: Failed to fetch: 404  Not Found"));
    assert!(!offline_in(""));
}

#[test]
fn a_failed_download_is_said_and_leaves_nothing() {
    let mut w = Fake::new();
    w.fetch = Box::new(|folder| {
        std::fs::write(folder.join("gimp_1.0_amd64.deb"), b"12").unwrap();
        Err(Fetched::Failed)
    });
    let (r, at) = try_it(&w, "failed");
    assert_eq!(said(r).words, t!("store-debian-not-fetched", name = "GIMP"));
    assert!(!w.ran().iter().any(|l| l.starts_with("put_in")));
    gone(&at);
}

#[test]
fn a_file_that_is_not_the_one_asked_for_is_never_put_in() {
    let cases: Vec<(&str, Box<dyn Fn(&Path) -> Result<(), Fetched>>, String)> = vec![
        ("short", Box::new(|f| { std::fs::write(f.join("gimp.deb"), b"123").unwrap(); Ok(()) }), t!("store-debian-cut-short", name = "GIMP")),
        ("long", Box::new(|f| { std::fs::write(f.join("gimp.deb"), b"123456").unwrap(); Ok(()) }), t!("store-debian-cut-short", name = "GIMP")),
        ("none", Box::new(|_| Ok(())), t!("store-debian-not-fetched", name = "GIMP")),
        ("two", Box::new(|f| { std::fs::write(f.join("a.deb"), b"12345").unwrap(); std::fs::write(f.join("b.deb"), b"12345").unwrap(); Ok(()) }), t!("store-debian-not-fetched", name = "GIMP")),
        ("other-name", Box::new(|f| { std::fs::write(f.join("gimp.txt"), b"12345").unwrap(); Ok(()) }), t!("store-debian-not-fetched", name = "GIMP")),
        ("link", Box::new(|f| {
            let real = f.parent().unwrap().join("outside.deb");
            std::fs::write(&real, b"12345").unwrap();
            std::os::unix::fs::symlink(&real, f.join("gimp.deb")).unwrap();
            Ok(())
        }), t!("store-debian-not-fetched", name = "GIMP")),
        ("folder", Box::new(|f| { std::fs::create_dir(f.join("gimp.deb")).unwrap(); Ok(()) }), t!("store-debian-not-fetched", name = "GIMP")),
    ];
    for (name, fetch, words) in cases {
        let mut w = Fake::new();
        w.fetch = fetch;
        let (r, at) = try_it(&w, name);
        assert_eq!(said(r).words, words, "{name}");
        assert!(!w.ran().iter().any(|l| l.starts_with("put_in")), "{name}: {:?}", w.ran());
        gone(&at);
    }
    for (name, control) in [("another-package", "Package: htop\nVersion: 1.0\n"), ("another-version", "Package: gimp\nVersion: 2.0\n"), ("no-control", "")] {
        let mut w = Fake::new();
        w.control = control.into();
        let (r, at) = try_it(&w, name);
        assert_eq!(said(r).words, t!("store-debian-wrong-file", name = "GIMP"), "{name}");
        assert!(!w.ran().iter().any(|l| l.starts_with("put_in")), "{name}");
        gone(&at);
    }
}

#[test]
fn a_good_download_ends_in_the_boxed_install_and_the_folder_goes() {
    let w = Fake::new();
    let (r, at) = try_it(&w, "good");
    assert_eq!(r.unwrap().map(|i| i.name), Some("gimp".to_string()));
    assert_eq!(w.ran(), ["offer gimp", "fetch gimp", "put_in gimp_1.0_amd64.deb true"]);
    gone(&at);
}

#[test]
fn what_the_box_refuses_is_said_as_the_box_says_it() {
    let mut w = Fake::new();
    w.put = Err(t!("store-boxed-driver", name = "gimp").to_string());
    let (r, at) = try_it(&w, "refused");
    let not = said(r);
    assert_eq!((not.words.as_str(), not.page), (t!("store-boxed-driver", name = "gimp").as_str(), help::DEB));
    gone(&at);
}

#[test]
fn a_leftover_folder_or_link_is_cleared_and_never_followed() {
    let base = scratch("leftover");
    let at = base.join("debs").join(FETCHING);
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("old.deb"), b"old").unwrap();
    let r = install_with(&Fake::new(), "gimp", "GIMP", false, &at);
    assert!(r.is_ok());
    gone(&at);
    let elsewhere = base.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::write(elsewhere.join("keep.txt"), b"mine").unwrap();
    std::os::unix::fs::symlink(&elsewhere, &at).unwrap();
    let mut w = Fake::new();
    w.fetch = Box::new(|folder| {
        assert!(!folder.is_symlink(), "the download went through a link");
        good_file(folder)
    });
    assert!(install_with(&w, "gimp", "GIMP", false, &at).is_ok());
    assert_eq!(std::fs::read(elsewhere.join("keep.txt")).unwrap(), b"mine");
    assert!(elsewhere.join("keep.txt").exists() && std::fs::read_dir(&elsewhere).unwrap().count() == 1, "nothing went in or out of the link's target");
    gone(&at);
}

#[test]
fn the_download_folder_is_private() {
    use std::os::unix::fs::PermissionsExt;
    let at = scratch("private").join("debs").join(FETCHING);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    let work = Work::make(&at).unwrap();
    assert_eq!(std::fs::metadata(&work.0).unwrap().permissions().mode() & 0o777, 0o700);
    drop(work);
    gone(&at);
}

#[test]
fn a_debian_app_never_reaches_the_root_helper() {
    let code = crate::common::source::code(include_str!("debian_box.rs"));
    for root in ["admin_watching", "pkexec", "trindle-admin", "admin_helper", "\"install\"", "\"dpkg\"", "dpkg-deb", "sudo"] {
        assert!(!code.contains(root), "debian_box.rs reaches for {root}");
    }
    assert!(code.contains("boxed::install::install(deb"), "it ends in the boxed install");
    let tile = crate::common::source::code(include_str!("debian.rs"));
    let install = tile.split_once("pub(crate) fn install(").unwrap().1.split_once("\n}\n").unwrap().0;
    assert!(install.contains("debian_box::install(") && !install.contains("admin_watching") && !install.contains("run(s"), "the button's install does not go by the helper");
    let boxed_remove = tile.split_once("pub(crate) fn remove_boxed(").unwrap().1.split_once("\n}\n").unwrap().0;
    assert!(boxed_remove.contains("boxed::install::remove") && !boxed_remove.contains("admin_watching") && !boxed_remove.contains("run(s"));
}

#[test]
fn a_real_package_goes_into_a_box_and_comes_out_again() {
    use crate::common::scratch_home::{files_under, inside, rerun};
    let Some(home) = inside() else { return rerun(module_path!(), "a_real_package_goes_into_a_box_and_comes_out_again") };
    struct Chain(PathBuf);
    impl World for Chain {
        fn offer(&self, _: &str) -> Offer { Offer::Yes }
        fn boxed(&self, p: &str) -> bool { Real.boxed(p) }
        fn candidate(&self, _: &str) -> Option<Candidate> {
            Some(Candidate { version: "1.0".into(), size: std::fs::metadata(self.0.join("trindle-e2e-notepad.deb")).unwrap().len() })
        }
        fn room(&self, _: &Path) -> Option<u64> { None }
        fn fetch(&self, _: &str, into: &Path) -> Result<(), Fetched> {
            std::fs::copy(self.0.join("trindle-e2e-notepad.deb"), into.join("trindle-e2e-notepad_1.0_all.deb")).map(|_| ()).map_err(|_| Fetched::Failed)
        }
        fn control(&self, deb: &Path) -> String { Real.control(deb) }
        fn put_in(&self, deb: &Path) -> Result<Installed, String> { Real.put_in(deb) }
    }
    let debs = home.join("debs");
    std::fs::create_dir_all(&debs).unwrap();
    let desktop = "[Desktop Entry]\nName=Notepad\nExec=trindle-e2e-notepad %U\nType=Application\nCategories=Utility;\n";
    crate::store::boxed::e2e_tests::make_deb(&debs, "trindle-e2e-notepad", "", &[
        ("usr/bin/trindle-e2e-notepad", "#!/bin/sh\necho hi\n", 0o755),
        ("usr/share/applications/trindle-e2e-notepad.desktop", desktop, 0o644),
    ]);
    let at = boxed::folders().join(FETCHING);
    let done = install_with(&Chain(debs.clone()), "trindle-e2e-notepad", "Notepad", false, &at).unwrap().expect("it was put in");
    assert_eq!((done.name.as_str(), done.missing.len()), ("trindle-e2e-notepad", 0));
    gone(&at);
    assert_eq!(boxed::version("trindle-e2e-notepad").as_deref(), Some("1.0"));
    assert!(boxed::folder("trindle-e2e-notepad").join("files/usr/bin/trindle-e2e-notepad").is_file());
    assert_eq!(boxed::launchers::launchers_of("trindle-e2e-notepad").len(), 1);
    let added = boxed::added::added();
    assert_eq!(added.iter().map(|p| p.package.as_str()).collect::<Vec<_>>(), ["trindle-e2e-notepad"], "it shows in Installed");
    assert!(install_with(&Chain(debs.clone()), "trindle-e2e-notepad", "Notepad", false, &at).unwrap().is_none(), "a second time is left alone");
    boxed::install::remove("trindle-e2e-notepad").unwrap();
    assert!(boxed::installed().is_empty() && boxed::launchers::launchers_of("trindle-e2e-notepad").is_empty());
    let mut left = files_under(&home);
    left.retain(|f| !f.starts_with(&debs) && f.file_name().is_none_or(|n| n != boxed::opened::WORD));
    assert!(left.is_empty(), "nothing left behind: {left:?}");
}
