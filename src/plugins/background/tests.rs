use super::*;
use std::process::Command;
use crate::plugins::fixtures::*;
use crate::plugins::install::put_in;
use crate::plugins::permissions::{may_record_in, set_allow};

#[test]
fn a_background_part_is_started_outside_the_session_it_was_started_from() {
    let words = super::keeper_command("org.example.flow", true);
    assert_eq!(words, ["/usr/bin/systemd-run", "--user", "--scope", "--quiet", "--collect", "--", "trindle-plugin", "run", "org.example.flow", "background"]);
    assert_eq!(super::keeper_command("org.example.flow", false), ["trindle-plugin", "run", "org.example.flow", "background"]);
    let code = plugin_code();
    let plain = ["\"trindle-plugin\", \"run\"", ", \"background\"]"];
    let started: Vec<&str> = code.lines().filter(|l| l.contains(plain[0]) && l.contains(plain[1])).collect();
    assert_eq!(started.len(), 1, "a background part is started other than by start_keeper: {started:#?}");
    assert!(started[0].contains("words.extend"), "{started:?}");
    assert_eq!(code.matches("start_keeper(").count(), 3, "start_background and begin_background each start it by start_keeper");
}

#[test]
fn a_lock_let_go_while_a_program_is_being_started_is_free_a_moment_later() {
    use std::os::unix::process::CommandExt;
    let dir = kept_dir("handed");
    let held = lock_taken(&dir);
    let (mut there, mut go) = ([0; 2], [0; 2]);
    // SAFETY: each call is handed a pair of ints of its own to fill.
    assert!(unsafe { libc::pipe2(there.as_mut_ptr(), libc::O_CLOEXEC) == 0 && libc::pipe2(go.as_mut_ptr(), libc::O_CLOEXEC) == 0 });
    let mut starting = Command::new("true");
    // SAFETY: the closure runs in the new process before the program
    // begins and only writes and reads one byte on pipes made above,
    // which is safe there; it takes no lock.
    unsafe {
        starting.pre_exec(move || {
            let mut byte = 0u8;
            libc::write(there[1], (&raw const byte).cast(), 1);
            libc::read(go[0], (&raw mut byte).cast(), 1);
            Ok(())
        })
    };
    let slow = std::thread::spawn(move || starting.status());
    let mut byte = 0u8;
    // SAFETY: one byte read into, and written from, a byte of this function's own.
    assert_eq!(unsafe { libc::read(there[0], (&raw mut byte).cast(), 1) }, 1, "the new process is there");
    drop(held);
    assert!(!lock_free(&dir), "the program being started still has its copy");
    // SAFETY: the write end of a pipe this test owns, and one live byte of this function's own.
    assert_eq!(unsafe { libc::write(go[1], (&raw const byte).cast(), 1) }, 1);
    assert!(comes_free(&dir), "and it is free once that program has begun");
    let _ = slow.join();
    for fd in there.into_iter().chain(go) {
        // SAFETY: the four ends made above, closed once.
        unsafe { libc::close(fd) };
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_new_keeper_waits_for_a_lock_the_last_of_the_old_box_still_has() {
    let dir = kept_dir("going");
    let id = format!("org.example.Going{}", std::process::id());
    let left_over = lock_taken(&dir);
    assert!(!lock_free(&dir));
    let going = std::thread::spawn(move || {
        crate::common::test_clock::let_pass(400);
        drop(left_over);
    });
    let mine = only_copy_at(&dir, &id, Duration::from_secs(5));
    assert!(mine.is_some(), "the new keeper has the lock once the old box lets go");
    assert_eq!(read_text(dir.join(PID)), std::process::id().to_string());
    going.join().unwrap();
    drop(mine);
    assert!(comes_free(&dir));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_lock_held_by_nothing_that_keeps_the_plugin_does_not_stop_it_starting() {
    let dir = kept_dir("stale");
    let id = format!("org.example.Stale{}", std::process::id());
    std::fs::write(dir.join(LOCK), "").unwrap();
    assert!(comes_free(&dir));
    drop(only_copy_at(&dir, &id, Duration::ZERO).expect("a lock file left behind is no lock"));
    let left_over = lock_taken(&dir);
    let mine = only_copy_at(&dir, &id, Duration::from_millis(300));
    assert!(mine.is_some(), "a new lock is begun");
    assert_eq!(read_text(dir.join(PID)), std::process::id().to_string());
    drop(left_over);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_second_copy_still_does_not_start_while_a_keeper_runs() {
    let dir = kept_dir("second");
    let id = format!("org.example.Second{}", std::process::id());
    let held = lock_taken(&dir);
    let mut keeper = made_up_keeper(&dir, &id);
    assert_eq!(keepers_of(&id), [keeper.id() as i32]);
    let (at, named) = (dir.clone(), id.clone());
    let found = crate::common::test_clock::prompt(2000, move || only_copy_at(&at, &named, Duration::from_secs(5)).is_none());
    assert_eq!(found, Some(true), "and it does not wait to find that out");
    assert!(!dir.join(PID).exists());
    assert!(keepers_of("org.example.Other").is_empty());
    let _ = keeper.kill();
    let _ = keeper.wait();
    drop(held);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn stopping_ends_a_keeper_whose_number_was_lost_and_waits_for_its_lock() {
    let dir = kept_dir("stop");
    let id = format!("org.example.Stop{}", std::process::id());
    let mut keeper = made_up_keeper(&dir, &id);
    assert!(keeper_in(&dir, &id).is_none());
    let left_over = lock_taken(&dir);
    let (at, named) = (dir.clone(), id.clone());
    let (tell, told) = std::sync::mpsc::channel();
    let stopping = std::thread::spawn(move || {
        stop_background_at(&at, &named);
        let _ = tell.send(());
    });
    assert!(crate::common::test_clock::heard(&told, 300).is_err(), "stopping came back before the lock was let go");
    drop(left_over);
    assert!(crate::common::test_clock::heard(&told, crate::common::test_clock::TURNS).is_ok(), "stopping never came back");
    stopping.join().unwrap();
    assert!(comes_free(&dir));
    assert!(keepers_of(&id).is_empty());
    assert!(keeper.try_wait().unwrap().is_some() || !is_background_of(keeper.id() as i32, &id), "the keeper was ended");
    let _ = keeper.kill();
    let _ = keeper.wait();
    let mut named = made_up_keeper(&dir, &id);
    std::fs::write(dir.join(PID), named.id().to_string()).unwrap();
    assert_eq!(keeper_in(&dir, &id), Some(named.id() as i32));
    stop_background_at(&dir, &id);
    assert!(keepers_of(&id).is_empty() && !dir.join(PID).exists());
    let _ = named.kill();
    let _ = named.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_keeper_goes_on_in_a_session_that_is_left_and_a_failed_swap_starts_it_again() {
    use std::os::unix::net::UnixListener;
    let dir = kept_dir("screens");
    let first = UnixListener::bind(dir.join("wayland-0")).unwrap();
    let second = UnixListener::bind(dir.join("wayland-1")).unwrap();
    assert_eq!(living_screen(&dir, Some("wayland-1")).as_deref(), Some("wayland-1"));
    drop(second);
    assert!(dir.join("wayland-1").exists());
    let comes = |want: Option<&str>| {
        crate::common::test_clock::until(LET_GO_WAIT, || living_screen(&dir, Some("wayland-1")).as_deref() == want);
        living_screen(&dir, Some("wayland-1")).as_deref() == want
    };
    assert!(comes(Some("wayland-0")), "the session still open was not found");
    assert_eq!(living_screen(&dir, None).as_deref(), Some("wayland-0"));
    let other = UnixListener::bind(dir.join("pipewire-0")).unwrap();
    drop(first);
    assert!(comes(None), "a socket that is no screen's was joined, or one that had closed");
    drop(other);
    let _ = std::fs::remove_dir_all(&dir);
    let source = plugin_code();
    let body = |name: &str| source.split_once(&format!("fn {name}(")).unwrap().1.split_once("\n}\n").unwrap().0;
    let keeper = body("keep_running");
    assert_eq!((keeper.matches("screen_to_go_on_with()").count(), keeper.matches("screen_there()").count()), (2, 0));
    let install = body("put_in");
    let (stop, start) = (install.find("stop_background(").unwrap(), install.rfind("begin_background(").unwrap());
    let between = &install[stop..start];
    assert!(!between.contains("?;"), "a failure between the stop and the start leaves the plugin stopped");
    assert_eq!(between.matches("return Err(").count(), 1);
    assert_eq!(between.matches("return Err(not_swapped(").count(), 1, "a failed swap leaves the plugin stopped");
    assert!(between.contains("match if live { back_on(&p.id) } else { None } {"));
}

#[test]
fn a_renewed_keeper_trusts_only_the_lock_it_really_holds() {
    use std::os::fd::AsRawFd;
    let dir = kept_dir("renewed");
    let held = take_lock(&dir).expect("the lock is free");
    let say = |n: i32| vec![format!("{KEEPING}{n}")];
    assert_eq!(lock_handed_on(&dir, &say(held.as_raw_fd())), Some(held.as_raw_fd()));
    for rest in [vec![], vec!["--keeping=x".to_string()], say(1), say(-1), say(9999), vec![format!("{}", held.as_raw_fd())]] {
        assert_eq!(lock_handed_on(&dir, &rest), None, "{rest:?}");
    }
    let other = std::fs::File::open(dir.join(LOCK)).unwrap();
    assert_eq!(lock_handed_on(&dir, &say(other.as_raw_fd())), None);
    let elsewhere = std::fs::File::create(dir.join("other")).unwrap();
    assert_eq!(lock_handed_on(&dir, &say(elsewhere.as_raw_fd())), None);
    assert!(take_lock(&dir).is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_keeper_renews_only_between_runs_of_the_part() {
    let source = plugin_code();
    let body = |name: &str| source.split_once(&format!("fn {name}(")).unwrap().1.split_once("\n}\n").unwrap().0;
    let keeper = body("keep_running");
    let (run, due) = (keeper.find("run_boxed(").unwrap(), keeper.find("due_program(\"trindle-plugin\")").unwrap());
    assert!(run < due, "the keeper asks about renewing before the part has run");
    assert_eq!(keeper.matches("due_program(").count(), 1);
    let renew = body("become_new_keeper");
    assert!(renew.find("log.finish()").unwrap() < renew.find("become_new(").unwrap());
    assert!(renew.contains("KEEPING"));
}

#[test]
fn every_start_of_a_background_part_after_a_stop_is_the_one_that_looks() {
    let source = plugin_code();
    let body = |name: &str| source.split_once(&format!("fn {name}(")).unwrap().1.split_once("\n}\n").unwrap().0;
    for name in ["put_in", "restart_background"] {
        let b = body(name);
        let (stop, start) = (b.find("stop_background(").expect(name), b.find("begin_background(").expect(name));
        assert!(stop < start, "{name} stops, then starts and looks");
        assert!(!b.contains("\"background\"]"), "{name} starts it only through begin_background");
    }
    let login = body("start_background");
    assert!(login.find("stop_background(").unwrap() < login.find("start_keeper(").unwrap());
    assert_eq!(source.matches("libc::flock(").count(), 3);
    assert!(body("lock_handed_on").contains("libc::LOCK_NB"));
}

#[test]
fn only_its_own_background_part_is_stopped() {
    assert!(!is_background_of(std::process::id() as i32, "org.example.Weather"));
    assert!(!is_background_of(1, "org.example.Weather"));
}

#[test]
fn only_real_screen_sockets_are_found() {
    let dir = std::env::temp_dir().join(format!("trindle-screens-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["wayland-1", "wayland-12", "wayland-x", "bus"] {
        std::os::unix::net::UnixListener::bind(dir.join(name)).unwrap();
    }
    std::fs::write(dir.join("wayland-1.lock"), "").unwrap();
    std::fs::write(dir.join("wayland-3"), "a plain file").unwrap();
    assert_eq!(screens_in(&dir), ["wayland-1", "wayland-12"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_wait_before_starting_again_grows_and_is_capped() {
    let secs: Vec<u64> = (0..8).map(|n| wait_before(n).as_secs()).collect();
    assert_eq!(secs, [2, 4, 8, 16, 32, 60, 60, 60]);
    assert_eq!(wait_before(u32::MAX).as_secs(), WAIT_MOST);
}

#[test]
fn the_hand_over_socket_is_a_private_pair_never_a_file_or_a_name() {
    let dir = std::env::temp_dir().join(format!("trindle-hand-over-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (script, said) = (dir.join("new-program"), dir.join("said"));
    crate::common::test_tmp::write_program(&script, format!("#!/bin/sh\necho \"$(readlink /proc/$$/fd/0) $1\" > {}\n", said.display()));
    let (mut child, mine) = crate::common::renewed::beside(&script, "trindle-keyring").expect("started beside");
    assert!(child.wait().unwrap().success());
    let told = std::fs::read_to_string(&said).unwrap();
    assert!(told.starts_with("socket:[") && told.trim_end().ends_with(" --renewed"), "its standard input is a socket and it is told it is renewed: {told:?}");
    assert!(mine.local_addr().unwrap().is_unnamed() && mine.peer_addr().unwrap().is_unnamed(), "the pair has a name");
    let mut left: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    left.sort();
    assert_eq!(left, ["new-program", "said"], "a file or socket was made on disk");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_background_parts_box_is_named_kept_for_all_it_was_allowed() {
    use crate::common::sandbox;
    let allowed: Vec<String> = ["background", "control", "capture"].map(String::from).into();
    assert_eq!(crate::store::boxed::walls::engine_for(&super::boxed_allows(&allowed)), sandbox::CONTROL_CAPTURE_KEPT);
    let capture: Vec<String> = ["background", "capture"].map(String::from).into();
    assert_eq!(crate::store::boxed::walls::engine_for(&super::boxed_allows(&capture)), sandbox::CAPTURE_KEPT);
    assert!(!crate::plugins::permissions::PERMISSIONS.contains(&sandbox::KEPT_PART), "a plugin could ask to be named kept");
    let source = plugin_code();
    let keeper = source.split_once("fn keep_running(").unwrap().1.split_once("\n}\n").unwrap().0;
    assert!(keeper.contains("boxed_allows(allowed)") && keeper.find("boxed_allows(").unwrap() < keeper.find("run_boxed(").unwrap(), "the keeper's box is named for all the plugin was allowed");
}

fn talking(name: &str, allowed: &[&str]) -> (PathBuf, PathBuf, String, std::process::Child) {
    let root = std::env::temp_dir().join(format!("trindle-take-up-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let id = format!("a.b.{}{}", &name[..1], std::process::id());
    let ini = GOOD.replace("org.example.Weather", &id).replace("network;notifications", "network;sound;microphone;background");
    let from = folder_with(&format!("take-up-{name}"), &ini);
    put_in(&root, &from).unwrap();
    let _ = std::fs::remove_dir_all(from);
    for what in allowed {
        set_allow(&root.join(&id), &[], what, true).unwrap();
    }
    let keeper = made_up_keeper(&root, &id);
    let runs = std::env::temp_dir().join(format!("g{}{}", &name[..1], std::process::id()));
    let _ = std::fs::remove_dir_all(&runs);
    (root, runs, id, keeper)
}

fn guard_at(runs: &Path, id: &str, pid: u32) -> PathBuf {
    let run = runs.join(format!("{}-{pid}", id.chars().take(24).collect::<String>()));
    std::fs::create_dir_all(&run).unwrap();
    let _ = std::fs::remove_file(run.join("guarding"));
    run.join("guarding")
}

fn guard_of(root: &Path, runs: &Path, id: &str, pid: u32) {
    use std::io::Write;
    let listener = std::os::unix::net::UnixListener::bind(guard_at(runs, id, pid)).unwrap();
    let (root, id) = (root.to_path_buf(), id.to_string());
    std::thread::spawn(move || {
        for mut one in listener.incoming().flatten() {
            let said = [may_record_in(&root, &id), crate::plugins::permissions::may_play_in(&root, &id)];
            let _ = one.write_all(&said.map(|yes| if yes { b'1' } else { b'0' }));
        }
    });
}

fn spawned(root: &Path, runs: &Path, id: &str, changed: &[&str]) -> Option<String> {
    let mut words = None;
    assert!(take_up_in((root, runs), id, changed, |w| {
        words = Some(w.join(" "));
        true
    }));
    words
}

fn done(root: PathBuf, runs: PathBuf, mut keeper: std::process::Child) {
    let _ = std::fs::remove_dir_all(runs);
    let _ = keeper.kill();
    let _ = keeper.wait();
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn play_sound_switched_under_its_guard_leaves_the_plugin_running() {
    let (root, runs, id, keeper) = talking("quiet", &["sound", "microphone", "background"]);
    guard_of(&root, &runs, &id, keeper.id());
    for on in [false, true] {
        set_allow(&root.join(&id), &[], "sound", on).unwrap();
        assert_eq!(spawned(&root, &runs, &id, &["sound"]), None, "switched to {on}");
    }
    set_allow(&root.join(&id), &[], "microphone", false).unwrap();
    set_allow(&root.join(&id), &[], "sound", false).unwrap();
    assert!(spawned(&root, &runs, &id, &["sound"]).is_some(), "with neither, the box's walls change");
    done(root, runs, keeper);
}

#[test]
fn the_microphone_switched_under_its_guard_leaves_the_plugin_running() {
    let (root, runs, id, mut keeper) = talking("live", &["sound", "microphone", "background"]);
    guard_of(&root, &runs, &id, keeper.id());
    for on in [false, true, false, true, false] {
        set_allow(&root.join(&id), &[], "microphone", on).unwrap();
        assert_eq!(spawned(&root, &runs, &id, &["microphone"]), None, "switched {on}");
    }
    assert!(keeper.try_wait().unwrap().is_none(), "the same process");
    done(root, runs, keeper);
}

#[test]
fn what_cannot_be_told_is_started_again() {
    let (root, runs, id, keeper) = talking("unsure", &["sound", "background"]);
    let again = Some(format!("trindle-plugin restart {id}"));
    let mic = |why: &str| assert_eq!(spawned(&root, &runs, &id, &["microphone"]), again, "{why}");
    mic("a background part from an older guard, which answers nothing");
    drop(std::os::unix::net::UnixListener::bind(guard_at(&runs, &id, keeper.id())).unwrap());
    mic("the guard has gone");
    let silent = std::os::unix::net::UnixListener::bind(guard_at(&runs, &id, keeper.id())).unwrap();
    mic("the guard does not answer in time");
    drop(silent);
    let _ = std::fs::remove_file(guard_at(&runs, &id, keeper.id()));
    guard_of(&root, &runs, &id, keeper.id() + 1);
    mic("only a second window's guard answers, not the background part's");
    let other = std::os::unix::net::UnixListener::bind(guard_at(&runs, &id, keeper.id())).unwrap();
    std::thread::spawn(move || {
        for mut one in other.incoming().flatten() {
            let _ = std::io::Write::write_all(&mut one, b"1");
        }
    });
    mic("its guard still sees the switch on");
    guard_of(&root, &runs, &id, keeper.id());
    assert_eq!(spawned(&root, &runs, &id, &["microphone"]), None);
    for changed in [&[][..], &["sound"], &["network"], &["camera"], &["notifications"], &["microphone", "network"]] {
        assert_eq!(spawned(&root, &runs, &id, changed), again, "{changed:?}");
    }
    let mut second = made_up_keeper(&root, &id);
    mic("a second background part with no guard");
    let _ = second.kill();
    let _ = second.wait();
    set_allow(&root.join(&id), &[], "sound", false).unwrap();
    mic("no sound: the box's walls change");
    done(root, runs, keeper);
}

#[test]
fn with_no_keeper_running_it_is_started() {
    let (root, runs, id, mut keeper) = talking("gone", &["sound", "background"]);
    guard_of(&root, &runs, &id, keeper.id());
    let _ = keeper.kill();
    let _ = keeper.wait();
    assert_eq!(spawned(&root, &runs, &id, &["microphone"]), Some(format!("trindle-plugin restart {id}")));
    done(root, runs, keeper);
}

#[test]
fn a_change_of_permissions_is_taken_up_by_one_road() {
    let by_hand: Vec<String> = crate::common::source::every_file().into_iter()
        .filter(|(name, text)| name != "plugins/background.rs" && !name.ends_with("tests.rs")
                && text.split("\n#[cfg(test)]\nmod ").next().unwrap_or("").contains("\"trindle-plugin\", \"restart\""))
        .map(|(name, _)| name).collect();
    assert!(by_hand.is_empty(), "{by_hand:?}");
}

fn short_of_control(name: &str) -> (PathBuf, String, std::process::Child) {
    let root = kept_dir(&format!("short-{name}"));
    let id = format!("org.example.Short{name}{}", std::process::id());
    let from = folder_with(&format!("short-{name}"), &GOOD.replace("org.example.Weather", &id));
    put_in(&root, &from).unwrap();
    let _ = std::fs::remove_dir_all(from);
    let keeper = made_up_keeper(&root, &id);
    std::fs::write(root.join(&id).join(PID), keeper.id().to_string()).unwrap();
    std::fs::write(root.join(&id).join(UNLISTED), "").unwrap();
    (root, id, keeper)
}

#[test]
fn a_part_short_of_control_is_started_again_once_when_the_list_comes() {
    let (root, id, mut keeper) = short_of_control("Once");
    let started = std::cell::RefCell::new(Vec::new());
    let look = |given: bool, starts: bool| after_list_in(&root, &|_| given, &|id| {
        started.borrow_mut().push(id.to_string());
        starts
    });
    look(false, true);
    assert!(started.borrow().is_empty(), "a look that brought no list started it again");
    look(true, false);
    assert_eq!(started.borrow().len(), 1);
    look(true, true);
    assert_eq!(*started.borrow(), [id.clone(), id.clone()], "a start that could not be made is tried at the next look");
    look(true, true);
    look(true, true);
    assert_eq!(started.borrow().len(), 2, "started again at every look");
    std::fs::write(root.join(&id).join(UNLISTED), "").unwrap();
    let _ = keeper.kill();
    let _ = keeper.wait();
    look(true, true);
    assert_eq!(started.borrow().len(), 2, "one that was stopped was started");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn every_look_for_the_list_starts_again_what_waits_for_it() {
    let source = crate::common::source::code(include_str!("../catalogue.rs"));
    for look in ["gather", "offers_to_count"] {
        let body = source.split_once(&format!("pub fn {look}(")).unwrap().1.split_once("\n}\n").unwrap().0;
        assert!(body.contains("super::background::after_list();"), "{look}");
    }
}

#[test]
fn a_part_that_starts_without_control_is_marked_until_it_starts_with_it() {
    if crate::common::scratch_home::inside().is_none() {
        return crate::common::scratch_home::rerun(module_path!(), "a_part_that_starts_without_control_is_marked_until_it_starts_with_it");
    }
    let mark = folder("org.example.Flow").join(UNLISTED);
    std::fs::create_dir_all(mark.parent().unwrap()).unwrap();
    begins("org.example.Flow", Some(("Flow".into(), "Why.".into())), false);
    assert!(mark.exists());
    begins("org.example.Flow", None, false);
    assert!(!mark.exists());
}

struct Notices(std::sync::Arc<std::sync::Mutex<Vec<(String, String)>>>);

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Notices {
    #[allow(clippy::too_many_arguments)]
    fn notify(&self, _app: &str, _replaces: u32, _icon: &str, title: &str, words: &str, _actions: Vec<String>,
              _hints: std::collections::HashMap<String, zbus::zvariant::OwnedValue>, _timeout: i32) -> u32 {
        self.0.lock().unwrap().push((title.into(), words.into()));
        1
    }
}

#[test]
fn a_part_that_starts_without_control_says_so_in_one_notice() {
    let daemon = crate::toolkit::bus::testing::own_daemon();
    let seen = std::sync::Arc::default();
    let on = || zbus::blocking::connection::Builder::address(daemon.1.as_str()).unwrap();
    let _ring = on().serve_at(boxed::bus::NOTIFY_PATH, Notices(std::sync::Arc::clone(&seen))).unwrap()
        .name(boxed::bus::NOTIFICATIONS).unwrap().build().unwrap();
    assert!(notice(&on().build().unwrap(), "Flow", "Why."));
    assert_eq!(*seen.lock().unwrap(), [("Flow".to_string(), "Why.".to_string())]);
}
