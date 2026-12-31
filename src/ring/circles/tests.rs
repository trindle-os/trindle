use super::*;
use crate::ring::notify::{BODY_MOST, LINES_MOST, SUMMARY_MOST};
use crate::toolkit::theme::Theme;

fn kit() -> Sizes {
    Sizes { across: 160.0, least: 96.0, gap: 12.0, margin: 24.0, button: 24.0 }
}

fn square(d: f32) -> Shape {
    Shape::square(d, TEXT)
}

const SMALLEST: (f32, f32) = (1024.0, 600.0);
const SCREEN: (f32, f32) = (1280.0, 800.0);

fn largest_words() -> f32 {
    crate::toolkit::theme::lint::limits().into_iter().find(|l| l.0 == "trindle-text-size").map(|l| l.2).expect("the sheet gives the text size its limits")
}

const SHORT: (&str, &str) = ("Copy finished", "3 files copied.");
const LONG: (&str, &str) = ("Mail from John Smith", "Lunch on Thursday? I have booked the table for one o'clock, and Jane Brown is bringing the folder with the figures from the spring, and her sister is coming too, so please say if you can still make it by Wednesday evening.");
const FAULT: (&str, &str) = ("Holiday Photo Manager", "In Gallery, attach holiday.jpg from the Summer-photos-2026-10-20-095744 folder to each draft, confirm the captions, then schedule all three for Thursday morning.");

fn written(m: &Message, title: &str, body: &str) -> (String, String, bool) {
    let (mut t, mut b, mut cut) = (String::new(), String::new(), false);
    for p in &m.pieces {
        let from = if p.heavy { title } else { body };
        for l in &p.text.lines {
            cut |= l.shown_end < l.range.end && !from[l.shown_end..l.range.end].trim().is_empty();
            (if p.heavy { &mut t } else { &mut b }).push_str(&from[l.range.clone()]);
        }
    }
    (t, b, cut)
}

const USUAL: usize = 4;

fn whole_at(fonts: &Fonts, s: f32, k: Sizes, shape: Shape, title: &str, body: &str) -> Result<(), String> {
    let m = message(fonts, s, k, shape, title, body);
    let (t, b, cut) = written(&m, title, body);
    let joined = |x: &str| x.chars().filter(|c| *c != '\n').collect::<String>();
    if !m.fits || cut || joined(&t) != joined(title) || joined(&b) != joined(body) {
        return Err(format!("at {s}: fits {} cut {cut} {} of {} title and {} of {} body letters", m.fits,
            t.chars().count(), title.chars().count(), b.chars().count(), body.chars().count()));
    }
    let (area, top) = (text_box(k, shape), parts(Face::Note, Buttons { many: false, extra: None }, k, shape).iter()
        .filter(|p| p.act != Act::Open).map(|p| p.at.y).fold(f32::MAX, f32::min));
    for p in &m.pieces {
        for l in &p.text.lines {
            let (x, y) = (p.x + l.x, p.y + l.top);
            let inside = x >= area.x * s - 0.5 && x + l.width <= (area.x + area.w) * s + 0.5
                && y >= area.y * s - 0.5 && y + l.height <= (area.y + area.h) * s + 0.5 && y + l.height <= top * s + 0.5;
            if !inside {
                return Err(format!("at {s}: a line at {x},{y} of {}x{} leaves the room {area:?} or reaches the buttons at {top}", l.width, l.height));
            }
        }
    }
    Ok(())
}

#[test]
fn notifications_stack_away_from_the_chosen_corner_and_never_leave_the_screen() {
    let k = kit();
    for corner in [Corner::BottomRight, Corner::BottomLeft, Corner::TopLeft, Corner::TopRight] {
        for screen in [(1280.0f32, 720.0f32), (1920.0, 1080.0), (800.0, 600.0)] {
            let all: Vec<(f32, f32)> = places(corner, screen, &[square(k.across); 40], k).into_iter().map(|(x, y, _)| (x, y)).collect();
            assert!(!all.is_empty());
            for (i, (x, y)) in all.iter().enumerate() {
                assert!(*x >= k.margin && x + k.across <= screen.0 - k.margin, "{corner:?} {i} is not clear of the sides of a {screen:?} screen");
                let shift = (screen.1 * EDGE_SHARE).round();
                assert!(*y >= k.margin && y + k.across <= screen.1 - k.margin, "{corner:?} {i} is off a {screen:?} screen");
                assert!(if corner.bottom() { screen.1 - y - k.across >= k.margin + shift } else { *y >= k.margin + shift }, "{corner:?} {i} is not a share of the height in");
                if i > 0 {
                    let (px, py) = all[i - 1];
                    assert_eq!(*x, px, "they line up the side of the screen");
                    let step = if corner.bottom() { py - y } else { y - py };
                    assert_eq!(step, k.across + k.gap, "{corner:?}: one daylight apart, away from the corner");
                }
            }
            let (x, y) = all[0];
            assert_eq!(if corner.right() { screen.0 - x - k.across } else { x }, k.margin);
            let shift = (screen.1 * EDGE_SHARE).round();
            assert_eq!(if corner.bottom() { screen.1 - y - k.across } else { y }, k.margin + shift);
            assert_eq!(all.len(), ((screen.1 - 2.0 * k.margin - shift + k.gap) / (k.across + k.gap)).floor() as usize);
        }
    }
}

#[test]
fn a_grown_one_grows_towards_the_middle_and_its_neighbours_slide_along() {
    let k = kit();
    for corner in [Corner::BottomRight, Corner::BottomLeft, Corner::TopLeft, Corner::TopRight] {
        let screen = (1280.0f32, 800.0f32);
        let calm = places(corner, screen, &[square(160.0); 4], k);
        for big in [square(260.0), Shape { w: 600.0, h: 260.0, words: TEXT }] {
            for grown in 0..4 {
                let mut shapes = [square(160.0); 4];
                shapes[grown] = big;
                let all = places(corner, screen, &shapes, k);
                for (i, (x, y, d)) in all.iter().enumerate() {
                    assert!(*x >= k.margin - 0.01 && x + d.w <= screen.0 - k.margin + 0.01 && *y >= 0.0 && y + d.h <= screen.1, "{corner:?} {i}: off the screen");
                    assert_eq!(if corner.right() { x + d.w } else { *x }, if corner.right() { screen.0 - k.margin } else { k.margin });
                    if i < grown {
                        assert_eq!((*x, *y), (calm[i].0, calm[i].1));
                    }
                    if i == grown {
                        assert_eq!(if corner.bottom() { y + d.h } else { *y }, if corner.bottom() { calm[i].1 + 160.0 } else { calm[i].1 });
                    }
                    if i > 0 {
                        let (_, py, pd) = all[i - 1];
                        let apart = if corner.bottom() { py - (y + d.h) } else { y - (py + pd.h) };
                        assert!((apart - k.gap).abs() < 0.01, "{corner:?} {i}: not a gap from the one before: {apart}");
                    }
                }
            }
        }
    }
    let all = places(Corner::BottomRight, (1280.0, 700.0), &[square(300.0); 4], k);
    assert!(all.len() < 4 && all.iter().all(|(_, y, d)| *y >= 0.0 && y + d.h <= 700.0));
    let (rw, rh) = room(k, SMALLEST);
    assert_eq!(places(Corner::BottomRight, SMALLEST, &[Shape { w: rw, h: rh, words: TEXT }], k).len(), 1);
    assert!(places(Corner::BottomRight, SMALLEST, &[Shape { w: rw, h: rh + 1.0, words: TEXT }], k).is_empty());
}

#[test]
fn it_grows_smoothly_from_its_size_to_the_one_that_holds_the_message() {
    let (a, b) = (square(160.0), Shape { w: 400.0, h: 240.0, words: 16.0 });
    assert_eq!(size_at(a, b, 0.0).w, 160.0);
    assert_eq!(size_at(a, b, 1.0), b);
    let steps: Vec<Shape> = (0..=10).map(|i| size_at(a, b, i as f32 / 10.0)).collect();
    assert!(steps.windows(2).all(|w| w[1].h >= w[0].h && w[1].w >= w[0].w && w[1].w - w[0].w <= 0.3 * (b.w - a.w)), "{steps:?}");
    assert_eq!(size_at(b, a, 1.0), a);
}

#[test]
fn a_message_is_the_least_square_then_the_least_card_wider_before_taller() {
    let (fonts, k) = (Fonts::new(), Sizes::sheet());
    let most = (theme::sheet().circle_most * SCREEN.1).round();
    let (rw, rh) = room(k, SCREEN);
    let short = rest(&fonts, k, SCREEN, USUAL, "Done", "");
    assert!(short.h >= height_least(k) && short.w >= width_least(USUAL, k) && short.w <= most, "{short:?}");
    let long = rest(&fonts, k, SCREEN, USUAL, LONG.0, LONG.1);
    assert!(long.w <= most && long.h <= long.w && long.h > short.h, "{long:?}");
    assert!(!flow(&fonts, 1.0, k, Shape { w: long.w - 2.0, h: long.w - 2.0, words: TEXT }, LONG.0, LONG.1, (SLACK, SLACK)).fits || long.w == width_least(USUAL, k), "the least square");
    assert!(!flow(&fonts, 1.0, k, Shape { h: long.h - 2.0, ..long }, LONG.0, LONG.1, (SLACK, SLACK)).fits, "and no taller than its words: no empty band under them");
    let wide = LONG.1.repeat(6);
    let card = rest(&fonts, k, SCREEN, USUAL, LONG.0, &wide);
    assert!(card.h <= most && card.w <= rw && card.w > most, "past the most square it widens first: {card:?}");
    assert!(!flow(&fonts, 1.0, k, Shape { w: card.w - 2.0, h: most, words: TEXT }, LONG.0, &wide, (SLACK, SLACK)).fits, "the least card that wide");
    let tall = LONG.1.repeat(15);
    let big = rest(&fonts, k, SCREEN, USUAL, LONG.0, &tall);
    assert!(big.h > most && big.h <= rh && big.w <= rw, "{big:?}");
    assert!(!flow(&fonts, 1.0, k, Shape { w: rw, h: most, words: TEXT }, LONG.0, &tall, (SLACK, SLACK)).fits, "only once the screen's width is not enough does it grow taller");
    for (s, (t, b)) in [(short, ("Done", "")), (long, LONG), (card, (LONG.0, wide.as_str())), (big, (LONG.0, tall.as_str()))] {
        assert_eq!(s.words, TEXT);
        whole_at(&fonts, 1.0, k, s, t, b).unwrap();
    }
}

#[test]
fn every_message_within_the_caps_is_whole_on_the_smallest_screen_at_the_largest_text_size_in_every_language() {
    let (fonts, k, big) = (Fonts::new(), Sizes::sheet(), largest_words());
    let (rw, rh) = room(k, SMALLEST);
    for tag in crate::common::shipped_languages::tags() {
        crate::common::shipped_languages::in_language(&tag, || {
            let words = own_words(&tag);
            let title = notify::line(to_length(&words, 2 * SUMMARY_MOST), SUMMARY_MOST);
            let one = notify::plain(to_length(&words, 2 * BODY_MOST), BODY_MOST);
            let per = BODY_MOST / LINES_MOST;
            let lines = (0..LINES_MOST).map(|i| to_length(&words.chars().skip(i * 7).collect::<String>(), per)).collect::<Vec<_>>().join("\n");
            let lines = notify::plain(lines, BODY_MOST);
            for body in [one, lines] {
                for size in [TEXT, big] {
                    let s = shape(&fonts, k, SMALLEST, USUAL, size, &title, &body);
                    assert_eq!(s.words, size, "{tag}: the words had to shrink to fit at {size}");
                    assert!(s.w <= rw && s.h <= rh, "{tag}: {s:?} is bigger than the room");
                    for scale in [1.0, 1.25, 2.0] {
                        if let Err(e) = whole_at(&fonts, scale, k, s, &title, &body) {
                            panic!("{tag} at {size} points in {s:?}: {e}");
                        }
                    }
                }
            }
        });
    }
}

fn own_words(tag: &str) -> String {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("share/lang").join(tag);
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "ftl")).collect();
    files.sort();
    let text = files.iter().map(|p| std::fs::read_to_string(p).unwrap_or_default()).collect::<Vec<_>>().join("\n");
    let said: Vec<&str> = text.lines().filter_map(|l| l.split_once(" = ")).map(|(_, v)| v.trim()).filter(|v| !v.is_empty() && !v.contains('{')).collect();
    assert!(said.len() > 10, "{tag}: too few words to measure");
    said.join(" ")
}

fn to_length(words: &str, n: usize) -> String {
    format!("{words} ").chars().cycle().take(n).collect()
}

#[test]
fn letters_wider_than_any_language_shrink_the_words_and_are_still_whole() {
    let (fonts, k) = (Fonts::new(), Sizes::sheet());
    let (rw, rh) = room(k, SMALLEST);
    let wide = "\u{FDFD}".repeat(BODY_MOST);
    let s = shape(&fonts, k, SMALLEST, USUAL, largest_words(), "W".repeat(SUMMARY_MOST).as_str(), &wide);
    assert!(s.w <= rw && s.h <= rh, "{s:?}");
    assert!(s.words < largest_words(), "{s:?}");
    whole_at(&fonts, 1.0, k, s, &"W".repeat(SUMMARY_MOST), &wide).unwrap();
}

#[test]
fn a_right_to_left_message_is_written_whole_and_its_columns_start_on_the_right() {
    let (fonts, k) = (Fonts::new(), Sizes::sheet());
    let title = "اكتمل النسخ الاحتياطي لصور العطلة والملفات الخاصة بجون سميث";
    let body = "تمت إزالة القرص أثناء النسخ، أعد توصيله ثم اضغط على فتح لمتابعة العمل. ".repeat(12);
    let s = rest(&fonts, k, SMALLEST, USUAL, title, &body);
    assert!(s.w > s.h, "long enough to be wider than tall: {s:?}");
    whole_at(&fonts, 1.0, k, s, title, &body).unwrap();
    let m = message(&fonts, 1.0, k, s, title, &body);
    assert!(m.pieces.iter().any(|p| p.x != m.pieces[0].x), "in more than one column");
    let first = &m.pieces[0];
    let last = m.pieces.last().unwrap();
    assert!(first.x > last.x, "the first column is on the right");
    let english = message(&fonts, 1.0, k, s, LONG.0, &LONG.1.repeat(6));
    assert!(english.pieces[0].x <= english.pieces.last().unwrap().x, "and on the left for English");
}

#[test]
fn pointed_at_it_holds_the_whole_message_in_the_ordinary_words() {
    let (fonts, k) = (Fonts::new(), Sizes::sheet());
    assert_eq!(words(true), theme::sheet().text.0);
    assert_eq!(words(false), TEXT);
    for (title, body) in [("Done", ""), SHORT, LONG, FAULT] {
        let at_rest = rest(&fonts, k, SCREEN, USUAL, title, body);
        let up = grown(&fonts, k, at_rest, USUAL, title, body, SCREEN);
        assert!(up.w >= at_rest.w && up.h >= at_rest.h, "{title}: pointing shrank it");
        assert_eq!(up.words, words(true));
        whole_at(&fonts, 1.0, k, up, title, body).unwrap();
    }
}

#[test]
fn at_rest_every_kind_of_notification_shows_the_whole_of_a_long_message() {
    let (fonts, k) = (Fonts::new(), Sizes::sheet());
    let long = "Look at the backup of John Smith's folders, which stopped at the third of five disks because the drive was removed; put it back in and press Open to carry on, or press Allow to let the plugin try again later today.";
    for (kind, title, body) in [
        ("A program", "Mail from John Smith", long),
        ("A crash", "Trindle Folders stopped", long),
        ("A drive", "Backup disk 2 was added and is ready to open now", ""),
        ("A plugin", "Weather wants to use the internet and your folders", long),
    ] {
        let s = rest(&fonts, k, SMALLEST, USUAL, title, body);
        whole_at(&fonts, 1.0, k, s, title, body).unwrap_or_else(|e| panic!("{kind}: {e}"));
    }
}

#[test]
fn at_rest_every_face_draws_its_buttons_clear_of_the_words() {
    let (fonts, k) = (Fonts::new(), Sizes::sheet());
    let card = LONG.1.repeat(4);
    for (title, body) in [("Done", ""), SHORT, FAULT, (LONG.0, card.as_str())] {
        for face in [Face::Note, Face::Snooze] {
            for b in EVERY {
                let s = rest(&fonts, k, SCREEN, b.count(), title, body);
                assert!(s.w >= width_least(b.count(), k) && s.h >= height_least(k), "{title}: {s:?} leaves no room for 24 point buttons");
                let all = parts(face, b, k, if face == Face::Snooze { snoozing(s) } else { s });
                let shown: Vec<&Part> = all.iter().filter(|p| p.act != Act::Open).collect();
                assert!(shown.iter().all(|p| p.at.w >= MIN_TARGET && p.at.h >= MIN_TARGET));
                if face == Face::Note {
                    assert_eq!(shown.len(), b.list().len(), "every button is there at rest");
                    whole_at(&fonts, 1.0, k, s, title, body).unwrap();
                    let top = shown.iter().map(|p| p.at.y).fold(f32::MAX, f32::min);
                    let area = text_box(k, s);
                    assert!(area.y + area.h <= top, "{title}: the words reach the buttons");
                }
            }
        }
    }
}

#[test]
fn a_button_is_two_thirds_of_the_ring_centres_and_never_under_24() {
    let k = Sizes::sheet();
    let ring = theme::sheet().ring_button;
    assert!(k.button >= MIN_TARGET && (k.button == MIN_TARGET || (k.button - ring * 2.0 / 3.0).abs() <= 1.0), "{} against {ring}", k.button);
}

const EVERY: [Buttons; 8] = [
    Buttons { many: false, extra: None },
    Buttons { many: true, extra: None },
    Buttons { many: false, extra: Some(Act::Drive) },
    Buttons { many: true, extra: Some(Act::Drive) },
    Buttons { many: false, extra: Some(Act::Allow) },
    Buttons { many: true, extra: Some(Act::Allow) },
    Buttons { many: false, extra: Some(Act::Settings) },
    Buttons { many: true, extra: Some(Act::Settings) },
];

#[test]
fn every_part_stays_inside_the_outline_apart_and_big_enough() {
    for k in [kit(), Sizes::sheet(), Sizes { across: 176.0, least: 96.0, gap: 4.0, margin: 16.0, button: 28.0 }] {
        for shape in [square(260.0), Shape { w: 500.0, h: 270.0, words: TEXT }, Shape { w: 270.0, h: 270.0 - 0.5, words: TEXT }] {
            for face in [Face::Note, Face::Snooze] {
                for b in EVERY {
                    if shape.w < width_least(b.count(), k) || shape.h < height_least(k) {
                        continue;
                    }
                    let all = parts(face, b, k, shape);
                    let has = |a: Act| all.iter().any(|p| p.act == a);
                    let buttons = face == Face::Note;
                    assert_eq!((has(Act::Close), has(Act::Pin), has(Act::Snooze), has(Act::Copy)), (buttons, buttons, buttons, buttons));
                    assert_eq!(has(Act::ClearAll), buttons && b.many);
                    assert_eq!((has(Act::Drive), has(Act::Allow)), (buttons && b.extra == Some(Act::Drive), buttons && b.extra == Some(Act::Allow)));
                    assert_eq!(has(Act::Settings), buttons && b.extra == Some(Act::Settings));
                    assert_eq!(has(Act::Back), face == Face::Snooze);
                    let shown: Vec<&Part> = all.iter().filter(|p| p.act != Act::Open).collect();
                    for p in &shown {
                        let a = p.at;
                        assert!(a.w >= MIN_TARGET && a.h >= MIN_TARGET, "{:?} is under 24 points: {a:?}", p.act);
                        let room = if p.round { edge_room() } else { 0.0 };
                        assert!(a.x >= room && a.y >= room && a.x + a.w <= shape.w - room && a.y + a.h <= shape.h - room, "{:?} sticks out of {shape:?}: {a:?}", p.act);
                    }
                    for (i, p) in shown.iter().enumerate() {
                        for q in &shown[i + 1..] {
                            let (a, b) = (p.at, q.at);
                            let apart = a.x + a.w <= b.x + 0.01 || b.x + b.w <= a.x + 0.01 || a.y + a.h <= b.y + 0.01 || b.y + b.h <= a.y + 0.01;
                            assert!(apart, "{:?} is too near {:?}", p.act, q.act);
                        }
                    }
                    if buttons {
                        let words = text_box(k, shape);
                        for p in &shown {
                            assert!(words.y + words.h <= p.at.y, "{:?} is over the message", p.act);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_press_finds_its_part_and_off_the_outline_is_nothing() {
    let k = kit();
    let alone = Buttons { many: false, extra: None };
    assert_eq!(pressed(Face::Note, Buttons { many: true, ..alone }, k, square(240.0), 241.0, 1.0), None);
    assert_eq!(pressed(Face::Note, alone, k, square(240.0), 120.0, 60.0), Some(Act::Open));
    let card = Shape { w: 500.0, h: 270.0, words: TEXT };
    assert_eq!(pressed(Face::Note, alone, k, card, 30.0, 30.0), Some(Act::Open), "a card is pressable to its corner");
    assert_eq!(pressed(Face::Note, alone, k, card, 501.0, 30.0), None);
    for shape in [square(240.0), card] {
        for face in [Face::Note, Face::Snooze] {
            for b in EVERY {
                for p in parts(face, b, k, shape).iter().filter(|p| p.act != Act::Open) {
                    let (x, y) = (p.at.x + p.at.w / 2.0, p.at.y + p.at.h / 2.0);
                    assert_eq!(pressed(face, b, k, shape, x, y), Some(p.act));
                }
            }
        }
    }
}

#[test]
fn clear_all_leaves_pinned_and_moved_notifications() {
    let all = [Held { id: 1, pinned: false, moved: false }, Held { id: 2, pinned: true, moved: false }, Held { id: 3, pinned: false, moved: true }, Held { id: 4, pinned: false, moved: false }];
    assert_eq!(cleared(&all), vec![1, 4]);
}

#[test]
fn a_snooze_comes_back_when_it_says_and_the_morning_is_eight() {
    assert_eq!(Snooze::Minutes10.seconds(3, 0, 0), 600);
    assert_eq!(Snooze::Hour1.seconds(3, 0, 0), 3600);
    assert_eq!(Snooze::Hours6.seconds(23, 0, 0), 21600);
    assert_eq!(Snooze::Morning.seconds(6, 30, 0), 90 * 60);
    assert_eq!(Snooze::Morning.seconds(8, 0, 0), 24 * 3600);
    assert_eq!(Snooze::Morning.seconds(22, 0, 0), 10 * 3600);
    assert_eq!(SNOOZES.map(Snooze::words), ["10 minutes", "1 hour", "6 hours", "Next morning"]);
}

#[test]
fn the_corner_setting_round_trips_and_defaults_to_bottom_right() {
    for ((value, _), corner) in notify::corner_choices().iter().zip([Corner::BottomRight, Corner::BottomLeft, Corner::TopLeft, Corner::TopRight]) {
        assert_eq!(Corner::from_setting(value), corner);
    }
    assert_eq!(Corner::from_setting("somewhere else"), Corner::BottomRight);
    assert_eq!(notify::corner_choices()[0].0, "bottom-right");
}

fn painted(shape: Shape, pinned: bool, moving: bool, title: &str, body: &str, theme: &Theme, scale: f32) -> tiny_skia::Pixmap {
    painted_with(Buttons { many: false, extra: None }, shape, pinned, moving, title, body, theme, scale)
}

#[allow(clippy::too_many_arguments)]
fn painted_with(buttons: Buttons, shape: Shape, pinned: bool, moving: bool, title: &str, body: &str, theme: &Theme, scale: f32) -> tiny_skia::Pixmap {
    use crate::toolkit::icon::Icons;
    let (fonts, icons) = (Fonts::new(), Icons::new());
    let pen = Pen { theme, fonts: &fonts, icons: &icons, scale };
    let mut pix = tiny_skia::Pixmap::new((shape.w * scale).ceil() as u32, (shape.h * scale).ceil() as u32).unwrap();
    paint_note(&mut pix.as_mut(), &pen, (0.0, 0.0), &Spec {
        shape, icon: "mail-unread-symbolic", title, body, face: Face::Note,
        buttons, pinned, hot: None, copied: false, moving,
    });
    pix
}

#[test]
fn a_notification_is_a_rounded_rectangle_with_the_sheets_corners() {
    let theme = Theme::new(false, "#fbc711");
    let card = Shape { w: 400.0, h: 270.0, words: TEXT };
    let pix = painted(card, false, false, "", "", &theme, 1.0);
    let corner = crate::toolkit::theme::corner_px(crate::toolkit::theme::Part::Card, card.h, 1.0);
    assert!(corner > 1.0 && corner < card.h / 4.0, "the default sheet has small corners, so this test means something: {corner}");
    assert_eq!(pix.pixel(0, 0).unwrap().alpha(), 0, "the very corner is not painted");
    assert_eq!(pix.pixel(corner as u32 + 4, corner as u32 + 4).unwrap().alpha(), 255, "just inside it is");
    let mid = pix.pixel(200, 100).unwrap().demultiply();
    let raised = theme.raised.to_skia().to_color_u8();
    assert_eq!((mid.red(), mid.green(), mid.blue()), (raised.red(), raised.green(), raised.blue()), "its middle is the raised colour");
}

#[test]
fn a_held_one_has_an_accent_edge_and_a_resting_one_does_not() {
    let theme = Theme::new(false, "#fbc711");
    let want = theme.accent.to_skia().to_color_u8();
    for shape in [square(160.0), Shape { w: 400.0, h: 270.0, words: TEXT }] {
        let edge = |moving: bool| {
            let p = painted(shape, true, moving, "", "", &theme, 1.0).pixel((shape.w / 2.0) as u32, 1).unwrap();
            (p.red(), p.green(), p.blue())
        };
        assert_eq!(edge(true), (want.red(), want.green(), want.blue()), "the edge is the accent");
        assert_ne!(edge(false), edge(true));
    }
}

#[test]
fn the_buttons_stand_in_one_row_with_close_at_the_right_in_a_strip_along_the_foot() {
    let (k, fonts) = (Sizes::sheet(), Fonts::new());
    for n in 2..=6 {
        let s = rest(&fonts, k, SCREEN, n, "Done", "Backup finished.");
        let at = button_places(n, s, k);
        assert!(at.iter().all(|b| b.y == at[0].y), "{n} buttons are not in one row: {at:?}");
        assert!(at.windows(2).all(|p| p[1].x > p[0].x), "left to right");
        assert!(at[0].x <= card_pad() && s.w - (at[n - 1].x + at[n - 1].w) <= card_pad(), "the first at the left edge and Close at the right: {at:?} in {s:?}");
        assert!(n < 3 || at[n - 1].x - (at[n - 2].x + at[n - 2].w) >= BUTTON_GAP - 0.01, "Close is a gap from the one before");
        for b in &at {
            assert!(b.x >= edge_room() && b.y >= s.h - strip_height(k) && b.x + b.w + edge_room() <= s.w && b.y + b.h + edge_room() <= s.h + 0.01, "{n}: {b:?} is not inside the strip with its edge room in {s:?}");
        }
        let (area, top) = (text_box(k, s), at[0].y);
        assert!(area.y + area.h <= top, "{n} buttons: the words reach the buttons");
    }
    let four = rest(&fonts, k, SCREEN, 4, "Done", "Backup finished.");
    assert!(four.w <= rest(&fonts, k, SCREEN, 6, "Done", "Backup finished.").w, "six buttons are never in a narrower notification than four");
}

#[test]
fn the_icon_stands_close_above_the_title_and_the_words_close_above_the_buttons() {
    let (k, fonts) = (Sizes::sheet(), Fonts::new());
    let s = rest(&fonts, k, SCREEN, USUAL, SHORT.0, SHORT.1);
    let area = text_box(k, s);
    assert_eq!(area.y, card_pad() + ICON + ICON_GAP, "the title starts a small gap under the icon");
    let m = message(&fonts, 1.0, k, s, SHORT.0, SHORT.1);
    let low = m.pieces.iter().flat_map(|p| p.text.lines.iter().map(move |l| p.y + l.top + l.height)).fold(0.0, f32::max);
    let top = button_places(USUAL, s, k)[0].y;
    assert!(s.h == height_least(k) || top - low <= foot_gap() + 8.0, "{} points between the words and the buttons", top - low);
    assert!(s.h <= card_pad() + ICON + ICON_GAP + 2.0 * 20.0 + foot_gap() + strip_height(k) + 14.0 + 12.0, "two lines of words make a notification {} tall", s.h);
}

#[test]
fn tight_sizes_never_make_a_nan_button_place_and_copy_keeps_its_icon() {
    let tight = Sizes { across: 40.0, least: 30.0, gap: 4.0, margin: 4.0, button: 30.0 };
    for r in button_places(3, Shape { w: 40.0, h: 40.0, words: TEXT }, tight) {
        assert!(r.x.is_finite() && r.y.is_finite(), "{r:?}");
    }
    assert_eq!(button_icon(Act::Copy), "edit-copy-symbolic");
}

#[test]
fn icons_in_a_notification_grow_with_the_scale_and_no_more() {
    let theme = Theme::new(false, "#fbc711");
    let ink = |scale: f32| -> (usize, usize) {
        let pix = painted(square(200.0), false, false, "", "", &theme, scale);
        let at = card_pad();
        let (top, foot) = ((at * scale) as u32, ((at + ICON) * scale) as u32);
        let (mut count, mut left, mut right) = (0, usize::MAX, 0usize);
        for y in top..foot {
            for x in 0..pix.width() {
                let p = pix.pixel(x, y).unwrap();
                if (i32::from(p.red()) - i32::from(theme.raised.to_skia().to_color_u8().red())).abs() > 80 {
                    count += 1;
                    left = left.min(x as usize);
                    right = right.max(x as usize);
                }
            }
        }
        (count, right.saturating_sub(left))
    };
    let (one, two) = (ink(1.0), ink(2.0));
    assert!(one.0 > 0 && one.1 > 0, "the program's icon is drawn");
    let (wide, area) = (two.1 as f32 / one.1 as f32, two.0 as f32 / one.0 as f32);
    assert!((1.7..=2.3).contains(&wide), "twice the scale is twice the width, not {wide} times");
    assert!((3.0..=5.0).contains(&area), "and four times the area, not {area} times");
}

#[test]
fn the_notifications_draw_only_pairs_the_table_holds() {
    use crate::toolkit::theme::drawn;
    use crate::toolkit::widget::{drawing, Length, Node};
    drawn::none(drawn::in_every_look("a notification circle", 2, || {
        let (alone, many, drive) = (Buttons { many: false, extra: None }, Buttons { many: true, extra: None }, Buttons { many: true, extra: Some(Act::Drive) });
        let made = |b: Buttons, msg: (&str, &str)| shape(&Fonts::new(), Sizes::sheet(), (1920.0, 1080.0), b.count(), TEXT, msg.0, msg.1);
        for (face, buttons, hover, pinned, msg, shape) in [
            (Face::Note, alone, false, false, SHORT, made(alone, SHORT)),
            (Face::Note, many, true, true, LONG, square(320.0)),
            (Face::Note, many, true, false, SHORT, made(many, SHORT)),
            (Face::Note, drive, true, false, LONG, Shape { w: 600.0, h: 260.0, words: TEXT }),
            (Face::Snooze, many, true, false, SHORT, made(many, SHORT)),
        ] {
            assert!(face == Face::Snooze || message(&Fonts::new(), 1.0, Sizes::sheet(), shape, msg.0, msg.1).fits, "{shape:?} holds its words");
            let view: Node<()> = drawing((620.0, 280.0), "a notification circle", move |canvas, pen| {
                let at = (10.0 * pen.scale, 10.0 * pen.scale);
                paint_note(canvas, pen, at, &Spec { shape, icon: "mail-unread-symbolic", title: msg.0, body: msg.1, face, buttons, pinned, hot: None, copied: false, moving: false });
            }).width(Length::Fill).height(Length::Fill);
            drawn::window(&format!("{face:?} {hover} {pinned}"), view, Theme::chosen(), (620, 280), true);
        }
    }));
}

#[test]
#[ignore = "writes pictures when TRINDLE_SHOTS names a folder"]
fn shoot_notifications() {
    let Some(dir) = std::env::var_os("TRINDLE_SHOTS").map(|d| std::path::PathBuf::from(d).join("notify-pics")) else { return };
    std::fs::create_dir_all(&dir).unwrap();
    let (fonts, theme, k) = (Fonts::new(), Theme::new(false, "#fbc711"), Sizes::sheet());
    let kept = |tag: &str| (notify::line(to_length(&own_words(tag), 2 * SUMMARY_MOST), SUMMARY_MOST), notify::plain(to_length(&own_words(tag), 2 * BODY_MOST), BODY_MOST));
    let (english_title, english) = kept("en");
    let japanese = crate::common::shipped_languages::in_language("ja", || kept("ja"));
    let arabic = "تمت إزالة القرص أثناء النسخ، أعد توصيله ثم اضغط على فتح لمتابعة العمل. ".repeat(10);
    let cases: [(&str, &str, &str, f32, f32); 8] = [
        ("short", SHORT.0, SHORT.1, TEXT, 1.0),
        ("long", LONG.0, LONG.1, TEXT, 1.0),
        ("longer", LONG.0, &LONG.1.repeat(5), TEXT, 1.0),
        ("cap-english", &english_title, &english, largest_words(), 1.0),
        ("cap-japanese", &japanese.0, &japanese.1, largest_words(), 1.0),
        ("right-to-left", "اكتمل النسخ الاحتياطي لصور العطلة والملفات الخاصة بجون سميث", &arabic, TEXT, 1.0),
        ("scale-1.25", FAULT.0, &FAULT.1.repeat(3), TEXT, 1.25),
        ("scale-2", FAULT.0, &FAULT.1.repeat(3), TEXT, 2.0),
    ];
    for (name, title, body, size, scale) in cases {
        let s = shape(&fonts, k, SMALLEST, USUAL, size, title, body);
        let pad = 12.0 * scale;
        let mut pix = tiny_skia::Pixmap::new((s.w * scale + 2.0 * pad).ceil() as u32, (s.h * scale + 2.0 * pad).ceil() as u32).unwrap();
        pix.fill(theme.bg.to_skia());
        let one = painted(s, false, false, title, body, &theme, scale);
        pix.draw_pixmap(pad as i32, pad as i32, one.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
        pix.save_png(dir.join(format!("{name}.png"))).unwrap();
        eprintln!("{name}: {s:?} at {scale}");
    }
}

#[test]
fn a_notification_keeps_little_room_round_its_words_and_buttons() {
    let k = kit();
    let card = Shape { w: 400.0, h: 120.0, words: TEXT };
    let text = text_box(k, card);
    assert!(text.x <= 10.0, "a card's words stand {} points from its side", text.x);
    assert!(text.x >= edge_room(), "but the keyboard ring still fits");
    let places = button_places(USUAL, card, k);
    assert!(places[..USUAL - 1].windows(2).all(|p| p[1].x - (p[0].x + p[0].w) <= 6.0 + 0.01), "the buttons stand at most 6 points apart");
    assert!(card.h - (places[0].y + places[0].h) >= edge_room(), "and the row keeps the ring's room from the foot");
}

#[test]
fn the_strip_of_buttons_is_a_slightly_different_shade_with_rounded_bottom_corners() {
    let (k, theme) = (Sizes::sheet(), Theme::new(true, "#fbc711"));
    let card = Shape { w: 240.0, h: 140.0, words: TEXT };
    let pix = painted(card, false, false, "", "", &theme, 1.0);
    let at = |x: u32, y: u32| { let p = pix.pixel(x, y).unwrap().demultiply(); [i32::from(p.red()), i32::from(p.green()), i32::from(p.blue())] };
    let strip_top = (card.h - strip_height(k)) as u32;
    let (body, strip) = (at(120, strip_top - 3), at(120, strip_top + 2));
    let raised = theme.raised.to_skia().to_color_u8();
    assert_eq!(body, [i32::from(raised.red()), i32::from(raised.green()), i32::from(raised.blue())], "the body is the raised colour");
    let far = body.iter().zip(strip).map(|(a, b)| (a - b).abs()).max().unwrap();
    assert!(far > 0 && far <= 40, "the strip is a slightly different shade: {body:?} against {strip:?}");
    assert_eq!(at(120, strip_top + 2), at(30, strip_top + 2), "it runs the whole width");
    assert_eq!(at(3, strip_top + 1), strip, "with a square top edge at the sides");
    assert_eq!(pix.pixel(0, card.h as u32 - 1).unwrap().alpha(), 0, "and the rounded bottom corner of the notification");
}

#[test]
fn the_words_end_a_foot_gap_above_the_strip_with_no_empty_band() {
    let (fonts, k) = (Fonts::new(), Sizes::sheet());
    for (title, body) in [("Done", ""), SHORT, FAULT] {
        for b in EVERY {
            let n = b.count();
            let at_rest = rest(&fonts, k, SCREEN, n, title, body);
            for s in [at_rest, grown(&fonts, k, at_rest, n, title, body, SCREEN)] {
                let m = message(&fonts, 1.0, k, s, title, body);
                let end = m.pieces.iter().map(|p| p.y + p.text.lines.last().map_or(0.0, |l| l.top + l.height)).fold(0.0, f32::max);
                let band = text_box(k, s).y + text_box(k, s).h - end;
                assert!(band <= text_box(k, s).h * (1.0 - SLACK) + 2.0 + 0.5, "{title} with {n} buttons, {s:?}: {band} points of empty band above the strip");
            }
            assert!(snoozing(at_rest).h >= at_rest.h, "the snooze choices never make it shorter");
        }
    }
}
