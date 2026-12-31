use super::*;
use std::os::unix::fs::PermissionsExt;

fn data(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("trindle-unboxed-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn off(data: &Path, kind: Kind, id: &str, tie: Option<&str>) -> bool {
    off_in(data, kind, id, || tie.map(String::from))
}

#[test]
fn an_answer_is_for_one_program_and_its_source_only() {
    let d = data("answer");
    assert!(!off(&d, Kind::Deb, "editor", Some("debian editor")), "on until the person says otherwise");
    keep_in(&d, Kind::Deb, "editor", "debian editor", true).unwrap();
    assert!(off(&d, Kind::Deb, "editor", Some("debian editor")));
    for other in [Some("github john/editor editor"), Some("file editor x"), Some(""), None] {
        assert!(!off(&d, Kind::Deb, "editor", other), "{other:?}");
    }
    assert!(!off(&d, Kind::Deb, "editor2", Some("debian editor")));
    assert!(!off(&d, Kind::AppImage, "editor", Some("debian editor")));
    keep_in(&d, Kind::Deb, "editor", "debian editor", false).unwrap();
    keep_in(&d, Kind::Deb, "editor", "debian editor", false).unwrap();
    assert!(!off(&d, Kind::Deb, "editor", Some("debian editor")));
    for bad in ["../editor", "", "a/b"] {
        assert!(keep_in(&d, Kind::Deb, bad, "debian x", true).is_err() && keep_in(&d, Kind::AppImage, bad, "sum x", true).is_err(), "{bad:?}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_fault_in_an_answer_leaves_the_sandbox_on() {
    let d = data("fault");
    let tie = Some("debian editor");
    keep_in(&d, Kind::Deb, "editor", "debian editor", true).unwrap();
    let at = place(&d, Kind::Deb, "editor").unwrap();
    std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o666)).unwrap();
    assert!(!off(&d, Kind::Deb, "editor", tie), "others could write it");
    std::fs::remove_file(&at).unwrap();
    let real = d.join("real");
    crate::common::files::write_whole_private(&real, b"debian editor").unwrap();
    std::os::unix::fs::symlink(&real, &at).unwrap();
    assert!(!off(&d, Kind::Deb, "editor", tie), "a link");
    std::fs::remove_file(&at).unwrap();
    for text in ["debian edit".to_string(), String::new(), "debian editor\n".into(), "x".repeat(MOST as usize + 1)] {
        crate::common::files::write_whole_private(&at, text.as_bytes()).unwrap();
        assert!(!off(&d, Kind::Deb, "editor", tie), "{} letters", text.len());
    }
    std::fs::remove_file(&at).unwrap();
    std::fs::create_dir(&at).unwrap();
    assert!(!off(&d, Kind::Deb, "editor", tie), "a folder");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_package_from_elsewhere_is_asked_about_again() {
    let at = data("source").join("editor");
    std::fs::create_dir_all(&at).unwrap();
    let parts = |sum: &str| std::fs::write(at.join("parts"), format!("libx_1_amd64\neditor_1_amd64{}{sum}\n", super::super::super::parts::OWN)).unwrap();
    parts("aa");
    let first = package_tie(&at).unwrap();
    parts("bb");
    assert_ne!(package_tie(&at).unwrap(), first, "another file");
    for source in [Source::Debian, Source::GitHub("john/editor".into())] {
        keep_source(&at, &source).unwrap();
        let tie = package_tie(&at).unwrap();
        parts("cc");
        assert_eq!(package_tie(&at).as_deref(), Some(tie.as_str()), "an update from {source:?}");
        parts("dd");
    }
    keep_source(&at, &Source::File).unwrap();
    std::fs::write(at.join("parts"), "").unwrap();
    assert_eq!(package_tie(&at), None, "what it is cannot be told");
    let _ = std::fs::remove_dir_all(at.parent().unwrap());
}

#[test]
fn a_swapped_appimage_is_another_appimage() {
    let d = data("image");
    let at = d.join("a.AppImage");
    std::fs::write(&at, "one").unwrap();
    let held = std::fs::File::open(&at).unwrap();
    let tie = image_tie(&held).unwrap();
    std::fs::remove_file(&at).unwrap();
    std::fs::write(&at, "two").unwrap();
    assert_eq!(image_tie(&held).unwrap(), tie);
    assert_ne!(image_tie(&std::fs::File::open(&at).unwrap()).unwrap(), tie);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn only_a_program_that_did_not_open_is_asked_about() {
    let bad = Ended { code: 1, shown: false, ran: Duration::from_secs(2) };
    assert!(did_not_open(bad));
    assert!(did_not_open(Ended { code: 128 + libc::SIGTRAP, ..bad }) && did_not_open(Ended { code: 128 + libc::SIGABRT, ..bad }));
    assert!(!did_not_open(Ended { code: 0, ..bad }), "a second copy hands over to the first");
    assert!(!did_not_open(Ended { shown: true, ..bad }), "it had a window");
    assert!(!did_not_open(Ended { ran: OPENING, ..bad }), "it was open in the tray");
    for code in [126, 127, 128 + libc::SIGTERM, 128 + libc::SIGKILL, 128 + libc::SIGINT, 128 + libc::SIGHUP] {
        assert!(!did_not_open(Ended { code, ..bad }), "{code}");
    }
}

#[test]
fn a_program_with_a_part_missing_is_said() {
    let gone = Ended { code: 127, shown: false, ran: Duration::from_secs(2) };
    assert!(part_missing(gone) && part_missing(Ended { code: 126, ..gone }));
    assert!(!part_missing(Ended { code: 1, ..gone }), "that one is asked about");
    assert!(!part_missing(Ended { shown: true, ..gone }), "it had a window");
    assert!(!part_missing(Ended { ran: OPENING, ..gone }), "it was open in the tray");
}
