//! A box is told of its own first window and no other's, and whether the person opened the program.

use std::io::Read;
use std::os::unix::net::UnixStream;

use crate::rig::*;
use crate::x11_rooms::{BY_ANOTHER, BY_PERSON, SHOWN};

fn heard(line: &UnixStream) -> String {
    let (mut all, mut line) = (Vec::new(), line);
    let _ = line.read_to_end(&mut all);
    String::from_utf8(all).unwrap()
}

fn ask(rig: &mut Rig, name: &str, token: &str, holder: u64) -> UnixStream {
    let (ours, theirs) = UnixStream::pair().unwrap();
    ours.set_nonblocking(true).unwrap();
    assert!(rig.state.watch_box(name, token, holder, &theirs));
    ours
}

fn turn(rig: &mut Rig) {
    rig.state.space.refresh();
    rig.state.refresh_panel();
    rig.pump();
}

#[test]
fn a_box_is_told_of_its_own_first_window_only() {
    alone("rig::tests::box_shown::a_box_is_told_of_its_own_first_window_only", |dir| {
        let mut rig = Rig::new(dir);
        let (mine, other) = (ask(&mut rig, "org.example.boxed", "", 1), ask(&mut rig, "org.example.another", "", 2));
        assert_eq!((heard(&mine), heard(&other)), (BY_ANOTHER.to_string(), BY_ANOTHER.to_string()));
        let outside = rig.join(ClientState::default());
        rig.window_called(outside, "org.example.boxed");
        turn(&mut rig);
        assert_eq!(heard(&mine), "", "another program's window counted");
        let boxed = rig.boxed();
        rig.window_called(boxed, "anything");
        turn(&mut rig);
        assert_eq!((heard(&mine), heard(&other)), (SHOWN.to_string(), String::new()));
    });
}

#[test]
fn only_the_desktops_own_token_says_the_person_opened_it() {
    alone("rig::tests::box_shown::only_the_desktops_own_token_says_the_person_opened_it", |dir| {
        let mut rig = Rig::new(dir);
        let given = rig.state.xdg_activation_state.create_external_token(None).0.as_str().to_string();
        let by = |rig: &mut Rig, token: &str| heard(&ask(rig, "org.example.boxed", token, 1));
        assert_eq!(by(&mut rig, &given), BY_PERSON);
        assert_eq!(by(&mut rig, "madeup"), BY_ANOTHER, "a token nobody gave out");
    });
}
