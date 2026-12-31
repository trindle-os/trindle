use super::*;
use crate::plugins::fixtures::*;
use crate::plugins::fields::choices_of;
use crate::plugins::manifest::check;

#[test]
fn what_a_choice_offers_is_the_files_else_its_own() {
    let mut p = check(&folder_with("offers", &FOUND.replace("ChoicesFrom=found.txt", "Choices=a;b\nChoicesFrom=found.txt"))).unwrap();
    let f = p.fields.remove(0);
    assert_eq!(choices_of("no.such.plugin.id", &f), [("a".to_string(), "a".to_string()), ("b".to_string(), "b".to_string())]);
}

#[test]
fn a_failed_swap_leaves_the_old_program_whole_and_no_new_folder() {
    let at = kept_dir("swap");
    let (app, fresh) = (at.join("app"), at.join("app.new"));
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(app.join("old"), "old").unwrap();
    assert!(swap_in_with(&at, &fresh, &|a, b| std::fs::rename(a, b)).is_err());
    assert_eq!(std::fs::read_to_string(app.join("old")).unwrap(), "old", "the old program is back");
    assert!(!fresh.exists() && !at.join("app.old").exists());
    std::fs::create_dir_all(&fresh).unwrap();
    std::fs::write(fresh.join("new"), "new").unwrap();
    assert!(swap_in_with(&at, &fresh, &|a, b| std::fs::rename(a, b)).is_ok());
    assert!(app.join("new").exists() && !app.join("old").exists() && !fresh.exists() && !at.join("app.old").exists());
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn a_swap_that_cannot_go_back_keeps_the_new_program_and_tells_both_reasons() {
    use std::cell::Cell;
    let at = kept_dir("swap-back");
    let (app, fresh, old_app) = (at.join("app"), at.join("app.new"), at.join("app.old"));
    std::fs::create_dir_all(&app).unwrap();
    std::fs::create_dir_all(&fresh).unwrap();
    std::fs::write(fresh.join("new"), "new").unwrap();
    let step = Cell::new(0);
    let rename = |from: &Path, to: &Path| {
        step.set(step.get() + 1);
        if step.get() == 1 { std::fs::rename(from, to) } else { Err(std::io::Error::other(format!("step {}", step.get()))) }
    };
    let err = swap_in_with(&at, &fresh, &rename).unwrap_err();
    assert!(err.contains("step 2") && err.contains("step 3"), "{err}");
    assert!(fresh.join("new").exists(), "the new program is kept");
    assert!(old_app.exists(), "so is the old one");
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn a_second_install_of_a_plugin_waits_for_the_first() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    let at = kept_dir("lock");
    std::fs::create_dir_all(&at).unwrap();
    let first = install_lock(&at).unwrap();
    let got = Arc::new(AtomicBool::new(false));
    let (flag, dir) = (got.clone(), at.clone());
    let second = std::thread::spawn(move || {
        let _held = install_lock(&dir).unwrap();
        flag.store(true, Ordering::SeqCst);
    });
    crate::common::test_clock::let_pass(300);
    assert!(!got.load(Ordering::SeqCst), "the second went ahead while the first held it");
    drop(first);
    second.join().unwrap();
    assert!(got.load(Ordering::SeqCst));
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn a_failed_swap_keeps_the_old_versions_allowances() {
    let at = kept_dir("swap-allow");
    let (app, fresh) = (at.join("app"), at.join("app.new"));
    std::fs::create_dir_all(&app).unwrap();
    std::fs::create_dir_all(&fresh).unwrap();
    std::fs::write(at.join("asked"), "listen\n").unwrap();
    let p = check(&folder_with("swap-allow-new", FOUND)).unwrap();
    let failing = |_: &Path, _: &Path| Err(std::io::Error::other("no"));
    assert!(swap_then_revoke(&at, &fresh, &p, true, &failing).is_err());
    assert_eq!(std::fs::read_to_string(at.join("asked")).unwrap(), "listen\n", "nothing was taken away");
    std::fs::create_dir_all(&fresh).unwrap();
    assert!(swap_then_revoke(&at, &fresh, &p, true, &|a, b| std::fs::rename(a, b)).is_ok());
    assert_eq!(std::fs::read_to_string(at.join("asked")).unwrap(), "", "taken away once it is in");
    let _ = std::fs::remove_dir_all(&at);
}

fn listing(dir: &Path, out: &mut Vec<(std::path::PathBuf, u64)>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let meta = std::fs::symlink_metadata(e.path()).unwrap();
        out.push((e.path(), meta.len()));
        if meta.is_dir() {
            listing(&e.path(), out);
        }
    }
}

#[test]
fn a_plugin_is_installed_only_into_the_folder_it_is_given_never_system_wide() {
    let sandbox = std::env::temp_dir().join(format!("trindle-install-only-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&sandbox);
    let (root, neighbour) = (sandbox.join("plugins"), sandbox.join("neighbour"));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&neighbour).unwrap();
    std::fs::write(neighbour.join("keep"), "mine").unwrap();
    let outside = |sandbox: &Path| {
        let mut all = Vec::new();
        listing(sandbox, &mut all);
        all.retain(|(p, _)| !p.starts_with(sandbox.join("plugins")));
        all
    };
    let before = outside(&sandbox);
    let from = folder_with("install-only", GOOD);
    let p = put_in(&root, &from).unwrap().plugin;
    assert!(root.join(&p.id).join("app").join(crate::plugins::manifest::MANIFEST).is_file(), "it is in the folder it was given");
    assert_eq!(outside(&sandbox), before, "something was written beside the plugins folder");
    put_in(&root, &from).unwrap();
    assert_eq!(outside(&sandbox), before);
    let source = include_str!("../install.rs");
    for system_wide in ["pkexec", "\"/usr", "\"/etc", "\"/opt", "trindle-admin"] {
        assert!(!source.contains(system_wide), "installing a plugin reaches for {system_wide}");
    }
    let _ = std::fs::remove_dir_all(&sandbox);
    let _ = std::fs::remove_dir_all(from);
}
