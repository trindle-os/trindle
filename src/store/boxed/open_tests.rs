use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

use super::*;

fn script(at: &Path, text: &str, mode: u32) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::OpenOptions::new().write(true).create_new(true).mode(mode).open(at).unwrap().write_all(text.as_bytes()).unwrap();
}

#[test]
fn a_package_runs_as_the_persons_own_with_its_files_in_place() {
    crate::common::needs::programs(&["bwrap"]);
    let at = crate::common::files::private_temp("trindle-open-test").unwrap();
    script(&at.join("files/usr/bin/open-probe"), "#!/bin/sh\ncat /opt/probe/word\n", 0o755);
    script(&at.join("files/opt/probe/word"), "own", 0o644);
    script(&at.join("mine"), "mine", 0o644);
    let host = [("PATH", "/usr/bin:/bin"), ("HOME", "/nowhere"), ("MY_API_KEY", "secret"), ("DISPLAY", ":9")].map(|(k, v)| (k.to_string(), v.to_string()));
    let env = environment(&host);
    assert!(env.iter().any(|(k, _)| k == "DISPLAY") && !env.iter().any(|(k, _)| k == "MY_API_KEY"), "{env:?}");
    let test = format!("test \"$(open-probe)\" = own && echo new > '{}' && test -z \"$MY_API_KEY\" && test -d /usr/share", at.join("mine").display());
    let out = Command::new(crate::common::system_programs::BWRAP)
        .args(arguments(&at, &super::super::layers::mounted(), &["sh".into(), "-c".into(), test])).env_clear().envs(env).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(std::fs::read_to_string(at.join("mine")).unwrap(), "new\n");
    assert!(!Path::new("/usr/bin/open-probe").exists(), "the computer's own /usr is untouched");
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn an_appimage_runs_from_a_copy_nothing_can_change() {
    let at = crate::common::files::private_temp("trindle-open-image-test").unwrap();
    let file = at.join("App.AppImage");
    script(&file, "#!/bin/sh\ntest \"$APPIMAGE_EXTRACT_AND_RUN\" = 1 && exit \"$1\"\n", 0o644);
    let held = File::open(&file).unwrap();
    std::fs::rename(&file, at.join("held")).unwrap();
    script(&file, "#!/bin/sh\nexit 3\n", 0o755);
    let still = Still::of(&held, &at, "probe").unwrap();
    std::fs::write(at.join("held"), "#!/bin/sh\nexit 4\n").unwrap();
    assert_eq!(image(&still.file, &["42".into()]), 42);
    assert_eq!(std::fs::metadata(at.join("held")).unwrap().permissions().mode() & 0o777, 0o644);
    let copy = still.file.clone();
    drop(still);
    assert!(!copy.exists());
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn a_package_finds_its_own_settings_with_its_sandbox_off() {
    crate::common::needs::programs(&["bwrap", "gsettings"]);
    let at = crate::common::files::private_temp("trindle-open-lists").unwrap();
    script(&at.join("files/usr/share/glib-2.0/schemas/org.example.open.gschema.xml"),
           "<schemalist><schema id=\"org.example.open\" path=\"/org/example/open/\"><key name=\"size\" type=\"i\"><default>7</default></key></schema></schemalist>", 0o644);
    let find = format!("echo \"$GSETTINGS_SCHEMA_DIR\" > '{}'; test \"$(GSETTINGS_BACKEND=memory gsettings get org.example.open size)\" = 7", at.join("where").display());
    assert_eq!(package(&at, &["sh".into(), "-c".into(), find]), 0);
    let made = std::fs::read_to_string(at.join("where")).unwrap();
    assert!(!made.trim().is_empty() && !Path::new(made.trim()).exists(), "{made}");
    std::fs::remove_dir_all(at).unwrap();
}
