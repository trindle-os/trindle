//! What counts as the person's own hands, which the compositor alone holds in a session.

use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::wl_registry;
use wayland_client::Proxy;
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle};

pub use trindle_shared::hands_record::{CLICKING_HELPER, CONTROL};
use trindle_shared::hands_record::{CAPTURE, CARRIED, FOLDER};

#[allow(dead_code, non_camel_case_types, unused_unsafe, unused_variables, non_upper_case_globals,
        non_snake_case, unused_imports, missing_docs, clippy::all)]
pub(crate) mod wire {
    use wayland_client;
    use wayland_client::protocol::*;

    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("src/compose/protocols/own_press.xml");
    }
    use self::__interfaces::*;

    wayland_scanner::generate_client_code!("src/compose/protocols/own_press.xml");
}

use wire::trindle_own_press_v1::{Event, TrindleOwnPressV1};

const HOLDS_IT: u32 = 4;
const HANDS_OUT: u32 = 5;
const HANDS_OUT_UNASKED: u32 = 6;
const HANDS_OUT_VOUCHED: u32 = 7;
const ASKS_FIRST: u32 = 8;

#[cfg(test)]
pub(crate) mod stand;

#[derive(Clone, Copy)]
pub enum Asking<'a> {
    Person,
    Program,
    ProgramAtPress(&'a str),
}

#[derive(Default)]
struct Told {
    clicker: Option<Steers>,
    steering: Option<(u32, u32)>,
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Told {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<TrindleOwnPressV1, ()> for Told {
    fn event(told: &mut Self, _: &TrindleOwnPressV1, event: Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            Event::ClickingHelper { on } => told.clicker = Some(said(on)),
            Event::Steering { control, capture, .. } => told.steering = Some((control, capture)),
            _ => {}
        }
    }
}

fn connect() -> Option<Connection> {
    crate::common::handed::connection()
}

pub fn hand_out(conn: &Connection, asking: Asking) -> Option<std::os::fd::OwnedFd> {
    use std::os::fd::AsFd;
    let version = match asking {
        Asking::Person => HANDS_OUT,
        Asking::Program => HANDS_OUT_UNASKED,
        Asking::ProgramAtPress(_) => HANDS_OUT_VOUCHED,
    };
    let (mut queue, own) = bound_at(conn, version..=version)?;
    let (theirs, ours) = std::os::unix::net::UnixStream::pair().ok()?;
    match asking {
        Asking::Person => own.hand_out(ours.as_fd()),
        Asking::Program => own.hand_out_unasked(ours.as_fd()),
        Asking::ProgramAtPress(token) => own.hand_out_vouched(ours.as_fd(), token.into()),
    }
    queue.roundtrip(&mut Told::default()).ok()?;
    own.destroy();
    drop(ours);
    let mut look = libc::pollfd { fd: std::os::fd::AsRawFd::as_raw_fd(&theirs), events: libc::POLLIN, revents: 0 };
    // SAFETY: poll only reads the one entry it is handed and writes its revents; a wait of 0 never blocks.
    let closed = unsafe { libc::poll(&mut look, 1, 0) } != 0 && look.revents & (libc::POLLHUP | libc::POLLERR) != 0;
    (!closed).then(|| theirs.into())
}

fn bound_at(conn: &Connection, versions: std::ops::RangeInclusive<u32>) -> Option<(EventQueue<Told>, TrindleOwnPressV1)> {
    let (globals, queue) = registry_queue_init::<Told>(conn).ok()?;
    let own = globals.bind::<TrindleOwnPressV1, _, _>(&queue.handle(), versions, ()).ok()?;
    Some((queue, own))
}

fn bound(conn: &Connection) -> Option<(EventQueue<Told>, TrindleOwnPressV1, Told)> {
    let (mut queue, own) = bound_at(conn, HOLDS_IT..=ASKS_FIRST)?;
    let mut told = Told::default();
    queue.roundtrip(&mut told).ok()?;
    Some((queue, own, told))
}

pub fn clicker_on() -> Option<bool> {
    #[cfg(test)]
    if let Some(on) = stand::clicker_on() {
        return Some(on);
    }
    let conn = connect()?;
    let (_, own, told) = bound(&conn)?;
    own.destroy();
    told.clicker.map(|c| c == Steers::Yes)
}

pub fn clicker_asks_first() -> std::io::Result<bool> {
    #[cfg(test)]
    if let Some(version) = stand::version() {
        return Ok(version >= ASKS_FIRST);
    }
    let conn = connect().ok_or_else(failed)?;
    let (_, own, _) = bound(&conn).ok_or_else(failed)?;
    let first = own.version() >= ASKS_FIRST;
    own.destroy();
    Ok(first)
}

fn failed() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::NotConnected, "the compositor did not answer")
}

fn asked(ask: impl FnOnce(&TrindleOwnPressV1)) -> std::io::Result<Told> {
    let conn = connect().ok_or_else(failed)?;
    let (mut queue, own, mut told) = bound(&conn).ok_or_else(failed)?;
    told.clicker = None;
    ask(&own);
    queue.roundtrip(&mut told).map_err(|_| failed())?;
    own.destroy();
    Ok(told)
}

pub fn ask_clicker(serial: u32, on: bool) -> std::io::Result<Steers> {
    #[cfg(test)]
    if let Some(now) = stand::ask_clicker(serial, on) {
        return Ok(now);
    }
    asked(|own| own.switch_clicking_helper(serial, u32::from(on)))?.clicker.ok_or_else(failed)
}

pub fn drop_clicker_wait() -> std::io::Result<()> {
    #[cfg(test)]
    if stand::drop_clicker_wait() {
        return Ok(());
    }
    asked(|own| {
        if own.version() >= ASKS_FIRST {
            own.drop_clicking_wait();
        }
    })
    .map(drop)
}

fn said(value: u32) -> Steers {
    match value {
        0 => Steers::No,
        1 => Steers::Yes,
        _ => Steers::Waiting,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Steers {
    No,
    Yes,
    Waiting,
}

pub fn ask_steering(serial: u32, id: &str, whats: &[&str], on: bool) -> std::io::Result<(Steers, Steers)> {
    #[cfg(test)]
    if let Some(now) = stand::ask_steering(serial, id, whats, on) {
        return Ok(now);
    }
    let to = |what: &str| if whats.contains(&what) { u32::from(on) } else { 2 };
    let told = asked(|own| own.allow_steering(serial, id.into(), to(CONTROL), to(CAPTURE)))?.steering.ok_or_else(failed)?;
    Ok((said(told.0), said(told.1)))
}

pub fn carry_pending() -> bool {
    // SAFETY: getuid only reads this program's own user number.
    let me = unsafe { libc::getuid() };
    trindle_shared::hands_record::carry_pending(std::path::Path::new(CARRIED), me, 0)
}

pub fn clicker_off() -> Result<(), String> {
    // SAFETY: getuid only reads this program's own user number.
    let me = unsafe { libc::getuid() };
    let mark = trindle_shared::hands_record::carry_mark(std::path::Path::new(CARRIED), me);
    let gone = match std::fs::remove_file(&mark) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {e}", mark.display())),
        _ => Ok(()),
    };
    let now = ask_clicker(0, false).and_then(|now| if now == Steers::Yes { Err(failed()) } else { Ok(()) }).map_err(|e| e.to_string());
    let record = trindle_shared::hands_record::read_kept(&trindle_shared::hands_record::path_in(std::path::Path::new(FOLDER), me), 0);
    let kept = if record.clicker { super::permissions::admin(&keep_words(CLICKING_HELPER, None, false)) } else { Ok(()) };
    gone.and(now).and(kept)
}

pub fn clicker_keep() -> Result<(), String> {
    super::permissions::admin(&keep_words(CLICKING_HELPER, None, true))?;
    match ask_clicker(0, true) {
        Ok(Steers::Yes) => Ok(()),
        Ok(_) => Err(failed().to_string()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn keep_words<'a>(what: &'a str, id: Option<&'a str>, on: bool) -> Vec<&'a str> {
    let mut words = vec![if on { "hands-keep" } else { "hands-drop" }, what];
    words.extend(id);
    words
}
