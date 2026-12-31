use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::rc::Rc;

use zbus::zvariant::{OwnedValue, Value};

use super::Ask;
use crate::toolkit::bus::testing::{own_daemon, until, Daemon};
use crate::toolkit::bus::{Asked, Bus, Offer, Props, Served};
use crate::toolkit::event::{Flow, Loop};

const CHILD: &str = "TRINDLE_TEST_FILE_ASKER";
const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";
const RUNTIME: &str = "/nonexistent/runtime";

thread_local! {
    static PROGRAM: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

pub(super) fn program() -> PathBuf {
    PROGRAM.with(|p| p.borrow().clone()).unwrap_or_else(|| std::env::current_exe().unwrap())
}

fn asked_of(program: &str) -> Option<(Option<PathBuf>, bool)> {
    PROGRAM.with(|p| *p.borrow_mut() = Some(program.into()));
    let lp = Loop::new();
    let got: Rc<RefCell<Option<(Option<PathBuf>, bool)>>> = Rc::default();
    let g = got.clone();
    let asking = super::open(&lp, Ask::default(), move |path| *g.borrow_mut() = Some((path, super::failed())));
    PROGRAM.with(|p| *p.borrow_mut() = None);
    asking.as_ref()?;
    let g = got.clone();
    assert!(until(&lp, move || g.borrow().is_some()), "no answer came");
    got.take()
}

#[test]
fn a_step_that_cannot_start_or_says_nothing_is_a_failure_never_silence() {
    assert_eq!(asked_of("/nonexistent/trindle"), None, "the caller is told it was not asked, and says so");
    assert_eq!(asked_of("/usr/bin/true"), Some((None, true)));
    assert_eq!(asked_of("/usr/bin/echo"), Some((None, true)));
}

#[test]
fn an_answer_cut_short_or_over_a_cap_is_never_a_shorter_list() {
    use super::{answered, heard, Outcome, MOST_PATH, MOST_PATHS};
    let two = Outcome::Chosen(vec!["/tmp/a".into(), "/tmp/b c".into()]);
    let whole = answered(&two);
    assert_eq!(heard(&whole), two);
    for cut in 0..whole.len() {
        assert_eq!(heard(&whole[..cut]), Outcome::Failed, "cut at {cut}");
    }
    assert_eq!(heard(&answered(&Outcome::Cancelled)), Outcome::Cancelled);
    assert_eq!(heard(&answered(&Outcome::Failed)), Outcome::Failed);
    let many = Outcome::Chosen(vec!["/a".into(); MOST_PATHS + 1]);
    let long = Outcome::Chosen(vec![format!("/{}", "a".repeat(MOST_PATH)).into()]);
    for bad in [answered(&many), answered(&long), b"crelative\0\0".to_vec(), b"c/tmp/../etc/x\0\0".to_vec(), b"c/a\0\0\0".to_vec(),
                b"c\0\0".to_vec(), b"x\0extra".to_vec(), b"said c/a\0\0".to_vec()] {
        assert_eq!(heard(&bad), Outcome::Failed, "{:?}", &bad[..bad.len().min(40)]);
    }
}

#[test]
fn the_ask_is_read_as_written_and_nothing_else_is() {
    use super::{read_ask, written, Kind, MOST_ASK};
    let ask = Ask { title: "Choose".into(), folder: Some("/tmp/x".into()), name: Some("a.png".into()),
                    filters: vec![("Pictures".into(), vec!["*.png".into(), "*.jpg".into()]), ("All".into(), vec!["*".into()])] };
    for kind in [Kind::One, Kind::Many, Kind::Folder, Kind::Save] {
        let bytes = written(kind, &ask).unwrap();
        let (got, read) = read_ask(&mut bytes.as_slice()).unwrap();
        assert_eq!((got, read.title, read.folder, read.name, read.filters),
                   (kind, ask.title.clone(), ask.folder.clone(), ask.name.clone(), ask.filters.clone()));
    }
    let (_, bare) = read_ask(&mut written(Kind::One, &Ask::default()).unwrap().as_slice()).unwrap();
    assert_eq!((bare.folder, bare.name, bare.filters), (None, None, Vec::new()));
    assert_eq!(written(Kind::One, &Ask { title: "a".repeat(MOST_ASK), ..Ask::default() }), None);
    assert_eq!(written(Kind::One, &Ask { title: "a\0b".into(), ..Ask::default() }), None);
    let framed = |body: &[u8]| [&u32::try_from(body.len()).unwrap().to_le_bytes()[..], body].concat();
    let over = [&u32::MAX.to_le_bytes()[..], b"1\0o\0"].concat();
    let short = written(Kind::One, &ask).unwrap();
    for bad in [over, short[..short.len() - 1].to_vec(), framed(b"2\0o\0t\0\0\0"), framed(b"1\0z\0t\0\0\0"), framed(b"1\0o\0t\0\0"),
                framed(b"1\0o\0t\0\0\0label\0*\0"), framed(b"1\0o\0\xff\0\0\0"), framed(b"1\0o\0t\0\0\0x")] {
        assert!(read_ask(&mut bad.as_slice()).is_none(), "{bad:?}");
    }
}

struct Seen {
    pid: u32,
    refused: bool,
    title: String,
    folder: Option<Vec<u8>>,
    environment: Vec<String>,
    pipes: Vec<String>,
    handed: Vec<String>,
}

type Heard = Rc<RefCell<Vec<Seen>>>;

fn seen(pid: u32, title: String, options: &HashMap<String, OwnedValue>) -> Seen {
    let refused = std::fs::File::open(format!("/proc/{pid}/root")).is_err();
    let environment = std::fs::read(format!("/proc/{pid}/environ")).unwrap_or_default();
    let mut environment: Vec<String> = environment.split(|b| *b == 0).filter(|w| !w.is_empty())
        .map(|w| String::from_utf8_lossy(w).into_owned()).collect();
    environment.sort();
    let pipes = [0, 1, 2].map(|fd| std::fs::read_link(format!("/proc/{pid}/fd/{fd}"))
        .map(|to| to.to_string_lossy().into_owned()).unwrap_or_default()).to_vec();
    let folder = options.get("current_folder").and_then(|v| Vec::<u8>::try_from(v.try_clone().ok()?).ok());
    Seen { pid, refused, title, folder, environment, pipes, handed: came_with(pid) }
}

fn came_with(pid: u32) -> Vec<String> {
    let Ok(all) = std::fs::read_dir(format!("/proc/{pid}/fd")) else { return vec!["unreadable".into()] };
    all.flatten().filter_map(|entry| {
        let number: u32 = entry.file_name().to_str()?.parse().ok()?;
        let info = std::fs::read_to_string(format!("/proc/{pid}/fdinfo/{number}")).ok()?;
        let flags = info.lines().find_map(|l| l.strip_prefix("flags:"))?;
        let shut = i32::from_str_radix(flags.trim(), 8).ok()? & libc::O_CLOEXEC != 0;
        let to = std::fs::read_link(entry.path()).ok()?.to_string_lossy().into_owned();
        (number > 2 && !shut).then_some(to)
    }).collect()
}

fn answer(bus: &Bus, call: Asked, seen: &Seen, token: &str) {
    if seen.refused {
        return call.fail("org.freedesktop.DBus.Error.AccessDenied", "Portal operation not allowed");
    }
    let sender = call.sender().trim_start_matches(':').replace('.', "_");
    let path = format!("{PATH}/request/{sender}/{token}");
    call.reply(&zbus::zvariant::ObjectPath::try_from(path.as_str()).expect("path"));
    let code = match seen.title.as_str() {
        "Wait" => return,
        "Cancel" => 1u32,
        "Fail" => 2,
        _ => 0,
    };
    let uris = vec!["file:///tmp/My%20File.deb", "file:///tmp/two"];
    let results: HashMap<&str, Value> = HashMap::from([("uris", Value::from(uris))]);
    let _ = bus.emit(&path, "org.freedesktop.portal.Request", "Response", &(code, results));
}

fn portal(lp: &Loop, daemon: &Daemon, heard: Heard) -> (Bus, Served) {
    let bus = Bus::at(lp, &daemon.1).expect("portal");
    let owned = Rc::new(Cell::new(false));
    let o = owned.clone();
    bus.own(PORTAL, false, lp, move |ok| o.set(ok));
    assert!(until(lp, move || owned.get()));
    let (b, l) = (bus.clone(), lp.clone());
    let served = bus.serve(PATH, Offer {
        name: "org.freedesktop.portal.FileChooser".into(),
        xml: String::new(),
        call: Box::new(move |call: Asked| {
            let Ok((_, title, options)) = call.message().body().deserialize::<(String, String, HashMap<String, OwnedValue>)>() else { return };
            let token = options.get("handle_token").and_then(|v| String::try_from(v.try_clone().ok()?).ok()).unwrap_or_default();
            let (b2, heard, sender) = (b.clone(), heard.clone(), call.sender());
            b.call("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus")
                .method("GetConnectionUnixProcessID", &(sender,), false, None, &l, move |r| {
                    let pid = r.ok().and_then(|m| m.body().deserialize::<u32>().ok()).expect("the caller's number");
                    let what = seen(pid, title, &options);
                    answer(&b2, call, &what, &token);
                    heard.borrow_mut().push(what);
                });
        }),
        props: Box::new(Props::new),
        set: None,
    }).expect("served");
    (bus, served)
}

fn asker(daemon: &Daemon, how: &str) -> (Child, BufReader<ChildStdout>) {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "common::file_ask::tests::a_closed_asker", "--nocapture", "--test-threads=1"])
        .env(CHILD, how).env("DBUS_SESSION_BUS_ADDRESS", &daemon.1).env("XDG_RUNTIME_DIR", RUNTIME)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().unwrap();
    let out = BufReader::new(child.stdout.take().unwrap());
    (child, out)
}

fn said(out: &mut BufReader<ChildStdout>) -> String {
    let mut line = String::new();
    while out.read_line(&mut line).unwrap() > 0 {
        if let Some((_, said)) = line.split_once("said:") {
            return said.trim_end().to_string();
        }
        line.clear();
    }
    panic!("the asker ended without saying anything more");
}

fn ended(lp: &Loop, child: Child) {
    let child = Rc::new(RefCell::new(child));
    let c = child.clone();
    assert!(until(lp, move || c.borrow_mut().try_wait().unwrap().is_some()), "the asker did not end");
    assert!(child.borrow_mut().wait().unwrap().success(), "the asker failed");
}

fn title_of(how: &str) -> &'static str {
    match how {
        "cancel" => "Cancel",
        "fail" => "Fail",
        "drop" | "die" => "Wait",
        _ => "Open",
    }
}

#[test]
fn a_closed_asker() {
    let Ok(how) = std::env::var(CHILD) else { return };
    assert!(crate::common::renewed::close("trindle-settings"));
    crate::common::renewed::closed_now("trindle-settings");
    // SAFETY: memfd_create takes a nul-ended name and flags; the descriptor lasts as long as this test program.
    assert!(unsafe { libc::memfd_create(c"left-open".as_ptr(), 0) } > 2);
    let lp = Loop::new();
    let got: Rc<RefCell<Option<String>>> = Rc::default();
    let g = got.clone();
    let done = move |path: Option<PathBuf>| {
        let what = match path {
            Some(p) => format!("chosen {}", p.display()),
            None if super::failed() || crate::toolkit::chooser::failed() => "failed".into(),
            None => "cancelled".into(),
        };
        *g.borrow_mut() = Some(what);
    };
    let ask = Ask { title: title_of(&how).into(), folder: Some("/tmp".into()), ..Ask::default() };
    let bus = Bus::session(&lp).expect("the test's bus");
    let (mut direct, mut through) = (None, None);
    if how == "directly" {
        direct = crate::toolkit::chooser::open(&bus, &lp, ask, done);
    } else {
        through = super::open(&lp, ask, done);
    }
    assert!(direct.is_some() || through.is_some(), "nothing was asked");
    if how == "drop" || how == "die" {
        let mut other = Command::new("/usr/bin/cat").stdin(Stdio::piped()).stdout(Stdio::null()).spawn().unwrap();
        let mut line = String::new();
        std::io::stdin().read_line(&mut line).unwrap();
        if how == "die" {
            std::process::exit(0);
        }
        drop(through);
        println!("said:dropped");
        std::io::stdout().flush().unwrap();
        std::io::stdin().read_line(&mut line).unwrap();
        drop(other.stdin.take());
        other.wait().unwrap();
        return;
    }
    let g = got.clone();
    assert!(until(&lp, move || g.borrow().is_some()), "no answer came");
    println!("said:{}", got.borrow().as_deref().unwrap_or_default());
}

fn one_ask(how: &str) -> (String, Vec<Seen>) {
    let daemon = own_daemon();
    let lp = Loop::new();
    let heard = Heard::default();
    let _portal = portal(&lp, &daemon, heard.clone());
    let (mut child, mut out) = asker(&daemon, how);
    lp.watch(out.get_ref().as_raw_fd(), |hung_up| if hung_up { Flow::Stop } else { Flow::Continue });
    let h = heard.clone();
    assert!(until(&lp, move || !h.borrow().is_empty()), "the portal was not asked");
    let what = said(&mut out);
    let mut rest = String::new();
    out.read_to_string(&mut rest).unwrap();
    drop(child.stdin.take());
    ended(&lp, child);
    let heard = heard.take();
    (what, heard)
}

#[test]
fn a_closed_part_is_refused_when_it_asks_the_portal_itself() {
    let (what, heard) = one_ask("directly");
    assert!(heard[0].refused, "the stand-in looked into a closed program: this test proves nothing");
    assert_eq!(what, "failed");
}

#[test]
fn a_closed_part_is_given_the_path_chosen() {
    let (what, heard) = one_ask("chosen");
    assert_eq!(what, "chosen /tmp/My File.deb");
    let seen = &heard[0];
    assert_eq!((seen.refused, seen.title.as_str()), (false, "Open"));
    assert_eq!(seen.folder.as_deref(), Some(b"/tmp\0".as_slice()));
    let address = seen.environment.first().is_some_and(|e| e.starts_with("DBUS_SESSION_BUS_ADDRESS="));
    assert!(address && seen.environment.len() == 2 && seen.environment[1] == format!("XDG_RUNTIME_DIR={RUNTIME}"),
            "the helper was given more than the bus: {:?}", seen.environment.iter().map(|e| e.split('=').next()).collect::<Vec<_>>());
    assert!(seen.pipes[0].starts_with("socket:") && seen.pipes[1].starts_with("socket:"), "{:?}", seen.pipes);
    assert_eq!(seen.pipes[2], "/dev/null");
    assert_eq!(seen.handed, Vec::<String>::new(), "the step was given more than its input and outputs");
}

#[test]
fn a_closed_part_is_told_a_cancel_from_a_failure() {
    assert_eq!(one_ask("cancel").0, "cancelled");
    assert_eq!(one_ask("fail").0, "failed");
}

fn gone(pid: u32, or_dead: bool) -> bool {
    match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(stat) => or_dead && stat.rsplit(')').next().is_some_and(|s| s.trim_start().starts_with('Z')),
        Err(_) => true,
    }
}

#[test]
fn the_helper_ends_when_the_ask_is_dropped_or_the_asker_dies() {
    for how in ["drop", "die"] {
        let daemon = own_daemon();
        let lp = Loop::new();
        let heard = Heard::default();
        let _portal = portal(&lp, &daemon, heard.clone());
        let (mut child, mut out) = asker(&daemon, how);
        let h = heard.clone();
        assert!(until(&lp, move || !h.borrow().is_empty()), "the portal was not asked");
        let pid = heard.borrow()[0].pid;
        assert!(!heard.borrow()[0].refused && !gone(pid, true), "no helper is waiting");
        let mut input = child.stdin.take().unwrap();
        if how == "drop" {
            input.write_all(b"drop\n").unwrap();
            assert_eq!(said(&mut out), "dropped");
            assert!(until(&lp, move || gone(pid, false)), "the helper outlived the ask");
            input.write_all(b"end\n").unwrap();
            ended(&lp, child);
        } else {
            input.write_all(b"die\n").unwrap();
            ended(&lp, child);
            assert!(until(&lp, move || gone(pid, true)), "the helper outlived the asker");
        }
    }
}

#[test]
fn no_closed_part_asks_the_portal_itself() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    crate::common::words_tests::rust_files(&src, &mut files);
    let (mut direct, mut silent, mut asking) = (Vec::new(), Vec::new(), 0);
    for file in files {
        let name = file.strip_prefix(&src).unwrap().to_string_lossy().into_owned();
        if name == "common/file_ask.rs" || name.starts_with("text/") || name.starts_with("report/") || name.contains("/tests/") {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap();
        let code = crate::common::no_writing_in_place::code(&text).join("\n").replace("toolkit::chooser::from_uri", "");
        let grouped = code.lines().any(|l| l.contains("toolkit::{") && ["chooser", "portal", "print", "global_keys"].iter().any(|m| l.contains(m)));
        if grouped || ["toolkit::chooser", "toolkit::portal", "toolkit::print::", "toolkit::global_keys"].iter().any(|m| code.contains(m)) {
            direct.push(name.clone());
        }
        if ["chooser::open(", "chooser::open_many(", "chooser::open_folder(", "chooser::save(", "wallpaper::pick_folder("].iter().any(|c| code.contains(c)) {
            asking += 1;
            if !["unanswered(", "failed()"].iter().any(|said| code.contains(said)) {
                silent.push(name);
            }
        }
    }
    assert!(direct.is_empty(), "these ask the portal themselves, not through common/file_ask.rs: {direct:?}");
    assert!(asking >= 12, "the places that ask were found: {asking}");
    assert!(silent.is_empty(), "an ask that fails is not said on: {silent:?}");
}

#[test]
fn the_step_is_the_part_the_installed_program_is_started_as() {
    let mut words = vec![crate::common::renewed::INSTALLED.to_string(), super::STEP.to_string()];
    assert_eq!(crate::part_called(&mut words), super::PART);
    let main = crate::common::source::code(include_str!("../../main.rs"));
    let bare = main.split("fn started_bare(").nth(1).and_then(|b| b.split("\n}\n").next()).unwrap_or_default();
    assert!(bare.contains("if part == common::file_ask::PART {") && bare.contains("common::file_ask::step()"),
            "the step is not started bare: it would be handed things and watched as a part");
}
