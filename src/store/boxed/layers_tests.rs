use super::*;
use std::os::unix::fs::symlink;
use std::process::Command;
use crate::store::boxed::tests::fake_package;
use crate::store::boxed::walls::{Gates, walls};

fn paths(p: &[&str]) -> Vec<PathBuf> {
    p.iter().map(PathBuf::from).collect()
}

fn run_with_mounts(inside: &[&str], args: &[String]) -> (Option<i32>, String, String) {
    let mounts = inside.iter().map(|p| format!("mount --bind {p} {p} && ")).collect::<Vec<_>>().concat();
    let out = Command::new("timeout").args(["20", "unshare", "-Urm", "sh", "-c", &format!("{mounts}exec bwrap \"$@\""), "sh"]).args(args).output().unwrap();
    (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

fn sh(script: &str) -> Vec<String> {
    ["/bin/sh", "-c", script].map(String::from).to_vec()
}

fn told(at: &Path, mounts: &[&str], script: &str) -> Vec<String> {
    walls(at, &[], &Gates { mounts: paths(mounts), ..Gates::default() }, &sh(script))
}

#[test]
fn a_box_opens_where_something_is_mounted_inside_usr_or_etc() {
    crate::common::needs::programs(&["bwrap", "unshare"]);
    let at = fake_package("inner-mounts", &[
        ("usr/bin/env", Some("own env,")), ("usr/local/share/trindle-own", Some("own local,")), ("usr/share/doc/trindle-own", Some("own doc,")),
        ("usr/trindle-new/file", Some("own new,")), ("etc/passwd", Some("own passwd")), ("etc/default/trindle-own", Some(""))]);
    let inside = ["/usr/local", "/usr/share/doc", "/etc/default"];
    let script = "cat /usr/bin/env /usr/local/share/trindle-own /usr/share/doc/trindle-own /usr/trindle-new/file /etc/passwd; \
                  test -x /usr/bin/cat && test -d /usr/share/doc/bash && test -d /usr/local/bin && test -e /etc/default/trindle-own || exit 3; \
                  for d in /usr /usr/bin /usr/lib /usr/local /usr/local/bin /usr/share /usr/share/doc /usr/trindle-new /etc /etc/default; do \
                  touch $d/trindle-x 2>/dev/null && { echo wrote in $d; exit 4; }; done; exit 0";
    let (code, out, err) = run_with_mounts(&inside, &told(&at, &inside, script));
    assert_eq!((code, out.as_str()), (Some(0), "own env,own local,own doc,own new,own passwd"), "{err}");
    let (before, _, err) = run_with_mounts(&inside, &told(&at, &[], script));
    assert!(before != Some(0) && err.contains("overlay"), "laid whole it is refused: {before:?} {err}");
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn with_no_mount_inside_the_walls_are_the_same() {
    let at = fake_package("no-inner", &[("usr/bin/x", Some("")), ("etc/x", Some(""))]);
    let plain = told(&at, &[], "true");
    assert_eq!(told(&at, &["/", "/usr", "/etc", "/home", "/usrlocal", "/opt/usr/local"], "true"), plain);
    let own = |top: &str| at.join("files").join(top).to_string_lossy().into_owned();
    let (usr, etc) = (own("usr"), own("etc"));
    let words = ["--overlay-src", "/usr", "--overlay-src", &usr, "--ro-overlay", "/usr", "--overlay-src", "/etc", "--overlay-src", &etc, "--ro-overlay", "/etc", "--symlink"];
    assert!(plain.windows(words.len()).any(|w| w == words), "{plain:?}");
    let bare = fake_package("no-inner-bare", &[]);
    assert_eq!(told(&bare, &["/usr/local", "/etc/default"], "true"), told(&bare, &[], "true"), "nothing of its own to lay");
    for at in [at, bare] {
        let _ = std::fs::remove_dir_all(&at);
    }
}

#[test]
fn a_package_never_puts_a_link_or_a_file_in_a_system_folder_s_place() {
    crate::common::needs::programs(&["bwrap", "unshare"]);
    let secret = fake_package("inner-secret", &[("mine", Some("secret"))]);
    let at = fake_package("inner-links", &[("usr/share", Some("a file")), ("usr/games", None), ("usr/bin/own", Some(""))]);
    let home = secret.join("files");
    for name in ["usr/lib", "usr/local", "usr/trindle-link"] {
        symlink(&home, at.join("files").join(name)).unwrap();
    }
    let args = told(&at, &["/usr/local"], "test -d /usr/share/doc && test ! -L /usr/lib && test ! -L /usr/local && test -d /usr/games && \
                                           test -L /usr/trindle-link && test ! -e /usr/trindle-link/mine");
    let bound: Vec<_> = args.windows(2).filter(|w| w[0] != "--symlink" && Path::new(&w[1]).starts_with(&home)).collect();
    assert!(bound.is_empty(), "{bound:?}");
    let (code, _, err) = run_with_mounts(&["/usr/local"], &args);
    assert_eq!(code, Some(0), "{err}");
    for at in [at, secret] {
        let _ = std::fs::remove_dir_all(&at);
    }
}

#[test]
fn a_preload_list_is_still_covered() {
    crate::common::needs::programs(&["bwrap", "unshare"]);
    for (kind, text) in [("file", Some("/nowhere/libmissing.so\n")), ("fifo", None)] {
        let at = fake_package(&format!("inner-preload-{kind}"), &[("etc/ld.so.preload", text), ("etc/trindle-own", Some(""))]);
        let (code, _, err) = run_with_mounts(&["/etc/default"], &told(&at, &["/etc/default"], "test -e /etc/trindle-own && test ! -s /etc/ld.so.preload"));
        assert_eq!(code, Some(0), "{kind}: {err}");
        assert!(!err.contains("libmissing"), "{kind}: {err}");
        let _ = std::fs::remove_dir_all(&at);
    }
}

#[test]
fn too_many_parts_give_the_computers_folder_alone() {
    crate::common::needs::programs(&["bwrap", "unshare"]);
    let both = fake_package("inner-many-both", &[]);
    for top in ["usr", "etc"] {
        for i in 0..MOST_WORDS / 5 {
            std::fs::create_dir_all(both.join("files").join(top).join(format!("trindle-{i}"))).unwrap();
        }
    }
    let inside = ["/usr/local", "/etc/default"];
    let args = told(&both, &inside, "test -d /usr/trindle-1 && test ! -e /etc/trindle-1 && test -e /etc/passwd");
    assert!(args.len() < 9000, "{}", args.len());
    let (code, _, err) = run_with_mounts(&inside, &args);
    assert_eq!(code, Some(0), "{err}");
    let _ = std::fs::remove_dir_all(&both);
    let at = fake_package("inner-many", &[("etc/ld.so.preload", Some("/nowhere/libmissing.so\n"))]);
    for top in ["usr", "etc"] {
        std::fs::create_dir_all(at.join("files").join(top)).unwrap();
        for i in 0..=MOST_WORDS {
            std::fs::write(at.join("files").join(top).join(format!("trindle-{i}")), "").unwrap();
        }
    }
    let args = told(&at, &inside, "test -d /usr/share && test ! -e /usr/trindle-1 && test ! -e /etc/trindle-1");
    assert!(args.len() < 200, "{}", args.len());
    let (code, _, err) = run_with_mounts(&inside, &args);
    assert_eq!(code, Some(0), "{err}");
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn only_a_mount_inside_the_folder_splits_it() {
    let usr = Path::new("/usr");
    assert!(splits(&paths(&["/", "/usr/local"]), usr) && splits(&paths(&["/usr/share/a b"]), usr));
    assert!(!splits(&paths(&["/", "/usr", "/usrlocal", "/opt"]), usr) && !splits(&[], usr));
    assert!(mounted().contains(&PathBuf::from("/")), "the root is among what is mounted");
}
