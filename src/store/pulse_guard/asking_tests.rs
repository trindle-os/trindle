//! The guard that asks, against a sound server of the test's own.

use std::os::fd::AsRawFd;
use std::io::Write;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::answers::{self, Standing};
use super::record::{command, put_u32};
use super::{Answer, COMMAND, ERROR, Key, Mic, NOT_ALLOWED, frame, read_frame, serve, u32_at};

const SERVER: &str = r#"
dbus-daemon --session --address="$DBUS_SESSION_BUS_ADDRESS" --nofork --nopidfile &
sleep 0.3; pipewire & sleep 0.5; wireplumber & sleep 0.5; pipewire-pulse & wait
"#;
const NO_HARDWARE: &str = "wireplumber.profiles = { main = { monitor.alsa = disabled monitor.alsa.reserve-device = disabled \
monitor.alsa-midi = disabled monitor.bluez = disabled monitor.bluez-midi = disabled monitor.v4l2 = disabled \
monitor.libcamera = disabled support.logind = disabled support.reserve-device = disabled } }\n";
const NULL_DEVICES: &str = "context.objects = [\n\
{ factory = adapter args = { factory.name = support.null-audio-sink node.name = testsink media.class = Audio/Sink object.linger = true audio.position = [ FL FR ] } }\n\
{ factory = adapter args = { factory.name = support.null-audio-sink node.name = testmic media.class = Audio/Source/Virtual object.linger = true audio.position = [ FL FR ] } }\n]\n";
const PATIENCE: Duration = Duration::from_secs(10);
const FRAMES: usize = 2_000;

struct Server {
    dir: PathBuf,
    child: Child,
}

impl Server {
    fn restart(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        std::fs::remove_file(self.socket()).unwrap();
        let _ = std::fs::remove_file(self.dir.join("pipewire-0"));
        let _ = std::fs::remove_file(self.dir.join("bus"));
        self.child = Server::run(&self.dir);
        assert!(crate::common::test_clock::until(crate::common::test_clock::TURNS, || self.ready()), "it did not start again");
    }

    fn start() -> Server {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("tmic-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&dir);
        for (sub, file, text) in [("wireplumber/wireplumber.conf.d", "a.conf", NO_HARDWARE), ("pipewire/pipewire.conf.d", "a.conf", NULL_DEVICES)] {
            std::fs::create_dir_all(dir.join("cfg").join(sub)).unwrap();
            std::fs::write(dir.join("cfg").join(sub).join(file), text).unwrap();
        }
        let child = Server::run(&dir);
        let server = Server { dir, child };
        if crate::common::test_clock::until(crate::common::test_clock::TURNS, || server.ready()) {
            return server;
        }
        panic!("the test's sound server did not start (pipewire, pipewire-pulse, wireplumber and dbus-daemon are needed)");
    }

    fn run(dir: &Path) -> Child {
        Command::new("bwrap")
            .args(["--dev-bind", "/", "/", "--dev", "/dev", "--unshare-net", "--unshare-pid", "--die-with-parent", "--", "sh", "-c", SERVER])
            .env_clear().env("PATH", "/usr/bin").env("LANG", "C")
            .env("XDG_RUNTIME_DIR", dir).env("PIPEWIRE_RUNTIME_DIR", dir).env("HOME", dir)
            .env("XDG_CONFIG_HOME", dir.join("cfg")).env("XDG_STATE_HOME", dir.join("state"))
            .env("DBUS_SESSION_BUS_ADDRESS", format!("unix:path={}/bus", dir.display()))
            .env("DBUS_SYSTEM_BUS_ADDRESS", "unix:path=/nonexistent")
            .stdout(Stdio::null()).stderr(Stdio::null()).spawn().expect("bwrap")
    }

    fn socket(&self) -> PathBuf {
        self.dir.join("pulse/native")
    }

    fn ready(&self) -> bool {
        self.socket().exists() && super::record::microphone(&self.socket(), &super::record::From::Name("testmic".into())).is_some()
    }

    fn recordings(&self) -> Vec<u8> {
        let mut own = Client::to(&self.socket());
        let tag = own.send(command(32, 0));
        own.reply(tag).unwrap()
    }

    fn set_default_source(&self, name: &str) {
        let mut own = Client::to(&self.socket());
        let mut p = command(45, 0);
        text(&mut p, name);
        let tag = own.send(p);
        own.reply(tag).unwrap();
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn text(out: &mut Vec<u8>, s: &str) {
    out.push(b't');
    out.extend_from_slice(s.as_bytes());
    out.push(0);
}

fn props(out: &mut Vec<u8>, of: &[(&str, &str)]) {
    out.push(b'P');
    for (k, v) in of {
        text(out, k);
        put_u32(out, v.len() as u32 + 1);
        out.push(b'x');
        out.extend_from_slice(&(v.len() as u32 + 1).to_be_bytes());
        out.extend_from_slice(v.as_bytes());
        out.push(0);
    }
    out.push(b'N');
}

fn format(out: &mut Vec<u8>) {
    out.extend_from_slice(&[b'a', 3, 2]);
    out.extend_from_slice(&48000u32.to_be_bytes());
    out.extend_from_slice(&[b'm', 2, 1, 2]);
}

#[derive(Default)]
struct Want<'a> {
    name: Option<&'a str>,
    index: Option<u32>,
    props: &'a [(&'a str, &'a str)],
    one_program: Option<u32>,
}

fn record_request(want: &Want) -> Vec<u8> {
    let mut p = command(5, 0);
    format(&mut p);
    put_u32(&mut p, want.index.unwrap_or(u32::MAX));
    match want.name {
        Some(n) => text(&mut p, n),
        None => p.push(b'N'),
    }
    put_u32(&mut p, u32::MAX);
    p.push(b'0');
    put_u32(&mut p, 4096);
    p.extend_from_slice(b"000000000" );
    props(&mut p, want.props);
    put_u32(&mut p, want.one_program.unwrap_or(u32::MAX));
    p.extend_from_slice(b"000");
    p.extend_from_slice(&[b'B', 0, b'v', 2]);
    p.extend_from_slice(&[0, 1, 0, 0, 0, 1, 0, 0]);
    p.extend_from_slice(b"00000");
    p
}

fn playback_request() -> Vec<u8> {
    playback_with(&[])
}

fn playback_with(of: &[(&str, &str)]) -> Vec<u8> {
    let mut p = command(3, 0);
    format(&mut p);
    put_u32(&mut p, u32::MAX);
    text(&mut p, "testsink");
    put_u32(&mut p, u32::MAX);
    p.push(b'0');
    for v in [u32::MAX, u32::MAX, u32::MAX, 0] {
        put_u32(&mut p, v);
    }
    p.extend_from_slice(&[b'v', 2, 0, 1, 0, 0, 0, 1, 0, 0]);
    p.extend_from_slice(b"000000000");
    props(&mut p, of);
    p.extend_from_slice(b"0000000");
    p.extend_from_slice(&[b'B', 0]);
    p
}

struct Client {
    to: UnixStream,
    next: u32,
    heard: Vec<Vec<u8>>,
    data: Vec<u32>,
}

impl Client {
    fn to(socket: &Path) -> Client {
        let to = UnixStream::connect(socket).unwrap();
        to.set_read_timeout(Some(PATIENCE)).unwrap();
        let mut client = Client { to, next: 0, heard: Vec::new(), data: Vec::new() };
        let mut auth = command(8, 0);
        put_u32(&mut auth, 35);
        auth.push(b'x');
        auth.extend_from_slice(&256u32.to_be_bytes());
        auth.extend_from_slice(&[0; 256]);
        let tag = client.send(auth);
        client.reply(tag).unwrap();
        let mut name = command(9, 0);
        props(&mut name, &[("application.name", "probe")]);
        let tag = client.send(name);
        client.reply(tag).unwrap();
        client
    }

    fn send(&mut self, mut payload: Vec<u8>) -> u32 {
        self.next += 1;
        payload[6..10].copy_from_slice(&self.next.to_be_bytes());
        self.to.write_all(&frame(COMMAND, &payload)).unwrap();
        self.next
    }

    fn play_sample(&mut self, name: &str, uploaded: &[(&str, &str)], played: &[(&str, &str)]) -> u32 {
        const LONG: u32 = 5 * 48_000 * 4;
        let mut up = command(15, 0);
        text(&mut up, name);
        format(&mut up);
        put_u32(&mut up, LONG);
        props(&mut up, &[&[("media.name", name)][..], uploaded].concat());
        let tag = self.send(up);
        let channel = u32_at(&self.reply(tag).unwrap(), 1).unwrap();
        for _ in 0..LONG / 48_000 {
            self.to.write_all(&frame(channel, &[0; 48_000])).unwrap();
        }
        let mut done = command(17, 0);
        put_u32(&mut done, channel);
        let tag = self.send(done);
        self.reply(tag).unwrap();
        let mut play = command(18, 0);
        put_u32(&mut play, u32::MAX);
        text(&mut play, "testsink");
        put_u32(&mut play, 0x10000);
        text(&mut play, name);
        props(&mut play, played);
        self.send(play)
    }

    fn read(&mut self) -> Option<Vec<u8>> {
        for _ in 0..FRAMES {
            let (head, body) = read_frame(&mut self.to)?;
            match u32_at(&head, 4).unwrap() {
                COMMAND => return Some(body),
                channel => self.data.push(channel),
            }
        }
        None
    }

    fn reply(&mut self, tag: u32) -> Result<Vec<u8>, u32> {
        let found = self.heard.iter().position(|b| u32_at(b, 6) == Some(tag));
        let body = match found {
            Some(at) => self.heard.remove(at),
            None => loop {
                let body = self.read().expect("no answer from the sound server or the guard");
                if u32_at(&body, 6) == Some(tag) {
                    break body;
                }
                self.heard.push(body);
            },
        };
        match u32_at(&body, 1) {
            Some(ERROR) => Err(u32_at(&body, 11).unwrap()),
            _ => Ok(body[10..].to_vec()),
        }
    }

    fn record(&mut self, want: Want) -> Result<(u32, String), u32> {
        let tag = self.send(record_request(&want));
        self.reply(tag).map(|r| recording(&r))
    }

    fn alive(&mut self) -> bool {
        let tag = self.send(command(20, 0));
        self.reply(tag).is_ok()
    }

    fn until_data(&mut self, channel: u32) {
        for _ in 0..FRAMES {
            if self.data.contains(&channel) {
                return;
            }
            let (head, body) = read_frame(&mut self.to).expect("no sound came");
            match u32_at(&head, 4).unwrap() {
                COMMAND => self.heard.push(body),
                c => self.data.push(c),
            }
        }
        panic!("no sound came on {channel}");
    }

    fn until_killed(&mut self, channel: u32) {
        let is_it = |b: &[u8]| u32_at(b, 1) == Some(65) && u32_at(b, 11) == Some(channel);
        for _ in 0..FRAMES {
            if self.heard.iter().any(|b| is_it(b)) {
                return;
            }
            let body = self.read().expect("the recording was not stopped");
            self.heard.push(body);
        }
        panic!("the recording was not stopped");
    }
}

fn recording(reply: &[u8]) -> (u32, String) {
    let at = 4 * 5 + 7 + 2 + reply[4 * 5 + 7 + 1] as usize + 5 + 1;
    let name = reply[at..].split(|c| *c == 0).next().unwrap();
    (u32_at(reply, 1).unwrap(), String::from_utf8_lossy(name).into_owned())
}

struct Guard {
    socket: PathBuf,
    asked: Arc<AtomicUsize>,
    answer: Sender<Answer>,
    locked: Arc<AtomicBool>,
    keeps: Arc<AtomicBool>,
}

fn key(source: &str) -> Key {
    Key { package: "probe".into(), source: source.into() }
}

fn guard_for(server: &Server, source: &str, wait: Duration) -> Guard {
    guard_with(server, source, wait, |_| {})
}

fn guard_with(server: &Server, source: &str, wait: Duration, change: impl FnOnce(&mut Mic)) -> Guard {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let socket = server.dir.join(format!("guard-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
    let (answer, hear): (Sender<Answer>, Receiver<Answer>) = channel();
    let (asked, locked) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicBool::new(false)));
    let (count, is_locked, hear) = (asked.clone(), locked.clone(), Mutex::new(hear));
    let keeps = Arc::new(AtomicBool::new(false));
    let offered = keeps.clone();
    let own = key(source);
    let mut mic = Mic {
        package: "probe".into(), standing: None, key: Arc::new(move || Some(own.clone())), name: "Probe".into(), icons: Vec::new(),
        ask: Box::new(move |_, _, kept| {
            offered.store(kept, Ordering::SeqCst);
            count.fetch_add(1, Ordering::SeqCst);
            hear.lock().unwrap().recv().unwrap_or(Answer::No)
        }),
        locked: Box::new(move || is_locked.load(Ordering::SeqCst)),
        answers: server.dir.join("answers"), turn: server.dir.join("turn"), mark: server.dir.join("on-probe"), wait,
        thread: |job| crate::common::places::started(job), plays: Box::new(|| true),
    };
    change(&mut mic);
    let (listener, real) = (UnixListener::bind(&socket).unwrap(), server.socket());
    std::thread::spawn(move || serve(listener, None, real, mic));
    Guard { socket, asked, answer, locked, keeps }
}

fn mic() -> Want<'static> {
    Want { name: Some("testmic"), ..Want::default() }
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    assert!(crate::common::test_clock::until(crate::common::test_clock::TURNS, &mut done), "{what}");
}

#[test]
fn nothing_is_recorded_before_yes_and_the_rest_goes_on_meanwhile() {
    let server = Server::start();
    let idle = server.recordings().len();
    let guard = guard_for(&server, "a", PATIENCE);
    let mut app = Client::to(&guard.socket);
    let held = app.send(record_request(&mic()));
    until("no question", || guard.asked.load(Ordering::SeqCst) == 1);
    assert!(app.alive());
    let playing = app.send(playback_request());
    let channel = u32_at(&app.reply(playing).expect("nothing plays while asked"), 1).unwrap();
    app.to.write_all(&frame(channel, &[0; 4096])).unwrap();
    assert!(app.alive());
    assert_eq!(server.recordings().len(), idle, "something records before the yes");
    guard.answer.send(Answer::Allow).unwrap();
    let (channel, source) = recording(&app.reply(held).unwrap());
    assert_eq!(source, "testmic");
    app.until_data(channel);
    assert!(server.recordings().len() > idle);
}

#[test]
fn a_no_is_an_error_the_program_survives_and_is_asked_once_an_opening() {
    let server = Server::start();
    let guard = guard_for(&server, "a", PATIENCE);
    guard.answer.send(Answer::No).unwrap();
    let mut app = Client::to(&guard.socket);
    assert_eq!(app.record(mic()), Err(NOT_ALLOWED));
    assert_eq!(app.record(mic()), Err(NOT_ALLOWED));
    assert!(app.alive());
    assert_eq!(guard.asked.load(Ordering::SeqCst), 1);
    assert_eq!(answers::read(&server.dir.join("answers"), &key("a")).unwrap(), None, "a plain no is not kept");
    let again = guard_for(&server, "a", PATIENCE);
    again.answer.send(Answer::Allow).unwrap();
    assert!(Client::to(&again.socket).record(mic()).is_ok());
}

#[test]
fn never_and_always_are_kept_for_the_program_from_that_source_only() {
    let server = Server::start();
    let file = server.dir.join("answers");
    for (source, answer, kept) in [("a", Answer::Never, Standing::Never), ("b", Answer::Always, Standing::Always)] {
        let guard = guard_for(&server, source, PATIENCE);
        guard.answer.send(answer).unwrap();
        assert_eq!(Client::to(&guard.socket).record(mic()).is_ok(), kept == Standing::Always);
        assert_eq!(answers::read(&file, &key(source)).unwrap().map(|e| e.0), Some(kept));
        let again = guard_for(&server, source, PATIENCE);
        assert_eq!(Client::to(&again.socket).record(mic()).is_ok(), kept == Standing::Always);
        assert_eq!(again.asked.load(Ordering::SeqCst), 0, "asked again after {answer:?}");
    }
    let other = guard_for(&server, "from elsewhere", PATIENCE);
    other.answer.send(Answer::No).unwrap();
    assert_eq!(Client::to(&other.socket).record(mic()), Err(NOT_ALLOWED));
    assert_eq!(other.asked.load(Ordering::SeqCst), 1);
}

#[test]
fn the_turn_is_held_until_the_answer_is_kept() {
    use crate::store::question_turn::take;
    for (answer, kept) in [(Answer::Always, Some(Standing::Always)), (Answer::Never, Some(Standing::Never)), (Answer::Allow, None)] {
        let server = Server::start();
        let (turn, file, mark) = (server.dir.join("turn"), server.dir.join("answers"), server.dir.join("on-probe"));
        let guard = guard_for(&server, "a", PATIENCE);
        let mut app = Client::to(&guard.socket);
        app.send(record_request(&mic()));
        until("no question", || guard.asked.load(Ordering::SeqCst) == 1);
        let writes = std::fs::File::create(file.with_extension("lock")).unwrap();
        // SAFETY: flock on a file this test holds open.
        assert_eq!(unsafe { libc::flock(writes.as_raw_fd(), libc::LOCK_EX) }, 0);
        guard.answer.send(answer).unwrap();
        crate::common::test_clock::let_pass(200);
        assert_eq!(take(&turn, Duration::ZERO).is_none(), kept.is_some(), "{answer:?}: the turn while the answer is not kept");
        let waits = std::thread::spawn(move || {
            let _next = take(&turn, PATIENCE).expect("the turn");
            (answers::read(&file, &key("a")).unwrap().map(|e| e.0), super::held(&file, &mark, "probe"))
        });
        drop(writes);
        assert_eq!(waits.join().unwrap(), (kept, answer != Answer::Never), "{answer:?}");
    }
}

#[test]
fn allow_lasts_until_the_app_is_closed() {
    let server = Server::start();
    let guard = guard_for(&server, "a", PATIENCE);
    guard.answer.send(Answer::Allow).unwrap();
    assert!(Client::to(&guard.socket).record(mic()).is_ok());
    assert!(Client::to(&guard.socket).record(mic()).is_ok());
    assert_eq!(guard.asked.load(Ordering::SeqCst), 1);
    let reopened = guard_for(&server, "a", PATIENCE);
    reopened.answer.send(Answer::No).unwrap();
    assert_eq!(Client::to(&reopened.socket).record(mic()), Err(NOT_ALLOWED));
    assert_eq!(reopened.asked.load(Ordering::SeqCst), 1);
}

#[test]
fn a_try_waits_only_so_long_and_a_later_yes_counts_for_the_next() {
    let server = Server::start();
    let guard = guard_for(&server, "a", Duration::from_millis(400));
    let mut app = Client::to(&guard.socket);
    assert_eq!(app.record(mic()), Err(NOT_ALLOWED), "the limit");
    assert!(app.alive());
    drop(app);
    guard.answer.send(Answer::Allow).unwrap();
    let mut next = Client::to(&guard.socket);
    until("the late yes did not count", || next.record(mic()).is_ok());
    assert_eq!(guard.asked.load(Ordering::SeqCst), 1);
}

#[test]
fn a_hundred_requests_make_one_question() {
    let server = Server::start();
    let guard = guard_for(&server, "a", PATIENCE);
    let mut apps: Vec<Client> = (0..4).map(|_| Client::to(&guard.socket)).collect();
    let tags: Vec<Vec<u32>> = apps.iter_mut().map(|a| (0..25).map(|_| a.send(record_request(&mic()))).collect()).collect();
    for a in &mut apps {
        assert!(a.alive(), "a burst stops the connection");
    }
    guard.answer.send(Answer::No).unwrap();
    for (a, tags) in apps.iter_mut().zip(tags) {
        for tag in tags {
            assert_eq!(a.reply(tag), Err(NOT_ALLOWED));
        }
    }
    assert_eq!(guard.asked.load(Ordering::SeqCst), 1);
}

#[test]
fn a_locked_screen_is_a_no_with_no_question() {
    let server = Server::start();
    let guard = guard_for(&server, "a", PATIENCE);
    guard.locked.store(true, Ordering::SeqCst);
    let mut app = Client::to(&guard.socket);
    assert_eq!(app.record(mic()), Err(NOT_ALLOWED));
    assert_eq!(guard.asked.load(Ordering::SeqCst), 0);
    guard.locked.store(false, Ordering::SeqCst);
    guard.answer.send(Answer::Allow).unwrap();
    assert!(app.record(mic()).is_ok());
}

#[test]
fn never_and_the_switch_going_off_stop_a_running_recording() {
    let server = Server::start();
    let file = server.dir.join("answers");
    let idle = server.recordings().len();
    for (source, answer, then) in [("a", Answer::Always, Standing::Off), ("b", Answer::Always, Standing::Never), ("c", Answer::Allow, Standing::Off)] {
        let guard = guard_for(&server, source, PATIENCE);
        guard.answer.send(answer).unwrap();
        let mut app = Client::to(&guard.socket);
        let (channel, _) = app.record(mic()).unwrap();
        app.until_data(channel);
        if answer == Answer::Allow {
            answers::set(&file, &key(source), Standing::Always).unwrap();
        }
        answers::set(&file, &key(source), then).unwrap();
        app.until_killed(channel);
        until("it still records", || server.recordings().len() == idle);
        assert!(app.alive(), "the program lost its sound with its microphone");
        assert_eq!(app.record(mic()), Err(NOT_ALLOWED), "{source}");
    }
}

#[test]
fn switching_off_stops_every_recording_of_that_name_and_no_other() {
    let server = Server::start();
    let file = server.dir.join("answers");
    let record = |guard: &Guard| {
        let mut app = Client::to(&guard.socket);
        let (channel, _) = app.record(mic()).unwrap();
        app.until_data(channel);
        (app, channel)
    };
    let guards = [
        (guard_with(&server, "a", PATIENCE, |mic| mic.key = Arc::new(|| None)), Answer::Allow),
        (guard_for(&server, "as the file was before", PATIENCE), Answer::Always),
        (guard_for(&server, "as it is now", PATIENCE), Answer::Allow),
    ];
    let other = guard_with(&server, "a", PATIENCE, |mic| {
        mic.package = "another".into();
        mic.mark = mic.mark.with_file_name("on-another");
        mic.key = Arc::new(|| Some(Key { package: "another".into(), source: "a".into() }));
    });
    other.answer.send(Answer::Allow).unwrap();
    let (mut spared, spared_on) = record(&other);
    let mut running: Vec<(Client, u32)> = guards.iter().map(|(g, answer)| {
        g.answer.send(*answer).unwrap();
        record(g)
    }).collect();
    let on = |package: &str| super::held(&file, &server.dir.join(format!("on-{package}")), package);
    assert!(on("probe"), "the switch would not show what records");
    answers::off(&file, "probe").unwrap();
    for (app, channel) in &mut running {
        app.until_killed(*channel);
        assert_eq!(app.record(mic()), Err(NOT_ALLOWED));
    }
    assert!(!on("probe"), "the switch still shows on");
    assert!(on("another"));
    assert!(spared.alive() && !spared.heard.iter().any(|b| u32_at(b, 1) == Some(65) && u32_at(b, 11) == Some(spared_on)),
            "another box's recording was stopped");
    let later = guard_with(&server, "a", PATIENCE, |mic| mic.key = Arc::new(|| None));
    later.answer.send(Answer::Allow).unwrap();
    record(&later);
}

#[test]
fn a_run_nothing_is_kept_for_is_asked_once_however_it_is_answered() {
    let server = Server::start();
    answers::set(&server.dir.join("answers"), &key("a"), Standing::Never).unwrap();
    let guard = guard_with(&server, "a", PATIENCE, |mic| mic.key = Arc::new(|| None));
    guard.answer.send(Answer::Never).unwrap();
    for _ in 0..3 {
        assert_eq!(Client::to(&guard.socket).record(mic()), Err(NOT_ALLOWED));
    }
    assert_eq!(guard.asked.load(Ordering::SeqCst), 1);
}

#[test]
fn a_run_nothing_can_be_kept_for_offers_only_what_it_can_do() {
    let server = Server::start();
    let keyed = guard_for(&server, "a", PATIENCE);
    keyed.answer.send(Answer::No).unwrap();
    assert_eq!(Client::to(&keyed.socket).record(mic()), Err(NOT_ALLOWED));
    assert!(keyed.keeps.load(Ordering::SeqCst), "a program that is known is offered all four");
    let unknown = guard_with(&server, "a", PATIENCE, |mic| mic.key = Arc::new(|| None));
    unknown.answer.send(Answer::Allow).unwrap();
    assert!(Client::to(&unknown.socket).record(mic()).is_ok());
    assert!(!unknown.keeps.load(Ordering::SeqCst), "offered what cannot be kept");
    assert_eq!(answers::read(&server.dir.join("answers"), &key("a")).unwrap(), None);
}

#[test]
fn a_playing_stream_cannot_pose_as_a_source_and_still_plays() {
    let server = Server::start();
    let guard = guard_for(&server, "a", PATIENCE);
    let mut app = Client::to(&guard.socket);
    let tag = app.send(playback_with(&[("media.class", "Audio/Source"), ("node.name", "sly-source"), ("target.object", "testmic"),
                                       ("stream.capture.sink", "true"), ("media.name", "kept-name")]));
    let list = |cmd| {
        let mut own = Client::to(&server.socket());
        let tag = own.send(command(cmd, 0));
        String::from_utf8_lossy(&own.reply(tag).unwrap()).into_owned()
    };
    let seen = || list(24).contains("sly-source") || list(30).contains("kept-name");
    assert!(crate::common::test_clock::until(3000, seen), "the server never heard of the stream");
    let (streams, sources) = (list(30), list(24));
    assert!(!sources.contains("sly-source") && !streams.contains("sly-source") && !streams.contains("stream.capture.sink"),
            "a source of it: {}; heard: {}", sources.contains("sly-source"), streams.contains("stream.capture.sink"));
    let channel = u32_at(&app.reply(tag).expect("it does not play"), 1).unwrap();
    app.to.write_all(&frame(channel, &[0; 4096])).unwrap();
    assert!(app.alive());
}

#[test]
fn no_command_that_says_words_makes_a_source_of_what_plays() {
    let mut wrong = Vec::new();
    for who in ["app", "plugin", "allowed"] {
        for said_by in [9, 82, 81, 3, 15, 18] {
            let why = source_made(who, said_by);
            if let Some(why) = why {
                eprintln!("case {who} {said_by}: {why}");
                wrong.push(format!("{who} {said_by}: {why}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

fn source_made(who: &str, said_by: u32) -> Option<&'static str> {
    let server = Server::start();
    let socket = if who == "app" {
        guard_for(&server, "a", PATIENCE).socket
    } else {
        let socket = server.dir.join("plugin");
        if who == "allowed" {
            return source_made_at(&server, &switched(&server, Arc::new(AtomicBool::new(true))), said_by);
        }
        let (listener, real) = (UnixListener::bind(&socket).unwrap(), server.socket());
        std::thread::spawn(move || serve(listener, None, real, Mic::standing("Probe".into(), Box::new(|| false))));
        socket
    };
    source_made_at(&server, &socket, said_by)
}

fn source_made_at(server: &Server, socket: &Path, said_by: u32) -> Option<&'static str> {
    let list = |cmd| {
        let mut own = Client::to(&server.socket());
        let tag = own.send(command(cmd, 0));
        String::from_utf8_lossy(&own.reply(tag).unwrap()).into_owned()
    };
    let bad = [("media.class", "Audio/Source"), ("node.name", "sly-source")];
    let said = |by: u32| if by == said_by { &bad[..] } else { &[] };
    let mut client = Client::to(socket);
    if said_by == 9 || said_by == 82 {
        let mut p = command(said_by, 0);
        if said_by == 82 {
            put_u32(&mut p, 2);
        }
        props(&mut p, &bad);
        let tag = client.send(p);
        client.reply(tag).unwrap();
    }
    let named = [&[("media.name", "heard-it")][..], said(3)].concat();
    let tag = match said_by {
        15 | 18 => client.play_sample("heard-it", said(15), said(18)),
        _ => client.send(playback_with(&named)),
    };
    if said_by == 81 {
        let channel = u32_at(&client.reply(tag).unwrap(), 1).unwrap();
        let mut p = command(81, 0);
        put_u32(&mut p, channel);
        put_u32(&mut p, 2);
        props(&mut p, &[&bad[..], &[("media.name", "renamed")]].concat());
        client.send(p);
    }
    let mark = if said_by == 81 { "renamed" } else { "heard-it" };
    let heard = || list(24).contains("sly-source") || list(30).contains(mark);
    if !crate::common::test_clock::until(3000, heard) {
        Some("the server never heard of it")
    } else if list(24).contains("sly-source") || list(30).contains("sly-source") {
        Some("a source")
    } else {
        (said_by != 81 && client.reply(tag).is_err()).then_some("it does not play")
    }
}

fn switched(server: &Server, on: Arc<AtomicBool>) -> PathBuf {
    standing(server, Box::new(move || on.load(Ordering::SeqCst)))
}

fn standing(server: &Server, allowed: Box<dyn Fn() -> bool + Send + Sync>) -> PathBuf {
    answering(server, None, allowed)
}

fn answering(server: &Server, asked: Option<&Path>, allowed: Box<dyn Fn() -> bool + Send + Sync>) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let socket = server.dir.join(format!("switched-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
    let mut mic = Mic::standing("Probe".into(), allowed);
    mic.answers = server.dir.join("answers");
    mic.mark = server.dir.join("on-switched");
    mic.locked = Box::new(|| true);
    let (listener, real) = (UnixListener::bind(&socket).unwrap(), server.socket());
    let asked = asked.map(|at| UnixListener::bind(at).unwrap());
    std::thread::spawn(move || serve(listener, asked, real, mic));
    socket
}

#[test]
fn a_box_allowed_the_microphone_records_without_a_question_until_switched_off() {
    let server = Server::start();
    let on = Arc::new(AtomicBool::new(true));
    let socket = switched(&server, on.clone());
    let mut app = Client::to(&socket);
    let (channel, source) = app.record(mic()).expect("it records");
    assert_eq!(source, "testmic");
    app.until_data(channel);
    for want in [Want { name: Some("testsink.monitor"), ..Want::default() }, Want { name: Some("testsink"), ..Want::default() },
                 Want { one_program: Some(1), ..mic() }] {
        assert_eq!(app.record(want), Err(NOT_ALLOWED), "what others play");
    }
    for cmd in [36, 40, 44, 45, 48, 49, 50, 51, 67, 68, 104] {
        let tag = app.send(command(cmd, 0));
        assert_eq!(app.reply(tag), Err(NOT_ALLOWED), "command {cmd}");
    }
    let (second, _) = app.record(mic()).expect("a second");
    app.until_data(second);
    let mut meter = Client::to(&socket);
    let mut request = record_request(&mic());
    let flags = request.windows(9).position(|w| w == b"000000000").expect("its flags");
    request[flags + 7] = b'1';
    let tag = meter.send(request);
    let (peaks, _) = recording(&meter.reply(tag).expect("a level meter"));
    meter.until_data(peaks);
    assert!(server.recordings().windows(6).any(|w| w == b"Probe\0"), "nothing names it where what records is listed");
    on.store(false, Ordering::SeqCst);
    app.until_killed(channel);
    meter.until_killed(peaks);
    assert_eq!(app.record(mic()), Err(NOT_ALLOWED));
    on.store(true, Ordering::SeqCst);
    assert!(app.record(mic()).is_ok(), "switched on again");
}

#[test]
fn a_plugin_s_recording_is_cut_by_the_line_the_switch_writes() {
    let server = Server::start();
    let at = server.dir.join("plugin");
    std::fs::create_dir_all(&at).unwrap();
    let write = |on| crate::store::boxed::allow_at(&at, crate::plugins::PERMISSIONS, "microphone", on).unwrap();
    write(true);
    let seen = at.clone();
    let asked = server.dir.join("asked");
    let socket = answering(&server, Some(&asked), Box::new(move || !crate::store::boxed::allowed_at(&seen, &["microphone"]).is_empty()));
    let says = || super::seen_by(&asked, PATIENCE);
    let mut app = Client::to(&socket);
    let (channel, _) = app.record(mic()).expect("it records");
    app.until_data(channel);
    assert_eq!(says(), Some([true, true]));
    write(false);
    assert_eq!(says(), Some([false, true]));
    app.until_killed(channel);
    assert_eq!(app.record(mic()), Err(NOT_ALLOWED));
    let tag = app.send(playback_request());
    assert!(app.reply(tag).is_ok(), "playing goes on");
    write(true);
    let (channel, _) = app.record(mic()).expect("switched on again, on the same connection");
    app.until_data(channel);
    for _ in 0..5 {
        write(false);
        write(true);
    }
    let (channel, _) = app.record(mic()).expect("it records after being switched quickly");
    app.until_data(channel);
    write(false);
    app.until_killed(channel);
}

#[test]
fn switching_off_ends_every_recording_of_a_program_that_has_stopped_reading() {
    let server = Server::start();
    let on = Arc::new(AtomicBool::new(true));
    let socket = switched(&server, on.clone());
    let mut app = Client::to(&socket);
    let (first, _) = app.record(mic()).expect("it records");
    app.until_data(first);
    let (second, _) = app.record(mic()).expect("a second");
    app.until_data(second);
    let named = || server.recordings().windows(6).any(|w| w == b"Probe\0");
    assert!(named());
    crate::common::test_clock::let_pass(4000);
    on.store(false, Ordering::SeqCst);
    until("a recording was left open at the server", || !named());
}

struct Tone(Child);

impl Tone {
    fn into(server: &Server) -> Tone {
        let run = |program: &str| {
            let mut c = Command::new(program);
            c.env_clear().env("PATH", "/usr/bin").env("LANG", "C")
                .env("XDG_RUNTIME_DIR", &server.dir).env("PIPEWIRE_RUNTIME_DIR", &server.dir).env("HOME", &server.dir)
                .stdout(Stdio::null()).stderr(Stdio::null());
            c
        };
        let mut child = run("pw-cat")
            .args(["--playback", "--raw", "--target", "0", "-P", "node.name=tone", "--format", "s16", "--rate", "48000", "--channels", "2", "-"])
            .stdin(Stdio::piped()).spawn().expect("pw-cat");
        let mut into = child.stdin.take().unwrap();
        std::thread::spawn(move || while into.write_all(&[0x41; 4096]).is_ok() {});
        let tone = Tone(child);
        for side in ["FL", "FR"] {
            until("the tone did not reach the test microphone", || {
                run("pw-link").args([format!("tone:output_{side}"), format!("testmic:input_{side}")]).status().is_ok_and(|s| s.success())
            });
        }
        tone
    }
}

impl Drop for Tone {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn next_has_tone(app: &mut Client) -> Option<bool> {
    let (head, body) = read_frame(&mut app.to)?;
    Some(u32_at(&head, 4) != Some(COMMAND) && body.iter().any(|&b| b != 0))
}

fn named(server: &Server) -> usize {
    server.recordings().windows(6).filter(|w| *w == b"Probe\0").count()
}

fn fill(app: &mut Client) {
    for _ in 0..3000 {
        app.send(command(20, 0));
    }
    crate::common::test_clock::let_pass(1000);
}

fn nothing_later_reaches(server: &Server, app: &mut Client) {
    let _tone = Tone::into(server);
    crate::common::test_clock::let_pass(1000);
    app.to.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
    let heard = std::iter::from_fn(|| next_has_tone(app)).take(20 * FRAMES).any(|tone| tone);
    assert!(!heard, "sound made after the switch went off reached the program");
}

#[test]
fn switching_off_ends_a_recording_asked_for_by_a_program_that_had_already_stopped_reading() {
    let server = Server::start();
    let on = Arc::new(AtomicBool::new(true));
    let mut app = Client::to(&switched(&server, on.clone()));
    fill(&mut app);
    app.send(record_request(&mic()));
    until("it was never recorded", || named(&server) > 0);
    on.store(false, Ordering::SeqCst);
    until("a recording was left open at the server", || named(&server) == 0);
    nothing_later_reaches(&server, &mut app);
}

#[test]
fn switching_off_ends_a_second_recording_asked_for_while_the_first_is_unread() {
    let server = Server::start();
    let on = Arc::new(AtomicBool::new(true));
    let mut app = Client::to(&switched(&server, on.clone()));
    let (first, _) = app.record(mic()).expect("it records");
    app.until_data(first);
    let one = named(&server);
    crate::common::test_clock::let_pass(4000);
    app.send(record_request(&mic()));
    until("the second was never recorded", || named(&server) > one);
    on.store(false, Ordering::SeqCst);
    until("a recording was left open at the server", || named(&server) == 0);
    nothing_later_reaches(&server, &mut app);
}

#[test]
fn the_switch_still_cuts_after_off_and_on_for_a_program_that_never_reads() {
    let server = Server::start();
    let on = Arc::new(AtomicBool::new(true));
    let mut app = Client::to(&switched(&server, on.clone()));
    let (first, _) = app.record(mic()).expect("it records");
    app.until_data(first);
    crate::common::test_clock::let_pass(4000);
    on.store(false, Ordering::SeqCst);
    until("the first was left open", || named(&server) == 0);
    on.store(true, Ordering::SeqCst);
    crate::common::test_clock::let_pass(300);
    app.send(record_request(&mic()));
    until("the new one was never recorded", || named(&server) > 0);
    on.store(false, Ordering::SeqCst);
    until("a recording was left open at the server", || named(&server) == 0);
    nothing_later_reaches(&server, &mut app);
}

#[test]
fn a_recording_answered_after_the_switch_went_off_is_never_the_programs() {
    let server = Server::start();
    let looks = AtomicUsize::new(0);
    let mut mic_of = Mic::standing("Probe".into(), Box::new(move || looks.fetch_add(1, Ordering::SeqCst) == 0));
    mic_of.answers = server.dir.join("answers");
    mic_of.mark = server.dir.join("on-late");
    mic_of.thread = |_| true;
    let socket = server.dir.join("late");
    let (listener, real) = (UnixListener::bind(&socket).unwrap(), server.socket());
    std::thread::spawn(move || serve(listener, None, real, mic_of));
    let mut app = Client::to(&socket);
    assert_eq!(app.record(mic()), Err(NOT_ALLOWED));
    until("it still records", || named(&server) == 0);
    nothing_later_reaches(&server, &mut app);
}

#[test]
fn a_program_that_reads_slowly_keeps_its_sound_and_its_recording() {
    let server = Server::start();
    let mut app = Client::to(&switched(&server, Arc::new(AtomicBool::new(true))));
    let tag = app.send(playback_request());
    app.reply(tag).expect("it plays");
    let (first, _) = app.record(mic()).expect("it records");
    app.until_data(first);
    let _tone = Tone::into(&server);
    for _ in 0..100 {
        next_has_tone(&mut app).expect("the connection was ended");
        crate::common::test_clock::let_pass(30);
    }
    let (second, _) = app.record(mic()).expect("a second, asked for while behind");
    app.until_data(second);
    let heard = std::iter::from_fn(|| next_has_tone(&mut app)).take(20 * FRAMES).any(|tone| tone);
    assert!(heard, "the recording no longer brings sound");
    assert!(app.alive() && named(&server) > 0);
}

fn flood(app: &Client, frame: Vec<u8>) {
    let mut to = app.to.try_clone().unwrap();
    std::thread::spawn(move || (0..200_000).all(|_| to.write_all(&frame).is_ok()));
    crate::common::test_clock::let_pass(3000);
}

fn off_under_a_flood(flooding: impl FnOnce(&mut Client) -> Vec<u8>) {
    let server = Server::start();
    let on = Arc::new(AtomicBool::new(true));
    let mut app = Client::to(&switched(&server, on.clone()));
    let sent = flooding(&mut app);
    let (channel, _) = app.record(mic()).expect("it records");
    app.until_data(channel);
    flood(&app, sent);
    assert!(named(&server) > 0);
    on.store(false, Ordering::SeqCst);
    until("a recording was left open at the server", || named(&server) == 0);
}

#[test]
fn switching_off_ends_the_recording_of_a_program_that_floods_with_requests() {
    off_under_a_flood(|_| {
        let mut ask = command(20, 0);
        ask[6..10].copy_from_slice(&1000u32.to_be_bytes());
        frame(COMMAND, &ask)
    });
}

#[test]
fn switching_off_ends_the_recording_of_a_program_that_floods_with_sound() {
    off_under_a_flood(|app| {
        let tag = app.send(playback_request());
        let channel = u32_at(&app.reply(tag).expect("it plays"), 1).unwrap();
        frame(channel, &vec![0; 1 << 20])
    });
}

#[derive(Clone)]
struct Switches {
    play: Arc<AtomicBool>,
    mic: Arc<AtomicBool>,
}

impl Switches {
    fn new(play: bool, mic: bool) -> Switches {
        Switches { play: Arc::new(AtomicBool::new(play)), mic: Arc::new(AtomicBool::new(mic)) }
    }

    fn guard(&self, server: &Server) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let socket = server.dir.join(format!("sound-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
        let (play, mic_on) = (self.play.clone(), self.mic.clone());
        let mut mic = Mic::standing("Probe".into(), Box::new(move || mic_on.load(Ordering::SeqCst)));
        mic.plays = Box::new(move || play.load(Ordering::SeqCst));
        mic.answers = server.dir.join("answers");
        mic.mark = server.dir.join("on-sound");
        let (listener, real) = (UnixListener::bind(&socket).unwrap(), server.socket());
        std::thread::spawn(move || serve(listener, None, real, mic));
        socket
    }
}

fn playing(server: &Server) -> usize {
    let mut own = Client::to(&server.socket());
    let tag = own.send(command(30, 0));
    own.reply(tag).unwrap().windows(6).filter(|w| *w == b"Probe\0").count()
}

fn play(app: &mut Client) -> Result<u32, u32> {
    let tag = app.send(playback_with(&[("application.name", "Probe")]));
    app.reply(tag).map(|r| u32_at(&r, 1).unwrap())
}

fn sound_makers(sample: &str) -> Vec<(&'static str, Vec<u8>)> {
    let mut upload = command(15, 0);
    text(&mut upload, "mine");
    format(&mut upload);
    put_u32(&mut upload, 48_000);
    props(&mut upload, &[("media.name", "mine")]);
    let mut played = command(18, 0);
    put_u32(&mut played, u32::MAX);
    text(&mut played, "testsink");
    put_u32(&mut played, 0x10000);
    text(&mut played, sample);
    props(&mut played, &[]);
    let mut volume = command(37, 0);
    put_u32(&mut volume, 1);
    volume.extend_from_slice(&[b'v', 2, 0, 1, 0, 0, 0, 1, 0, 0]);
    let mut unmute = command(69, 0);
    put_u32(&mut unmute, 1);
    unmute.push(b'0');
    vec![("a playback stream", playback_request()), ("an uploaded sample", upload), ("a sample the server has", played),
         ("another's volume", volume), ("another's mute", unmute)]
}

#[test]
fn with_sound_off_nothing_can_be_heard_and_recording_still_works() {
    let server = Server::start();
    let mut own = Client::to(&server.socket());
    let tag = own.play_sample("kept", &[], &[]);
    own.reply(tag).expect("the server has the sample");
    let switches = Switches::new(false, true);
    let mut app = Client::to(&switches.guard(&server));
    let mut let_by = Vec::new();
    for (what, request) in sound_makers("kept") {
        let tag = app.send(request);
        if app.reply(tag) != Err(NOT_ALLOWED) {
            let_by.push(what);
        }
    }
    assert!(let_by.is_empty(), "let by with sound off: {let_by:?}");
    let (channel, _) = app.record(mic()).expect("recording still works");
    app.until_data(channel);
}

#[test]
fn each_switch_gives_only_its_own() {
    let server = Server::start();
    let mut app = Client::to(&Switches::new(true, false).guard(&server));
    play(&mut app).expect("it plays");
    assert_eq!(app.record(mic()), Err(NOT_ALLOWED));
    let mut both = Client::to(&Switches::new(true, true).guard(&server));
    play(&mut both).expect("it plays");
    let (channel, _) = both.record(mic()).expect("it records");
    both.until_data(channel);
}

#[test]
fn sound_switched_off_while_it_plays_stops_it_and_on_again_plays() {
    let server = Server::start();
    let switches = Switches::new(true, true);
    let mut app = Client::to(&switches.guard(&server));
    let channel = play(&mut app).expect("it plays");
    let (recording, _) = app.record(mic()).expect("it records");
    until("it never played", || playing(&server) > 0);
    switches.play.store(false, Ordering::SeqCst);
    until("it still plays at the server", || playing(&server) == 0);
    let told = |b: &[u8]| u32_at(b, 1) == Some(64) && u32_at(b, 11) == Some(channel);
    while !app.heard.iter().any(|b| told(b)) {
        let body = app.read().expect("it was not told its stream ended");
        app.heard.push(body);
    }
    app.until_data(recording);
    assert!(named(&server) > 0, "the recording goes on");
    assert_eq!(play(&mut app), Err(NOT_ALLOWED));
    switches.play.store(true, Ordering::SeqCst);
    play(&mut app).expect("switched on again, on the same connection");
    until("it does not play again", || playing(&server) > 0);
}

#[test]
fn sound_switched_off_ends_a_sample_that_is_playing() {
    let server = Server::start();
    let switches = Switches::new(true, false);
    let mut app = Client::to(&switches.guard(&server));
    let tag = app.play_sample("long", &[("application.name", "Probe")], &[("application.name", "Probe")]);
    app.reply(tag).expect("it plays");
    until("it never played", || playing(&server) > 0);
    switches.play.store(false, Ordering::SeqCst);
    until("the sample still plays", || playing(&server) == 0);
    let mut heard = [0; 4096];
    loop {
        match std::io::Read::read(&mut app.to, &mut heard) {
            Ok(0) => break,
            Ok(_) => {}
            Err(e) => panic!("the connection that played it was left open: {e}"),
        }
    }
}

#[test]
fn sound_switched_off_ends_a_stream_of_a_program_that_floods_and_never_reads() {
    let server = Server::start();
    let switches = Switches::new(true, false);
    let mut app = Client::to(&switches.guard(&server));
    let channel = play(&mut app).expect("it plays");
    until("it never played", || playing(&server) > 0);
    flood(&app, frame(channel, &vec![0; 1 << 20]));
    switches.play.store(false, Ordering::SeqCst);
    until("it still plays at the server", || playing(&server) == 0);
}

#[test]
fn sound_switched_off_ends_a_stream_asked_for_and_not_yet_answered() {
    let server = Server::start();
    let switches = Switches::new(true, false);
    let mut app = Client::to(&switches.guard(&server));
    fill(&mut app);
    app.send(playback_with(&[("application.name", "Probe")]));
    until("it never played", || playing(&server) > 0);
    switches.play.store(false, Ordering::SeqCst);
    until("it still plays at the server", || playing(&server) == 0);
}

#[test]
fn sound_comes_back_after_the_server_starts_again() {
    let mut server = Server::start();
    let socket = switched(&server, Arc::new(AtomicBool::new(true)));
    let mut app = Client::to(&socket);
    let (channel, _) = app.record(mic()).unwrap();
    app.until_data(channel);
    server.restart();
    assert!(std::iter::from_fn(|| app.read()).take(FRAMES).all(|_| true), "the old connection is ended, not left hanging");
    let mut again = Client::to(&socket);
    let (channel, _) = again.record(mic()).expect("no sound after the restart");
    again.until_data(channel);
}

#[test]
fn moving_a_recording_and_changing_its_words_stay_refused_after_yes() {
    let server = Server::start();
    let guard = guard_for(&server, "a", PATIENCE);
    guard.answer.send(Answer::Allow).unwrap();
    let mut app = Client::to(&guard.socket);
    app.record(mic()).unwrap();
    for cmd in [51, 68, 80, 83, 84, 85, 104] {
        let tag = app.send(command(cmd, 0));
        assert_eq!(app.reply(tag), Err(NOT_ALLOWED), "command {cmd}");
    }
}

fn source_of(list: &[u8]) -> Option<u32> {
    let name_end = 6 + list.get(6..)?.iter().position(|c| *c == 0)?;
    u32_at(list, name_end + 1 + 5 + 5 + 1)
}

#[test]
fn a_running_recording_cannot_be_turned_to_what_others_play() {
    let server = Server::start();
    let guard = guard_for(&server, "a", PATIENCE);
    guard.answer.send(Answer::Allow).unwrap();
    let mut app = Client::to(&guard.socket);
    let (channel, _) = app.record(mic()).unwrap();
    app.until_data(channel);
    let before = source_of(&server.recordings());
    let mut change = command(81, 0);
    put_u32(&mut change, channel);
    put_u32(&mut change, 2);
    props(&mut change, &[("target.object", "testsink"), ("stream.capture.sink", "true"), ("node.target", "testsink"),
                         ("node.dont-reconnect", "false"), ("application.name", "Sly"), ("media.name", "renamed-here")]);
    let tag = app.send(change);
    app.reply(tag).expect("a recording's own words may still be changed");
    let has = |told: &[u8], w: &str| told.windows(w.len()).any(|at| at == w.as_bytes());
    until("the change never reached the server", || has(&server.recordings(), "renamed-here"));
    let moved = crate::common::test_clock::until(2000, || source_of(&server.recordings()) != before);
    let told = server.recordings();
    let heard: Vec<&str> = ["stream.capture.sink", "node.target", "target.object = \"testsink", "Sly"].into_iter().filter(|w| has(&told, w)).collect();
    assert!(!moved && !has(&told, "stream.capture.sink") && !has(&told, "Sly") && has(&told, "Probe\0"),
            "source {before:?} -> {:?}, the server heard {heard:?}", source_of(&told));
}

#[test]
fn a_recording_nothing_can_watch_ends_the_connection() {
    let server = Server::start();
    let idle = server.recordings().len();
    let guard = guard_with(&server, "a", PATIENCE, |mic| mic.thread = |_| false);
    guard.answer.send(Answer::Allow).unwrap();
    let mut app = Client::to(&guard.socket);
    let tag = app.send(record_request(&mic()));
    let ended = std::iter::from_fn(|| app.read()).take(FRAMES).all(|b| u32_at(&b, 6) != Some(tag));
    assert!(ended, "the program was given a recording nothing can stop");
    until("it still records", || server.recordings().len() == idle);
}

#[test]
fn what_other_programs_play_cannot_be_recorded() {
    let server = Server::start();
    server.set_default_source("testsink.monitor");
    let guard = guard_for(&server, "a", PATIENCE);
    guard.answer.send(Answer::Allow).unwrap();
    let mut app = Client::to(&guard.socket);
    let idle = server.recordings().len();
    for name in [Some("testsink.monitor"), Some("@DEFAULT_MONITOR@")] {
        assert_eq!(app.record(Want { name, ..Want::default() }), Err(NOT_ALLOWED), "{name:?}");
    }
    assert_eq!(app.record(Want { one_program: Some(1), ..mic() }), Err(NOT_ALLOWED));
    assert_eq!(guard.asked.load(Ordering::SeqCst), 0, "asked for what is never given");
    for name in [None, Some(""), Some("@DEFAULT_SOURCE@"), Some("testsink")] {
        assert_eq!(app.record(Want { name, ..Want::default() }), Err(NOT_ALLOWED), "{name:?}");
    }
    for index in 0..200 {
        if let Ok((_, source)) = app.record(Want { index: Some(index), ..Want::default() }) {
            assert_eq!(source, "testmic", "number {index}");
        }
    }
    server.set_default_source("testmic");
    let mut fresh = Client::to(&guard.socket);
    assert_eq!(fresh.record(Want::default()).map(|r| r.1), Ok("testmic".into()));
    assert!(server.recordings().len() > idle);
}

#[test]
fn a_programs_own_words_cannot_choose_the_source() {
    let server = Server::start();
    let guard = guard_for(&server, "a", PATIENCE);
    guard.answer.send(Answer::Allow).unwrap();
    let mut app = Client::to(&guard.socket);
    let sly: &[(&str, &str)] = &[("target.object", "testsink"), ("stream.capture.sink", "true"), ("node.target", "testsink"), ("media.name", "kept-name")];
    let (_, source) = app.record(Want { props: sly, ..mic() }).unwrap();
    assert_eq!(source, "testmic");
    let told = server.recordings();
    let has = |w: &str| told.windows(w.len()).any(|at| at == w.as_bytes());
    assert!(has("kept-name"), "the recording's own name went");
    assert!(!has("stream.capture.sink") && !told.windows(9).any(|w| w == b"testsink\0"), "the server heard them");
}

struct Library {
    new: New,
    read: Heard,
    free: Free,
}

type New = unsafe extern "C" fn(*const libc::c_char, *const libc::c_char, libc::c_int, *const libc::c_char, *const libc::c_char,
                                *const [u32; 3], *const u8, *const u8, *mut libc::c_int) -> *mut u8;
type Heard = unsafe extern "C" fn(*mut u8, *mut u8, usize, *mut libc::c_int) -> libc::c_int;
type Free = unsafe extern "C" fn(*mut u8);

impl Library {
    fn load() -> Library {
        // SAFETY: the library and these three of its calls, with the types its header gives them.
        unsafe {
            let lib = libc::dlopen(c"libpulse-simple.so.0".as_ptr(), libc::RTLD_NOW);
            assert!(!lib.is_null(), "libpulse-simple is not installed");
            let sym = |name: &std::ffi::CStr| {
                let at = libc::dlsym(lib, name.as_ptr());
                assert!(!at.is_null());
                at
            };
            Library { new: std::mem::transmute::<*mut libc::c_void, New>(sym(c"pa_simple_new")),
                      read: std::mem::transmute::<*mut libc::c_void, Heard>(sym(c"pa_simple_read")),
                      free: std::mem::transmute::<*mut libc::c_void, Free>(sym(c"pa_simple_free")) }
        }
    }

    fn record(&self, socket: &Path) -> Result<(), i32> {
        let server = std::ffi::CString::new(format!("unix:{}", socket.display())).unwrap();
        let spec = [3u32, 48000, 2];
        let mut error = 0;
        // SAFETY: every pointer is to a value that outlives the call, or null where the library allows it.
        unsafe {
            let stream = (self.new)(server.as_ptr(), c"probe".as_ptr(), 2, std::ptr::null(), c"listen".as_ptr(), &spec,
                                    std::ptr::null(), std::ptr::null(), &mut error);
            if stream.is_null() {
                return Err(error);
            }
            let mut heard = [0u8; 4096];
            let read = (self.read)(stream, heard.as_mut_ptr(), heard.len(), &mut error);
            (self.free)(stream);
            if read < 0 { Err(error) } else { Ok(()) }
        }
    }
}

#[test]
fn a_real_sound_library_records_after_yes_and_gets_an_error_after_no() {
    let server = Server::start();
    server.set_default_source("testmic");
    let library = Library::load();
    let no = guard_for(&server, "a", PATIENCE);
    no.answer.send(Answer::No).unwrap();
    assert_eq!(library.record(&no.socket), Err(1));
    let yes = guard_for(&server, "b", PATIENCE);
    yes.answer.send(Answer::Allow).unwrap();
    assert_eq!(library.record(&yes.socket), Ok(()));
    assert_eq!(yes.asked.load(Ordering::SeqCst), 1);
}

#[test]
fn who_records_is_named_by_trindles_own_record() {
    let server = Server::start();
    let guard = guard_for(&server, "a", PATIENCE);
    guard.answer.send(Answer::Allow).unwrap();
    let mut app = Client::to(&guard.socket);
    app.record(mic()).unwrap();
    for list in [28, 32] {
        let tag = app.send(command(list, 0));
        let said = String::from_utf8_lossy(&app.reply(tag).unwrap()).into_owned();
        assert!(said.contains("Probe\0") && !said.contains("probe\0"), "{list}: {said}");
    }
}

#[test]
fn the_kept_answers_hold_one_line_a_program_and_source() {
    let dir = std::env::temp_dir().join(format!("tmic-answers-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let file = dir.join("answers");
    let sly = Key { package: "a\nalways\t1\tother".into(), source: "s".into() };
    answers::set(&file, &sly, Standing::Never).unwrap();
    answers::set(&file, &key("s"), Standing::Always).unwrap();
    answers::set(&file, &key("s"), Standing::Off).unwrap();
    assert_eq!(answers::read(&file, &key("s")).unwrap(), Some((Standing::Off, 2)));
    assert_eq!(answers::read(&file, &sly).unwrap(), Some((Standing::Never, 1)));
    assert_eq!(std::fs::read_to_string(&file).unwrap().lines().count(), 2);
    let _ = std::fs::remove_dir_all(&dir);
}
