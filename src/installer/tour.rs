//! The short tour shown while Trindle is being written to the disk.

use crate::toolkit::colour::paint as ink;
use std::cell::RefCell;

use tiny_skia::{FillRule, PathBuilder, Pixmap, PixmapMut, PixmapPaint, Stroke, Transform};

use crate::toolkit::t;
use crate::toolkit::text::Style;
use crate::toolkit::widget::Pen;

struct Note {
    x: f32,
    y: f32,
    right: bool,
    text: &'static str,
}

struct Slide {
    picture: &'static str,
    title: &'static str,
    notes: Vec<Note>,
}

fn slides() -> Vec<Slide> {
    let mut all = all_slides();
    if crate::common::ring_or_bar::bar_chosen() {
        all.remove(0);
    }
    all
}

fn all_slides() -> Vec<Slide> {
    vec![
        Slide {
            picture: "ring.jpg",
            title: t!("installer-tour-ring"),
            notes: vec![
                Note { x: 0.01, y: 0.01, right: false, text: t!("installer-tour-ring-corner") },
                Note { x: 0.51, y: 0.29, right: true, text: t!("installer-tour-ring-programs") },
                Note { x: 0.55, y: 0.52, right: true, text: t!("installer-tour-ring-time") },
                Note { x: 0.45, y: 0.475, right: false, text: t!("installer-tour-ring-switches") },
                Note { x: 0.447, y: 0.56, right: false, text: t!("installer-tour-ring-foot") },
            ],
        },
        Slide {
            picture: "settings.jpg",
            title: t!("installer-tour-settings"),
            notes: vec![
                Note { x: 0.16, y: 0.59, right: false, text: t!("installer-tour-settings-network") },
                Note { x: 0.475, y: 0.42, right: true, text: t!("installer-tour-settings-dark") },
                Note { x: 0.50, y: 0.89, right: true, text: t!("installer-tour-settings-colours") },
            ],
        },
        Slide {
            picture: "apps.jpg",
            title: t!("installer-tour-apps"),
            notes: vec![
                Note { x: 0.72, y: 0.42, right: true, text: t!("installer-tour-apps-many") },
                Note { x: 0.18, y: 0.215, right: false, text: t!("installer-tour-apps-updates") },
            ],
        },
        voice_slide(),
        Slide {
            picture: "snapshots.jpg",
            title: t!("installer-tour-snapshots"),
            notes: vec![
                Note { x: 0.325, y: 0.385, right: false, text: t!("installer-tour-snapshots-before") },
                Note { x: 0.478, y: 0.315, right: true, text: t!("installer-tour-snapshots-back") },
            ],
        },
    ]
}

fn voice_slide() -> Slide {
    let notes = |picture, where_to: (f32, f32, &'static str), add: (f32, f32), say: (f32, f32, &'static str), private: (f32, f32)| Slide {
        picture,
        title: t!("installer-tour-voice"),
        notes: vec![
            Note { x: where_to.0, y: where_to.1, right: false, text: where_to.2 },
            Note { x: add.0, y: add.1, right: true, text: t!("installer-tour-voice-add") },
            Note { x: say.0, y: say.1, right: true, text: say.2 },
            Note { x: private.0, y: private.1, right: false, text: t!("installer-tour-voice-private") },
        ],
    };
    let bar = crate::common::ring_or_bar::bar_chosen();
    let open = crate::common::t_ring_or_bar!(t!("installer-tour-voice-where"), t!("installer-tour-voice-where-bar"));
    let said = crate::common::t_ring_or_bar!(t!("installer-tour-voice-say"), t!("installer-tour-voice-say-bar"));
    if bar {
        notes("voice-bar.jpg", (0.15, 0.155, open), (0.825, 0.405), (0.65, 0.825, said), (0.605, 0.35))
    } else {
        notes("voice-ring.jpg", (0.155, 0.178, open), (0.827, 0.50), (0.715, 0.735, said), (0.605, 0.445))
    }
}

fn wrap(text: &str, fits: impl Fn(&str) -> bool) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && !fits(&format!("{line} {word}")) {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

pub fn count() -> usize {
    slides().len()
}

pub fn title(slide: usize) -> &'static str {
    let mut all = slides();
    let at = slide % all.len();
    all.swap_remove(at).title
}

pub type Cache = RefCell<Option<Kept>>;

pub struct Kept {
    slide: usize,
    full: (f32, f32),
    shown: Pixmap,
}

pub fn paint(canvas: &mut PixmapMut, pen: &Pen, slide: usize, cache: &Cache) {
    let all = slides();
    let slide_at = slide % all.len();
    let slide = &all[slide_at];
    let (w, h) = (canvas.width() as f32, canvas.height() as f32);

    let margin = (w * 0.24).min(230.0 * pen.scale);
    let Some(shown) = photo(canvas, slide, slide_at, (w, h, margin), cache) else { return };
    write_notes(canvas, pen, slide, (w, h, margin), shown);
}

fn photo(canvas: &mut PixmapMut, slide: &Slide, slide_at: usize, (w, h, margin): (f32, f32, f32), cache: &Cache) -> Option<(f32, f32, f32, f32)> {
    let fit = |(iw, ih): (f32, f32)| {
        let scale = ((w - margin * 2.0) / iw).min(h / ih).max(0.0);
        ((iw * scale).round().max(1.0), (ih * scale).round().max(1.0))
    };
    let mut kept = cache.borrow_mut();
    let fresh = kept.as_ref().is_some_and(|k| {
        let (dw, dh) = fit(k.full);
        k.slide == slide_at && (k.shown.width(), k.shown.height()) == (dw as u32, dh as u32)
    });
    if !fresh {
        *kept = None;
        let path = crate::common::files::share("tour").join(slide.picture);
        if let Some(img) = crate::toolkit::picture::load(&path) {
            let full = (img.width() as f32, img.height() as f32);
            let (dw, dh) = fit(full);
            if let Some(mut shown) = Pixmap::new(dw as u32, dh as u32) {
                crate::toolkit::picture::draw(&mut shown.as_mut(), &img, 0, 0, dw as u32, dh as u32);
                *kept = Some(Kept { slide: slide_at, full, shown });
            }
        }
    }
    let k = kept.as_ref()?;
    let (dw, dh) = (k.shown.width() as f32, k.shown.height() as f32);
    let (dx, dy) = (((w - dw) / 2.0).round(), ((h - dh) / 2.0).round());
    canvas.draw_pixmap(dx as i32, dy as i32, k.shown.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    Some((dx, dy, dw, dh))
}

fn write_notes(canvas: &mut PixmapMut, pen: &Pen, slide: &Slide, (w, h, margin): (f32, f32, f32), (dx, dy, dw, dh): (f32, f32, f32, f32)) {
    let s = pen.scale;
    let (words, line) = (pen.theme.fg, pen.theme.accent);
    let stroke = Stroke { width: 2.0 * s, line_cap: tiny_skia::LineCap::Round, ..Stroke::default() };
    let room = margin - 26.0 * s;
    for side in [false, true] {
        let mine: Vec<&Note> = slide.notes.iter().filter(|n| n.right == side).collect();
        let (style, wrapped, tops) = SIZES.iter().map(|size| {
            let style = Style::new(size * s);
            let wrapped: Vec<Vec<String>> = mine.iter().map(|n| wrap(n.text, |l| pen.fonts.layout(l, &style, None).width <= room)).collect();
            let heights: Vec<f32> = wrapped.iter().map(|l| l.len() as f32 * LINE * s).collect();
            let (tops, fits) = stack(&heights, h, GAP * s);
            (style, wrapped, tops, fits)
        }).find_map(|(style, wrapped, tops, fits)| fits.then_some((style, wrapped, tops)))
            .unwrap_or_else(|| {
                let style = Style::new(SIZES[SIZES.len() - 1] * s);
                let wrapped: Vec<Vec<String>> = mine.iter().map(|n| wrap(n.text, |l| pen.fonts.layout(l, &style, None).width <= room)).collect();
                let heights: Vec<f32> = wrapped.iter().map(|l| l.len() as f32 * LINE * s).collect();
                let tops = stack(&heights, h, GAP * s).0;
                (style, wrapped, tops)
            });
        for (i, note) in mine.iter().enumerate() {
            let spot = (dx + note.x * dw, dy + note.y * dh);
            let lines = &wrapped[i];
            let ly = tops[i] + lines.len() as f32 * LINE * s / 2.0;
            let lx = if side { w - margin + 10.0 * s } else { margin - 10.0 * s };

            if let Some(dot) = PathBuilder::from_circle(spot.0, spot.1, 3.0 * s) {
                canvas.fill_path(&dot, &ink(line), FillRule::Winding, Transform::identity(), None);
            }
            let mut pb = PathBuilder::new();
            pb.move_to(spot.0, spot.1);
            pb.line_to(lx, spot.1);
            pb.line_to(lx, ly);
            if let Some(path) = pb.finish() {
                canvas.stroke_path(&path, &ink(line), &stroke, Transform::identity(), None);
            }

            for (n, text) in lines.iter().enumerate() {
                let layout = pen.fonts.layout(text, &style, None);
                let base = layout.lines.first().map_or(layout.height, |l| l.baseline);
                let y = tops[i] + (n as f32 + 0.5) * LINE * s - base;
                let x = if side { lx + 8.0 * s } else { lx - 8.0 * s - layout.width };
                pen.fonts.draw(canvas, &layout, x.round(), y.round(), words);
            }
        }
    }
}

const SIZES: [f32; 4] = [13.0, 12.0, 11.0, 10.0];
const LINE: f32 = 16.0;
const GAP: f32 = 12.0;

fn stack(heights: &[f32], room: f32, gap: f32) -> (Vec<f32>, bool) {
    let n = heights.len();
    let mut tops: Vec<f32> = heights.iter().enumerate().map(|(i, h)| room * (i as f32 + 1.0) / (n as f32 + 1.0) - h / 2.0).collect();
    for i in 0..n {
        let least = if i == 0 { 0.0 } else { tops[i - 1] + heights[i - 1] + gap };
        tops[i] = tops[i].max(least);
    }
    for i in (0..n).rev() {
        let most = if i + 1 == n { room } else { tops[i + 1] - gap } - heights[i];
        tops[i] = tops[i].min(most);
    }
    let fits = tops.first().is_none_or(|t| *t >= 0.0)
        && tops.windows(2).enumerate().all(|(i, t)| t[0] + heights[i] + gap <= t[1] + 0.5);
    (tops, fits)
}

#[cfg(test)]
mod tests {
    use super::{count, stack, wrap};
    use crate::common::ring_or_bar::with_bar;

    #[test]
    fn the_tour_leaves_out_the_picture_of_the_ring_for_a_desktop_with_the_bar() {
        assert_eq!(with_bar(false, count), with_bar(true, count) + 1);
        assert_eq!(with_bar(false, || super::title(0)), "The ring is the whole desktop");
        assert_ne!(with_bar(true, || super::title(0)), with_bar(false, || super::title(0)));
    }

    const OLD: [&str; 4] = [
        "83cceae3c66692f9691377431c8c47c24bb9cc4ab5e132086c2552a1c5932379",
        "79f9d7d81684ca8eaaa9db608f5376da44778a25eb43e5ca07707e233dae264a",
        "d2aaa72ae1576d4b3e5d935ccecfe00bf77295772dd332b89b13c72eaa06b9f9",
        "2c60e305b1212eacd8ec735deb1fac416e2697a7a6016e866cc2514afbaa7117",
    ];

    #[test]
    fn the_tours_pictures_are_todays_and_each_slide_has_its_own() {
        use sha2::{Digest, Sha256};
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("share/tour");
        let named = |bar| with_bar(bar, || super::all_slides().iter().map(|s| s.picture.to_string()).collect::<Vec<_>>());
        let mut used = std::collections::BTreeSet::new();
        for bar in [false, true] {
            let pictures = named(bar);
            let own: std::collections::BTreeSet<_> = pictures.iter().cloned().collect();
            assert_eq!(own.len(), pictures.len(), "two slides share a picture: {pictures:?}");
            used.extend(own);
        }
        let kept: std::collections::BTreeSet<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        assert_eq!(kept, used, "the pictures kept are the ones shown");
        for name in &used {
            let bytes = std::fs::read(dir.join(name)).unwrap();
            let sum = format!("{:x}", Sha256::digest(&bytes));
            assert!(!OLD.contains(&sum.as_str()), "{name} is an old picture");
            let img = crate::toolkit::picture::load(&dir.join(name)).unwrap_or_else(|| panic!("{name} does not open"));
            assert_eq!((img.width(), img.height()), (1600, 900), "{name}");
        }
    }

    #[test]
    fn notes_down_a_side_keep_a_clear_gap() {
        let (tops, fits) = stack(&[48.0, 32.0, 48.0], 140.0, 12.0);
        assert!(!fits, "{tops:?}");
        let (tops, fits) = stack(&[48.0, 32.0, 48.0], 200.0, 12.0);
        assert!(fits && tops[0] >= 0.0, "{tops:?}");
        for (i, h) in [48.0, 32.0].iter().enumerate() {
            assert!(tops[i] + h + 12.0 <= tops[i + 1] + 0.5, "{tops:?}");
        }
        assert!(tops[2] + 48.0 <= 200.0);
    }

    #[test]
    fn lines_as_long_as_they_fit() {
        let fits = |l: &str| l.chars().count() <= 12;
        assert_eq!(wrap("Put the pointer in this corner", fits), vec!["Put the", "pointer in", "this corner"]);
        assert_eq!(wrap("A wordtoolongtofitanywhere here", fits), vec!["A", "wordtoolongtofitanywhere", "here"]);
        assert!(wrap("", fits).is_empty());
    }
}
