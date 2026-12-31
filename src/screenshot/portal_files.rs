//! The FileChooser interface of trindle-portal.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

use super::file_chooser::{Ask, Chooser, Filter, Mode, Outcome, Pick, SIZE};
use super::portal::{answer, Stay, CANCELLED, DONE, FAILED};
use super::portal_ask::{screen, serve_request, Screen};
use super::portal_hand::Hand;
use crate::toolkit::bus::{Asked, Bus, Offer, Props, Served};
use crate::toolkit::event::Loop;
use crate::toolkit::t;
use crate::toolkit::ui::Shown;
use crate::toolkit::window::Kind;

pub const INTERFACE: &str = "org.freedesktop.impl.portal.FileChooser";
const VERSION: u32 = 4;
const XML: &str = r#"<interface name="org.freedesktop.impl.portal.FileChooser">
    <method name="OpenFile">
      <arg type="o" name="handle" direction="in"/>
      <arg type="s" name="app_id" direction="in"/>
      <arg type="s" name="parent_window" direction="in"/>
      <arg type="s" name="title" direction="in"/>
      <arg type="a{sv}" name="options" direction="in"/>
      <arg type="u" name="response" direction="out"/>
      <arg type="a{sv}" name="results" direction="out"/>
    </method>
    <method name="SaveFile">
      <arg type="o" name="handle" direction="in"/>
      <arg type="s" name="app_id" direction="in"/>
      <arg type="s" name="parent_window" direction="in"/>
      <arg type="s" name="title" direction="in"/>
      <arg type="a{sv}" name="options" direction="in"/>
      <arg type="u" name="response" direction="out"/>
      <arg type="a{sv}" name="results" direction="out"/>
    </method>
    <method name="SaveFiles">
      <arg type="o" name="handle" direction="in"/>
      <arg type="s" name="app_id" direction="in"/>
      <arg type="s" name="parent_window" direction="in"/>
      <arg type="s" name="title" direction="in"/>
      <arg type="a{sv}" name="options" direction="in"/>
      <arg type="u" name="response" direction="out"/>
      <arg type="a{sv}" name="results" direction="out"/>
    </method>
    <property name="version" type="u" access="read"/>
  </interface>"#;
const FOLDERS: &str = if cfg!(test) { "trindle-folders-not-in-tests" } else { "trindle-folders" };

type Options = HashMap<String, OwnedValue>;
type Rules = Vec<(u32, String)>;

fn get<T: TryFrom<OwnedValue>>(options: &Options, key: &str) -> Option<T> {
    T::try_from(options.get(key)?.try_clone().ok()?).ok()
}

fn bytes_path(mut b: Vec<u8>) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    while b.last() == Some(&0) {
        b.pop();
    }
    (!b.is_empty()).then(|| PathBuf::from(std::ffi::OsString::from_vec(b)))
}

fn bare(name: &str) -> String {
    Path::new(name).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

pub fn ask_from(member: &str, app_id: &str, title: &str, options: &Options) -> Ask {
    let flag = |k: &str| get::<bool>(options, k).unwrap_or(false);
    let mut folder = get::<Vec<u8>>(options, "current_folder").and_then(bytes_path);
    let mut name = bare(&get::<String>(options, "current_name").unwrap_or_default());
    let mode = match member {
        "SaveFile" => {
            if let Some(file) = get::<Vec<u8>>(options, "current_file").and_then(bytes_path) {
                folder = file.parent().map(PathBuf::from).or(folder);
                if let Some(n) = file.file_name() {
                    name = n.to_string_lossy().into_owned();
                }
            }
            Mode::Save
        }
        "SaveFiles" => {
            let files = get::<Vec<Vec<u8>>>(options, "files").unwrap_or_default();
            Mode::SaveMany(files.into_iter().filter_map(bytes_path)
                .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).collect())
        }
        _ => Mode::Open { many: flag("multiple"), folder: flag("directory") },
    };
    let mut filters: Vec<Filter> = get::<Vec<(String, Rules)>>(options, "filters").unwrap_or_default()
        .into_iter().map(|(name, rules)| Filter { name, rules }).collect();
    let filter = get::<(String, Rules)>(options, "current_filter").map(|(name, rules)| {
        let f = Filter { name, rules };
        filters.iter().position(|g| *g == f).unwrap_or_else(|| {
            filters.push(f);
            filters.len() - 1
        })
    });
    let choices = super::portal_ask::choices_of(options).into_iter()
        .map(|(id, label, options, value)| Pick { id, label, options, value }).collect();
    Ask {
        title: title.to_string(),
        accept: get::<String>(options, "accept_label").map(|w| super::portal_ask::plain_label(&w)),
        mode, filters, filter, choices, folder, name,
        app_id: app_id.to_string(),
    }
}

fn results(outcome: Outcome) -> (u32, HashMap<&'static str, Value<'static>>) {
    match outcome {
        Outcome::Cancelled => answer(CANCELLED, HashMap::new()),
        Outcome::Chosen { uris, choices, filter } => {
            let mut out = HashMap::from([("uris", Value::from(uris))]);
            if !choices.is_empty() {
                out.insert("choices", Value::from(choices));
            }
            if let Some(f) = filter {
                out.insert("current_filter", Value::from((f.name, f.rules)));
            }
            answer(DONE, out)
        }
    }
}

struct Request {
    asked: Option<Asked>,
    hand: Option<Hand>,
    handing: bool,
    shown: Option<Rc<Shown<Chooser>>>,
    close: Option<Served>,
}

fn choose_in_folders(program: &str, ask: &Ask, pid: &std::sync::atomic::AtomicI32) -> Option<Outcome> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let request = serde_json::to_vec(ask).ok()?;
    let mut child = Command::new(program).arg("--choose")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    pid.store(child.id() as i32, std::sync::atomic::Ordering::SeqCst);
    let written = child.stdin.take().is_some_and(|mut i| i.write_all(&request).is_ok());
    let line = child.stdout.take().and_then(|out| {
        std::io::BufRead::lines(std::io::BufReader::new(out)).map_while(Result::ok).find(|l| !l.trim().is_empty())
    });
    pid.store(0, std::sync::atomic::Ordering::SeqCst);
    std::thread::spawn(move || child.wait());
    serde_json::from_str(&line.filter(|_| written)?).ok()
}

fn finish(request: &Rc<RefCell<Request>>, events: &Loop, stay: &Rc<Stay>, outcome: Outcome) {
    let hand = request.borrow_mut().hand.take();
    let chosen = matches!(outcome, Outcome::Chosen { .. });
    let (handing, asked) = (request.borrow().handing, request.borrow().asked.is_some());
    match (next(hand.is_some(), handing, chosen, asked), hand, outcome) {
        (Next::Wait, ..) => {}
        (Next::HandIn, Some(hand), Outcome::Chosen { uris, choices, filter }) => {
            request.borrow_mut().handing = true;
            let (request, events, stay) = (request.clone(), events.clone(), stay.clone());
            crate::common::run::on_thread(move || super::portal_hand::hand_in(uris, &hand),
                                          move |uris| answer_now(&request, &events, &stay, Outcome::Chosen { uris, choices, filter }));
        }
        (_, _, outcome) => answer_now(request, events, stay, outcome),
    }
}

#[derive(Debug, PartialEq)]
enum Next {
    HandIn,
    Wait,
    Answer,
}

fn next(hand: bool, handing: bool, chosen: bool, asked: bool) -> Next {
    match (chosen, hand, handing) {
        (true, true, _) if asked => Next::HandIn,
        (true, false, true) => Next::Wait,
        _ => Next::Answer,
    }
}

fn answer_now(request: &Rc<RefCell<Request>>, events: &Loop, stay: &Rc<Stay>, outcome: Outcome) {
    let Some(asked) = request.borrow_mut().asked.take() else { return };
    asked.reply(&results(outcome));
    stay.busy.set(stay.busy.get().saturating_sub(1));
    stay.last.set(Instant::now());
    let request = request.clone();
    events.after(Duration::ZERO, move || {
        let mut r = request.borrow_mut();
        r.shown = None;
        r.close = None;
    });
}

fn open(asked: Asked, bus: &Bus, events: &Loop, stay: &Rc<Stay>, held: &Screen) {
    let Ok((handle, app_id, parent, title, options)) =
        asked.message().body().deserialize::<(OwnedObjectPath, String, String, String, Options)>()
    else {
        return asked.reply(&answer(FAILED, HashMap::new()));
    };
    let ask = ask_from(&asked.member(), &app_id, &title, &options);
    let hand = Hand::of(&app_id, &ask.mode, get::<bool>(&options, "writable") == Some(false));
    if crate::common::run::have(FOLDERS) {
        return through_folders(asked, handle, parent, ask, hand, bus, events, stay, held);
    }
    show_own(asked, handle, parent, ask, hand, bus, events, stay, held);
}

#[allow(clippy::too_many_arguments)]
fn through_folders(asked: Asked, handle: OwnedObjectPath, parent: String, ask: Ask, hand: Option<Hand>, bus: &Bus, events: &Loop, stay: &Rc<Stay>, held: &Screen) {
    use std::sync::atomic::{AtomicI32, Ordering};
    stay.busy.set(stay.busy.get() + 1);
    let asker = asked.sender();
    let request = Rc::new(RefCell::new(Request { asked: Some(asked), hand, handing: false, shown: None, close: None }));
    let pid = std::sync::Arc::new(AtomicI32::new(0));
    let close = {
        let (request, events, stay, pid) = (request.clone(), events.clone(), stay.clone(), pid.clone());
        serve_request(bus, handle.as_str(), asker, move || {
            let child = pid.load(Ordering::SeqCst);
            if child > 0 {
                // SAFETY: a plain signal to the chooser this portal started.
                unsafe { libc::kill(child, libc::SIGTERM) };
            }
            finish(&request, &events, &stay, Outcome::Cancelled);
        })
    };
    request.borrow_mut().close = close;
    let (bus, events, stay, held) = (bus.clone(), events.clone(), stay.clone(), held.clone());
    let asking = ask.clone();
    crate::common::run::on_thread(move || choose_in_folders(FOLDERS, &asking, &pid), move |outcome| match outcome {
        Some(outcome) => finish(&request, &events, &stay, outcome),
        None => {
            let mut r = request.borrow_mut();
            r.close = None;
            let Some(asked) = r.asked.take() else { return };
            let hand = r.hand.take();
            drop(r);
            stay.busy.set(stay.busy.get().saturating_sub(1));
            show_own(asked, handle, parent, ask, hand, &bus, &events, &stay, &held);
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn show_own(asked: Asked, handle: OwnedObjectPath, parent: String, ask: Ask, hand: Option<Hand>, bus: &Bus, events: &Loop, stay: &Rc<Stay>, held: &Screen) {
    let Some(display) = screen(events, held) else {
        return asked.reply(&answer(FAILED, HashMap::new()));
    };
    stay.busy.set(stay.busy.get() + 1);
    let asker = asked.sender();
    let request = Rc::new(RefCell::new(Request { asked: Some(asked), hand, handing: false, shown: None, close: None }));
    let done = {
        let (request, events, stay) = (request.clone(), events.clone(), stay.clone());
        move |outcome: Outcome| finish(&request, &events, &stay, outcome)
    };
    let words = match ask.mode {
        Mode::Save => t!("screenshot-portal-save"),
        Mode::SaveMany(_) => t!("screenshot-files-save-many"),
        Mode::Open { folder: true, .. } => t!("screenshot-files-folder"),
        Mode::Open { .. } => t!("screenshot-portal-open"),
    };
    let kind = Kind::Window {
        title: if ask.title.is_empty() { words.into() } else { ask.title.clone() },
        app_id: "org.trindle.FileChooser".into(),
    };
    let Some(shown) = Shown::open(events, &display, kind, SIZE, Chooser::new(ask, done)) else {
        return finish(&request, events, stay, Outcome::Cancelled);
    };
    let shown = Rc::new(shown);
    if let Some(handle) = parent.strip_prefix("wayland:") {
        shown.window.set_parent(handle);
    }
    {
        let (request, events, stay) = (request.clone(), events.clone(), stay.clone());
        shown.window.on_close(move || finish(&request, &events, &stay, Outcome::Cancelled));
    }
    super::file_chooser::wire(events, &shown);
    let close = {
        let (request, events2, stay) = (request.clone(), events.clone(), stay.clone());
        serve_request(bus, handle.as_str(), asker, move || finish(&request, &events2, &stay, Outcome::Cancelled))
    };
    let mut r = request.borrow_mut();
    if r.asked.is_some() {
        r.shown = Some(shown);
        r.close = close;
    }
}

pub fn offer(bus: &Bus, events: &Loop, stay: &Rc<Stay>) -> Offer {
    let (bus, events, stay) = (bus.clone(), events.clone(), stay.clone());
    let held: Screen = Rc::new(RefCell::new(None));
    Offer {
        name: INTERFACE.into(),
        xml: XML.into(),
        call: Box::new(move |asked: Asked| {
            stay.last.set(Instant::now());
            match asked.member().as_str() {
                "OpenFile" | "SaveFile" | "SaveFiles" => open(asked, &bus, &events, &stay, &held),
                _ => asked.reply(&answer(FAILED, HashMap::new())),
            }
        }),
        props: Box::new(|| Props::from([("version".to_string(), OwnedValue::from(VERSION))])),
        set: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owned<'a>(v: impl Into<Value<'a>>) -> OwnedValue {
        OwnedValue::try_from(v.into()).expect("owned")
    }

    #[test]
    fn only_a_boxed_apps_pick_is_handed_in_and_a_second_pick_waits() {
        assert_eq!(next(true, false, true, true), Next::HandIn);
        assert_eq!(next(false, true, true, true), Next::Wait);
        assert_eq!(next(false, false, true, true), Next::Answer, "an app that is not a box");
        assert_eq!(next(true, false, false, true), Next::Answer, "closed without a pick");
        assert_eq!(next(false, true, false, true), Next::Answer, "closed while handing in");
        assert_eq!(next(true, false, true, false), Next::Answer, "already answered");
    }

    #[test]
    fn folders_reads_the_request_and_its_answer_is_read() {
        let ask = Ask { title: "Open".into(), accept: None, mode: Mode::Open { many: true, folder: false },
                        filters: vec![Filter { name: "Pictures".into(), rules: vec![(0, "*.png".into()), (1, "image/png".into())] }],
                        filter: Some(0), choices: vec![Pick { id: "q".into(), label: "Quality".into(), options: vec![("hi".into(), "High".into())], value: "hi".into() }],
                        folder: Some(PathBuf::from("/home/john")), name: String::new(), app_id: "org.example.App".into() };
        let json: serde_json::Value = serde_json::to_value(&ask).unwrap();
        assert_eq!(json["mode"], serde_json::json!({"Open": {"many": true, "folder": false}}));
        assert_eq!(json["filters"][0]["rules"], serde_json::json!([[0, "*.png"], [1, "image/png"]]));
        assert_eq!(json["choices"][0]["options"], serde_json::json!([["hi", "High"]]));
        assert_eq!(json["folder"], "/home/john");
        assert_eq!(serde_json::to_value(Mode::SaveMany(vec!["a.txt".into()])).unwrap(), serde_json::json!({"SaveMany": ["a.txt"]}));
        let chosen: Outcome = serde_json::from_str(r#"{"Chosen":{"uris":["file:///home/john/a.png"],"choices":[["q","hi"]],"filter":{"name":"Pictures","rules":[[0,"*.png"]]}}}"#).unwrap();
        assert_eq!(chosen, Outcome::Chosen { uris: vec!["file:///home/john/a.png".into()], choices: vec![("q".into(), "hi".into())],
                                             filter: Some(Filter { name: "Pictures".into(), rules: vec![(0, "*.png".into())] }) });
        assert_eq!(serde_json::from_str::<Outcome>(r#""Cancelled""#).unwrap(), Outcome::Cancelled);
        assert!(serde_json::from_str::<Outcome>(r#"{"Chosen":{"uris":[],"choices":[],"filter":null}}"#).is_ok());
    }

    #[test]
    fn folders_is_given_the_request_and_its_answer_or_failure_is_taken() {
        use std::sync::atomic::{AtomicI32, Ordering};
        let dir = std::env::temp_dir().join(format!("trindle-choose-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let script = |name: &str, body: &str| {
            let file = dir.join(name);
            crate::common::test_tmp::write_program(&file, format!("#!/bin/sh\n{body}\n"));
            file.to_string_lossy().into_owned()
        };
        let ask = ask_from("SaveFile", "org.example.App", "Save", &HashMap::new());
        let pid = AtomicI32::new(0);
        let saw = dir.join("saw");
        let answers = script("answers", &format!("[ \"$1\" = --choose ] || exit 3\ncat > {}\necho\necho '{{\"Chosen\":{{\"uris\":[\"file:///home/john/a.txt\"],\"choices\":[],\"filter\":null}}}}'", saw.display()));
        assert_eq!(choose_in_folders(&answers, &ask, &pid), Some(Outcome::Chosen { uris: vec!["file:///home/john/a.txt".into()], choices: vec![], filter: None }));
        let sent: serde_json::Value = serde_json::from_slice(&std::fs::read(&saw).unwrap()).unwrap();
        assert_eq!((sent["mode"].as_str(), sent["app_id"].as_str()), (Some("Save"), Some("org.example.App")));
        assert_eq!(pid.load(Ordering::SeqCst), 0, "the finished chooser's number was kept");
        assert_eq!(choose_in_folders(&script("cancels", "cat >/dev/null; echo '\"Cancelled\"'"), &ask, &pid), Some(Outcome::Cancelled));
        let (lingers, again) = (script("lingers", "cat >/dev/null; echo '\"Cancelled\"'; exec sleep 60"), ask.clone());
        let answer = crate::common::test_clock::prompt(30_000, move || choose_in_folders(&lingers, &again, &AtomicI32::new(0)));
        assert_eq!(answer, Some(Some(Outcome::Cancelled)), "the program waited for the chooser to end");
        assert_eq!(choose_in_folders(&script("unreadable", "cat >/dev/null; exit 2"), &ask, &pid), None);
        assert_eq!(choose_in_folders(&script("garbled", "cat >/dev/null; echo nonsense"), &ask, &pid), None);
        assert_eq!(choose_in_folders(&dir.join("absent").to_string_lossy(), &ask, &pid), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn options_become_what_is_asked() {
        let rules = vec![(0u32, "*.png".to_string()), (1, "image/jpeg".to_string())];
        let options: Options = HashMap::from([
            ("accept_label".to_string(), owned("_Open")),
            ("multiple".to_string(), owned(true)),
            ("filters".to_string(), owned(vec![("Pictures".to_string(), rules.clone())])),
            ("current_filter".to_string(), owned(("Text".to_string(), vec![(0u32, "*.txt".to_string())]))),
            ("choices".to_string(), owned(vec![
                ("enc".to_string(), "_Encoding".to_string(), vec![("u8".to_string(), "UTF-_8".to_string())], "nope".to_string()),
                ("ro".to_string(), "Read only".to_string(), Vec::<(String, String)>::new(), "true".to_string()),
            ])),
            ("current_folder".to_string(), owned(b"/home/john\0".to_vec())),
        ]);
        let ask = ask_from("OpenFile", "org.example.App", "Pick", &options);
        assert_eq!(ask.mode, Mode::Open { many: true, folder: false });
        assert_eq!(ask.accept.as_deref(), Some("Open"), "GTK's shortcut mark taken out");
        assert_eq!(ask.filters.len(), 2);
        assert_eq!(ask.filters[0], Filter { name: "Pictures".into(), rules });
        assert_eq!(ask.filter, Some(1));
        assert_eq!(ask.choices[0].value, "u8");
        assert_eq!((ask.choices[0].label.as_str(), ask.choices[0].options[0].1.as_str()), ("Encoding", "UTF-8"), "the choices' marks taken out too");
        assert_eq!(ask.choices[1].value, "true");
        assert_eq!(ask.folder, Some(PathBuf::from("/home/john")));

        let options: Options = HashMap::from([("current_file".to_string(), owned(b"/tmp/notes.txt\0".to_vec()))]);
        let ask = ask_from("SaveFile", "x", "", &options);
        assert_eq!((ask.mode, ask.folder, ask.name.as_str()), (Mode::Save, Some(PathBuf::from("/tmp")), "notes.txt"));

        let options: Options = HashMap::from([("files".to_string(), owned(vec![b"/a/one.png\0".to_vec(), b"two.png\0".to_vec()]))]);
        assert_eq!(ask_from("SaveFiles", "x", "", &options).mode, Mode::SaveMany(vec!["one.png".into(), "two.png".into()]));
    }

    #[test]
    fn a_suggested_name_cannot_point_outside_the_folder() {
        for (sent, kept) in [("../.config/autostart/x.desktop", "x.desktop"), ("/etc/passwd", "passwd"), ("~/a.txt", "a.txt"), ("..", ""), ("fine.txt", "fine.txt")] {
            let options: Options = HashMap::from([("current_name".to_string(), owned(sent))]);
            assert_eq!(ask_from("SaveFile", "x", "", &options).name, kept, "{sent}");
        }
    }

    #[test]
    fn outcomes_become_results() {
        let (code, out) = results(Outcome::Chosen { uris: vec!["file:///tmp/a".into()], choices: vec![], filter: None });
        assert_eq!(code, DONE);
        assert!(out.contains_key("uris") && !out.contains_key("choices"));
        assert_eq!(results(Outcome::Cancelled).0, CANCELLED);
    }

    #[test]
    fn the_chooser_answers_on_the_bus() {
        use crate::toolkit::bus::{get_u32, testing::{own_daemon, until}};
        use std::cell::Cell;

        let d = own_daemon();
        super::super::portal_ask::NO_SCREEN.set(true);
        let lp = Loop::new();
        let (a, b) = (Bus::at(&lp, &d.1).expect("bus a"), Bus::at(&lp, &d.1).expect("bus b"));
        let stay = Rc::new(Stay { last: Cell::new(crate::common::test_clock::origin()), busy: Cell::new(0), settled: Cell::new(false) });
        let _files = a.serve(super::super::portal::PATH, offer(&a, &lp, &stay)).expect("files");
        let who = a.unique_name();
        let ask = |iface: &'static str| b.call(&who, super::super::portal::PATH, iface);
        let got: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let wait = |lp: &Loop| {
            let g = got.clone();
            assert!(until(lp, move || g.borrow().is_some()));
            got.borrow_mut().take().unwrap_or_default()
        };

        let g = got.clone();
        ask(INTERFACE).get_all(&lp, move |r| *g.borrow_mut() = Some(r.map(|p| get_u32(&p, "version").to_string()).unwrap_or_default()));
        assert_eq!(wait(&lp), VERSION.to_string());

        let g = got.clone();
        ask("org.freedesktop.DBus.Introspectable").method("Introspect", &(), false, None, &lp, move |r| {
            *g.borrow_mut() = Some(r.ok().and_then(|m| m.body().deserialize::<String>().ok()).unwrap_or_default())
        });
        assert!(wait(&lp).contains(INTERFACE));

        let g = got.clone();
        let handle = OwnedObjectPath::try_from("/org/freedesktop/portal/desktop/request/1_1/t1").expect("path");
        let body = (handle, "org.example.App", "", "Open", HashMap::<String, Value>::new());
        ask(INTERFACE).method("OpenFile", &body, false, None, &lp, move |r| {
            *g.borrow_mut() = Some(r.ok().and_then(|m| m.body().deserialize::<(u32, HashMap<String, OwnedValue>)>().ok()).map_or("none".into(), |x| x.0.to_string()))
        });
        assert_eq!(wait(&lp), FAILED.to_string());
        assert_eq!(stay.busy.get(), 0);
    }
}
