//! Wakes every microphone.

use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};

use crate::common::levels::{parse_volume, Sound};

const SETTLE: Duration = Duration::from_secs(3);
const TRIES: u32 = 3;
const LOGIN_LOOKS: u32 = 5;
const START_WAIT: Duration = Duration::from_secs(60);
const COMMAND_WAIT: Duration = Duration::from_secs(5);
const DUMP_MOST: u64 = 8 << 20;
const MICS_MOST: usize = 32;
const WAKE_WAIT: Duration = Duration::from_secs(30);
const NUDGE: f32 = 0.01;

static WOKEN: Mutex<Vec<i64>> = Mutex::new(Vec::new());
static WAKING: AtomicBool = AtomicBool::new(false);

pub fn mics(dump: &[serde_json::Value]) -> Vec<i64> {
    dump.iter()
        .filter(|o| o["type"].as_str() == Some("PipeWire:Interface:Node"))
        .filter(|o| {
            let p = &o["info"]["props"];
            p["media.class"].as_str() == Some("Audio/Source") && p["device.id"].is_i64() && o["info"]["state"].as_str() != Some("running")
        })
        .filter_map(|o| o["id"].as_i64().filter(|id| *id > 0))
        .take(MICS_MOST)
        .collect()
}

pub fn steps(id: i64, sound: Sound) -> [Vec<String>; 4] {
    let share = if sound.share.is_finite() { sound.share.clamp(0.0, 1.5) } else { 1.0 };
    let nudged = if share >= NUDGE { share - NUDGE } else { share + NUDGE };
    let id = id.to_string();
    let set = |what: &str, value: String| vec!["wpctl".to_string(), what.to_string(), id.clone(), value];
    [
        set("set-mute", "1".into()),
        set("set-volume", format!("{nudged:.3}")),
        set("set-volume", format!("{share:.3}")),
        set("set-mute", if sound.muted { "1" } else { "0" }.into()),
    ]
}

fn run(argv: &[String]) -> Option<String> {
    let (first, rest) = argv.split_first()?;
    let mut child = Command::new(first).args(rest).env("LC_ALL", "C")
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut out = child.stdout.take()?;
    let (tell, heard) = mpsc::channel();
    std::thread::spawn(move || {
        let mut text = Vec::new();
        let _ = io::Read::read_to_end(&mut io::Read::take(&mut out, DUMP_MOST), &mut text);
        let _ = tell.send(text);
    });
    let since = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let text = heard.recv_timeout(COMMAND_WAIT.saturating_sub(since.elapsed())).ok()?;
                return status.success().then(|| String::from_utf8_lossy(&text).into_owned());
            }
            Ok(None) if since.elapsed() < COMMAND_WAIT => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

fn pending_path() -> std::path::PathBuf {
    crate::common::files::scratch().join("trindle-mics-pending")
}

fn pending_text(boot: &str, id: i64, sound: Sound) -> String {
    format!("{boot} {id} {} {}", sound.share, sound.muted)
}

pub fn put_back(pending: &Path, boot: &str, run: &impl Fn(&[String]) -> Option<String>) {
    let text = std::fs::read_to_string(pending).ok().filter(|t| t.len() < 128);
    let _ = std::fs::remove_file(pending);
    let Some(text) = text else { return };
    let mut words = text.split_whitespace();
    let (Some(from), Some(id), Some(share), Some(muted)) = (words.next(), words.next(), words.next(), words.next()) else { return };
    let (Ok(id), Ok(share), Ok(muted)) = (id.parse::<i64>(), share.parse::<f32>(), muted.parse::<bool>()) else { return };
    if from == boot && id > 0 {
        let [_, _, level, unmute] = steps(id, Sound { share, muted });
        run(&level);
        run(&unmute);
    }
}

pub fn wake_one(id: i64, pending: &Path, run: &impl Fn(&[String]) -> Option<String>) -> bool {
    let Some(sound) = run(&["wpctl".to_string(), "get-volume".to_string(), id.to_string()]).as_deref().and_then(parse_volume) else {
        return false;
    };
    let [mute, nudge, level, unmute] = steps(id, sound);
    if let Err(e) = std::fs::write(pending, pending_text(&boot(), id, sound)) {
        eprintln!("trindle-idle: microphone {id} not woken, as its mute could not be noted first: {e}");
        return false;
    }
    let changed = run(&mute).is_some() && run(&nudge).is_some();
    let back = run(&level).is_some() & run(&unmute).is_some();
    if back {
        let _ = std::fs::remove_file(pending);
    }
    if changed && back {
        eprintln!("trindle-idle: microphone {id} woken");
    } else {
        eprintln!("trindle-idle: microphone {id} not woken: wpctl did not answer");
    }
    changed && back
}

pub fn wake_these(now: &[i64], only_new: bool, woken: &mut Vec<i64>, pending: &Path, time_left: &impl Fn() -> bool, run: &impl Fn(&[String]) -> Option<String>) {
    woken.retain(|id| now.contains(id));
    for &id in now {
        if !time_left() {
            break;
        }
        if !(only_new && woken.contains(&id)) && wake_one(id, pending, run) && !woken.contains(&id) {
            woken.push(id);
        }
    }
}

fn person_lock() -> Option<std::fs::File> {
    let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(crate::common::files::scratch().join("trindle-mics.lock")).ok()?;
    // SAFETY: a descriptor the file holds open through the call.
    (unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } == 0).then_some(file)
}

pub fn wake(only_new: bool) -> bool {
    let Some(_turn) = person_lock() else { return false };
    let Some(now) = run(&["pw-dump".to_string()]).and_then(|d| crate::common::audio::parse_dump(&d)).map(|d| mics(&d)) else { return false };
    let Ok(mut woken) = WOKEN.lock().map(|w| w.clone()) else { return false };
    let deadline = Instant::now() + WAKE_WAIT;
    wake_these(&now, only_new, &mut woken, &pending_path(), &|| Instant::now() < deadline, &run);
    if let Ok(mut kept) = WOKEN.lock() {
        *kept = woken;
    }
    true
}

fn wake_soon(only_new: bool) {
    for _ in 0..TRIES {
        std::thread::sleep(SETTLE);
        if wake(only_new) && !only_new {
            return;
        }
    }
}

pub fn after_sleep() {
    if WAKING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        wake_soon(false);
        WAKING.store(false, Ordering::SeqCst);
    });
}

pub fn card_added(message: &[u8]) -> bool {
    let head = message.split(|b| *b == 0).next().unwrap_or_default();
    let Some(path) = head.strip_prefix(b"add@") else { return false };
    let last = path.rsplit(|b| *b == b'/').next().unwrap_or_default();
    path.windows(7).any(|w| w == b"/sound/") && last.starts_with(b"card") && last.len() > 4 && last[4..].iter().all(u8::is_ascii_digit)
}

fn boot() -> String {
    std::fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap_or_default().trim().to_string()
}

fn login_mark() -> std::path::PathBuf {
    crate::common::files::scratch().join("trindle-mics-woken")
}

fn count_woken() -> bool {
    let Ok(mut woken) = WOKEN.lock() else { return false };
    let Some(now) = run(&["pw-dump".to_string()]).and_then(|d| crate::common::audio::parse_dump(&d)).map(|d| mics(&d)) else { return false };
    *woken = now;
    true
}

fn late_at_login(looks: u32, wait: &impl Fn(), wake: &impl Fn(bool) -> bool) {
    for _ in 0..looks {
        wait();
        wake(true);
    }
}

pub fn start() {
    std::thread::spawn(|| {
        put_back(&pending_path(), &boot(), &run);
        let again = std::fs::read_to_string(login_mark()).is_ok_and(|b| !b.is_empty() && b == boot());
        let since = Instant::now();
        let mut done = false;
        while !done && since.elapsed() < START_WAIT {
            done = if again { count_woken() } else { wake(false) };
            if !done {
                std::thread::sleep(Duration::from_secs(2));
            }
        }
        if done {
            if !again {
                late_at_login(LOGIN_LOOKS, &|| std::thread::sleep(SETTLE), &wake);
            }
            if let Err(e) = crate::common::files::write_text(&login_mark(), &boot()) {
                eprintln!("trindle-idle: {} not kept: {e}", login_mark().display());
            }
        } else {
            eprintln!("trindle-idle: PipeWire did not answer in a minute, so the microphones were not woken at login");
        }
        match uevents() {
            Ok(fd) => hear_cards(&fd),
            Err(e) => eprintln!("trindle-idle: plugged-in microphones are not woken, the kernel is not heard: {e}"),
        }
    });
}

enum News {
    Added(bool),
    Lost,
    Over,
}

fn read_news(fd: &OwnedFd, buf: &mut [u8]) -> News {
    // SAFETY: sockaddr_nl is plain numbers; all zero is a valid start.
    let mut from: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
    let mut len = std::mem::size_of::<libc::sockaddr_nl>() as libc::socklen_t;
    // SAFETY: buf and from are ours and as long as said.
    let n = unsafe { libc::recvfrom(fd.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len(), libc::MSG_DONTWAIT, (&mut from as *mut libc::sockaddr_nl).cast(), &mut len) };
    if n < 0 {
        return if io::Error::last_os_error().raw_os_error() == Some(libc::ENOBUFS) { News::Lost } else { News::Over };
    }
    News::Added(n > 0 && from.nl_pid == 0 && card_added(&buf[..n as usize]))
}

fn hear_cards(fd: &OwnedFd) {
    let mut buf = vec![0u8; 8192];
    loop {
        let mut poll = libc::pollfd { fd: fd.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: one pollfd that lives through the call.
        if unsafe { libc::poll(&mut poll, 1, -1) } < 0 {
            let e = io::Error::last_os_error();
            if e.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            eprintln!("trindle-idle: no longer hearing sound cards plugged in: {e}");
            return;
        }
        let mut added = false;
        loop {
            match read_news(fd, &mut buf) {
                News::Added(a) => added |= a,
                News::Lost => added = true,
                News::Over => break,
            }
        }
        if added {
            wake_soon(true);
        }
    }
}

fn uevents() -> io::Result<OwnedFd> {
    // SAFETY: no pointers; the result is checked before it is owned.
    let fd = unsafe { libc::socket(libc::AF_NETLINK, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC, libc::NETLINK_KOBJECT_UEVENT) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: fd is a fresh descriptor nothing else owns.
    let fd = unsafe { OwnedFd::from_raw_fd(fd) };
    // SAFETY: sockaddr_nl is plain numbers; all zero is a valid start.
    let mut addr: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
    addr.nl_family = libc::AF_NETLINK as libc::sa_family_t;
    addr.nl_groups = 1;
    // SAFETY: addr is a whole sockaddr_nl that lives through the call.
    let r = unsafe {
        libc::bind(fd.as_raw_fd(), (&addr as *const libc::sockaddr_nl).cast(), std::mem::size_of::<libc::sockaddr_nl>() as libc::socklen_t)
    };
    if r < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(fd)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn only_the_microphones_of_real_devices_not_being_recorded_from_are_woken() {
        let dump = crate::common::audio::parse_dump(r#"[
          { "id": 61, "type": "PipeWire:Interface:Node", "info": { "state": "suspended", "props": { "media.class": "Audio/Source", "device.id": 50 } } },
          { "id": 62, "type": "PipeWire:Interface:Node", "info": { "props": { "media.class": "Audio/Source" } } },
          { "id": 63, "type": "PipeWire:Interface:Node", "info": { "props": { "media.class": "Audio/Sink", "device.id": 50 } } },
          { "id": 64, "type": "PipeWire:Interface:Device", "info": { "props": { "media.class": "Audio/Source", "device.id": 50 } } },
          { "id": -1, "type": "PipeWire:Interface:Node", "info": { "props": { "media.class": "Audio/Source", "device.id": 51 } } },
          { "id": 65, "type": "PipeWire:Interface:Node", "info": { "props": { "media.class": "Audio/Source", "device.id": "x" } } },
          { "id": 66, "type": "PipeWire:Interface:Node", "info": { "state": "idle", "props": { "media.class": "Audio/Source", "device.id": 52 } } },
          { "id": 67, "type": "PipeWire:Interface:Node", "info": { "state": "running", "props": { "media.class": "Audio/Source", "device.id": 53 } } }
        ]"#).unwrap();
        assert_eq!(mics(&dump), [61, 66], "a microphone in a call is left alone");
        assert!(mics(&[]).is_empty());
        let many: Vec<serde_json::Value> = (1..100).map(|i| serde_json::json!({ "id": i, "type": "PipeWire:Interface:Node",
            "info": { "props": { "media.class": "Audio/Source", "device.id": i } } })).collect();
        assert_eq!(mics(&many).len(), MICS_MOST);
    }

    #[test]
    fn a_microphone_is_muted_nudged_and_put_back_as_it_was() {
        let words = |v: [Vec<String>; 4]| v.into_iter().map(|s| s.join(" ")).collect::<Vec<_>>();
        assert_eq!(words(steps(61, Sound { share: 0.46, muted: false })),
                   ["wpctl set-mute 61 1", "wpctl set-volume 61 0.450", "wpctl set-volume 61 0.460", "wpctl set-mute 61 0"]);
        assert_eq!(words(steps(7, Sound { share: 0.0, muted: true }))[1..], ["wpctl set-volume 7 0.010", "wpctl set-volume 7 0.000", "wpctl set-mute 7 1"]);
        for odd in [f32::NAN, f32::INFINITY, -3.0, 99.0] {
            let s = words(steps(1, Sound { share: odd, muted: false }));
            let level: f32 = s[2].rsplit(' ').next().unwrap().parse().unwrap();
            assert!((0.0..=1.5).contains(&level), "{odd}: {level}");
        }
    }

    struct Note(std::path::PathBuf);

    impl Note {
        fn new(name: &str) -> Note {
            Note(std::env::temp_dir().join(format!("trindle-mic-note-{}-{name}", std::process::id())))
        }
    }

    impl Drop for Note {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    #[test]
    fn a_microphone_left_muted_by_a_program_that_ended_is_put_back_at_the_next_start() {
        let note = Note::new("ended");
        let seen = RefCell::new(Vec::new());
        let ends_after_mute = |argv: &[String]| {
            let line = argv.join(" ");
            seen.borrow_mut().push(line.clone());
            (line.contains("get-volume") || line.contains("set-mute 61 1")).then(|| "Volume: 0.46\n".to_string())
        };
        assert!(!wake_one(61, &note.0, &ends_after_mute));
        let note_text = std::fs::read_to_string(&note.0).expect("the note stays while the mute may be on");
        assert_eq!(note_text, pending_text(&boot(), 61, Sound { share: 0.46, muted: false }));
        seen.borrow_mut().clear();
        put_back(&note.0, &boot(), &|argv: &[String]| {
            seen.borrow_mut().push(argv.join(" "));
            Some(String::new())
        });
        assert_eq!(*seen.borrow(), ["wpctl set-volume 61 0.460", "wpctl set-mute 61 0"]);
        assert!(!note.0.exists(), "a note is used once");
        put_back(&note.0, &boot(), &|_: &[String]| panic!("no note, nothing to put back"));
    }

    #[test]
    fn a_wake_that_runs_out_of_time_leaves_the_rest_for_the_next() {
        let note = Note::new("late");
        let (asked, answer) = wpctl("");
        let mut woken = Vec::new();
        let left = std::cell::Cell::new(1);
        wake_these(&[61, 62], false, &mut woken, &note.0, &|| left.replace(0) > 0, &|a: &[String]| answer(&asked, a));
        assert_eq!(woken, [61]);
        assert!(asked.borrow().iter().all(|l| !l.contains(" 62")));
    }

    #[test]
    fn a_note_from_another_boot_or_a_broken_one_puts_nothing_back() {
        let note = Note::new("old");
        for text in [pending_text("another-boot", 61, Sound { share: 0.5, muted: false }), "x".repeat(500), "boot -3 0.5 true".to_string(), "boot 61 oops true".to_string()] {
            std::fs::write(&note.0, text).unwrap();
            put_back(&note.0, "boot", &|_: &[String]| panic!("a note that is not this boot's was acted on"));
            assert!(!note.0.exists());
        }
    }

    fn wpctl(refuse: &'static str) -> (RefCell<Vec<String>>, impl Fn(&RefCell<Vec<String>>, &[String]) -> Option<String>) {
        (RefCell::new(Vec::new()), move |asked: &RefCell<Vec<String>>, argv: &[String]| {
            let line = argv.join(" ");
            asked.borrow_mut().push(line.clone());
            if line.contains("get-volume") { Some("Volume: 0.46\n".into()) } else { (refuse.is_empty() || !line.contains(refuse)).then(String::new) }
        })
    }

    #[test]
    fn a_failed_nudge_still_puts_the_mute_and_level_back_and_is_tried_again_next_time() {
        let note = Note::new("failed");
        let (asked, answer) = wpctl("0.450");
        let mut woken = Vec::new();
        wake_these(&[61], true, &mut woken, &note.0, &|| true, &|a: &[String]| answer(&asked, a));
        assert!(asked.borrow().ends_with(&["wpctl set-volume 61 0.460".into(), "wpctl set-mute 61 0".into()]), "{:?}", asked.borrow());
        assert!(woken.is_empty(), "not woken, so a later card plugged in tries it again");
        let (asked, answer) = wpctl("");
        wake_these(&[61], true, &mut woken, &note.0, &|| true, &|a: &[String]| answer(&asked, a));
        assert_eq!(woken, [61]);
        asked.borrow_mut().clear();
        wake_these(&[61, 62], true, &mut woken, &note.0, &|| true, &|a: &[String]| answer(&asked, a));
        assert!(asked.borrow().iter().all(|l| l.contains(" 62")), "only the new one: {:?}", asked.borrow());
        wake_these(&[62], false, &mut woken, &note.0, &|| true, &|a: &[String]| answer(&asked, a));
        assert_eq!(woken, [62], "an unplugged one is forgotten");
    }

    #[test]
    fn a_microphone_made_after_the_first_wake_at_login_is_woken_by_a_later_look() {
        let note = Note::new("login-late");
        let (asked, answer) = wpctl("");
        let (said, woken) = (RefCell::new(Vec::new()), RefCell::new(vec![40]));
        let there = std::cell::Cell::new(0);
        late_at_login(3, &|| said.borrow_mut().push("wait"), &|only_new| {
            said.borrow_mut().push(if only_new { "new" } else { "all" });
            let now: &[i64] = if there.replace(there.get() + 1) == 0 { &[40] } else { &[40, 55] };
            wake_these(now, only_new, &mut woken.borrow_mut(), &note.0, &|| true, &|a: &[String]| answer(&asked, a));
            true
        });
        assert_eq!(*said.borrow(), ["wait", "new", "wait", "new", "wait", "new"]);
        assert_eq!(*woken.borrow(), [40, 55]);
        let asked = asked.borrow();
        assert!(asked.iter().any(|l| l.contains(" 55")) && asked.iter().all(|l| !l.contains(" 40")), "the late microphone was not woken, or one woken before was woken again: {asked:?}");
        assert_eq!(asked.iter().filter(|l| l.contains("get-volume")).count(), 1, "the late microphone was woken more than once");
    }

    #[test]
    fn a_microphone_with_no_level_is_not_touched() {
        let asked = RefCell::new(0);
        let none = |_: &[String]| {
            *asked.borrow_mut() += 1;
            None
        };
        assert!(!wake_one(5, &Note::new("none").0, &none));
        assert_eq!(*asked.borrow(), 1, "only asked its level");
    }

    #[test]
    fn a_sound_card_being_added_is_heard_and_nothing_else() {
        assert!(card_added(b"add@/devices/pci0000:00/0000:00:14.0/usb1/1-2/1-2:1.0/sound/card1\0ACTION=add\0SUBSYSTEM=sound"));
        assert!(card_added(b"add@/devices/pci0000:00/0000:00:1f.3/sound/card0"));
        for no in [&b"remove@/devices/x/sound/card1"[..], b"add@/devices/x/sound/card1/pcmC1D0c", b"add@/devices/x/sound/card1/controlC1",
                   b"add@/devices/x/input/input5", b"add@/devices/x/sound/cardX", b"add@/devices/x/sound/card", b"libudev\0add@/sound/card1", b""] {
            assert!(!card_added(no), "{}", String::from_utf8_lossy(no));
        }
    }
}
