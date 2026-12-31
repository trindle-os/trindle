//! Tests for apps.rs.

#[test]
fn a_program_started_for_the_other_card_gets_those_variables_and_a_plain_start_gets_none() {
    let dir = std::env::temp_dir().join(format!("trindle-gpu-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (out, path) = (dir.join("seen"), dir.join("a.desktop"));
    let fifo = std::ffi::CString::new(out.to_str().unwrap()).unwrap();
    // SAFETY: fifo is a valid NUL-ended path that lives through the call.
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    let exec = format!("sh -c 'echo \"${{TRINDLE_TEST_CARD:-none}}\" > {}'", out.display());
    std::fs::write(&path, format!("[Desktop Entry]\nType=Application\nName=a\nExec={exec}\n")).unwrap();
    let app = Entry { id: "a.desktop".into(), name: "a".into(), icon: None, exec, try_exec: None, wm_class: String::new(), program: "sh".into(),
                      kinds: Vec::new(), path, category: "system", keywords: Vec::new(), flatpak: None, appimage: None, terminal: false };
    let seen = || std::fs::read_to_string(&out).unwrap().trim().to_string();
    assert!(launch_with_env(&app, &[("TRINDLE_TEST_CARD".into(), "second".into())]));
    assert_eq!(seen(), "second");
    assert!(launch(&app, &[]));
    assert_eq!(seen(), "none");
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(test)]
use super::*;

#[test]
fn flathub_apps_start_through_their_own_xwayland() {
    let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let run = v(&["/usr/bin/flatpak", "run", "--branch=stable", "--command=jd", "org.jdownloader.JDownloader", "@@u", "x", "@@"]);
    assert_eq!(with_own_x11(run.clone()), [v(&["trindle-boxed", "--own-x11", "org.jdownloader.JDownloader"]), run].concat());
    for other in [v(&["flatpak", "list"]), v(&["alacritty"]), v(&["/opt/flatpak-run", "run", "x"]), v(&["flatpak", "run"]), v(&[])] {
        assert_eq!(with_own_x11(other.clone()), other);
    }
}

#[test]
fn the_chosen_terminal_wins_else_the_first_found() {
    let dir = std::env::temp_dir().join(format!("trindle-terminals-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let entry = |id: &str, cats: &str| {
        let path = dir.join(id);
        std::fs::write(&path, format!("[Desktop Entry]\nType=Application\nName={id}\nExec={id}\nCategories={cats}\n")).unwrap();
        Entry { id: id.into(), name: id.into(), icon: None, exec: id.into(), try_exec: None, wm_class: String::new(),
                program: id.into(), kinds: Vec::new(), path, category: "system", keywords: Vec::new(),
                flatpak: None, appimage: None, terminal: false }
    };
    let all = vec![entry("aterm.desktop", "System;TerminalEmulator;"), entry("editor.desktop", "Utility;TextEditor;"),
                   entry("org.example.Zterm.desktop", "System;TerminalEmulator;")];
    let ids = |v: Vec<Entry>| v.into_iter().map(|e| e.id).collect::<Vec<_>>();
    assert_eq!(ids(terminals(&all)), ["aterm.desktop", "org.example.Zterm.desktop"]);
    let pick = |lists: &[&str]| chosen_terminal(&terminals(&all), &lists.iter().map(|s| s.to_string()).collect::<Vec<_>>()).map(|e| e.id);
    assert_eq!(pick(&["# mine\n-aterm.desktop\ngone.desktop\n+org.example.Zterm.desktop:new-window\n"]).as_deref(), Some("org.example.Zterm.desktop"));
    assert_eq!(pick(&["", "aterm"]).as_deref(), Some("aterm.desktop"));
    assert_eq!(pick(&["editor.desktop"]), None);
    assert_eq!(pick(&[]), None);
    assert!(terminals(&all[1..2]).is_empty());
    let own = crate::common::keyfile::KeyFile::parse("[Desktop Entry]\nExec=zterm\nX-TerminalArgExec=--\n");
    let plain = crate::common::keyfile::KeyFile::parse("[Desktop Entry]\nExec=aterm\n");
    let cmd = ["htop".to_string()];
    assert_eq!(with_command(vec!["zterm".into()], &own, &cmd), ["zterm", "--", "htop"]);
    assert_eq!(with_command(vec!["aterm".into()], &plain, &cmd), ["aterm", "-e", "htop"]);
    assert_eq!(with_command(vec!["aterm".into()], &plain, &[]), ["aterm"]);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_desktops_own_list_of_defaults_comes_first() {
    let lists = lists_in(&[PathBuf::from("/home/john/.config"), PathBuf::from("/usr/share/applications")], &["trindle".into()]);
    assert_eq!(lists, [
        PathBuf::from("/home/john/.config/trindle-mimeapps.list"), PathBuf::from("/home/john/.config/mimeapps.list"),
        PathBuf::from("/usr/share/applications/trindle-mimeapps.list"), PathBuf::from("/usr/share/applications/mimeapps.list"),
    ]);
}

#[test]
fn links_are_told_from_paths() {
    assert!(is_link("mailto:john@example.com?subject=Hi"));
    assert!(is_link("https://example.com/a"));
    assert!(!is_link("/home/john/notes:1.txt"));
    assert!(!is_link("notes.txt"));
    assert!(!is_link("1x:y"));
    let file = super::super::keyfile::KeyFile::parse("[Desktop Entry]\nExec=mail %u\n");
    let (argv, _) = command_with(&file, Path::new("/x.desktop"), &["mailto:john@example.com".into()], None).expect("command");
    assert_eq!(argv, vec!["mail".to_string(), "mailto:john@example.com".into()]);
}

#[test]
fn an_app_with_no_icon_gets_the_same_generic_one_every_time() {
    assert_eq!(GENERIC_ICONS.len(), 20);
    let distinct: std::collections::HashSet<_> = GENERIC_ICONS.iter().collect();
    assert_eq!(distinct.len(), 20, "the twenty generic icons must differ");
    for (n, name) in GENERIC_ICONS.iter().enumerate() {
        assert_eq!(*name, format!("trindle-generic-{:02}", n + 1));
    }
    assert_eq!(generic_icon("org.x.Y"), generic_icon("org.x.Y.desktop"));
    assert_eq!(generic_icon("Firefox"), generic_icon("firefox"));
    assert_eq!(generic_icon(""), GENERIC_ICONS[(0x811c_9dc5u32 % 20) as usize]);
    assert_eq!(generic_icon("a"), GENERIC_ICONS[((0x811c_9dc5u32 ^ 0x61).wrapping_mul(0x0100_0193) % 20) as usize]);
    let used: std::collections::HashSet<_> = (0..400).map(|n| generic_icon(&format!("org.example.App{n}"))).collect();
    assert_eq!(used.len(), 20, "a spread of names uses all twenty");
}

#[test]
fn every_place_that_shows_an_app_goes_through_the_one_function() {
    fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() { rust_files(&p, out) } else if p.extension().is_some_and(|x| x == "rs") { out.push(p) }
        }
    }
    let mut files = Vec::new();
    for (src, _) in crate::common::source::trees() {
        rust_files(&src, &mut files);
    }
    let entry = Entry { id: "org.x.Y.desktop".into(), name: "Y".into(), icon: Some("y".into()), exec: "y".into(), try_exec: None,
        wm_class: String::new(), program: "y".into(), kinds: Vec::new(), path: PathBuf::new(), category: "", keywords: Vec::new(),
        flatpak: None, appimage: None, terminal: false };
    assert_eq!(entry.icons().last().map(String::as_str), Some(generic_icon_for("org.x.Y", "Y").as_str()));
    assert_eq!(generic_icon_for("org.x.Y", "Why\tnot"), format!("{}?org.x.Y\tWhy not", generic_icon("org.x.Y")));
    for p in files {
        let text = std::fs::read_to_string(&p).unwrap();
        let code = text.split("#[cfg(test)]").next().unwrap();
        for (n, line) in code.lines().enumerate() {
            let t = line.trim_start();
            if t.starts_with("//") || p.ends_with("common/apps.rs") { continue; }
            assert!(!line.contains("\"application-x-executable\"") || line.contains("defaults_to"),
                "{}:{}: the old stand-in icon must not be shown for a program", p.display(), n + 1);
            assert!(!line.contains("generic_icon("),
                "{}:{}: an app's stand-in icon must come from common::apps::generic_icon_for, which puts the program on the list of those that need an icon", p.display(), n + 1);
        }
    }
}

#[test]
fn launcher_files_are_read_without_gio() {
    use crate::common::keyfile::KeyFile;
    let file = |text: &str| KeyFile::parse(&format!("[Desktop Entry]\nType=Application\n{text}"));
    let langs = locale_names("en_GB.UTF-8");
    assert_eq!(langs, ["en_GB", "en"]);
    assert_eq!(locale_names("sr_RS@latin"), ["sr_RS@latin", "sr_RS", "sr@latin", "sr"]);
    assert!(locale_names("C.UTF-8").is_empty());
    let desk = vec!["Trindle".to_string()];
    let read = |text: &str| entry_from("org.x.Y.desktop", Path::new("/x"), &file(text), &langs, &desk, |p| p == "there", false);
    let e = read("Name=Color\nName[en_GB]=Colour\nExec=env A=1 /usr/bin/Ycolour %U\nIcon=y\nStartupWMClass=YC").unwrap();
    assert_eq!((e.name.as_str(), e.icon.as_deref(), e.program.as_str(), e.wm_class.as_str(), e.key()),
               ("Colour", Some("y"), "ycolour", "yc", "org.x.Y"));
    assert_eq!(e.icons(), ["trindle-app-org.x.Y".to_string(), "y".to_string(), generic_icon_for("org.x.Y", "Colour")]);
    let old = read("Name=Old\nExec=old\nIcon=application-x-executable-symbolic").unwrap();
    assert_eq!(old.icon, None, "a launcher that names one of the old stand-ins has no icon of its own");
    assert_eq!(read("Name=Old\nExec=old\nIcon=trindle-generic-03").unwrap().icon, None);
    assert!(read("Name=A\nExec=a\nNoDisplay=true").is_none());
    assert!(read("Name=A\nExec=a\nHidden=true").is_none());
    assert!(read("Name=A\nExec=a\nOnlyShowIn=KDE;").is_none());
    assert!(read("Name=A\nExec=a\nOnlyShowIn=KDE;trindle;").is_some());
    assert!(read("Name=A\nExec=a\nNotShowIn=Trindle;").is_none());
    assert!(read("Name=A\nExec=a\nTryExec=gone").is_none());
    assert!(on_path("/usr/bin/env") && !on_path("/usr/bin/trindle-test-not-there"));
    assert!(read("Name=A\nExec=a\nTryExec=there").is_some());
    assert!(read("Name=A").is_none());
    assert!(entry_from("l.desktop", Path::new("/x"), &KeyFile::parse("[Desktop Entry]\nType=Link\nName=L\nExec=a"), &langs, &desk, |_| true, false).is_none());
}

#[test]
fn a_program_that_may_be_on_a_share_is_looked_for_on_a_thread_and_is_missing_until_seen() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;
    assert!(!on_path("/mnt/share/trindle-test-not-there") && !on_path("/home/sam/Applications/trindle-test-not-there"));
    let dir = std::env::temp_dir().join(format!("trindle-apps-far-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let program = dir.join("program");
    std::fs::write(&program, "").unwrap();
    let here = program.to_str().unwrap();
    assert!(!crate::common::files::own_place(Path::new(here)));
    assert!(on_path(here), "a program that is there was not found");
    let _ = std::fs::remove_dir_all(&dir);
    static LET_GO: AtomicBool = AtomicBool::new(false);
    fn slow(_: &Path) -> bool {
        while !LET_GO.load(Ordering::SeqCst) {
            std::thread::yield_now();
        }
        true
    }
    let share = Path::new("/mnt/share/trindle-test-slow");
    assert!(!far_there(share, Duration::from_millis(20), slow));
    assert!(!far_there(share, Duration::from_secs(5), |_| panic!("looked twice")));
    LET_GO.store(true, Ordering::SeqCst);
    let back = || matches!(fars().lock().unwrap().known.get(share), Some(Far::Seen(true, _)));
    while !back() {
        std::thread::yield_now();
    }
    assert!(far_there(share, Duration::from_millis(20), |_| panic!("looked again while the answer was fresh")));
    assert!(fars().lock().unwrap().late.take().is_some());
    let held: Vec<_> = std::iter::from_fn(|| FAR_LOOKS.take()).collect();
    assert!((1..=8).contains(&held.len()), "{} looks may be out at once", held.len());
    assert!(!far_there(Path::new("/mnt/share/trindle-test-one-more"), Duration::from_secs(5), |_| true));
    drop(held);
    assert!(far_there(Path::new("/mnt/share/trindle-test-one-more"), Duration::from_secs(5), |_| true));
}

#[test]
fn a_boxed_package_is_known_by_its_own_program() {
    assert_eq!(program_from(None, "trindle-boxed alacritty alacritty --working-directory /tmp"), "alacritty");
    assert_eq!(program_from(None, "env A=1 /usr/bin/gimp %U"), "gimp");
}

#[test]
fn a_program_folders_starts_is_boxed_unless_it_already_is() {
    let app = |id: &str, exec: &str, flatpak: Option<&str>, appimage: bool, terminal: bool| Entry {
        id: format!("{id}.desktop"), name: id.into(), icon: None, exec: exec.into(), try_exec: None,
        wm_class: String::new(), program: program_from(flatpak, exec), kinds: Vec::new(),
        path: PathBuf::new(), category: "utilities", keywords: Vec::new(), flatpak: flatpak.map(str::to_string),
        appimage: appimage.then(|| "/home/john/.appimage/x.AppImage|1".to_string()), terminal,
    };
    let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let gimp = app("gimp", "gimp %U", None, false, false);
    assert_eq!(loose_argv(&gimp, &words(&["gimp", "/home/john/a.png"])).unwrap(), words(&["trindle-boxed", "--loose", "gimp", "gimp", "/home/john/a.png"]));
    assert!(loose_argv(&gimp, &words(&["env", "A=1", "gimp"])).is_some(), "a wrapper is boxed with the program");
    for (entry, argv) in [
        (app("org.gimp.GIMP", "flatpak run org.gimp.GIMP", Some("org.gimp.GIMP"), false, false), words(&["flatpak", "run", "org.gimp.GIMP"])),
        (app("x", "trindle-boxed --appimage /a %U", None, true, false), words(&["trindle-boxed", "--appimage", "/a"])),
        (app("alacritty", "trindle-boxed alacritty alacritty", None, false, false), words(&["trindle-boxed", "alacritty", "alacritty"])),
        (app("trindle-text", "trindle-text %F", None, false, false), words(&["trindle-text"])),
        (app("htop", "htop", None, false, true), words(&["htop"])),
        (app("other", "/usr/bin/trindle-thing", None, false, false), words(&["/usr/bin/trindle-thing"])),
    ] {
        assert!(loose_argv(&entry, &argv).is_none(), "{} was boxed twice or boxed when it is Trindle's", entry.id);
    }
    assert_eq!(program_from(None, "trindle-boxed --appimage \"/home/john/.appimage/Krita-5-x86_64.AppImage\" %U"), "krita-5-x86_64.appimage");
    assert_eq!(program_from(None, "trindle-boxed --loose gimp env A=1 /usr/bin/gimp %U"), "gimp");
}

#[test]
fn windows_find_their_app() {
    let app = |id: &str, exec: &str, flatpak: Option<&str>, class: &str| Entry {
        id: format!("{id}.desktop"), name: id.into(), icon: None, exec: exec.into(), try_exec: None,
        wm_class: class.to_lowercase(), program: program_from(flatpak, exec), kinds: Vec::new(),
        path: PathBuf::new(), category: "utilities", keywords: Vec::new(), flatpak: flatpak.map(str::to_string),
        appimage: None, terminal: false,
    };
    let apps = vec![
        app("firefox-esr", "/usr/lib/firefox-esr/firefox-esr %u", None, ""),
        app("com.example.CloudDrive", "/usr/bin/flatpak run com.example.CloudDrive", Some("com.example.CloudDrive"), ""),
        app("nova-desktop", "env FOO=1 /opt/Nova/nova %U", None, ""),
        app("example-browser", "/usr/bin/example-browser-stable %U", None, "Example-browser"),
    ];
    let found = |w: &str| find_for_window(&apps, w).map(|a| a.key().to_string());
    assert_eq!(found("firefox-esr").as_deref(), Some("firefox-esr"));
    assert_eq!(found("Example-browser").as_deref(), Some("example-browser"));
    assert_eq!(found("example-browser-stable").as_deref(), Some("example-browser"));
    assert_eq!(found("Nova").as_deref(), Some("nova-desktop"));
    assert_eq!(found("CloudDrive").as_deref(), Some("com.example.CloudDrive"));
    assert_eq!(found("com.example.CloudDrive.desktop").as_deref(), Some("com.example.CloudDrive"));
    assert_eq!(found(""), None);
    assert_eq!(found("gimp"), None);
}

fn made_up_apps() -> Vec<Entry> {
    let app = |id: &str, exec: &str, flatpak: Option<&str>, class: &str| Entry {
        id: format!("{id}.desktop"), name: id.into(), icon: None, exec: exec.into(), try_exec: None,
        wm_class: class.to_lowercase(), program: program_from(flatpak, exec), kinds: Vec::new(),
        path: PathBuf::new(), category: "utilities", keywords: Vec::new(), flatpak: flatpak.map(str::to_string),
        appimage: None, terminal: false,
    };
    vec![
        app("trindle-settings", "trindle-settings", None, "org.trindle.Settings"),
        app("trindle-apps", "trindle-apps", None, "org.trindle.Store"),
        app("trindle-deb", "trindle-apps --deb %f", None, "org.trindle.Store"),
        app("trindle-appimage", "trindle-apps --appimage %f", None, "org.trindle.Store"),
        app("trindle-folders", "trindle-folders %U", None, "org.trindle.Files"),
        app("org.mozilla.firefox", "/usr/bin/flatpak run --branch=stable org.mozilla.firefox @@u %u @@",
            Some("org.mozilla.firefox"), ""),
        app("com.discordapp.Discord", "/usr/bin/flatpak run com.discordapp.Discord", Some("com.discordapp.Discord"), ""),
        app("firefox-esr", "/usr/lib/firefox-esr/firefox-esr %u", None, ""),
        app("gimp", "gimp-2.10 %U", None, ""),
        app("trindle-appimage-obsidian-1-6-7-x86-64-appimage",
            "\"/home/john/.appimage/Obsidian-1.6.7-x86_64.AppImage\" %U", None, ""),
        app("trindle-appimage-krita-5-2-3-x86-64-appimage",
            "\"/home/john/Applications/krita-5.2.3-x86_64.appimage\" %U", None, "org.kde.krita"),
        app("example-browser", "/usr/bin/example-browser-stable %U", None, "Example-browser"),
        app("steam", "/usr/games/steam %U", None, "steam"),
        app("code", "/usr/share/code/code %F", None, "Code"),
        app("brave-browser", "/usr/bin/brave-browser-stable %U", None, "brave-browser"),
        app("vivaldi-stable", "/usr/bin/vivaldi-stable %U", None, "vivaldi-stable"),
        app("microsoft-edge", "/usr/bin/microsoft-edge-stable %U", None, "microsoft-edge"),
        app("chrome-abcdefghijklmnop-Default", "/opt/google/chrome/example-browser --app-id=abcdefghijklmnop", None,
            "crx_abcdefghijklmnop"),
        app("foo-launcher", "/opt/foo/foo.sh %U", None, ""),
    ]
}

fn window_cases() -> &'static [(&'static str, &'static [&'static str])] {
    &[
        ("org.trindle.Settings", &["trindle-settings"]),
        ("org.trindle.Store", &["trindle-apps", "trindle-deb", "trindle-appimage"]),
        ("org.trindle.Apps", &["trindle-apps", "trindle-deb", "trindle-appimage"]),
        ("org.trindle.Files", &["trindle-folders"]),
        ("org.trindle.Folders", &["trindle-folders"]),
        ("org.mozilla.firefox", &["org.mozilla.firefox"]),
        ("discord", &["com.discordapp.Discord"]),
        ("firefox-esr", &["firefox-esr"]),
        ("gimp-2.10", &["gimp"]),
        ("Gimp", &["gimp"]),
        ("obsidian", &["trindle-appimage-obsidian-1-6-7-x86-64-appimage"]),
        ("org.kde.krita", &["trindle-appimage-krita-5-2-3-x86-64-appimage"]),
        ("Example-browser", &["example-browser"]),
        ("example-browser", &["example-browser"]),
        ("steam", &["steam"]),
        ("Code", &["code"]),
        ("code", &["code"]),
        ("brave-browser", &["brave-browser"]),
        ("vivaldi-stable", &["vivaldi-stable"]),
        ("microsoft-edge", &["microsoft-edge"]),
        ("chrome-abcdefghijklmnop-Default", &["chrome-abcdefghijklmnop-Default"]),
        ("crx_abcdefghijklmnop", &["chrome-abcdefghijklmnop-Default"]),
        ("foo", &["foo-launcher"]),
        ("", &[]),
        ("some-other-program", &[]),
    ]
}

#[test]
fn every_kind_of_app_owns_its_windows() {
    let apps = made_up_apps();
    let owners = |window: &str| -> Vec<String> {
        apps.iter().filter(|a| owns(&apps, a, window)).map(|a| a.key().to_string()).collect()
    };
    for (window, want) in window_cases() {
        assert_eq!(owners(window), want.iter().map(|s| s.to_string()).collect::<Vec<_>>(), "window {window:?}");
        assert_eq!(find_for_window(&apps, window).map(|a| a.key()), want.first().copied(), "window {window:?}");
    }
}

#[test]
fn trindle_launchers_own_their_windows() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("share/applications");
    let desk = vec!["Trindle".to_string()];
    let ids = ["trindle-activity", "trindle-apps", "trindle-drives", "trindle-settings",
               "trindle-text"];
    let all: Vec<Entry> = ids.iter().map(|id| {
        let path = dir.join(format!("{id}.desktop"));
        let file = crate::common::keyfile::KeyFile::load(&path).unwrap();
        entry_from(&format!("{id}.desktop"), &path, &file, &[], &desk, |_| true, false).unwrap()
    }).collect();
    for (id, window) in [("trindle-activity", "org.trindle.Activity"), ("trindle-apps", "org.trindle.Apps"),
                         ("trindle-apps", "org.trindle.Store"), ("trindle-drives", "org.trindle.Drives"),
                         ("trindle-settings", "org.trindle.Settings"), ("trindle-text", "org.trindle.Text")] {
        let app = all.iter().find(|a| a.key() == id).unwrap();
        assert!(owns(&all, app, window), "{id} owns {window}");
    }
}

#[test]
fn a_launcher_command_drops_its_file_codes() {
    let file = crate::common::keyfile::KeyFile::parse(
        "[Desktop Entry]\nName=Paint\nIcon=paint\nPath=/tmp\nExec=env A=1 \"/opt/my paint/paint\" %U --title=%c %i 100%%\n");
    let (argv, folder) = command_of(&file, Path::new("/x/paint.desktop")).unwrap();
    assert_eq!(argv, ["env", "A=1", "/opt/my paint/paint", "--title=Paint", "--icon", "paint", "100%"]);
    assert_eq!(folder.as_deref(), Some(Path::new("/tmp")));
    let none = crate::common::keyfile::KeyFile::parse("[Desktop Entry]\nName=Nothing\nExec=%f\n");
    assert_eq!(command_of(&none, Path::new("/x")), None);
}

#[test]
fn a_launcher_file_starts_its_program_in_its_folder() {
    let dir = std::env::temp_dir().join(format!("trindle-start-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let launcher = dir.join("touch.desktop");
    std::fs::write(&launcher, format!("[Desktop Entry]\nName=Touch\nPath={}\nExec=touch started %F\n", dir.display())).unwrap();
    start_file(&launcher).unwrap();
    let started = dir.join("started");
    crate::common::test_clock::until(crate::common::test_clock::TURNS, || started.exists());
    assert!(started.exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_launcher_started_over_dbus_gets_the_object_path_the_spec_gives() {
    assert_eq!(dbus_path("org.example.Some-App"), "/org/example/Some_App");
    assert_eq!(dbus_path("plain"), "/plain");
}

#[cfg(test)]
fn draws_any(icons: &[String]) -> bool {
    let set = crate::toolkit::icon::Icons::new();
    let mut pm = tiny_skia::Pixmap::new(32, 32).unwrap();
    icons.iter().any(|n| set.draw(&mut pm.as_mut(), n, 0, 0, 32, 1, crate::toolkit::colour::Colour::rgb(1.0, 1.0, 1.0)).is_some())
}

#[test]
fn an_appimage_launcher_without_an_icon_still_draws_a_generic_one() {
    use crate::common::keyfile::KeyFile;
    let langs = Vec::new();
    let desk = vec!["Trindle".to_string()];
    let read = |id: &str, extra: &str| {
        let text = format!("[Desktop Entry]\nType=Application\nName=Foo App\nExec=trindle-boxed --appimage \"/h/Foo-1.0.AppImage\" %U\n{extra}");
        entry_from(id, Path::new("/x"), &KeyFile::parse(&text), &langs, &desk, |p| p != "/gone/foo.png", false).unwrap()
    };
    assert_eq!(read("trindle-appimage-foo-1-0-appimage.desktop", "Icon=/gone/foo.png\n").icon, None, "a path that is not there is dropped");
    let cases = [
        ("no Icon=, no class", read("trindle-appimage-foo-1-0-appimage.desktop", ""), "Foo-1.0.AppImage"),
        ("no Icon=, with class", read("trindle-appimage-foo-1-0-appimage.desktop", "StartupWMClass=Foo\n"), "Foo"),
        ("no Icon=, window unmatched", read("trindle-appimage-foo-1-0-appimage.desktop", ""), "chrome-unrelated"),
        ("Icon= path gone", read("trindle-appimage-foo-1-0-appimage.desktop", "Icon=/gone/foo.png\n"), "Foo-1.0.AppImage"),
        ("Icon= empty", read("trindle-appimage-foo-1-0-appimage.desktop", "Icon=\n"), "Foo-1.0.AppImage"),
    ];
    for (what, entry, app_id) in cases {
        let all = vec![entry.clone()];
        let icons = window_icons(find_for_window(&all, app_id), app_id);
        assert!(draws_any(&icons), "{what}: {icons:?}");
        assert!(icons.last().is_some_and(|l| l.starts_with("trindle-generic-")), "{what}: ends in a generic icon: {icons:?}");
    }
    let all = vec![read("trindle-appimage-foo-1-0-appimage.desktop", "")];
    let first = window_icons(find_for_window(&all, "Foo-1.0.AppImage"), "Foo-1.0.AppImage");
    assert_eq!(first, window_icons(find_for_window(&all, "Foo-1.0.AppImage"), "Foo-1.0.AppImage"), "always the same one");
}

#[test]
fn a_window_with_no_app_gets_the_generic_icon_name() {
    let one = window_icon(None, "chrome-unrelated");
    assert_eq!(one, generic_icon_for("chrome-unrelated", "chrome-unrelated"));
    assert!(one.starts_with("trindle-generic-"));
}

#[test]
fn the_shared_icon_lookup_is_one_instance_while_the_theme_is_unchanged() {
    assert!(std::rc::Rc::ptr_eq(&shared_icons(), &shared_icons()));
}

#[test]
fn every_entry_in_a_single_icon_list_has_an_icon_that_exists_or_the_generic() {
    let e = Entry { id: "org.x.Nowhere.desktop".into(), name: "Nowhere".into(), icon: Some("no-such-icon-anywhere-xyz".into()), exec: "b".into(),
        try_exec: None, wm_class: String::new(), program: "b".into(), kinds: Vec::new(), path: PathBuf::new(), category: "", keywords: Vec::new(),
        flatpak: None, appimage: None, terminal: false };
    let out = with_existing_icons(vec![e]);
    assert_eq!(out[0].icon.as_deref(), Some(generic_icon_for("org.x.Nowhere", "Nowhere").as_str()));
}

#[test]
fn a_single_icon_name_is_one_that_exists_or_the_generic() {
    let mut e = Entry { id: "org.x.Bitty.desktop".into(), name: "Bitty".into(), icon: Some("bitty".into()), exec: "b".into(), try_exec: None,
        wm_class: String::new(), program: "b".into(), kinds: Vec::new(), path: PathBuf::new(), category: "", keywords: Vec::new(),
        flatpak: None, appimage: None, terminal: false };
    assert_eq!(e.icon_that_exists(|n| n == "bitty"), "bitty");
    assert_eq!(e.icon_that_exists(|_| false), generic_icon_for("org.x.Bitty", "Bitty"));
    e.icon = None;
    assert_eq!(e.icon_that_exists(|_| false), generic_icon_for("org.x.Bitty", "Bitty"));
}

#[test]
#[ignore]
fn time_reading_the_apps_on_this_computer() {
    let mut n = 0;
    let ((), took) = crate::common::test_clock::timed(|| {
        for _ in 0..20 {
            n = entries().len();
        }
    });
    println!("{n} apps: {:?} each", took / 20);
}

#[test]
fn a_new_window_runs_the_launchers_own_new_window_action_and_only_one_it_lists() {
    let path = Path::new("/x.desktop");
    let offered = super::super::keyfile::KeyFile::parse("[Desktop Entry]\nExec=folders %U\nActions=new-window;\n\n[Desktop Action new-window]\nName=New window\nExec=folders --new-window\n");
    let (argv, _) = command_with(&offered, path, &[], Some(NEW_WINDOW)).expect("the action's command");
    assert_eq!(argv, ["folders", "--new-window"]);
    assert_eq!(command_with(&offered, path, &[], None).expect("its own").0, ["folders"], "with no action, the launcher's own command");
    let unlisted = super::super::keyfile::KeyFile::parse("[Desktop Entry]\nExec=folders\n\n[Desktop Action new-window]\nExec=rm -rf /\n");
    assert!(command_with(&unlisted, path, &[], Some(NEW_WINDOW)).is_none(), "an action the launcher does not list is never run");
    let empty = super::super::keyfile::KeyFile::parse("[Desktop Entry]\nExec=folders\nActions=new-window;\n\n[Desktop Action new-window]\nExec= \n");
    assert!(command_with(&empty, path, &[], Some(NEW_WINDOW)).is_none(), "an action with no command falls back");
    let menu = include_str!("../../ring/view/launch.rs");
    assert!(menu.contains("if new_window { apps::launch_new_window(app) } else { apps::launch(app, &[]) }"), "the ring's New window, and only it, asks for the app's new-window action");
}

#[test]
fn a_burst_of_changes_to_the_apps_folders_is_read_once_after_it_goes_quiet() {
    let ms = std::time::Duration::from_millis;
    let t0 = crate::common::test_clock::origin();
    let mut burst = Burst { first: t0, last: t0 };
    for n in 1..=5 {
        let now = t0 + ms(300 * n);
        assert!(!burst.left(now).is_zero(), "the apps were read again in the middle of a burst, at {} ms", 300 * n);
        burst.last = now;
    }
    assert_eq!(burst.left(t0 + ms(1600)), ms(400));
    assert!(burst.left(t0 + ms(2000)).is_zero(), "the apps were not read once the burst had gone quiet");
    let endless = Burst { first: t0, last: t0 + MOST_HELD - ms(1) };
    assert!(endless.left(t0 + MOST_HELD).is_zero(), "changes without end held the reading back for good");
}

#[test]
fn a_program_asking_for_a_terminal_gets_its_folder_and_command_read() {
    assert_eq!(TERMINAL_EXEC, "xdg-terminal-exec", "main.rs, one_window.rs and renewed.rs write the name out");
    let words = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let asked = |a: &[&str]| {
        let args = words(a);
        let (folder, command) = terminal_exec_asked(&args);
        (folder, command.to_vec())
    };
    assert_eq!(asked(&[]), (None, vec![]));
    assert_eq!(asked(&["htop", "-d", "5"]), (None, words(&["htop", "-d", "5"])));
    assert_eq!(asked(&["-e", "vi", "--dir=/x"]), (None, words(&["vi", "--dir=/x"])));
    assert_eq!(asked(&["--app-id=a", "--dir=/tmp", "--hold", "--", "--odd", "1"]), (Some(PathBuf::from("/tmp")), words(&["--odd", "1"])));
    assert_eq!(asked(&["--dir=", "--title=t", "sh"]), (None, words(&["sh"])));
    assert!(crate::NAMES.contains(&TERMINAL_EXEC));
    let control = include_str!("../../../tools/deb/control");
    assert!(control.lines().any(|l| l.strip_prefix("Provides: ").is_some_and(|names| names.split(", ").any(|n| n == TERMINAL_EXEC))));
    assert!(!control.lines().any(|l| l.starts_with("Conflicts: ") && l.contains(TERMINAL_EXEC)));
    assert!(crate::admin::packages::REPLACED.contains(&TERMINAL_EXEC));
    assert!(control.lines().any(|l| l.starts_with("Replaces: ") && l.ends_with(TERMINAL_EXEC)));
    let packages = include_str!("../../../packages.txt");
    for other in [TERMINAL_EXEC, "gnome-terminal", "ptyxis"] {
        assert!(!packages.lines().any(|l| l.split_whitespace().next() == Some(other)), "{other} is asked for again");
    }
}

fn app_with_icon(icon: &str) -> Entry {
    Entry { id: "org.x.Gh.desktop".into(), name: "Gh".into(), icon: Some(icon.into()), exec: "g".into(), try_exec: None,
        wm_class: String::new(), program: "g".into(), kinds: Vec::new(), path: PathBuf::new(), category: "", keywords: Vec::new(),
        flatpak: None, appimage: None, terminal: false }
}

#[test]
fn an_icon_file_that_cannot_be_drawn_gives_the_generic_icon_never_a_blank() {
    let beside = std::env::current_exe().unwrap().parent().unwrap().join("share");
    let dir = beside.join(format!("trindle-undrawable-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let make = |name: &str, bytes: &[u8]| { let p = dir.join(name); std::fs::write(&p, bytes).unwrap(); p.to_string_lossy().into_owned() };
    let empty = make("empty.png", b"");
    let garbage = make("garbage.png", b"this is not a picture");
    let broken_svg = make("broken.svg", b"<svg");
    let clear = dir.join("clear.png");
    image::RgbaImage::new(8, 8).save(&clear).unwrap();
    let good = dir.join("good.png");
    image::RgbaImage::from_pixel(8, 8, image::Rgba([200, 10, 10, 255])).save(&good).unwrap();
    let missing = dir.join("missing.png").to_string_lossy().into_owned();
    let generic = generic_icon_for("org.x.Gh", "Gh");
    for bad in [empty, garbage, broken_svg, clear.to_string_lossy().into_owned(), missing] {
        let out = with_existing_icons(vec![app_with_icon(&bad)]);
        assert_eq!(out[0].icon.as_deref(), Some(generic.as_str()), "{bad}");
        assert_eq!(window_icon(Some(&app_with_icon(&bad)), "x"), generic, "{bad}");
    }
    let good = good.to_string_lossy().into_owned();
    assert_eq!(with_existing_icons(vec![app_with_icon(&good)])[0].icon.as_deref(), Some(good.as_str()));
    let _ = std::fs::remove_dir_all(&dir);
    let far = std::env::temp_dir().join(format!("trindle-far-icon-{}.png", std::process::id()));
    image::RgbaImage::from_pixel(8, 8, image::Rgba([200, 10, 10, 255])).save(&far).unwrap();
    if !crate::common::files::own_place(&far) {
        let far_name = far.to_string_lossy().into_owned();
        assert_eq!(with_existing_icons(vec![app_with_icon(&far_name)])[0].icon.as_deref(), Some(far_name.as_str()));
    }
    let _ = std::fs::remove_file(&far);
}

#[test]
fn every_place_that_draws_an_apps_icons_asks_whether_each_shows() {
    let mut files = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() { walk(&p, out) } else if p.extension().is_some_and(|x| x == "rs") { out.push(p) }
        }
    }
    for (src, _) in crate::common::source::trees() {
        walk(&src, &mut files);
    }
    for p in files {
        let text = std::fs::read_to_string(&p).unwrap();
        let code = text.split("#[cfg(test)]").next().unwrap();
        for (n, line) in code.lines().enumerate() {
            let at = format!("{}:{}", p.display(), n + 1);
            if p.ends_with("common/apps.rs") { continue; }
            assert!(!(line.contains(".any(|n|") && line.contains("icons.draw(")), "{at}: draw a list of icons with common::apps::draw_first, which skips one that would show nothing");
            assert!(!(line.contains("icons.find(") && line.contains("icon_that_exists")), "{at}: ask common::apps::shows, not whether a file is there");
            assert!(!line.contains("fn file_icon"), "{at}: a picture file is drawn by the icon lookup, which reads SVG too");
        }
    }
}

#[test]
fn whether_an_icon_shows_is_kept_by_the_file_found_never_by_the_lookup_it_came_from() {
    let picture = |alpha: u8| {
        let mut px = tiny_skia::Pixmap::new(4, 4).unwrap();
        px.fill(tiny_skia::Color::from_rgba8(200, 10, 10, alpha));
        Some(std::rc::Rc::new(px))
    };
    let name = format!("org.example.Kept{}", std::process::id());
    let blank_theme = || Some(PathBuf::from("/usr/share/icons/Blank/32x32/apps/kept.png"));
    let good_theme = || Some(PathBuf::from("/usr/share/icons/Good/32x32/apps/kept.png"));
    assert!(!shows_by(&name, 32, 1, blank_theme, || picture(0)));
    assert!(shows_by(&name, 32, 1, good_theme, || picture(255)), "the old theme's answer came back for a new one");
    assert!(!shows_by(&name, 32, 1, blank_theme, || panic!("drawn again")));
    assert!(shows_by(&name, 32, 1, good_theme, || panic!("drawn again")));
}

fn drawn(side: u32, paint: impl Fn(u32, u32) -> [u8; 4]) -> Option<std::rc::Rc<tiny_skia::Pixmap>> {
    let mut px = tiny_skia::Pixmap::new(side, side).unwrap();
    for y in 0..side {
        for x in 0..side {
            let [r, g, b, a] = paint(x, y);
            px.pixels_mut()[(y * side + x) as usize] = tiny_skia::ColorU8::from_rgba(r, g, b, a).premultiply();
        }
    }
    Some(std::rc::Rc::new(px))
}

fn inside(x: u32, y: u32, side: u32, radius: f32) -> bool {
    let (dx, dy) = (x as f32 + 0.5 - side as f32 / 2.0, y as f32 + 0.5 - side as f32 / 2.0);
    (dx * dx + dy * dy).sqrt() <= radius
}

#[test]
fn a_picture_that_would_draw_as_blank_is_no_icon_and_a_real_one_is() {
    const WHITE: [u8; 4] = [255, 255, 255, 255];
    const NONE: [u8; 4] = [0, 0, 0, 0];
    let blank: Vec<(&str, Box<dyn Fn(u32, u32) -> [u8; 4]>)> = vec![
        ("clear", Box::new(|_, _| NONE)),
        ("almost clear", Box::new(|_, _| [255, 255, 255, 10])),
        ("one speck", Box::new(|x, y| if (x, y) == (20, 20) { WHITE } else { NONE })),
        ("a plain white disc", Box::new(|x, y| if inside(x, y, 48, 23.0) { WHITE } else { NONE })),
        ("a plain white tile", Box::new(|_, _| WHITE)),
    ];
    let shown: Vec<(&str, Box<dyn Fn(u32, u32) -> [u8; 4]>)> = vec![
        ("a plain red tile", Box::new(|_, _| [200, 10, 10, 255])),
        ("a white ring", Box::new(|x, y| if inside(x, y, 48, 22.0) && !inside(x, y, 48, 17.0) { WHITE } else { NONE })),
        ("a white glyph", Box::new(|x, y| if (20..28).contains(&x) || (20..28).contains(&y) { WHITE } else { NONE })),
        ("a disc with a dot on it", Box::new(|x, y| if inside(x, y, 48, 8.0) { [20, 60, 200, 255] } else if inside(x, y, 48, 23.0) { WHITE } else { NONE })),
    ];
    let theme = || Some(PathBuf::from("/usr/share/icons/Made/48x48/apps/made-up.png"));
    for (n, (what, paint)) in blank.iter().enumerate() {
        assert!(!shows_by(&format!("made-up-blank-{n}"), 48, 1, theme, || drawn(48, paint)), "{what} shows as a blank, so it is no icon");
    }
    for (n, (what, paint)) in shown.iter().enumerate() {
        assert!(shows_by(&format!("made-up-shown-{n}"), 48, 1, theme, || drawn(48, paint)), "{what} draws something");
    }
}

#[test]
fn a_letter_badge_an_older_icons_program_made_is_no_icon() {
    let beside = std::env::current_exe().unwrap().parent().unwrap().join("share");
    let dir = beside.join(format!("trindle-old-badge-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let old = dir.join("trindle-app-made-up.svg");
    std::fs::write(&old, "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"48\" viewBox=\"0 0 48 48\">\n<!-- made by trindle-icons -->\n\
        <circle cx=\"24\" cy=\"23\" r=\"19.5\" fill=\"#ffffff\"/>\n<text x=\"24\" y=\"30\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"20\" \
        font-weight=\"bold\" fill=\"#e74c3c\">M</text>\n</svg>\n").unwrap();
    let name = old.to_string_lossy().into_owned();
    let generic = generic_icon_for("org.x.Gh", "Gh");
    assert_eq!(with_existing_icons(vec![app_with_icon(&name)])[0].icon.as_deref(), Some(generic.as_str()));
    assert_eq!(window_icon(Some(&app_with_icon(&name)), "x"), generic);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn no_place_decides_an_apps_picture_by_whether_its_file_is_there() {
    for (what, text) in [("settings/panels/startup.rs", include_str!("../../settings/panels/startup.rs"))] {
        let code = text.split("#[cfg(test)]").next().unwrap();
        for (n, line) in code.lines().enumerate() {
            assert!(!(line.contains("icons.find(") && line.contains(".is_none()")), "{what}:{}: ask common::apps::shows, a file that is there can still draw nothing", n + 1);
        }
    }
}

#[test]
fn a_launcher_kept_out_of_menus_that_opens_a_kind_is_among_its_openers() {
    use crate::common::keyfile::KeyFile;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (langs, desk) = (locale_names("en_GB.UTF-8"), vec!["Trindle".to_string()]);
    let read = |name: &str, openers: bool| {
        let path = root.join("share/applications").join(name);
        entry_from(name, &path, &KeyFile::load(&path).unwrap(), &langs, &desk, |_| true, openers)
    };
    let archiver = |id: &str, name: &str| Entry { id: id.into(), name: name.into(), icon: None, exec: "a %f".into(), try_exec: None,
        wm_class: String::new(), program: "a".into(), kinds: ["application/vnd.debian.binary-package", "application/x-archive"].map(String::from).into(),
        path: PathBuf::new(), category: "utilities", keywords: Vec::new(), flatpak: Some("org.example.Ark".into()), appimage: None, terminal: false };
    let dir = std::env::temp_dir().join(format!("trindle-deb-open-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (shipped, mine) = (root.join("system/xdg/trindle-mimeapps.list"), dir.join("mimeapps.list"));
    let deb = "application/vnd.debian.binary-package";
    let of = |entry: Entry| vec![archiver("org.example.Ark.desktop", "Ark"), archiver("org.example.PeaZip.desktop", "PeaZip"), entry];
    for (id, kind) in [("trindle-deb.desktop", deb), ("trindle-flatpak.desktop", "application/vnd.flatpak.ref")] {
        assert!(read(id, false).is_none(), "{id} is kept out of the lists of apps");
        let own = read(id, true).unwrap_or_else(|| panic!("{id} is an opener"));
        assert!(opens(&own, kind));
        assert!(openers_of(&of(own.clone()), kind).iter().any(|e| e.id == id), "{id} is offered under Open with");
    }
    for f in std::fs::read_dir(root.join("share/applications")).unwrap().flatten() {
        let name = f.file_name().to_string_lossy().to_string();
        let hidden = read(&name, false).is_none() && read(&name, true).is_some();
        assert!(!hidden || ["trindle-deb.desktop", "trindle-flatpak.desktop"].contains(&name.as_str()), "{name} is covered above");
    }
    let all = of(read("trindle-deb.desktop", true).unwrap());
    let chosen = |lists: &[&Path]| chosen_in(&lists.iter().map(|p| p.to_path_buf()).collect::<Vec<_>>(), &all, deb).map(|e| e.id);
    assert_eq!(chosen(&[&mine, &shipped]).as_deref(), Some("trindle-deb.desktop"), "the installer is the default");
    assert_eq!(chosen(&[]).as_deref(), Some("trindle-deb.desktop"), "with no list at all it still comes first");
    std::fs::write(&mine, format!("[Added Associations]\n{deb}=org.example.Ark.desktop;\n")).unwrap();
    assert_eq!(chosen(&[&mine, &shipped]).as_deref(), Some("trindle-deb.desktop"), "an added app is not the default");
    assert_eq!(chosen(&[&mine]).as_deref(), Some("org.example.Ark.desktop"), "with no default anywhere the added app opens it");
    std::fs::write(&mine, format!("[Default Applications]\n{deb}=org.example.Ark.desktop;\n")).unwrap();
    assert_eq!(chosen(&[&mine, &shipped]).as_deref(), Some("org.example.Ark.desktop"));
    assert!(choose_opener_in(&mine, "trindle-deb.desktop", &[deb]).is_ok());
    assert_eq!(chosen(&[&mine, &shipped]).as_deref(), Some("trindle-deb.desktop"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_plugins_launcher_is_started_handed_the_desktops_connection() {
    let dir = crate::common::files::private_temp("plugin-launcher").unwrap();
    let ours = dir.join("trindle-plugin");
    std::os::unix::fs::symlink(std::env::current_exe().unwrap(), &ours).unwrap();
    let theirs = dir.join("other").join("trindle-plugin");
    std::fs::create_dir_all(theirs.parent().unwrap()).unwrap();
    std::fs::copy("/bin/true", &theirs).unwrap();
    let handed_for = |argv0: &Path| {
        let name = argv0.display().to_string();
        let (command, _) = started_as(&[name.clone(), "run".into(), "org.example.app".into(), "ring".into()]);
        assert_eq!(command.get_args().collect::<Vec<_>>(), ["run", "org.example.app", "ring"]);
        crate::common::handed::HANDED_FOR.lock().unwrap().contains(&name)
    };
    assert!(handed_for(&ours), "a plugin's launcher was started with no connection of the desktop's own");
    assert!(!handed_for(&theirs), "another program file named as Trindle's part was handed one");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_launcher_login_starts_is_handed_the_desktops_connection() {
    let dir = crate::common::files::private_temp("login-launcher").unwrap();
    let ours = dir.join("trindle-plugin");
    std::os::unix::fs::symlink(std::env::current_exe().unwrap(), &ours).unwrap();
    let path = dir.join("org.example.app.desktop");
    std::fs::write(&path, format!("[Desktop Entry]\nType=Application\nName=a\nExec={} run org.example.app ring\n", ours.display())).unwrap();
    let (command, _) = file_command(&path).unwrap();
    assert_eq!(command.get_args().collect::<Vec<_>>(), ["run", "org.example.app", "ring"]);
    assert!(crate::common::handed::HANDED_FOR.lock().unwrap().contains(&ours.display().to_string()), "a launcher login starts was handed no connection");
    assert!(crate::common::handed::HANDED_UNASKED.lock().unwrap().contains(&ours.display().to_string()), "a launcher nobody pressed for was handed one as if pressed");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_launcher_with_words_the_ring_would_not_start_is_handed_nothing() {
    let dir = crate::common::files::private_temp("login-launcher-refused").unwrap();
    for (name, words) in [("trindle-plugin", "run org.example.typer shortcut"), ("trindle-plugin", "run org.example.typer menu"), ("trindle-ring", "--say lock")] {
        let sub = dir.join(words.replace(' ', "-"));
        std::fs::create_dir_all(&sub).unwrap();
        let ours = sub.join(name);
        std::os::unix::fs::symlink(std::env::current_exe().unwrap(), &ours).unwrap();
        let path = sub.join("org.example.app.desktop");
        std::fs::write(&path, format!("[Desktop Entry]\nType=Application\nName=a\nExec={} {words}\n", ours.display())).unwrap();
        let (command, kept) = file_command(&path).unwrap();
        assert_eq!(command.get_args().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" "), words);
        assert!(kept.is_empty() && !crate::common::handed::HANDED_FOR.lock().unwrap().contains(&ours.display().to_string()),
            "a launcher saying {name} {words} was handed the desktop's connection");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
