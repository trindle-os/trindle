//! An older program that watches the clipboard from the background, as JDownloader does, hears of every copy and reads it, with or without the keyboard and after the mouse and keyboard were lent to another computer.

#[cfg(test)]
use crate::rig::*;
use std::time::Duration;

use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1::KeyboardInteractivity;
use x11rb::connection::Connection as _;
use x11rb::protocol::xfixes::{ConnectionExt as _, SelectionEventMask};
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ConnectionExt as _, CreateWindowAux, EventMask, PropMode, SelectionNotifyEvent, SelectionRequestEvent, Window, WindowClass,
    SELECTION_NOTIFY_EVENT,
};
use x11rb::wrapper::ConnectionExt as _;
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;

use super::clipboards::{click_window, KIND};
use super::older_move::{shown, started};
use crate::focus::KeyboardFocusTarget;
use crate::shell::WindowElement;

struct Watcher {
    conn: RustConnection,
    window: Window,
    clipboard: Atom,
    primary: Atom,
    heard: Vec<(Atom, u32)>,
    answer: Option<Vec<u8>>,
    words: Vec<u8>,
}

fn atom(conn: &RustConnection, name: &str) -> Atom {
    conn.intern_atom(false, name.as_bytes()).unwrap().reply().unwrap().atom
}

impl Watcher {
    fn open(display: u32) -> Watcher {
        let (conn, screen) = x11rb::connect(Some(&format!(":{display}"))).unwrap();
        let root = conn.setup().roots[screen].root;
        let window = conn.generate_id().unwrap();
        conn.create_window(
            x11rb::COPY_DEPTH_FROM_PARENT, window, root, 0, 0, 300, 200, 0, WindowClass::INPUT_OUTPUT, 0,
            &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE).background_pixel(0x0000_ff00),
        )
        .unwrap();
        conn.xfixes_query_version(5, 0).unwrap().reply().unwrap();
        let (clipboard, primary) = (atom(&conn, "CLIPBOARD"), AtomEnum::PRIMARY.into());
        let mask = SelectionEventMask::SET_SELECTION_OWNER | SelectionEventMask::SELECTION_WINDOW_DESTROY | SelectionEventMask::SELECTION_CLIENT_CLOSE;
        for selection in [clipboard, primary] {
            conn.xfixes_select_selection_input(window, selection, mask).unwrap();
        }
        conn.map_window(window).unwrap();
        conn.flush().unwrap();
        Watcher { conn, window, clipboard, primary, heard: Vec::new(), answer: None, words: Vec::new() }
    }

    fn hear(&mut self) {
        while let Some(event) = self.conn.poll_for_event().unwrap() {
            match event {
                Event::XfixesSelectionNotify(n) => self.heard.push((n.selection, n.selection_timestamp)),
                Event::SelectionRequest(r) => self.give(&r),
                Event::SelectionNotify(n) if n.property != x11rb::NONE => {
                    let reply = self.conn.get_property(true, self.window, n.property, AtomEnum::ANY, 0, 1024).unwrap().reply().unwrap();
                    self.answer = Some(reply.value);
                }
                Event::SelectionNotify(_) => self.answer = Some(Vec::new()),
                _ => {}
            }
        }
    }

    fn read_new(&mut self, rig: &mut Rig, selection: Atom) -> Option<Vec<u8>> {
        let before = self.heard.iter().filter(|(s, _)| *s == selection).count();
        rig.until(Duration::from_secs(5), |_| {
            self.hear();
            self.heard.iter().filter(|(s, _)| *s == selection).count() > before
        });
        let &(_, time) = self.heard.iter().rev().find(|(s, _)| *s == selection).filter(|_| {
            self.heard.iter().filter(|(s, _)| *s == selection).count() > before
        })?;
        self.answer = None;
        let (target, property) = (atom(&self.conn, "UTF8_STRING"), atom(&self.conn, "WATCHED"));
        self.conn.convert_selection(self.window, selection, target, property, time).unwrap();
        self.conn.flush().unwrap();
        rig.until(Duration::from_secs(5), |_| {
            self.hear();
            self.answer.is_some()
        });
        self.answer.take().filter(|got| !got.is_empty())
    }

    fn copy(&mut self, words: &[u8]) {
        self.words = words.to_vec();
        self.conn.set_selection_owner(self.window, self.clipboard, x11rb::CURRENT_TIME).unwrap();
        self.conn.flush().unwrap();
    }

    fn give(&self, r: &SelectionRequestEvent) {
        let utf8 = atom(&self.conn, "UTF8_STRING");
        let property = if r.property == x11rb::NONE { r.target } else { r.property };
        let given = if r.target == atom(&self.conn, "TARGETS") {
            self.conn.change_property32(PropMode::REPLACE, r.requestor, property, AtomEnum::ATOM, &[r.target, utf8]).unwrap();
            true
        } else if r.target == utf8 {
            self.conn.change_property8(PropMode::REPLACE, r.requestor, property, utf8, &self.words).unwrap();
            true
        } else {
            false
        };
        let told = SelectionNotifyEvent {
            response_type: SELECTION_NOTIFY_EVENT,
            sequence: 0,
            time: r.time,
            requestor: r.requestor,
            selection: r.selection,
            target: r.target,
            property: if given { property } else { x11rb::NONE },
        };
        self.conn.send_event(false, r.requestor, EventMask::NO_EVENT, told).unwrap();
        self.conn.flush().unwrap();
    }
}

fn desk(rig: &mut Rig) -> (usize, usize, Watcher, WindowElement) {
    let display = started(rig);
    let front = rig.join(ClientState::default());
    let surface = rig.window(front, false);
    let manager = rig.join(ClientState::default());
    rig.window_listen(front);
    rig.control_listen(manager);
    let watcher = Watcher::open(display);
    let shown = shown(rig, display, watcher.window);
    rig.state.space.map_element(shown.clone(), (700, 400), false);
    click_window(rig, front, &surface);
    (front, manager, watcher, shown)
}

fn every_copy_is_watched(rig: &mut Rig, front: Option<usize>, manager: usize, watcher: &mut Watcher, when: &str) {
    for round in 0..6 {
        if let Some(front) = front {
            let words = format!("{when}: copied in front {round}");
            rig.window_copy(front, KIND, words.as_bytes());
            assert_eq!(watcher.read_new(rig, watcher.clipboard).as_deref(), Some(words.as_bytes()), "{when}, round {round}: a copy in front was not watched");
        }
        let words = format!("{when}: copied by the manager {round}");
        rig.control_copy(manager, KIND, words.as_bytes());
        assert_eq!(watcher.read_new(rig, watcher.clipboard).as_deref(), Some(words.as_bytes()), "{when}, round {round}: a manager's copy was not watched");
        let words = format!("{when}: selected {round}");
        rig.control_select(manager, KIND, words.as_bytes());
        assert_eq!(watcher.read_new(rig, watcher.primary).as_deref(), Some(words.as_bytes()), "{when}, round {round}: a selection was not watched");
    }
}

#[test]
fn an_older_watcher_hears_of_and_reads_every_copy() {
    alone("rig::tests::older_watch::an_older_watcher_hears_of_and_reads_every_copy", |dir| {
        let mut rig = Rig::new(dir);
        let (front, manager, mut watcher, shown) = desk(&mut rig);
        let flow = rig.join(ClientState::default());
        every_copy_is_watched(&mut rig, Some(front), manager, &mut watcher, "in the background");
        rig.lend(flow);
        every_copy_is_watched(&mut rig, None, manager, &mut watcher, "while lent");
        rig.give_back(flow);
        every_copy_is_watched(&mut rig, Some(front), manager, &mut watcher, "after a lend");
        copies_reach_wayland(&mut rig, manager, &mut watcher, "without the keyboard");
        rig.state.focus_window(&shown);
        rig.pump();
        every_copy_is_watched(&mut rig, None, manager, &mut watcher, "with the keyboard");
        copies_reach_wayland(&mut rig, manager, &mut watcher, "with the keyboard");
    });
}

fn copies_reach_wayland(rig: &mut Rig, manager: usize, watcher: &mut Watcher, when: &str) {
    for round in 0..3 {
        let words = format!("{when}: copied in the older program {round}");
        watcher.copy(words.as_bytes());
        assert_eq!(watcher.read_new(rig, watcher.clipboard).as_deref(), Some(words.as_bytes()), "{when}, round {round}: its own copy was not watched");
        let reached = (0..20).any(|_| {
            let mut serve = |rig: &mut Rig| {
                watcher.hear();
                rig.pump();
            };
            rig.control_paste(manager, KIND, &mut serve).as_deref() == Some(words.as_bytes())
        });
        assert!(reached, "{when}, round {round}: a copy in the older program never reached a clipboard manager");
    }
}

fn has_keys(rig: &Rig, window: &WindowElement) -> bool {
    rig.state.seat.get_keyboard().and_then(|k| k.current_focus()) == Some(KeyboardFocusTarget::Window(window.0.clone()))
}

fn in_front(rig: &Rig, window: &WindowElement) -> bool {
    rig.state.space.elements().rfind(|w| w.0.x11_surface().is_none_or(|x| !x.is_override_redirect())) == Some(window)
}

fn pop_up(rig: &mut Rig, w: &Watcher) -> WindowElement {
    let id = w.conn.generate_id().unwrap();
    let root = w.conn.setup().roots[0].root;
    w.conn.create_window(x11rb::COPY_DEPTH_FROM_PARENT, id, root, 0, 0, 200, 100, 0, WindowClass::INPUT_OUTPUT, 0, &CreateWindowAux::new()).unwrap();
    w.conn.map_window(id).unwrap();
    w.conn.flush().unwrap();
    let display = rig.state.xdisplay.unwrap();
    shown(rig, display, id)
}

fn stays_behind(rig: &mut Rig, front: usize, watcher: &mut Watcher, in_use: &WindowElement, when: &str) {
    let behind = pop_up(rig, watcher);
    let words = format!("{when}: copied in front after a pop-up");
    rig.window_copy(front, KIND, words.as_bytes());
    assert_eq!(watcher.read_new(rig, watcher.clipboard).as_deref(), Some(words.as_bytes()), "{when}: a copy in front after a pop-up never reached the older program");
    assert!(has_keys(rig, in_use), "{when}: a pop-up of an older program in the background took the keyboard from the window in use");
    assert!(in_front(rig, in_use), "{when}: a pop-up of an older program in the background came over the window in use");
    assert!(crate::panel::asked_attention(&behind), "{when}: a pop-up that opened behind was not marked as asking for attention");
}

#[test]
fn an_older_programs_new_window_takes_the_front_only_when_the_person_is_using_it() {
    alone("rig::tests::older_watch::an_older_programs_new_window_takes_the_front_only_when_the_person_is_using_it", |dir| {
        let mut rig = Rig::new(dir);
        let (front, _manager, mut watcher, own) = desk(&mut rig);
        let flow = rig.join(ClientState::default());
        let in_use = rig.state.focused_window().expect("the program in front has the keyboard");
        stays_behind(&mut rig, front, &mut watcher, &in_use, "in the background");
        rig.lend(flow);
        let while_lent = pop_up(&mut rig, &watcher);
        assert!(!has_keys(&rig, &while_lent), "a pop-up took the keyboard while the mouse and keyboard were lent");
        assert!(in_front(&rig, &in_use), "a pop-up came over the window in use while the mouse and keyboard were lent");
        assert!(crate::panel::asked_attention(&while_lent), "a pop-up that opened while lent was not marked as asking for attention");
        rig.give_back(flow);
        stays_behind(&mut rig, front, &mut watcher, &in_use, "after a lend");
        rig.state.focus_window(&own);
        rig.pump();
        let its_own = pop_up(&mut rig, &watcher);
        assert!(has_keys(&rig, &its_own), "a pop-up of the program in use did not get the keyboard");
        rig.state.focus_window(&in_use);
        rig.pump();
        let display = rig.state.xdisplay.unwrap();
        let (_conn, _root, started) = super::older_move::open(display);
        let newcomer = shown(&mut rig, display, started);
        assert!(has_keys(&rig, &newcomer), "the first window of an older program just started did not get the keyboard");
    });
}

fn strip_of(rig: &mut Rig, known: ClientState) -> usize {
    let who = rig.join(known);
    rig.panel_sized(who, "trindle-bar", On::Top, 200, 40, KeyboardInteractivity::None);
    rig.move_by_hand(0.5, 0.5);
    who
}

fn click_strip(rig: &mut Rig, who: usize) -> u32 {
    rig.numbered(who);
    rig.move_by_hand(0.5, 0.5);
    rig.click_by_hand();
    *rig.numbered(who).last().expect("the click reached the strip")
}

fn ask_back(w: &Watcher) {
    let root = w.conn.setup().roots[0].root;
    let event = ClientMessageEvent::new(32, w.window, atom(&w.conn, "WM_CHANGE_STATE"), [1, 0, 0, 0, 0]);
    w.conn.send_event(false, root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, event).unwrap();
    w.conn.flush().unwrap();
}

#[test]
fn a_press_on_trindles_own_panel_brings_one_older_window_forward() {
    alone("rig::tests::older_watch::a_press_on_trindles_own_panel_brings_one_older_window_forward", |dir| {
        let mut rig = Rig::new(dir);
        let (front, _manager, mut watcher, own) = desk(&mut rig);
        let in_use = rig.state.focused_window().expect("the program in front has the keyboard");
        for (known, how) in [(ClientState { ours: true, ..ClientState::default() }, "handed"), (ClientState { panel_program: true, ..ClientState::default() }, "later")] {
            let bar = strip_of(&mut rig, known);
            let press = click_strip(&mut rig, bar);
            assert!(has_keys(&rig, &in_use), "{how}: the click on the strip moved the keyboard, so the test proves nothing");
            rig.ask_token(bar, press);
            let opened = pop_up(&mut rig, &watcher);
            assert!(has_keys(&rig, &opened) && in_front(&rig, &opened), "{how}: the window the person's press opened stayed behind");
            rig.state.focus_window(&in_use);
            rig.pump();
            stays_behind(&mut rig, front, &mut watcher, &in_use, "a second window after one press");
            rig.ask_token(bar, press);
            stays_behind(&mut rig, front, &mut watcher, &in_use, "the same press named again");
            rig.crash(bar);
        }

        let surface = own.wl_surface().expect("its surface").into_owned();
        rig.state.set_window_minimized(&surface, true);
        let put_away = |r: &Rig| r.state.minimized.iter().any(|(w, _)| *w == own);
        ask_back(&watcher);
        assert!(rig.until(Duration::from_secs(5), |_| crate::panel::asked_attention(&own)), "a minimised window asking to come back was not marked");
        assert!(put_away(&rig) && has_keys(&rig, &in_use), "a minimised window of a program in the background came back by itself");
        let bar = strip_of(&mut rig, ClientState { ours: true, ..ClientState::default() });
        let press = click_strip(&mut rig, bar);
        rig.ask_token(bar, press);
        ask_back(&watcher);
        assert!(rig.until(Duration::from_secs(5), |r| !put_away(r)), "a minimised window asked back by the person's press stayed away");
        assert!(has_keys(&rig, &own) && in_front(&rig, &own), "a minimised window asked back by the person's press came back behind");
    });
}

#[test]
fn no_other_program_or_press_brings_an_older_window_forward() {
    alone("rig::tests::older_watch::no_other_program_or_press_brings_an_older_window_forward", |dir| {
        let mut rig = Rig::new(dir);
        let (front, _manager, mut watcher, _own) = desk(&mut rig);
        let in_use = rig.state.focused_window().expect("the program in front has the keyboard");
        let stranger = strip_of(&mut rig, ClientState::default());
        let press = click_strip(&mut rig, stranger);
        rig.ask_token(stranger, press);
        stays_behind(&mut rig, front, &mut watcher, &in_use, "another program's panel pressed");

        let bar = strip_of(&mut rig, ClientState { ours: true, ..ClientState::default() });
        let press = click_strip(&mut rig, bar);
        rig.ask_token(stranger, press);
        stays_behind(&mut rig, front, &mut watcher, &in_use, "another program naming a press on Trindle's own panel");

        rig.numbered(bar);
        rig.made_up_click();
        let made_up = *rig.numbered(bar).last().expect("the made-up click reached the strip");
        rig.ask_token(bar, made_up);
        stays_behind(&mut rig, front, &mut watcher, &in_use, "a made-up click on Trindle's own panel");

        let press = click_strip(&mut rig, bar);
        crate::instant::pass(Duration::from_secs(3));
        rig.ask_token(bar, press);
        stays_behind(&mut rig, front, &mut watcher, &in_use, "a press long past");

        let press = click_strip(&mut rig, bar);
        rig.ask_token(bar, press);
        crate::instant::pass(crate::wm::TOKEN_LIFE);
        stays_behind(&mut rig, front, &mut watcher, &in_use, "a window that came too late");
    });
}
