//! Which program opens a link, and what is told of whether it started.

use super::*;
use crate::common::test_tmp;

fn app(id: &str, exec: &str, kinds: &[&str]) -> Entry {
    Entry { id: format!("{id}.desktop"), name: id.into(), exec: exec.into(), kinds: kinds.iter().map(|k| k.to_string()).collect(), ..Entry::default() }
}

/// An app that says it opens web links and opens no pages is never taken for a browser nobody chose.
#[test]
fn only_a_browser_opens_a_web_link_where_none_is_chosen() {
    let link = link_rules::read("https://example.com").unwrap();
    let claims = app("a-claims", "claims %u", &["x-scheme-handler/https"]);
    assert_eq!(entry_for(std::slice::from_ref(&claims), &link), None);
    let all = [claims, app("browser", "browser %u", &["x-scheme-handler/https", "text/html"])];
    assert_eq!(entry_for(&all, &link).map(|a| a.name.as_str()), Some("browser"));
}

#[test]
fn a_launcher_is_of_a_box_only_by_the_command_trindle_wrote() {
    assert_eq!(box_of("trindle-boxed chat /opt/chat/chat %U"), Some(super::super::folder("chat")));
    assert_eq!(box_of("/usr/bin/trindle-boxed chat chat %U"), Some(super::super::folder("chat")));
    for other in ["chat %U", "env trindle-boxed chat chat", "trindle-boxed", "trindle-boxed --loose chat chat", "trindle-boxed ../chat chat", "trindle-boxed --appimage /nowhere/a.AppImage"] {
        assert_eq!(box_of(other), None, "{other}");
    }
    let image = test_tmp::var_tmp().join("Box Of-1.2.AppImage");
    test_tmp::write_program(&image, "x");
    assert_eq!(box_of(&format!("trindle-boxed --appimage \"{}\" %U", image.display())), loose::box_of_image(&image));
    let _ = std::fs::remove_file(image);
}

/// The link is one word of the command its launcher gives, and a launcher that takes none, or has no window, opens none.
#[test]
fn a_link_is_one_word_of_the_launchers_own_command() {
    let dir = test_tmp::var_tmp().join("link-opener");
    std::fs::create_dir_all(&dir).unwrap();
    let link = link_rules::read("chat://join?a=1&b= --run;$(x)").unwrap();
    let with = |exec: &str, terminal: bool| {
        let path = dir.join("a.desktop");
        std::fs::write(&path, format!("[Desktop Entry]\nType=Application\nName=A\nExec={exec}\n")).unwrap();
        opener(&Entry { path, exec: exec.into(), terminal, ..Entry::default() }, &link).map(|o| o.argv)
    };
    let said = "chat://join?a=1&b=%20--run;$(x)".to_string();
    assert_eq!(with("chat --open %u", false), Some(vec!["chat".into(), "--open".into(), said.clone()]));
    assert_eq!(with("flatpak run org.example.Chat @@u %U @@", false).unwrap()[..3], ["trindle-boxed", "--own-x11", "org.example.Chat"]);
    assert_eq!(with("chat", false), None);
    assert_eq!(with("chat %u", true), None);
    let _ = std::fs::remove_dir_all(dir);
}

/// One that is not there, or ends badly at once, did not start; one that goes on running did, and has no file of this
/// program's open.
#[test]
fn a_program_that_does_not_start_is_told_of() {
    let dir = test_tmp::var_tmp().join("link-start");
    std::fs::create_dir_all(&dir).unwrap();
    let open = |program: &Path| Opener { name: "A".into(), argv: vec![program.to_string_lossy().into_owned(), "chat://x y".into()], folder: Some(dir.clone()), launcher: dir.join("a.desktop"), of_box: None };
    let made = |name: &str, script: &str| {
        let at = dir.join(name);
        test_tmp::write_program(&at, format!("#!/bin/sh\n{script}\n"));
        open(&at)
    };
    let lent = std::fs::File::open("/dev/null").unwrap();
    crate::store::secctx::keep_across_exec(&lent);
    assert!(!start(&open(&dir.join("nowhere")), ""));
    assert!(!start(&made("bad", "exit 3"), ""));
    assert!(start(&made("good", "printf '%s|%s|%s' \"$1\" \"$XDG_ACTIVATION_TOKEN\" \"$PWD\" > told; ls /proc/$$/fd > open"), "pass-1"));
    assert_eq!(std::fs::read_to_string(dir.join("told")).unwrap(), format!("chat://x y|pass-1|{}", dir.display()));
    use std::os::fd::AsRawFd;
    assert!(!std::fs::read_to_string(dir.join("open")).unwrap().lines().any(|fd| fd == lent.as_raw_fd().to_string()), "a file lent to the box");
    assert!(start(&made("stays", "exec sleep 6"), ""));
    let _ = std::fs::remove_dir_all(dir);
}
