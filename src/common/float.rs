//! A plugin's floating button.

use std::time::{Duration, Instant};

use crate::plugins::notes::plain_words;

pub const PACKET_MAX: usize = 4096;
pub const LINE_MAX: usize = 80;
pub const CONNECTIONS: usize = 4;
pub const BUTTONS: usize = 8;
pub const FLOOD: u32 = 200;
pub const SHOW_GAP: Duration = Duration::from_millis(500);
pub const REDRAW: Duration = Duration::from_millis(33);
pub const TURN: Duration = Duration::from_secs(600);
pub const TURN_BYTES: usize = 32_000;
pub const TYPE_MAX: usize = 1000;
pub const TYPE_GAP: Duration = Duration::from_millis(50);
pub const SELECTION_MAX: usize = 32_000;
pub const SELECTION_PIECE: usize = 1000;
pub const SELECTION_WITHIN: Duration = Duration::from_secs(5);
pub const DRAG: f64 = 6.0;
pub const STEP: f64 = 24.0;

pub const PRESS: &str = "PRESS";
pub const OK: &str = "OK";
pub const BAD_REQUEST: &str = "bad_request";
pub const BUSY: &str = "busy";
pub const NOT_ALLOWED: &str = "not_allowed";
pub const NOT_NOW: &str = "not_now";
pub const SLOW_DOWN: &str = "slow_down";
pub const TOO_MUCH: &str = "too_much";
pub const NEEDS_LOGIN: &str = "needs_login";

pub fn err(why: &str) -> String {
    format!("ERR\t{why}")
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Idle,
    Listening,
    Working,
    Fetching,
    Paused,
    Error,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Said {
    pub state: State,
    pub level: f32,
    pub progress: f32,
    pub line: String,
}

#[derive(Debug, PartialEq)]
pub enum Ask {
    State(Said),
    Type(String),
    Part(String),
    Clip(String),
    Selection,
}

fn part(text: &str) -> f32 {
    text.parse::<f32>().ok().filter(|n| (0.0..=1.0).contains(n)).unwrap_or(0.0)
}

pub fn parse(body: &[u8]) -> Option<Ask> {
    let text = std::str::from_utf8(body).ok().filter(|_| body.len() <= PACKET_MAX)?;
    let (head, rest) = text.split_once('\n').unwrap_or((text, ""));
    let words = |make: fn(String) -> Ask| (rest.len() <= TYPE_MAX && crate::common::expand::good_words(rest)).then(|| make(rest.to_string()));
    match head {
        "SELECTION" if rest.is_empty() && !text.contains('\n') => return Some(Ask::Selection),
        "TYPE" => return words(Ask::Type),
        "PART" => return words(Ask::Part),
        "CLIP" => return words(Ask::Clip),
        _ => {}
    }
    let mut parts = head.split('\t');
    let state = match (parts.next()?, parts.next()?) {
        ("STATE", "idle") => State::Idle,
        ("STATE", "listening") => State::Listening,
        ("STATE", "working") => State::Working,
        ("STATE", "fetching") => State::Fetching,
        ("STATE", "paused") => State::Paused,
        ("STATE", "error") => State::Error,
        _ => return None,
    };
    let (level, progress) = (part(parts.next()?), part(parts.next()?));
    let line = plain_words(rest.lines().next().unwrap_or(""), LINE_MAX);
    parts.next().is_none().then_some(Ask::State(Said { state, level, progress, line }))
}

#[derive(Debug, Default)]
pub struct Turn {
    began: Option<Instant>,
    bytes: usize,
    last: Option<Instant>,
    copied: usize,
    copy_last: Option<Instant>,
    read: bool,
    held: String,
}

impl Turn {
    pub fn press(&mut self, now: Instant) {
        *self = Turn { began: Some(now), ..Turn::default() };
    }

    fn live(&self, now: Instant) -> Result<(), &'static str> {
        match self.began {
            Some(b) if now.saturating_duration_since(b) <= TURN => Ok(()),
            _ => Err(NOT_NOW),
        }
    }

    fn soon(last: Option<Instant>, now: Instant) -> Result<(), &'static str> {
        if last.is_some_and(|l| now.saturating_duration_since(l) < TYPE_GAP) { Err(SLOW_DOWN) } else { Ok(()) }
    }

    pub fn open(&self, now: Instant) -> Result<(), &'static str> {
        self.live(now)?;
        Self::soon(self.last, now)
    }

    pub fn open_copy(&self, now: Instant) -> Result<(), &'static str> {
        self.live(now)?;
        Self::soon(self.copy_last, now)
    }

    pub fn read(&mut self, now: Instant) -> Result<(), &'static str> {
        match self.began {
            Some(b) if !self.read && now.saturating_duration_since(b) <= SELECTION_WITHIN => {
                self.read = true;
                Ok(())
            }
            _ => Err(NOT_NOW),
        }
    }

    pub fn admit(&mut self, now: Instant, len: usize) -> Result<(), &'static str> {
        self.open(now)?;
        if self.bytes + len > TURN_BYTES {
            return Err(TOO_MUCH);
        }
        self.bytes += len;
        self.last = Some(now);
        Ok(())
    }

    pub fn piece(&mut self, now: Instant, words: &str, last: bool) -> Result<Option<String>, &'static str> {
        self.open_copy(now)?;
        if self.copied + words.len() > TURN_BYTES {
            return Err(TOO_MUCH);
        }
        self.copied += words.len();
        self.copy_last = Some(now);
        self.held.push_str(words);
        Ok(last.then(|| std::mem::take(&mut self.held)))
    }
}

pub fn selection_packets(text: &str) -> Vec<String> {
    let mut rest = cut(text.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect(), SELECTION_MAX);
    let mut out = Vec::new();
    while rest.len() > SELECTION_PIECE {
        let at = char_edge(&rest, SELECTION_PIECE);
        out.push(format!("PART\n{}", &rest[..at]));
        rest.drain(..at);
    }
    out.push(format!("{OK}\n{rest}"));
    out
}

pub fn cut(mut text: String, max: usize) -> String {
    text.truncate(char_edge(&text, max));
    text
}

fn char_edge(text: &str, max: usize) -> usize {
    (0..=max.min(text.len())).rev().find(|i| text.is_char_boundary(*i)).unwrap_or(0)
}

#[derive(Debug, Default)]
pub struct Flood {
    since: Option<Instant>,
    count: u32,
}

impl Flood {
    pub fn over(&mut self, now: Instant) -> bool {
        if self.since.is_none_or(|s| now.saturating_duration_since(s) >= Duration::from_secs(1)) {
            (self.since, self.count) = (Some(now), 0);
        }
        self.count += 1;
        self.count > FLOOD
    }
}

pub const PLACES: &str = "trindle/float-places";
pub const CLOSED: &str = "trindle/float-closed";
const KEPT_MAX: usize = 64;

pub type Place = (f32, f32);

pub const START: Place = (1.0, 1.0);

pub fn place_of(text: &str, id: &str) -> Option<Place> {
    text.lines().take(KEPT_MAX).find_map(|line| {
        let mut parts = line.split('\t');
        let good = |p: Option<&str>| p?.parse::<f32>().ok().filter(|n| (0.0..=1.0).contains(n));
        (parts.next() == Some(id)).then(|| Some((good(parts.next())?, good(parts.next())?))).flatten()
    })
}

pub fn with_place(text: &str, id: &str, place: Place) -> String {
    let (x, y) = (place.0.clamp(0.0, 1.0), place.1.clamp(0.0, 1.0));
    let mut out = format!("{id}\t{x:.4}\t{y:.4}\n");
    for line in text.lines().filter(|l| l.split('\t').next() != Some(id)).take(KEPT_MAX - 1) {
        out.push_str(line);
        out.push('\n');
    }
    out
}

pub fn is_closed(text: &str, id: &str) -> bool {
    text.lines().take(KEPT_MAX).any(|l| l == id)
}

pub fn with_closed(text: &str, id: &str, closed: bool) -> String {
    let mut out = if closed { format!("{id}\n") } else { String::new() };
    for line in text.lines().filter(|l| *l != id && crate::plugins::good_id(l)).take(KEPT_MAX - 1) {
        out.push_str(line);
        out.push('\n');
    }
    out
}

pub fn corner(place: Place, size: f64, screen: (f64, f64), edge: f64) -> (f64, f64) {
    let along = |part: f32, whole: f64| {
        let room = (whole - size - 2.0 * edge).max(0.0);
        edge + f64::from(part.clamp(0.0, 1.0)) * room
    };
    (along(place.0, screen.0), along(place.1, screen.1))
}

pub fn place_at(at: (f64, f64), size: f64, screen: (f64, f64), edge: f64) -> Place {
    let part = |at: f64, whole: f64| {
        let room = whole - size - 2.0 * edge;
        if room <= 0.0 { 0.0 } else { ((at - edge) / room).clamp(0.0, 1.0) as f32 }
    };
    (part(at.0, screen.0), part(at.1, screen.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(text: &str) -> Option<Said> {
        match parse(text.as_bytes()) {
            Some(Ask::State(s)) => Some(s),
            _ => None,
        }
    }

    #[test]
    fn a_state_is_read_and_anything_else_is_refused() {
        let s = state("STATE\tlistening\t0.35\t1\nHearing you").unwrap();
        assert_eq!(s, Said { state: State::Listening, level: 0.35, progress: 1.0, line: "Hearing you".into() });
        assert_eq!(state("STATE\tidle\t0\t0").unwrap(), Said::default());
        for (word, is) in [("working", State::Working), ("fetching", State::Fetching), ("paused", State::Paused), ("error", State::Error)] {
            assert_eq!(state(&format!("STATE\t{word}\t0\t0")).unwrap().state, is);
        }
        for bad in ["", "STATE", "STATE\tidle", "STATE\tidle\t0", "STATE\tasleep\t0\t0", "STATE\tidle\t0\t0\t0", "state\tidle\t0\t0",
                    "PRESS", "OK", "STATE idle 0 0", "LIST"] {
            assert_eq!(parse(bad.as_bytes()), None, "{bad:?}");
        }
        assert_eq!(parse(&[b'S', 0xff, 0xfe]), None, "what is not UTF-8 was read");
        assert_eq!(parse(format!("STATE\tidle\t0\t0\n{}", "a".repeat(PACKET_MAX)).as_bytes()), None, "a packet over the limit was read");
    }

    #[test]
    fn numbers_out_of_range_are_nothing_and_the_line_is_plain_and_short() {
        for bad in ["-0.1", "1.01", "NaN", "inf", "-inf", "1e9", "half", "", "0,5"] {
            let s = state(&format!("STATE\tlistening\t{bad}\t{bad}")).unwrap();
            assert_eq!((s.level, s.progress), (0.0, 0.0), "{bad:?}");
        }
        let s = state(&format!("STATE\terror\t0\t0\n<b>No\u{202e} microphone</b>\u{7}{}\nsecond line", "x".repeat(200))).unwrap();
        assert_eq!(s.line.chars().count(), LINE_MAX);
        assert!(!s.line.contains(['\u{202e}', '\u{7}', '\n']), "{:?}", s.line);
        assert!(s.line.starts_with("<b>No microphone</b>"), "markup is shown as the letters it is: {:?}", s.line);
    }

    #[test]
    fn selection_is_asked_with_no_body_only() {
        assert_eq!(parse(b"SELECTION"), Some(Ask::Selection));
        for bad in ["SELECTION\n", "SELECTION\nwords", "SELECTION\tx", "selection", "SELECTION "] {
            assert_eq!(parse(bad.as_bytes()), None, "{bad:?}");
        }
    }

    #[test]
    fn a_press_allows_one_read_soon_after_it_and_no_more() {
        let t0 = crate::common::test_clock::origin();
        let mut turn = Turn::default();
        assert_eq!(turn.read(t0), Err(NOT_NOW), "read before any press");
        turn.press(t0);
        assert_eq!(turn.read(t0 + SELECTION_WITHIN), Ok(()));
        assert_eq!(turn.read(t0 + SELECTION_WITHIN), Err(NOT_NOW), "a second read on one press");
        assert_eq!(turn.read(t0 + TURN), Err(NOT_NOW));
        let t1 = t0 + TURN;
        turn.press(t1);
        assert_eq!(turn.read(t1 + SELECTION_WITHIN + Duration::from_millis(1)), Err(NOT_NOW), "a read long after its press");
        let t2 = t1 + SELECTION_WITHIN * 2;
        turn.press(t2);
        assert_eq!(turn.read(t2), Ok(()), "a new press allowed no read");
        assert!(turn.open(t2 + SELECTION_WITHIN * 2).is_ok(), "the typing turn ended with the read");
    }

    fn joined(packets: &[String]) -> String {
        let (last, parts) = packets.split_last().unwrap();
        let mut whole: String = parts.iter().map(|p| p.strip_prefix("PART\n").unwrap()).collect();
        whole.push_str(last.strip_prefix("OK\n").unwrap());
        whole
    }

    #[test]
    fn the_selection_comes_in_pieces_that_join_back_to_the_whole_and_no_packet_is_over_the_limit() {
        assert_eq!(selection_packets(""), ["OK\n"]);
        assert_eq!(selection_packets("one line"), ["OK\none line"]);
        for unit in ["é", "東", "😀", "aé東😀"] {
            let text = unit.repeat(20_000);
            let packets = selection_packets(&text);
            assert!(packets.iter().all(|p| p.len() <= PACKET_MAX && p.len() <= SELECTION_PIECE + 5), "{unit}");
            assert!(packets[..packets.len() - 1].iter().all(|p| p.starts_with("PART\n")), "{unit}");
            let whole = joined(&packets);
            assert!(whole.len() <= SELECTION_MAX && text.starts_with(&whole), "{unit}");
            assert!(whole.len() > SELECTION_MAX - 4, "{unit}: cut too short");
        }
        let exact = "x".repeat(SELECTION_PIECE);
        assert_eq!(selection_packets(&exact), [format!("OK\n{exact}")]);
        assert_eq!(joined(&selection_packets(&"y".repeat(SELECTION_MAX + 500))).len(), SELECTION_MAX);
        assert_eq!(joined(&selection_packets("a\u{7}b\nc\td\u{1b}")), "ab\nc\td");
    }

    #[test]
    fn words_to_type_hold_no_key_press_and_nothing_hidden() {
        assert_eq!(parse("TYPE\nGrüße, 東京".as_bytes()), Some(Ask::Type("Grüße, 東京".into())));
        let long = "a".repeat(TYPE_MAX);
        assert_eq!(parse(format!("TYPE\n{long}").as_bytes()), Some(Ask::Type(long.clone())));
        for bad in ["TYPE", "TYPE\n", "TYPE\nls\nrm", "TYPE\na\tb", "TYPE\n\u{1b}[A", "TYPE\nback\u{8}", "TYPE\nhid\u{202e}den", "TYPE\twords",
                    &format!("TYPE\n{long}a")] {
            assert_eq!(parse(bad.as_bytes()), None, "{bad:?}");
        }
    }

    #[test]
    fn a_turn_begins_with_a_press_and_has_its_limits() {
        let t0 = crate::common::test_clock::origin();
        let mut turn = Turn::default();
        assert_eq!(turn.admit(t0, 5), Err(NOT_NOW), "words were typed before any press");
        turn.press(t0);
        assert_eq!(turn.admit(t0, TYPE_MAX), Ok(()));
        assert_eq!(turn.admit(t0 + TYPE_GAP - Duration::from_millis(1), 5), Err(SLOW_DOWN));
        let mut now = t0;
        for _ in 1..TURN_BYTES / TYPE_MAX {
            now += TYPE_GAP;
            assert_eq!(turn.admit(now, TYPE_MAX), Ok(()));
        }
        assert_eq!(turn.admit(now + TYPE_GAP, 1), Err(TOO_MUCH));
        turn.press(now);
        assert_eq!(turn.admit(now + TURN, 1), Ok(()), "a new press did not begin a new turn");
        assert_eq!(turn.admit(now + TURN + Duration::from_millis(1), 1), Err(NOT_NOW), "the turn outlasted its time");
    }

    #[test]
    fn part_and_clip_take_the_words_type_does_and_no_others() {
        assert_eq!(parse("PART\nGrüße".as_bytes()), Some(Ask::Part("Grüße".into())));
        assert_eq!(parse("CLIP\n東京".as_bytes()), Some(Ask::Clip("東京".into())));
        let long = "a".repeat(TYPE_MAX + 1);
        for head in ["PART", "CLIP"] {
            for bad in [String::new(), "\n".into(), "\nls\nrm".into(), "\na\tb".into(), "\nhid\u{202e}den".into(), format!("\n{long}")] {
                assert_eq!(parse(format!("{head}{bad}").as_bytes()), None, "{head}{bad:?}");
            }
        }
        assert_eq!(parse(b"CLIP"), None);
        assert_eq!(parse(b"CLIP\twords"), None);
    }

    #[test]
    fn pieces_are_held_in_order_and_given_whole_by_the_last_and_a_new_press_drops_them() {
        let t0 = crate::common::test_clock::origin();
        let mut turn = Turn::default();
        assert_eq!(turn.piece(t0, "a", false), Err(NOT_NOW), "a piece was held outside a turn");
        turn.press(t0);
        assert_eq!(turn.piece(t0, "one ", false), Ok(None));
        assert_eq!(turn.piece(t0 + TYPE_GAP - Duration::from_millis(1), "x", false), Err(SLOW_DOWN));
        assert_eq!(turn.piece(t0 + TYPE_GAP, "two ", false), Ok(None));
        assert_eq!(turn.piece(t0 + TYPE_GAP * 2, "three", true), Ok(Some("one two three".into())));
        assert_eq!(turn.piece(t0 + TYPE_GAP * 3, "again", true), Ok(Some("again".into())), "what was copied was held on");
        assert_eq!(turn.piece(t0 + TYPE_GAP * 4, "left", false), Ok(None));
        turn.press(t0 + TYPE_GAP * 5);
        assert_eq!(turn.piece(t0 + TYPE_GAP * 6, "new", true), Ok(Some("new".into())), "a new press kept the old pieces");
        assert_eq!(turn.piece(t0 + TYPE_GAP * 7 + TURN, "late", true), Err(NOT_NOW));
    }

    #[test]
    fn copied_bytes_are_counted_apart_from_typed_ones() {
        let t0 = crate::common::test_clock::origin();
        let mut turn = Turn::default();
        turn.press(t0);
        let big = "a".repeat(TYPE_MAX);
        let mut now = t0;
        for _ in 0..TURN_BYTES / TYPE_MAX {
            assert_eq!(turn.piece(now, &big, false), Ok(None));
            now += TYPE_GAP;
        }
        assert_eq!(turn.piece(now, "a", false), Err(TOO_MUCH));
        assert_eq!(turn.admit(now, TYPE_MAX), Ok(()), "copying used up the typing");
        let mut turn = Turn::default();
        turn.press(t0);
        assert_eq!(turn.admit(t0, TYPE_MAX), Ok(()));
        assert_eq!(turn.piece(t0, "a", true), Ok(Some("a".into())), "typing was in step with copying");
        assert_eq!(turn.admit(t0 + TYPE_GAP / 2, 1), Err(SLOW_DOWN));
        assert_eq!(turn.open_copy(t0 + TYPE_GAP / 2), Err(SLOW_DOWN));
    }

    #[test]
    fn a_closed_button_is_kept_by_id_read_as_hostile_and_open_again_when_shown() {
        let text = with_closed("", "org.example.a", true);
        let text = with_closed(&text, "org.example.b", true);
        assert!(is_closed(&text, "org.example.a") && is_closed(&text, "org.example.b") && !is_closed(&text, "org.example.c"));
        let text = with_closed(&text, "org.example.a", true);
        assert_eq!(text.lines().count(), 2, "an id was kept twice");
        let text = with_closed(&text, "org.example.a", false);
        assert!(!is_closed(&text, "org.example.a") && is_closed(&text, "org.example.b"));
        assert!(!with_closed("evil id\n../x\n", "org.example.a", true).contains("evil"), "a line that is no id was kept");
        let mut many = String::new();
        for n in 0..200 {
            many = with_closed(&many, &format!("org.example.n{n}"), true);
        }
        assert_eq!(many.lines().count(), KEPT_MAX);
    }

    #[test]
    fn a_flood_is_counted_by_the_second() {
        let t0 = crate::common::test_clock::origin();
        let mut flood = Flood::default();
        assert!((0..FLOOD).all(|_| !flood.over(t0)));
        assert!(flood.over(t0));
        assert!(!flood.over(t0 + Duration::from_secs(1)), "a new second did not start the count again");
    }

    #[test]
    fn a_place_is_kept_for_each_plugin_and_read_as_hostile() {
        let text = with_place("", "org.example.a", (0.25, 0.75));
        let text = with_place(&text, "org.example.b", (2.0, -1.0));
        assert_eq!(place_of(&text, "org.example.a"), Some((0.25, 0.75)));
        assert_eq!(place_of(&text, "org.example.b"), Some((1.0, 0.0)), "a place off the screen was kept as it came");
        let text = with_place(&text, "org.example.a", (0.5, 0.5));
        assert_eq!(place_of(&text, "org.example.a"), Some((0.5, 0.5)));
        assert_eq!(text.lines().count(), 2, "an old place was kept beside the new one");
        for bad in ["org.example.a\t2\t0.5\n", "org.example.a\tNaN\t0.5\n", "org.example.a\t0.5\n", "org.example.a 0.5 0.5\n"] {
            assert_eq!(place_of(bad, "org.example.a"), None, "{bad:?}");
        }
        let mut many = String::new();
        for n in 0..200 {
            many = with_place(&many, &format!("org.example.n{n}"), START);
        }
        assert_eq!(many.lines().count(), KEPT_MAX);
    }

    #[test]
    fn the_button_stays_wholly_on_its_screen() {
        let (size, screen, edge) = (56.0, (1920.0, 1080.0), 12.0);
        assert_eq!(corner(START, size, screen, edge), (1920.0 - 56.0 - 12.0, 1080.0 - 56.0 - 12.0));
        assert_eq!(corner((0.0, 0.0), size, screen, edge), (12.0, 12.0));
        assert_eq!(corner((7.0, -3.0), size, screen, edge), (1852.0, 12.0));
        assert_eq!(corner(START, size, (40.0, 40.0), edge), (12.0, 12.0), "a screen smaller than the button");
        for at in [(12.0, 12.0), (500.0, 300.0), (1852.0, 1012.0)] {
            let back = corner(place_at(at, size, screen, edge), size, screen, edge);
            assert!((back.0 - at.0).abs() < 0.01 && (back.1 - at.1).abs() < 0.01, "{at:?} came back as {back:?}");
        }
        assert_eq!(place_at((-50.0, 5000.0), size, screen, edge), (0.0, 1.0));
        assert_eq!(place_at((5.0, 5.0), size, (40.0, 40.0), edge), (0.0, 0.0));
    }
}
