use super::*;
use crate::common::scratch_home::{inside, rerun};
use crate::common::test_clock::{prompt, Gate, TURNS};
use crate::store::boxed::docs::tests::{a_mute_bus, Documents};
use crate::store::{boxed, loose};
use crate::toolkit::bus::testing::own_daemon;
use std::path::PathBuf;
use std::process::Command;

const DOES: &str = "TRINDLE_TEST_CLOSED_APPS";

#[test]
fn a_closed_remover() {
    let Ok(does) = std::env::var(DOES) else { return };
    assert!(crate::common::renewed::not_traceable());
    match does.as_str() {
        "asks" => {
            let refused = docs::session().and_then(|bus| docs::forget_on(&bus, "org.trindle.box.any")).unwrap_err();
            assert!(refused.to_string().contains("Unable to open"), "the stand-in looked into a closed program: {refused}");
        }
        "package" => boxed::install::remove("probe").unwrap(),
        "image" => assert!(loose::forget_appimage(&loose::root(), "probe").unwrap().is_some()),
        _ => settle(&boxed::folders()),
    }
}

fn closed(does: &str) {
    let out = Command::new(std::env::current_exe().unwrap()).args(["--exact", "store::boxed::take_back::tests::a_closed_remover", "--nocapture"])
        .env(DOES, does).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && said.contains("1 passed"), "{does}: {said}");
}

fn boxes() -> [(PathBuf, String, &'static str); 2] {
    [(boxed::folder("probe"), "package"), (loose::folder("appimage", "probe"), "image")].map(|(at, does)| {
        loose::prepare(&at, &[]).unwrap();
        let name = docs::own_name(&at).unwrap();
        (at, name, does)
    })
}

#[test]
fn what_a_closed_program_removes_loses_its_picked_files() {
    let Some(home) = inside() else { return rerun(module_path!(), "what_a_closed_program_removes_loses_its_picked_files") };
    let (daemon, documents) = (own_daemon(), Documents::default());
    std::env::set_var("DBUS_SESSION_BUS_ADDRESS", &daemon.1);
    let _server = documents.serve(&daemon.1);
    closed("asks");
    documents.hand("org.example.Other", "theirs");
    for (at, name, does) in boxes() {
        documents.hand(&name, "one");
        documents.hand(&name, "two");
        closed(does);
        assert!(!at.exists() && documents.held(&name).is_empty(), "{does}: still handed to it");
        assert_eq!(documents.held("org.example.Other"), ["theirs"]);
    }
    assert!(!home.join("data/trindle").join(LIST).exists(), "nothing is left to ask for");
}

#[test]
fn what_the_portal_did_not_take_back_is_asked_for_again() {
    let Some(home) = inside() else { return rerun(module_path!(), "what_the_portal_did_not_take_back_is_asked_for_again") };
    let (daemon, documents, kept) = (own_daemon(), Documents::default(), home.join("data/trindle"));
    std::env::set_var("DBUS_SESSION_BUS_ADDRESS", &daemon.1);
    let _server = documents.serve(&daemon.1);
    documents.hand("org.example.Other", "theirs");
    for again in ["starts", "image"] {
        let [(at, name, does), (_, other, _)] = boxes();
        documents.hand(&name, "one");
        documents.hand(&other, "two");
        documents.silence(true);
        closed(does);
        assert!(!at.exists(), "removed all the same");
        assert_eq!((names(&kept), documents.held(&name)), (vec![name.clone()], vec!["one".to_string()]));
        documents.silence(false);
        closed(again);
        assert!(documents.held(&name).is_empty() && names(&kept).is_empty(), "{again}");
        assert_eq!(documents.held(&other).is_empty(), again == "image", "one still there keeps its own");
        assert_eq!(documents.held("org.example.Other"), ["theirs"]);
    }
}

#[test]
fn a_removal_does_not_wait_for_a_portal_that_hangs() {
    let Some(home) = inside() else { return rerun(module_path!(), "a_removal_does_not_wait_for_a_portal_that_hangs") };
    let (daemon, gate) = (own_daemon(), Gate::new());
    std::env::set_var("DBUS_SESSION_BUS_ADDRESS", &daemon.1);
    let _server = Documents { hangs: Some(gate.clone()), ..Documents::default() }.serve(&daemon.1);
    let [(at, name, _), (_, other, _)] = boxes();
    note(&boxed::folders(), &other);
    prompt(TURNS, || boxed::install::remove("probe").unwrap()).expect("held up");
    assert!(!at.exists());
    assert_eq!((names(&home.join("data/trindle")), gate.arrived()), (vec![other.clone(), name.clone()], 1), "both kept, one waited for");
    gate.open();
    let _mute = a_mute_bus(&crate::store::pulse_guard::runtime_dir());
    prompt(TURNS, || settle(&boxed::folders())).expect("held up");
    assert_eq!(names(&home.join("data/trindle")), [other, name]);
}

#[test]
fn the_list_is_short_and_holds_only_names() {
    let kept = crate::common::files::private_temp("trindle-take-back").unwrap();
    let boxes = kept.join("debs");
    let all: Vec<String> = (0..MOST + 6).map(|n| format!("org.trindle.box.probe_{n:032x}")).collect();
    let planted = kept.join("planted");
    std::fs::write(&planted, "org.example.App\n").unwrap();
    std::os::unix::fs::symlink(&planted, kept.join(LIST)).unwrap();
    all.iter().for_each(|name| note(&boxes, name));
    assert_eq!(names(&kept), all[6..]);
    assert_eq!(std::fs::read_to_string(&planted).unwrap(), "org.example.App\n");
    std::fs::write(kept.join(LIST), format!("org.example.App\n\n--help\n{}\n{}x\n", all[0], all[1])).unwrap();
    assert_eq!(names(&kept), all[..1]);
    std::fs::remove_dir_all(&kept).unwrap();
}

#[test]
fn the_step_asks_for_one_name_a_box_is_given() {
    let ended = |words: &[&str]| step(&[&[PART], words].concat().iter().map(|w| w.to_string()).collect::<Vec<_>>());
    let name = format!("org.trindle.box.probe_{:032x}", 1);
    for refused in [&[][..], &["org.example.App"], &["org.trindle.box.probe"], &[&name, &name], &["--all"]] {
        assert_eq!(ended(refused), 2, "{refused:?}");
    }
    let mut words = vec![crate::common::renewed::INSTALLED.to_string(), STEP.to_string(), name];
    assert_eq!(crate::part_called(&mut words), PART);
    assert!(!crate::common::renewed::CLOSED.contains(&PART) && !crate::NAMES.contains(&PART));
    let main = crate::common::source::code(include_str!("../../main.rs"));
    let bare = main.split("fn started_bare(").nth(1).and_then(|b| b.split("\n}\n").next()).unwrap_or_default();
    assert!(bare.contains("if part == store::boxed::take_back::PART {") && bare.contains("store::boxed::take_back::step(args)"));
    let apps = crate::common::source::code(include_str!("../launch.rs"));
    assert!(apps.contains("boxed::take_back::settle(&boxed::folders())"), "Apps asks again as it starts");
    let proxy = boxed::bus::proxy_args("unix:path=/x", Path::new("/y"), 3, None, &[]).join(" ");
    assert!(!proxy.contains("Documents") && !proxy.contains("/portal/documents"), "a box reaches the document portal");
}
