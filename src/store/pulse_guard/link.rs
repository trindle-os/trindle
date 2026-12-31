//! One program's connection through a guard that may be asked.

use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use super::gate::Gate;
use super::record::{self, put_u32};
use super::{COMMAND, CREATE_RECORD_STREAM, ERROR, NOT_ALLOWED, TAG_U32, command_of, frame, refusal, u32_at};
use crate::common::places::spawn_within;

const REPLY: u32 = 2;
const CREATE_PLAYBACK_STREAM: u32 = 3;
const PLAY_SAMPLE: u32 = 18;
const ALSO_HEARD: [u32; 3] = [15, 37, 69];
const MOST_ASKED: usize = 256;
pub(super) const OWN_TAGS: u32 = 0xf000_0000;
pub(super) const HELD: usize = 8;
const LARGEST_HELD: usize = 64 << 10;
const WATCH: Duration = Duration::from_millis(100);
const STOPS: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Way {
    Record,
    Play,
}

impl Way {
    fn commands(self) -> (u32, u32) {
        match self {
            Way::Record => (6, 65),
            Way::Play => (4, 64),
        }
    }
}

#[derive(Default)]
struct Books {
    asked: HashMap<u32, (Way, u32)>,
    stops: HashSet<u32>,
    live: HashSet<(Way, u32)>,
    sampled: bool,
    watched: bool,
}

impl Books {
    fn runs(&self, way: Way) -> bool {
        self.live.iter().any(|(w, _)| *w == way) || self.unstoppable(way)
    }

    fn unstoppable(&self, way: Way) -> bool {
        self.asked.values().any(|(w, _)| *w == way) || way == Way::Play && self.sampled
    }
}

pub(super) struct Link {
    gate: Arc<Gate>,
    real: PathBuf,
    held: Arc<AtomicUsize>,
    server: UnixStream,
    client: UnixStream,
    sending: Mutex<()>,
    telling: Mutex<()>,
    notices: Arc<AtomicUsize>,
    books: Mutex<Books>,
    version: AtomicU32,
    next: AtomicU32,
    pub(super) gone: AtomicBool,
}

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Link {
    pub(super) fn new(gate: Arc<Gate>, real: PathBuf, held: Arc<AtomicUsize>, server: UnixStream,
                      client: UnixStream) -> Arc<Link> {
        Arc::new(Link { gate, real, held, server, client, sending: Mutex::default(), telling: Mutex::default(),
                        notices: Arc::default(), books: Mutex::default(),
                        version: AtomicU32::new(0), next: AtomicU32::new(OWN_TAGS), gone: AtomicBool::new(false) })
    }

    pub(super) fn close(&self) {
        self.gone.store(true, Ordering::Release);
        self.gate.wake();
    }

    fn end(&self) {
        self.close();
        let _ = self.server.shutdown(Shutdown::Both);
        self.hang_up();
    }

    pub(super) fn hang_up(&self) {
        let _ = self.client.shutdown(Shutdown::Both);
    }

    fn own_tag(&self) -> u32 {
        OWN_TAGS | self.next.fetch_add(1, Ordering::Relaxed)
    }

    fn to_server(&self, head: &[u8], body: &[u8]) -> bool {
        let _one = locked(&self.sending);
        (&self.server).write_all(head).and_then(|_| (&self.server).write_all(body)).is_ok()
    }

    pub(super) fn to_client(&self, head: &[u8], body: &[u8]) -> bool {
        let _one = locked(&self.telling);
        (&self.client).write_all(head).and_then(|_| (&self.client).write_all(body)).is_ok()
    }

    pub(super) fn records_on(&self, channel: u32) -> bool {
        locked(&self.books).live.contains(&(Way::Record, channel))
    }

    fn may(&self, way: Way) -> bool {
        match way {
            Way::Record => self.gate.still_allowed(),
            Way::Play => (self.gate.mic.plays)(),
        }
    }

    pub(super) fn from_client(self: &Arc<Self>, head: &[u8; 20], mut body: Vec<u8>) -> bool {
        if u32_at(head, 4) != Some(COMMAND) {
            return self.to_server(head, &body);
        }
        let Some((cmd, tag)) = command_of(&body) else { return self.to_server(head, &body) };
        if tag >= OWN_TAGS && tag != u32::MAX {
            return false;
        }
        if cmd == CREATE_RECORD_STREAM {
            return self.hold(tag, body);
        }
        let makes_sound = [CREATE_PLAYBACK_STREAM, PLAY_SAMPLE].contains(&cmd) || ALSO_HEARD.contains(&cmd);
        if makes_sound && !self.may(Way::Play) {
            return self.to_client(&refusal(tag), &[]);
        }
        if let Err(tag) = super::judge(&mut body) {
            return self.to_client(&refusal(tag), &[]);
        }
        if let Some(version) = record::version_of(&body, cmd) {
            self.version.store(version, Ordering::Release);
        }
        match record::cleaned(&body, cmd, self.version.load(Ordering::Acquire), &self.gate.mic.name) {
            Some(Some(clean)) if cmd == CREATE_PLAYBACK_STREAM => self.play(tag, clean),
            Some(Some(clean)) if cmd == PLAY_SAMPLE => {
                locked(&self.books).sampled = true;
                self.watched_send(&clean)
            }
            Some(Some(clean)) => self.to_server_command(&clean),
            Some(None) => self.to_client(&refusal(tag), &[]),
            None => self.to_server(head, &body),
        }
    }

    fn to_server_command(&self, payload: &[u8]) -> bool {
        self.to_server(&frame(COMMAND, payload), &[])
    }

    fn play(self: &Arc<Self>, tag: u32, mut request: Vec<u8>) -> bool {
        let own = self.own_tag();
        request[6..10].copy_from_slice(&own.to_be_bytes());
        self.ask(own, Way::Play, tag) && self.watched_send(&request)
    }

    fn ask(&self, own: u32, way: Way, theirs: u32) -> bool {
        let asked = &mut locked(&self.books).asked;
        asked.len() < MOST_ASKED && asked.insert(own, (way, theirs)).is_none()
    }

    fn watched_send(self: &Arc<Self>, request: &[u8]) -> bool {
        if !self.watching() {
            self.end();
            return false;
        }
        self.to_server_command(request)
    }

    fn hold(self: &Arc<Self>, tag: u32, body: Vec<u8>) -> bool {
        let request = record::parse(&body, self.version.load(Ordering::Acquire), &self.gate.mic.name).filter(|_| body.len() <= LARGEST_HELD);
        let held = request.is_some_and(|request| {
            let link = self.clone();
            spawn_within(self.held.clone(), HELD, move || link.decide(tag, request))
        });
        held || self.to_client(&refusal(tag), &[])
    }

    fn decide(self: &Arc<Self>, tag: u32, request: record::Request) {
        let source = self.gate.permit(&self.gone).then(|| record::microphone(&self.real, &request.from)).flatten();
        if self.gone.load(Ordering::Acquire) {
            return;
        }
        let Some(source) = source else {
            self.to_client(&refusal(tag), &[]);
            return;
        };
        let own = self.own_tag();
        if !self.ask(own, Way::Record, tag) {
            return self.end();
        }
        self.watched_send(&request.build(&source, own));
    }

    fn watching(self: &Arc<Self>) -> bool {
        if std::mem::replace(&mut locked(&self.books).watched, true) {
            return true;
        }
        let link = self.clone();
        (self.gate.mic.thread)(Box::new(move || link.watch()))
    }

    pub(super) fn from_server(self: &Arc<Self>, mut body: Vec<u8>) -> Option<Vec<u8>> {
        let Some((cmd, tag)) = command_of(&body) else { return Some(body) };
        let mut books = locked(&self.books);
        if let Some(way) = [Way::Record, Way::Play].into_iter().find(|w| w.commands().1 == cmd) {
            if let Some(channel) = u32_at(&body, 11) {
                books.live.remove(&(way, channel));
            }
        }
        if cmd != REPLY && cmd != ERROR {
            return Some(body);
        }
        if books.stops.remove(&tag) {
            return None;
        }
        let Some((way, theirs)) = books.asked.remove(&tag) else { return Some(body) };
        body[6..10].copy_from_slice(&theirs.to_be_bytes());
        let Some(channel) = u32_at(&body, 11).filter(|_| cmd == REPLY && body.get(10) == Some(&TAG_U32)) else { return Some(body) };
        books.live.insert((way, channel));
        drop(books);
        if !self.may(way) {
            locked(&self.books).live.remove(&(way, channel));
            self.stop_at_server(way, &[channel]);
            let mut no = record::command(ERROR, theirs);
            put_u32(&mut no, NOT_ALLOWED);
            return Some(no);
        }
        Some(body)
    }

    fn watch(self: &Arc<Self>) {
        while !self.gone.load(Ordering::Acquire) {
            std::thread::sleep(WATCH);
            for way in [Way::Record, Way::Play] {
                let runs = locked(&self.books).runs(way);
                if runs && !self.may(way) {
                    self.stop(way);
                }
            }
        }
    }

    fn stop_at_server(self: &Arc<Self>, way: Way, channels: &[u32]) {
        let (done, wait) = channel::<()>();
        let link = self.clone();
        let limit = move || {
            if wait.recv_timeout(STOPS) == Err(RecvTimeoutError::Timeout) {
                link.end();
            }
        };
        if !crate::common::places::started(limit) {
            return self.end();
        }
        for &channel in channels {
            let own = self.own_tag();
            locked(&self.books).stops.insert(own);
            let mut stop = record::command(way.commands().0, own);
            put_u32(&mut stop, channel);
            self.to_server_command(&stop);
        }
        drop(done);
    }

    fn stop(self: &Arc<Self>, way: Way) {
        let mut books = locked(&self.books);
        if books.unstoppable(way) {
            drop(books);
            return self.end();
        }
        let ended: Vec<u32> = books.live.iter().filter(|(w, _)| *w == way).map(|(_, channel)| *channel).collect();
        books.live.retain(|(w, _)| *w != way);
        drop(books);
        self.stop_at_server(way, &ended);
        let link = self.clone();
        let tell = move || {
            for channel in ended {
                let mut killed = record::command(way.commands().1, u32::MAX);
                put_u32(&mut killed, channel);
                link.to_client(&frame(COMMAND, &killed), &[]);
            }
        };
        if !spawn_within(self.notices.clone(), HELD, tell) {
            self.end();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Mic;
    use super::*;
    use crate::common::test_clock;
    use std::io::Read;
    use std::thread::JoinHandle;

    const PATIENCE: Duration = Duration::from_secs(10);

    fn stuck() -> (Arc<Link>, UnixStream, UnixStream) {
        let (server, far_server) = UnixStream::pair().unwrap();
        let (client, far_client) = UnixStream::pair().unwrap();
        server.set_nonblocking(true).unwrap();
        for size in [4096, 1] {
            while (&server).write(&vec![0; size]).is_ok() {}
        }
        server.set_nonblocking(false).unwrap();
        let gate = Gate::new(Mic::standing("Probe".into(), Box::new(|| false)));
        let link = Link::new(gate, PathBuf::new(), Arc::default(), server, client);
        locked(&link.books).live.extend((0..8).map(|channel| (Way::Record, channel)));
        (link, far_server, far_client)
    }

    fn aside(job: impl FnOnce() + Send + 'static) -> JoinHandle<()> {
        std::thread::spawn(job)
    }

    fn finishes(job: JoinHandle<()>, held_up: &str) {
        assert!(test_clock::until(test_clock::TURNS, || job.is_finished()), "{held_up}");
        job.join().unwrap();
    }

    fn ended(link: &Link, mut far_client: UnixStream) {
        assert!(link.gone.load(Ordering::Acquire), "the connection was not ended");
        far_client.set_read_timeout(Some(PATIENCE)).unwrap();
        assert!(far_client.read_to_end(&mut Vec::new()).is_ok(), "the program's side was left open");
    }

    #[test]
    fn a_stop_the_server_does_not_take_ends_the_connection() {
        let (link, _far_server, far_client) = stuck();
        let stopping = link.clone();
        finishes(aside(move || stopping.stop(Way::Record)), "the stops are still being written");
        ended(&link, far_client);
    }

    #[test]
    fn a_stop_waiting_behind_another_write_ends_the_connection_and_that_write() {
        let (link, _far_server, far_client) = stuck();
        let writing = link.clone();
        let writer = aside(move || assert!(!writing.to_server(&[0; 20], &[0; 4096])));
        while link.sending.try_lock().is_ok() {
            std::thread::yield_now();
        }
        let stopping = link.clone();
        finishes(aside(move || stopping.stop(Way::Record)), "the stops are still waiting");
        finishes(writer, "the other write was left waiting");
        ended(&link, far_client);
    }
}
