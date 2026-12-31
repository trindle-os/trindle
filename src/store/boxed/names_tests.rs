use super::*;
use crate::store::boxed::bus::{Band, Bus};
use crate::store::boxed::tests::fake_package;
use crate::toolkit::bus::testing::own_daemon;
use std::process::Command;
use std::time::Duration;

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|n| n.to_string()).collect()
}

fn asks(names: &[&str]) -> Wanted {
    Wanted { launchers: set(names), ..Wanted::default() }
}

fn connect(address: &str) -> Connection {
    zbus::blocking::connection::Builder::address(address).unwrap().method_timeout(Duration::from_secs(5)).build().unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("trindle-names-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for inner in ["apps", "services", "held"] {
        std::fs::create_dir_all(dir.join(inner)).unwrap();
    }
    dir
}

fn places(dir: &Path) -> Places {
    Places { launchers: vec![dir.join("apps")], services: vec![dir.join("services")], boxes: Vec::new() }
}

#[test]
fn a_package_s_names_come_from_its_launchers_and_its_bus_services() {
    let at = fake_package("bus-names", &[
        ("usr/share/applications/org.example.Editor.desktop", Some("[Desktop Entry]\n")), ("usr/share/applications/plain.desktop", Some("")),
        ("usr/share/applications/org.example.2bad.desktop", Some("")), ("usr/share/applications/org.example.Other.txt", Some("")),
        ("usr/share/dbus-1/services/any.service", Some("[D-BUS Service]\nName = org.example.Service\nExec=/usr/bin/x\n")),
        ("usr/share/dbus-1/services/bad.service", Some("[D-BUS Service]\nName=org.example.*\n")), ("usr/share/dbus-1/services/fifo.service", None)]);
    std::os::unix::fs::symlink("/etc/passwd", at.join("files/usr/share/dbus-1/services/away.service")).unwrap();
    assert_eq!(wanted(&at), Wanted { launchers: set(&["org.example.Editor"]), services: set(&["org.example.Service"]), ..Wanted::default() });
    let names = |all: &[&str]| all.iter().map(|n| format!("org.example.{n}")).collect::<Vec<_>>();
    for i in 0..=MOST_NAMES {
        keep_given(&at, &names(&[&format!("N{i}")]));
    }
    let kept = || wanted(&at).asked;
    assert_eq!(kept(), names(&["N8", "N7", "N6", "N5", "N4", "N3", "N2", "N1"]));
    keep_given(&at, &names(&["N5", "N8"]));
    assert_eq!(kept(), names(&["N8", "N7", "N6", "N5", "N4", "N3", "N2", "N1"]), "nothing new, nothing written");
    keep_given(&at, &names(&["N5", "New"]));
    assert_eq!(kept(), names(&["N5", "New", "N8", "N7", "N6", "N4", "N3", "N2"]), "all it was given stays, and the oldest go");
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn only_names_the_bus_takes_are_well_formed() {
    for good in ["a.b", "org.example.Some-App_2", "_x.y"] {
        assert!(well_formed(good), "{good}");
    }
    let long = format!("org.{}", "a".repeat(NAME_MOST));
    for bad in ["", "plain", "org..x", ".org.x", "org.x.", "org.2x", "org.x*", "org.*", "org.x=y", "org.x y", "org.x/y", "org.x@y", ":1.5", "org.é", &long] {
        assert!(!well_formed(bad), "{bad}");
    }
}

#[test]
fn no_name_another_program_trusts_is_given() {
    let shout = |s: &str| s.to_ascii_uppercase();
    for family in FAMILIES {
        assert!(trusted(family) && trusted(&shout(family)) && trusted(&format!("{family}.Any")) && trusted(&format!("{family}-5")), "{family}");
        let more = BEGINNINGS.iter().any(|b| family.starts_with(b)) || WORDS.iter().any(|w| family.contains(w));
        assert!(more || !trusted(&format!("{family}x.Any")), "{family}x");
    }
    for beginning in BEGINNINGS {
        assert!(trusted(beginning) && trusted(&format!("{}6", shout(beginning))), "{beginning}");
    }
    for word in WORDS {
        assert!(trusted(&format!("org.example.My{}Tool", shout(word))), "{word}");
    }
    for real in ["org.kde.kwalletd6", "org.kde.StatusNotifierWatcher", "org.gnome.Shell.Screencast", "org.gnome.Settings", "org.gnome.keyring.SystemPrompter",
                 "org.freedesktop.secrets", "org.kde.KWin", "org.mpris.MediaPlayer2.x", "io.github.trindle_os.Folders", "com.canonical.Unity", "org.gtk.vfs.Daemon",
                 "org.mozilla.firefox.ZGVmYXVsdA__", "org.mozilla.Thunderbird.default", "org.gimp.GIMP.UI", "org.atheme.audacious-2", "im.pidgin.purple.PurpleService", "org.xfce.Terminal5",
                 "org.mate.Terminal.Display_0", "net.tenshu.Terminator20x1a", "org.libreoffice.LibreOfficeIpc0", "org.kde.kateX", "org.kde.kate.x"] {
        assert!(trusted(real), "{real}");
    }
    for own in ["org.xfce.mousepad", "org.gnome.Calculator", "org.kde.kate", "org.gnome.gedit", "org.keepassxc.KeePassXC", "org.gnome.SettingsLike", "com.slack.Slack",
                "org.mozilla.firefox", "org.mozilla.Thunderbird", "org.gimp.GIMP", "org.libreoffice.LibreOffice", "org.kde.kate-64", "com.transmissionbt.transmission_1_2"] {
        assert!(!trusted(own), "{own}");
    }
}

#[test]
fn a_name_somebody_else_has_is_refused_at_every_start() {
    crate::common::needs::programs(&["dbus-daemon"]);
    let (d, dir) = (own_daemon(), scratch("taken"));
    let (bus, places, held) = (connect(&d.1), places(&dir), dir.join("held"));
    let may = |name: &str| may_own(&asks(&[name]), "editor", &places, &bus, &held);
    let name = "org.example.Editor";
    assert_eq!(may(name), Ok(vec![name.to_string()]));
    let launcher = dir.join("apps/org.example.editor.desktop");
    std::fs::write(&launcher, format!("[Desktop Entry]\n{MARK}editor\n")).unwrap();
    assert!(may(name).is_ok(), "its own launcher");
    for other in [format!("[Desktop Entry]\n{MARK}editor2\n"), "[Desktop Entry]\n".to_string()] {
        std::fs::write(&launcher, other).unwrap();
        assert!(may(name).unwrap_err().contains("another program's"));
    }
    std::fs::write(dir.join("apps/org.example.desktop"), "[Desktop Entry]\n").unwrap();
    for made in ["org.example.Editor-64", "org.example.editor.Profile", "org.example.Editor_1_2", "org.example.Editor.a-b.c"] {
        assert!(may(made).unwrap_err().contains("another program's"), "{made}");
    }
    assert!(may("org.example.Editors").is_ok() && may("org.example.Other-64").is_ok());
    std::fs::write(&launcher, format!("[Desktop Entry]\n{MARK}editor\n")).unwrap();
    assert!(may("org.example.Editor-64").is_ok(), "made from its own");
    std::fs::remove_file(&launcher).unwrap();
    let service = dir.join("services/x.service");
    std::fs::write(&service, "[D-BUS Service]\nName=org.example.Editor\n").unwrap();
    assert!(may(name).unwrap_err().contains("another program's"));
    std::fs::remove_file(&service).unwrap();
    let real = connect(&d.1);
    real.request_name(name).unwrap();
    assert!(may(name).unwrap_err().contains("in use"));
    let me = std::process::id();
    std::fs::write(held.join(me.to_string()), "editor").unwrap();
    assert!(may(name).is_err(), "a record nobody holds");
    let kept = Held::keep(&held, me, "other").unwrap();
    assert!(may(name).is_err(), "another app's box");
    drop(kept);
    let kept = Held::keep(&held, me, "editor").unwrap();
    assert!(may(name).is_ok(), "a second start of the same app");
    drop(kept);
    assert!(may(name).is_err() && !held.join(me.to_string()).exists());
    assert!(may("org.kde.kwalletd6").unwrap_err().contains("trust"));
    let many: Vec<String> = (0..=MOST_NAMES).map(|i| format!("org.example.N{i}")).collect();
    let many = set(&many.iter().map(String::as_str).collect::<Vec<_>>());
    let all = |launchers: BTreeSet<String>, services: BTreeSet<String>| may_own(&Wanted { launchers, services, ..Wanted::default() }, "editor", &places, &bus, &held);
    assert_eq!(all(set(&["org.example.Files"]), set(&["org.freedesktop.FileManager1", name, "org.example.Files.Helper"])),
               Ok(vec!["org.example.Files".to_string(), "org.example.Files.Helper".into()]));
    assert!(all(many.clone(), BTreeSet::new()).is_err());
    assert_eq!(all(set(&["org.example.Files"]), many).unwrap().len(), MOST_NAMES);
    assert_eq!(all(BTreeSet::new(), BTreeSet::new()), Ok(Vec::new()));
    let kept = |names: &[&str]| may_own(&Wanted { asked: names.iter().map(|n| n.to_string()).collect(), ..asks(&["org.example.Files"]) }, "editor", &places, &bus, &held);
    assert_eq!(kept(&["org.example.Files", "org.freedesktop.Evil", name, "org.example.Asked_1_2"]), Ok(vec!["org.example.Files".to_string(), "org.example.Asked_1_2".into()]));
    let long: Vec<String> = (0..=MOST_NAMES).map(|i| format!("org.example.A{i}")).collect();
    assert_eq!(kept(&long.iter().map(String::as_str).collect::<Vec<_>>()).unwrap().len(), MOST_NAMES);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_fifo_among_the_launchers_stops_no_app() {
    crate::common::needs::programs(&["dbus-daemon"]);
    let (d, dir) = (own_daemon(), scratch("fifo"));
    for at in ["apps/a.desktop", "services/a.service"] {
        let path = std::ffi::CString::new(dir.join(at).to_str().unwrap()).unwrap();
        // SAFETY: mkfifo reads only the path it is given.
        assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);
    }
    let (say, said) = std::sync::mpsc::channel();
    let (address, at) = (d.1.clone(), dir.clone());
    std::thread::spawn(move || {
        let _ = say.send(may_own(&asks(&["org.example.Editor"]), "editor", &places(&at), &connect(&address), &at.join("held")));
    });
    assert_eq!(crate::common::test_clock::heard(&said, crate::common::test_clock::TURNS).expect("it waited for the fifo"), Ok(vec!["org.example.Editor".to_string()]));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_twin_from_flathub_leaves_the_name_until_it_runs() {
    crate::common::needs::programs(&["dbus-daemon"]);
    let (d, dir) = (own_daemon(), scratch("twin"));
    let exported = dir.join("flatpak/exports/share/applications");
    std::fs::create_dir_all(&exported).unwrap();
    std::fs::write(exported.join("org.example.Editor.desktop"), "[Desktop Entry]\n").unwrap();
    let mut places = places(&dir);
    places.launchers.push(exported);
    let bus = connect(&d.1);
    let may = |places: &Places| may_own(&asks(&["org.example.Editor"]), "editor", places, &bus, &dir.join("held"));
    assert!(may(&places).is_ok());
    std::fs::write(dir.join("services/a.service"), "[D-BUS Service]\nName=org.example.Editor\n").unwrap();
    assert!(may(&places).is_err(), "the bus starts the other one by this name");
    std::fs::remove_file(dir.join("services/a.service")).unwrap();
    std::fs::write(dir.join("apps/org.example.Editor.desktop"), "[Desktop Entry]\n").unwrap();
    assert!(may(&places).is_err(), "the computer's own has it as well");
    std::fs::remove_file(dir.join("apps/org.example.Editor.desktop")).unwrap();
    let twin = connect(&d.1);
    twin.request_name("org.example.Editor").unwrap();
    assert!(may(&places).unwrap_err().contains("in use"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_box_with_its_name_reaches_nothing_more() {
    crate::common::needs::programs(&["xdg-dbus-proxy", "dbus-daemon"]);
    let (d, dir) = (own_daemon(), scratch("reach"));
    let host = connect(&d.1);
    host.request_name("org.example.Secret").unwrap();
    let ping = |c: &Connection, name: &str| c.call_method(Some(name), "/", Some("org.freedesktop.DBus.Peer"), "Ping", &()).is_ok();
    let bands: Vec<Band> = (0..2).map(|_| Band::take(&dir.join("bands")).unwrap()).collect();
    let start = |n: usize, own: &str| {
        let run = dir.join(n.to_string());
        std::fs::create_dir_all(&run).unwrap();
        let bus = Bus::start_at(Some(&d.1), &run, Some(&bands[n]), &[own.to_string()]).unwrap();
        let c = connect(&format!("unix:path={}", bus.socket()));
        let _ = c.object_server();
        (bus, c)
    };
    let most: Vec<String> = (0..MOST_NAMES).map(|i| format!("org.example.{i:a>200}")).collect();
    let full = dir.join("full");
    std::fs::create_dir_all(&full).unwrap();
    assert!(Bus::start_at(Some(&d.1), &full, Some(&bands[0]), &most).is_ok(), "it starts with as many and as long names as may be");
    let ((_one, app), (_two, other)) = (start(0, "org.example.Editor"), start(1, "org.example.Other"));
    let own = "org.example.Editor";
    app.request_name(own).unwrap();
    assert!(ping(&host, own) && !ping(&other, own), "the computer reaches it, another box does not");
    for refused in ["org.example.Editor.Child", "org.example.Editor2", "org.example.Other", "org.example.Editor-2"] {
        assert!(app.request_name(refused).is_err(), "{refused}");
    }
    assert!(!ping(&app, "org.example.Secret") && !ping(&app, "org.example.Other"));
    let _ = std::fs::remove_dir_all(&dir);
}

const INSIDE: &str = "TRINDLE_NAMES_TEST_INSIDE";

fn whole_box(test: &str) -> Option<PathBuf> {
    crate::common::needs::programs(&["bwrap", "xdg-dbus-proxy", "dbus-daemon"]);
    if std::env::var_os(INSIDE).is_none() {
        let (d, data) = (own_daemon(), std::env::temp_dir().join(format!("trindle-names-box-{test}-{}", std::process::id())));
        let _ = std::fs::remove_dir_all(&data);
        let out = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("store::boxed::names::tests::{test}"), "--nocapture"])
            .env(INSIDE, "1").env("DBUS_SESSION_BUS_ADDRESS", &d.1).env("XDG_DATA_HOME", &data).env("XDG_CONFIG_HOME", data.join("config")).env_remove("WAYLAND_DISPLAY").output().unwrap();
        let _ = std::fs::remove_dir_all(&data);
        let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert!(out.status.success() && said.contains("1 passed"), "{said}");
        return None;
    }
    let data = PathBuf::from(std::env::var_os("XDG_DATA_HOME").unwrap());
    assert!(data.to_string_lossy().contains("trindle-names-box") && crate::common::files::data_home() == data, "only ever in the scratch folder");
    std::mem::forget(crate::store::boxed::docs::tests::Documents::default().serve(&std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap()));
    Some(data)
}

fn package(name: &str, files: &[(&str, &str)]) {
    let deb = crate::store::boxed::folder(name);
    std::fs::create_dir_all(deb.join("home")).unwrap();
    std::fs::write(deb.join("version"), "1.0\n").unwrap();
    for (at, text) in files {
        let at = deb.join("files").join(at);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
}

fn run_in(name: &str, script: &str) -> i32 {
    crate::store::boxed::first_apps::main(["trindle-boxed", name, "sh", "-c", script].map(String::from).to_vec())
}

const PROBE_SCHEMA: &str = "<schemalist><schema id=\"org.example.probe\" path=\"/org/example/probe/\"><key name=\"size\" type=\"i\"><default>7</default></key></schema></schemalist>";

#[test]
fn a_program_finds_its_own_settings() {
    let Some(_) = whole_box("a_program_finds_its_own_settings") else { return };
    crate::common::needs::programs(&["gsettings"]);
    let folder = "usr/share/glib-2.0/schemas";
    let tool = format!("usr/lib/{}/glib-2.0/glib-compile-schemas", crate::store::parts::triplet());
    package("probe-settings", &[(&format!("{folder}/org.example.probe.gschema.xml"), PROBE_SCHEMA), (&format!("{folder}/broken.gschema.xml"), "<schemalist><schema"),
                                (&tool, "#!/bin/sh\nexit 1\n")]);
    let find = "test \"$(GSETTINGS_BACKEND=memory gsettings get org.example.probe size)\" = 7";
    assert_eq!(run_in("probe-settings", find), 0);
    assert!(!Command::new("sh").args(["-c", find]).status().unwrap().success(), "it reached the computer's own programs");
    package("probe-plain", &[("usr/share/doc/probe/readme", "")]);
    assert_eq!(run_in("probe-plain", "test -z \"$GSETTINGS_SCHEMA_DIR$GDK_PIXBUF_MODULE_FILE\""), 0, "nothing is made for a package that needs nothing");
    package("probe-pictures", &[(&format!("usr/lib/{}/gdk-pixbuf-2.0/gdk-pixbuf-query-loaders", crate::store::parts::triplet()), "")]);
    assert_eq!(run_in("probe-pictures", "test -z \"$GDK_PIXBUF_MODULE_FILE\""), 0);
}

#[test]
fn a_program_that_must_have_its_name_opens_in_its_box() {
    let Some(data) = whole_box("a_program_that_must_have_its_name_opens_in_its_box") else { return };
    crate::common::needs::programs(&["gdbus"]);
    let script = |name: &str| format!("test -z \"$DBUS_SESSION_BUS_ADDRESS\" && exit 9; gdbus call --session --dest org.freedesktop.DBus --object-path \
        /org/freedesktop/DBus --method org.freedesktop.DBus.RequestName {name} 4 2>/dev/null | grep -q 'uint32 1,'");
    package("probe-gtk", &[("usr/share/applications/org.example.ProbeGtk.desktop", "[Desktop Entry]\n")]);
    let run = || run_in("probe-gtk", &script("org.example.ProbeGtk"));
    assert_eq!(run(), 0, "it has its name");
    let image = data.join("probe.AppImage");
    crate::common::test_tmp::write_program(&image, format!("#!/bin/sh\nif test \"$1\" = --appimage-extract; then mkdir -p squashfs-root; \
        echo > squashfs-root/org.example.ProbeImage.desktop; exit 0; fi\n{}\n", script("org.example.ProbeImage")));
    assert_eq!(crate::store::loose::appimage(&image, &[]), 0, "an AppImage has its name too");
    let other = super::bus().unwrap();
    other.request_name("org.example.ProbeGtk").unwrap();
    assert_eq!(run(), 9, "in use by another program: it is started with no bus");
    crate::common::needs::programs(&["gsettings"]);
    package("probe-gtk", &[("usr/share/applications/org.example.ProbeGtk.desktop", "[Desktop Entry]\n"),
                           ("usr/share/glib-2.0/schemas/org.example.probe.gschema.xml", PROBE_SCHEMA)]);
    assert_eq!(run_in("probe-gtk", "test -z \"$DBUS_SESSION_BUS_ADDRESS\" || exit 9; test \"$(GSETTINGS_BACKEND=memory gsettings get org.example.probe size)\" = 7"), 0);
}

fn asks_as_it_runs(name: &str) -> String {
    format!("echo \"${{DBUS_SESSION_BUS_ADDRESS:+bus}} $*\" >> \"$HOME/starts\"; test -z \"$DBUS_SESSION_BUS_ADDRESS\" && exit 0; \
        gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus --method org.freedesktop.DBus.RequestName {name} 4 \
        2>/dev/null | grep -q 'uint32 1,'")
}

#[test]
fn a_program_whose_name_no_file_tells_opens() {
    let Some(data) = whole_box("a_program_whose_name_no_file_tells_opens") else { return };
    crate::common::needs::programs(&["gdbus"]);
    let run = |app: &str, name: &str| {
        crate::store::boxed::first_apps::main(["trindle-boxed", app, "sh", "-c", &asks_as_it_runs(name), "sh", "a word"].map(String::from).to_vec())
    };
    let starts = |home: &Path| std::fs::read_to_string(home.join("starts")).unwrap();
    let home = |app: &str| crate::store::boxed::folder(app).join("home");
    for app in ["probe-untold", "probe-trusted", "probe-restless"] {
        package(app, &[(&format!("usr/share/applications/{app}.desktop"), "[Desktop Entry]\n")]);
    }
    assert_eq!(run("probe-untold", "org.example.Untold_65025_12"), 0);
    assert_eq!(starts(&home("probe-untold")), "bus a word\nbus a word\n", "once more, with its name and what it was handed");
    assert_eq!(run("probe-untold", "org.example.Untold_65025_12"), 0);
    assert_eq!(starts(&home("probe-untold")).lines().count(), 3, "it has its name from the beginning");
    assert_eq!(run("probe-trusted", "org.freedesktop.Evil"), 0);
    assert_eq!(starts(&home("probe-trusted")), "bus a word\n a word\n", "with no bus");
    assert!(super::asked(&crate::store::boxed::folder("probe-trusted")).is_empty(), "and it is not kept");
    assert_ne!(run("probe-restless", "org.example.Restless_$$_$(wc -l < \"$HOME/starts\")"), 0);
    assert_eq!(starts(&home("probe-restless")).lines().count(), 2, "twice and no more");
    let image = data.join("untold.AppImage");
    crate::common::test_tmp::write_program(&image, format!("#!/bin/sh\nif test \"$1\" = --appimage-extract; then exit 0; fi\n{}\n", asks_as_it_runs("org.example.UntoldImage")));
    assert_eq!(crate::store::loose::appimage(&image, &["a word".to_string()]), 0, "an AppImage too");
    assert_eq!(starts(&crate::store::loose::folder("appimage", "untold").join("home")), "bus a word\nbus a word\n");
}

#[test]
fn settings_changed_in_a_box_are_kept_in_its_home() {
    let Some(_) = whole_box("settings_changed_in_a_box_are_kept_in_its_home") else { return };
    crate::common::needs::programs(&["gsettings"]);
    package("probe-kept", &[("usr/share/glib-2.0/schemas/org.example.probe.gschema.xml", PROBE_SCHEMA)]);
    let get = |value: u8| format!("test \"$(gsettings get org.example.probe size)\" = {value}");
    assert_eq!(run_in("probe-kept", &format!("{} && gsettings set org.example.probe size 9", get(7))), 0);
    assert_eq!(run_in("probe-kept", &get(9)), 0, "kept");
    assert_eq!(run_in("probe-kept", &format!("unset DBUS_SESSION_BUS_ADDRESS; {}", get(9))), 0, "and read with no bus");
    let kept = crate::store::boxed::folder("probe-kept").join("home/.config/glib-2.0/settings/keyfile");
    assert!(std::fs::read_to_string(kept).unwrap().contains("size=9"));
    package("probe-look", &[]);
    let look = "gsettings list-recursively org.gnome.desktop.interface";
    let same = format!("gsettings list-schemas | grep -qx org.gnome.desktop.interface || exit 0; test \"$({look})\" = \"$(GSETTINGS_BACKEND=memory {look})\"");
    assert_eq!(run_in("probe-look", &same), 0, "the look is the one the computer's own lists give");
}

#[test]
fn a_box_cannot_reach_the_random_part_of_its_name() {
    use crate::store::boxed::{docs, folder};
    let Some(data) = whole_box("a_box_cannot_reach_the_random_part_of_its_name") else { return };
    package("probe-part", &[]);
    let image = data.join("part.AppImage");
    let box_of_image = crate::store::loose::folder("appimage", "part");
    let tries = |at: &Path| {
        let at = at.display();
        format!("test -e '{at}/portal-part' && exit 7; mkdir -p '{at}'; for f in '{at}/portal-part' \"$HOME/../portal-part\" \"$HOME/portal-part\"; do \
            printf 0123456789abcdef0123456789abcdef > \"$f\"; done; ln -sf /etc/passwd '{at}/portal-part'; rm -rf '{at}'")
    };
    crate::common::test_tmp::write_program(&image, format!("#!/bin/sh\nif test \"$1\" = --appimage-extract; then exit 0; fi\n{}\n", tries(&box_of_image)));
    let runs: [(&Path, &dyn Fn() -> i32); 2] = [(&folder("probe-part"), &|| run_in("probe-part", &tries(&folder("probe-part")))),
                                                (&box_of_image, &|| crate::store::loose::appimage(&image, &[]))];
    for (at, run) in runs {
        assert_eq!(run(), 0);
        let name = docs::kept_name(at).expect("it started with a name");
        let bytes = std::fs::read(at.join("portal-part")).unwrap();
        assert_eq!(run(), 0);
        assert_eq!((docs::kept_name(at), std::fs::read(at.join("portal-part")).unwrap()), (Some(name), bytes));
        assert!(at.join("home/portal-part").exists(), "it did try");
    }
}

#[test]
fn gtk_3_is_told_of_a_dark_desktop_as_the_box_starts() {
    let Some(_) = whole_box("gtk_3_is_told_of_a_dark_desktop_as_the_box_starts") else { return };
    package("probe-dark", &[]);
    package("probe-own", &[("etc/gtk-3.0/settings.ini", "[Settings]\ngtk-font-name=Own 9\n")]);
    let dark = "first=${XDG_CONFIG_DIRS%%:*}; case \"$first\" in \"$XDG_RUNTIME_DIR\"/*) ;; *) exit 8;; esac; test \"$XDG_CONFIG_DIRS\" != \"$first\" || exit 9; \
        grep -qx gtk-application-prefer-dark-theme=true \"$first/gtk-3.0/settings.ini\" && ! test -e \"$first/gtk-4.0\"";
    let choose = |look: &str| {
        let conf = crate::common::files::trindle_config().join("trindle.conf");
        crate::common::files::write_text(&conf, &format!("theme={look}\n")).unwrap();
    };
    std::fs::create_dir_all(crate::common::files::trindle_config()).unwrap();
    choose("dark");
    assert_eq!(run_in("probe-dark", dark), 0);
    assert_eq!(run_in("probe-own", dark), 8, "a program's own settings stand");
    choose("light");
    assert_eq!(run_in("probe-dark", dark), 8, "from the next opening");
}

#[test]
fn a_name_kept_for_one_box_is_not_given_to_another() {
    let Some(data) = whole_box("a_name_kept_for_one_box_is_not_given_to_another") else { return };
    crate::common::needs::programs(&["gdbus"]);
    let name = "org.example.Kept_1_2";
    let run = |app: &str| run_in(app, &asks_as_it_runs(name));
    let last = |home: &Path| std::fs::read_to_string(home.join("starts")).unwrap().lines().last().unwrap().trim().to_string();
    let at = |app: &str| crate::store::boxed::folder(app);
    package("probe-first", &[]);
    package("probe-second", &[]);
    package("probe-launcher", &[(&format!("usr/share/applications/{name}.desktop"), "[Desktop Entry]\n")]);
    assert_eq!((run("probe-first"), last(&at("probe-first").join("home"))), (0, "bus".into()));
    for other in ["probe-second", "probe-launcher"] {
        assert_eq!((run(other), last(&at(other).join("home"))), (0, String::new()), "{other} opens with no bus");
        assert!(super::asked(&at(other)).is_empty(), "{other} keeps nothing");
    }
    let image = |file: &str, launcher: &str| {
        let path = data.join(format!("{file}.AppImage"));
        crate::common::test_tmp::write_program(&path, format!("#!/bin/sh\nif test \"$1\" = --appimage-extract; then mkdir -p squashfs-root; \
            echo > squashfs-root/{launcher}.desktop; exit 0; fi\n{}\n", asks_as_it_runs(launcher)));
        assert_eq!(crate::store::loose::appimage(&path, &[]), 0);
        let at = crate::store::loose::folder("appimage", file);
        (last(&at.join("home")), super::asked(&at))
    };
    assert_eq!(image("thief", name), (String::new(), Vec::new()));
    let shared = "org.example.Image";
    assert_eq!(image("one", shared), ("bus".into(), vec![shared.to_string()]));
    assert_eq!(image("two", shared), (String::new(), Vec::new()));
    assert_eq!(image("one", shared).0, "bus", "the one that had it first still has it");
    assert_eq!((run("probe-first"), last(&at("probe-first").join("home"))), (0, "bus".into()), "and so has the package");
    crate::store::boxed::install::remove("probe-first").unwrap();
    assert_eq!((run("probe-second"), last(&at("probe-second").join("home"))), (0, "bus".into()), "free once the first is gone");
}

#[test]
fn a_service_s_name_is_kept_for_the_box_that_had_it() {
    let Some(_) = whole_box("a_service_s_name_is_kept_for_the_box_that_had_it") else { return };
    crate::common::needs::programs(&["gdbus"]);
    let name = "org.example.Serves";
    let service = format!("[D-BUS Service]\nName={name}\nExec=/usr/bin/x\n");
    let last = |app: &str| std::fs::read_to_string(crate::store::boxed::folder(app).join("home/starts")).unwrap().lines().last().unwrap().trim().to_string();
    package("probe-serves", &[("usr/share/dbus-1/services/a.service", &service)]);
    package("probe-takes", &[]);
    package("probe-serves-too", &[("usr/share/dbus-1/services/a.service", &service)]);
    assert_eq!((run_in("probe-serves", &asks_as_it_runs(name)), last("probe-serves")), (0, "bus".into()));
    assert_eq!((run_in("probe-takes", &asks_as_it_runs(name)), last("probe-takes")), (0, String::new()), "it is closed, and the name still its own");
    let has_bus = "test -n \"$DBUS_SESSION_BUS_ADDRESS\"";
    assert_eq!(run_in("probe-serves-too", has_bus), 0, "another that brings the service only goes without the name");
    assert!(super::asked(&crate::store::boxed::folder("probe-serves-too")).is_empty());
    let other = super::bus().unwrap();
    other.request_name(name).unwrap();
    assert_eq!(run_in("probe-serves", has_bus), 0, "in use elsewhere, it is left out and is no launcher's");
}

#[test]
fn a_package_named_as_another_kind_of_app_is_refused() {
    use crate::store::boxed::{allow, docs, e2e_tests::make_deb, folder, install};
    let Some(data) = whole_box("a_package_named_as_another_kind_of_app_is_refused") else { return };
    let app = data.join("trindle/plugins/org.example.probe/app");
    std::fs::create_dir_all(app.join("bin")).unwrap();
    std::fs::write(app.join("i.svg"), "<svg xmlns='http://www.w3.org/2000/svg'/>").unwrap();
    crate::common::test_tmp::write_program(app.join("bin/go"), "#!/bin/sh\n");
    std::fs::write(app.join("plugin.ini"), "[Plugin]\nInterface=1\nId=org.example.probe\nName=Thing\nVersion=1\n\n[Ring]\nIcon=i.svg\nLabel=Thing\nRun=bin/go\n").unwrap();
    assert!(crate::plugins::find("org.example.probe").is_some());
    std::fs::create_dir_all(data.join("flatpak/app/org.example.flat")).unwrap();
    let debs = data.join("debs");
    std::fs::create_dir_all(&debs).unwrap();
    let put_in = |name: &str| {
        make_deb(&debs, name, "", &[("usr/share/doc/probe/readme", "", 0o644)]);
        install::install_with(&debs.join(format!("{name}.deb")), Some(&debs), |_| {}).map(|done| done.name)
    };
    let started = |name: &str| folder(name).join("home/started");
    for name in ["appimage-krita", "program-probe", "org.example.probe", "org.example.flat"] {
        assert_eq!(put_in(name), Err(crate::toolkit::t!("store-fence-bad-name").to_string()), "{name}");
        assert!(!folder(name).exists(), "{name} left a folder");
        package(name, &[]);
        assert_eq!(run_in(name, "echo > \"$HOME/started\""), 1, "{name}");
        allow(name, "computer", true).unwrap();
        assert_eq!(run_in(name, &format!("echo > '{}'", started(name).display())), 1, "{name}, let out of its box");
        assert!(!started(name).exists(), "{name} started");
        install::remove(name).unwrap();
        assert!(!folder(name).exists(), "{name} cannot be removed");
    }
    for name in ["appimagetool", "programmer", "org.example.probe2", "org.example.flat-2"] {
        assert_eq!(put_in(name), Ok(name.to_string()));
        assert_eq!(run_in(name, "echo > \"$HOME/started\""), 0, "{name}");
        assert!(started(name).exists(), "{name}");
    }
    let image = data.join("krita.AppImage");
    crate::common::test_tmp::write_program(&image, "#!/bin/sh\nif test \"$1\" = --appimage-extract; then exit 0; fi\necho > \"$HOME/started\"\n");
    assert_eq!(crate::store::loose::appimage(&image, &[]), 0);
    assert!(crate::store::loose::folder("appimage", "krita").join("home/started").exists());
    let its = docs::kept_name(&crate::store::loose::folder("appimage", "krita"));
    assert!(its.is_some() && crate::store::boxed::installed().iter().all(|name| docs::kept_name(&folder(name)) != its));
}
