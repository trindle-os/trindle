use super::*;

#[test]
fn it_opens_in_its_box_until_its_sandbox_is_turned_off() {
    let d = crate::common::files::private_temp("trindle-opening-test").unwrap();
    let at = d.join("probe-opening");
    std::fs::create_dir_all(&at).unwrap();
    unboxed::keep_source(&at, &Source::Debian).unwrap();
    let o = || Opening::package(&at, "probe-opening");
    let run = || o().run_in(&d, "probe-opening", || 7, |_| 8);
    assert_eq!(run(), 7);
    unboxed::keep_in(&d, Kind::Deb, "probe-opening", &o().tie().unwrap(), true).unwrap();
    assert_eq!(run(), 8);
    unboxed::keep_source(&at, &Source::GitHub("someone/probe".into())).unwrap();
    assert_eq!(run(), 7, "the same name from elsewhere");
    unboxed::keep_source(&at, &Source::Debian).unwrap();
    unboxed::keep_in(&d, Kind::Deb, "probe-opening", &o().tie().unwrap(), false).unwrap();
    assert_eq!(run(), 7);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn an_appimage_starts_outside_its_box_only_while_its_sandbox_is_off() {
    let d = crate::common::files::private_temp("trindle-opening-image-test").unwrap();
    let (file, mark) = (d.join("Probe.AppImage"), d.join("mark"));
    std::fs::write(&file, format!("#!/bin/sh\necho out >> '{}'\nexit 8\n", mark.display())).unwrap();
    std::fs::set_permissions(&file, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let held = || -> std::os::fd::OwnedFd { std::fs::File::open(&file).unwrap().into() };
    let o = || Opening::image(&held(), "probe-image", "Probe.AppImage").unwrap();
    let run = || o().run_in(&d, "appimage-probe-image", || 7, |copy| crate::store::boxed::open::image(copy.unwrap(), &[]));
    assert_eq!((run(), mark.exists()), (7, false));
    o().turn(&d, true).unwrap();
    assert_eq!((run(), std::fs::read_to_string(&mark).unwrap().as_str()), (8, "out\n"));
    let was = std::fs::read(&file).unwrap();
    std::fs::write(&file, "#!/bin/sh\nexit 9\n").unwrap();
    assert_eq!(run(), 7, "changed since the yes");
    std::fs::write(&file, was).unwrap();
    o().turn(&d, false).unwrap();
    assert_eq!((run(), std::fs::read_to_string(&mark).unwrap().as_str()), (7, "out\n"));
    assert!(o().yes(&d).unwrap().is_some_and(|still| still.file.is_file()));
    assert_eq!(run(), 8, "a yes in the window is for the copy that was summed");
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn older_windows_switched_off_are_known() {
    let at = crate::common::files::private_temp("trindle-older-test").unwrap();
    let off = || Opening::package(&at, "probe-older").older_windows_off();
    assert!(!off(), "it never wanted them");
    std::fs::write(at.join("wants"), "network\nx11\n").unwrap();
    assert!(off());
    std::fs::write(at.join("allowed"), "x11\n").unwrap();
    assert!(!off());
    assert!(!Opening::flathub("org.example.Probe").older_windows_off());
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn an_appimage_is_asked_about_with_its_own_icon() {
    use crate::common::scratch_home;
    let Some(home) = scratch_home::inside() else { return scratch_home::rerun(module_path!(), "an_appimage_is_asked_about_with_its_own_icon") };
    let file = home.join("Applications/Example_Recorder.AppImage");
    let at = crate::store::loose::root().join("appimage-example-recorder");
    for folder in [file.parent().unwrap(), &at] {
        std::fs::create_dir_all(folder).unwrap();
    }
    std::fs::write(&file, "x").unwrap();
    let file = std::fs::canonicalize(file).unwrap();
    std::fs::write(at.join("from"), format!("{}\n", file.display())).unwrap();
    std::fs::write(at.join("name"), "Example_Recorder\n").unwrap();
    let faces = || {
        let held = std::fs::File::open(&file).unwrap().into();
        [face_at(&at, "appimage-example-recorder").1, face_of(first_opening::Kind::AppImage, "example-recorder").1,
         Opening::image(&held, "example-recorder", "Example_Recorder.AppImage").unwrap().about().icons]
    };
    let stand_in = generic_icon_for("example-recorder", "Example_Recorder");
    assert_eq!(faces(), [(); 3].map(|()| vec![stand_in.clone()]), "it has none of its own");
    let launcher = appimages::launcher_for(&file);
    std::fs::create_dir_all(launcher.parent().unwrap()).unwrap();
    let write = |of: &Path| std::fs::write(&launcher, format!("[Desktop Entry]\nType=Application\nName=Recorder\nIcon=/icons/recorder.png\n{}{}|5|4\n", appimages::MARK, of.display())).unwrap();
    write(&file);
    for icons in faces() {
        let key = launcher.file_stem().unwrap().to_string_lossy();
        assert_eq!(icons[..2], [format!("trindle-app-{key}"), "/icons/recorder.png".to_string()]);
        assert_eq!(icons.len(), 3, "the stand-in comes last");
    }
    write(&home.join("Other.AppImage"));
    assert_eq!(faces(), [(); 3].map(|()| vec![stand_in.clone()]), "another file's launcher");
}
