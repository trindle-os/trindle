//! The code a keyboard types to pair, shown by root on the person's own screen.

use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use crate::common::{over_screen, screen, widest};
use crate::toolkit::event::Loop;
use crate::toolkit::t;
use crate::toolkit::theme;
use crate::toolkit::ui::{App, Shown};
use crate::toolkit::widget::{column, heading, label, Node};
use crate::toolkit::window::{Edges, Keys, Kind, Layer, Panel};

use super::agent::Show;

const COMPOSITOR: &str = "/usr/lib/trindle/bin/trindle-compose";
const SESSION: &str = "/usr/lib/trindle/bin/trindle";
const MOST_SOCKETS: usize = 32;
const READY: Duration = Duration::from_secs(5);
const NAME: &str = "trindle-pairing-code";

pub(super) struct Places {
    pub seat: PathBuf,
    pub sessions: PathBuf,
    pub proc: PathBuf,
    pub run: PathBuf,
}

impl Places {
    fn system() -> Places {
        Places { seat: "/run/systemd/seats/seat0".into(), sessions: "/run/systemd/sessions".into(), proc: "/proc".into(), run: "/run/user".into() }
    }
}

pub(super) fn compositor(uid: u32, at: &Places) -> Option<UnixStream> {
    let leader = leader(uid, at)?;
    let sockets = std::fs::read_dir(at.run.join(uid.to_string())).ok()?;
    sockets.flatten().take(MOST_SOCKETS)
        .filter(|e| e.file_name().to_str().is_some_and(|n| n.starts_with("wayland-") && !n.ends_with(".lock")))
        .filter_map(|e| reach(&e.path(), uid))
        .find(|s| peer(s).is_some_and(|(pid, owner)| owner == uid && started_by(&at.proc, pid, leader)))
}

pub(super) fn reach(path: &Path, uid: u32) -> Option<UnixStream> {
    use std::os::fd::{FromRawFd, OwnedFd};
    use std::os::unix::fs::{FileTypeExt, MetadataExt, OpenOptionsExt};
    let held = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_PATH | libc::O_NOFOLLOW | libc::O_CLOEXEC).open(path).ok()?;
    let meta = held.metadata().ok()?;
    if !meta.file_type().is_socket() || meta.uid() != uid {
        return None;
    }
    let name = format!("/proc/self/fd/{}", held.as_raw_fd());
    // SAFETY: a new socket, owned at once.
    let fd = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC, 0) };
    if fd < 0 {
        return None;
    }
    // SAFETY: fd was just made and nothing else holds it.
    let socket = unsafe { OwnedFd::from_raw_fd(fd) };
    // SAFETY: an all-zero sockaddr_un is a valid value to be filled in.
    let mut addr: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    addr.sun_family = libc::AF_UNIX as libc::sa_family_t;
    for (to, from) in addr.sun_path.iter_mut().zip(name.as_bytes()) {
        *to = *from as libc::c_char;
    }
    // SAFETY: addr is a filled sockaddr_un of the size given, live for the call.
    let r = unsafe { libc::connect(socket.as_raw_fd(), (&addr as *const libc::sockaddr_un).cast(), std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t) };
    if r != 0 {
        return None;
    }
    let stream = UnixStream::from(socket);
    stream.set_nonblocking(false).ok()?;
    Some(stream)
}

fn leader(uid: u32, at: &Places) -> Option<u32> {
    let seat = std::fs::read_to_string(&at.seat).ok()?;
    let field = |text: &str, key: &str| text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('=')).map(str::to_string);
    let session = field(&seat, "ACTIVE")?;
    if field(&seat, "ACTIVE_UID")?.parse::<u32>().ok()? != uid || session.is_empty() || !session.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    let text = std::fs::read_to_string(at.sessions.join(&session)).ok()?;
    let fits = field(&text, "UID")?.parse::<u32>().ok()? == uid && field(&text, "TYPE")?.as_str() == "wayland" && field(&text, "ACTIVE")?.as_str() == "1";
    fits.then(|| field(&text, "LEADER")?.parse().ok()).flatten()
}

fn started_by(proc: &Path, pid: u32, leader: u32) -> bool {
    let exe = |pid: u32| std::fs::read_link(proc.join(pid.to_string()).join("exe")).ok();
    let parent = |pid: u32| -> Option<u32> {
        let stat = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
        stat[stat.rfind(')')? + 1..].split_whitespace().nth(1)?.parse().ok()
    };
    exe(pid).is_some_and(|e| e == Path::new(COMPOSITOR))
        && parent(pid).is_some_and(|session| exe(session).is_some_and(|e| e == Path::new(SESSION)) && parent(session) == Some(leader))
}

fn peer(socket: &UnixStream) -> Option<(u32, u32)> {
    let mut cred = libc::ucred { pid: 0, uid: u32::MAX, gid: u32::MAX };
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: the socket is open for the call, and cred and len are valid for writing, len holding cred's size.
    let r = unsafe { libc::getsockopt(socket.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, (&mut cred as *mut libc::ucred).cast(), &mut len) };
    (r == 0 && cred.pid > 0).then_some((cred.pid as u32, cred.uid))
}

type Post = crate::toolkit::event::Post<Option<(String, mpsc::Sender<bool>)>>;

pub(super) struct Overlay {
    post: Post,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Overlay {
    pub(super) fn for_person(uid: u32) -> Option<Overlay> {
        let stream = compositor(uid, &Places::system())?;
        let (ready, heard) = mpsc::channel();
        let thread = std::thread::spawn(move || drawn(stream, ready));
        match heard.recv_timeout(READY) {
            Ok(post) => Some(Overlay { post, thread: Some(thread) }),
            Err(_) => None,
        }
    }
}

impl Show for Overlay {
    fn show(&mut self, code: &str) -> bool {
        let (said, heard) = mpsc::channel();
        self.post.send(Some((code.to_string(), said))) && heard.recv_timeout(READY).unwrap_or(false)
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.post.send(None);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn drawn(stream: UnixStream, ready: mpsc::Sender<Post>) {
    let lp = Loop::new();
    let Ok(conn) = wayland_client::Connection::from_socket(stream) else { return };
    let quit = lp.clone();
    let Some(display) = screen::connect_on(conn, &lp, move || quit.quit()) else { return };
    let (l, shown) = (lp.clone(), std::cell::RefCell::new(None::<Shown<Code>>));
    let post = lp.post(move |asked: Option<(String, mpsc::Sender<bool>)>| {
        let Some((code, said)) = asked else { return l.quit() };
        let mut shown = shown.borrow_mut();
        if let Some(s) = &*shown {
            s.change(|c| c.0 = code);
        } else {
            *shown = over_screen::open(&l, &display, Kind::Panel(panel()), wide(&code), Code(code));
        }
        let _ = said.send(shown.is_some());
    });
    if ready.send(post).is_ok() {
        lp.run();
    }
}

fn panel() -> Panel {
    Panel { layer: Layer::Overlay, edges: Edges::NONE, keep: -1, margins: [0; 4], keys: Keys::Never, name: NAME.into(), screen: None }
}

pub(super) fn wide(code: &str) -> u32 {
    (widest::words(t!("polkit-pair-code")).max(widest::heading(code)) + 1.0 + 2.0 * theme::sheet().card_padding).ceil() as u32
}

pub(super) struct Code(pub(super) String);

impl App for Code {
    type Msg = ();

    fn update(&mut self, _: ()) {}

    fn view(&self) -> Node<()> {
        let gap = theme::sheet().gap;
        over_screen::framed(column(vec![heading(self.0.clone()), label(t!("polkit-pair-code"))]).gap(gap))
    }
}
