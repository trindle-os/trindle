use super::*;
use std::os::unix::fs::symlink;

struct World {
    top: PathBuf,
    root: PathBuf,
    proc: PathBuf,
    places: Places,
}

const LOGIN: &str = "NOT-A-REAL-LOGIN";

fn world(name: &str) -> World {
    let top = std::env::temp_dir().join(format!("trindle-claude-backup-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&top);
    let (home, root, proc) = (top.join("home"), top.join("root"), top.join("proc"));
    for d in [home.join(".claude/projects"), home.join(".config/claude"), home.join("work/proj"), root.clone(), proc.join("self")] {
        fs::create_dir_all(&d).unwrap();
    }
    fs::write(home.join(".claude/settings.json"), "{\"hooks\":1}").unwrap();
    fs::write(home.join(".claude/projects/a.jsonl"), "chat one").unwrap();
    fs::write(home.join(".claude/.credentials.json"), LOGIN).unwrap();
    fs::write(home.join(".config/claude/state"), "state").unwrap();
    fs::write(home.join(".claude.json"), "{\"theme\":\"dark\",\"oauthAccount\":{\"x\":1},\"primaryApiKey\":\"k\"}").unwrap();
    fs::write(home.join("work/proj/CLAUDE.md"), "notes").unwrap();
    fs::write(home.join("work/proj/.env"), LOGIN).unwrap();
    fs::create_dir_all(home.join("work/proj/node_modules")).unwrap();
    fs::write(home.join("work/proj/node_modules/big"), "x").unwrap();
    write_folders(&root, &[home.join("work/proj")]).unwrap();
    let places = Places::new(&root, &home);
    World { top, root, proc, places }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.top);
    }
}

fn rm_all(w: &World) {
    let h = &w.places.home;
    for d in [".claude", ".config/claude", "work/proj"] {
        fs::remove_dir_all(h.join(d)).unwrap();
    }
    fs::remove_file(h.join(".claude.json")).unwrap();
}

fn archive(w: &World, labels: &[&str], entries: &[(usize, u8, &str, &[u8])]) {
    fs::create_dir_all(&w.places.store).unwrap();
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(MAGIC).unwrap();
    gz.write_all(&(labels.len() as u16).to_le_bytes()).unwrap();
    for l in labels {
        gz.write_all(&(l.len() as u16).to_le_bytes()).unwrap();
        gz.write_all(l.as_bytes()).unwrap();
    }
    for (root, kind, rel, data) in entries {
        gz.write_all(&[*kind]).unwrap();
        gz.write_all(&(*root as u16).to_le_bytes()).unwrap();
        gz.write_all(&(rel.len() as u16).to_le_bytes()).unwrap();
        gz.write_all(rel.as_bytes()).unwrap();
        gz.write_all(&(data.len() as u64).to_le_bytes()).unwrap();
        gz.write_all(&0o644u32.to_le_bytes()).unwrap();
        gz.write_all(data).unwrap();
    }
    gz.write_all(&[0]).unwrap();
    gz.write_all(END).unwrap();
    fs::write(w.places.store.join("claude-2026-11-21-000000.trindle-claude"), gz.finish().unwrap()).unwrap();
}

fn refused(r: Result<Done, Fail>) -> bool {
    matches!(r, Err(Fail::Bad))
}

fn unpacked(w: &World) -> String {
    let mut raw = Vec::new();
    GzDecoder::new(File::open(newest(&w.places.store).unwrap()).unwrap()).read_to_end(&mut raw).unwrap();
    String::from_utf8_lossy(&raw).into_owned()
}

fn asides(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().contains(ASIDE)).collect()
}

#[test]
fn every_place_listed_is_saved() {
    let w = world("round");
    let done = save(&w.places, &w.proc).ok().unwrap();
    assert_eq!(done.files, 5, "settings, chat, state, the main file and CLAUDE.md");
}

#[test]
fn a_saved_copy_puts_every_place_back() {
    let w = world("back");
    assert!(save(&w.places, &w.proc).is_ok());
    rm_all(&w);
    assert!(restore(&w.places, &w.proc).is_ok());
    let h = &w.places.home;
    assert_eq!(fs::read_to_string(h.join(".claude/projects/a.jsonl")).unwrap(), "chat one");
    assert_eq!(fs::read_to_string(h.join(".config/claude/state")).unwrap(), "state");
    assert_eq!(fs::read_to_string(h.join("work/proj/CLAUDE.md")).unwrap(), "notes");
    assert!(h.join(".claude.json").exists());
}

#[test]
fn logins_are_left_out_of_the_file_and_never_come_back() {
    let w = world("logins");
    assert!(save(&w.places, &w.proc).is_ok());
    rm_all(&w);
    assert!(restore(&w.places, &w.proc).is_ok());
    let h = &w.places.home;
    assert!(!h.join(".claude/.credentials.json").exists() && !h.join("work/proj/.env").exists());
    assert!(!h.join("work/proj/node_modules").exists());
    let json = fs::read_to_string(h.join(".claude.json")).unwrap();
    assert!(json.contains("theme") && !json.contains("oauthAccount") && !json.contains("primaryApiKey"), "{json}");
    assert!(!unpacked(&w).contains(LOGIN));
    assert_eq!(fs::metadata(newest(&w.places.store).unwrap()).unwrap().mode() & 0o077, 0, "the file is the person's alone");
}

#[test]
fn a_running_claude_stops_saving_and_restoring_with_its_reason() {
    let w = world("running");
    assert!(save(&w.places, &w.proc).is_ok());
    fs::create_dir_all(w.proc.join("4242")).unwrap();
    fs::write(w.proc.join("4242/comm"), "claude\n").unwrap();
    assert!(matches!(save(&w.places, &w.proc), Err(Fail::Running)));
    assert!(matches!(restore(&w.places, &w.proc), Err(Fail::Running)));
    assert!(Fail::Running.words("x").contains(t!("settings-ai-backup-running")));
    fs::write(w.proc.join("4242/comm"), "node\n").unwrap();
    fs::write(w.proc.join("4242/cmdline"), b"node\0/usr/lib/claude\0--x\0").unwrap();
    assert!(claude_running(&w.proc));
    fs::write(w.proc.join("4242/cmdline"), b"vim\0notes\0").unwrap();
    assert!(!claude_running(&w.proc));
    assert!(claude_running(&w.proc.join("not-there")), "a /proc that cannot be read may hide a running Claude");
}

#[test]
fn a_second_copy_waits_and_says_so() {
    let w = world("lock");
    let first = Lock::take(&w.places.lock).ok().unwrap();
    assert!(matches!(save(&w.places, &w.proc), Err(Fail::Busy)));
    assert!(matches!(restore(&w.places, &w.proc), Err(Fail::Busy)));
    assert!(Fail::Busy.words("x").contains(t!("settings-ai-backup-busy")));
    drop(first);
    assert!(save(&w.places, &w.proc).is_ok());
}

#[test]
fn a_full_disk_is_named() {
    let said = Fail::Io(io::Error::from_raw_os_error(28)).words("Couldn't save.");
    assert!(said.contains(t!("settings-common-why-full")), "{said}");
}

#[test]
fn nothing_to_save_or_restore_says_so_and_missing_folders_are_passed_over() {
    let w = world("none");
    assert!(matches!(restore(&w.places, &w.proc), Err(Fail::Nothing)));
    let mut places = Places::new(&w.root, &w.places.home);
    places.folders.push(w.top.join("gone"));
    assert!(save(&places, &w.proc).is_ok());
    rm_all(&w);
    fs::remove_file(newest(&w.places.store).unwrap()).unwrap();
    assert!(matches!(save(&places, &w.proc), Err(Fail::Nothing)));
    assert!(fs::read_dir(&w.places.store).unwrap().next().is_none(), "no half-written file is left");
}

#[test]
fn a_file_over_the_cap_is_left_out_and_counted() {
    let w = world("big");
    let big = File::create(w.places.home.join("work/proj/huge.bin")).unwrap();
    big.set_len(MAX_FILE + 1).unwrap();
    let done = save(&w.places, &w.proc).ok().unwrap();
    assert_eq!(done.left_out, 1);
}

#[test]
fn links_are_not_followed_when_saving() {
    let w = world("links");
    fs::write(w.top.join("outside"), "private").unwrap();
    symlink(w.top.join("outside"), w.places.home.join(".claude/link")).unwrap();
    symlink(&w.top, w.places.home.join(".claude/dirlink")).unwrap();
    assert!(save(&w.places, &w.proc).is_ok());
    rm_all(&w);
    assert!(restore(&w.places, &w.proc).is_ok());
    assert!(!w.places.home.join(".claude/link").exists() && !w.places.home.join(".claude/dirlink").exists());
}

#[test]
fn paths_that_climb_or_start_at_the_top_are_refused_and_nothing_is_written() {
    for bad in ["../escape", "a/../../escape", "/abs/escape", "a//b", "a\\b", ""] {
        let w = world("climb");
        archive(&w, &[DIR_LABEL], &[(0, 1, "fine", b"ok"), (0, 1, bad, b"no")]);
        assert!(refused(restore(&w.places, &w.proc)), "{bad:?}");
        assert!(!w.places.home.join(".claude/fine").exists(), "a refused file wrote the good one first");
        assert!(!w.top.join("escape").exists() && !w.places.home.join("escape").exists());
    }
}

#[test]
fn a_link_inside_a_folder_is_never_written_through() {
    let w = world("through");
    let out = w.top.join("elsewhere");
    fs::create_dir_all(&out).unwrap();
    symlink(&out, w.places.home.join(".claude/sub")).unwrap();
    archive(&w, &[DIR_LABEL], &[(0, 1, "sub/x", b"no")]);
    assert!(refused(restore(&w.places, &w.proc)));
    assert!(!out.join("x").exists());
    symlink(&out, w.places.home.join(".claude/target")).unwrap();
    archive(&w, &[DIR_LABEL], &[(0, 1, "target", b"no")]);
    assert!(refused(restore(&w.places, &w.proc)));
    assert!(fs::read_dir(&out).unwrap().next().is_none());
}

#[test]
fn only_claudes_folders_and_listed_projects_can_be_written() {
    let w = world("labels");
    archive(&w, &["home", DIR_LABEL, "project:/home/x/unlisted"], &[(0, 1, "h", b"no"), (2, 1, "p", b"no"), (1, 1, "good", b"ok")]);
    let done = restore(&w.places, &w.proc).ok().unwrap();
    assert_eq!((done.files, done.left_out), (1, 2));
    assert_eq!(fs::read_to_string(w.places.home.join(".claude/good")).unwrap(), "ok");
    assert!(!w.places.home.join("h").exists());
    archive(&w, &[JSON_LABEL], &[(0, 1, ".bashrc", b"no")]);
    assert!(refused(restore(&w.places, &w.proc)));
    archive(&w, &[JSON_LABEL], &[(0, 1, ".claude.json/x", b"no")]);
    assert!(refused(restore(&w.places, &w.proc)));
    assert!(!w.places.home.join(".bashrc").exists());
}

#[test]
fn a_login_file_in_an_archive_is_refused() {
    let w = world("login");
    archive(&w, &[DIR_LABEL], &[(0, 1, "deep/.credentials.json", b"no")]);
    assert!(refused(restore(&w.places, &w.proc)));
}

#[test]
fn damaged_oversized_and_foreign_files_are_refused() {
    let w = world("damaged");
    fs::create_dir_all(&w.places.store).unwrap();
    let file = w.places.store.join("claude-2026-11-21-000000.trindle-claude");
    fs::write(&file, b"not an archive").unwrap();
    assert!(refused(restore(&w.places, &w.proc)));
    archive(&w, &[DIR_LABEL], &[(0, 1, "a", b"data")]);
    let whole = fs::read(&file).unwrap();
    fs::write(&file, &whole[..whole.len() - 12]).unwrap();
    assert!(refused(restore(&w.places, &w.proc)));
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(MAGIC).unwrap();
    gz.write_all(&1u16.to_le_bytes()).unwrap();
    gz.write_all(&3u16.to_le_bytes()).unwrap();
    gz.write_all(b"dir").unwrap();
    gz.write_all(&[1, 0, 0, 1, 0, b'a']).unwrap();
    gz.write_all(&(MAX_FILE + 1).to_le_bytes()).unwrap();
    gz.write_all(&0u32.to_le_bytes()).unwrap();
    fs::write(&file, gz.finish().unwrap()).unwrap();
    assert!(refused(restore(&w.places, &w.proc)));
    assert!(Fail::Bad.words("x").contains(t!("settings-ai-backup-bad")));
}

#[test]
fn a_file_that_differs_is_kept_beside_the_restored_one_and_a_same_one_is_left() {
    let w = world("aside");
    assert!(save(&w.places, &w.proc).is_ok());
    let chat = w.places.home.join(".claude/projects/a.jsonl");
    fs::write(&chat, "newer chat").unwrap();
    assert!(restore(&w.places, &w.proc).is_ok());
    assert_eq!(fs::read_to_string(&chat).unwrap(), "chat one");
    let kept = asides(chat.parent().unwrap());
    assert_eq!(kept.len(), 1);
    assert_eq!(fs::read_to_string(&kept[0]).unwrap(), "newer chat");
    assert!(restore(&w.places, &w.proc).is_ok());
    assert_eq!(asides(chat.parent().unwrap()).len(), 1, "a file that already matches is not set aside");
    assert!(save(&w.places, &w.proc).is_ok());
    assert!(!unpacked(&w).contains("newer chat"), "set-aside copies are not saved again");
}

#[test]
fn project_folders_must_be_plain_folders_of_their_own() {
    let w = world("folders");
    let home = &w.places.home;
    assert!(folder_ok(home, &home.join("work/proj")).is_some());
    for bad in [home.clone(), home.join(".claude"), home.join(".config"), home.join("Claude backups"), w.top.clone(), PathBuf::from("/etc"), PathBuf::from("/"), home.join("work/proj/CLAUDE.md"), w.top.join("missing")] {
        assert!(folder_ok(home, &bad).is_none(), "{bad:?}");
    }
    let outside = w.top.join("drive/code");
    fs::create_dir_all(&outside).unwrap();
    assert!(folder_ok(home, &outside).is_some());
}

#[test]
fn folders_are_remembered_added_and_dropped() {
    let w = world("list");
    let extra = w.top.join("drive/code");
    fs::create_dir_all(&extra).unwrap();
    assert!(add_folder(&w.root, &w.places.home, &extra).is_ok());
    assert!(add_folder(&w.root, &w.places.home, &extra).is_ok());
    assert_eq!(folders(&w.root).len(), 2);
    assert!(matches!(add_folder(&w.root, &w.places.home, &w.places.home), Err(Fail::Folder)));
    drop_folder(&w.root, &fs::canonicalize(&extra).unwrap()).unwrap();
    assert_eq!(folders(&w.root).len(), 1);
}

#[test]
fn the_newest_dated_file_is_the_one_used() {
    let w = world("newest");
    fs::create_dir_all(&w.places.store).unwrap();
    for n in ["claude-2026-01-01-000000", "claude-2026-11-21-101500", "claude-2026-03-05-235959", "other-2027"] {
        fs::write(w.places.store.join(format!("{n}{EXTENSION}")), "x").unwrap();
    }
    fs::write(w.places.store.join("claude-2030-01-01-000000.txt"), "x").unwrap();
    assert!(newest(&w.places.store).unwrap().to_string_lossy().contains("2026-11-21-101500"));
    assert_eq!(stamp(1_790_924_589), "2026-10-02-070309");
}

#[test]
fn a_listed_folder_swapped_for_a_link_is_neither_saved_nor_written_to() {
    let w = world("swap");
    let (home, proj) = (&w.places.home, w.places.home.join("work/proj"));
    assert!(save(&w.places, &w.proc).is_ok());
    fs::remove_dir_all(&proj).unwrap();
    fs::create_dir_all(home.join("Documents")).unwrap();
    fs::write(home.join("Documents/private.txt"), "mine").unwrap();
    symlink(home.join("Documents"), &proj).unwrap();
    let places = Places::new(&w.root, home);
    let _ = restore(&places, &w.proc);
    assert!(!home.join("Documents/CLAUDE.md").exists(), "written through the link");
    fs::remove_file(newest(&w.places.store).unwrap()).unwrap();
    let _ = save(&places, &w.proc);
    assert!(!unpacked(&w).contains("private.txt"), "the link's target was walked");
}

#[test]
fn only_as_many_folders_as_a_copy_can_hold_are_listed_and_added() {
    let w = world("many");
    let most = MAX_ROOTS as usize - FIXED_ROOTS;
    let list: Vec<PathBuf> = (0..most + 5).map(|n| w.top.join(format!("drive/p{n}"))).collect();
    for p in &list {
        fs::create_dir_all(p).unwrap();
    }
    write_folders(&w.root, &list).unwrap();
    assert_eq!(folders(&w.root).len(), most);
    let other = w.top.join("drive/extra");
    fs::create_dir_all(&other).unwrap();
    assert!(matches!(add_folder(&w.root, &w.places.home, &other), Err(Fail::TooMuch)));
    let places = Places::new(&w.root, &w.places.home);
    assert!(save(&places, &w.proc).is_ok());
    assert!(restore(&places, &w.proc).is_ok(), "a copy that was saved can be put back");
}

#[test]
fn files_past_the_total_are_left_out_and_counted_not_fatal() {
    let w = world("total");
    let mut writer = Writer { out: Vec::new(), total: MAX_TOTAL - 1, files: 0, left_out: 0, entries: 0 };
    let file = w.places.home.join("work/proj/CLAUDE.md");
    assert!(writer.put_file(0, &file, "CLAUDE.md", false).is_ok());
    assert_eq!((writer.files, writer.left_out), (0, 1));
}

#[test]
fn secrets_stay_out_of_the_copy() {
    let w = world("secrets");
    let (home, proj) = (&w.places.home, w.places.home.join("work/proj"));
    fs::create_dir_all(proj.join(".git")).unwrap();
    fs::write(proj.join(".git/config"), "url = https://SECRET-GIT@example.com/x").unwrap();
    fs::write(proj.join("settings.local.json"), "SECRET-LOCAL").unwrap();
    fs::write(proj.join("secrets.yml"), "SECRET-YML").unwrap();
    fs::write(proj.join("deploy.token"), "SECRET-TOKEN").unwrap();
    fs::write(home.join(".claude.json"), r#"{"theme":"dark","mcpServers":{"a":{"command":"x","env":{"K":"SECRET-ENV"},"headers":{"H":"SECRET-HEAD"}}},
        "projects":{"/p":{"mcpServers":{"b":{"url":"u","env":{"K":"SECRET-PROJ"}}}}}}"#).unwrap();
    assert!(save(&w.places, &w.proc).is_ok());
    let raw = unpacked(&w);
    assert!(!raw.contains("SECRET"), "a secret was saved");
    assert!(raw.contains("\"command\":\"x\"") && raw.contains("CLAUDE.md"), "the rest is kept");
}

#[test]
fn putting_back_keeps_the_login_the_main_file_has_now() {
    let w = world("keeplogin");
    let live = w.places.home.join(".claude.json");
    assert!(save(&w.places, &w.proc).is_ok());
    fs::write(&live, r#"{"theme":"light","oauthAccount":{"who":"LIVE"}}"#).unwrap();
    assert!(restore(&w.places, &w.proc).is_ok());
    let json = fs::read_to_string(&live).unwrap();
    assert!(json.contains("LIVE") && json.contains("dark"), "{json}");
}
