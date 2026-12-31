use super::*;

const APP: &str = "org.example.Probe";

fn given(at: PathBuf) -> impl Fn(&[&str]) -> Result<(), Error> {
    move |words| {
        std::fs::create_dir_all(at.parent().unwrap())?;
        std::fs::write(&at, words.join(" "))
    }
}

#[test]
fn what_is_given_holds_no_whole_bus_and_no_name_that_starts_programs() {
    for word in EVERYTHING {
        assert!(["--share=", "--socket=", "--device=", "--filesystem=", "--allow="].iter().any(|k| word.starts_with(k)), "{word}");
        for never in ["session-bus", "system-bus", "talk-name", "own-name", "org.freedesktop", "systemd"] {
            assert!(!word.contains(never), "{word}");
        }
    }
}

#[test]
fn turning_it_back_puts_the_earlier_overrides_back() {
    let d = crate::common::files::private_temp("trindle-flathub-test").unwrap();
    let at = overrides(&d, APP);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    for before in [Some(&b"[Context]\nshared=!network;\n# mine \xff\n\n"[..]), Some(b""), None] {
        match before {
            Some(b) => std::fs::write(&at, b).unwrap(),
            None => std::fs::remove_file(&at).unwrap(),
        }
        assert!(!on_in(&d, APP));
        turn_in(&d, APP, true, given(at.clone())).unwrap();
        assert!(on_in(&d, APP) && std::fs::read_to_string(&at).unwrap().ends_with("--allow=bluetooth org.example.Probe"));
        std::fs::write(&at, "the app's own").unwrap();
        turn_in(&d, APP, true, |_| panic!("given already")).unwrap();
        turn_in(&d, APP, false, |_| panic!("no program is asked to put it back")).unwrap();
        assert_eq!(bytes(&at).unwrap().as_deref(), before);
        assert!(!on_in(&d, APP));
    }
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn a_failure_leaves_the_app_as_it_was() {
    let d = crate::common::files::private_temp("trindle-flathub-fail-test").unwrap();
    let at = overrides(&d, APP);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, "mine").unwrap();
    let refuse = |_: &[&str]| { std::fs::write(&at, "half")?; Err(Error::other("no")) };
    assert!(turn_in(&d, APP, true, refuse).is_err());
    assert!(!on_in(&d, APP) && std::fs::read_to_string(&at).unwrap() == "mine");
    std::fs::remove_file(&at).unwrap();
    std::os::unix::fs::symlink("/etc/hostname", &at).unwrap();
    assert!(turn_in(&d, APP, true, |_| Ok(())).is_err(), "a link is never followed");
    for bad in ["../probe", "", "a/b"] {
        assert!(turn_in(&d, bad, true, |_| Ok(())).is_err(), "{bad:?}");
    }
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn a_copy_holds_the_persons_own_overrides_and_never_everything() {
    let d = crate::common::files::private_temp("trindle-flathub-copy-test").unwrap();
    let (at, copies) = (overrides(&d, APP), d.join("copies"));
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::create_dir_all(&copies).unwrap();
    for before in [Some(&b"mine \xff\n"[..]), None] {
        match before {
            Some(b) => std::fs::write(&at, b).unwrap(),
            None => std::fs::remove_file(&at).unwrap(),
        }
        assert_eq!(own_in(&d, APP).unwrap().as_deref(), before);
        turn_in(&d, APP, true, given(at.clone())).unwrap();
        std::fs::copy(&at, copies.join(APP)).unwrap();
        assert_eq!(own_in(&d, APP).unwrap().as_deref(), before);
        as_set_in(&d, &copies).unwrap();
        assert_eq!(std::fs::read(copies.join(APP)).ok().as_deref(), before);
        all_back_in(&d).unwrap();
        assert!(!on_in(&d, APP));
        assert_eq!(bytes(&at).unwrap().as_deref(), before);
    }
    turn_in(&d, APP, true, given(at)).unwrap();
    std::fs::write(kept_at(&d, APP), "torn").unwrap();
    assert!(own_in(&d, APP).is_err() && as_set_in(&d, &copies).is_err(), "never taken for none");
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn an_app_that_is_gone_is_forgotten() {
    let d = crate::common::files::private_temp("trindle-flathub-gone-test").unwrap();
    let (at, system) = (overrides(&d, APP), d.join("system"));
    let told = d.join(crate::store::first_opening::FLATHUB_TOLD).join(APP);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, "mine").unwrap();
    for place in [d.join("flatpak/app"), system.clone()] {
        turn_in(&d, APP, true, given(at.clone())).unwrap();
        std::fs::create_dir_all(&told).unwrap();
        std::fs::create_dir_all(place.join(APP)).unwrap();
        forget_gone_in(&d, &system);
        assert!(on_in(&d, APP) && told.is_dir(), "it is still there");
        std::fs::remove_dir_all(place.join(APP)).unwrap();
        forget_gone_in(&d, &system);
        assert!(!on_in(&d, APP) && !told.exists());
        assert_eq!(std::fs::read_to_string(&at).unwrap(), "mine");
    }
    std::fs::remove_dir_all(d).unwrap();
}
