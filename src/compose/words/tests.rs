use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::io::Cursor;
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, Sender};

use trindle_toolkit::lang::tags_of;

use super::apart::{ask_bytes, read_line, serve, Apart};
use super::*;
use crate::test_clock::origin;

extern "C" fn apart_if_asked() {
    run_if_asked();
}
#[used]
#[link_section = ".init_array"]
static APART: extern "C" fn() = apart_if_asked;

thread_local! {
    static FONTS: Fonts = Fonts::new();
    static LATE: Cell<bool> = const { Cell::new(false) };
    static AT_DESK: RefCell<Option<Arc<Desk>>> = const { RefCell::new(None) };
}

pub(crate) fn line(ask: &Ask) -> Option<Arc<Line>> {
    if let Some(desk) = AT_DESK.with_borrow(Clone::clone) {
        return desk.line(ask);
    }
    (!LATE.get()).then(|| FONTS.with(|fonts| Arc::new(draw(fonts, ask))))
}

fn long_after() -> Instant {
    origin() + Duration::from_secs(86_400)
}

pub(crate) fn late(late: bool) {
    LATE.set(late);
}

#[derive(Default)]
struct FailsOnce(BTreeSet<String>);

impl Drawer for FailsOnce {
    fn draw(&mut self, ask: &Ask) -> Option<Line> {
        (!self.0.insert(ask.text.clone())).then(|| FONTS.with(|fonts| draw(fonts, ask)))
    }

    fn let_go(&mut self) {}
}

pub(crate) fn once_failed<T>(mut look: impl FnMut() -> Option<T>) -> T {
    let desk = Arc::new(Desk::new(Duration::ZERO));
    let mut drawer = FailsOnce::default();
    AT_DESK.set(Some(desk.clone()));
    let mut got = None;
    for _ in 0..40 {
        got = look();
        if got.is_some() {
            break;
        }
        for turn in [Turn::First, Turn::Again] {
            let waits = || {
                let asked = desk.asked();
                asked.waiting.iter().any(|a| asked.turn(a) == turn)
            };
            while waits() {
                desk.draw_next(turn, &mut drawer);
            }
        }
        desk.asked().pause_over(long_after());
    }
    AT_DESK.set(None);
    assert!(!drawer.0.is_empty(), "no words were asked for");
    got.expect("the words never came")
}

const WHITE: [f32; 4] = [1.0; 4];
const ARABIC: &str = "الأذونات في النظام";

fn ask(text: &str, room: f32) -> Ask {
    Ask::new(text, true, 1.0, WHITE, room)
}

fn inked(line: &Line) -> usize {
    line.pixels.chunks_exact(4).filter(|p| p[3] > 0).count()
}

fn words_of(tag: &str) -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("share/lang").join(tag);
    let mut all = String::new();
    for file in std::fs::read_dir(dir).unwrap().flatten().filter(|f| f.path().extension().is_some_and(|x| x == "ftl")) {
        let text = std::fs::read_to_string(file.path()).unwrap();
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let value = if line.starts_with(' ') { line } else { line.split_once('=').map_or("", |(_, v)| v) };
            all.push_str(value);
            all.push('\n');
        }
    }
    all
}

fn languages() -> Vec<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("share/lang");
    std::fs::read_dir(dir).unwrap().flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().into_string().unwrap()).collect()
}

const DEPENDED_ON: [(&str, &str); 3] = [("Noto Sans CJK", "fonts-noto-cjk"), ("Noto Color Emoji", "fonts-noto-color-emoji"), ("Noto ", "fonts-noto-core")];

#[test]
fn every_languages_words_have_their_letters() {
    let packages = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/packages.txt")).unwrap();
    let packages: BTreeSet<&str> = packages.lines().filter_map(|l| l.split_whitespace().next()).collect();
    for tag in languages() {
        let fonts = Fonts::for_language(&tags_of(&tag));
        let letters: BTreeSet<char> = words_of(&tag).chars().filter(|c| !c.is_control()).collect();
        let letters: String = letters.into_iter().collect();
        for weight in [PLAIN, BOLD] {
            let style = Style { weight, ..Style::new(LETTERS_PX) };
            for (range, family) in fonts.fallbacks(&letters, &style) {
                let family = family.unwrap_or_else(|| panic!("{tag}: no font has {:?}", &letters[range.clone()]));
                if family == trindle_toolkit::text::FAMILY {
                    continue;
                }
                let from = DEPENDED_ON.iter().find(|(name, _)| family.starts_with(name));
                let (_, package) = from.unwrap_or_else(|| panic!("{tag}: {:?} is drawn with {family}, of no package depended on", &letters[range]));
                assert!(packages.contains(package), "{tag}: {family} is in {package}, which is not depended on");
            }
            for word in words_of(&tag).lines().filter(|w| !w.is_empty()).take(200) {
                let laid = fonts.layout(&clean(word), &style, None);
                assert!(laid.lines.iter().flat_map(|l| &l.glyphs).all(|g| g.glyph != 0), "{tag}: {word} has a letter missing");
            }
        }
    }
}

#[test]
fn latin_letters_are_the_size_of_the_font() {
    use ab_glyph::{Font, FontRef, ScaleFont, VariableFont};
    let file = include_bytes!("../../../share/fonts/trindle-sans/TrindleSans-Variable.ttf");
    for bold in [true, false] {
        let mut font = FontRef::try_from_slice(file).unwrap();
        font.set_variation(b"wght", if bold { BOLD } else { PLAIN }.into());
        let font = font.as_scaled(FONT_PX * 2.0);
        for text in ["llllllllll", "HHHHHHHH", "nnnnnnnn"] {
            let far: f32 = text.chars().map(|c| font.h_advance(font.glyph_id(c))).sum();
            let drawn = line(&Ask::new(text, bold, 2.0, WHITE, f32::INFINITY)).unwrap().width;
            assert!((far - drawn).abs() < 1.5, "{text}: {drawn} across, not {far}");
        }
    }
}

#[test]
fn arabic_is_joined_and_hindi_is_shaped() {
    let fonts = Fonts::new();
    let glyphs = |text: &str| fonts.layout(text, &Style::new(LETTERS_PX), None).lines[0].glyphs.iter().map(|g| g.glyph).collect::<Vec<_>>();
    let joined = glyphs("ببب");
    assert_eq!(joined.iter().collect::<BTreeSet<_>>().len(), 3, "the start, middle and end of a word are one shape: {joined:?}");
    assert!(joined.iter().all(|g| !glyphs("ب").contains(g)), "a letter on its own and one in a word are one shape");
    assert!(glyphs("क्ष").len() < 3, "a joined letter was drawn as its parts");
}

fn ends(layout: &Layout) -> (usize, usize) {
    let glyphs = &layout.lines[0].glyphs;
    let left = glyphs.iter().min_by(|a, b| a.x.total_cmp(&b.x)).unwrap().at;
    (left, glyphs.iter().max_by(|a, b| a.x.total_cmp(&b.x)).unwrap().at)
}

#[test]
fn a_long_title_loses_its_end_whichever_way_it_is_read() {
    let fonts = Fonts::new();
    let style = Style { weight: BOLD, ..Style::new(LETTERS_PX) };
    let cases = [
        ("Quarterly figures, final version", false),
        ("Figures الأذونات في النظام", false),
        (ARABIC, true),
        ("الأذونات في النظام - Firefox Web Browser", true),
        ("权限设置以及其他很长的标题", false),
        ("अनुमतियाँ और सेटिंग्स का लंबा शीर्षक", false),
    ];
    for (text, right_to_left) in cases {
        let whole = fonts.layout(text, &style, None).widest();
        assert!(!fitted(&fonts, &style, text, whole).unwrap().1);
        for share in [0.9, 0.6, 0.3] {
            let (cut, was_cut) = fitted(&fonts, &style, text, whole * share).unwrap();
            assert!(was_cut && cut.widest() <= whole * share, "{text} at {share}");
            let last = cut.lines[0].glyphs.iter().map(|g| g.at).max().unwrap();
            let (left, right) = ends(&cut);
            assert_eq!(if right_to_left { left } else { right }, last, "{text} at {share}: the dots are not at its end");
        }
        assert!(fitted(&fonts, &style, text, 1.0).is_none(), "dots were drawn where they do not fit");
    }
}

#[test]
fn a_mixed_title_is_drawn_whole() {
    let line = line(&ask("Figures الأذونات 权限 अनुमति 😀", f32::INFINITY)).unwrap();
    assert!(!line.cut && line.width > 90.0 && inked(&line) > 500);
    let row = line.across * 4;
    let solid = |p: &[u8]| p.chunks_exact(4).any(|p| p[3] > 0);
    assert!(!solid(&line.pixels[..row]) && !solid(&line.pixels[line.pixels.len() - row..]));
}

#[test]
fn a_hostile_title_is_made_plain() {
    assert_eq!(clean("Bank\u{202e}moc.live\u{202c}"), "Bankmoc.live");
    assert_eq!(clean("\u{200f}\u{2067}a\u{2069}\u{61c}b\u{200e}"), "ab");
    assert_eq!(clean("one\ntwo\r\tthree\u{2028}four\u{0}\u{7f}\u{9b}"), "one two  three four");
    assert_eq!(clean("\u{202e}\n\u{200b} \u{feff}"), "");
    assert_eq!(clean(&format!("a{}b", "\u{301}".repeat(5_000))).chars().count(), 13);
    let long = clean(&"W".repeat(1_000_000));
    assert!(long.chars().count() == TITLE_MAX_CHARS && long.ends_with("W…"), "cut with nothing to show it");
    for kept in ["می\u{200c}خواهم", "क्\u{200d}ष", "👩🏻\u{200d}❤\u{fe0f}\u{200d}💋\u{200d}👨🏼"] {
        assert_eq!(clean(kept), kept);
    }
}

#[test]
fn any_title_can_be_drawn() {
    let odd: Vec<char> = "aW ا ب ل\u{64e}\u{301}\u{fe0f}\u{200d}\u{200c}क\u{94d}ष\u{93f}权\u{1f1ec}\u{1f1e7}😀👩\u{10ffff}\u{e000}\u{fffd}ﷺ\u{a9c5}\u{12031}\u{e0101}ก\u{e33}\u{e4b}한\u{1112}\u{1175}".chars().collect();
    let mut turn = 0x9e37_79b9_u32;
    let mut roll = |most: usize| {
        turn ^= turn << 13;
        turn ^= turn >> 17;
        turn ^= turn << 5;
        turn as usize % most
    };
    for _ in 0..150 {
        let title: String = (0..roll(60)).map(|_| odd[roll(odd.len())]).collect();
        let room = roll(400) as f32;
        let line = line(&ask(&title, room)).unwrap();
        assert!(line.width <= room && line.across <= MOST_WIDE && line.down <= MOST_TALL, "{title:?}");
        assert_eq!(line.pixels.len(), line.across * line.down * 4);
    }
    let vast = line(&Ask::new(&"ﷺ".repeat(300), true, 12.0, WHITE, f32::INFINITY)).unwrap();
    assert!(vast.across <= MOST_WIDE && vast.down <= MOST_TALL);
}

#[test]
fn words_stay_in_their_columns() {
    let line = line(&ask("Terminal", f32::INFINITY)).unwrap();
    let mut px = vec![Paint::CLEAR; 100 * 32];
    line.lay(&mut px, 100, 90.0, 21.0, 0.0..95.0);
    line.lay(&mut px, 100, -20.0, 2.0, 5.0..95.0);
    line.lay(&mut px, 100, 40.0, 500.0, 0.0..100.0);
    let columns: BTreeSet<usize> = px.iter().enumerate().filter(|(_, p)| p.0[3] > 0.0).map(|(i, _)| i % 100).collect();
    assert!(columns.contains(&92) && columns.contains(&6));
    assert!(columns.iter().all(|x| (5..95).contains(x)), "{columns:?}");
}

struct Gated {
    asked: Sender<String>,
    go: Receiver<bool>,
}

impl Drawer for Gated {
    fn draw(&mut self, ask: &Ask) -> Option<Line> {
        self.asked.send(ask.text.clone()).unwrap();
        self.go.recv().unwrap().then(|| Line { width: 10.0, ..Line::default() })
    }

    fn let_go(&mut self) {}
}

#[test]
fn a_frame_never_waits_for_words_that_are_slow_and_has_them_when_they_are_there() {
    let desk = Arc::new(Desk::new(A_MOMENT));
    let ((asked, was_asked), (go, gate)) = (channel(), channel());
    let theirs = desk.clone();
    let drawing = std::thread::spawn(move || {
        let mut drawer = Gated { asked, go: gate };
        (0..2).map(|_| theirs.draw_next(Turn::First, &mut drawer)).collect::<Vec<_>>()
    });
    let (one, two) = (ask("one", 50.0), ask("two", 50.0));
    assert_eq!(desk.line(&one), None);
    assert_eq!(was_asked.recv().unwrap(), "one");
    for _ in 0..5 {
        assert_eq!(desk.line(&one), None);
        assert_eq!(desk.line(&two), None);
    }
    assert_eq!(desk.asked().waiting.len(), 1, "words were asked for twice");
    go.send(true).unwrap();
    assert_eq!(was_asked.recv().unwrap(), "two");
    assert_eq!(desk.line(&one).unwrap().width, 10.0);
    assert!(desk.line(&ask("one", 20.0)).is_some());
    go.send(true).unwrap();
    assert_eq!(drawing.join().unwrap(), [true, true]);
    assert!(desk.asked().quick);
}

#[test]
fn words_that_could_not_be_drawn_are_asked_for_again_after_their_pause() {
    let desk = Desk::new(Duration::ZERO);
    let bad = ask("bad", 50.0);
    let mut drawer = FailsOnce::default();
    assert_eq!(desk.line(&bad), None);
    assert_eq!(desk.line(&ask("bad", 70.0)), None);
    assert!(!desk.draw_next(Turn::First, &mut drawer));
    assert!(!desk.asked().quick && desk.asked().kept.is_empty(), "a failure was kept as an answer");
    desk.asked().failed[0].until = Some(long_after());
    for room in 0..5 {
        assert_eq!(desk.line(&ask("bad", 50.0 + room as f32)), None);
    }
    assert!(desk.asked().waiting.is_empty(), "words that cannot be drawn are asked for at every frame");
    desk.asked().failed[0].until = Some(origin());
    assert!(desk.draw_next(Turn::Again, &mut drawer), "nothing woke the loop");
    assert!(!desk.asked().pause_over(long_after()), "the loop would be woken for ever");
    assert_eq!(desk.line(&bad), None);
    assert!(desk.draw_next(Turn::Again, &mut drawer));
    assert!(desk.line(&bad).is_some_and(|l| l.width > 0.0) && desk.asked().failed.is_empty());
}

#[test]
fn the_end_of_a_pause_is_waited_for() {
    let desk = Desk::new(Duration::ZERO);
    desk.asked().could_not(&ask("bad", 50.0), origin());
    assert!(desk.draw_next(Turn::Again, &mut FailsOnce::default()));
    assert!(desk.asked().failed[0].until.is_none());
}

#[test]
fn words_that_keep_failing_are_tried_less_and_less() {
    let desk = Desk::new(Duration::ZERO);
    let now = origin();
    for times in 1..20 {
        let mut asked = desk.asked();
        asked.could_not(&ask("bad", times as f32), now);
        assert_eq!((asked.failed.len(), asked.failed[0].until), (1, Some(now + pause(times))));
    }
}

#[test]
fn words_that_never_come_do_not_hold_up_the_others() {
    let desk = Arc::new(Desk::new(Duration::ZERO));
    let bad = ask("bad", 50.0);
    desk.asked().could_not(&bad, origin());
    desk.asked().pause_over(long_after());
    assert_eq!(desk.line(&bad), None);
    let ((asked, was_asked), (go, gate)) = (channel(), channel());
    let theirs = desk.clone();
    let stuck = std::thread::spawn(move || theirs.draw_next(Turn::Again, &mut Gated { asked, go: gate }));
    assert_eq!(was_asked.recv().unwrap(), "bad");
    let mut drawer = FailsOnce(["one", "two"].map(String::from).into());
    for text in ["one", "two"] {
        assert_eq!(desk.line(&ask(text, 50.0)), None);
        assert!(desk.draw_next(Turn::First, &mut drawer));
        assert!(desk.line(&ask(text, 50.0)).is_some());
    }
    assert!(desk.asked().quick && !desk.asked().busy(), "a frame would wait for words that never come");
    go.send(false).unwrap();
    assert!(!stuck.join().unwrap());
    assert_eq!(desk.asked().failed[0].times, 2);
}

#[test]
fn what_waits_and_what_is_kept_are_held_to_a_number() {
    let desk = Desk::new(A_MOMENT);
    for i in 0..500 {
        assert_eq!(desk.line(&ask(&format!("t{i}"), 9.0)), None);
        desk.asked().keep(ask(&format!("k{i}"), 9.0), Line::default());
    }
    let asked = desk.asked();
    assert_eq!((asked.waiting.len(), asked.kept.len()), (MOST_WAITING, MOST_KEPT));
    assert_eq!(asked.waiting.back(), Some(&ask("t499", 9.0)), "the newest was the one let go");
    drop(asked);
    for i in 0..500 {
        desk.asked().could_not(&ask(&format!("f{i}"), 9.0), origin());
    }
    assert_eq!(desk.asked().failed.len(), MOST_WAITING);
}

#[test]
fn a_pause_grows_and_has_a_longest() {
    assert_eq!(pause(1), PAUSE);
    assert_eq!(pause(3), PAUSE * 4);
    assert_eq!(pause(u32::MAX), LONGEST_PAUSE);
}

#[test]
fn a_line_drawn_for_one_room_is_used_in_another_only_where_it_is_the_same() {
    let whole = Line { width: 30.0, ..Line::default() };
    let cut = Line { width: 30.0, cut: true, ..Line::default() };
    let had = ask("Terminal", 40.0);
    assert!(had.answers(&whole, &ask("Terminal", 31.0)) && had.answers(&cut, &had));
    assert!(!had.answers(&whole, &ask("Terminal", 29.0)), "it does not fit");
    assert!(!had.answers(&cut, &ask("Terminal", 90.0)), "there is room for more of it");
    assert!(!had.answers(&whole, &ask("Files", 40.0)));
}

#[test]
fn the_program_apart_draws_the_same_and_comes_back() {
    let mut apart = Apart::own();
    for text in ["Terminal", ARABIC, "权限设置"] {
        let ask = ask(text, 60.0);
        assert_eq!(apart.draw(&ask).as_ref(), line(&ask).as_deref(), "{text}");
    }
    let first = apart.id().unwrap();
    apart.end();
    assert_eq!(apart.draw(&ask("Files", 60.0)), None);
    assert!(apart.draw(&ask("Files", 60.0)).is_some(), "it did not come back");
    assert_ne!(apart.id(), Some(first));
    apart.let_go();
    assert_eq!(apart.id(), None);
}

#[test]
fn a_program_that_answers_nothing_or_nonsense_draws_nothing() {
    for program in ["/bin/false", "/bin/cat", "/nonexistent/trindle"] {
        let mut apart = Apart::of(program, Duration::from_millis(200));
        assert_eq!(apart.draw(&ask("Terminal", 60.0)), None, "{program}");
        assert_eq!(apart.id(), None, "{program} was left running");
    }
}

#[test]
fn what_is_sent_comes_back_and_a_size_past_the_most_is_refused() {
    let asking = ask_bytes(&tags_of("ar"), &ask(ARABIC, 60.0));
    let mut answers = Vec::new();
    serve(&mut Cursor::new([asking.clone(), asking].concat()), &mut answers).unwrap();
    let mut from = Cursor::new(&answers);
    let (first, second) = (read_line(&mut from).unwrap(), read_line(&mut from).unwrap());
    assert!(first == second && first.cut && inked(&first) > 100);
    assert_eq!(from.position() as usize, answers.len());
    let mut huge = answers.clone();
    huge[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(read_line(&mut Cursor::new(huge)).is_err());
    assert!(serve(&mut Cursor::new(u32::MAX.to_le_bytes()), &mut Vec::new()).is_err());
}
