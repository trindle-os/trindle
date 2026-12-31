//! What is copied reaches every program that pastes, whichever kind of program copied it and however long the pasting program's Xwayland has been up, through real Xwayland servers.

#[cfg(test)]
use crate::rig::*;
use std::time::Duration;

use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ConnectionExt as _, CreateWindowAux, EventMask, PropMode, SelectionNotifyEvent, Window, WindowClass,
    SELECTION_NOTIFY_EVENT,
};
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use super::older_move::{box_display, started};

pub(super) const KIND: &str = "text/plain;charset=utf-8";

pub(super) struct Clip {
    conn: RustConnection,
    window: Window,
    words: Vec<u8>,
    answer: Option<(Atom, Vec<u8>)>,
}

fn atom(conn: &RustConnection, name: &str) -> Atom {
    conn.intern_atom(false, name.as_bytes()).unwrap().reply().unwrap().atom
}

impl Clip {
    fn open(display: u32) -> Clip {
        let (conn, screen) = x11rb::connect(Some(&format!(":{display}"))).unwrap();
        let root = conn.setup().roots[screen].root;
        let window = conn.generate_id().unwrap();
        conn.create_window(
            x11rb::COPY_DEPTH_FROM_PARENT, window, root, 0, 0, 10, 10, 0, WindowClass::INPUT_OUTPUT, 0,
            &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE),
        )
        .unwrap();
        conn.flush().unwrap();
        Clip { conn, window, words: Vec::new(), answer: None }
    }

    fn show(&mut self) {
        self.conn.map_window(self.window).unwrap();
        self.conn.flush().unwrap();
    }

    fn copy(&mut self, words: &[u8]) {
        self.words = words.to_vec();
        self.conn.set_selection_owner(self.window, atom(&self.conn, "CLIPBOARD"), x11rb::CURRENT_TIME).unwrap();
        self.conn.flush().unwrap();
    }

    fn paste(&mut self, kind: &str) {
        self.answer = None;
        let (clipboard, target, property) = (atom(&self.conn, "CLIPBOARD"), atom(&self.conn, kind), atom(&self.conn, "PASTED"));
        self.conn.delete_property(self.window, property).unwrap();
        self.conn.convert_selection(self.window, clipboard, target, property, x11rb::CURRENT_TIME).unwrap();
        self.conn.flush().unwrap();
    }

    fn hear(&mut self) {
        while let Some(event) = self.conn.poll_for_event().unwrap() {
            match event {
                Event::SelectionRequest(r) => {
                    let property = if r.property == x11rb::NONE { r.target } else { r.property };
                    let utf8 = atom(&self.conn, "UTF8_STRING");
                    let given = if r.target == atom(&self.conn, "TARGETS") {
                        self.conn.change_property32(PropMode::REPLACE, r.requestor, property, AtomEnum::ATOM, &[r.target, utf8]).unwrap();
                        true
                    } else if r.target == utf8 {
                        self.conn.change_property8(PropMode::REPLACE, r.requestor, property, utf8, &self.words).unwrap();
                        true
                    } else {
                        false
                    };
                    let event = SelectionNotifyEvent {
                        response_type: SELECTION_NOTIFY_EVENT,
                        sequence: 0,
                        time: r.time,
                        requestor: r.requestor,
                        selection: r.selection,
                        target: r.target,
                        property: if given { property } else { x11rb::NONE },
                    };
                    self.conn.send_event(false, r.requestor, EventMask::NO_EVENT, event).unwrap();
                    self.conn.flush().unwrap();
                }
                Event::SelectionNotify(n) if n.property != x11rb::NONE => {
                    let reply = self.conn.get_property(true, self.window, n.property, AtomEnum::ANY, 0, 1024).unwrap().reply().unwrap();
                    self.answer = Some((n.target, reply.value));
                }
                Event::SelectionNotify(n) => self.answer = Some((n.target, Vec::new())),
                _ => {}
            }
        }
    }
}

pub(super) struct Clips(pub(super) Vec<Clip>);

impl Clips {
    fn hear(&mut self) {
        self.0.iter_mut().for_each(Clip::hear);
    }

    fn pasted(&mut self, rig: &mut Rig, at: usize, kind: &str) -> Option<Vec<u8>> {
        self.0[at].paste(kind);
        rig.until(Duration::from_secs(5), |_| {
            self.hear();
            self.0[at].answer.is_some()
        });
        self.0[at].answer.take().map(|(_, got)| got).filter(|got| !got.is_empty())
    }

    fn offers(&mut self, rig: &mut Rig, at: usize) -> bool {
        let utf8 = atom(&self.0[at].conn, "UTF8_STRING");
        let kinds = self.pasted(rig, at, "TARGETS").unwrap_or_default();
        kinds.chunks_exact(4).any(|c| u32::from_ne_bytes(c.try_into().unwrap()) == utf8)
    }

    fn gets(&mut self, rig: &mut Rig, at: usize, words: &[u8]) -> bool {
        for _ in 0..8 {
            if self.pasted(rig, at, "UTF8_STRING").as_deref() == Some(words) {
                return true;
            }
            rig.pump();
        }
        false
    }
}

fn programs(rig: &mut Rig) -> (usize, usize, wayland_client::protocol::wl_surface::WlSurface) {
    let front = rig.join(ClientState::default());
    let surface = rig.window(front, false);
    rig.onto_the_window_in_front();
    let manager = rig.join(ClientState::default());
    rig.window_listen(front);
    rig.control_listen(manager);
    (front, manager, surface)
}

fn choose_older(rig: &mut Rig, clips: &mut Clips, at: usize) {
    clips.0[at].show();
    let id = clips.0[at].window;
    let find = |r: &Rig| r.state.space.elements().find(|w| w.0.x11_surface().is_some_and(|x| x.window_id() == id)).cloned();
    assert!(rig.until(Duration::from_secs(5), |r| { clips.hear(); find(r).is_some() }), "the older program's window never showed");
    let window = find(rig).unwrap();
    rig.state.focus_window(&window);
    rig.pump();
}

pub(super) fn wayland_gets(rig: &mut Rig, clips: &mut Clips, who: usize, manager: bool, words: &[u8]) -> bool {
    for _ in 0..40 {
        let mut serve = |rig: &mut Rig| {
            clips.hear();
            rig.pump();
        };
        let got = if manager { rig.control_paste(who, KIND, &mut serve) } else { rig.window_paste(who, KIND, &mut serve) };
        if got.as_deref() == Some(words) {
            return true;
        }
        clips.hear();
        rig.pump();
    }
    false
}

#[test]
fn what_wayland_programs_copy_reaches_every_xwayland_up_before() {
    alone("rig::tests::clipboards::what_wayland_programs_copy_reaches_every_xwayland_up_before", |dir| {
        let mut rig = Rig::new(dir);
        started(&mut rig);
        let desktop = rig.state.xdisplay.unwrap();
        let (_held, own) = box_display(&mut rig, dir);
        let (front, manager, _surface) = programs(&mut rig);
        let mut clips = Clips(vec![Clip::open(desktop), Clip::open(own)]);
        rig.window_copy(front, KIND, b"John Smith");
        assert!(clips.gets(&mut rig, 0, b"John Smith"), "a copy by a program in front never reached the desktop's Xwayland");
        assert!(!clips.gets(&mut rig, 1, b"John Smith"), "a box's Xwayland read the clipboard while none of its windows had the keyboard");
        choose_older(&mut rig, &mut clips, 1);
        assert!(clips.gets(&mut rig, 1, b"John Smith"), "a copy by a program in front never reached the box's Xwayland");
        rig.control_copy(manager, KIND, b"Letter two");
        assert!(clips.gets(&mut rig, 0, b"Letter two"), "a copy by a clipboard manager never reached the desktop's Xwayland");
        assert!(clips.gets(&mut rig, 1, b"Letter two"), "a copy by a clipboard manager never reached the box's Xwayland");
        assert!(clips.offers(&mut rig, 1), "the box's program was not told what the clipboard holds");
    });
}

#[test]
fn what_an_older_program_copies_reaches_every_other_program() {
    alone("rig::tests::clipboards::what_an_older_program_copies_reaches_every_other_program", |dir| {
        let mut rig = Rig::new(dir);
        started(&mut rig);
        let desktop = rig.state.xdisplay.unwrap();
        let (_held, own) = box_display(&mut rig, dir);
        let (front, manager, surface) = programs(&mut rig);
        let mut clips = Clips(vec![Clip::open(desktop), Clip::open(own)]);
        clips.0[1].copy(b"Not chosen");
        assert!(!clips.gets(&mut rig, 0, b"Not chosen"), "a box's Xwayland set the clipboard while none of its windows had the keyboard");
        choose_older(&mut rig, &mut clips, 1);
        clips.0[1].copy(b"From the box");
        assert!(clips.gets(&mut rig, 0, b"From the box"), "a copy in a box never reached the desktop's Xwayland");
        rig.choose(front, &surface);
        assert!(wayland_gets(&mut rig, &mut clips, front, false, b"From the box"), "a copy in a box never reached a program in front");
        assert!(wayland_gets(&mut rig, &mut clips, manager, true, b"From the box"), "a copy in a box never reached a clipboard manager");
        clips.0[0].copy(b"From the desktop");
        choose_older(&mut rig, &mut clips, 1);
        assert!(clips.gets(&mut rig, 1, b"From the desktop"), "a copy on the desktop never reached the box's Xwayland");
        rig.choose(front, &surface);
        assert!(wayland_gets(&mut rig, &mut clips, front, false, b"From the desktop"), "a copy on the desktop never reached a program in front");
    });
}

#[test]
fn an_xwayland_started_after_a_copy_is_given_it() {
    alone("rig::tests::clipboards::an_xwayland_started_after_a_copy_is_given_it", |dir| {
        let mut rig = Rig::new(dir);
        started(&mut rig);
        let (front, manager, _surface) = programs(&mut rig);
        rig.window_copy(front, KIND, b"Before the box");
        let (_held, own) = box_display(&mut rig, dir);
        let mut clips = Clips(vec![Clip::open(own)]);
        choose_older(&mut rig, &mut clips, 0);
        assert!(clips.gets(&mut rig, 0, b"Before the box"), "a copy from before a box started never reached it");
        rig.control_copy(manager, KIND, b"Then the manager");
        assert!(clips.gets(&mut rig, 0, b"Then the manager"), "a copy after a box started never reached it");
    });
}

#[test]
fn a_secret_copy_never_reaches_a_boxs_xwayland() {
    alone("rig::tests::clipboards::a_secret_copy_never_reaches_a_boxs_xwayland", |dir| {
        let mut rig = Rig::new(dir);
        started(&mut rig);
        let desktop = rig.state.xdisplay.unwrap();
        let (_held, own) = box_display(&mut rig, dir);
        let (front, _manager, _surface) = programs(&mut rig);
        let mut clips = Clips(vec![Clip::open(desktop), Clip::open(own)]);
        rig.window_copy_kinds(front, &[KIND, crate::person_only::SECRET_COPY], b"correct horse battery");
        assert!(clips.gets(&mut rig, 0, b"correct horse battery"), "a secret copy never reached the desktop's Xwayland");
        choose_older(&mut rig, &mut clips, 1);
        assert!(!clips.offers(&mut rig, 1), "a box's Xwayland was offered a secret copy");
        assert!(!clips.gets(&mut rig, 1, b"correct horse battery"), "a box's Xwayland read a secret copy");
    });
}

#[test]
fn a_box_that_stays_up_keeps_taking_copies() {
    alone("rig::tests::clipboards::a_box_that_stays_up_keeps_taking_copies", |dir| {
        let mut rig = Rig::new(dir);
        started(&mut rig);
        let (_held, own) = box_display(&mut rig, dir);
        let (front, manager, surface) = programs(&mut rig);
        let mut clips = Clips(vec![Clip::open(own)]);
        for round in 0..3 {
            let mine = format!("Typed in the box {round}");
            choose_older(&mut rig, &mut clips, 0);
            clips.0[0].copy(mine.as_bytes());
            assert!(rig.until(Duration::from_secs(5), |r| { clips.hear(); r.state.rooms.selection_from[0].is_some() }), "round {round}: the copy was never heard");
            assert_eq!(copied_by_a_box(), Some(true), "round {round}: the box's own copy was not said to be a box's");
            rig.choose(front, &surface);
            assert!(wayland_gets(&mut rig, &mut clips, front, false, mine.as_bytes()), "round {round}: a copy in the box never reached a program in front");
            let first = format!("Copied in front {round}");
            rig.window_copy(front, KIND, first.as_bytes());
            assert_eq!(copied_by_a_box(), Some(false), "round {round}: the program in front's copy was said to be a box's");
            choose_older(&mut rig, &mut clips, 0);
            assert!(clips.gets(&mut rig, 0, first.as_bytes()), "round {round}: a copy in front never reached the box that had copied");
            let then = format!("Copied by the manager {round}");
            rig.control_copy(manager, KIND, then.as_bytes());
            assert!(clips.gets(&mut rig, 0, then.as_bytes()), "round {round}: a copy by the manager never reached the box");
            rig.choose(front, &surface);
        }
    });
}

pub(super) fn copied_by_a_box() -> Option<bool> {
    trindle_shared::clipboard_from::path().and_then(|at| trindle_shared::clipboard_from::read(&at)).map(|c| c.boxed)
}

pub(super) fn click_window(rig: &mut Rig, who: usize, surface: &wayland_client::protocol::wl_surface::WlSurface) {
    let server = rig.server_side(who, surface);
    let window = rig.state.window_for_surface(&server).expect("the program's window");
    let at = rig.state.space.element_geometry(&window).expect("the window has a place");
    rig.move_by_hand(f64::from(at.loc.x + at.size.w / 2) / 1280.0, f64::from(at.loc.y + at.size.h / 2) / 800.0);
    rig.click_by_hand();
}

#[test]
fn a_program_that_stays_up_is_offered_every_copy_when_it_gets_the_keyboard() {
    alone("rig::tests::clipboards::a_program_that_stays_up_is_offered_every_copy_when_it_gets_the_keyboard", |dir| {
        let mut rig = Rig::new(dir);
        let (a, b) = (rig.join(ClientState::default()), rig.boxed_as(Some("org.flatpak"), Some("com.brave.Browser")));
        let manager = rig.join(ClientState::default());
        let (sa, sb) = (rig.window(a, false), rig.window(b, false));
        let (wa, wb) = (rig.server_side(a, &sa), rig.server_side(b, &sb));
        let (wa, wb) = (rig.state.window_for_surface(&wa).unwrap(), rig.state.window_for_surface(&wb).unwrap());
        rig.state.space.map_element(wa, (0, 0), true);
        rig.state.space.map_element(wb, (600, 300), true);
        rig.window_listen(a);
        rig.window_listen(b);
        rig.control_listen(manager);
        let mut none = Clips(Vec::new());
        for round in 0..4 {
            click_window(&mut rig, a, &sa);
            let first = format!("Copied in the first {round}");
            rig.window_copy(a, KIND, first.as_bytes());
            click_window(&mut rig, b, &sb);
            assert!(wayland_gets(&mut rig, &mut none, b, false, first.as_bytes()), "round {round}: a copy never reached the program that stayed up");
            let own = format!("Copied in the second {round}");
            rig.window_copy(b, KIND, own.as_bytes());
            click_window(&mut rig, a, &sa);
            assert!(wayland_gets(&mut rig, &mut none, a, false, own.as_bytes()), "round {round}: a copy never reached the first program");
            let by_manager = format!("Copied by the manager {round}");
            rig.control_copy(manager, KIND, by_manager.as_bytes());
            click_window(&mut rig, b, &sb);
            assert!(wayland_gets(&mut rig, &mut none, b, false, by_manager.as_bytes()), "round {round}: a copy by the manager never reached the program that stayed up");
            let again = format!("Copied by the manager while it had the keyboard {round}");
            rig.control_copy(manager, KIND, again.as_bytes());
            assert!(wayland_gets(&mut rig, &mut none, b, false, again.as_bytes()), "round {round}: a copy made as it had the keyboard never reached it");
        }
    });
}
