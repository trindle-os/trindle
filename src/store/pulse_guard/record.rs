//! The request to record, read and written again before the sound server hears it.

use std::io::Write;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use super::{AUTH, COMMAND, TAG_U32, frame, read_frame, u32_at};

const REPLY: u32 = 2;
const CREATE_PLAYBACK_STREAM: u32 = 3;
const SET_CLIENT_NAME: u32 = 9;
const CREATE_UPLOAD_STREAM: u32 = 15;
const PLAY_SAMPLE: u32 = 18;
const UPDATE_PLAYBACK_PROPLIST: u32 = 81;
const UPDATE_CLIENT_PROPLIST: u32 = 82;
const GET_SERVER_INFO: u32 = 20;
const GET_SOURCE_INFO: u32 = 23;
const NONE: u32 = u32::MAX;
const OLDEST: u32 = 13;
const DEFAULT_SOURCE: &str = "@DEFAULT_SOURCE@";
const LOOK_UP: Duration = Duration::from_secs(5);
const KEPT: &[&str] = &["media.name", "media.role", "media.icon_name", "application.icon_name", "application.version", "application.language", "application.process.id",
                        "application.process.binary", "application.process.user", "application.process.host",
                        "window.x11.display", "event.id", "event.description"];

struct Tags<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Tags<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let out = self.b.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(out)
    }

    fn tag(&mut self, tag: u8) -> Option<()> {
        (self.take(1)?[0] == tag).then_some(())
    }

    fn raw_u32(&mut self) -> Option<u32> {
        u32_at(self.take(4)?, 0)
    }

    fn u32(&mut self) -> Option<u32> {
        self.tag(TAG_U32)?;
        self.raw_u32()
    }

    fn string(&mut self) -> Option<Option<&'a [u8]>> {
        match self.take(1)?[0] {
            b'N' => Some(None),
            b't' => {
                let n = self.b.get(self.at..)?.iter().position(|c| *c == 0)?;
                let s = self.take(n)?;
                self.take(1)?;
                Some(Some(s))
            }
            _ => None,
        }
    }

    fn bools(&mut self, n: usize) -> Option<()> {
        for _ in 0..n {
            matches!(self.take(1)?[0], b'0' | b'1').then_some(())?;
        }
        Some(())
    }

    fn shape(&mut self) -> Option<()> {
        self.tag(b'a')?;
        self.take(6)?;
        self.tag(b'm')?;
        let channels = self.take(1)?[0] as usize;
        self.take(channels).map(drop)
    }

    fn volumes(&mut self) -> Option<()> {
        self.tag(b'v')?;
        let n = self.take(1)?[0] as usize;
        self.take(n * 4).map(drop)
    }

    fn clean_proplist(&mut self, name: &str) -> Option<Vec<u8>> {
        self.tag(b'P')?;
        let mut out = vec![b'P'];
        put_property(&mut out, "application.name", name);
        loop {
            let from = self.at;
            let Some(key) = self.string()? else { break };
            let len = self.u32()?;
            self.tag(b'x')?;
            (self.raw_u32()? == len).then_some(())?;
            self.take(len as usize)?;
            if KEPT.iter().any(|k| k.as_bytes() == key) {
                out.extend_from_slice(&self.b[from..self.at]);
            }
        }
        out.push(b'N');
        Some(out)
    }
}

fn clean_at(payload: &[u8], at: usize, name: &str) -> Option<Vec<u8>> {
    let mut t = Tags { b: payload, at };
    let clean = t.clean_proplist(name)?;
    Some([&payload[..at], &clean, &payload[t.at..]].concat())
}

pub(super) fn cleaned(payload: &[u8], cmd: u32, version: u32, name: &str) -> Option<Option<Vec<u8>>> {
    let listed = [CREATE_PLAYBACK_STREAM, SET_CLIENT_NAME, CREATE_UPLOAD_STREAM, PLAY_SAMPLE, UPDATE_PLAYBACK_PROPLIST, UPDATE_CLIENT_PROPLIST];
    if !listed.contains(&cmd) {
        return None;
    }
    let at = (version >= OLDEST).then(|| list_at(payload, cmd)).flatten();
    Some(at.and_then(|at| clean_at(payload, at, name)))
}

fn list_at(payload: &[u8], cmd: u32) -> Option<usize> {
    let mut t = Tags { b: payload, at: 10 };
    match cmd {
        SET_CLIENT_NAME => {}
        UPDATE_CLIENT_PROPLIST => drop(t.u32()?),
        UPDATE_PLAYBACK_PROPLIST => {
            t.u32()?;
            t.u32()?;
        }
        CREATE_UPLOAD_STREAM => {
            t.string()?;
            t.shape()?;
            t.u32()?;
        }
        PLAY_SAMPLE => {
            t.u32()?;
            t.string()?;
            t.u32()?;
            t.string()?;
        }
        CREATE_PLAYBACK_STREAM => {
            t.shape()?;
            t.u32()?;
            t.string()?;
            t.u32()?;
            t.bools(1)?;
            for _ in 0..4 {
                t.u32()?;
            }
            t.volumes()?;
            t.bools(9)?;
        }
        _ => return None,
    }
    Some(t.at)
}

pub(super) fn version_of(payload: &[u8], cmd: u32) -> Option<u32> {
    (cmd == AUTH).then(|| u32_at(payload, 11).unwrap_or(0) & 0xffff)
}

#[derive(Debug, PartialEq)]
pub(super) enum From {
    Default,
    Index(u32),
    Name(String),
}

pub(super) struct Request {
    pub from: From,
    before: Vec<u8>,
    between: Vec<u8>,
    after: Vec<u8>,
    tail: Vec<u8>,
}

pub(super) fn parse(payload: &[u8], version: u32, app: &str) -> Option<Request> {
    if version < OLDEST {
        return None;
    }
    let mut t = Tags { b: payload, at: 10 };
    t.shape()?;
    let source_at = t.at;
    let index = t.u32()?;
    let name = t.string()?.map(|n| String::from_utf8_lossy(n).into_owned()).unwrap_or_default();
    let after_source = t.at;
    t.u32()?;
    t.bools(1)?;
    t.u32()?;
    t.bools(5)?;
    let no_move_at = t.at;
    t.bools(1)?;
    let after_no_move = t.at;
    t.bools(3)?;
    let props_at = t.at;
    let props = t.clean_proplist(app)?;
    if t.u32()? != NONE || name == "@DEFAULT_MONITOR@" || name.ends_with(".monitor") {
        return None;
    }
    let from = match (index, name.as_str()) {
        (NONE, "" | DEFAULT_SOURCE) => From::Default,
        (NONE, _) => From::Name(name),
        (n, "") => From::Index(n),
        _ => return None,
    };
    Some(Request {
        from,
        before: payload[..source_at].to_vec(),
        between: payload[after_source..no_move_at].to_vec(),
        after: [&payload[after_no_move..props_at], &props].concat(),
        tail: [&[TAG_U32][..], &NONE.to_be_bytes(), &payload[t.at..]].concat(),
    })
}

impl Request {
    pub(super) fn build(&self, source: &str, tag: u32) -> Vec<u8> {
        let mut out = self.before.clone();
        out[6..10].copy_from_slice(&tag.to_be_bytes());
        put_u32(&mut out, NONE);
        put_string(&mut out, source);
        out.extend_from_slice(&self.between);
        out.push(b'1');
        out.extend_from_slice(&self.after);
        out.extend_from_slice(&self.tail);
        out
    }
}

pub(super) fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.push(TAG_U32);
    out.extend_from_slice(&v.to_be_bytes());
}

fn put_string(out: &mut Vec<u8>, s: &str) {
    out.push(b't');
    out.extend_from_slice(s.as_bytes());
    out.push(0);
}

fn put_property(out: &mut Vec<u8>, key: &str, value: &str) {
    let value = [value.as_bytes(), &[0]].concat();
    put_string(out, key);
    put_u32(out, value.len() as u32);
    out.push(b'x');
    out.extend_from_slice(&(value.len() as u32).to_be_bytes());
    out.extend_from_slice(&value);
}

pub(super) fn command(cmd: u32, tag: u32) -> Vec<u8> {
    let mut p = Vec::new();
    put_u32(&mut p, cmd);
    put_u32(&mut p, tag);
    p
}

fn ask_server(server: &mut UnixStream, payload: Vec<u8>) -> Option<Vec<u8>> {
    let tag = u32_at(&payload, 6)?;
    server.write_all(&frame(COMMAND, &payload)).ok()?;
    for _ in 0..64 {
        let (head, body) = read_frame(server)?;
        if u32_at(&head, 4)? == COMMAND && u32_at(&body, 6)? == tag {
            return (u32_at(&body, 1)? == REPLY).then(|| body[10..].to_vec());
        }
    }
    None
}

fn greet(real: &Path) -> Option<UnixStream> {
    let mut server = UnixStream::connect(real).ok()?;
    server.set_read_timeout(Some(LOOK_UP)).ok()?;
    server.set_write_timeout(Some(LOOK_UP)).ok()?;
    let mut auth = command(AUTH, 0);
    put_u32(&mut auth, 32);
    auth.push(b'x');
    auth.extend_from_slice(&256u32.to_be_bytes());
    auth.extend_from_slice(&[0; 256]);
    ask_server(&mut server, auth)?;
    let mut name = command(SET_CLIENT_NAME, 1);
    name.push(b'P');
    name.push(b'N');
    ask_server(&mut server, name)?;
    Some(server)
}

fn default_source(server: &mut UnixStream) -> Option<String> {
    let reply = ask_server(server, command(GET_SERVER_INFO, 2))?;
    let mut t = Tags { b: &reply, at: 0 };
    for _ in 0..4 {
        t.string()?;
    }
    t.tag(b'a')?;
    t.take(6)?;
    t.string()?;
    String::from_utf8(t.string()??.to_vec()).ok()
}

pub(super) fn microphone(real: &Path, from: &From) -> Option<String> {
    let mut server = greet(real)?;
    let (index, name) = match from {
        From::Index(n) => (*n, None),
        From::Name(n) => (NONE, Some(n.clone())),
        From::Default => (NONE, Some(default_source(&mut server)?)),
    };
    let mut ask = command(GET_SOURCE_INFO, 3);
    put_u32(&mut ask, index);
    match &name {
        Some(n) => put_string(&mut ask, n),
        None => ask.push(b'N'),
    }
    let reply = ask_server(&mut server, ask)?;
    let mut t = Tags { b: &reply, at: 0 };
    t.u32()?;
    let found = String::from_utf8(t.string()??.to_vec()).ok()?;
    t.string()?;
    t.shape()?;
    t.u32()?;
    t.volumes()?;
    t.bools(1)?;
    (t.u32()? == NONE && !found.ends_with(".monitor")).then_some(found)
}
