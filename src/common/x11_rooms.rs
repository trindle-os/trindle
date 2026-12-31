//! How a box asks the compositor for an Xwayland of its own.

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

pub const ROOMS_SOCKET: &str = "trindle-x11";
pub const NAME_MAX: usize = 128;
pub const ROOMS_MAX: usize = 24;
pub const SETTING: &str = "older_programs";

pub const LOST: &str = "lost";
pub const FAILED: &str = "failed";
pub fn would_not_start() -> &'static str {
    trindle_toolkit::t!("common-x11-would-not-start")
}
pub fn try_again() -> &'static str {
    trindle_toolkit::t!("common-x11-try-again")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Told {
    Lost,
    Failed,
}

impl Told {
    pub fn line(self) -> String {
        format!("{}\n", match self { Told::Lost => LOST, Told::Failed => FAILED })
    }

    pub fn parse(line: &str) -> Option<Told> {
        match line.trim() {
            LOST => Some(Told::Lost),
            FAILED => Some(Told::Failed),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Display(u32),
    Off,
    Full,
    Bad,
}

impl Answer {
    pub fn line(&self) -> String {
        match self {
            Answer::Display(n) => format!("{n}\n"),
            Answer::Off => "off\n".into(),
            Answer::Full => "full\n".into(),
            Answer::Bad => "bad\n".into(),
        }
    }

    pub fn parse(line: &str) -> Answer {
        match line.trim() {
            "off" => Answer::Off,
            "full" => Answer::Full,
            n => n.parse().map(Answer::Display).unwrap_or(Answer::Bad),
        }
    }
}

pub fn allowed(value: &str) -> bool {
    value.trim() != "no"
}

pub fn name_in(request: &str) -> Option<&str> {
    named(request.strip_prefix("room ")?.trim_end_matches('\n'))
}

fn named(name: &str) -> Option<&str> {
    let fine = !name.is_empty() && name.len() <= NAME_MAX
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'+'));
    fine.then_some(name)
}

pub const TOKEN_MAX: usize = 128;
const WATCH: &str = "watch ";
pub const BY_PERSON: &str = "person\n";
pub const BY_ANOTHER: &str = "another\n";
pub const SHOWN: &str = "shown\n";

pub fn watch_in(request: &str) -> Option<(&str, &str)> {
    let (name, token) = request.strip_prefix(WATCH)?.split_once(' ')?;
    let name = named(name)?;
    let fine = token.len() <= TOKEN_MAX && token.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'));
    fine.then_some((name, token))
}

pub struct Watch {
    stream: UnixStream,
    pub by_person: bool,
}

impl Watch {
    pub fn shown(&self) -> bool {
        come(&self.stream, 0)
    }

    pub fn when_shown(&self, then: impl FnOnce() + Send + 'static) {
        if let Ok(stream) = self.stream.try_clone() {
            std::thread::spawn(move || if come(&stream, -1) { then() });
        }
    }
}

fn come(stream: &UnixStream, wait: libc::c_int) -> bool {
    use std::os::fd::AsRawFd;
    let mut on = libc::pollfd { fd: stream.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    let mut one = 0u8;
    // SAFETY: poll reads the one entry it is given, and recv writes at most the one byte it is given.
    unsafe {
        libc::poll(&mut on, 1, wait) > 0 && libc::recv(on.fd, (&mut one as *mut u8).cast(), 1, libc::MSG_PEEK | libc::MSG_DONTWAIT) == 1
    }
}

pub fn watch(name: &str, token: &str) -> Option<Watch> {
    let mut stream = UnixStream::connect(socket()?).ok()?;
    stream.set_read_timeout(Some(std::time::Duration::from_secs(2))).ok()?;
    stream.write_all(format!("{WATCH}{name} {token}\n").as_bytes()).ok()?;
    let (mut line, mut one) = (String::new(), [0u8; 1]);
    while !line.ends_with('\n') && line.len() < BY_ANOTHER.len() {
        stream.read_exact(&mut one).ok()?;
        line.push(one[0] as char);
    }
    matches!(line.as_str(), BY_PERSON | BY_ANOTHER).then(|| Watch { by_person: line == BY_PERSON, stream })
}

pub fn socket() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").filter(|d| !d.is_empty()).map(|d| PathBuf::from(d).join(ROOMS_SOCKET))
}

pub fn ask(name: &str) -> Result<(UnixStream, Answer), String> {
    let at = socket().ok_or("no runtime folder")?;
    let mut stream = UnixStream::connect(&at).map_err(|e| format!("{}: {e}", at.display()))?;
    stream.set_read_timeout(Some(std::time::Duration::from_secs(10))).map_err(|e| e.to_string())?;
    stream.write_all(format!("room {name}\n").as_bytes()).map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line).map_err(|e| e.to_string())?;
    let _ = stream.set_read_timeout(None);
    Ok((stream, Answer::parse(&line)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_watch_names_one_box_and_one_token() {
        assert_eq!(watch_in("watch gimp aB3-_"), Some(("gimp", "aB3-_")));
        assert_eq!(watch_in("watch gimp "), Some(("gimp", "")));
        for bad in ["watch gimp", "watch  x", "watch a/b x", "watch gimp a b", "room gimp", &format!("watch gimp {}", "a".repeat(TOKEN_MAX + 1))] {
            assert_eq!(watch_in(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn requests_and_answers_read_back() {
        assert_eq!(name_in("room org.example.App\n"), Some("org.example.App"));
        assert_eq!(name_in("room gimp_2.10+1-x"), Some("gimp_2.10+1-x"));
        for bad in ["room ", "room a b", "room ../x", "room a/b", "rooms a", "a", "room a\nroom b",
                    &format!("room {}", "a".repeat(NAME_MAX + 1))] {
            assert_eq!(name_in(bad), None, "{bad:?}");
        }
        for a in [Answer::Display(0), Answer::Display(31), Answer::Off, Answer::Full] {
            assert_eq!(Answer::parse(&a.line()), a);
        }
        assert_eq!(Answer::parse("x"), Answer::Bad);
        assert_eq!(Answer::parse(""), Answer::Bad);
        assert!(allowed("yes") && allowed("") && !allowed("no"));
        for t in [Told::Lost, Told::Failed] {
            assert_eq!(Told::parse(&t.line()), Some(t));
        }
        assert_eq!(Told::parse("3"), None);
    }
}
