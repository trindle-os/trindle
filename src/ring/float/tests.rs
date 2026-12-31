//! Tests of the floating button.

use std::cell::RefCell;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::button::{self, Button, Drag, Ended, Gesture, Msg};
use super::keys::{act, next_holder, still_held, Act};
use super::core::{Conn, Effect, Floats, Outside};
use super::core::Asked;
use super::{changes, closed, key_of, places, socket, Key};
use crate::common::float::{self, Said, State};
use crate::toolkit::input::{Input, Keysym, Mods};
use crate::toolkit::ui::App;
use crate::toolkit::widget::Pointer;

fn says(f: &mut Floats, conn: Conn, text: &str, now: Instant, may: bool) -> Vec<Effect> {
    f.packet(conn, text.as_bytes(), now, |_| may)
}

fn sent(fx: &[Effect]) -> Vec<(Conn, String)> {
    fx.iter().filter_map(|e| if let Effect::Send(c, t) = e { Some((*c, t.clone())) } else { None }).collect()
}

fn connected(f: &mut Floats, id: &str, now: Instant) -> Conn {
    f.accept(id, now).expect("a connection was refused").0
}

#[derive(Default)]
struct Fake {
    log: Vec<String>,
    typing: bool,
    missing: bool,
    no_clipboard: bool,
    selection_allowed: bool,
    broken: Vec<Conn>,
}

impl Outside for Fake {
    fn send(&mut self, conn: Conn, text: &str) -> bool {
        self.log.push(format!("send {conn} {text}"));
        !self.broken.contains(&conn)
    }
    fn close(&mut self, conn: Conn) {
        self.log.push(format!("close {conn}"));
    }
    fn show(&mut self, id: &str) {
        self.log.push(format!("show {id}"));
    }
    fn hide(&mut self, id: &str) {
        self.log.push(format!("hide {id}"));
    }
    fn redraw(&mut self, id: &str, said: &Said) {
        self.log.push(format!("redraw {id} {:?}", said.state));
    }
    fn redraw_in(&mut self, id: &str, _: Duration) {
        self.log.push(format!("redraw_in {id}"));
    }
    fn ask(&mut self, words: &str) -> Asked {
        self.log.push(format!("ask {words}"));
        match (self.missing, self.typing) {
            (true, _) => Asked::Missing,
            (false, true) => Asked::Sent,
            (false, false) => Asked::Failed,
        }
    }
    fn copy(&mut self, words: &str) -> bool {
        self.log.push(format!("copy {words}"));
        !self.no_clipboard
    }
    fn selection(&mut self, conn: Conn, id: &str) -> Result<(), &'static str> {
        self.log.push(format!("selection {conn} {id}"));
        if self.selection_allowed { Ok(()) } else { Err(float::NOT_ALLOWED) }
    }
}

const STATE: &str = "STATE\tlistening\t0.5\t0";

#[test]
fn a_hostile_packet_is_answered_with_bad_request_and_its_connection_closed() {
    let t0 = crate::common::test_clock::origin();
    let long = format!("STATE\tidle\t0\t0\n{}", "a".repeat(float::PACKET_MAX));
    let packets: [&[u8]; 6] = [b"HELLO", b"", &[0xff, 0xfe, 0x00], long.as_bytes(), b"TYPE\nrm\n-rf", b"STATE\tasleep\t0\t0"];
    for body in packets {
        let mut f = Floats::default();
        let c = connected(&mut f, "org.example.a", t0);
        let fx = f.packet(c, body, t0, |_| true);
        assert_eq!(sent(&fx), [(c, "ERR\tbad_request".to_string())], "{body:?}");
        assert!(fx.contains(&Effect::Close(c)) && fx.contains(&Effect::Hide("org.example.a".into())), "{body:?}");
        assert!(says(&mut f, c, STATE, t0, true).is_empty(), "a closed connection was still heard");
    }
}

#[test]
fn a_flood_closes_the_connection_with_no_answer() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let c = connected(&mut f, "org.example.a", t0);
    for _ in 1..float::FLOOD {
        assert!(!says(&mut f, c, STATE, t0, true).contains(&Effect::Close(c)));
    }
    let fx = says(&mut f, c, STATE, t0, true);
    assert!(fx.contains(&Effect::Close(c)) && sent(&fx).is_empty(), "{fx:?}");
}

#[test]
fn only_the_latest_state_is_drawn_and_never_more_often_than_the_limit() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let c = connected(&mut f, "org.example.a", t0);
    let fx = says(&mut f, c, "STATE\tlistening\t0.2\t0", t0 + Duration::from_millis(1), true);
    assert!(matches!(fx.as_slice(), [Effect::RedrawIn(..)]), "{fx:?}");
    for level in ["0.3", "0.4", "0.9"] {
        let fx = says(&mut f, c, &format!("STATE\tlistening\t{level}\t0"), t0 + Duration::from_millis(2), true);
        assert!(fx.is_empty(), "a second redraw was asked for while one waits: {fx:?}");
    }
    let fx = f.tick("org.example.a", t0 + float::REDRAW);
    match fx.as_slice() {
        [Effect::Redraw(_, said)] => assert_eq!(said.level, 0.9, "an old state was drawn"),
        other => panic!("{other:?}"),
    }
    assert!(f.tick("org.example.a", t0 + float::REDRAW).is_empty(), "a wait that was over was used twice");
    let fx = says(&mut f, c, STATE, t0 + float::REDRAW * 3, true);
    assert!(matches!(fx.as_slice(), [Effect::Redraw(..)]), "{fx:?}");
}

#[test]
fn words_are_typed_only_after_the_persons_own_press_and_a_yes_from_the_compositor() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let c = connected(&mut f, "org.example.a", t0);
    let words = "TYPE\nhello";
    assert_eq!(sent(&says(&mut f, c, words, t0, false)), [(c, "ERR\tnot_now".into())], "typed without the permission and outside a turn");
    assert_eq!(sent(&says(&mut f, c, words, t0, true)), [(c, "ERR\tnot_now".into())], "typed outside a turn");
    assert!(f.press("org.example.a", false, t0).is_empty());
    assert_eq!(sent(&says(&mut f, c, words, t0, true)), [(c, "ERR\tnot_now".into())], "a made-up press began a turn");
    f.press("org.example.a", true, t0);
    let fx = says(&mut f, c, words, t0, true);
    assert_eq!(fx, [Effect::Ask("hello".into())]);
    assert_eq!(sent(&says(&mut f, c, words, t0 + float::TYPE_GAP / 2, true)), [(c, "ERR\tslow_down".into())]);
    assert_eq!(f.answer(true), [Effect::Send(c, "OK".into())]);
    let mut now = t0;
    let big = format!("TYPE\n{}", "a".repeat(float::TYPE_MAX));
    let mut last = Vec::new();
    for _ in 0..=float::TURN_BYTES / float::TYPE_MAX {
        now += float::TYPE_GAP;
        last = says(&mut f, c, &big, now, true);
    }
    assert_eq!(sent(&last), [(c, "ERR\ttoo_much".into())]);
    assert!(f.answer(true).len() == 1 && f.answer(false).len() == 1);
}

#[test]
fn answers_go_to_the_connection_that_asked_in_the_order_asked() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let (a, b, d) = (connected(&mut f, "org.example.a", t0), connected(&mut f, "org.example.a", t0), connected(&mut f, "org.example.b", t0));
    f.press("org.example.a", true, t0);
    f.press("org.example.b", true, t0);
    for (n, c) in [a, d, b].into_iter().enumerate() {
        assert_eq!(says(&mut f, c, "TYPE\nx", t0 + float::TYPE_GAP * n as u32, true), [Effect::Ask("x".into())]);
    }
    assert_eq!(f.answer(true), [Effect::Send(a, "OK".into())]);
    f.closed(d, t0);
    assert!(f.answer(true).is_empty(), "an answer was sent for a connection that had closed");
    assert_eq!(f.answer(false), [Effect::Send(b, "ERR\tnot_now".into())]);
    assert!(f.answer(true).is_empty(), "an answer came from nowhere");
}

#[test]
fn with_no_way_to_type_every_ask_is_not_now_and_a_lost_way_refuses_those_waiting() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let c = connected(&mut f, "org.example.a", t0);
    f.press("org.example.a", true, t0);
    let mut out = Fake::default();
    let fx = says(&mut f, c, "TYPE\nhi", t0, true);
    f.apply(fx, t0, &mut out);
    assert_eq!(out.log, ["ask hi", "send 1 ERR\tnot_now"]);
    out.typing = true;
    for n in 1..=2 {
        let fx = says(&mut f, c, "TYPE\nhi", t0 + float::TYPE_GAP * n, true);
        f.apply(fx, t0, &mut out);
    }
    let fx = f.refuse_all();
    assert_eq!(sent(&fx), [(c, "ERR\tnot_now".into()), (c, "ERR\tnot_now".into())]);
}

#[test]
fn a_press_is_told_to_every_connection_of_that_plugin_only_when_it_is_the_persons_own() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let (a, b, other) = (connected(&mut f, "org.example.a", t0), connected(&mut f, "org.example.a", t0), connected(&mut f, "org.example.b", t0));
    assert!(f.press("org.example.a", false, t0).is_empty(), "a made-up press told the plugin");
    assert_eq!(f.press("org.example.a", true, t0), [Effect::Send(a, "PRESS".into()), Effect::Send(b, "PRESS".into())]);
    assert!(sent(&f.press("org.example.b", true, t0)).iter().all(|(c, _)| *c == other));
    assert!(f.press("org.example.none", true, t0).is_empty());
}

#[test]
fn a_plugin_that_no_longer_qualifies_loses_its_connections_and_its_button() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let (a, b) = (connected(&mut f, "org.example.a", t0), connected(&mut f, "org.example.a", t0));
    let fx = f.remove_plugin("org.example.a", t0);
    assert!(fx.contains(&Effect::Close(a)) && fx.contains(&Effect::Close(b)) && fx.contains(&Effect::Hide("org.example.a".into())), "{fx:?}");
    assert!(says(&mut f, a, STATE, t0, true).is_empty());
    assert!(f.accept("org.example.a", t0).is_some(), "a plugin that qualifies again was refused");
}

#[test]
fn a_flood_is_counted_for_the_plugin_across_its_connections_and_new_ones() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let conns: Vec<Conn> = (0..float::CONNECTIONS).map(|_| connected(&mut f, "org.example.a", t0)).collect();
    let other = connected(&mut f, "org.example.b", t0);
    let left = float::FLOOD as usize - float::CONNECTIONS;
    for n in 0..left {
        assert!(!says(&mut f, conns[n % conns.len()], STATE, t0, true).contains(&Effect::Close(conns[n % conns.len()])), "message {n} was one too many");
    }
    assert!(says(&mut f, conns[0], STATE, t0, true).contains(&Effect::Close(conns[0])), "four connections had four times the messages");
    assert!(f.accept("org.example.a", t0).is_none(), "a new connection started the count afresh");
    assert!(!says(&mut f, other, STATE, t0, true).contains(&Effect::Close(other)), "one plugin's flood closed another's connection");
    assert!(f.accept("org.example.a", t0 + Duration::from_secs(1)).is_some(), "the next second did not start the count again");
}

#[test]
fn a_button_that_went_is_not_shown_afresh_at_once() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let a = connected(&mut f, "org.example.a", t0);
    f.closed(a, t0);
    assert!(f.accept("org.example.a", t0 + float::SHOW_GAP - Duration::from_millis(1)).is_none(), "a connect and close loop made the button again at once");
    let (_, fx) = f.accept("org.example.a", t0 + float::SHOW_GAP).expect("shown again after the gap");
    assert!(fx.contains(&Effect::Show("org.example.a".into())));
    assert!(f.accept("org.example.a", t0 + float::SHOW_GAP).is_some(), "a second connection of a button that is out waited for the gap");
}

#[test]
fn the_persons_record_is_read_only_in_a_turn_and_when_the_gap_has_passed() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let c = connected(&mut f, "org.example.a", t0);
    let never = |_: &str| -> bool { panic!("the record was read with no turn open") };
    assert_eq!(f.packet(c, b"TYPE\nx", t0, never), [Effect::Send(c, "ERR\tnot_now".into())]);
    f.press("org.example.a", true, t0);
    assert_eq!(f.packet(c, b"TYPE\nx", t0, |_| true), [Effect::Ask("x".into())]);
    assert_eq!(f.packet(c, b"TYPE\nx", t0, never), [Effect::Send(c, "ERR\tslow_down".into())]);
    assert_eq!(f.packet(c, b"TYPE\nx", t0 + float::TYPE_GAP, |_| false), [Effect::Send(c, "ERR\tnot_allowed".into())]);
    assert_eq!(f.packet(c, b"TYPE\nx", t0 + float::TYPE_GAP, |_| true), [Effect::Ask("x".into())], "a refusal for the permission used up the gap");
}

#[test]
fn the_ninth_plugin_and_the_fifth_connection_are_told_busy() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    for n in 0..float::BUTTONS {
        assert!(f.accept(&format!("org.example.p{n}"), t0).is_some());
    }
    assert!(f.accept("org.example.ninth", t0).is_none());
    assert!(f.accept("org.example.p0", t0).is_some(), "a plugin that has its button was refused its second connection");
    for _ in 2..float::CONNECTIONS {
        assert!(f.accept("org.example.p0", t0).is_some());
    }
    assert!(f.accept("org.example.p0", t0).is_none());
    let last = f.accept("org.example.p1", t0).unwrap().0;
    let fx = f.closed(last, t0);
    assert!(!fx.contains(&Effect::Hide("org.example.p1".into())), "a button went while the plugin still had a connection");
}

#[test]
fn a_button_goes_when_the_last_connection_closes_and_a_send_that_fails_closes_one() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let (a, b) = (connected(&mut f, "org.example.a", t0), connected(&mut f, "org.example.a", t0));
    assert_eq!(f.closed(a, t0), [Effect::Close(a)]);
    assert_eq!(f.closed(b, t0), [Effect::Close(b), Effect::Hide("org.example.a".into())]);
    assert!(f.closed(b, t0).is_empty());
    let (c, mut out) = (connected(&mut f, "org.example.a", t0 + float::SHOW_GAP), Fake { broken: vec![3], ..Fake::default() });
    f.apply(vec![Effect::Send(c, "PRESS".into())], t0, &mut out);
    assert_eq!(out.log, ["send 3 PRESS", "close 3", "hide org.example.a"]);
}

fn pair() -> (OwnedFd, OwnedFd) {
    let mut fds = [0 as RawFd; 2];
    // SAFETY: socketpair fills two descriptors, which are then owned here.
    let r = unsafe { libc::socketpair(libc::AF_UNIX, libc::SOCK_SEQPACKET | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC, 0, fds.as_mut_ptr()) };
    assert_eq!(r, 0);
    // SAFETY: the descriptors were just made and nothing else owns them.
    unsafe { (OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1])) }
}

fn raw_send(fd: RawFd, bytes: &[u8]) {
    // SAFETY: send of a slice that lives through the call.
    let n = unsafe { libc::send(fd, bytes.as_ptr().cast(), bytes.len(), libc::MSG_NOSIGNAL) };
    assert_eq!(n as usize, bytes.len());
}

#[test]
fn the_socket_reads_a_good_packet_and_refuses_what_is_wrong_with_one() {
    use crate::store::copied_guard::send_message;
    let (ours, theirs) = pair();
    let (o, t) = (ours.as_raw_fd(), theirs.as_raw_fd());
    assert_eq!(socket::read(o), socket::Read::Empty);
    send_message(t, b"STATE\tidle\t0\t0", &[]).unwrap();
    assert_eq!(socket::read(o), socket::Read::Packet(b"STATE\tidle\t0\t0".to_vec()));
    send_message(t, b"x", &[t]).unwrap();
    assert_eq!(socket::read(o), socket::Read::Bad, "a packet with a descriptor was read");
    send_message(t, &vec![b'a'; float::PACKET_MAX + 1], &[]).unwrap();
    assert_eq!(socket::read(o), socket::Read::Bad, "an oversize packet was read");
    raw_send(t, &[0, 0, 0, 9, b'a']);
    assert_eq!(socket::read(o), socket::Read::Bad, "a wrong length was read");
    raw_send(t, b"abc");
    assert_eq!(socket::read(o), socket::Read::Bad, "a packet with no length was read");
    send_message(t, &[0xff, 0xfe], &[]).unwrap();
    let socket::Read::Packet(body) = socket::read(o) else { panic!("a packet that is not text is for the rules to refuse") };
    assert_eq!(float::parse(&body), None);
    drop(theirs);
    assert_eq!(socket::read(o), socket::Read::Gone);
}

fn scratch(name: &str) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("trindle-float-{name}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn connect(path: &std::path::Path) -> OwnedFd {
    use std::os::unix::ffi::OsStrExt;
    // SAFETY: a new socket, then connect to a filled sockaddr_un that lives through the call.
    unsafe {
        let fd = libc::socket(libc::AF_UNIX, libc::SOCK_SEQPACKET | libc::SOCK_CLOEXEC, 0);
        let mut addr: libc::sockaddr_un = std::mem::zeroed();
        addr.sun_family = libc::AF_UNIX as _;
        for (i, b) in path.as_os_str().as_bytes().iter().enumerate() {
            addr.sun_path[i] = *b as _;
        }
        let r = libc::connect(fd, std::ptr::addr_of!(addr).cast(), std::mem::size_of::<libc::sockaddr_un>() as u32);
        assert_eq!(r, 0, "{}", std::io::Error::last_os_error());
        OwnedFd::from_raw_fd(fd)
    }
}

#[test]
fn a_socket_takes_over_a_stale_one_refuses_anything_else_and_goes_when_removed() {
    let dir = scratch("socket");
    let path = dir.join("socket");
    let (first, _) = socket::bind_at(path.clone(), "org.example.a").expect("no socket made");
    drop(first);
    let (lis, _) = socket::bind_at(path.clone(), "org.example.a").expect("a stale socket was not taken over");
    assert!(socket::accept(lis.as_raw_fd()).is_none());
    let client = connect(&path);
    let taken = socket::accept(lis.as_raw_fd()).expect("a connection of ours was not taken");
    drop((client, taken));
    socket::remove(&path);
    assert!(path.symlink_metadata().is_err(), "the socket file stayed");
    std::fs::write(&path, "x").unwrap();
    assert!(socket::bind_at(path.clone(), "org.example.a").is_none(), "a plain file was taken away");
    socket::remove(&path);
    assert!(path.is_file(), "a plain file was removed as if it were a socket");
    std::fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink(dir.join("elsewhere"), &path).unwrap();
    assert!(socket::bind_at(path.clone(), "org.example.a").is_none(), "a link was followed or removed");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_press_that_moves_past_the_limit_is_a_drag_and_one_that_does_not_is_a_press() {
    let mut d = Drag::default();
    assert_eq!(d.up(), Ended::Nothing);
    assert_eq!(d.step(1.0, 1.0), None, "a move with no press was a drag");
    d.down(10.0, 10.0);
    assert_eq!(d.step(10.0 + float::DRAG as f32, 10.0), None);
    assert_eq!(d.up(), Ended::Press);
    d.down(10.0, 10.0);
    assert_eq!(d.step(10.0, 10.0 + float::DRAG as f32 + 0.5), Some((0.0, float::DRAG as f32 + 0.5)));
    assert_eq!(d.step(10.0, 10.0), Some((0.0, 0.0)), "once a drag, always a drag until let go");
    assert_eq!(d.up(), Ended::Dragged);
    d.down(0.0, 0.0);
    d.cancel();
    assert_eq!(d.up(), Ended::Nothing);
}

fn button_with(log: Rc<RefCell<Vec<Gesture>>>, said: Said) -> Button {
    static ICON: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let file = ICON.get_or_init(|| {
        let file = scratch("icon").join("icon.svg");
        std::fs::write(&file, "<svg xmlns='http://www.w3.org/2000/svg' width='32' height='32'><rect width='32' height='32' rx='6'/></svg>").unwrap();
        file.to_string_lossy().into_owned()
    });
    button::test_button(file.as_str().into(), said, Rc::new(move |g| log.borrow_mut().push(g)))
}

#[test]
fn a_click_is_a_press_a_drag_is_a_move_and_the_menu_is_the_menu() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut b = button_with(log.clone(), Said::default());
    let screen = (1920.0, 1080.0);
    let start = float::corner(float::START, f64::from(crate::common::style::float_size()), screen, f64::from(crate::common::style::float_edge()));
    assert_eq!(b.at(), start);
    for p in [Pointer::Down(5.0, 5.0), Pointer::Up(5.0, 5.0)] {
        b.update(Msg::Pointer(p));
    }
    assert_eq!(*log.borrow(), [Gesture::Press { own: true }]);
    for p in [Pointer::Down(5.0, 5.0), Pointer::Move(5.0, -300.0), Pointer::Up(5.0, -300.0)] {
        b.update(Msg::Pointer(p));
    }
    let moved = b.at();
    assert_eq!(moved.0, start.0);
    assert!(moved.1 < start.1 - 200.0 && moved.1 >= 12.0, "{moved:?}");
    assert!(matches!(log.borrow().last(), Some(Gesture::Placed(p)) if (p.0 - 1.0).abs() < 1e-3 && p.1 < 0.8));
    b.update(Msg::Pointer(Pointer::Move(5.0, -9000.0)));
    b.update(Msg::Pointer(Pointer::Down(5.0, 5.0)));
    b.update(Msg::Pointer(Pointer::Move(-9000.0, -9000.0)));
    assert_eq!(b.at(), (12.0, 12.0), "the button left the screen");
    b.update(Msg::Pointer(Pointer::Menu(5.0, 5.0)));
    b.update(Msg::Pointer(Pointer::Up(5.0, 5.0)));
    assert_eq!(log.borrow().last(), Some(&Gesture::Menu { by_key: false }), "a held press that opened the menu also pressed the button");
}

#[test]
fn a_place_is_kept_and_read_back_and_a_file_that_cannot_be_read_is_left_alone() {
    let dir = scratch("places");
    let file = dir.join("trindle/float-places");
    assert_eq!(places::kept_in(&file, "org.example.a"), None);
    places::keep_in(&file, "org.example.a", (0.25, 0.5)).unwrap();
    places::keep_in(&file, "org.example.b", (0.75, 0.1)).unwrap();
    assert_eq!(places::kept_in(&file, "org.example.a"), Some((0.25, 0.5)));
    assert_eq!(places::kept_in(&file, "org.example.b"), Some((0.75, 0.1)));
    for (name, bytes) in [("text", vec![0xff, 0xfe, b'\n']), ("long", vec![b'a'; 16 * 1024 + 1])] {
        std::fs::write(&file, &bytes).unwrap();
        assert!(places::keep_in(&file, "org.example.a", (0.0, 0.0)).is_err(), "{name}: written over");
        assert_eq!(std::fs::read(&file).unwrap(), bytes, "{name}");
        assert_eq!(places::kept_in(&file, "org.example.a"), None, "{name}");
    }
    std::fs::remove_file(&file).unwrap();
    std::fs::write(dir.join("real"), "org.example.a\t0.1\t0.1\n").unwrap();
    std::os::unix::fs::symlink(dir.join("real"), &file).unwrap();
    assert_eq!(places::kept_in(&file, "org.example.a"), None, "a link was followed");
    assert!(places::keep_in(&file, "org.example.a", (0.9, 0.9)).is_err());
    assert_eq!(std::fs::read_to_string(dir.join("real")).unwrap(), "org.example.a\t0.1\t0.1\n", "what a link led to was written");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_bars_follow_the_level_and_always_show() {
    for n in [3, 5, 9] {
        let quiet = button::heights(0.0, n);
        let loud = button::heights(1.0, n);
        assert_eq!((quiet.len(), loud.len()), (n, n));
        assert!(quiet.iter().all(|h| *h > 0.0 && *h < 0.2), "{quiet:?}");
        assert!(loud.iter().all(|h| (0.0..=1.0).contains(h)) && loud.iter().cloned().fold(0.0, f32::max) > 0.99, "{loud:?}");
        assert!(loud.iter().zip(&quiet).all(|(l, q)| l >= q));
        assert!((loud[0] - loud[n - 1]).abs() < 1e-4, "the bars lean to one side");
        let half = button::heights(0.5, n);
        assert!(half.iter().zip(&quiet).zip(&loud).all(|((h, q), l)| h >= q && h <= l));
    }
    for odd in [f32::NAN, -1.0, 2.0, f32::INFINITY] {
        assert_eq!(button::heights(odd, 5), button::heights(0.0, 5), "{odd}");
    }
}

#[test]
fn a_socket_is_kept_only_for_a_plugin_with_the_part_that_is_allowed_float() {
    let part = crate::plugins::Float { icon: "a.svg".into(), label: "Example".into(), menu: vec!["teach".into()] };
    let allowed = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let key = key_of(Some(&part), &allowed(&["microphone", "float"])).expect("an allowed button had no socket");
    assert_eq!((key.label.as_str(), key.menu.as_slice()), ("Example", ["teach".to_string()].as_slice()));
    assert_eq!(key_of(Some(&part), &allowed(&["microphone"])), None, "a plugin that is not allowed float had a socket");
    assert_eq!(key_of(Some(&part), &[]), None);
    assert_eq!(key_of(None, &allowed(&["float"])), None, "a plugin with no part had a socket");
}

#[test]
fn what_changes_between_two_looks_at_the_plugins_is_found() {
    let key = |l: &str| Key { icon: "a.svg".into(), label: l.into(), menu: Vec::new() };
    let have = [("a".to_string(), key("A")), ("b".to_string(), key("B")), ("c".to_string(), key("C"))].into_iter().collect();
    let want = [("a".to_string(), key("A")), ("b".to_string(), key("Bee")), ("d".to_string(), key("D"))].into_iter().collect();
    let (drop, add) = changes(&have, &want);
    assert_eq!((drop, add), (vec!["b".to_string(), "c".to_string()], vec!["b".to_string(), "d".to_string()]));
}

fn card_at(at: (f64, f64), screen: (f64, f64), card: (u32, u32)) -> [f64; 4] {
    let s = super::menu::SHADOW;
    let window = (card.0 + 2 * s as u32, card.1 + 2 * s as u32);
    let ([top, _, _, left], end) = super::menu::margins(at, SIDE, screen, window);
    let (x, y) = (f64::from(left + s), f64::from(top + s));
    assert!(left >= 0 && top >= 0 && f64::from(left) + f64::from(window.0) <= screen.0 && f64::from(top) + f64::from(window.1) <= screen.1,
            "the menu for a button at {at:?} leaves the screen {screen:?}: window at {left}, {top}, {window:?}");
    assert_eq!(end, x + f64::from(card.0) <= at.0, "the card for a button at {at:?} is at the window's right only on the button's left");
    [x, y, x + f64::from(card.0), y + f64::from(card.1)]
}

const SIDE: f64 = 56.0;
const SCREEN: (f64, f64) = (1920.0, 1080.0);
const CARD: (u32, u32) = (120, 130);

fn gap() -> f64 {
    f64::from(crate::toolkit::theme::sheet().menu_edge)
}

#[test]
fn the_menu_opens_right_beside_the_button_on_its_right() {
    let at = (400.0, 500.0);
    let [left, top, ..] = card_at(at, SCREEN, CARD);
    assert_eq!((left, top), (at.0 + SIDE + gap(), at.1), "the card's left is the gap from the button's right, level with its top");
}

#[test]
fn with_no_room_on_the_right_the_menu_opens_on_the_left() {
    let at = (SCREEN.0 - SIDE - 12.0, 500.0);
    let [_, top, right, _] = card_at(at, SCREEN, CARD);
    assert_eq!((right, top), (at.0 - gap(), at.1));
}

#[test]
fn with_no_room_either_side_the_menu_opens_above_or_else_below() {
    let narrow = (200.0, 1080.0);
    let at = (30.0, 700.0);
    let [left, _, _, bottom] = card_at(at, narrow, CARD);
    assert_eq!((left, bottom), (at.0, at.1 - gap()), "above, the gap from the button's top");
    let at = (30.0, 100.0);
    let [left, top, ..] = card_at(at, narrow, CARD);
    assert_eq!((left, top), (at.0, at.1 + SIDE + gap()), "below, with no room above");
}

#[test]
fn at_every_edge_and_corner_the_menu_is_beside_the_button_and_on_the_screen() {
    let (w, h) = SCREEN;
    let edge = 12.0;
    let (l, m, r) = (edge, w / 2.0, w - SIDE - edge);
    let (t, c, b) = (edge, h / 2.0, h - SIDE - edge);
    for at in [(l, t), (m, t), (r, t), (l, c), (r, c), (l, b), (m, b), (r, b), (0.0, 0.0), (w - SIDE, h - SIDE)] {
        let [x0, y0, x1, y1] = card_at(at, SCREEN, CARD);
        let (bx1, by1) = (at.0 + SIDE, at.1 + SIDE);
        let apart = [x0 - bx1, at.0 - x1, y0 - by1, at.1 - y1].into_iter().fold(f64::MIN, f64::max);
        assert_eq!(apart, gap(), "the card for a button at {at:?} is {apart} points from it, not the gap");
        let level = (y0 < by1 && y1 > at.1) || (x0 < bx1 && x1 > at.0);
        assert!(level, "the card for a button at {at:?} is off at a slant: {:?}", [x0, y0, x1, y1]);
    }
}

#[test]
fn on_a_screen_too_small_for_the_menu_it_starts_at_the_top_left() {
    let s = super::menu::SHADOW as u32;
    assert_eq!(super::menu::margins((0.0, 0.0), SIDE, (10.0, 10.0), (CARD.0 + 2 * s, CARD.1 + 2 * s)), ([0, 0, 0, 0], false));
}

#[test]
fn the_button_in_every_look_and_state_uses_only_pairs_the_table_holds() {
    use crate::toolkit::theme::{drawn, Theme};
    let states = [State::Idle, State::Listening, State::Working, State::Fetching, State::Paused, State::Error];
    let side = crate::common::style::float_size() as u32;
    drawn::none(drawn::in_every_look("a floating button", 1, || {
        for state in states {
            let said = Said { state, level: 0.6, progress: 0.4, line: "words".into() };
            let b = button_with(Rc::new(RefCell::new(Vec::new())), said);
            drawn::window(&format!("{state:?}"), b.view(), Theme::chosen(), (side, side), true);
            let mut held = button_with(Rc::new(RefCell::new(Vec::new())), Said { state, level: 0.6, progress: 0.4, line: "words".into() });
            held.set_held(true);
            drawn::window(&format!("{state:?} with the keyboard"), held.view(), Theme::chosen(), (side, side), true);
        }
    }));
}

#[test]
fn the_buttons_menu_draws_only_pairs_the_table_holds() {
    use crate::toolkit::theme::{drawn, Theme};
    let items: Vec<crate::plugins::MenuItem> = ["Teach a word", "Pause"].into_iter()
        .map(|l| crate::plugins::MenuItem { id: l.to_lowercase().replace(' ', "-"), label: l.into(), run: vec!["bin/x".into()], ask: Vec::new() }).collect();
    drawn::none(drawn::in_every_look("a floating button's menu", 3, || {
        for turn in [0, 1] {
            drawn::window(&format!("menu {turn}"), super::menu::card(&items, turn, true), Theme::chosen(), (288, 200), true);
        }
        drawn::window("menu of no items", super::menu::card(&[], 1, true), Theme::chosen(), (288, 200), true);
    }));
}

#[test]
fn a_second_button_never_placed_starts_above_the_first() {
    let first = (1852.0, 1012.0);
    assert_eq!(super::stacked(first, 0, 68.0, 12.0), first);
    assert_eq!(super::stacked(first, 1, 68.0, 12.0), (1852.0, 944.0));
    assert_eq!(super::stacked(first, 7, 68.0, 12.0), (1852.0, 536.0));
    assert_eq!(super::stacked((100.0, 100.0), 7, 68.0, 12.0), (100.0, 12.0), "a button started off the top of the screen");
}

#[test]
fn a_connection_that_failed_once_is_tried_again_and_only_a_missing_protocol_waits_for_a_press() {
    use super::typist::NoTypist;
    assert!(matches!(super::after_no_typist(NoTypist::Failed), super::Typing::Unknown), "one failure refused typing until a restart");
    assert!(matches!(super::after_no_typist(NoTypist::Missing), super::Typing::Absent));
}

#[test]
fn a_compositor_with_no_way_to_type_is_said_only_to_the_plugin() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let c = connected(&mut f, "org.example.a", t0);
    f.press("org.example.a", true, t0);
    let mut out = Fake { missing: true, ..Fake::default() };
    for n in 0..3 {
        let fx = says(&mut f, c, "TYPE\nhi", t0 + float::TYPE_GAP * n, true);
        f.apply(fx, t0, &mut out);
    }
    assert_eq!(out.log, ["ask hi", "send 1 ERR\tneeds_login", "ask hi", "send 1 ERR\tneeds_login", "ask hi", "send 1 ERR\tneeds_login"]);
    assert!(f.answer(true).is_empty(), "an ask that was never made was left waiting for an answer");
}

#[test]
fn nothing_is_asked_to_be_shown_beside_the_button_in_any_state_or_with_any_line() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let c = connected(&mut f, "org.example.a", t0);
    for (n, state) in ["idle", "listening", "working", "fetching", "paused", "error"].into_iter().enumerate() {
        let fx = says(&mut f, c, &format!("STATE\t{state}\t0.5\t0.5\nA line of words {n}"), t0 + float::REDRAW * (n as u32 + 1) * 2, true);
        assert!(!fx.is_empty() && fx.iter().all(|e| matches!(e, Effect::Redraw(..) | Effect::RedrawIn(..))), "{state}: {fx:?}");
    }
}

#[test]
fn the_screen_reader_says_the_label_and_the_line_when_there_is_one() {
    assert_eq!(button::spoken_name("Talk", ""), "Talk");
    assert_eq!(button::spoken_name("Talk", "No microphone"), "Talk: No microphone");
}

#[test]
fn the_progress_ring_fills_by_the_part_done_and_nothing_else_fills_it() {
    use std::f32::consts::TAU;
    assert_eq!(button::sweep(0.0), 0.0);
    assert!((button::sweep(0.25) - TAU / 4.0).abs() < 1e-5 && (button::sweep(1.0) - TAU).abs() < 1e-5);
    for odd in [f32::NAN, -0.1, 1.01, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(button::sweep(odd), 0.0, "{odd}");
    }
}

#[test]
fn the_pointer_counts_only_on_the_disc() {
    for side in [28u32, 48, 96] {
        let rows = button::disc_rows(side);
        assert_eq!(rows.len() as u32, side, "a row of the disc was missing");
        let inside = |x: i32, y: i32| rows.iter().any(|r| r[1] == y && x >= r[0] && x < r[0] + r[2]);
        let half = side as i32 / 2;
        assert!(inside(half, half) && inside(half, 0) && inside(0, half) && inside(side as i32 - 1, half) && inside(half, side as i32 - 1), "{side}: the disc has a hole or is short");
        for corner in [(0, 0), (side as i32 - 1, 0), (0, side as i32 - 1), (side as i32 - 1, side as i32 - 1)] {
            assert!(!inside(corner.0, corner.1), "{side}: the corner {corner:?} counts");
        }
        assert!(rows.iter().all(|r| r[0] >= 0 && r[0] + r[2] <= side as i32 && r[3] == 1));
    }
    assert!(button::disc_rows(0).is_empty());
}

#[test]
fn closing_ends_the_turn_and_is_not_offered_while_busy_and_the_state_is_kept() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let c = typing_turn(&mut f, "org.example.a", t0);
    assert!(f.closable("org.example.a"));
    says(&mut f, c, "STATE\tlistening\t0.5\t0", t0, true);
    assert!(!f.closable("org.example.a"), "Close was offered while the plugin listened");
    says(&mut f, c, "STATE\tworking\t0\t0", t0, true);
    assert!(!f.closable("org.example.a"), "Close was offered while the plugin worked");
    says(&mut f, c, "STATE\tpaused\t0\t0\nPaused", t0, true);
    assert!(f.closable("org.example.a"));
    assert_eq!(f.said("org.example.a").state, State::Paused, "the state was not kept for showing the bubble again");
    assert_eq!(f.said("org.example.a").line, "Paused");
    f.closed_button("org.example.a");
    assert_eq!(sent(&says(&mut f, c, "TYPE\nhi", t0 + float::TYPE_GAP, true)), [(c, "ERR\tnot_now".into())], "a closed bubble's turn still typed");
    assert_eq!(sent(&says(&mut f, c, "CLIP\nhi", t0 + float::TYPE_GAP * 2, true)), [(c, "ERR\tnot_now".into())], "a closed bubble's turn still copied");
    assert_eq!(f.said("org.example.none").state, State::Idle);
}

#[test]
fn the_menu_has_close_only_when_it_may_be_offered() {
    use super::menu::{card, Msg as M};
    use crate::toolkit::theme::Theme;
    use crate::toolkit::ui::Ui;
    let now = crate::common::test_clock::origin();
    let first_line = |closable: bool| {
        let mut ui = Ui::new(card(&[], 1, closable), Theme::new(false, ""));
        ui.lay_at(288, 300);
        [Keysym::Return].iter().flat_map(|k| ui.input(&typed(*k, false, false), now).messages).collect::<Vec<M>>()
    };
    assert_eq!(first_line(true), [M::Hide]);
    assert_eq!(first_line(false), [M::Settings], "Close was offered while the plugin was busy");
}

#[test]
fn a_button_keeps_clear_of_the_bar() {
    assert_eq!(super::room((1920.0, 1080.0), None), (1920.0, 1080.0));
    assert_eq!(super::room((1920.0, 1080.0), Some(44)), (1920.0, 1036.0));
    assert_eq!(super::room((800.0, 30.0), Some(44)), (800.0, 0.0));
}

#[test]
#[ignore]
fn shoot_float_button() {
    use crate::toolkit::widget::{column, label, row, Length};
    let icon: Rc<str> = std::env::var("TRINDLE_FLOAT_ICON").expect("TRINDLE_FLOAT_ICON names an icon file").into();
    let states = [State::Idle, State::Listening, State::Working, State::Fetching, State::Paused, State::Error];
    let cell = |size: f32, state: State, words: String| {
        let said = Said { state, level: 0.7, progress: 0.4, line: String::new() };
        let face = button::test_button_of(icon.clone(), said, size, Rc::new(|_| {})).view().width(Length::Fixed(size)).height(Length::Fixed(size));
        column(vec![face, label(words)]).gap(8.0).width(Length::Fixed(88.0))
    };
    let size = crate::common::style::float_size();
    let cells = states.into_iter().map(|state| cell(size, state, format!("{state:?}").to_lowercase())).collect();
    crate::ring::shots::save("float-button", row(cells).gap(8.0).padding(16.0), (600, 120));
    let sizes = [48.0, 32.0, 28.0].into_iter().map(|s| cell(s, State::Idle, format!("{s} points"))).collect();
    crate::ring::shots::save("float-button-sizes", row(sizes).gap(8.0).padding(16.0), (320, 120));
}

fn typed(sym: Keysym, shift: bool, repeat: bool) -> Input {
    Input::Key { sym, text: None, mods: Mods { shift, ..Default::default() }, repeat }
}

fn no_mods() -> Mods {
    Mods::default()
}

#[test]
fn a_key_is_an_act_only_for_a_button_that_has_the_keyboard() {
    let step = float::STEP;
    for (sym, is) in [(Keysym::Return, Act::Press), (Keysym::KP_Enter, Act::Press), (Keysym::space, Act::Press), (Keysym::Menu, Act::Menu),
                      (Keysym::Escape, Act::Leave), (Keysym::Left, Act::Move(-step, 0.0)), (Keysym::Right, Act::Move(step, 0.0)),
                      (Keysym::Up, Act::Move(0.0, -step)), (Keysym::Down, Act::Move(0.0, step)), (Keysym::KP_Down, Act::Move(0.0, step))] {
        assert_eq!(act(true, sym, no_mods(), false), Some(is), "{sym:?}");
        assert_eq!(act(false, sym, no_mods(), false), None, "{sym:?} acted on a button with no keyboard");
    }
    let shift = Mods { shift: true, ..no_mods() };
    assert_eq!(act(true, Keysym::F10, shift, false), Some(Act::Menu));
    assert_eq!(act(true, Keysym::F10, no_mods(), false), None, "F10 alone opened the menu");
    for other in [Mods { ctrl: true, ..no_mods() }, Mods { alt: true, ..no_mods() }, Mods { logo: true, ..no_mods() }] {
        assert_eq!(act(true, Keysym::Return, other, false), None, "{other:?}");
        assert_eq!(act(true, Keysym::Left, other, false), None, "{other:?}");
    }
    assert_eq!(act(true, Keysym::Tab, no_mods(), false), None);
    assert_eq!(act(true, Keysym::Return, no_mods(), true), None, "a key held down pressed again");
    assert_eq!(act(true, Keysym::Menu, no_mods(), true), None);
    assert_eq!(act(true, Keysym::Left, no_mods(), true), Some(Act::Move(-step, 0.0)), "a held arrow did not go on moving");
}

#[test]
fn the_keyboard_goes_first_next_and_leaves_past_the_last() {
    let ids: Vec<String> = ["org.example.a", "org.example.b"].into_iter().map(String::from).collect();
    assert_eq!(next_holder(&ids, None).as_deref(), Some("org.example.a"));
    assert_eq!(next_holder(&ids, Some("org.example.a")).as_deref(), Some("org.example.b"));
    assert_eq!(next_holder(&ids, Some("org.example.b")), None, "past the last it stayed");
    assert_eq!(next_holder(&ids, Some("org.example.gone")).as_deref(), Some("org.example.a"), "a button that went held its place");
    assert_eq!(next_holder(&[], None), None);
}

#[test]
fn a_button_that_goes_while_it_has_the_keyboard_lets_it_go() {
    assert_eq!(still_held(Some("org.example.a".into()), "org.example.a"), None);
    assert_eq!(still_held(Some("org.example.a".into()), "org.example.b").as_deref(), Some("org.example.a"));
    assert_eq!(still_held(None, "org.example.a"), None);
}

fn held_button(log: Rc<RefCell<Vec<Gesture>>>) -> Button {
    let mut b = button_with(log, Said::default());
    b.set_held(true);
    b
}

fn press_key(b: &mut Button, sym: Keysym) -> Option<Msg> {
    let msg = b.intercept(&typed(sym, false, false), true);
    if let Some(m) = msg.clone() {
        b.update(m);
    }
    msg
}

#[test]
fn enter_gives_the_keyboard_back_before_the_press_and_a_key_that_was_not_the_persons_sends_no_press() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut b = held_button(log.clone());
    assert!(press_key(&mut b, Keysym::Return).is_some());
    assert_eq!(*log.borrow(), [Gesture::Leave, Gesture::Press { own: true }], "the press came before the keyboard went back");
    assert!(press_key(&mut b, Keysym::Return).is_none(), "a second Enter pressed again before the keyboard was back");
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    connected(&mut f, "org.example.a", t0);
    assert!(f.press("org.example.a", false, t0).is_empty(), "a made-up key told the plugin");
    assert_eq!(f.press("org.example.a", true, t0).len(), 1);
}

#[test]
fn escape_and_the_menu_keys_give_the_keyboard_back_and_a_button_without_it_takes_no_key() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut b = held_button(log.clone());
    press_key(&mut b, Keysym::Escape);
    assert_eq!(*log.borrow(), [Gesture::Leave]);
    assert!(press_key(&mut b, Keysym::Return).is_none(), "a button that let go took Enter");
    let mut b = held_button(log.clone());
    press_key(&mut b, Keysym::Menu);
    assert_eq!(log.borrow().last(), Some(&Gesture::Menu { by_key: true }));
    let mut b = held_button(log.clone());
    assert!(b.intercept(&typed(Keysym::F10, true, false), true).is_some());
    assert!(b.intercept(&Input::PointerOut, true).is_none());
    b.set_held(false);
    assert!(b.intercept(&typed(Keysym::Escape, false, false), true).is_none());
}

fn assert_near(at: (f64, f64), want: (f64, f64)) {
    assert!((at.0 - want.0).abs() < 0.01 && (at.1 - want.1).abs() < 0.01, "{at:?} is not {want:?}");
}

#[test]
fn the_arrow_keys_move_the_button_a_step_on_the_screen_and_its_place_is_kept_once() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut b = held_button(log.clone());
    let start = b.at();
    assert_eq!(b.take_moved(), None, "a button that was not moved had a place to keep");
    press_key(&mut b, Keysym::Up);
    assert_near(b.at(), (start.0, start.1 - float::STEP));
    press_key(&mut b, Keysym::Down);
    press_key(&mut b, Keysym::Down);
    assert_near(b.at(), start);
    press_key(&mut b, Keysym::Right);
    assert_near(b.at(), start);
    press_key(&mut b, Keysym::Left);
    assert_near(b.at(), (start.0 - float::STEP, start.1));
    for _ in 0..200 {
        press_key(&mut b, Keysym::Left);
        press_key(&mut b, Keysym::Up);
    }
    assert_near(b.at(), (12.0, 12.0));
    assert!(log.borrow().is_empty(), "a step was kept at once");
    assert_eq!(b.take_moved(), Some((0.0, 0.0)));
    assert_eq!(b.take_moved(), None, "the place was kept twice");
}

#[test]
fn the_menu_has_close_and_settings_after_the_items_and_the_first_line_has_the_keyboard_when_opened_by_a_key() {
    use super::menu::{card, Msg as M};
    use crate::toolkit::theme::Theme;
    use crate::toolkit::ui::Ui;
    let items: Vec<crate::plugins::MenuItem> = ["Teach a word", "Pause"].into_iter()
        .map(|l| crate::plugins::MenuItem { id: l.to_lowercase().replace(' ', "-"), label: l.into(), run: vec!["bin/x".into()], ask: Vec::new() }).collect();
    let now = crate::common::test_clock::origin();
    let go = |items: &[crate::plugins::MenuItem], keys: &[Keysym]| {
        let mut ui = Ui::new(card(items, 1, true), Theme::new(false, ""));
        ui.lay_at(288, 300);
        keys.iter().flat_map(|k| ui.input(&typed(*k, false, false), now).messages).collect::<Vec<M>>()
    };
    assert_eq!(go(&items, &[Keysym::Return]), [M::Item("teach-a-word".into())], "the first line did not have the keyboard");
    assert_eq!(go(&items, &[Keysym::Tab, Keysym::Tab, Keysym::Return]), [M::Hide], "Close is not the line after the items");
    assert_eq!(go(&items, &[Keysym::Tab, Keysym::Tab, Keysym::Tab, Keysym::space]), [M::Settings]);
    assert_eq!(go(&[], &[Keysym::Return]), [M::Hide], "with no items Close is first");
    let mut ui = Ui::new(card(&items, 0, true), Theme::new(false, ""));
    ui.lay_at(288, 300);
    assert!(ui.input(&typed(Keysym::Return, false, false), now).messages.is_empty(), "a menu opened by the pointer took the keyboard");
}

fn typing_turn(f: &mut Floats, id: &str, t0: Instant) -> Conn {
    let c = connected(f, id, t0);
    f.press(id, true, t0);
    c
}

#[test]
fn clip_copies_the_whole_once_and_part_only_holds() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let c = typing_turn(&mut f, "org.example.a", t0);
    let gap = float::TYPE_GAP;
    assert_eq!(sent(&says(&mut f, c, "PART\nA long ", t0, true)), [(c, "OK".into())], "a piece was not held");
    assert_eq!(says(&mut f, c, "PART\ndictation ", t0 + gap, true), [Effect::Send(c, "OK".into())]);
    let fx = says(&mut f, c, "CLIP\nin pieces.", t0 + gap * 2, true);
    assert_eq!(fx, [Effect::Copy(c, "A long dictation in pieces.".into())], "the pieces were not joined in order, or were copied early");
    let mut out = Fake::default();
    f.apply(fx, t0, &mut out);
    assert_eq!(out.log, ["copy A long dictation in pieces.", "send 1 OK"]);
    let mut out = Fake { no_clipboard: true, ..Fake::default() };
    f.apply(vec![Effect::Copy(c, "x".into())], t0, &mut out);
    assert_eq!(out.log, ["copy x", "send 1 ERR\tnot_now"], "a copy that failed was said to be done");
    f.press("org.example.a", true, t0 + gap * 3);
    says(&mut f, c, "PART\nold ", t0 + gap * 4, true);
    f.press("org.example.a", true, t0 + gap * 5);
    assert_eq!(says(&mut f, c, "CLIP\nnew", t0 + gap * 6, true), [Effect::Copy(c, "new".into())], "a new press kept what was held");
}

#[test]
fn clip_is_refused_outside_a_turn_without_the_permission_too_soon_and_over_the_turn() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let c = connected(&mut f, "org.example.a", t0);
    for head in ["PART", "CLIP"] {
        assert_eq!(sent(&says(&mut f, c, &format!("{head}\nx"), t0, true)), [(c, "ERR\tnot_now".into())], "{head} outside a turn");
    }
    f.press("org.example.a", false, t0);
    assert_eq!(sent(&says(&mut f, c, "CLIP\nx", t0, true)), [(c, "ERR\tnot_now".into())], "a made-up press began a turn");
    f.press("org.example.a", true, t0);
    assert_eq!(sent(&says(&mut f, c, "CLIP\nx", t0, false)), [(c, "ERR\tnot_allowed".into())]);
    assert!(matches!(says(&mut f, c, "CLIP\nx", t0, true).as_slice(), [Effect::Copy(..)]), "a refusal for the permission used up the gap");
    assert_eq!(sent(&says(&mut f, c, "PART\nx", t0 + float::TYPE_GAP / 2, true)), [(c, "ERR\tslow_down".into())]);
    let never = |_: &str| -> bool { panic!("the record was read with no turn open") };
    let other = connected(&mut f, "org.example.b", t0);
    assert_eq!(f.packet(other, b"CLIP\nx", t0, never), [Effect::Send(other, "ERR\tnot_now".into())]);
    let (mut now, big) = (t0, format!("PART\n{}", "a".repeat(float::TYPE_MAX)));
    let mut last = Vec::new();
    for _ in 0..=float::TURN_BYTES / float::TYPE_MAX {
        now += float::TYPE_GAP;
        last = says(&mut f, c, &big, now, true);
    }
    assert_eq!(sent(&last), [(c, "ERR\ttoo_much".into())]);
    for bad in ["CLIP\n", "CLIP\nhid\u{202e}den", "PART\na\tb", &format!("CLIP\n{}", "a".repeat(float::TYPE_MAX + 1))] {
        let mut f = Floats::default();
        let c = typing_turn(&mut f, "org.example.a", t0);
        assert_eq!(sent(&says(&mut f, c, bad, t0, true)), [(c, "ERR\tbad_request".into())], "{bad:?}");
    }
}

#[test]
fn clip_works_when_typing_is_refused_or_has_no_way() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let c = typing_turn(&mut f, "org.example.a", t0);
    let mut out = Fake { missing: true, ..Fake::default() };
    let fx = says(&mut f, c, "CLIP\nhello", t0, true);
    f.apply(fx, t0, &mut out);
    let fx = says(&mut f, c, "TYPE\nhello", t0, true);
    assert_eq!(fx, [Effect::Ask("hello".into())], "copying and typing shared one gap");
    f.apply(fx, t0, &mut out);
    assert_eq!(out.log, ["copy hello", "send 1 OK", "ask hello", "send 1 ERR\tneeds_login"]);
    assert_eq!(sent(&says(&mut f, c, "TYPE\nx", t0 + float::TYPE_GAP * 2, false)), [(c, "ERR\tnot_allowed".into())]);
    assert!(matches!(says(&mut f, c, "CLIP\nx", t0 + float::TYPE_GAP * 3, true).as_slice(), [Effect::Copy(..)]), "a refused TYPE stopped CLIP");
}

#[test]
fn only_a_plugin_that_has_a_connection_has_a_tray_icon() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    assert!(f.connected().is_empty());
    let (a, b) = (connected(&mut f, "org.example.b", t0), connected(&mut f, "org.example.a", t0));
    let a2 = connected(&mut f, "org.example.a", t0);
    assert_eq!(f.connected(), ["org.example.a", "org.example.b"]);
    f.closed(a, t0);
    assert_eq!(f.connected(), ["org.example.a"], "the icon of a plugin with no connection stayed");
    f.closed(b, t0);
    f.closed(a2, t0);
    assert!(f.connected().is_empty());
    let c = connected(&mut f, "org.example.c", t0 + float::SHOW_GAP);
    f.remove_plugin("org.example.c", t0);
    assert!(f.connected().is_empty() && says(&mut f, c, STATE, t0, true).is_empty());
}

#[test]
fn a_closed_button_is_kept_in_a_file_that_is_read_as_hostile() {
    let dir = scratch("closed");
    let file = dir.join("trindle/float-closed");
    assert!(!closed::is_in(&file, "org.example.a"));
    closed::keep_in(&file, "org.example.a", true).unwrap();
    closed::keep_in(&file, "org.example.b", true).unwrap();
    assert!(closed::is_in(&file, "org.example.a") && closed::is_in(&file, "org.example.b"));
    closed::keep_in(&file, "org.example.a", false).unwrap();
    assert!(!closed::is_in(&file, "org.example.a") && closed::is_in(&file, "org.example.b"), "showing one button again changed another");
    for (name, bytes) in [("text", vec![0xff, 0xfe, b'\n']), ("long", vec![b'a'; 16 * 1024 + 1])] {
        std::fs::write(&file, &bytes).unwrap();
        assert!(closed::keep_in(&file, "org.example.a", true).is_err(), "{name}: written over");
        assert_eq!(std::fs::read(&file).unwrap(), bytes, "{name}");
        assert!(!closed::is_in(&file, "org.example.a"), "{name}");
    }
    std::fs::remove_file(&file).unwrap();
    std::fs::write(dir.join("real"), "org.example.a\n").unwrap();
    std::os::unix::fs::symlink(dir.join("real"), &file).unwrap();
    assert!(!closed::is_in(&file, "org.example.a"), "a link was followed");
    assert!(closed::keep_in(&file, "org.example.b", true).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

fn asking_item() -> crate::plugins::MenuItem {
    crate::plugins::MenuItem { id: "teach".into(), label: "Teach a word".into(), run: vec!["bin/go".into(), "teach".into()],
        ask: vec![("heard".into(), "Heard as".into()), ("say".into(), "Should be".into())] }
}

#[test]
fn the_window_that_asks_runs_the_line_only_when_every_box_holds_something() {
    use super::ask::{test_form, title_of, Msg as A};
    let mut form = test_form("org.example.Talk", &asking_item());
    assert!(!form.ready() && form.command().is_none());
    form.update(A::Typed(0, "  hello \n there\u{202e}".into()));
    assert!(form.command().is_none(), "one box was empty");
    form.update(A::Typed(1, "\u{7}\n".into()));
    assert!(!form.ready(), "a box with only hidden marks counted as holding something");
    form.update(A::Typed(1, "; rm -rf ~".into()));
    form.update(A::Typed(9, "no such box".into()));
    let argv: Vec<&str> = ["trindle-plugin", "run", "org.example.Talk", "menu", "teach", "hello there", "; rm -rf ~"].into();
    assert_eq!(form.command().as_deref(), Some(argv.iter().map(|s| s.to_string()).collect::<Vec<_>>().as_slice()));
    form.update(A::Typed(0, "x".repeat(1000)));
    assert_eq!(form.command().unwrap()[5].chars().count(), crate::plugins::ANSWER_MAX, "an answer was not cut");
    assert_eq!(title_of("Talk", "Teach a word"), "Talk: Teach a word");
}

#[test]
fn the_window_that_asks_draws_only_pairs_the_table_holds() {
    use super::ask::{test_form, Msg as A};
    use crate::toolkit::theme::{drawn, Theme};
    drawn::none(drawn::in_every_look("the window that asks for words", 3, || {
        let mut form = test_form("org.example.Talk", &asking_item());
        drawn::window("empty", form.view(), Theme::chosen(), (400, 260), true);
        form.update(A::Typed(0, "hello".into()));
        form.update(A::Typed(1, "Hello".into()));
        drawn::window("ready", form.view(), Theme::chosen(), (400, 260), true);
    }));
}

#[test]
fn the_plugins_icon_takes_the_middle_of_the_bubble() {
    assert_eq!(button::icon_square((24.0, 24.0), 20.0), (12, 12, 24));
    assert_eq!(button::icon_square((10.0, 10.0), 0.0), (10, 10, 1), "a disc with no size still gets a one-point icon");
}

fn pressed(f: &mut Floats, id: &str, now: Instant) {
    let fx = f.press(id, true, now);
    f.apply(fx, now, &mut Fake::default());
}

#[test]
fn selection_is_refused_outside_a_turn_and_in_another_plugins_turn() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let (a, b) = (connected(&mut f, "org.example.a", t0), connected(&mut f, "org.example.b", t0));
    assert_eq!(sent(&says(&mut f, a, "SELECTION", t0, true)), [(a, "ERR\tnot_now".to_string())], "no press yet");
    let press = t0 + float::SELECTION_WITHIN;
    pressed(&mut f, "org.example.a", press);
    let later = press + float::SELECTION_WITHIN / 2;
    assert_eq!(sent(&says(&mut f, b, "SELECTION", later, true)), [(b, "ERR\tnot_now".to_string())], "a press of another plugin's button began a turn");
    assert_eq!(says(&mut f, a, "SELECTION", later, true), [Effect::Selection(a, "org.example.a".into())]);
    assert_eq!(sent(&says(&mut f, a, "SELECTION", later, true)), [(a, "ERR\tnot_now".to_string())], "a second read on one press");
    let next = later + float::TURN;
    pressed(&mut f, "org.example.a", next);
    let late = next + float::SELECTION_WITHIN + std::time::Duration::from_millis(1);
    assert_eq!(sent(&says(&mut f, a, "SELECTION", late, true)), [(a, "ERR\tnot_now".to_string())], "a read came long after its press");
    pressed(&mut f, "org.example.a", late);
    assert_eq!(says(&mut f, a, "SELECTION", late, true), [Effect::Selection(a, "org.example.a".into())], "a new press allowed no read");
}

#[test]
fn a_shortcut_begins_the_same_turn_as_a_press_but_sends_no_press() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let a = connected(&mut f, "org.example.a", t0);
    f.shortcut("org.example.a", t0);
    assert_eq!(says(&mut f, a, "SELECTION", t0 + float::SELECTION_WITHIN, true), [Effect::Selection(a, "org.example.a".into())]);
    assert!(matches!(says(&mut f, a, "CLIP\nwords", t0 + float::SELECTION_WITHIN, true).as_slice(), [Effect::Copy(..)]), "a shortcut turn did not allow CLIP");
    f.shortcut("org.example.nobody", t0);
}

#[test]
fn selection_without_the_permission_is_not_allowed_and_nothing_is_read() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let a = connected(&mut f, "org.example.a", t0);
    pressed(&mut f, "org.example.a", t0);
    let fx = says(&mut f, a, "SELECTION", t0 + float::SELECTION_WITHIN, true);
    let mut out = Fake::default();
    f.apply(fx, t0, &mut out);
    assert_eq!(out.log, [format!("selection {a} org.example.a"), format!("send {a} ERR\tnot_allowed")]);
}

#[test]
fn the_selection_is_answered_in_pieces_and_a_gone_connection_is_not_answered() {
    let t0 = crate::common::test_clock::origin();
    let mut f = Floats::default();
    let a = connected(&mut f, "org.example.a", t0);
    let text = "東é".repeat(1500);
    let got: Vec<String> = sent(&f.selected(a, Some(&text))).into_iter().map(|(_, t)| t).collect();
    assert!(got.len() > 1 && got.iter().all(|p| p.len() <= float::PACKET_MAX), "{}", got.len());
    assert_eq!(sent(&f.selected(a, Some(""))), [(a, "OK\n".to_string())], "nothing highlighted is an empty OK");
    assert_eq!(sent(&f.selected(a, None)), [(a, "ERR\tnot_now".to_string())]);
    let fx = f.closed(a, t0);
    f.apply(fx, t0, &mut Fake::default());
    assert!(f.selected(a, Some("late")).is_empty());
}

#[test]
#[ignore]
fn shoot_menu_places() {
    use crate::toolkit::theme::Theme;
    use crate::toolkit::ui::Ui;
    let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/menu-pics".into()));
    std::fs::create_dir_all(&out).unwrap();
    let items = vec![crate::plugins::MenuItem { id: "add".into(), label: "Add".into(), run: vec!["bin/x".into()], ask: Vec::new() }];
    let across = super::menu::width(&items, true);
    let tall = super::menu::height(&items, true, across);
    let screen = (640.0, 400.0);
    let (r, b) = (screen.0 - SIDE - 12.0, screen.1 - SIDE - 12.0);
    for (name, at) in [("middle", (300.0, 170.0)), ("right-edge", (r, 170.0)), ("bottom-right", (r, b)), ("top-left", (12.0, 12.0)),
                       ("bottom-left", (12.0, b)), ("top-right", (r, 12.0)), ("top-middle", (300.0, 12.0))] {
        let mut pix = tiny_skia::Pixmap::new(screen.0 as u32, screen.1 as u32).unwrap();
        pix.fill(Theme::new(true, "").bg.to_skia());
        let mut paint = tiny_skia::Paint::default();
        paint.set_color_rgba8(251, 199, 17, 255);
        let half = (SIDE / 2.0) as f32;
        let circle = tiny_skia::PathBuilder::from_circle(at.0 as f32 + half, at.1 as f32 + half, half).unwrap();
        pix.fill_path(&circle, &paint, tiny_skia::FillRule::Winding, tiny_skia::Transform::identity(), None);
        let ([top, _, _, left], end) = super::menu::margins(at, SIDE, screen, (across as u32, tall as u32));
        let mut menu = tiny_skia::Pixmap::new(across as u32, tall as u32).unwrap();
        Ui::new(super::menu::toward(super::menu::card(&items, 0, true), end), Theme::new(true, "")).paint(&mut menu.as_mut(), 1.0);
        pix.draw_pixmap(left, top, menu.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
        pix.save_png(out.join(format!("place-{name}.png"))).unwrap();
    }
}
