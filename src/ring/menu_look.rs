//! The one size of every context menu the ring and the bar open.

use crate::common::widest;
use crate::toolkit::theme::sheet;
use crate::toolkit::widget::{self, Length, Node};

pub(super) fn row() -> f32 {
    sheet().menu_row
}

pub(super) fn edge() -> f32 {
    (sheet().menu_padding - sheet().snug_padding).max(0.0)
}

pub(super) fn inset() -> f32 {
    sheet().menu_padding
}

fn inside<M>(content: Node<M>) -> Node<M> {
    let side = || widget::space().width(Length::Fixed(inset())).height(Length::Fixed(0.0));
    widget::row(vec![side(), content.width(Length::Fill), side()]).gap(0.0).width(Length::Fill)
}

pub(super) fn line<M>(content: Node<M>, band: bool) -> Node<M> {
    let tall = Length::Fixed((row() - 2.0 * sheet().snug_padding).max(0.0));
    let inner = inside(content).height(tall);
    if band { inner.banded() } else { widget::card(inner).snug().flat() }
}

pub(super) fn words<M>(content: Node<M>) -> Node<M> {
    widget::card(inside(content)).snug().flat()
}

pub(super) fn frame<M>(items: Vec<Node<M>>) -> Node<M> {
    widget::column(items).padding(edge()).gap(0.0).width(Length::Shrink)
}

pub(super) fn groups<M>(items: Vec<Node<M>>) -> Node<M> {
    widget::column(items).padding(edge()).gap(group_gap()).width(Length::Shrink)
}

pub(super) fn tool_row<M>(tools: Vec<Node<M>>, close: Option<Node<M>>, gap: f32) -> Node<M> {
    tool_row_in(tools, close, gap, crate::ring::bar::right_to_left(&crate::toolkit::lang::in_use()))
}

fn tool_row_in<M>(tools: Vec<Node<M>>, close: Option<Node<M>>, gap: f32, rtl: bool) -> Node<M> {
    let pinned = close.is_some();
    let mut all = tools_in_order(tools, close, rtl);
    if !pinned {
        return widget::row(all).gap(gap);
    }
    let edge = |close: Node<M>, first: bool| {
        let fill = widget::space().width(Length::Fill);
        widget::row(if first { vec![close, fill] } else { vec![fill, close] }).gap(0.0).width(Length::Fill)
    };
    if rtl {
        let close = all.remove(0);
        widget::row(vec![edge(close, true), widget::row(all).gap(gap).width(Length::Shrink)]).gap(gap).width(Length::Fill)
    } else {
        let close = all.pop().expect("Close is in the row");
        widget::row(vec![widget::row(all).gap(gap).width(Length::Shrink), edge(close, false)]).gap(gap).width(Length::Fill)
    }
}

fn tools_in_order<M>(tools: Vec<Node<M>>, close: Option<Node<M>>, rtl: bool) -> Vec<Node<M>> {
    let size = crate::ring::menu_button();
    crate::ring::bar::in_reading_order(tools.into_iter().chain(close).map(|t| t.size(size)).collect(), rtl)
}

pub(super) fn group_gap() -> f32 {
    sheet().menu_group_gap
}

pub(super) fn beside() -> f32 {
    sheet().menu_edge
}

const SCALE_STEPS: u32 = 120;
const MOST_SCALE: u32 = 4;

pub(super) fn window_width<'a>(words: impl IntoIterator<Item = &'a str>, outside: f32) -> f32 {
    let widest = words.into_iter().map(widest::words).fold(0.0, f32::max);
    let k = sheet();
    let side = [outside, k.snug_padding, edge(), k.snug_padding, inset()];
    (SCALE_STEPS..=MOST_SCALE * SCALE_STEPS).map(|n| {
        let scale = n as f32 / SCALE_STEPS as f32;
        (2.0 * side.iter().map(|p| (p * scale).round()).sum::<f32>() + (widest * scale).ceil()) / scale
    }).fold(0.0, f32::max).ceil()
}

#[cfg(test)]
pub(crate) mod drawn {
    use crate::toolkit::theme::{drawn, Theme};
    use crate::toolkit::ui::Ui;
    use crate::toolkit::widget::Node;

    pub(crate) const SCALES: [f32; 5] = [1.0, 1.25, 1.5, 1.75, 2.0];

    pub(crate) const LARGEST: &str = "TRINDLE_MENU_LARGEST";

    type Rgb = [i32; 3];

    pub(crate) struct Seen {
        pub card: [u32; 4],
        pub words: [u32; 4],
        pub band: Option<[u32; 4]>,
    }

    pub(crate) fn seen(pix: &tiny_skia::Pixmap) -> Seen {
        let (w, h) = (pix.width(), pix.height());
        let rgb = |x: u32, y: u32| {
            let p = pix.pixel(x, y).unwrap();
            [i32::from(p.red()), i32::from(p.green()), i32::from(p.blue())]
        };
        let apart = |a: Rgb, b: Rgb| a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum::<i32>();
        let everywhere = || (0..h).flat_map(|y| (0..w).map(move |x| (x, y)));
        let commonest = |points: Vec<(u32, u32)>| {
            let mut seen = std::collections::HashMap::new();
            for (x, y) in points {
                *seen.entry(rgb(x, y)).or_insert(0u32) += 1;
            }
            seen.into_iter().max_by_key(|&(c, n)| (n, c))
        };
        let bounds = |points: Vec<(u32, u32)>| {
            (!points.is_empty()).then(|| points.iter().fold([u32::MAX, u32::MAX, 0, 0], |b, &(x, y)| [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]))
        };
        let page = rgb(0, 0);
        let card = commonest(everywhere().filter(|&(x, y)| apart(rgb(x, y), page) > 12).collect()).expect("nothing drawn").0;
        let edge = bounds(everywhere().filter(|&(x, y)| apart(rgb(x, y), card) <= 3).collect()).unwrap();
        let inside = |&(x, y): &(u32, u32)| x >= edge[0] && x <= edge[2] && y >= edge[1] && y <= edge[3];
        let words = bounds(everywhere().filter(inside).filter(|&(x, y)| apart(rgb(x, y), card) > 150).collect()).expect("no words on the card");
        let rest: Vec<_> = everywhere().filter(inside).filter(|&(x, y)| (4..=60).contains(&apart(rgb(x, y), card))).collect();
        let area = (edge[2] - edge[0]) * (edge[3] - edge[1]);
        let band = commonest(rest).filter(|&(_, n)| n >= area / 8).and_then(|(b, _)| bounds(everywhere().filter(inside).filter(|&(x, y)| rgb(x, y) == b).collect()));
        Seen { card: edge, words, band }
    }

    pub(crate) fn room_round_the_words<M: Clone + 'static>(node: Node<M>, theme: &Theme, canvas: (u32, u32)) -> [f32; 4] {
        let mut pix = tiny_skia::Pixmap::new(canvas.0, canvas.1).unwrap();
        Ui::new(node, theme.clone()).paint(&mut pix.as_mut(), 1.0);
        let Seen { card, words, .. } = seen(&pix);
        [(words[0] - card[0]) as f32, (words[1] - card[1]) as f32, (card[2] - words[2]) as f32, (card[3] - words[3]) as f32]
    }

    pub(crate) fn whole<M: Clone + 'static>(what: &str, menu: Node<M>, lines: usize, size: (f32, f32), scale: f32, even: bool) -> tiny_skia::Pixmap {
        if std::env::var_os(LARGEST).is_some() {
            let k = crate::toolkit::theme::sheet();
            assert_eq!(k.text, (22.0, 900), "the largest words were not in use");
        }
        let mut pix = tiny_skia::Pixmap::new((size.0 * scale).ceil() as u32, (size.1 * scale).ceil() as u32).unwrap();
        drawn::begin();
        Ui::new(menu, Theme::new(false, "")).paint(&mut pix.as_mut(), scale);
        let noted = drawn::end();
        let kept = kept_picture(&pix, what, scale);
        let said: Vec<_> = noted.drawn.iter().filter(|d| d.kind == drawn::Kind::Words).map(|d| d.at).collect();
        assert_eq!(said.len(), lines, "{what} at {scale}: {} lines of words for {lines} lines, so one broke or went missing: {said:?}", said.len());
        let mut down = said.clone();
        down.sort_by_key(|at| at.1);
        let steps: Vec<i32> = down.windows(2).filter(|w| w[0].3 == w[1].3).map(|w| w[1].1 - w[0].1).collect();
        if let (Some(least), Some(most)) = (steps.iter().min(), steps.iter().max()) {
            assert!(most - least <= 1, "{what} at {scale}: the lines are {steps:?} pixels apart, not evenly spaced");
        }
        let Seen { card, words, band } = seen(&pix);
        for at in &said {
            let right = at.0 + at.2 as i32;
            assert!(at.0 > card[0] as i32 && right < card[2] as i32 && right < pix.width() as i32, "{what} at {scale}: words at {at:?} leave the card {card:?}");
        }
        if !even {
            let_go(&kept);
            return pix;
        }
        let (left, right) = (words[0] - card[0], card[2] - words[2]);
        let slack = (scale * crate::toolkit::theme::sheet().text.0 / 7.0).ceil() as u32;
        assert!(left.abs_diff(right) <= slack, "{what} at {scale}: {left} pixels on the left of the words, {right} on the right");
        if let Some(b) = band {
            let (l, r) = (b[0] - card[0], card[2] - b[2]);
            assert!(l.abs_diff(r) <= 1, "{what} at {scale}: the band is {l} pixels in from the card on the left, {r} on the right");
        }
        let_go(&kept);
        pix
    }

    fn let_go(kept: &std::path::Path) {
        let _ = std::fs::remove_file(kept);
        if let Some(folder) = kept.parent() {
            let _ = std::fs::remove_dir(folder);
        }
    }

    fn kept_picture(pix: &tiny_skia::Pixmap, what: &str, scale: f32) -> std::path::PathBuf {
        let folder = crate::common::source::root().join("target/menu-pics/failed");
        let _ = std::fs::create_dir_all(&folder);
        let name: String = what.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        let path = folder.join(format!("{name}-at-{scale}.png"));
        let _ = on_page(pix).save_png(&path);
        path
    }

    pub(crate) fn button_margins<M: Clone + 'static>(menu: Node<M>, scale: f32) -> (u32, u32, Vec<i32>, u32) {
        let mut pix = tiny_skia::Pixmap::new((420.0 * scale) as u32, (260.0 * scale) as u32).unwrap();
        drawn::begin();
        Ui::new(menu, Theme::new(false, "")).paint(&mut pix.as_mut(), scale);
        let icons: Vec<_> = drawn::end().drawn.iter().filter(|d| d.kind == drawn::Kind::Icon).map(|d| d.at).collect();
        let Seen { card, .. } = seen(&pix);
        let left = icons.iter().map(|a| a.0).min().expect("buttons were drawn");
        let right = icons.iter().map(|a| a.0 + a.2 as i32).max().unwrap();
        let mut lefts: Vec<i32> = icons.iter().map(|a| a.0).collect();
        lefts.sort();
        (left as u32 - card[0], card[2] - right as u32, lefts, card[2] - card[0])
    }

    pub(crate) fn on_ring<M: Clone + 'static>(lines: Node<M>) -> Node<M> {
        let card = crate::toolkit::widget::card(lines).width(crate::toolkit::widget::Length::Shrink).snug().floats();
        crate::toolkit::widget::placed(card, |_, _| (16.0, 16.0))
    }

    pub(crate) fn on_bar<M: Clone + 'static>(lines: Node<M>) -> Node<M> {
        crate::toolkit::widget::placed(crate::toolkit::widget::card(lines).snug().tab(crate::ring::view::bar::popup_tab_radius()), |_, _| (16.0, 16.0))
    }

    pub(crate) fn on_page(pix: &tiny_skia::Pixmap) -> tiny_skia::Pixmap {
        let mut out = tiny_skia::Pixmap::new(pix.width(), pix.height()).unwrap();
        out.fill(tiny_skia::Color::from_rgba8(48, 48, 52, 255));
        out.draw_pixmap(0, 0, pix.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
        out
    }
}

#[cfg(test)]
mod tests {
    use crate::common::source::code;

    #[test]
    fn close_is_pinned_to_the_cards_edge() {
        use crate::toolkit::widget::{button, card, label, placed, row, Length};
        let tools = |rtl: bool, long: bool| {
            let named = |n: &str| button("window-close-symbolic", n);
            let mut items = vec![label(if long { "A window title that is much wider than the buttons" } else { "Hi" })];
            items.push(super::tool_row_in::<()>(vec![named("New window"), named("Star")], Some(named("Close")), 8.0, rtl));
            placed(card(super::frame(items)).snug().width(Length::Shrink), |_, _| (8.0, 8.0))
        };
        for scale in [1.0, 1.5, 1.75] {
            for rtl in [false, true] {
                let (left, right, _, _) = super::drawn::button_margins(tools(rtl, true), scale);
                assert!(left.abs_diff(right) <= 2, "scale {scale}, rtl {rtl}: {left} pixels before the first icon, {right} after the last");
                let (_, _, lefts, _) = super::drawn::button_margins(tools(rtl, false), scale);
                let steps: Vec<i32> = lefts.windows(2).map(|w| w[1] - w[0]).collect();
                assert!(steps.iter().max().unwrap() - steps.iter().min().unwrap() <= 1, "scale {scale}, rtl {rtl}: icons {steps:?} apart, the room before Close is not the usual");
            }
        }
        let plain = {
            let named = |n: &str| button("window-close-symbolic", n);
            let items = vec![label("A window title that is much wider than the buttons"), row::<()>(vec![named("New window"), named("Star"), named("Close")]).gap(8.0)];
            placed(card(super::frame(items)).snug().width(Length::Shrink), |_, _| (8.0, 8.0))
        };
        let (.., pinned) = super::drawn::button_margins(tools(false, true), 1.0);
        let (.., unpinned) = super::drawn::button_margins(plain, 1.0);
        assert_eq!(pinned, unpinned, "the card grew for Close");
    }

    #[test]
    fn close_ends_the_row_and_starts_it_when_mirrored() {
        let said = |close: bool, rtl: bool| {
            let named = |n: &str| crate::toolkit::widget::button("window-close-symbolic", n);
            let row = super::tools_in_order::<()>(vec![named("New window"), named("Star")], close.then(|| named("Close")), rtl);
            row.iter().flat_map(|b| b.said()).collect::<Vec<_>>()
        };
        assert_eq!(said(true, false), ["button: New window", "button: Star", "button: Close"]);
        assert_eq!(said(true, true), ["button: Close", "button: Star", "button: New window"]);
        assert_eq!(said(false, false), ["button: New window", "button: Star"]);
    }

    #[test]
    fn every_context_menu_takes_its_measures_from_the_one_place() {
        let builders = [
            ("sni/menu.rs", code(include_str!("sni/menu.rs")), true),
            ("view/menu.rs", code(include_str!("view/menu.rs")), true),
            ("view/window_ring.rs", code(include_str!("view/window_ring.rs")), true),
            ("view/desktops.rs", code(include_str!("view/desktops.rs")), true),
            ("float/menu.rs", code(include_str!("float/menu.rs")), true),
            ("plugins.rs", code(include_str!("plugins.rs")), false),
        ];
        for (file, whole, direct) in &builders {
            let text = whole.split("#[cfg(test)]").next().unwrap_or_default();
            assert!(!text.contains("menu_padding") && !text.contains("GROUP_GAP") && !text.contains("sheet().menu_row"), "{file} sets a menu measure of its own");
            if *direct {
                assert!(text.contains("menu_look::"), "{file} builds a menu without the shared measures");
            }
        }
        let window = &builders[2].1;
        let menu = &window[window.find("fn window_menu_card").unwrap()..];
        assert!(menu[..menu.find("\n    }\n").unwrap()].contains("window_menu_frame("), "the window's menu is built in one place");
        let frame = &window[window.find("fn window_menu_frame").unwrap()..];
        assert!(frame[..frame.find("\n}\n").unwrap()].contains("menu_look::groups(items)"), "the window's menu is framed with the shared measures");
        let float = &builders[4].1;
        assert!(!float.contains("const WIDTH"), "the bubble's menu has no width of its own");
    }

    const WHOLE: [&str; 5] = [
        "no_line_of_the_bubbles_menu_breaks_or_is_cut_at_any_scale_or_in_any_language",
        "no_line_of_a_plugins_menu_breaks_or_is_cut_at_any_scale_or_in_any_language",
        "no_line_of_a_tray_menu_breaks_or_is_cut_at_any_scale_or_in_any_language",
        "no_line_of_an_apps_menu_breaks_or_is_cut_at_any_scale_or_in_any_language",
        "no_line_of_a_windows_menu_breaks_or_is_cut_at_any_scale_or_in_any_language",
    ];

    #[test]
    fn every_context_menu_is_whole_in_the_largest_words() {
        if std::env::var_os(super::drawn::LARGEST).is_some() {
            return;
        }
        let sheet = std::env::temp_dir().join(format!("trindle-menu-largest-{}.css", std::process::id()));
        std::fs::write(&sheet, ":root {\n  --trindle-text-size: 22;\n  --trindle-text-weight: 900;\n}\n").unwrap();
        let out = std::process::Command::new(std::env::current_exe().unwrap()).args(WHOLE).arg("--test-threads=1")
            .env("TRINDLE_TEST_THEME", &sheet).env(super::drawn::LARGEST, "1").output().unwrap();
        let _ = std::fs::remove_file(&sheet);
        let said = String::from_utf8_lossy(&out.stdout);
        for name in WHOLE {
            assert!(said.lines().any(|l| l.starts_with("test ") && l.ends_with(&format!("::{name} ... ok"))), "{name} failed in the largest words:\n{said}");
        }
    }

    #[test]
    fn the_trays_and_the_plugins_menus_are_built_by_the_shared_frame() {
        let plugins = code(include_str!("plugins.rs"));
        assert!(plugins.contains("menu_frame(all.iter()"), "a plugin's menu on the ring");
        let sni = code(include_str!("sni/menu.rs"));
        assert!(sni.contains("menu_look::frame(lines)") && sni.contains("menu_look::line(content"), "the shared frame and line");
    }
}
