//! Tests of which files in a shared folder are guarded.

use super::*;

fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(format!("/var/tmp/trindle-guard-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn repository(git: &Path, config: &str) {
    for d in ["objects", "refs"] {
        std::fs::create_dir_all(git.join(d)).unwrap();
    }
    std::fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::write(git.join("config"), config).unwrap();
}

fn guarded(found: &Found, top: &Path) -> Vec<String> {
    found.bound.iter().map(|(p, ro)| format!("{}{}", if *ro { "ro " } else { "" }, p.strip_prefix(top).unwrap().display())).collect()
}

#[test]
fn a_git_settings_file_names_its_hooks_and_the_files_it_includes() {
    let n = named("[core]\n\tbare = false\n\thooksPath = \".husky/_\"\n[include] path = ~/w/more\n[includeIf \"gitdir:x\"]\npath=b\n[remote \"o\"]\npath = c\n", Path::new("/home/john"));
    assert_eq!(n.hooks, [Path::new(".husky/_")]);
    assert_eq!(n.included, [Path::new("/home/john/w/more"), Path::new("b")]);
}

#[test]
fn a_repository_is_guarded_with_its_hook_folder_and_a_read_only_share_is_left_alone() {
    let top = scratch("find");
    let home = top.join("home");
    repository(&home.join("w/r/.git"), "[core]\nhooksPath = .husky/_\n");
    repository(&home.join("w/read/r/.git"), "");
    repository(&home.join("w/bare"), "[core]\nhooksPath = ..\n");
    std::fs::create_dir_all(home.join("w/r/.husky/_")).unwrap();
    let shares = [Share { path: home.join("w"), read_only: false }, Share { path: home.join("w/read"), read_only: true }];
    let found = find(&shares, &home);
    assert_eq!(guarded(&found, &home.join("w")), [
        "ro .envrc", "ro .vscode", "bare", "ro bare/commondir", "ro bare/config", "ro bare/hooks",
        "r", "ro r/.envrc", "r/.git", "ro r/.git/commondir", "ro r/.git/config", "ro r/.git/hooks", "ro r/.husky", "ro r/.vscode",
    ]);
    assert!(find(&shares[1..], &home).bound.is_empty());
    std::fs::remove_dir_all(top).unwrap();
}

#[test]
fn stand_ins_go_when_the_last_fence_ends() {
    let top = scratch("stand-ins");
    let share = [Share { path: top.join("w"), read_only: false }];
    repository(&top.join("w/.git"), "");
    let first = StandIns::make(&top, &find(&share, &top)).unwrap();
    let second = StandIns::make(&top, &find(&share, &top)).unwrap();
    let names = [".envrc", ".vscode", ".git/hooks", ".git/commondir"].map(|n| top.join("w").join(n));
    assert_eq!(std::fs::read_to_string(&names[3]).unwrap(), ITSELF);
    drop(first);
    assert!(names.iter().all(|n| n.exists()), "gone while a fence was up");
    std::fs::write(names[1].join("settings.json"), "{}").unwrap();
    drop(second);
    assert_eq!(names.each_ref().map(|n| n.exists()), [false, true, false, false]);
    std::fs::remove_dir_all(top).unwrap();
}
