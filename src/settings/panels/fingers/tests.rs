//! The fingerprint card's calls against a stand-in fprintd on the test's own bus, never the computer's.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Condvar, Mutex};

use zbus::object_server::SignalEmitter;
use zbus::zvariant::OwnedObjectPath;

use super::*;
use crate::toolkit::bus::testing::{own_daemon, until};

const READER: &str = "/net/reactivated/Fprint/Device/0";

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "net.reactivated.Fprint.Error")]
enum FprintError {
    #[zbus(error)]
    ZBus(zbus::Error),
    NoEnrolledPrints(String),
    PermissionDenied(String),
    AlreadyInUse(String),
}

#[derive(Default)]
struct Told {
    calls: Vec<String>,
    kept: Vec<String>,
    refuse: bool,
    busy: bool,
    hold: bool,
}

struct Manager;

#[zbus::interface(name = "net.reactivated.Fprint.Manager")]
impl Manager {
    fn get_default_device(&self) -> OwnedObjectPath {
        OwnedObjectPath::try_from(READER).unwrap()
    }
}

struct Device(Arc<Mutex<Told>>, Arc<Condvar>);

impl Device {
    fn note(&self, call: String) {
        self.0.lock().unwrap().calls.push(call);
        self.1.notify_all();
    }
}

#[zbus::interface(name = "net.reactivated.Fprint.Device")]
impl Device {
    fn claim(&self, user: &str) -> Result<(), FprintError> {
        self.note(format!("Claim {user}"));
        if self.0.lock().unwrap().busy {
            return Err(FprintError::AlreadyInUse("in use".into()));
        }
        Ok(())
    }
    fn release(&self) {
        self.note("Release".into());
    }
    fn list_enrolled_fingers(&self, user: &str) -> Result<Vec<String>, FprintError> {
        self.note(format!("List {user}"));
        let kept = self.0.lock().unwrap().kept.clone();
        if kept.is_empty() {
            return Err(FprintError::NoEnrolledPrints("none".into()));
        }
        Ok(kept)
    }
    fn delete_enrolled_finger(&self, finger: &str) {
        self.note(format!("Delete {finger}"));
    }
    fn enroll_start(&self, finger: &str) -> Result<(), FprintError> {
        self.note(format!("EnrollStart {finger}"));
        crate::common::test_clock::until(crate::common::test_clock::TURNS, || !self.0.lock().unwrap().hold);
        if self.0.lock().unwrap().refuse {
            return Err(FprintError::PermissionDenied("no".into()));
        }
        Ok(())
    }
    fn enroll_stop(&self) {
        self.note("EnrollStop".into());
    }
    #[zbus(signal)]
    async fn enroll_status(e: &SignalEmitter<'_>, result: &str, done: bool) -> zbus::Result<()>;
    #[zbus(property, name = "num-enroll-stages")]
    fn num_enroll_stages(&self) -> i32 {
        3
    }
    #[zbus(property, name = "scan-type")]
    fn scan_type(&self) -> String {
        "press".into()
    }
}

struct Stand {
    conn: zbus::blocking::Connection,
    told: Arc<Mutex<Told>>,
}

impl Stand {
    fn up(address: &str) -> Stand {
        let told = Arc::new(Mutex::new(Told::default()));
        let bell = Arc::new(Condvar::new());
        let conn = zbus::blocking::connection::Builder::address(address).unwrap()
            .name(FPRINT).unwrap()
            .serve_at(MANAGER_PATH, Manager).unwrap()
            .serve_at(READER, Device(told.clone(), bell.clone())).unwrap()
            .build().unwrap();
        Stand { conn, told }
    }

    fn say(&self, result: &str, done: bool) {
        let iface = self.conn.object_server().interface::<_, Device>(READER).unwrap();
        zbus::block_on(Device::enroll_status(iface.signal_emitter(), result, done)).unwrap();
    }

    fn calls(&self, count: usize) -> Vec<String> {
        crate::common::test_clock::until(crate::common::test_clock::TURNS, || self.told.lock().unwrap().calls.len() >= count);
        self.told.lock().unwrap().calls.clone()
    }
}

fn own_bus(address: &str) -> (Loop, Bus) {
    assert!(address.starts_with("unix:"), "{address}");
    let lp = Loop::new();
    let bus = Bus::at(&lp, address).unwrap();
    (lp, bus)
}

#[test]
fn a_bus_with_no_fprintd_has_no_reader() {
    let daemon = own_daemon();
    let (lp, bus) = own_bus(&daemon.1);
    let got = Rc::new(RefCell::new(None));
    let g = got.clone();
    reader(&bus, &lp, move |r| *g.borrow_mut() = Some(r));
    assert!(until(&lp, move || got.borrow().is_some()));
}

#[test]
fn the_reader_is_found_and_only_known_fingers_are_kept_once() {
    let daemon = own_daemon();
    let stand = Stand::up(&daemon.1);
    let (lp, bus) = own_bus(&daemon.1);
    let found = Rc::new(RefCell::new(None));
    let f = found.clone();
    reader(&bus, &lp, move |r| *f.borrow_mut() = Some(r));
    let f = found.clone();
    assert!(until(&lp, move || f.borrow().is_some()));
    assert_eq!(found.borrow().clone(), Some(Some(READER.to_string())));

    let list = Rc::new(RefCell::new(None));
    let l = list.clone();
    kept(&bus, &lp, READER, move |r| *l.borrow_mut() = Some(r));
    let l = list.clone();
    assert!(until(&lp, move || l.borrow().is_some()));
    assert_eq!(list.borrow_mut().take(), Some(Ok(vec![])), "none kept is no fingers, not a failure");

    stand.told.lock().unwrap().kept = ["left-thumb", "../../etc", "right-index-finger", "left-thumb", ""].map(String::from).to_vec();
    let l = list.clone();
    kept(&bus, &lp, READER, move |r| *l.borrow_mut() = Some(r));
    let l = list.clone();
    assert!(until(&lp, move || l.borrow().is_some()));
    assert_eq!(list.borrow_mut().take(), Some(Ok(vec!["right-index-finger", "left-thumb"])));
    assert_eq!(stand.calls(2), ["List ", "List "], "asked only for whoever runs Settings");
}

fn enrolling(bus: &Bus, lp: &Loop) -> (Rc<RefCell<Vec<Step>>>, Listen) {
    let steps = Rc::new(RefCell::new(Vec::new()));
    let s = steps.clone();
    let listen = enrol(bus, lp, READER, "right-index-finger", move |step| s.borrow_mut().push(step)).expect("listening");
    (steps, listen)
}

fn wait_for(lp: &Loop, steps: &Rc<RefCell<Vec<Step>>>, count: usize) -> Vec<Step> {
    let s = steps.clone();
    until(lp, move || s.borrow().len() >= count);
    steps.borrow().clone()
}

#[test]
fn a_finger_is_added_from_fprintds_own_words_alone() {
    let daemon = own_daemon();
    let stand = Stand::up(&daemon.1);
    let (lp, bus) = own_bus(&daemon.1);
    let (steps, _listen) = enrolling(&bus, &lp);
    assert_eq!(wait_for(&lp, &steps, 1), [Step::Started { stages: Some(3), swipe: false }]);
    assert_eq!(stand.calls(2), ["Claim ", "EnrollStart right-index-finger"]);

    let stranger = zbus::blocking::connection::Builder::address(daemon.1.as_str()).unwrap().build().unwrap();
    stranger.emit_signal(None::<&str>, READER, DEVICE, "EnrollStatus", &("enroll-completed", true)).unwrap();
    stand.say("enroll-stage-passed", false);
    stand.say("enroll-retry-scan", false);
    stand.say("enroll-completed", true);
    assert_eq!(wait_for(&lp, &steps, 4)[1..], [Step::Passed, Step::Again(Retry::Scan), Step::Added]);

    stop(&bus, &lp, READER);
    let told = stand.told.clone();
    assert!(until(&lp, move || told.lock().unwrap().calls.len() >= 4));
    assert_eq!(stand.calls(4)[2..], ["EnrollStop", "Release"], "the reader is let go");
}

#[test]
fn a_refused_password_or_a_busy_reader_adds_nothing() {
    let daemon = own_daemon();
    let stand = Stand::up(&daemon.1);
    let (lp, bus) = own_bus(&daemon.1);
    stand.told.lock().unwrap().refuse = true;
    let (steps, listen) = enrolling(&bus, &lp);
    assert_eq!(wait_for(&lp, &steps, 1), [Step::Failed(Why::Refused)]);
    drop(listen);

    stand.told.lock().unwrap().busy = true;
    let (steps, _listen) = enrolling(&bus, &lp);
    assert_eq!(wait_for(&lp, &steps, 1), [Step::Failed(Why::Busy)]);
    let calls = stand.calls(3);
    assert_eq!(calls.iter().filter(|c| c.starts_with("EnrollStart")).count(), 1, "{calls:?}");
}

#[test]
fn a_finger_is_removed_and_the_reader_let_go() {
    let daemon = own_daemon();
    let stand = Stand::up(&daemon.1);
    let (lp, bus) = own_bus(&daemon.1);
    let done = Rc::new(RefCell::new(None));
    let d = done.clone();
    remove(&bus, &lp, READER, "left-thumb", move |r| *d.borrow_mut() = Some(r));
    let d = done.clone();
    assert!(until(&lp, move || d.borrow().is_some()));
    assert_eq!(done.borrow_mut().take(), Some(Ok(())));
    assert_eq!(stand.calls(3), ["Claim ", "Delete left-thumb", "Release"]);

    stand.told.lock().unwrap().busy = true;
    let d = done.clone();
    remove(&bus, &lp, READER, "left-thumb", move |r| *d.borrow_mut() = Some(r));
    let d = done.clone();
    assert!(until(&lp, move || d.borrow().is_some()));
    assert_eq!(done.borrow_mut().take(), Some(Err(Why::Busy)));
    assert_eq!(stand.calls(4).len(), 4, "nothing removed from a reader not claimed");
}

#[test]
fn fprintd_gone_while_adding_says_nothing_more() {
    let daemon = own_daemon();
    let stand = Stand::up(&daemon.1);
    let (lp, bus) = own_bus(&daemon.1);
    let (steps, _listen) = enrolling(&bus, &lp);
    assert_eq!(wait_for(&lp, &steps, 1).len(), 1);
    drop(stand);
    let s = steps.clone();
    assert!(!until(&lp, move || s.borrow().len() > 1), "nothing is made up");
}

#[test]
fn every_status_fprintd_has_is_a_step() {
    assert_eq!(status("enroll-completed", true), Step::Added);
    assert_eq!(status("enroll-stage-passed", false), Step::Passed);
    for (again, why) in [("enroll-retry-scan", Retry::Scan), ("enroll-swipe-too-short", Retry::Short),
                         ("enroll-finger-not-centered", Retry::Centre), ("enroll-remove-and-retry", Retry::Remove), ("made-up", Retry::Other)] {
        assert_eq!(status(again, false), Step::Again(why), "{again}");
    }
    assert_eq!(status("enroll-duplicate", true), Step::Failed(Why::Same));
    assert_eq!(status("enroll-data-full", true), Step::Failed(Why::Full));
    assert_eq!(status("enroll-disconnected", true), Step::Failed(Why::Unplugged));
    assert_eq!(status("enroll-failed", true), Step::Failed(Why::Other));
    assert_eq!(status("made-up", true), Step::Failed(Why::Other));
    for f in FINGERS {
        assert_ne!(finger_words(f), finger_words(if f == "left-little-finger" { "right-thumb" } else { "left-little-finger" }), "{f}");
    }
}

#[test]
fn nothing_is_said_to_touch_until_the_password_is_given_and_the_reader_waits() {
    let daemon = own_daemon();
    let stand = Stand::up(&daemon.1);
    let (lp, bus) = own_bus(&daemon.1);
    stand.told.lock().unwrap().hold = true;
    let (steps, _listen) = enrolling(&bus, &lp);
    let told = stand.told.clone();
    assert!(until(&lp, move || told.lock().unwrap().calls.len() >= 2), "the ask goes out at once");
    assert_eq!(stand.calls(2), ["Claim ", "EnrollStart right-index-finger"]);
    let s = steps.clone();
    assert!(!until(&lp, move || !s.borrow().is_empty()), "no Started while the password is waited for");
    assert!(!progress(&Progress::default()).contains("Touch the reader"));
    stand.told.lock().unwrap().hold = false;
    assert_eq!(wait_for(&lp, &steps, 1), [Step::Started { stages: Some(3), swipe: false }]);
}

#[test]
fn the_words_follow_the_reader_and_never_invite_a_touch_early() {
    let waiting = Progress::default();
    assert_eq!(progress(&waiting), t!("settings-users-fingers-wait-password"));
    assert_eq!(progress(&Progress { phone: true, ..Progress::default() }), t!("settings-users-fingers-wait-phone"));
    for early in [&waiting, &Progress { phone: true, again: Some(Retry::Scan), ..Progress::default() }] {
        assert!(progress(early).contains("Don't touch"), "{}", progress(early));
    }
    let on = Progress { started: true, stages: Some(13), done: 4, ..Progress::default() };
    assert_eq!(progress(&on), "Touch the reader, lift, repeat");
    assert_eq!(on.spoken(), "4 of 13 touches", "the count is said, never shown");
    let swipe = Progress { swipe: true, ..on };
    assert_eq!(progress(&swipe), "Swipe a finger across the reader");
    assert_eq!(swipe.spoken(), "4 of 13 swipes");
    let mut seen = Vec::new();
    for r in [Retry::Scan, Retry::Short, Retry::Centre, Retry::Remove, Retry::Other] {
        let words = progress(&Progress { started: true, stages: Some(13), again: Some(r), ..Progress::default() });
        assert!(!seen.contains(&words), "{words}");
        seen.push(words);
    }
}

#[test]
fn already_stored_says_what_it_means_and_offers_only_what_exists() {
    let words = failed_words(Why::Same);
    assert!(words.contains("already stored on the reader") && words.contains("another system") && words.contains("different finger"), "{words}");
    for w in [Why::Same, Why::Full, Why::Unplugged, Why::Busy, Why::Refused, Why::TooLong, Why::Other] {
        let said = failed_words(w).to_lowercase();
        assert!(!said.contains("you") && !said.contains('\u{2014}') && !said.contains("clear"), "{said}");
    }
}

fn heard(stages: Option<u32>, steps: &[Step]) -> Progress {
    let mut p = Progress::default();
    p.hear(Step::Started { stages, swipe: false });
    for &s in steps {
        p.hear(s);
    }
    p
}

#[test]
fn the_ring_grows_one_step_a_touch_by_the_readers_own_count() {
    assert_eq!(Progress::default().share(), 0.0, "nothing drawn before the reader waits");
    assert_eq!(heard(Some(13), &[]).share(), 0.0);
    assert_eq!(heard(Some(13), &[Step::Passed]).share(), 1.0 / 13.0);
    assert_eq!(heard(Some(13), &[Step::Passed; 6]).share(), 6.0 / 13.0);
    assert_eq!(heard(Some(13), &[Step::Passed; 12]).share(), 12.0 / 13.0);
    assert_eq!(heard(Some(13), &[Step::Passed; 13]).share(), 1.0);
    assert_eq!(heard(Some(5), &[Step::Passed; 2]).share(), 2.0 / 5.0, "another reader's count");
    assert_eq!(heard(Some(5), &[Step::Passed; 9]).share(), 1.0, "never past full");
    assert_eq!(heard(None, &[Step::Passed; 3]).share(), 0.0, "no count, no sweep");
}

#[test]
fn a_retry_or_a_failure_never_moves_the_ring() {
    let before = heard(Some(13), &[Step::Passed; 4]);
    for r in [Retry::Scan, Retry::Short, Retry::Centre, Retry::Remove, Retry::Other] {
        let mut p = before;
        p.hear(Step::Again(r));
        p.hear(Step::Again(r));
        assert_eq!(p.share(), before.share(), "{r:?}");
        assert_eq!(p.spoken(), "4 of 13 touches");
    }
    let mut p = before;
    p.hear(Step::Failed(Why::Other));
    assert_eq!(p.share(), before.share());
}

#[test]
fn adding_finished_closes_the_ring_whatever_the_count() {
    assert_eq!(heard(Some(13), &[[Step::Passed; 12].as_slice(), &[Step::Added]].concat()).share(), 1.0);
    assert_eq!(heard(None, &[Step::Passed, Step::Added]).share(), 1.0);
    assert_eq!(heard(Some(13), &[Step::Added]).spoken(), "13 of 13 touches");
}

fn drawn(p: &Progress, scale: f32) -> (tiny_skia::Pixmap, crate::toolkit::colour::Colour, crate::toolkit::colour::Colour) {
    use crate::toolkit::ui::Ui;
    let theme = crate::toolkit::theme::Theme::new(false, "#1060e0");
    let (done, track) = (theme.soft, theme.well);
    let across = (crate::toolkit::theme::sheet().status_icon * scale).ceil() as u32;
    let mut ui = Ui::new(ring(p, ""), theme);
    let mut pix = tiny_skia::Pixmap::new(across, across).unwrap();
    ui.paint(&mut pix.as_mut(), scale);
    (pix, done, track)
}

fn at(pix: &tiny_skia::Pixmap, turn: f32, colour: crate::toolkit::colour::Colour) -> bool {
    let k = crate::toolkit::theme::sheet();
    let scale = pix.width() as f32 / k.status_icon;
    let (c, r) = (pix.width() as f32 / 2.0, (k.status_icon - k.spinner_line) / 2.0 * scale);
    let a = std::f32::consts::TAU * turn;
    let (x, y) = ((c + r * a.sin()) as u32, (c - r * a.cos()) as u32);
    let px = pix.pixel(x, y).unwrap();
    let want = crate::toolkit::colour::paint(colour).shader;
    let tiny_skia::Shader::SolidColor(w) = want else { return false };
    let w = w.premultiply().to_color_u8();
    [px.red(), px.green(), px.blue()].iter().zip([w.red(), w.green(), w.blue()]).all(|(a, b)| a.abs_diff(b) <= 24)
}

#[test]
fn the_ring_starts_at_the_top_goes_clockwise_and_closes_there() {
    for scale in [1.0, 1.25] {
        let (pix, done, track) = drawn(&heard(Some(13), &[Step::Passed]), scale);
        assert!(at(&pix, 0.5 / 13.0, done) && at(&pix, 0.9 / 13.0, done), "one touch: just right of the top is done at {scale}");
        assert!(at(&pix, -1.5 / 13.0, track) && at(&pix, 0.25, track) && at(&pix, 0.5, track), "the rest is the quiet track at {scale}");

        let (pix, done, track) = drawn(&heard(Some(13), &[Step::Passed; 6]), scale);
        assert!(at(&pix, 0.25, done) && at(&pix, 5.5 / 13.0, done), "six touches reach past the right at {scale}");
        assert!(at(&pix, 0.75, track) && at(&pix, -0.5 / 13.0, track), "and not round the left at {scale}");

        let (pix, done, _) = drawn(&heard(Some(13), &[Step::Passed, Step::Added]), scale);
        for turn in [-0.01, 0.0, 0.01, 0.25, 0.5, 0.75, 0.99] {
            assert!(at(&pix, turn, done), "finished: closed all round, the top joined, at {turn} and {scale}");
        }

        let (pix, _, track) = drawn(&heard(Some(13), &[]), scale);
        for turn in [0.0, 0.01, 0.25, 0.5, 0.75] {
            assert!(at(&pix, turn, track), "nothing done: only the track at {turn} and {scale}");
        }
    }
}

#[test]
fn no_count_is_shown_in_words_while_adding() {
    for p in [Progress::default(), heard(Some(13), &[Step::Passed; 4]), heard(Some(13), &[Step::Passed, Step::Again(Retry::Scan)]),
              Progress { swipe: true, ..heard(Some(13), &[Step::Passed]) }, heard(Some(13), &[Step::Added])] {
        let words = progress(&p);
        assert!(!words.contains(" of ") && !words.contains("13") && !words.chars().any(|c| c.is_ascii_digit()), "{words}");
    }
    let mut page = super::super::users::Users::made_up();
    let daemon = own_daemon();
    let (lp, bus) = own_bus(&daemon.1);
    let listen = bus.listen(Some(FPRINT), DEVICE, Some("EnrollStatus"), Some(READER), |_: &Message| {}).unwrap();
    page.fingers = Fingers::made_up(READER, vec![], Some((heard(Some(13), &[Step::Passed; 4]), listen)));
    let asks = lp.post(|_: crate::settings::ui::Do| {});
    let mut kit = Kit::new(lp.clone(), asks, None, None);
    kit.current = "users".into();
    let mut ui = crate::toolkit::ui::Ui::new(page.fingers.card(&kit).unwrap(), crate::toolkit::theme::Theme::new(false, "#1060e0"));
    let mut pix = tiny_skia::Pixmap::new(640, 640).unwrap();
    ui.paint(&mut pix.as_mut(), 1.0);
    let tree = ui.access("");
    let words = |p: &accesskit::Node| [p.label(), p.value()].into_iter().flatten().map(str::to_string).collect::<Vec<_>>();
    let (ring, shown): (Vec<_>, Vec<_>) = tree.nodes.iter().map(|(_, p)| p).partition(|p| p.role() == accesskit::Role::ProgressIndicator);
    let shown: Vec<String> = shown.into_iter().flat_map(words).collect();
    assert!(shown.iter().all(|w| !w.contains(" of 13") && !w.contains("13")), "{shown:?}");
    assert!(shown.iter().any(|w| w.contains("Touch the reader, lift")), "{shown:?}");
    assert_eq!(ring.into_iter().filter_map(|p| p.label()).collect::<Vec<_>>(), ["4 of 13 touches"], "a screen reader hears the count");
}

fn card_nodes(kept: Vec<&'static str>, adding: Option<Progress>) -> Vec<accesskit::Node> {
    let mut page = super::super::users::Users::made_up();
    let daemon = own_daemon();
    let (lp, bus) = own_bus(&daemon.1);
    let listen = || bus.listen(Some(FPRINT), DEVICE, Some("EnrollStatus"), Some(READER), |_: &Message| {}).unwrap();
    page.fingers = Fingers::made_up(READER, kept, adding.map(|p| (p, listen())));
    let asks = lp.post(|_: crate::settings::ui::Do| {});
    let mut kit = Kit::new(lp.clone(), asks, None, None);
    kit.current = "users".into();
    let mut ui = crate::toolkit::ui::Ui::new(page.fingers.card(&kit).unwrap(), crate::toolkit::theme::Theme::new(false, "#1060e0"));
    let mut pix = tiny_skia::Pixmap::new(640, 640).unwrap();
    ui.paint(&mut pix.as_mut(), 1.0);
    ui.access("").nodes.into_iter().map(|(_, n)| n).collect()
}

fn named<'a>(nodes: &'a [accesskit::Node], words: &str) -> &'a accesskit::Node {
    nodes.iter().find(|n| n.label() == Some(words) || n.value() == Some(words)).unwrap_or_else(|| {
        panic!("{words:?} not in {:?}", nodes.iter().map(|n| (n.role(), n.label(), n.value())).collect::<Vec<_>>())
    })
}

fn middle(n: &accesskit::Node) -> f64 {
    let b = n.bounds().expect("bounds");
    (b.y0 + b.y1) / 2.0
}

#[test]
fn the_finger_picker_sits_level_with_add_fingerprint_with_no_empty_line_between() {
    let nodes = card_nodes(vec!["left-thumb"], None);
    let title = named(&nodes, t!("settings-users-fingers-add"));
    let button = named(&nodes, t!("settings-users-fingers-start"));
    let tall = title.bounds().map_or(0.0, |b| b.y1 - b.y0);
    assert!((middle(title) - middle(button)).abs() < tall, "title at {}, button at {}", middle(title), middle(button));
}

#[test]
fn adding_has_a_stop_button_with_a_real_icon_and_its_words() {
    assert_eq!(STOP, crate::common::icons::STOP_ICON);
    let nodes = card_nodes(vec![], Some(heard(Some(13), &[Step::Passed; 2])));
    named(&nodes, t!("settings-users-fingers-stop"));
}

#[test]
fn the_touch_line_is_short_enough_never_to_wrap_in_any_language() {
    let mut seen = 0;
    for dir in std::fs::read_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("share/lang")).unwrap().flatten() {
        let Ok(text) = std::fs::read_to_string(dir.path().join("settings-users.ftl")) else { continue };
        let Some(line) = text.lines().find_map(|l| l.strip_prefix("settings-users-fingers-touch-on = ")) else { continue };
        assert!(line.chars().count() <= 32, "{:?}: {line}", dir.file_name());
        seen += 1;
    }
    assert!(seen >= 15);
}

#[test]
#[ignore = "writes pictures to TRINDLE_SHOTS and asserts nothing; run it by hand with --ignored"]
fn shoot_the_fingerprint_card() {
    use crate::settings::ui::Kit;
    use crate::toolkit::ui::{App as _, Ui};
    let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/style-check".into()));
    std::fs::create_dir_all(&out).unwrap();
    if let Ok(svg) = std::env::var("TRINDLE_PRINT_SVG") {
        let set = std::fs::canonicalize(&out).unwrap().join("icon-home/icons/hicolor");
        std::fs::create_dir_all(set.join("symbolic/status")).unwrap();
        std::fs::write(set.join("index.theme"), "[Icon Theme]\nDirectories=symbolic/status\n\n[symbolic/status]\nSize=16\nMinSize=8\nMaxSize=512\nType=Scalable\n").unwrap();
        std::fs::copy(svg, set.join(format!("symbolic/status/{PRINT}.svg"))).unwrap();
        std::env::set_var("XDG_DATA_HOME", set.parent().unwrap().parent().unwrap());
    }
    let daemon = own_daemon();
    let (lp, bus) = own_bus(&daemon.1);
    let listen = || bus.listen(Some(FPRINT), DEVICE, Some("EnrollStatus"), Some(READER), |_: &Message| {}).unwrap();
    let touched = |n: usize| heard(Some(13), &vec![Step::Passed; n]);
    let mut shots: Vec<(String, Option<Progress>, Option<Progress>, bool, f32)> = vec![
        ("fingers-0-kept".into(), None, None, false, 1.0),
        ("fingers-1-password".into(), Some(Progress::default()), None, false, 1.0),
        ("fingers-2-touch".into(), Some(touched(4)), None, false, 1.0),
        ("fingers-3-stored".into(), None, None, true, 1.0),
        ("ring-06-retry-at-1".into(), Some(heard(Some(13), &[[Step::Passed; 6].as_slice(), &[Step::Again(Retry::Scan)]].concat())), None, false, 1.0),
    ];
    for scale in [1.0, 1.25] {
        for n in [0, 1, 6, 12] {
            shots.push((format!("ring-{n:02}-at-{scale}"), Some(touched(n)), None, false, scale));
        }
        shots.push((format!("ring-13-at-{scale}"), None, Some(heard(Some(13), &[[Step::Passed; 12].as_slice(), &[Step::Added]].concat())), false, scale));
    }
    for (name, adding, finished, said, scale) in shots {
        let mut page = super::super::users::Users::made_up();
        page.fingers = Fingers::made_up(READER, if finished.is_some() { vec!["right-index-finger", "left-thumb"] } else { vec!["left-thumb"] }, adding.map(|p| (p, listen())));
        page.fingers.finished = finished;
        let asks = lp.post(|_: crate::settings::ui::Do| {});
        let mut kit = Kit::new(lp.clone(), asks, None, None);
        kit.current = "users".into();
        if said {
            kit.say(ADD, failed_words(Why::Same), false, false);
        }
        let s = crate::settings::Settings { kit, pages: vec![Box::new(page)], current: 0, search: String::new(), wide: 1180.0, tall: 900.0 };
        for (look, light) in [("dark", false), ("light", true)] {
            let mut ui = Ui::new(s.view(), crate::toolkit::theme::Theme::new(light, "#fbc711"));
            let mut pix = tiny_skia::Pixmap::new((1280.0 * scale) as u32, (900.0 * scale) as u32).unwrap();
            ui.paint(&mut pix.as_mut(), scale);
            pix.save_png(out.join(format!("{name}-{look}.png"))).unwrap();
        }
    }
}
