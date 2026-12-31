//! The compositor's own words, wherever it draws any.

mod apart;

use std::collections::VecDeque;
use std::ops::Range;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use smithay::reexports::calloop::{ping, LoopHandle};
use trindle_shared::words_list::plain_line;
use trindle_toolkit::colour::Colour;
use trindle_toolkit::text::{Fonts, Layout, Style};
use unicode_segmentation::UnicodeSegmentation;

use crate::shell::ssd::{Paint, FONT_PX, TITLE_MAX_CHARS};

pub use apart::run_if_asked;

const BOLD: u16 = 700;
const PLAIN: u16 = 400;

const LETTERS_PX: f32 = FONT_PX * 2048.0 / 2478.0;

const MOST_WIDE: usize = 8_400;
const MOST_TALL: usize = 400;

const A_MOMENT: Duration = Duration::from_millis(2);

const MOST_KEPT: usize = 24;
const MOST_WAITING: usize = 64;

const LET_GO_AFTER: Duration = Duration::from_secs(30);

const PAUSE: Duration = Duration::from_millis(100);
const LONGEST_PAUSE: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Ask {
    text: String,
    bold: bool,
    size: f32,
    room: f32,
    ink: [f32; 4],
}

impl Ask {
    pub(crate) fn new(text: &str, bold: bool, scale: f32, ink: [f32; 4], room: f32) -> Ask {
        Ask { text: clean(text), bold, size: LETTERS_PX * scale, room, ink }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub(crate) fn answers(&self, line: &Line, other: &Ask) -> bool {
        let whole = !line.cut && line.width <= other.room;
        self.text == other.text && self.bold == other.bold && self.size == other.size && self.ink == other.ink
            && (self.room == other.room || whole)
    }
}

fn clean(text: &str) -> String {
    plain_line(text, TITLE_MAX_CHARS, TITLE_MAX_CHARS)
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Line {
    pub(crate) width: f32,
    cut: bool,
    across: usize,
    down: usize,
    left: usize,
    baseline: usize,
    pixels: Vec<u8>,
}

impl Line {
    pub(crate) fn lay(&self, px: &mut [Paint], pw: usize, x: f32, baseline: f32, within: Range<f32>) {
        let (x0, y0) = (x.round() as i64 - self.left as i64, baseline.round() as i64 - self.baseline as i64);
        let ph = px.len() / pw.max(1);
        let (from, to) = (within.start.max(0.0) as i64, (within.end.max(0.0) as i64).min(pw as i64));
        for (row, line) in self.pixels.chunks_exact((self.across * 4).max(1)).enumerate() {
            let y = y0 + row as i64;
            if y < 0 || y >= ph as i64 {
                continue;
            }
            for (col, dot) in line.chunks_exact(4).enumerate() {
                let x = x0 + col as i64;
                if x >= from && x < to && dot[3] > 0 {
                    let at = y as usize * pw + x as usize;
                    px[at] = Paint(std::array::from_fn(|i| dot[i] as f32 / 255.0)).over(px[at]);
                }
            }
        }
    }
}

fn fitted(fonts: &Fonts, style: &Style, text: &str, room: f32) -> Option<(Layout, bool)> {
    let whole = fonts.layout(text, style, None);
    if whole.widest() <= room {
        return Some((whole, false));
    }
    let ends: Vec<usize> = text.grapheme_indices(true).map(|(at, _)| at).collect();
    let (mut fits, mut from, mut over) = (None, 0, ends.len());
    while from < over {
        let keep = from + (over - from) / 2;
        let cut = fonts.layout(&format!("{}…", text[..ends[keep]].trim_end()), style, None);
        if cut.widest() <= room {
            fits = Some(cut);
            from = keep + 1;
        } else {
            over = keep;
        }
    }
    fits.map(|l| (l, true))
}

fn draw(fonts: &Fonts, ask: &Ask) -> Line {
    let style = Style { weight: if ask.bold { BOLD } else { PLAIN }, ..Style::new(ask.size) };
    let Some((layout, cut)) = fitted(fonts, &style, &ask.text, ask.room) else { return Line { cut: true, ..Line::default() } };
    let width = layout.widest();
    let left = ask.size.ceil() as usize;
    let (baseline, below) = ((ask.size * 2.1).ceil() as usize, ask.size.ceil() as usize);
    let (across, down) = ((width.ceil() as usize).saturating_add(2 * left).min(MOST_WIDE), (baseline + below).min(MOST_TALL));
    let Some(mut picture) = tiny_skia::Pixmap::new(across as u32, down as u32) else { return Line::default() };
    let stands = layout.lines.first().map_or(0.0, |l| l.baseline);
    let [r, g, b, a] = ask.ink;
    fonts.draw(&mut picture.as_mut(), &layout, left as f32, baseline as f32 - stands, Colour { r, g, b, a });
    Line { width, cut, across, down, left, baseline, pixels: picture.take() }
}

trait Drawer {
    fn draw(&mut self, ask: &Ask) -> Option<Line>;
    fn let_go(&mut self);
}

#[derive(Clone, Copy, PartialEq)]
enum Turn {
    First,
    Again,
}

struct Failed {
    text: String,
    times: u32,
    until: Option<Instant>,
}

struct Asked {
    waiting: VecDeque<Ask>,
    doing: [Option<Ask>; 2],
    kept: VecDeque<(Ask, Arc<Line>)>,
    failed: VecDeque<Failed>,
    quick: bool,
}

impl Asked {
    fn find(&mut self, ask: &Ask) -> Option<Arc<Line>> {
        let at = self.kept.iter().position(|(a, line)| a.answers(line, ask))?;
        let found = self.kept.remove(at)?;
        let line = found.1.clone();
        self.kept.push_front(found);
        Some(line)
    }

    fn keep(&mut self, ask: Ask, line: Line) {
        self.failed.retain(|f| f.text != ask.text);
        self.kept.push_front((ask, Arc::new(line)));
        self.kept.truncate(MOST_KEPT);
    }

    fn failure(&self, ask: &Ask) -> Option<&Failed> {
        self.failed.iter().find(|f| f.text == ask.text)
    }

    fn could_not(&mut self, ask: &Ask, now: Instant) {
        let times = self.failure(ask).map_or(0, |f| f.times).saturating_add(1);
        self.failed.retain(|f| f.text != ask.text);
        self.failed.push_front(Failed { text: ask.text.clone(), times, until: Some(now + pause(times)) });
        self.failed.truncate(MOST_WAITING);
        self.waiting.retain(|a| a.text != ask.text);
    }

    fn turn(&self, ask: &Ask) -> Turn {
        if self.failure(ask).is_some() { Turn::Again } else { Turn::First }
    }

    fn busy(&self) -> bool {
        self.doing[Turn::First as usize].is_some() || self.waiting.iter().any(|a| self.turn(a) == Turn::First)
    }

    fn take(&mut self, turn: Turn) -> Option<Ask> {
        let at = self.waiting.iter().position(|a| self.turn(a) == turn)?;
        let ask = self.waiting.remove(at)?;
        self.doing[turn as usize] = Some(ask.clone());
        Some(ask)
    }

    fn pause_over(&mut self, now: Instant) -> bool {
        let mut over = false;
        for failed in self.failed.iter_mut().filter(|f| f.until.is_some_and(|at| at <= now)) {
            failed.until = None;
            over = true;
        }
        over
    }
}

struct Desk {
    asked: Mutex<Asked>,
    news: Condvar,
    drawn: Condvar,
    moment: Duration,
}

impl Desk {
    const fn new(moment: Duration) -> Desk {
        let asked = Asked { waiting: VecDeque::new(), doing: [None, None], kept: VecDeque::new(), failed: VecDeque::new(), quick: false };
        Desk { asked: Mutex::new(asked), news: Condvar::new(), drawn: Condvar::new(), moment }
    }

    fn asked(&self) -> MutexGuard<'_, Asked> {
        self.asked.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn line(&self, ask: &Ask) -> Option<Arc<Line>> {
        let mut asked = self.asked();
        if let Some(line) = asked.find(ask) {
            return Some(line);
        }
        if asked.failure(ask).is_some_and(|f| f.until.is_some()) {
            return None;
        }
        let worth_it = asked.quick && asked.turn(ask) == Turn::First && !asked.busy();
        if !asked.doing.iter().flatten().chain(&asked.waiting).any(|a| a == ask) {
            if asked.waiting.len() >= MOST_WAITING {
                asked.waiting.pop_front();
            }
            asked.waiting.push_back(ask.clone());
            self.news.notify_all();
        }
        if !worth_it {
            return None;
        }
        let waited = self.drawn.wait_timeout_while(asked, self.moment, |a| a.busy());
        waited.unwrap_or_else(|e| e.into_inner()).0.find(ask)
    }

    fn next(&self, turn: Turn, let_go: &mut dyn FnMut()) -> Option<Ask> {
        let mut let_go_at = Some(Instant::now() + LET_GO_AFTER);
        let mut asked = self.asked();
        loop {
            let now = Instant::now();
            if turn == Turn::Again && asked.pause_over(now) {
                return None;
            }
            if let Some(ask) = asked.take(turn) {
                return Some(ask);
            }
            if let_go_at.is_some_and(|at| at <= now) {
                let_go_at = None;
                asked.quick &= turn != Turn::First;
                drop(asked);
                let_go();
                asked = self.asked();
                continue;
            }
            let pauses = asked.failed.iter().filter_map(|f| f.until).filter(|_| turn == Turn::Again);
            asked = match pauses.chain(let_go_at).min() {
                Some(at) => self.news.wait_timeout(asked, at - now).unwrap_or_else(|e| e.into_inner()).0,
                None => self.news.wait(asked).unwrap_or_else(|e| e.into_inner()),
            };
        }
    }

    fn draw_next(&self, turn: Turn, drawer: &mut dyn Drawer) -> bool {
        let Some(ask) = self.next(turn, &mut || drawer.let_go()) else { return true };
        let line = drawer.draw(&ask);
        let could = line.is_some();
        let mut asked = self.asked();
        asked.doing[turn as usize] = None;
        if turn == Turn::First {
            asked.quick = could;
        }
        match line {
            Some(line) => asked.keep(ask, line),
            None => asked.could_not(&ask, Instant::now()),
        }
        drop(asked);
        self.drawn.notify_all();
        self.news.notify_all();
        could
    }
}

fn pause(failed: u32) -> Duration {
    PAUSE.saturating_mul(1 << failed.saturating_sub(1).min(16)).min(LONGEST_PAUSE)
}

static WAKE: Mutex<Option<ping::Ping>> = Mutex::new(None);

pub(crate) fn watch<D: 'static>(handle: &LoopHandle<'static, D>) {
    let Ok((wake, woken)) = ping::make_ping() else { return };
    if handle.insert_source(woken, |_, _, _| {}).is_ok() {
        *WAKE.lock().unwrap_or_else(|e| e.into_inner()) = Some(wake);
    }
}

#[cfg(not(test))]
fn desk() -> &'static Desk {
    static DESK: Desk = Desk::new(A_MOMENT);
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        for turn in [Turn::First, Turn::Again] {
            let started = std::thread::Builder::new().name("words".into()).spawn(move || {
                let mut drawer = apart::Apart::own();
                loop {
                    if DESK.draw_next(turn, &mut drawer) {
                        if let Some(wake) = &*WAKE.lock().unwrap_or_else(|e| e.into_inner()) {
                            wake.ping();
                        }
                    }
                }
            });
            if let Err(e) = started {
                tracing::warn!("no words can be drawn: {e}");
            }
        }
    });
    &DESK
}

#[cfg(not(test))]
pub(crate) fn line(ask: &Ask) -> Option<Arc<Line>> {
    desk().line(ask)
}

#[cfg(test)]
pub(crate) use tests::{late, line, once_failed};

pub(crate) fn width(text: &str) -> Option<f32> {
    line(&Ask::new(text, false, 1.0, [1.0; 4], f32::INFINITY)).map(|l| l.width)
}

#[cfg(test)]
mod tests;
