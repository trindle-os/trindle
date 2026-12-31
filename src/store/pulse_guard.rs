//! The sound server, as a box meets it.

use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

use crate::common::places::spawn_within;

mod answers;
mod gate;
mod link;
mod record;
#[cfg(test)]
mod asking_tests;

pub use answers::file as answers_file;
#[cfg(test)]
pub use answers::{set, Standing};

pub use answers::{answered, lock, forget, given, is_never, is_on, switch_off, switch_on, Key};
pub use gate::{held, screen_locked, Answer, Mic, WAIT};
use gate::Gate;
use link::Link;

const COMMAND: u32 = 0xffff_ffff;
const ERROR: u32 = 0;
const CREATE_RECORD_STREAM: u32 = 5;
const EXIT: u32 = 7;
const AUTH: u32 = 8;
const LOAD_MODULE: u32 = 51;
const UNLOAD_MODULE: u32 = 52;
const REFUSED: &[u32] = &[
    CREATE_RECORD_STREAM, EXIT, LOAD_MODULE, UNLOAD_MODULE,
    36, 38, 39, 40,
    44, 45,
    48, 49, 50,
    53, 54, 55, 56,
    67, 68,
    80, 83, 84,
    85,
    104,
    70, 71,
    87,
    90, 96, 97, 98, 99, 100,
];
const NOT_ALLOWED: u32 = 1;
const SHARED_MEMORY: u32 = 0x8000_0000 | 0x4000_0000;
const LARGEST: usize = 16 << 20;
const MOST: usize = 8;
const TAG_U32: u8 = b'L';

pub fn real_socket() -> PathBuf {
    runtime_dir().join("pulse/native")
}

pub fn runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from)
        // SAFETY: getuid cannot fail and touches no memory.
        .unwrap_or_else(|| PathBuf::from(format!("/run/user/{}", unsafe { libc::getuid() })))
}

fn mark_of(package: &str) -> PathBuf {
    runtime_dir().join(format!("trindle-mic-on-{package}"))
}

pub fn may_now(package: &str) -> bool {
    held(&answers::file(), &mark_of(package), package)
}

pub fn serve(listener: UnixListener, asked: Option<UnixListener>, real: PathBuf, mic: Mic) {
    let (gate, held) = (Gate::new(mic), Arc::new(AtomicUsize::new(0)));
    if let Some(asked) = asked {
        let gate = gate.clone();
        // With no thread to answer, the socket closes and nothing is taken from this guard.
        let _ = crate::common::places::started(move || {
            for mut one in asked.incoming().flatten() {
                let said = [gate.still_allowed(), (gate.mic.plays)()];
                let _ = one.write_all(&said.map(|yes| if yes { b'1' } else { b'0' }));
            }
        });
    }
    accept(listener, move |client| relay(client, &real, &gate, &held));
}

pub fn seen_by(socket: &Path, wait: std::time::Duration) -> Option<[bool; 2]> {
    let mut to = UnixStream::connect(socket).ok()?;
    to.set_read_timeout(Some(wait)).ok()?;
    let mut said = [0; 2];
    to.read_exact(&mut said).ok()?;
    said.iter().all(|b| b"01".contains(b)).then(|| said.map(|b| b == b'1'))
}

fn accept(listener: UnixListener, each: impl Fn(UnixStream) + Send + Sync + 'static) {
    let (open, each) = (Arc::new(AtomicUsize::new(0)), Arc::new(each));
    for client in listener.incoming().flatten() {
        let each = each.clone();
        spawn_within(open.clone(), MOST, move || each(client));
    }
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    b.get(at..at + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

fn command_of(payload: &[u8]) -> Option<(u32, u32)> {
    if payload.first() != Some(&TAG_U32) || payload.get(5) != Some(&TAG_U32) {
        return None;
    }
    Some((u32_at(payload, 1)?, u32_at(payload, 6)?))
}

pub fn judge(payload: &mut [u8]) -> Result<(), u32> {
    let Some((cmd, tag)) = command_of(payload) else { return Ok(()) };
    if REFUSED.contains(&cmd) {
        return Err(tag);
    }
    if cmd == AUTH && payload.get(10) == Some(&TAG_U32) {
        if let Some(v) = u32_at(payload, 11) {
            payload[11..15].copy_from_slice(&(v & !SHARED_MEMORY).to_be_bytes());
        }
    }
    Ok(())
}

fn frame(channel: u32, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(20 + payload.len());
    for v in [payload.len() as u32, channel, 0, 0, 0] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    out.extend_from_slice(payload);
    out
}

pub fn refusal(tag: u32) -> Vec<u8> {
    let mut p = Vec::new();
    for v in [ERROR, tag, NOT_ALLOWED] {
        p.push(TAG_U32);
        p.extend_from_slice(&v.to_be_bytes());
    }
    frame(COMMAND, &p)
}

fn read_frame(from: &mut impl Read) -> Option<([u8; 20], Vec<u8>)> {
    let mut head = [0u8; 20];
    from.read_exact(&mut head).ok()?;
    let len = u32_at(&head, 0)? as usize;
    if len > LARGEST {
        return None;
    }
    let mut body = vec![0u8; len];
    from.read_exact(&mut body).ok()?;
    Some((head, body))
}

fn down(mut server: UnixStream, link: Arc<Link>) {
    while let Some((mut head, mut body)) = read_frame(&mut server) {
        let Some(channel) = u32_at(&head, 4) else { break };
        if channel == COMMAND {
            let Some(said) = link.from_server(body) else { continue };
            body = said;
            head[..4].copy_from_slice(&(body.len() as u32).to_be_bytes());
        } else if !link.records_on(channel) {
            continue;
        }
        if !link.to_client(&head, &body) {
            break;
        }
    }
    link.hang_up();
}

fn relay(mut client: UnixStream, real: &Path, gate: &Arc<Gate>, held: &Arc<AtomicUsize>) {
    let Ok(server) = UnixStream::connect(real) else { return };
    let (Ok(server_in), Ok(server_out), Ok(client_out)) = (server.try_clone(), server.try_clone(), client.try_clone()) else { return };
    let link = Link::new(gate.clone(), real.to_path_buf(), held.clone(), server_out, client_out);
    let link2 = link.clone();
    let answers = std::thread::spawn(move || down(server_in, link2));
    while let Some((head, body)) = read_frame(&mut client) {
        if !link.from_client(&head, body) {
            break;
        }
    }
    link.close();
    let _ = server.shutdown(std::net::Shutdown::Both);
    let _ = answers.join();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn never() -> Mic {
        Mic::standing("Probe".into(), Box::new(|| false))
    }

    fn command(cmd: u32, tag: u32, rest: &[u8]) -> Vec<u8> {
        let mut p = vec![TAG_U32];
        p.extend_from_slice(&cmd.to_be_bytes());
        p.push(TAG_U32);
        p.extend_from_slice(&tag.to_be_bytes());
        p.extend_from_slice(rest);
        frame(COMMAND, &p)
    }

    #[test]
    fn a_box_with_sound_cannot_change_devices_or_other_programs_streams() {
        for cmd in [36u32, 38, 39, 40, 44, 45, 48, 49, 50, 67, 68, 70, 71, 80, 83, 84, 85, 87, 96, 98, 104] {
            let mut p = vec![TAG_U32];
            p.extend_from_slice(&cmd.to_be_bytes());
            p.push(TAG_U32);
            p.extend_from_slice(&7u32.to_be_bytes());
            assert_eq!(judge(&mut p), Err(7), "command {cmd}");
        }
        for cmd in [3u32, 4, 9, 13, 37, 41, 69, 81] {
            let mut p = vec![TAG_U32];
            p.extend_from_slice(&cmd.to_be_bytes());
            p.push(TAG_U32);
            p.extend_from_slice(&7u32.to_be_bytes());
            assert_eq!(judge(&mut p), Ok(()), "command {cmd}");
        }
    }

    #[test]
    fn a_box_without_the_microphone_cannot_record() {
        let dir = std::env::temp_dir().join(format!("trindle-pulse-guard-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (real, guard) = (dir.join("real"), dir.join("guard"));
        let server = UnixListener::bind(&real).unwrap();
        let listener = UnixListener::bind(&guard).unwrap();
        let real2 = real.clone();
        std::thread::spawn(move || serve(listener, None, real2, never()));
        let mut client = UnixStream::connect(&guard).unwrap();
        let (mut seen, _) = server.accept().unwrap();
        seen.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        client.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();

        let mut auth = vec![TAG_U32];
        auth.extend_from_slice(&(35u32 | SHARED_MEMORY).to_be_bytes());
        client.write_all(&command(AUTH, 1, &auth)).unwrap();
        let (_, body) = read_frame(&mut seen).unwrap();
        assert_eq!(command_of(&body), Some((AUTH, 1)));
        assert_eq!(u32_at(&body, 11), Some(35));

        client.write_all(&command(CREATE_RECORD_STREAM, 7, &[])).unwrap();
        let (head, body) = read_frame(&mut client).unwrap();
        assert_eq!(u32_at(&head, 4), Some(COMMAND));
        assert_eq!(command_of(&body), Some((ERROR, 7)));
        assert_eq!(u32_at(&body, 11), Some(NOT_ALLOWED));
        client.write_all(&command(LOAD_MODULE, 8, &[])).unwrap();
        let (_, body) = read_frame(&mut client).unwrap();
        assert_eq!(command_of(&body), Some((ERROR, 8)));

        client.write_all(&command(4, 9, &[])).unwrap();
        let (_, body) = read_frame(&mut seen).unwrap();
        assert_eq!(command_of(&body), Some((4, 9)), "the record request was never passed on");
        seen.write_all(&command(2, 9, &[])).unwrap();
        let (_, body) = read_frame(&mut client).unwrap();
        assert_eq!(command_of(&body), Some((2, 9)));
        client.write_all(&frame(0, &[1, 2, 3])).unwrap();
        let (head, body) = read_frame(&mut seen).unwrap();
        assert_eq!((u32_at(&head, 4), body), (Some(0), vec![1, 2, 3]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_box_holds_only_a_few_sound_connections_at_once() {
        let dir = std::env::temp_dir().join(format!("trindle-pulse-most-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (real, guard) = (dir.join("real"), dir.join("guard"));
        let server = UnixListener::bind(&real).unwrap();
        let listener = UnixListener::bind(&guard).unwrap();
        let real2 = real.clone();
        std::thread::spawn(move || serve(listener, None, real2, never()));
        let wait = Some(std::time::Duration::from_secs(5));
        let mut held = Vec::new();
        for _ in 0..MOST {
            let c = UnixStream::connect(&guard).unwrap();
            held.push((c, server.accept().unwrap().0));
        }
        let mut over = UnixStream::connect(&guard).unwrap();
        over.set_read_timeout(wait).unwrap();
        assert_eq!(over.read(&mut [0u8; 1]).ok(), Some(0), "a connection past the limit was kept");
        let (gone, gone_seen) = held.pop().unwrap();
        drop(gone);
        gone_seen.set_read_timeout(wait).unwrap();
        assert_eq!((&gone_seen).read(&mut [0u8; 1]).ok(), Some(0));
        drop(gone_seen);
        let mut reached = false;
        for _ in 0..10_000 {
            let mut next = UnixStream::connect(&guard).unwrap();
            next.set_read_timeout(wait).unwrap();
            if next.read(&mut [0u8; 1]).ok() == Some(0) {
                continue;
            }
            reached = server.accept().is_ok();
            break;
        }
        assert!(reached, "no room was made when one ended: the guard turned away 10000 connections in a row after one closed");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
