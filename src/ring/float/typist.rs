//! The way words reach the compositor to be typed.

use std::cell::{Cell, RefCell};
use std::os::fd::{AsRawFd, RawFd};

use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::wl_registry;
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle};

use crate::common::wire::typing::trindle_type_v1::{self, TrindleTypeV1};

#[derive(Default)]
struct Heard {
    answers: Vec<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoTypist {
    Missing,
    Failed,
}

pub struct Typist {
    conn: Connection,
    queue: RefCell<EventQueue<Heard>>,
    heard: RefCell<Heard>,
    object: TrindleTypeV1,
    gone: Cell<bool>,
}

impl Typist {
    pub fn connect() -> Result<Typist, NoTypist> {
        let conn = Connection::connect_to_env().map_err(|_| NoTypist::Failed)?;
        let (globals, mut queue) = registry_queue_init::<Heard>(&conn).map_err(|_| NoTypist::Failed)?;
        let object: TrindleTypeV1 = globals.bind(&queue.handle(), 1..=1, ()).map_err(|_| NoTypist::Missing)?;
        let mut heard = Heard::default();
        queue.roundtrip(&mut heard).map_err(|_| NoTypist::Failed)?;
        Ok(Typist { conn, queue: RefCell::new(queue), heard: RefCell::new(heard), object, gone: Cell::new(false) })
    }

    pub fn fd(&self) -> RawFd {
        self.conn.backend().poll_fd().as_raw_fd()
    }

    pub fn words(&self, words: &str) -> bool {
        if self.gone.get() {
            return false;
        }
        self.object.words(words.to_string());
        let sent = self.conn.flush().is_ok();
        self.gone.set(!sent);
        sent
    }

    pub fn hear(&self, hung_up: bool) -> (bool, Vec<bool>) {
        if hung_up {
            self.gone.set(true);
        }
        if let Some(guard) = self.conn.prepare_read() {
            if matches!(guard.read(), Err(wayland_client::backend::WaylandError::Io(e)) if e.kind() != std::io::ErrorKind::WouldBlock) {
                self.gone.set(true);
            }
        }
        let mut heard = self.heard.borrow_mut();
        if self.queue.borrow_mut().dispatch_pending(&mut heard).is_err() {
            self.gone.set(true);
        }
        (!self.gone.get(), std::mem::take(&mut heard.answers))
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Heard {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<TrindleTypeV1, ()> for Heard {
    fn event(state: &mut Self, _: &TrindleTypeV1, event: trindle_type_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            trindle_type_v1::Event::Typed => state.answers.push(true),
            trindle_type_v1::Event::Refused => state.answers.push(false),
        }
    }
}
