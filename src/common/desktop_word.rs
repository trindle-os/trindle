//! The desktop's word.

use std::io::{ErrorKind, Read as _, Write as _};

pub const NAME: &str = "TRINDLE_DESKTOP_WORD";
pub const HANDED: &str = "TRINDLE_OWN_WAYLAND";
pub const HANDED_TO: &[&str] = &["trindle-settings", "trindle-apps", "trindle-store", "trindle-plugin", "trindle-autostart", "trindle-ring", "trindle-screenshot",
    "trindle-activity", "trindle-drives", "trindle-text", "trindle-report", "trindle-eye-dropper"];
pub const WITH_A_WINDOW: &[&str] = &["trindle-settings", "trindle-apps", "trindle-store", "trindle-activity", "trindle-drives", "trindle-text",
    "trindle-report", "trindle-eye-dropper"];
const PLUGINS_QUESTION: (&str, &str) = ("trindle-plugin", "ask");

pub fn handed_to(program: &str, first: Option<&str>) -> Option<bool> {
    let name = program.rsplit('/').next().unwrap_or(program);
    HANDED_TO.contains(&name).then(|| WITH_A_WINDOW.contains(&name) || (name, first.unwrap_or("")) == PLUGINS_QUESTION)
}

pub const HEARD: &[&str] = &["trindle-settings", "trindle-apps", "trindle-screenshot", "trindle-ring", "trindle-activity", "trindle-drives", "trindle-text",
    "trindle-report", "trindle-eye-dropper"];
pub const RING_PART: &str = "trindle-ring";
const HANDED_ON_MOST: usize = 3072;

pub fn handed_on(words: &[String]) -> Option<Vec<u8>> {
    let size: usize = words.iter().map(|w| w.len() + 1).sum();
    if words.len() > MOST_WORDS || size > HANDED_ON_MOST || words.iter().any(|w| w.contains('\0')) {
        return None;
    }
    Some(words.iter().flat_map(|w| w.bytes().chain(std::iter::once(0))).collect())
}

pub fn words_handed_on(carried: &[u8]) -> Option<Vec<String>> {
    if carried.len() > HANDED_ON_MOST || carried.last().is_some_and(|b| *b != 0) {
        return None;
    }
    let Some((_, body)) = carried.split_last() else { return Some(Vec::new()) };
    let words: Vec<String> = body.split(|b| *b == 0).map(|w| String::from_utf8(w.to_vec()).ok()).collect::<Option<_>>()?;
    (words.len() <= MOST_WORDS).then_some(words)
}

pub const MOST: usize = 4096;
const MOST_WORDS: usize = 64;
const HELD: usize = 2 * MOST;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Word {
    Ring { words: Vec<String>, own: bool },
    Turn(String),
}

const RING: u8 = b'r';
const TURN: u8 = b't';

impl Word {
    pub fn framed(&self) -> Option<Vec<u8>> {
        let (kind, own, parts): (u8, bool, Vec<&str>) = match self {
            Word::Ring { words, own } => (RING, *own, words.iter().map(String::as_str).collect()),
            Word::Turn(id) => (TURN, true, vec![id.as_str()]),
        };
        if parts.len() > MOST_WORDS {
            return None;
        }
        let mut body = vec![kind, u8::from(own)];
        for part in parts {
            body.extend(u16::try_from(part.len()).ok()?.to_le_bytes());
            body.extend(part.as_bytes());
        }
        let mut framed = u16::try_from(body.len()).ok()?.to_le_bytes().to_vec();
        framed.extend(body);
        (framed.len() <= MOST).then_some(framed)
    }

    fn read(body: &[u8]) -> Option<Word> {
        let (&kind, rest) = body.split_first()?;
        let (&own, mut rest) = rest.split_first()?;
        let mut parts = Vec::new();
        while !rest.is_empty() {
            let len = usize::from(u16::from_le_bytes([*rest.first()?, *rest.get(1)?]));
            let part = rest.get(2..2 + len)?;
            parts.push(String::from_utf8(part.to_vec()).ok()?);
            rest = &rest[2 + len..];
            if parts.len() > MOST_WORDS {
                return None;
            }
        }
        match (kind, own) {
            (RING, 0 | 1) => Some(Word::Ring { words: parts, own: own == 1 }),
            (TURN, 1) if parts.len() == 1 => parts.pop().map(Word::Turn),
            _ => None,
        }
    }
}

pub fn tell(pipe: &mut std::fs::File, word: &Word) -> bool {
    let Some(framed) = word.framed() else { return false };
    match pipe.write(&framed) {
        Ok(n) => n == framed.len(),
        Err(e) => {
            if e.kind() != ErrorKind::WouldBlock {
                eprintln!("the ring's end of the desktop's word is gone: {e}");
            }
            false
        }
    }
}

#[derive(Default)]
pub struct Heard(Vec<u8>);

impl Heard {
    pub fn read(&mut self, pipe: &mut std::fs::File) -> Vec<Word> {
        let mut buf = [0u8; MOST];
        loop {
            match pipe.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => self.0.extend_from_slice(&buf[..n]),
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
            if self.0.len() > HELD {
                self.0.clear();
                break;
            }
        }
        self.whole()
    }

    fn whole(&mut self) -> Vec<Word> {
        let mut words = Vec::new();
        while self.0.len() >= 2 {
            let len = usize::from(u16::from_le_bytes([self.0[0], self.0[1]]));
            if len + 2 > MOST {
                self.0.clear();
                break;
            }
            if self.0.len() < len + 2 {
                break;
            }
            let body: Vec<u8> = self.0.drain(..len + 2).skip(2).collect();
            match Word::read(&body) {
                Some(word) => words.push(word),
                None => {
                    self.0.clear();
                    break;
                }
            }
        }
        words
    }
}

pub fn words_of(command: &str) -> Option<Vec<String>> {
    let mut words = Vec::new();
    let (mut word, mut started) = (String::new(), false);
    let mut chars = command.chars();
    while let Some(c) = chars.next() {
        match c {
            ' ' | '\t' => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            '\'' => {
                started = true;
                loop {
                    match chars.next()? {
                        '\'' => break,
                        c => word.push(c),
                    }
                }
            }
            '"' => {
                started = true;
                loop {
                    match chars.next()? {
                        '"' => break,
                        '\\' => match chars.next()? {
                            c @ ('"' | '\\') => word.push(c),
                            c => {
                                word.push('\\');
                                word.push(c);
                            }
                        },
                        '$' | '`' => return None,
                        c => word.push(c),
                    }
                }
            }
            c if c.is_control() || "|&;<>()$`\\*?[]#~{}!".contains(c) => return None,
            c => {
                started = true;
                word.push(c);
            }
        }
    }
    if started {
        words.push(word);
    }
    Some(words)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::fd::{FromRawFd, OwnedFd};

    fn pipe() -> (std::fs::File, std::fs::File) {
        let mut ends = [0; 2];
        // SAFETY: pipe2 writes two file numbers into the array it is handed.
        assert_eq!(unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC | libc::O_NONBLOCK) }, 0);
        // SAFETY: both numbers were just made by pipe2 and belong to nothing else.
        unsafe { (OwnedFd::from_raw_fd(ends[0]).into(), OwnedFd::from_raw_fd(ends[1]).into()) }
    }

    #[test]
    fn only_trindles_own_part_windows_are_handed_their_windows_connection() {
        for (program, first, handed) in [
            ("trindle-settings", None, Some(true)), ("/usr/bin/trindle-apps", Some("--page"), Some(true)), ("trindle-store", None, Some(true)),
            ("trindle-plugin", Some("ask"), Some(true)), ("trindle-plugin", Some("run"), Some(false)), ("trindle-plugin", Some("restart"), Some(false)),
            ("trindle-autostart", None, Some(false)), ("trindle-ring", None, Some(false)), ("trindle-drives", None, Some(true)), ("trindle-activity", None, Some(true)),
            ("trindle-text", Some("/home/john/a.txt"), Some(true)), ("trindle-report", Some("--crash"), Some(true)), ("trindle-eye-dropper", Some("--take"), Some(true)),
            ("trindle-keyring", None, None), ("trindle-disks", None, None), ("trindle-plugins", Some("ask"), None),
        ] {
            assert_eq!(handed_to(program, first), handed, "{program} {first:?}");
        }
    }

    #[test]
    fn what_the_desktop_says_is_heard_whole_and_in_order() {
        let (mut read, mut write) = pipe();
        let said = [
            Word::Ring { words: vec!["--say".into(), "turn the wifi off".into()], own: true },
            Word::Ring { words: vec!["--listen".into()], own: false },
            Word::Turn("org.example.One".into()),
            Word::Ring { words: vec![], own: true },
        ];
        for w in &said {
            assert!(tell(&mut write, w));
        }
        let mut heard = Heard::default();
        assert_eq!(heard.read(&mut read), said);
        assert!(heard.read(&mut read).is_empty(), "nothing is heard twice");
        let framed = said[0].framed().unwrap();
        write.write_all(&framed[..5]).unwrap();
        assert!(heard.read(&mut read).is_empty());
        write.write_all(&framed[5..]).unwrap();
        assert_eq!(heard.read(&mut read), [said[0].clone()]);
    }

    #[test]
    fn words_handed_on_come_back_whole_and_nothing_else_is_taken() {
        let w = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for words in [w(&[]), w(&["--page", "caf\u{e9}"]), w(&[""]), w(&["--restyle", "", "x y"])] {
            assert_eq!(handed_on(&words).as_deref().and_then(words_handed_on), Some(words));
        }
        assert_eq!(handed_on(&w(&["a\0b"])), None);
        assert_eq!(handed_on(&vec![String::new(); MOST_WORDS + 1]), None);
        assert_eq!(handed_on(&w(&[&"x".repeat(HANDED_ON_MOST)])), None);
        for bad in [&b"no end"[..], b"\xff\0", &[b'x'; HANDED_ON_MOST + 1]] {
            assert_eq!(words_handed_on(bad), None, "{bad:?}");
        }
        assert_eq!(words_handed_on(&[0; MOST_WORDS + 1]), None);
    }

    #[test]
    fn a_word_too_long_is_never_sent_and_a_bad_one_is_dropped() {
        let (mut read, mut write) = pipe();
        assert!(!tell(&mut write, &Word::Ring { words: vec!["x".repeat(MOST)], own: true }));
        assert!(!tell(&mut write, &Word::Ring { words: vec![String::new(); MOST_WORDS + 1], own: true }));
        let mut heard = Heard::default();
        assert!(heard.read(&mut read).is_empty(), "a word too long was written");
        for bad in [&[3u8, 0, TURN, 0, 0][..], &[2, 0, b'x', 1], &[4, 0, RING, 1, 9, 0], &[2, 0, RING, 2]] {
            write.write_all(bad).unwrap();
            assert!(heard.read(&mut read).is_empty(), "{bad:?} was taken");
        }
        assert!(tell(&mut write, &Word::Turn("org.example.One".into())));
        assert_eq!(heard.read(&mut read), [Word::Turn("org.example.One".into())], "a bad word put the next out of step");
    }

    #[test]
    fn a_command_is_read_as_the_shell_reads_plain_words_and_quotes_and_nothing_else() {
        let w = |s: &[&str]| Some(s.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(words_of("trindle-ring --listen"), w(&["trindle-ring", "--listen"]));
        assert_eq!(words_of("  trindle-ring   --say \"turn the wifi off\" "), w(&["trindle-ring", "--say", "turn the wifi off"]));
        assert_eq!(words_of("trindle-ring --say 'it\"s' \"a \\\"b\\\" \\\\\""), w(&["trindle-ring", "--say", "it\"s", "a \"b\" \\"]));
        assert_eq!(words_of("trindle-ring --say ''"), w(&["trindle-ring", "--say", ""]));
        for shell in ["trindle-ring; rm x", "trindle-ring --say $(id)", "trindle-ring --say \"$HOME\"", "trindle-ring | cat", "trindle-ring --say *",
                      "trindle-ring --say \"open", "trindle-ring\n--listen", "trindle-ring --say `id`", "a && b", "trindle-ring > f", "trindle-ring --say ~"] {
            assert_eq!(words_of(shell), None, "{shell}");
        }
    }
}
