//! Tests of the bar's parts.

use super::*;
use crate::ring::Job;
use crate::toolkit::input::{Button, Mods};
use crate::toolkit::theme::Theme;
use crate::toolkit::ui::Ui;

#[test]
fn a_list_of_hidden_tools_that_cannot_be_written_is_not_called_kept() {
    let list = vec!["screenshot".to_string()];
    assert!(!save_hidden(&list, |_, _| Err(std::io::Error::other("disk full"))));
    let mut wrote = String::new();
    assert!(save_hidden(&list, |k, v| { wrote = format!("{k}={v}"); Ok(()) }));
    assert_eq!(wrote, format!("{}=screenshot", rule::TOOLS_HIDDEN));
}

fn painted(n: usize, across: f32, titles: bool) -> Vec<(f32, bool, bool)> {
    let kept = Rc::new(RefCell::new(Vec::new()));
    let probe: Probe = Some(kept.clone());
    let front = |k| WindowState { front: k == 0, ..WindowState::default() };
    let buttons: Vec<Node<Msg>> = (0..n).map(|k| window_face(&format!("Window number {k}"), vec!["text-x-generic".into()], front(k), titles, false, probe.clone())).collect();
    let node = row(buttons).gap(style::bar_gap()).width(Length::Fixed(across)).height(Length::Fixed(core()));
    let mut pix = tiny_skia::Pixmap::new(across as u32, core() as u32).unwrap();
    let mut ui = Ui::new(node, Theme::new(false, ""));
    ui.paint(&mut pix.as_mut(), 1.0);
    let seen = kept.borrow().clone();
    seen
}

#[test]
fn one_window_fills_the_whole_middle_and_several_share_it_equally() {
    let gap = style::bar_gap();
    for (n, across) in [(1usize, 900.0f32), (2, 900.0), (3, 900.0), (5, 1200.0)] {
        let seen = painted(n, across, true);
        assert_eq!(seen.len(), n, "one button for each window");
        let want = (across - gap * (n as f32 - 1.0)) / n as f32;
        for (share, _, _) in &seen {
            assert!((share - want).abs() <= 1.5, "{n} windows over {across}: {share} against {want}");
        }
    }
}

fn one(title: &str, across: f32, titles: bool) -> (bool, bool) {
    let kept = Rc::new(RefCell::new(Vec::new()));
    let probe: Probe = Some(kept.clone());
    let node = window_face(title, vec!["text-x-generic".into()], WindowState::default(), titles, false, probe.clone()).width(Length::Fixed(across)).height(Length::Fixed(core()));
    let mut pix = tiny_skia::Pixmap::new(across as u32, core() as u32).unwrap();
    Ui::new(node, Theme::new(false, "")).paint(&mut pix.as_mut(), 1.0);
    let seen = kept.borrow().clone();
    (seen[0].1, seen[0].2)
}

#[test]
fn a_whole_name_has_no_tooltip_and_a_cut_name_or_an_icon_alone_has_one() {
    assert_eq!(one("Terminal", 600.0, true), (true, false), "whole: no tip");
    let long = "A document with a very long name indeed, more than any button holds";
    assert_eq!(one(long, 200.0, true), (true, true), "cut: the tip shows the whole name");
    assert_eq!(one("Terminal", 40.0, true), (false, true), "icon alone: always a tip");
    assert_eq!(one("Terminal", 600.0, false), (false, true), "titles off: icon alone, always a tip");
}

#[test]
fn every_button_drops_its_title_together_when_no_room_for_five_letters_is_left() {
    let mut flips = Vec::new();
    for across in (100..1200).step_by(20) {
        let seen = painted(4, across as f32, true);
        assert!(seen.windows(2).all(|p| p[0].1 == p[1].1), "buttons disagree at {across}: {seen:?}");
        flips.push(seen[0].1);
    }
    assert!(!flips[0] && *flips.last().unwrap(), "titles go when narrow and show when wide");
    assert!(flips.windows(2).all(|p| !p[0] || p[1]), "once shown, narrower never shows again before wider");
    assert!(painted(2, 900.0, false).iter().all(|(_, titled, _)| !titled), "the switch off shows icons alone");
}

fn face_pixels(state: WindowState) -> tiny_skia::Pixmap {
    let node = window_face("Mail", vec!["text-x-generic".into()], state, true, false, None).width(Length::Fixed(300.0)).height(Length::Fixed(core()));
    let mut pix = tiny_skia::Pixmap::new(300, core() as u32).unwrap();
    Ui::new(node, Theme::new(false, "#2295f1")).paint(&mut pix.as_mut(), 1.0);
    pix
}

#[test]
fn a_window_that_wants_attention_carries_a_dot_in_the_highlight() {
    let blue = |pix: &tiny_skia::Pixmap| pix.pixels().iter().filter(|p| p.blue() > 200 && p.red() < 80 && p.alpha() > 200).count();
    assert_eq!(blue(&face_pixels(WindowState::default())), 0, "no dot while nothing is asked");
    assert!(blue(&face_pixels(WindowState { attention: true, ..WindowState::default() })) > 4, "the dot shows");
}

#[derive(Clone, Debug, PartialEq)]
enum T {
    Press,
    Menu,
    At(i32, i32),
    Picked(usize),
    Idle,
}

fn sent(node: Node<T>, inputs: &[Input], hold: bool) -> (Vec<T>, Option<Rect>) {
    let mut ui = Ui::new(row(vec![node]).gap(0.0), Theme::new(false, ""));
    let mut pix = tiny_skia::Pixmap::new(200, 60).unwrap();
    ui.paint(&mut pix.as_mut(), 1.0);
    let now = crate::common::test_clock::origin();
    let (mut out, mut waiting) = (Vec::new(), None);
    for input in inputs {
        let reply = ui.input(input, now);
        out.extend(reply.messages);
        waiting = reply.hold.or(waiting);
    }
    if let (true, Some(n)) = (hold, waiting) {
        out.extend(ui.held(n).messages);
    }
    out.retain(|m| *m != T::Idle);
    (out, ui.take_pressed())
}

fn key(sym: Keysym, shift: bool) -> Input {
    Input::Key { sym, text: None, mods: Mods { shift, ..Mods::default() }, repeat: false }
}

fn pressed_drawing() -> Node<T> {
    with_press_and_menu(drawing((30.0, 30.0), "Mail", |_, _| {}), T::Press, |_| T::Menu, |_| T::Idle)
}

#[test]
fn a_click_on_a_window_or_a_favourite_presses_it_once_and_never_twice() {
    let (x, y) = (15.0, 15.0);
    let click = [Input::PointerIn { x, y }, Input::Press { button: Button::Left, x, y }, Input::Release { button: Button::Left, x, y }];
    assert_eq!(sent(pressed_drawing(), &click, false).0, [T::Press], "the press and the pointer's own up are one press");
    let touch = [Input::TouchDown { id: 1, x, y }, Input::TouchUp { id: 1 }];
    assert_eq!(sent(pressed_drawing(), &touch, false).0, [T::Press], "a short touch: one press");
}

#[test]
fn a_right_click_a_held_finger_and_the_menu_keys_ask_for_the_menu_over_the_button() {
    let (x, y) = (15.0, 15.0);
    let right = [Input::PointerIn { x, y }, Input::Press { button: Button::Right, x, y }, Input::Release { button: Button::Right, x, y }];
    assert_eq!(sent(pressed_drawing(), &right, false).0, [T::Menu]);
    let (held, at) = sent(pressed_drawing(), &[Input::TouchDown { id: 1, x, y }], true);
    assert_eq!(held, [T::Menu], "a held finger asks as a right click does");
    assert!(at.is_some_and(|r| r.w == 30.0), "a held finger notes where the button is, for the card to sit over it: {at:?}");
    let moved = [Input::TouchDown { id: 1, x, y }, Input::TouchMove { id: 1, x: x + 40.0, y }];
    assert!(sent(pressed_drawing(), &moved, true).0.is_empty(), "a finger that moves is called off");
    let tab = key(Keysym::Tab, false);
    assert_eq!(sent(pressed_drawing(), &[tab.clone(), key(Keysym::Menu, false)], false).0, [T::Menu], "the Menu key");
    assert_eq!(sent(pressed_drawing(), &[tab.clone(), key(Keysym::F10, true)], false).0, [T::Menu], "Shift and F10");
    let (by_key, at) = sent(pressed_drawing(), &[tab.clone(), key(Keysym::Return, false)], false);
    assert_eq!(by_key, [T::Press], "Enter presses it once");
    assert!(at.is_some(), "a key press notes where the button is too");
    assert_eq!(sent(pressed_drawing(), &[tab, key(Keysym::space, false)], false).0, [T::Press]);
}

#[test]
fn every_way_of_asking_for_a_menu_gives_the_asked_buttons_own_place_not_the_last_pressed() {
    let at = |b: [f32; 4]| T::At(b[0] as i32, b[2] as i32);
    let second = || row(vec![space().width(Length::Fixed(100.0)), with_press_and_menu(drawing((30.0, 30.0), "Mail", |_, _| {}), T::Press, at, |_| T::Idle)]).gap(0.0);
    let (x, y) = (115.0, 15.0);
    let right = [Input::PointerIn { x, y }, Input::Press { button: Button::Right, x, y }, Input::Release { button: Button::Right, x, y }];
    assert_eq!(sent(second(), &right, false).0, [T::At(100, 30)], "a right click");
    assert_eq!(sent(second(), &[Input::TouchDown { id: 1, x, y }], true).0, [T::At(100, 30)], "a held finger");
    let tab = key(Keysym::Tab, false);
    assert_eq!(sent(second(), &[tab.clone(), key(Keysym::Menu, false)], false).0, [T::At(100, 30)], "the Menu key, nothing pressed first");
    assert_eq!(sent(second(), &[tab, key(Keysym::F10, true)], false).0, [T::At(100, 30)], "Shift and F10");
}

fn tool() -> Node<T> {
    with_press_and_menu(drawing((30.0, 30.0), "Settings", |_, _| {}), T::Press, |_| T::Menu, |_| T::Idle)
}

#[test]
fn a_tools_hide_comes_from_a_right_click_a_held_finger_or_the_menu_keys_on_the_row_itself() {
    let (x, y) = (15.0, 15.0);
    let right = [Input::PointerIn { x, y }, Input::Press { button: Button::Right, x, y }, Input::Release { button: Button::Right, x, y }];
    assert_eq!(sent(tool(), &right, false).0, [T::Menu], "a right click asks");
    assert_eq!(sent(tool(), &[Input::TouchDown { id: 1, x, y }], true).0, [T::Menu], "a held finger asks as a right click does");
    let short = [Input::TouchDown { id: 1, x, y }, Input::TouchUp { id: 1 }];
    assert_eq!(sent(tool(), &short, true).0, [T::Press], "a short touch uses the tool");
    let moved = [Input::TouchDown { id: 1, x, y }, Input::TouchMove { id: 1, x: x + 40.0, y }];
    assert!(sent(tool(), &moved, true).0.is_empty(), "a finger that moves is called off");
    let tab = key(Keysym::Tab, false);
    assert_eq!(sent(tool(), &[tab.clone(), key(Keysym::Return, false)], false).0, [T::Press], "Enter uses the tool");
    assert_eq!(sent(tool(), &[tab.clone(), key(Keysym::Menu, false)], false).0, [T::Menu], "the Menu key on the tool itself");
    assert_eq!(sent(tool(), &[tab, key(Keysym::F10, true)], false).0, [T::Menu], "Shift and F10");
}

#[test]
fn every_row_of_a_list_asks_through_the_toolkit_with_no_second_stop() {
    let code = crate::common::source::code(include_str!("../bar.rs"));
    let row = &code[code.find("fn list_row(").unwrap()..];
    assert!(row[..row.find("\n}\n").unwrap()].contains("with_press_and_menu(node, press, menu"), "a row's click, keys and menu are the one helper's");
    assert!(!code.contains("fn with_menu"), "no thin second stop under a tool");
}

#[test]
fn a_tray_icon_asks_for_its_menu_through_the_toolkit_with_no_stop_of_its_own() {
    let code = crate::common::source::code(include_str!("../../sni/mod.rs"));
    let node = &code[code.find("fn node(").unwrap()..];
    let node = &node[..node.find("\n    }\n").unwrap()];
    assert!(node.contains("on_menu_request"), "a right click, a held finger and the Menu key on the icon");
    assert!(!node.contains("on_keys") && !node.contains("Pointer::Menu"), "nothing laid over it answers them twice");
}

fn told<M: Clone + 'static>(node: Node<M>, w: u32, tabs: usize) -> (Vec<(accesskit::Role, String)>, Option<String>) {
    let mut ui = Ui::new(node, Theme::new(false, ""));
    ui.lay_at(w, 60);
    let now = crate::common::test_clock::origin();
    for _ in 0..tabs {
        ui.input(&key(Keysym::Tab, false), now);
    }
    let tree = ui.access("Bar");
    let names: Vec<(accesskit::Role, String)> = tree.nodes.iter().filter_map(|(_, p)| p.label().map(|l| (p.role(), l.to_string()))).collect();
    let focus = tree.nodes.iter().find(|(id, _)| *id == tree.focus).and_then(|(_, p)| p.label().map(str::to_string));
    (names, focus)
}

#[test]
fn the_keys_reach_every_button_of_the_bar_in_turn() {
    let parts = || row(vec![
        button("view-app-grid-symbolic", "All apps").size(30.0).on_press(T::Press),
        pressed_drawing().width(Length::Fixed(30.0)),
        tool(),
    ]).gap(4.0);
    let stops: Vec<Option<String>> = (1..=4).map(|n| told(parts(), 300, n).1).collect();
    assert_eq!(stops, [Some("All apps".to_string()), Some("Mail".to_string()), Some("Settings".to_string()), Some("All apps".to_string())], "one stop for each, then round again");
}

#[test]
fn a_screen_reader_hears_the_bar_as_one_region_each_window_with_its_state_and_the_time() {
    let state = WindowState { front: true, ..WindowState::default() };
    let wins = row(vec![window_face("Terminal", vec!["text-x-generic".into()], state, true, false, None)]).width(Length::Fixed(300.0));
    let (names, _) = told(bar_region(vec![wins, clock_node("10:42".into(), "Sat 21 Nov".into())], 6.0), 600, 0);
    let has = |role: accesskit::Role, name: &str| names.iter().any(|(r, n)| *r == role && n == name);
    assert!(has(accesskit::Role::Region, t!("ring-bar")), "the bar is one region named Bar: {names:?}");
    assert!(names.iter().any(|(_, n)| *n == rule::window_spoken("Terminal", true, false, false)), "the window says it is in front: {names:?}");
    assert!(names.iter().any(|(_, n)| *n == t!("ring-bar-clock", time = "10:42", date = "Sat 21 Nov")), "the clock says the time: {names:?}");
}

fn middle_width(items: Vec<Node<Msg>>) -> f32 {
    let probe = Rc::new(RefCell::new(Vec::new()));
    let seen = probe.clone();
    let mut parts = items;
    parts.insert(1, drawing((1.0, 1.0), "", move |pm, pen| seen.borrow_mut().push(pm.width() as f32 / pen.scale)).width(Length::Fill).height(Length::Fixed(10.0)));
    let mut ui = Ui::new(row(parts).gap(0.0).width(Length::Fixed(600.0)).height(Length::Fixed(40.0)), Theme::new(false, ""));
    let mut pix = tiny_skia::Pixmap::new(600, 40).unwrap();
    ui.paint(&mut pix.as_mut(), 1.0);
    let widths = probe.borrow();
    widths.first().copied().unwrap_or_default()
}

#[test]
fn a_strip_of_icons_is_only_as_wide_as_its_buttons_and_leaves_the_middle_to_the_windows() {
    let tools = |n: usize| icon_strip((0..n).map(|_| button("view-more-symbolic", "Tool").size(30.0).on_press(Msg::idle())).collect(), false);
    let middle = middle_width(vec![tools(4), tools(2)]);
    let strips = 6.0 * 30.0 + 4.0 * style::bar_button_gap();
    assert!(middle >= 600.0 - strips - 1.0, "the middle keeps the room the strips do not need: {middle}");
}

#[test]
fn a_new_bar_height_changes_the_strip_and_its_kept_room_in_place() {
    assert!(rule::new_height(40, 48) && !rule::new_height(40, 40));
    let code = crate::common::source::code(include_str!("../bar.rs"));
    let restyle = &code[code.find("pub fn restyle").unwrap()..];
    let restyle = &restyle[..restyle.find("\n    }\n").unwrap()];
    assert!(restyle.contains("set_keep(") && restyle.contains("resize("), "the panel's room follows its height");
    assert!(!code.contains("fn outdated"), "a new height never makes the strip again");
    let s = |n: &str| Some(n.to_string());
    assert_eq!(rule::bars_changed(&[s("eDP-1")], &[s("eDP-1")]), (vec![], vec![]), "the same screens keep their strips");
}

#[test]
fn the_bars_sizes_come_from_the_style_sheet_not_from_the_code() {
    let code = crate::common::source::code(include_str!("../bar.rs"));
    for baked in ["const PAD", "const GAP", "const SIDE", "const TYPED", "const NAME_HEIGHT", "const CLOCK", "const EDGE", "const TILE_PAD", "14.0 * s", "9.0 * s", "18.0,", "h: 1.5"] {
        assert!(!code.contains(baked), "a size is baked into the bar's code: {baked}");
    }
}

#[test]
fn the_left_column_crosses_over_in_one_fade_that_reduce_motion_ends_at_once() {
    let code = crate::common::source::code(include_str!("../bar.rs"));
    let fade = &code[code.find("fn fade_left").unwrap()..];
    let fade = &fade[..fade.find("\n    }\n").unwrap()];
    assert_eq!(fade.matches("motion::fade(").count(), 1, "one fade, which reduce motion ends at once");
    assert!(fade.contains("rule::cross_over(k)"), "the faces go and come one after the other");
}

fn picture_strip(across: f32) -> Node<Msg> {
    let size = style::bar_button();
    let fav = |icon: &'static str| {
        let edge = super::size(S::Edge);
        drawing((size, size), icon, move |pm, pen| {
            let i = size - 2.0 * edge;
            paint_icon(pm, pen, &[icon.to_string()], edge, edge, i);
        })
    };
    let mut items = vec![button("view-app-grid-symbolic", t!("ring-all-apps")).size(size).tinted(Job::Programs.share()), fav("firefox"), fav("thunderbird"), fav("utilities-terminal")];
    let wins = [("Firefox", "firefox", WindowState { front: true, ..WindowState::default() }), ("Inbox - Mail", "thunderbird", WindowState { attention: true, ..WindowState::default() }),
                ("Notes.txt - Text", "accessories-text-editor", WindowState::default())];
    items.push(row(wins.iter().map(|(t, i, s)| window_face(t, vec![i.to_string()], *s, true, false, None)).collect()).gap(style::bar_gap()).width(Length::Fill).height(Length::Fill));
    let bell = drawing((size, size), "Notifications", |pm, pen| {
        paint_icon_button(pm, pen, "preferences-system-notifications-symbolic", false);
        paint_badge(pm, pen, "3");
    });
    items.push(icon_strip(vec![bell], false));
    items.push(clock_node("10:42".into(), "Sat 21 Nov".into()));
    items.push(button("system-shutdown-symbolic", t!("ring-power")).size(size).tinted(Job::Computer.share()));
    bar_region(items, style::bar_gap()).width(Length::Fixed(across)).height(Length::Fixed(strip_height() as f32))
}

fn picture_menu(across: f32, bar: &BarState, names: &[(&str, &str)], typed: &str) -> (Node<Msg>, f32) {
    let (inset, radius) = (style::bar_tab_inset(), style::bar_tab_radius());
    let body = across - 2.0 * inset;
    let pad = super::size(S::TilePad);
    let edge = rule::edge_room(style::bar_space(), pad);
    let grid_w = super::grid_room(body, edge);
    let cols = rule::columns(grid_w, style::bar_tile(), style::bar_tile_gap());
    let rows: Vec<Node<Msg>> = names.chunks(cols).map(|c| row(c.iter().enumerate().map(|(k, (n, i))| {
        tile_face(n.to_string(), vec![i.to_string()], rule::marked(n, typed), !typed.is_empty() && k == 0, style::bar_tile())
    }).collect()).gap(style::bar_tile_gap()).width(Length::Shrink)).collect();
    let n = names.len().div_ceil(cols) as f32;
    let rows_h = n * tile_height() + (n - 1.0).max(0.0) * rule::row_gap(style::bar_space(), pad);
    let height = rule::menu_wanted(2.0 * edge, rows_h, !typed.is_empty(), super::side_floor(bar, picture_status(), None, super::size(S::SideHeight)), super::size(S::Typed));
    let grid = column(rows).gap(rule::row_gap(style::bar_space(), pad)).centred().width(Length::Fill);
    let row = super::menu_row(left_column(bar, picture_status, None), column(vec![grid]).padding(edge).width(Length::Fill), body, false);
    (folder_tab(row, radius, Some(height), Rc::new(Cell::new((true, true)))), height)
}

#[test]
fn every_row_of_apps_is_one_line_at_every_screen_width_and_scale() {
    let pad = super::size(S::TilePad);
    let edge = rule::edge_room(style::bar_space(), pad);
    let (tile, gap) = (style::bar_tile(), style::bar_tile_gap());
    let mut wrong = Vec::new();
    for (scale, across) in [1.0_f32, 1.25, 1.5, 1.75, 2.0].into_iter().flat_map(|s| (800..=2600_u32).step_by(if s == 1.0 { 1 } else { 29 }).map(move |a| (s, a))) {
        let body = across as f32 - 2.0 * style::bar_tab_inset();
        let cols = rule::columns(super::grid_room(body, edge).max(tile), tile, gap);
        let rows = (0..3).map(|r| row((0..cols).map(|c| tile_face(format!("{r}-{c}"), Vec::new(), Vec::new(), false, tile).pressable(Msg::idle())).collect())
            .gap(gap).width(Length::Shrink)).collect();
        let apps = scroll("bar:apps", column(rows).centred().width(Length::Fill)).height(Length::Fixed(tile_height())).width(Length::Fill);
        let left = space().width(Length::Fixed(super::size(S::Side)));
        let mut ui = Ui::new(super::menu_row(left, column(vec![apps]).padding(edge).width(Length::Fill), body, false), Theme::chosen());
        let (w, h) = ((body * scale).round() as u32, (200.0 * scale) as u32);
        if scale != 1.0 {
            ui.paint(&mut tiny_skia::Pixmap::new(w, h).unwrap().as_mut(), scale);
        }
        ui.lay_at(w, h);
        let tiles: Vec<_> = ui.boxes().into_iter().filter(|b| b.2.is_some()).take(cols).collect();
        let lines: std::collections::BTreeSet<i32> = tiles.iter().map(|b| b.1.y as i32).collect();
        if tiles.len() != cols || lines.len() != 1 {
            wrong.push(format!("{across} wide at {scale}: {cols} columns on {} lines", lines.len()));
        }
    }
    assert!(wrong.is_empty(), "{} widths:\n{}", wrong.len(), wrong.join("\n"));
}

fn picture_status() -> Vec<Node<Msg>> {
    let spec = [("audio-volume-high-symbolic", "Volume", false), ("audio-input-microphone-symbolic", crate::ring::mic::off_tip(), false),
                ("bluetooth-active-symbolic", "Bluetooth", false), ("network-wireless-symbolic", "Wi-Fi", false),
                ("display-brightness-symbolic", "Brightness", false), (crate::ring::tray::CUP_ICON, "Keep awake", true)];
    spec.iter().map(|(icon, tip, on)| button(*icon, *tip).size(core()).on(*on).tinted(Job::Computer.share())).collect()
}

const PICTURE_APPS: [(&str, &str); 18] = [("Apps", "trindle-store"), ("Calculator", "accessories-calculator"), ("Calendar", "office-calendar"), ("Camera", "camera-photo"),
    ("Firefox", "firefox"), ("Folders", "system-file-manager"), ("GIMP", "gimp"), ("Mail", "thunderbird"), ("Music", "rhythmbox"), ("Notes", "accessories-text-editor"),
    ("Photos", "image-viewer"), ("Settings", "trindle-settings"), ("Terminal", "utilities-terminal"), ("Text", "accessories-text-editor"), ("VLC", "vlc"),
    ("Writer", "libreoffice-writer"), ("Calc", "libreoffice-calc"), ("Activity", "trindle-activity")];

fn picture(dir: &std::path::Path, name: &str, node: Node<Msg>, (w, h): (f32, f32), light: bool) {
    let theme = Theme::new(light, "#2295f1");
    let mut pix = tiny_skia::Pixmap::new((w * 2.0) as u32, (h * 2.0) as u32).unwrap();
    pix.fill(if light { tiny_skia::Color::from_rgba8(200, 205, 212, 255) } else { tiny_skia::Color::from_rgba8(36, 40, 46, 255) });
    let mut ui = Ui::new(node, theme);
    ui.paint(&mut pix.as_mut(), 2.0);
    pix.save_png(dir.join(format!("{name}.png"))).unwrap();
}

#[test]
#[ignore]
fn bar_pictures() {
    let Some(dir) = std::env::var_os("BAR_SHOTS").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&dir).unwrap();
    let across = 1280.0;
    let strip_h = strip_height() as f32;
    let open = BarState { ctl: 1.0, volume: 60.0, brightness: 80.0, ..BarState::default() };
    let typing = BarState { ctl: 0.0, ltr: 1.0, shown_letters: "ca".into(), shown_typed: true, ..BarState::default() };
    let found: Vec<(&str, &str)> = PICTURE_APPS.iter().copied().filter(|(n, _)| !rule::marked(n, "ca").is_empty()).collect();
    for light in [false, true] {
        let look = if light { "light" } else { "dark" };
        picture(&dir, &format!("bar-{look}"), picture_strip(across), (across, strip_h), light);
        for (what, bar, apps, typed) in [("menu", &open, PICTURE_APPS.to_vec(), ""), ("menu-typing", &typing, found.clone(), "ca")] {
            let (tab, height) = picture_menu(across, bar, &apps, typed);
            let room = height + 80.0;
            let inset = style::bar_tab_inset() - style::bar_tab_radius();
            let shade = drawing((1.0, 1.0), "", |pm, _| pm.fill(tiny_skia::Color::from_rgba(0.0, 0.0, 0.0, style::bar_shade()).unwrap_or(tiny_skia::Color::TRANSPARENT)))
                .width(Length::Fill).height(Length::Fill);
            let whole = layers(vec![shade, placed(tab, move |_, (_, ah)| (inset, ah - height))]).width(Length::Fixed(across)).height(Length::Fixed(room));
            let page = column(vec![whole, picture_strip(across)]).gap(0.0).width(Length::Fixed(across));
            picture(&dir, &format!("{what}-{look}"), page, (across, room + strip_h), light);
        }
        let place = rule::power_place(across, style::bar_button(), style::bar_gap(), false);
        for (what, armed) in [("power", None), ("power-armed", Some("PowerOff"))] {
            let over = layers(vec![power_tab(true, armed, place, 1.0, false)]).width(Length::Fixed(across)).height(Length::Fixed(120.0));
            let page = column(vec![over, picture_strip(across)]).gap(0.0).width(Length::Fixed(across));
            picture(&dir, &format!("{what}-{look}"), page, (across, 120.0 + strip_h), light);
        }
        let page_of = |shade: u8| {
            let mut p = tiny_skia::Pixmap::new(320, 200).unwrap();
            p.fill(tiny_skia::Color::from_rgba8(shade, shade, shade, 255));
            p.fill_rect(tiny_skia::Rect::from_xywh(0.0, 0.0, 320.0, 28.0).unwrap(), &tiny_skia::Paint::default(), tiny_skia::Transform::identity(), None);
            Some(Rc::new(p))
        };
        let items = vec![
            pictures::Pictured { title: "BBC News - Firefox".into(), name: Some("BBC News - Firefox".into()), icons: vec!["firefox".into()], picture: page_of(230), minimised: false },
            pictures::Pictured { title: "Firefox".into(), name: None, icons: vec!["firefox".into()], picture: page_of(120), minimised: true },
        ];
        let tall = pictures::tile_size(true).1 + 4.0 * style::bar_strip_pad() + 40.0;
        let icon_at = (style::bar_button() + 2.0 * style::bar_gap(), style::bar_button());
        let tab = tab_rising(pictures::pictures_grid(items, 4, 1000.0, Msg::idle(), |_| Msg::idle(), |_| Msg::idle()), None, icon_at, 1.0);
        let over = layers(vec![tab]).width(Length::Fixed(across)).height(Length::Fixed(tall));
        let page = column(vec![over, picture_strip(across)]).gap(0.0).width(Length::Fixed(across));
        picture(&dir, &format!("window-pictures-{look}"), page, (across, tall + strip_h), light);
    }
}

#[test]
fn a_tray_menu_rises_from_the_bar_and_sinks_back() {
    let code = crate::common::source::code(include_str!("../bar.rs"));
    let slides = &code[code.find("fn slides").unwrap()..];
    assert!(slides[..slides.find("\n    }\n").unwrap()].contains("self.beside.is_some()"), "it sinks with the bar");
    assert!(code.contains("Over::Tools | Over::Favourites | Over::Tray | Over::Beside | Over::Desktops | Over::Windows(_) | Over::Pictures(_) | Over::Power) {\n            self.rise();"), "it rises");
    let app = crate::common::source::code(include_str!("../app.rs"));
    assert!(app.contains("super::bar::tab_rising(make(), None, self.bar.anchor, self.bar.slide)"), "it is a folder tab drawn as far up as it has come");
    let chosen = include_str!("../../chosen.rs");
    assert!(chosen.contains("t!(\"ring-bar-hide\")") && chosen.contains("t!(\"ring-bar-add\")"));
}

#[test]
fn the_hidden_tray_icons_rise_in_a_small_tab_and_sink_back() {
    let code = crate::common::source::code(include_str!("../bar.rs"));
    let tab = &code[code.find("fn hidden_tray_tab").unwrap()..];
    assert!(tab[..tab.find("\n    }\n").unwrap()].contains("icons_tab("), "the three dots open a small tab, not a card");
    let icons = &code[code.find("fn icons_tab").unwrap()..];
    assert!(icons[..icons.find("\n}\n").unwrap()].contains("tab_rising("));
    assert!(code.contains("self.bar.menu || self.bar.own_out()") && BarState { tray: true, ..BarState::default() }.own_out(), "the tray's tab sinks back as it closes");
    assert!(code.contains("Over::Tools | Over::Favourites | Over::Tray | Over::Beside"), "and rises as it opens");
}

#[test]
fn hide_or_add_on_a_tray_icon_redraws_the_bars_at_once() {
    let code = crate::common::source::code(include_str!("../../chosen.rs"));
    let part = &code[code.find("fn menu_part").unwrap()..];
    assert_eq!(part[..part.find("\n}\n").unwrap()].matches("f.ctx.bar_faces_if(|_| true)").count(), 2);
}

#[test]
fn the_menus_height_never_jumps_it_glides_to_each_new_value() {
    let code = crate::common::source::code(include_str!("../bar.rs"));
    let sets: Vec<&str> = code.match_indices("bar.height = ").map(|(at, _)| code[at..].lines().next().unwrap_or_default()).collect();
    assert_eq!(sets.len(), 1, "the height is only ever set by the glide: {sets:?}");
    assert!(sets[0].contains("rule::glided(from, to, k)"), "the height moves a step of the glide at a time");
    let menu = &code[code.find("pub(in crate::ring) fn animate_menu").unwrap()..];
    assert!(menu[..menu.find("\n    }\n").unwrap()].contains("self.glide_height(self.menu_geo().height)"), "the menu's height glides");
    let glide = &code[code.find("fn glide_height(").unwrap()..];
    let glide = &glide[..glide.find("\n    }\n").unwrap()];
    assert!(glide.contains("motion::slide("), "a new height glides over the style sheet's one motion time and easing");
}

#[test]
fn a_kept_letter_makes_the_menu_as_slim_as_its_apps_and_glides_there() {
    let code = crate::common::source::code(include_str!("../bar.rs"));
    let geo = &code[code.find("fn menu_geo").unwrap()..];
    let geo = &geo[..geo.find("\n    }\n").unwrap()];
    assert!(geo.contains("self.bar.letter_kept.is_some()") && geo.contains("self.grid_items().len()"), "a kept letter counts only the apps shown");
    assert!(!geo.contains("letter_over"), "a letter only pointed at never changes the height");
    let line = &code[code.find("fn letter_line").unwrap()..];
    let line = &line[..line.find("\n    }\n").unwrap()];
    assert_eq!(line.matches("f.bar.letter_kept) = (").count(), 2, "keeping and clearing are the two places the kept letter changes");
    assert_eq!(line.matches("f.animate_menu()").count(), 2, "and each glides the height");
}

#[test]
fn the_bars_clock_never_fades_and_is_drawn_from_the_one_clock_the_ring_keeps() {
    let code = crate::common::source::code(include_str!("../bar.rs"));
    let clock = &code[code.find("fn clock_node").unwrap()..];
    let clock = &clock[..clock.find("\n}\n").unwrap()];
    for fading in ["alpha", "opacity", "fade", "bar.ctl", "bar.ltr", "tween("] {
        assert!(!clock.contains(fading), "the clock is drawn whole, never faded: {fading}");
    }
    let node = &code[code.find("fn bar_clock").unwrap()..];
    assert!(node[..node.find("\n    }\n").unwrap()].contains("self.clock.clone()"), "the clock is the one the ring keeps in Settings' format");
}

#[test]
fn a_click_on_the_letter_line_reaches_it_and_nothing_makes_it_a_button_that_swallows_the_click() {
    let line = |pressable: bool| {
        let d = drawing((100.0, 30.0), "Letters", |_, _| {}).width(Length::Fixed(100.0)).height(Length::Fixed(30.0));
        (if pressable { d.pressable(T::Idle) } else { d }).on_hover()
            .on_pointer(|p| match p { Pointer::Down(x, _) => T::At(x as i32, 0), Pointer::Up(x, _) => T::At(x as i32, 1), _ => T::Idle })
    };
    let (x, y) = (15.0, 15.0);
    let click = [Input::PointerIn { x, y }, Input::Press { button: Button::Left, x, y }, Input::Release { button: Button::Left, x, y }];
    assert_eq!(sent(line(false), &click, false).0, [T::At(15, 0), T::At(15, 1)], "the line hears the press and the letting go");
    assert!(sent(line(true), &click, false).0.is_empty(), "a pressable drawing never hears them, so a click kept no letter");
    let code = include_str!("../bar.rs");
    let body = &code[code.find("fn letter_line(&self").unwrap()..];
    let body = &body[..body.find("\n    }\n").unwrap()];
    assert!(!body.contains(".pressable("), "the letter line is pressable again, and a click on a letter does nothing");
    assert!(body.contains("if f.bar.letter_kept.is_none() { f.bar.letter_over = c }"), "passing over the letters after a click changes the apps shown");
}

#[test]
fn the_power_choices_rise_in_one_line_over_the_power_button_and_go_as_the_other_tabs_do() {
    let code = crate::common::source::code(include_str!("../bar.rs"));
    let part = |name: &str| {
        let from = &code[code.find(name).unwrap_or_else(|| panic!("{name}"))..];
        from[..from.find("\n    }\n").unwrap()].to_string()
    };
    assert!(part("fn bar_end").contains("over_here(Over::Power)"), "the button marks its own place");
    assert!(code[code.find("fn over_here(").unwrap()..].contains("f.ctx.tell(Do::Over(over.clone(), at[0], at[2]))"));
    assert!(!code.contains("\"--power\""), "the bar never asks for the ring's power page");
    let card = part("fn popup_card");
    assert!(card.contains("if self.power {\n            return Some(power_tab("), "a tab");
    assert!(!card.contains("power_cover") && !card.contains("disc("), "not the ring's disc");
    assert!(part("fn slides").contains("self.beside.is_some() || self.power"), "it sinks back with the bar");
    let over = part("fn power_over_bar");
    assert!(over.contains("self.bar.menu = false;") && over.contains("self.rise();"), "in the menu's place, so card_away and the shade put it away");
    assert!(part("fn card_away").contains("if self.bar.popup && !self.bar.menu {\n            self.close();"));
    assert!(part("fn over_page").contains("Over::Power => self.power,"), "a second press on the button puts it away");
    let power = crate::common::source::code(include_str!("../power.rs"));
    assert!(power.contains("if self.bar.popup {\n                self.power_over_bar();"), "the power key and a spoken command get the same tab");
    assert!(power.contains("if self.bar.popup {\n                    return self.close();"), "Escape sinks it");
    let ring = crate::common::source::code(include_str!("../../mod.rs"));
    assert!(ring.contains("if asked.has(\"power\") {\n            r.show_power_choice();"), "the power key does not bring the menu up under it");
}

#[test]
fn the_power_tab_holds_every_choice_in_the_rings_order() {
    let size = style::bar_button();
    let names = |hibernate, armed| {
        let (heard, _) = told(power_tab(hibernate, armed, (0.0, size), 1.0, false), 1000, 0);
        heard.into_iter().filter(|(r, _)| *r == accesskit::Role::Button).map(|(_, n)| n).collect::<Vec<_>>()
    };
    let six = [t!("ring-power-lock"), t!("ring-power-screensaver"), t!("ring-power-suspend"), t!("ring-power-log-out"), t!("ring-power-restart"), t!("ring-power-shut-down")];
    assert_eq!(names(false, None), six);
    let seven = names(true, None);
    assert_eq!(seven.len(), 7);
    assert_eq!(seven[3], t!("ring-power-hibernate"));
    let armed = names(false, Some("PowerOff"));
    assert_eq!(armed[5], crate::common::ui::click_again(t!("ring-power-shut-down")), "the armed choice asks for its second press");
    assert_eq!(armed[..5], six[..5]);
}

#[test]
fn only_the_bell_carries_a_count_and_the_clipboard_is_not_counted() {
    assert_eq!(super::status_count("notes", 3), 3);
    assert_eq!(super::status_count("clipboard", 3), 0);
    assert!(super::rule::badge_words(super::status_count("clipboard", 9)).is_none(), "the clipboard's button has a mark");
    let code = crate::common::source::code(include_str!("../bar.rs"));
    assert!(!code.contains("clipboard::list()"), "the bar still reads the clipboard to count it");
}

#[test]
fn the_bars_menu_row_is_the_rings_own_row_of_buttons() {
    let code = crate::common::source::code(include_str!("../bar.rs"));
    assert!(code.contains("left_column(&self.bar, || self.tray.buttons_for_bar(core()), line)"), "the bar asks the ring's tray for the row");
    for own in ["mic::switch", "bluetooth-active-symbolic", "network-wireless-symbolic", "switch_bluetooth", "switch_wifi", "read_radios"] {
        assert!(!code.contains(own), "the bar builds no {own} of its own");
    }
    let tray = crate::common::source::code(include_str!("../../tray.rs"));
    let buttons = &tray[tray.find("fn row(").unwrap()..];
    for part in ["Part::Sound", "Part::Microphone", "Part::Bluetooth", "Part::Network", "Part::Brightness", "Part::KeepAwake"] {
        assert!(buttons[..buttons.find("\n    }\n").unwrap()].contains(part), "{part} is in the row both share");
    }
}

#[test]
fn the_status_buttons_wrap_into_rows_that_fit_the_left_column() {
    let (side, b, gap) = (super::size(S::Side), core(), style::bar_gap());
    let per_row = rule::columns(side, b, gap);
    assert!(per_row >= 1 && per_row as f32 * b + (per_row as f32 - 1.0) * gap <= side.max(b), "a row fits across the column");
    assert!(per_row >= 1, "the six buttons of a full row wrap into {} rows", picture_status().len().div_ceil(per_row));
}

#[test]
fn a_bare_trindle_ring_opens_the_bars_menu_at_all_apps() {
    let body = |code: &str, from: &str| {
        let rest = &code[code.find(from).unwrap_or_else(|| panic!("{from}"))..];
        rest[..rest.find("\n    }\n").expect("the end of it")].to_string()
    };
    let asked = body(crate::common::source::code(include_str!("../../mod.rs")), "fn command_for_ring(");
    assert!(asked.trim_end().ends_with("r.open_fresh();\n        }"), "a bare call does not end by opening the ring or bar");
    let panel = crate::common::source::code(include_str!("../panel.rs"));
    assert!(body(panel, "pub fn open_fresh(").contains("self.open_as(self.popup_only.get(), true)"), "the bar is not opened at its menu");
    assert!(body(panel, "fn open_as(").contains("f.popup_opened(menu)"), "the menu is not opened as asked");
    let opened = body(crate::common::source::code(include_str!("../bar.rs")), "fn popup_opened(");
    let menu = &opened[opened.find("if menu {").expect("the menu's own part")..];
    assert!(menu[..menu.find("\n        }").unwrap()].contains("self.level = ALL;"), "the menu does not open at All apps");
}

fn bar_fn(name: &str) -> String {
    let code = crate::common::source::code(include_str!("../bar.rs"));
    let part = &code[code.find(name).unwrap_or_else(|| panic!("{name} is in the bar's code"))..];
    part[..part.find("\n    }\n").unwrap_or(part.len())].to_string()
}

#[test]
fn resting_the_pointer_on_a_button_opens_nothing_and_a_click_opens_it() {
    let mut ui = Ui::new(row(vec![pressed_drawing()]).gap(0.0), Theme::new(false, ""));
    let mut pix = tiny_skia::Pixmap::new(200, 60).unwrap();
    ui.paint(&mut pix.as_mut(), 1.0);
    let start = crate::common::test_clock::origin();
    let mut sent_now = Vec::new();
    for (ms, input) in [(0, Input::PointerIn { x: 15.0, y: 15.0 }), (300, Input::PointerMove { x: 15.0, y: 15.0 }), (400, Input::PointerMove { x: 16.0, y: 15.0 }), (5_000, Input::PointerMove { x: 16.0, y: 16.0 })] {
        sent_now.extend(ui.input(&input, start + std::time::Duration::from_millis(ms)).messages);
    }
    sent_now.retain(|m| *m != T::Idle);
    assert!(sent_now.is_empty(), "resting five seconds opens nothing: {sent_now:?}");
    let at = start + std::time::Duration::from_millis(5_010);
    let mut click = ui.input(&Input::Press { button: Button::Left, x: 16.0, y: 16.0 }, at).messages;
    click.extend(ui.input(&Input::Release { button: Button::Left, x: 16.0, y: 16.0 }, at).messages);
    click.retain(|m| *m != T::Idle);
    assert_eq!(click, [T::Press], "a click opens it");
    let keyed = sent(pressed_drawing(), &[key(Keysym::Tab, false), key(Keysym::space, false)], false).0;
    assert_eq!(keyed, [T::Press], "Space opens it with the keyboard");
}

#[test]
fn every_bar_pop_up_rises_or_fades_and_never_snaps() {
    let slides = bar_fn("fn slides(");
    for part in ["self.bar.menu", "self.bar.own_out()", "self.beside.is_some()", "self.power", "self.quick.is_open()"] {
        assert!(slides.contains(part), "{part} does not sink back with the bar");
    }
    for out in [BarState { tray: true, ..BarState::default() }, BarState { more: Some(0), ..BarState::default() }] {
        assert!(out.own_out(), "the tray's tab and the windows past the room sink back with the bar");
    }
    let card = bar_fn("fn popup_card(");
    assert_eq!(card.matches("self.bar.anchor, self.bar.slide)").count(), 3, "the status, windows and window pictures cards rise with the bar's motion, in their tabs");
    assert!(bar_fn("pub(in crate::ring) fn status_page(").contains("self.rise()"), "a status card comes in with the bar's motion");
}

#[test]
fn the_tools_list_holds_every_tool_hides_and_unhides_and_its_eye_is_off_at_each_opening() {
    let list = bar_fn("fn tools_list(");
    assert!(list.contains("rule::tools_listed(&self.tools_listed_now(), &hidden, self.bar.eye)"), "every tool there is, the hidden ones with the eye");
    assert!(list.contains("let press = if greyed { Msg::idle() }"), "a greyed row does not run its tool");
    assert!(list.contains("t!(\"ring-bar-hidden-said\")"), "a screen reader hears a hidden one is hidden");
    assert!(list.contains("rule::eye_shown(&hidden).then("), "the eye only while a tool is hidden");
    assert!(bar_fn("fn away_cards(").contains("(self.bar.eye, self.bar.tool_menu, self.bar.list_hover) = (false, None, None)"), "the eye is off each time the list opens");
    let menu = bar_fn("fn tool_menu_card(");
    assert!(menu.contains("t!(\"ring-bar-unhide\")") && menu.contains("t!(\"ring-bar-hide\")") && menu.contains("f.hide_tool(key, !hidden)"));
    let hide = bar_fn("fn hide_tool(");
    assert!(hide.contains("save_hidden(&hidden, crate::common::files::set_setting)"), "kept in the person's settings, as before (bar_tools_hidden)");
    assert!(bar_fn("fn use_listed_tool(").contains("self.close()"), "a click uses the tool and the list goes");
    assert!(bar_fn("fn animate_list(").contains("self.glide_height(to)"), "a row more or less glides the list's height");
    let code = crate::common::source::code(include_str!("../bar.rs"));
    for gone in ["Over::Minus", "Over::Hidden", "fn hidden_tab", "fn hideable", "fn tools_strip", "ring-bar-tools-hidden"] {
        assert!(!code.contains(gone), "{gone} is still in the bar's code: removed, not hidden");
    }
}

#[test]
fn a_list_row_is_the_style_sheets_height_and_shows_its_name_and_marks() {
    let node = list_row(0, ListIcon::Symbolic("preferences-system-symbolic".into()), "Settings".into(), RowLook { kept: true, open: true, ..RowLook::default() },
                        Msg::idle(), |_| Msg::idle(), None);
    let node = column(vec![node]).width(Length::Fixed(240.0));
    let tall = super::size(S::ListRow);
    let mut pix = tiny_skia::Pixmap::new(240, tall as u32).unwrap();
    Ui::new(node, Theme::new(false, "#2295f1")).paint(&mut pix.as_mut(), 1.0);
    let inked = |from: u32, to: u32| (from..to).flat_map(|x| (0..tall as u32).map(move |y| (x, y))).filter(|&(x, y)| pix.pixel(x, y).is_some_and(|p| p.alpha() > 0 && p.red() > 100)).count();
    assert!(inked(40, 120) > 20, "the name is written");
    assert!(inked(200, 240) > 4, "the marks are drawn at its end");
}

#[test]
fn the_bar_keeps_any_number_of_favourites_and_tools_and_lists_the_rest() {
    let favs: Vec<String> = (0..12).map(|i| format!("app{i}.desktop")).collect();
    let tools = ["settings", "store", "screenshot"];
    let mut seq = start_from("", &favs, &tools);
    for f in &favs {
        seq = start_kept(&seq, &format!("{FAV}{f}"), true);
    }
    seq = start_kept(&seq, "t:screenshot", true);
    assert_eq!(seq.iter().filter(|t| !is_button(t)).count(), 13, "no limit: every favourite and a tool kept");
    assert_eq!(seq[seq.len() - 2..], [FAVS_BUTTON.to_string(), TOOLS_BUTTON.to_string()], "kept after the last kept item, before the buttons");
    seq = start_kept(&seq, "f:app3.desktop", false);
    assert!(!seq.iter().any(|t| t == "f:app3.desktop") && seq.len() == 14, "taken off");
    assert_eq!(start_from(&seq.join(","), &favs[..5], &tools).iter().filter(|t| t.starts_with(FAV)).count(), 4, "one no longer a favourite is left out");
    let start = bar_fn("fn bar_start(");
    assert!(start.contains("if !self.favourites_listed().is_empty() {"), "with every favourite kept, the favourites button leaves the bar");
    assert!(start.contains("if !self.tools_listed_now().is_empty() || !self.hidden_tools().is_empty() {"), "and the tools button with every tool kept");
    let list = bar_fn("fn favourites_listed(");
    assert!(list.contains("!shown.iter().any(|t| t.strip_prefix(FAV) == Some(id.as_str()))"), "the list holds what is not on the bar: every favourite with none kept");
    let menu = crate::common::source::code(include_str!("../menu.rs"));
    let keep = &menu[menu.find("fn keep_button(").unwrap()..];
    assert!(!keep[..keep.find("\n    }\n").unwrap()].contains("off_because"), "Keep on bar is never greyed: no limit");
    assert!(bar_fn("fn tool_menu_card(").contains("start_kept(&f.bar_start_items(), &format!(\"{TOOL}{key}\"), !kept)"), "a tool is kept or taken off from its menu");
    let launch = crate::common::source::code(include_str!("../launch.rs"));
    assert!(launch.contains("self.keep_on_bar(id, false);"), "removing a favourite takes it off the bar");
}

#[test]
fn the_first_switch_keeps_folders_and_settings_and_the_bar_keeps_its_own_set_up() {
    let favs: Vec<String> = ["firefox.desktop", "trindle-folders.desktop", "trindle-settings.desktop", "org.gnome.Calculator.desktop"].iter().map(|s| s.to_string()).collect();
    let tools = ["settings", "store"];
    let first = start_from(START_FIRST, &favs, &tools);
    assert_eq!(first, ["f:trindle-folders.desktop", "f:trindle-settings.desktop", FAVS_BUTTON, TOOLS_BUTTON], "exactly Folders and Settings kept, every other favourite in the list");
    let no_settings_app: Vec<String> = favs.iter().filter(|f| !f.contains("settings")).cloned().collect();
    assert_eq!(start_from(START_FIRST, &no_settings_app, &tools), ["f:trindle-folders.desktop", "t:settings", FAVS_BUTTON, TOOLS_BUTTON], "Settings as the tool where it is no favourite");
    assert_eq!(crate::common::files::default_setting(START), START_FIRST, "nothing kept yet means the first set-up");
    let moved = start_moved(&start_kept(&first, "t:store", true), TOOLS_BUTTON, -4);
    assert_eq!(start_from(&moved.join(","), &favs, &tools), moved, "read back exactly");
    for (file, code) in [("ring_or_bar.rs", include_str!("../../../common/ring_or_bar.rs")), ("panel.rs", include_str!("../panel.rs")), ("mod.rs", include_str!("../../mod.rs"))] {
        assert!(!code.contains("bar_start") && !code.contains("START"), "{file} never touches the bar's set-up");
    }
}

#[test]
fn kept_items_that_do_not_fit_show_in_their_list_until_there_is_room() {
    let seq: Vec<String> = ["f:a", "f:b", "t:settings", FAVS_BUTTON, "f:c", TOOLS_BUTTON].iter().map(|s| s.to_string()).collect();
    let (step, least) = (32.0, 44.0);
    for (room, fit) in [(2000.0f32, 4usize), (44.0 + 3.0 * 32.0, 3), (44.0 + 32.0, 1), (40.0, 0)] {
        assert_eq!(items_fit(room, step, least).min(4), fit, "room {room}");
        let (shown, over) = start_shown(&seq, items_fit(room, step, least));
        assert_eq!(shown.iter().filter(|t| !is_button(t)).count() + over.len(), 4, "nothing lost at {room}");
        assert!(shown.contains(&FAVS_BUTTON.to_string()) && shown.contains(&TOOLS_BUTTON.to_string()), "the buttons always show");
        assert_eq!(over.len(), 4 - fit, "the rest are in their lists at {room}");
    }
    let middle = bar_fn("fn measure_middle(");
    assert!(middle.contains("let refit = items_fit(old, step, least) != items_fit(whole, step, least);"), "a change of room draws the bar again");
}

#[test]
fn the_list_buttons_and_kept_items_move_along_the_bar_and_list_rows_move_in_their_list() {
    let seq: Vec<String> = ["f:a", "f:b", FAVS_BUTTON, TOOLS_BUTTON].iter().map(|s| s.to_string()).collect();
    assert_eq!(start_moved(&seq, TOOLS_BUTTON, -3), [TOOLS_BUTTON, "f:a", "f:b", FAVS_BUTTON], "the tools button next to All apps");
    assert_eq!(start_moved(&seq, "f:a", 9), ["f:b", FAVS_BUTTON, TOOLS_BUTTON, "f:a"], "kept within the start");
    let opener = bar_fn("fn opener(");
    assert!(opener.contains("Opener::Favourites => Some(FAVS_BUTTON.to_string())") && opener.contains("f.bar.fav_drag = Some((t.clone(), x, 0.0, false))"), "the list buttons drag as kept icons do");
    assert!(opener.contains("_ => kt.clone().and_then(|t| start_key(input, t)),"), "and move by Ctrl and an arrow");
    assert!(bar_fn("fn end_favourite_drag(").contains("self.save_start(&start_moved(&seq, &id, target - at));"), "a drop is kept in the bar's own setting");
    for maker in ["fn bar_favourite(", "fn bar_tool("] {
        assert!(bar_fn(maker).contains("with_start_keys(node, press"), "{maker}: Ctrl and an arrow moves it");
    }
    assert_eq!(tools_ordered(&["a", "b", "c", "d"], "c,a,zz,c"), ["c", "a", "b", "d"], "the tools' own order, the rest after");
    let row = &crate::common::source::code(include_str!("../bar.rs"));
    let row = &row[row.find("fn list_row(").unwrap()..];
    assert!(row.contains("Pointer::Down(_, y)") && row.contains("f.drag_row(y)") && row.contains("mods.ctrl && matches!(*sym, Keysym::Up | Keysym::Down)"), "rows drag, or move by Ctrl and Up or Down");
    let moved = bar_fn("fn move_list_row(");
    assert!(moved.contains("crate::ring::store::move_favourite(&mut self.favourites, id, target)") && moved.contains("set_setting(TOOLS_ORDER"), "kept: the favourites' own order, the tools' order");
    assert!(bar_fn("fn glide_rows(").contains("motion::slide("), "rows slide aside, never jump");
}

#[test]
fn moving_from_one_pop_up_to_another_sinks_the_first_as_the_next_rises() {
    let away = bar_fn("fn away_cards(");
    assert!(away.find("self.hand_over()").unwrap() < away.find("self.stop_fall()").unwrap(), "the one out is kept before anything is cleared");
    assert!(bar_fn("pub(super) fn power_over_bar(").contains("self.hand_over()"), "the power key's tab too");
    let hand = bar_fn("fn hand_over(");
    assert!(hand.contains("self.out_now()") && hand.contains("motion::slide(") && hand.contains("l.sunk = k;"), "it sinks over the one motion time, as the menu's fall does");
    assert!(hand.contains("f.bar.leaving = None"), "and is gone once down");
    let view = bar_fn("pub(super) fn popup_view(");
    assert!(view.contains("self.bar.leaving.clone().map(|l| leaving_node(l, (w, h), true))"), "it is drawn under the new one");
    let code = crate::common::source::code(include_str!("../bar.rs"));
    let node = &code[code.find("fn leaving_node(").unwrap()..];
    let node = &node[..node.find("\n}\n").unwrap()];
    assert!(node.contains("rule::sunk_by(") && node.contains("opacity: 1.0 - l.sunk") && node.contains(".passes()"), "lower and fainter as it goes, never in the pointer's way");
}

#[test]
fn escape_on_a_bar_pop_up_puts_the_keyboard_back_on_its_button() {
    let escape = bar_fn("pub(in crate::ring) fn escape_to_button(");
    assert!(escape.contains("let Some(from) = self.showing_opener()") && escape.contains("self.ctx.tell(Do::BarKeysTo(from))"), "the button that opened it");
    assert!(escape.contains("self.bar.tool_menu.take().is_some()"), "a tool's one-line menu goes first");
    let power = crate::common::source::code(include_str!("../power.rs"));
    let esc = &power[power.find("pub(super) fn escape(").unwrap()..];
    assert!(esc[..200].contains("if self.escape_to_button() {"), "Escape asks the bar first");
    let opener = bar_fn("fn opener(");
    assert!(opener.contains("self.bar.keys_to.unwrap_or(Opener::Menu) == which { node.grab(self.bar.grab) }"), "the strip's keyboard lands on that button, or All apps");
    let ring = crate::common::source::code(include_str!("../../mod.rs"));
    assert!(ring.contains("Do::BarKeysTo(on) => self.bar_keys_to(on)") && ring.contains("s.keyboard_on(true, Some(on))"));
}

#[test]
fn the_favourites_button_has_its_own_star_and_list_icon() {
    assert_eq!(crate::common::icons::FAVOURITES_ICON, "trindle-favourites-list-symbolic");
}

fn list_laid(n: usize, eye: bool, scale: f32) -> Vec<(String, Rect)> {
    let rows: Vec<Node<Msg>> = (0..n).map(|i| list_row(i, ListIcon::Symbolic("x".into()), format!("Row {i}"), RowLook::default(), Msg::idle(), |_| Msg::idle(), None).key(format!("row{i}"))).collect();
    let head = eye.then(|| button(rule::UNHIDE_ICON, "Show hidden").size(style::bar_button()).key("eye"));
    let (body, height) = (240.0, list_height(n, eye, 4000.0));
    let node = layers(vec![tab_rising(list_inner(head, rows, body), Some(height), (0.0, 26.0), 1.0)]).width(Length::Fixed(400.0)).height(Length::Fixed(height));
    let mut ui = Ui::new(node, Theme::new(false, ""));
    ui.places_at_scale(((400.0 * scale).ceil() as u32, (height * scale).ceil() as u32), scale)
}

#[test]
fn a_list_grows_to_fit_up_to_the_most_rows_and_only_past_them_scrolls() {
    let most = super::size(S::ListRowsMost).round() as usize;
    for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
        for (n, eye) in [(1, false), (11, false), (most, false), (10, true), (most, true)] {
            let laid = list_laid(n, eye, scale);
            assert!(!laid.iter().any(|(id, _)| id == "bar:list"), "{n} rows at {scale}: no scroll at all");
            let bottom = laid.iter().filter(|(id, _)| id.starts_with("row")).map(|(_, r)| r.y + r.h).fold(0.0, f32::max);
            let room = laid.iter().map(|(_, r)| r.y + r.h).fold(0.0, f32::max);
            assert!(bottom <= room + 0.01 && bottom > 0.0, "{n} rows at {scale}: the last row ends at {bottom}, the list at {room}");
        }
        let laid = list_laid(most + 1, false, scale);
        assert!(laid.iter().any(|(id, _)| id == "bar:list"), "{} rows at {scale}: past the most it scrolls", most + 1);
    }
}

#[test]
fn the_eye_stands_the_bars_gap_above_the_first_row() {
    for scale in [1.0, 1.25, 2.0] {
        let laid = list_laid(5, true, scale);
        let place = |key: &str| laid.iter().find(|(id, _)| id == key).map(|(_, r)| *r).unwrap_or_else(|| panic!("{key}"));
        let (eye, first) = (place("eye"), place("row0"));
        assert!(first.y - (eye.y + eye.h) >= (style::bar_gap() * scale).floor(), "at {scale} the eye touches the first row: {eye:?} {first:?}");
    }
}

#[test]
fn every_favourites_whole_name_fits_its_row_at_the_lists_width() {
    let names = ["Terminal", "Calculator", "Settings", "Obsidian", "LibreOffice Writer", "Document Viewer", "Wwwwwwwwwww"];
    let width = list_width(&names, MARKS_MOST);
    assert!(width < super::size(S::ListWidth), "these names are within the most");
    let fonts = crate::toolkit::text::Fonts::new();
    let k = crate::toolkit::theme::sheet();
    for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
        let style = Style { weight: k.text.1, ..Style::new(k.text.0 * scale) };
        let room = (((width - 2.0 * style::bar_strip_pad()) - row_beside_name(MARKS_MOST)) * scale).max(0.0);
        for name in names {
            let l = fonts.layout(name, &style, None);
            assert!(l.width <= room, "{name} at {scale}: {} wide in {room}", l.width);
        }
    }
}

#[test]
fn every_pop_up_is_centred_on_its_button_and_slides_only_to_stay_on_the_screen() {
    let across = 1280.0;
    let button = style::bar_button();
    let wide = 200.0;
    let block = |w: f32| drawing((w, 50.0), "", |_, _| {}).width(Length::Fixed(w)).height(Length::Fixed(50.0)).key("in");
    for x in [0.0, 640.0, across - button] {
        let edge = super::size(S::Edge);
        let want_card = (x + button / 2.0 - wide / 2.0).clamp(edge, across - wide - edge);
        let kinds: Vec<(&str, Node<Msg>, f32)> = vec![
            ("tab", tab_rising(block(wide - 2.0 * popup_tab_radius()), None, (x, button), 1.0),
             tab_place(x, button, wide - 2.0 * popup_tab_radius(), popup_tab_radius(), across).0 + popup_tab_radius()),
            ("card", over_button(block(wide), (x, button)), want_card),
        ];
        for (kind, node, want) in kinds {
            let mut ui = Ui::new(layers(vec![node]).width(Length::Fixed(across)).height(Length::Fixed(200.0)), Theme::new(false, ""));
            let laid = ui.places_at((across as u32, 200));
            let r = laid.iter().find(|(id, _)| id == "in").map(|(_, r)| *r).unwrap();
            let left = r.x;
            assert!((left - want).abs() < 0.6, "{kind} over a button at {x}: at {left}, not {want}");
        }
    }
    assert_eq!(rule::button_place(500.0, 10.0, 26.0), (490.0, 26.0), "the button's place from the pointer and where it is in the button");
    let opener = bar_fn("fn opener(");
    assert!(opener.contains("Pointer::Down(x, _) => {\n                    let dt = dt.clone();\n                    msg(move |f| {\n                        f.opener_pressed(x);"), "a press notes the button's own place, as the toolkit does for its buttons");
    assert!(bar_fn("pub(in crate::ring) fn status_page(").contains("self.bar.anchor = last_press();"), "a status card stands over its button");
    assert!(bar_fn("fn popup_card(").contains("return Some(tab_rising(page, None, self.bar.anchor, self.bar.slide));"));
}

#[test]
fn a_lists_right_click_menu_goes_once_the_pointer_has_left_its_row_and_the_menu() {
    assert!(rule::within([10.0, 10.0, 20.0, 20.0], (15.0, 29.0)) && !rule::within([10.0, 10.0, 20.0, 20.0], (30.0, 15.0)));
    let heard = bar_fn("pub(in crate::ring) fn pointer_heard(");
    assert!(heard.contains("self.list_menu_leave((*x, *y));"));
    let leave = bar_fn("fn list_menu_leave(");
    assert!(leave.contains("size(S::Leave)") && leave.contains("super::app::menu_place()") && leave.contains("f.bar.tool_menu = None;") && leave.contains("f.close_menu();"),
            "after the leave time, off the row and off the menu, the tool's and the app's menu both go");
}

#[test]
fn hide_and_unhide_are_the_same_eye_icons_in_the_tools_list_and_the_trays_menus() {
    assert_eq!((rule::HIDE_ICON, rule::UNHIDE_ICON), ("view-conceal-symbolic", "view-reveal-symbolic"));
    let menu = bar_fn("fn tool_menu_card(");
    assert!(menu.contains("(rule::UNHIDE_ICON, t!(\"ring-bar-unhide\"))") && menu.contains("(rule::HIDE_ICON, t!(\"ring-bar-hide\"))"));
    let chosen = crate::common::source::code(include_str!("../../chosen.rs"));
    assert!(chosen.contains("choice_line(crate::ring::bar::HIDE_ICON, t!(\"ring-bar-hide\")") && chosen.contains("choice_line(crate::ring::bar::UNHIDE_ICON, t!(\"ring-bar-add\")"));
    assert!(bar_fn("fn tools_list(").contains("(rule::HIDE_ICON, t!(\"ring-bar-eye-off\"))"), "the list's eye is the same pair");
}

#[test]
fn every_pop_up_flows_out_of_the_bar_in_one_piece_with_feet_only_on_the_screen_side() {
    let r = popup_tab_radius();
    assert_eq!(r, style::bar_tab_radius(), "the menu's own tab: one shape for every pop-up");
    assert_eq!(tab_place(600.0, 26.0, 200.0, r, 1280.0), (613.0 - 100.0 - r, true, true), "centred, both feet");
    let (at, left, right) = tab_place(0.0, 26.0, 200.0, r, 1280.0);
    assert!(at + r == 0.0 && !left && right, "at the left edge, where centred it cannot fit: flush, by the least, the foot on the screen side only");
    let (at, left, right) = tab_place(1254.0, 26.0, 200.0, r, 1280.0);
    assert!(at + r + 200.0 == 1280.0 && left && !right, "at the right edge: flush, the left foot only");
    let (at, left, right) = tab_place(102.0, 26.0, 207.0, r, 1280.0);
    assert!((at + r - (115.0 - 103.5)).abs() < 0.01 && !left && right, "centred over the button: {at}");
    let (at, left, _) = tab_place(130.0, 26.0, 207.0, r, 1280.0);
    assert!((at + r - (143.0 - 103.5)).abs() < 0.01 && left, "centred with both feet where there is room for them");
    let theme = Theme::new(false, "#2295f1");
    let panel = theme.panel.to_skia().to_color_u8();
    let (w, h) = (120u32, 60u32);
    for feet in [(true, true), (false, true)] {
        let f: Feet = Rc::new(Cell::new(feet));
        let node = folder_tab(space().width(Length::Fixed(w as f32 - 2.0 * r)).height(Length::Fixed(h as f32)), r, None, f);
        let mut pix = tiny_skia::Pixmap::new(w, h).unwrap();
        Ui::new(layers(vec![node]).width(Length::Fixed(w as f32)).height(Length::Fixed(h as f32)), theme.clone()).paint(&mut pix.as_mut(), 1.0);
        let px = |x: u32, y: u32| pix.pixel(x, y).unwrap();
        for x in (r as u32 + 1)..(w - r as u32 - 1) {
            let p = px(x, h - 1);
            assert!((p.red(), p.green(), p.blue()) == (panel.red(), panel.green(), panel.blue()) && p.alpha() == 255, "{feet:?}: a line at the foot at {x}: {p:?}");
        }
        let outside = px(r as u32 / 2, h - 1);
        let near = |a: u8, b: u8| a.abs_diff(b) <= 6;
        assert_eq!(near(outside.red(), panel.red()) && near(outside.green(), panel.green()) && near(outside.blue(), panel.blue()), feet.0, "{feet:?}: the left foot {}", if feet.0 { "is drawn" } else { "is not" });
    }
    for part in ["fn icons_tab(", "fn list_tab("] {
        assert!(bar_fn(part).contains("tab_rising("), "{part} rises in the tab");
    }
    let card = bar_fn("fn popup_card(");
    assert!(card.contains("return Some(tab_rising(page, None, self.bar.anchor, self.bar.slide));") && card.contains("return Some(tab_rising(self.windows_card(from), None"), "status cards and the windows card too");
}

#[test]
fn every_tool_row_and_tool_button_has_an_icon_even_one_the_set_lacks() {
    let ink = |icon: String| {
        let row = list_row(0, ListIcon::Symbolic(icon), "Tool".into(), RowLook::default(), Msg::idle(), |_| Msg::idle(), None);
        let node = column(vec![row]).width(Length::Fixed(240.0));
        let tall = super::size(S::ListRow) as u32;
        let mut pix = tiny_skia::Pixmap::new(240, tall).unwrap();
        Ui::new(node, Theme::new(false, "#2295f1")).paint(&mut pix.as_mut(), 1.0);
        let icon_end = (2.0 * style::bar_gap() + super::size(S::AppIcon)) as u32;
        (0..icon_end).flat_map(|x| (0..tall).map(move |y| (x, y))).filter(|&(x, y)| pix.pixel(x, y).is_some_and(|p| p.alpha() > 0 && p.red() > 100)).count()
    };
    for key in TOOL_KEYS {
        let (icon, _) = Face::tool_spec(key).unwrap();
        assert!(ink(icon.to_string()) > 10, "{key}'s row ({icon}) has no icon");
    }
    assert!(ink("no-such-icon-anywhere-symbolic".into()) > 10, "an icon the set lacks is drawn as the general program icon");
    assert!(bar_fn("fn bar_tool(").contains("Face::tool_spec(key)") && bar_fn("fn tools_list(").contains("Face::tool_spec(key)"), "the row and the bar's button take their icon from the one place");
}

fn drawn_centre(pix: &tiny_skia::Pixmap, panel: tiny_skia::ColorU8, near: u32) -> f32 {
    let same = |x: u32, y: u32| pix.pixel(x, y).is_some_and(|p| p.red().abs_diff(panel.red()) <= 2 && p.green().abs_diff(panel.green()) <= 2 && p.blue().abs_diff(panel.blue()) <= 2);
    let top = (0..pix.height()).find(|&y| same(near, y)).unwrap_or_else(|| panic!("no tab over column {near}"));
    let y = top + 3;
    let a = (0..pix.width()).find(|&x| same(x, y)).unwrap_or(near);
    let b = (0..pix.width()).rev().find(|&x| same(x, y)).unwrap_or(near);
    (a + b + 1) as f32 / 2.0
}

#[test]
fn every_pop_up_is_drawn_centred_over_the_drawn_button() {
    let (across, scale) = (1280.0f32, 1.25f32);
    let size = style::bar_button();
    let theme = Theme::new(false, "#2295f1");
    let panel = theme.panel.to_skia().to_color_u8();
    let strip = || {
        let mut items: Vec<Node<Msg>> = (0..9).map(|k| drawing((size, size), "", |pm, pen| paint_icon_button(pm, pen, "view-app-grid-symbolic", false)).key(format!("b{k}"))).collect();
        items.insert(5, divider());
        items.push(space().width(Length::Fill));
        items.push(drawing((size, size), "", |pm, pen| paint_icon_button(pm, pen, "edit-paste-symbolic", false)).key("clip"));
        items.push(clock_node("10:42".into(), "Fri 4 Dec".into()));
        bar_region(items, style::bar_gap()).width(Length::Fixed(across)).height(Length::Fixed(strip_height() as f32))
    };
    let strip_h = strip_height() as f32;
    let mut probe = Ui::new(strip(), theme.clone());
    let places = probe.places_at_scale(((across * scale) as u32, (strip_h * scale) as u32), scale);
    let at = |key: &str| places.iter().find(|(id, _)| id == key).map(|(_, r)| *r).unwrap_or_else(|| panic!("{key}"));
    let favs = ["Apps", "Drives", "Activity", "LibreOffice Writer", "Calculator"];
    let rows = |n: usize| -> Vec<Node<Msg>> { (0..n).map(|i| list_row(i, ListIcon::Symbolic("x".into()), favs[i % favs.len()].into(), RowLook::default(), Msg::idle(), |_| Msg::idle(), None)).collect() };
    let room = 300.0;
    let card_page = || column(vec![label("Clipboard"), label("07700 900123")]).gap(10.0).padding(crate::toolkit::theme::sheet().card_padding).width(Length::Fixed(style::bar_card()));
    let eye = || Some(button(rule::UNHIDE_ICON, "Show hidden").size(size));
    for (kind, key) in [("favourites", "b3"), ("tools", "b7"), ("favourites", "b0"), ("status card", "b8")] {
        let b = at(key);
        let anchor = (b.x / scale, b.w / scale);
        let tab = match kind {
            "favourites" => tab_rising(list_inner(None, rows(5), list_width(&favs, MARKS_MOST)), Some(list_height(5, false, room)), anchor, 1.0),
            "tools" => tab_rising(list_inner(eye(), rows(4), list_width(&favs, 0)), Some(list_height(4, true, room)), anchor, 1.0),
            _ => tab_rising(card_page(), None, anchor, 1.0),
        };
        let page = column(vec![layers(vec![tab]).width(Length::Fixed(across)).height(Length::Fixed(room)), strip()]).gap(0.0).width(Length::Fixed(across));
        let mut pix = tiny_skia::Pixmap::new((across * scale) as u32, ((room + strip_h) * scale) as u32).unwrap();
        pix.fill(tiny_skia::Color::from_rgba8(36, 40, 46, 255));
        Ui::new(page, theme.clone()).paint(&mut pix.as_mut(), scale);
        let button_centre = b.x + b.w / 2.0;
        let tab_centre = drawn_centre(&pix, panel, button_centre as u32);
        if key == "b0" {
            assert!(tab_centre > button_centre, "{kind} at the edge slides right, never off the screen");
            continue;
        }
        assert!((tab_centre - button_centre).abs() <= 1.0, "{kind} over {key}: drawn centre {tab_centre}, button's {button_centre}");
    }
    let open = BarState { ctl: 1.0, ..BarState::default() };
    let (menu, mh) = picture_menu(across, &open, &PICTURE_APPS, "");
    let inset = style::bar_tab_inset() - style::bar_tab_radius();
    let page = column(vec![layers(vec![placed(menu, move |_, (_, ah)| (inset, ah - mh))]).width(Length::Fixed(across)).height(Length::Fixed(mh)), strip()]).gap(0.0).width(Length::Fixed(across));
    let mut pix = tiny_skia::Pixmap::new((across * scale) as u32, ((mh + strip_h) * scale) as u32).unwrap();
    pix.fill(tiny_skia::Color::from_rgba8(36, 40, 46, 255));
    Ui::new(page, theme.clone()).paint(&mut pix.as_mut(), scale);
    let centre = drawn_centre(&pix, panel, (across * scale / 2.0) as u32);
    assert!((centre - across * scale / 2.0).abs() <= 1.0, "All apps drawn centre {centre}");
}

fn kept_pixels(look: KeptLook) -> tiny_skia::Pixmap {
    let node = kept_face("Brave".into(), vec!["text-x-generic".into()], 40.0, look);
    let mut pix = tiny_skia::Pixmap::new(40, 40).unwrap();
    Ui::new(node, Theme::new(false, "#2295f1")).paint(&mut pix.as_mut(), 1.0);
    pix
}

fn corner(pix: &tiny_skia::Pixmap) -> Vec<tiny_skia::PremultipliedColorU8> {
    let dot = crate::toolkit::theme::sheet().ring_windows_dot as u32;
    (0..dot).flat_map(|y| (40 - dot..40).map(move |x| (x, y))).filter_map(|(x, y)| pix.pixel(x, y)).collect()
}

#[test]
fn a_kept_icon_shows_its_app_is_open_in_front_or_asking_to_be_seen() {
    let closed = corner(&kept_pixels(KeptLook::default()));
    let open = corner(&kept_pixels(KeptLook { open: true, ..KeptLook::default() }));
    let dot: Vec<_> = open.iter().zip(&closed).filter(|(a, b)| a != b).map(|(a, _)| *a).collect();
    assert!(dot.len() > 4, "the dot shows while the app has a window");
    assert!(dot.iter().all(|p| p.blue() < 200 || p.red() > 80), "the open dot is the quiet grey: {dot:?}");
    let asking = KeptLook { open: true, state: WindowState { attention: true, ..WindowState::default() }, ..KeptLook::default() };
    assert!(corner(&kept_pixels(asking)).iter().any(|p| p.blue() > 200 && p.red() < 80), "the dot is in the highlight");
    let behind = kept_pixels(KeptLook { open: true, ..KeptLook::default() });
    let front = kept_pixels(KeptLook { open: true, state: WindowState { front: true, ..WindowState::default() }, ..KeptLook::default() });
    assert_ne!(behind.pixel(2, 20), front.pixel(2, 20), "the app in front has the window in front's backing");
}

#[test]
fn the_middle_leaves_out_the_windows_a_kept_icon_carries_and_its_card_too() {
    let own = bar_fn("fn own_windows(");
    assert!(own.contains("rule::kept_carries(&all, &kept, &w.app_id)") && !own.contains("title"), "matched by app id only");
    assert!(bar_fn("fn middle(").contains("self.own_windows(ws)"), "the middle's buttons");
    assert!(bar_fn("pub(in crate::ring) fn window_row(").contains("self.middle(&ws)"), "the window buttons");
    assert!(bar_fn("fn windows_card(").contains("self.middle(&ws)"), "the card of windows past the room");
    assert!(bar_fn("fn kept_shown(").contains("self.start_now().0"), "only kept icons that are drawn carry windows");
}

#[test]
fn a_glide_left_over_from_a_drag_never_moves_an_item_again() {
    for (glide, stop, turn) in [("fn glide_favourites(", "fn stop_favourite_glide(", "f.bar.fav_turn != turn"), ("fn glide_rows(", "fn stop_row_glide(", "f.bar.row_turn == turn")] {
        let body = bar_fn(glide);
        assert!(body.contains(turn), "{glide} drops a frame of an older glide");
        assert!(bar_fn(stop).contains("t.stop()"), "{stop} stops the glide under way");
    }
    assert!(bar_fn("fn end_favourite_drag(").contains("self.stop_favourite_glide();"), "letting go stops the drag's glide");
    assert!(bar_fn("fn end_row_drag(").contains("self.stop_row_glide();"), "letting go of a row stops its glide");
    assert!(bar_fn("fn start_item(").contains("rule::drag_shift("), "the start is drawn by the one rule");
    let code = crate::common::source::code(include_str!("../bar.rs"));
    assert!(!code.contains("row_shift.get(&token)"), "every list row is drawn by the one rule");
}

fn kept_strip(across: f32) -> Node<Msg> {
    let size = style::bar_button();
    let tool = |icon: &'static str, tip: &'static str| drawing((size, size), tip, move |pm, pen| paint_icon_button(pm, pen, icon, false));
    let kept = |name: &str, icon: &str, look| kept_face(name.into(), vec![icon.into()], size, look);
    let entry = crate::ring::bar::tests::entry;
    let (folders, brave, joplin) = (entry("trindle-folders.desktop"), entry("com.brave.Browser.desktop"), entry("org.example.Joplin.desktop"));
    let all = [folders.clone(), brave.clone(), joplin];
    let open = [("com.brave.Browser", "Next episode - Brave", "brave"), ("org.example.Joplin", "Joplin", "joplin")];
    let wins: Vec<Node<Msg>> = open.iter().filter(|(id, _, _)| !rule::kept_carries(&all, &[&folders, &brave], id))
        .map(|(_, title, icon)| window_face(title, vec![icon.to_string()], WindowState::default(), true, false, None)).collect();
    let front = KeptLook { open: true, state: WindowState { front: true, ..WindowState::default() }, ..KeptLook::default() };
    let items = vec![tool("view-app-grid-symbolic", "All apps"), kept("Folders", "system-file-manager", KeptLook::default()), kept("Brave", "brave", front),
                     tool(crate::common::icons::FAVOURITES_ICON, "Favourites"), tool(TOOLS_ICON, "Tools"), divider(),
                     row(wins).gap(style::bar_gap()).width(Length::Fill).height(Length::Fill), clock_node("10:42".into(), "Sat 5 Dec".into())];
    bar_region(items, style::bar_gap()).width(Length::Fixed(across)).height(Length::Fixed(strip_height() as f32))
}

#[test]
#[ignore]
fn kept_bar_picture() {
    let Some(dir) = std::env::var_os("BAR_SHOTS").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&dir).unwrap();
    let across = 640.0;
    for light in [false, true] {
        picture(&dir, &format!("bar-kept-{}", if light { "light" } else { "dark" }), kept_strip(across), (across, strip_height() as f32), light);
    }
}

fn fault_strip(across: f32) -> (Node<Msg>, Vec<String>) {
    let size = style::bar_button();
    let step = size + style::bar_gap();
    let tool = |icon: &'static str, tip: &'static str| drawing((size, size), tip, move |pm, pen| paint_icon_button(pm, pen, icon, false));
    let entry = crate::ring::bar::tests::entry;
    let (folders, brave, joplin) = (entry("trindle-folders.desktop"), entry("com.brave.Browser.desktop"), entry("org.example.Joplin.desktop"));
    let all = [folders.clone(), brave.clone(), joplin.clone(), entry("emulator.desktop"), entry("android-emulator.desktop")];
    let kept_apps = [&folders, &brave, &joplin];
    let open = [("com.brave.Browser", "Next episode - Brave", "brave", false), ("org.example.Joplin", "Joplin", "joplin", false),
                ("emulator", "Emulator", "applications-games", false), ("android-emulator", "Android Emulator", "applications-games", false),
                ("trindle-folders", "Folders", "system-file-manager", true)];
    let listed: Vec<_> = open.iter().filter(|(id, ..)| !rule::kept_carries(&all, &kept_apps, id)).collect();
    let carried = |app: &crate::common::apps::Entry| open.iter().filter(|(id, ..)| crate::common::apps::owns(&all, app, id)).collect::<Vec<_>>();
    let left_over: std::collections::HashMap<String, f32> = [("b:tools", 0.2), ("f:folders", step), ("f:brave", step), ("f:joplin", step)]
        .iter().map(|(k, v)| (k.to_string(), *v)).collect();
    let kept = |token: &str, app: &crate::common::apps::Entry, icon: &str| {
        let wins = carried(app);
        let state = WindowState { front: wins.iter().any(|w| w.3), ..WindowState::default() };
        let face = kept_face(app.name.clone(), vec![icon.into()], size, KeptLook { open: !wins.is_empty(), state, ..KeptLook::default() });
        start_slot(token, face, rule::drag_shift(token, &left_over, false, Some("b:tools")))
    };
    let items = vec![tool("view-app-grid-symbolic", "All apps"), tool(crate::common::icons::FAVOURITES_ICON, "Favourites"),
                     start_slot("b:tools", tool(TOOLS_ICON, "Tools"), rule::drag_shift("b:tools", &left_over, false, Some("b:tools"))),
                     kept("f:folders", &folders, "system-file-manager"), kept("f:brave", &brave, "brave"), kept("f:joplin", &joplin, "joplin"), divider(),
                     row(listed.iter().map(|(_, title, icon, front)| window_face(title, vec![icon.to_string()], WindowState { front: *front, ..WindowState::default() }, true, false, None)).collect())
                         .gap(style::bar_gap()).width(Length::Fill).height(Length::Fill),
                     clock_node("12:24".into(), "Sun 6 Dec".into())];
    let titles = listed.iter().map(|w| w.1.to_string()).collect();
    (bar_region(items, style::bar_gap()).width(Length::Fixed(across)).height(Length::Fixed(strip_height() as f32)), titles)
}

#[test]
fn the_bar_in_the_reported_picture_has_no_hole_no_icon_over_the_divider_and_each_app_once() {
    let across = 900.0;
    let (strip, titles) = fault_strip(across);
    assert_eq!(titles, ["Emulator", "Android Emulator"], "Brave, Joplin and Folders are their kept icons");
    let h = strip_height();
    let mut pix = tiny_skia::Pixmap::new(across as u32, h).unwrap();
    Ui::new(strip, Theme::new(false, "#2295f1")).paint(&mut pix.as_mut(), 1.0);
    let (size, gap) = (style::bar_button(), style::bar_gap());
    let slot = |k: usize| 2.0 * gap + k as f32 * (size + gap);
    let background = pix.pixel(1, 1).unwrap();
    let inked = |x0: f32, x1: f32| (x0.ceil() as u32..x1.floor() as u32).any(|x| (0..h).any(|y| pix.pixel(x, y) != Some(background)));
    for k in 0..6 {
        assert!(inked(slot(k) + 2.0, slot(k) + size - 2.0), "place {k} of the start holds its icon");
    }
    let divider = slot(6);
    assert!(!inked(slot(5) + size + 1.0, divider - 1.0), "nothing stands between Joplin's kept icon and the divider's gap");
    assert!(!inked(divider + 2.0, divider + gap - 1.0), "no kept icon lies over the divider");
}

#[test]
#[ignore]
fn fault_bar_picture() {
    let Some(dir) = std::env::var_os("BAR_SHOTS").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&dir).unwrap();
    let across = 900.0;
    for light in [false, true] {
        picture(&dir, &format!("bar-6dec-{}", if light { "light" } else { "dark" }), fault_strip(across).0, (across, strip_height() as f32), light);
    }
}

#[test]
fn the_menu_squeezes_to_few_matches_but_never_below_the_left_column_and_many_matches_are_unchanged() {
    let bar = BarState { ctl: 1.0, volume: 60.0, brightness: 80.0, ..BarState::default() };
    let least = super::size(S::SideHeight);
    let drawn = super::side_floor(&bar, picture_status(), None, 0.0);
    let plain = super::side_floor(&bar, picture_status(), None, least);
    let line = || drawing((super::size(S::Side), 48.0), "", |_, _| {}).width(Length::Fixed(super::size(S::Side))).height(Length::Fixed(48.0));
    let with_line = super::side_floor(&bar, picture_status(), Some(line()), least);
    assert_eq!(plain, drawn.max(least), "never less than the sheet's least");
    assert!(super::side_floor(&bar, picture_status(), Some(line()), 0.0) >= drawn + 48.0, "the letter line is part of the column");
    assert!(with_line >= plain, "and only ever makes it taller");
    let edges = 20.0;
    let (one_row, many_rows) = (90.0, 900.0);
    for floor in [plain, with_line] {
        assert_eq!(rule::menu_wanted(edges, one_row, false, floor, 56.0), edges + floor, "a few matches: as tall as the column, so every button shows whole");
        assert_eq!(rule::menu_wanted(edges, 0.0, false, floor, 56.0), edges + floor, "no match at all: the same");
        assert_eq!(rule::menu_wanted(edges, many_rows, false, floor, 56.0), edges + many_rows, "many matches: as tall as the apps, as before");
        assert_eq!(rule::menu_wanted(edges, one_row, true, floor, 56.0), edges + one_row.max(56.0), "typed letters alone fill the column while typing");
    }
}

#[test]
fn typed_letters_keep_an_all_apps_button_the_keys_reach_and_it_clears_them() {
    let typing = BarState { ctl: 0.0, ltr: 1.0, shown_letters: "ca".into(), shown_typed: true, ..BarState::default() };
    let (names, focus) = told(letters_face(&typing), 300, 1);
    assert!(names.iter().any(|(role, n)| *role == accesskit::Role::Button && n == "All apps"), "a screen reader hears the button: {names:?}");
    assert_eq!(focus.as_deref(), Some("All apps"), "the first Tab lands on it");
    let words = BarState { ctl: 0.0, ltr: 1.0, shown_letters: "Listening".into(), shown_typed: false, ..BarState::default() };
    assert_ne!(told(letters_face(&words), 300, 1).1.as_deref(), Some("All apps"), "the ring's own words have nothing to clear");
}

#[test]
fn the_menus_height_glides_when_typing_takes_a_row_away_or_adds_one() {
    let ease = crate::toolkit::motion::ease();
    let (two, one) = (rule::menu_height(rule::menu_wanted(20.0, 190.0, false, 170.0, 56.0), 900.0), rule::menu_height(rule::menu_wanted(20.0, 90.0, false, 70.0, 56.0), 900.0));
    assert!(two > one, "{two} then {one}");
    for (from, to) in [(two, one), (one, two)] {
        let frames: Vec<f32> = [0.0, 0.5, 1.0].iter().map(|t| rule::glided(from, to, ease.at(*t))).collect();
        assert_eq!((frames[0], frames[2]), (from, to), "it starts where it was and ends where it goes");
        assert!(frames[1] > from.min(to) && frames[1] < from.max(to), "the middle frame is partway, not at either end: {frames:?}");
    }
}

fn two_pictured() -> Vec<pictures::Pictured> {
    let one = |title: &str, minimised| pictures::Pictured { title: title.into(), name: Some(title.into()), icons: vec!["text-x-generic".into()], picture: None, minimised };
    vec![one("Brave", false), one("Brave private", true)]
}

fn grid(items: Vec<pictures::Pictured>) -> Node<T> {
    pictures::pictures_grid(items, 4, 1000.0, T::Idle, T::Picked, |_| T::Idle)
}

#[test]
fn two_windows_of_a_kept_app_give_two_pictures_each_named_by_its_title_and_reached_by_the_keys() {
    let (names, _) = told(grid(two_pictured()), 900, 0);
    let spoken: Vec<&str> = names.iter().map(|(_, n)| n.as_str()).collect();
    assert!(spoken.contains(&"Brave"), "{spoken:?}");
    let minimised = rule::window_spoken("Brave private", false, true, false);
    assert!(spoken.contains(&minimised.as_str()), "the minimised one is listed and says so: {spoken:?}");
    assert_eq!(told(grid(two_pictured()), 900, 1).1.as_deref(), Some("Brave"), "Tab reaches the first");
    assert_eq!(told(grid(two_pictured()), 900, 2).1, Some(minimised), "and then the second");
}

#[test]
fn a_click_or_enter_on_a_picture_picks_that_window_and_the_minimised_one_too() {
    let wide = style::bar_picture();
    let mut ui = Ui::new(grid(two_pictured()), Theme::new(false, ""));
    ui.lay_at((3.0 * wide) as u32, wide as u32);
    let now = crate::common::test_clock::origin();
    let (x, y) = (wide * 1.5, wide * 0.3);
    let mut out = Vec::new();
    for input in [Input::PointerIn { x, y }, Input::Press { button: Button::Left, x, y }, Input::Release { button: Button::Left, x, y }] {
        out.extend(ui.input(&input, now).messages);
    }
    out.retain(|m| *m != T::Idle);
    assert_eq!(out, [T::Picked(1)], "a click on the minimised window's picture picks it, once");
    let keyed = sent(grid(two_pictured()), &[key(Keysym::Tab, false), key(Keysym::Return, false)], false).0;
    assert_eq!(keyed, [T::Picked(0)], "Enter picks the one with the keyboard");
}

#[test]
fn a_kept_icon_starts_raises_or_opens_pictures_by_how_many_windows_it_has() {
    use crate::ring::bar::{kept_press, KeptPress};
    let pressed: Vec<KeptPress> = [0, 1, 2, 7].into_iter().map(kept_press).collect();
    assert_eq!(pressed, [KeptPress::Start, KeptPress::Raise, KeptPress::Pictures, KeptPress::Pictures]);
}

#[test]
fn two_windows_of_a_kept_app_have_their_own_names_under_their_pictures_and_none_that_only_repeats_the_apps() {
    let names = pictures::names_under("Brave", &["BBC News - Brave", "  brave ", "", "Mail"]);
    assert_eq!(names, [Some("BBC News - Brave".to_string()), None, None, Some("Mail".to_string())]);
    let (wide, bare) = pictures::tile_size(false);
    let (_, named) = pictures::tile_size(true);
    assert_eq!(wide, style::bar_picture(), "the width is the style sheet's one picture value");
    assert!(named > bare, "a line for the names under the pictures: {named} against {bare}");
    let mut ui = Ui::new(grid(two_pictured()), Theme::new(false, ""));
    ui.lay_at((3.0 * wide) as u32, (2.0 * named) as u32);
    let now = crate::common::test_clock::origin();
    let picked: Vec<T> = [0.5, 1.5].iter().flat_map(|k| {
        let (x, y) = (wide * k, named - 2.0);
        [Input::PointerIn { x, y }, Input::Press { button: Button::Left, x, y }, Input::Release { button: Button::Left, x, y }]
    }).flat_map(|i| ui.input(&i, now).messages).filter(|m| *m != T::Idle).collect();
    assert_eq!(picked, [T::Picked(0), T::Picked(1)], "a click on each name line picks that window");
}

#[test]
fn the_pointer_on_the_pictures_or_the_gaps_between_them_counts_as_on_them() {
    #[derive(Clone, Debug, PartialEq)]
    enum H { Idle, On(bool) }
    let wide = style::bar_picture();
    let node = pictures::pictures_grid(two_pictured(), 4, 1000.0, H::Idle, |_| H::Idle, H::On);
    let mut ui = Ui::new(node, Theme::new(false, ""));
    ui.lay_at((3.0 * wide) as u32, wide as u32);
    let now = crate::common::test_clock::origin();
    let gap = style::bar_strip_pad() + wide + style::bar_gap() / 2.0;
    let heard: Vec<H> = [Input::PointerIn { x: wide / 2.0, y: 20.0 }, Input::PointerMove { x: gap, y: 20.0 }, Input::PointerOut]
        .iter().flat_map(|i| ui.input(i, now).messages).filter(|m| *m != H::Idle).collect();
    assert_eq!(heard.first(), Some(&H::On(true)), "{heard:?}");
    assert_eq!(heard.last(), Some(&H::On(false)), "leaving them is heard: {heard:?}");
    assert!(heard.windows(2).all(|w| w != [H::On(false), H::On(false)]), "no gap between pictures is heard as off them alone: {heard:?}");
}

#[test]
fn a_window_button_is_as_wide_as_the_middle_shared_between_the_buttons_and_the_one_for_the_rest() {
    let (least, gap) = (100.0, 4.0);
    assert_eq!(rule::window_button_width(0.0, 3, false, least, gap), least, "before the middle is measured, the least");
    assert_eq!(rule::window_button_width(500.0, 0, false, least, gap), least, "no buttons");
    assert_eq!(rule::window_button_width(608.0, 3, false, least, gap), 200.0, "three share it less two gaps");
    assert_eq!(rule::window_button_width(712.0, 3, true, least, gap), 200.0, "the button for the rest takes the least and a gap");
    assert_eq!(rule::window_button_width(10.0, 3, false, least, gap), least, "never under the least");
}

#[test]
fn with_icons_alone_every_middle_button_is_a_kept_icons_size() {
    let across = 900.0;
    for titles in [false, true] {
        let kept = Rc::new(RefCell::new(Vec::new()));
        let probe: Probe = Some(kept.clone());
        let front = |k| WindowState { front: k == 0, ..WindowState::default() };
        let least = middle_least(titles);
        let buttons: Vec<Node<Msg>> = (0..3).map(|k| middle_slot(window_face("Text", vec!["text-x-generic".into()], front(k), titles, false, probe.clone()), titles, least)).collect();
        let node = row(buttons).gap(style::bar_gap()).width(Length::Fixed(across)).height(Length::Fixed(strip_height() as f32));
        let mut pix = tiny_skia::Pixmap::new(across as u32, strip_height()).unwrap();
        Ui::new(node, Theme::new(false, "")).paint(&mut pix.as_mut(), 1.0);
        let shares: Vec<f32> = kept.borrow().iter().map(|s| s.0).collect();
        assert_eq!(shares.len(), 3, "three buttons drawn");
        let want = if titles { (across - 2.0 * style::bar_gap()) / 3.0 } else { style::bar_button() };
        for share in shares {
            assert!((share - want).abs() <= 1.0, "titles {titles}: a button {share} wide, not {want}");
        }
    }
}

#[test]
fn a_click_on_a_middle_button_with_icons_alone_presses_it() {
    let (x, y) = (12.0, 30.0);
    let click = [Input::PointerIn { x, y }, Input::Press { button: Button::Left, x, y }, Input::Release { button: Button::Left, x, y }];
    let slot = middle_slot(pressed_drawing(), false, middle_least(false));
    assert_eq!(sent(slot, &click, false).0, [T::Press], "one press");
}

fn ring_out<M: Clone + 'static>(node: impl Fn() -> Node<M>, (w, h): (f32, f32), high: f32, at: usize) -> [f32; 4] {
    let scale = 1.5;
    let drawn = |on: Option<&str>| {
        let mut ui = Ui::new(layers(vec![node()]).width(Length::Fixed(w)).height(Length::Fixed(h)), Theme::new(false, "#2295f1"));
        let mut pix = tiny_skia::Pixmap::new((w * scale) as u32, (h * scale) as u32).unwrap();
        ui.paint(&mut pix.as_mut(), scale);
        if let Some(id) = on {
            ui.keyboard_to(id);
            ui.input(&Input::Key { sym: Keysym::Shift_L, text: None, mods: Default::default(), repeat: false }, crate::common::test_clock::origin());
            pix.fill(tiny_skia::Color::TRANSPARENT);
            ui.paint(&mut pix.as_mut(), scale);
        }
        (ui, pix)
    };
    let (ui, without) = drawn(None);
    let (id, place, _) = ui.boxes().into_iter().filter(|(id, r, _)| (id.contains('/') || !id.starts_with("bar:")) && (r.h - high * scale).abs() <= 1.0).nth(at)
        .unwrap_or_else(|| panic!("nothing {high} tall: {:?}", ui.boxes()));
    let with = drawn(Some(&id)).1;
    let changed: Vec<(f32, f32)> = with.pixels().iter().zip(without.pixels()).enumerate().filter(|(_, (a, b))| a != b)
        .map(|(i, _)| ((i as u32 % with.width()) as f32, (i as u32 / with.width()) as f32)).collect();
    assert!(!changed.is_empty(), "no ring was drawn round {id}");
    let least = |of: fn(&(f32, f32)) -> f32| changed.iter().map(of).fold(f32::MAX, f32::min);
    let most = |of: fn(&(f32, f32)) -> f32| changed.iter().map(of).fold(0.0, f32::max) + 1.0;
    [place.x - least(|p| p.0), place.y - least(|p| p.1), most(|p| p.0) - place.x - place.w, most(|p| p.1) - place.y - place.h].map(|p| p / scale)
}

#[test]
fn the_ring_round_what_the_keyboard_is_on_is_whole_in_every_list_and_menu_of_the_bar() {
    let ring = crate::ring::circles::edge_room();
    let tile = |k: usize| tile_face(format!("App {k}"), Vec::new(), Vec::new(), k == 0, style::bar_tile()).pressable(Msg::idle());
    let line = |k: usize| list_row(k, ListIcon::App(Vec::new()), format!("App {k}"), RowLook::default(), Msg::idle(), |_| Msg::idle(), None);
    let edge = rule::edge_room(style::bar_space(), super::size(S::TilePad));
    let one = tile_height() + 2.0 * edge;
    let many = super::size(S::ListRowsMost) as usize + 1;
    let tool = |icon: &str| button(icon, icon).on_press(Msg::idle());
    let mut cut = Vec::new();
    let mut look = |what: &str, out: [f32; 4]| if out.iter().any(|o| (o - ring).abs() > 1.0) { cut.push(format!("{what}: {out:?}")) };
    look("the one app found", ring_out(|| apps_list(vec![row(vec![tile(0)])], one), (600.0, one), tile_height(), 0));
    look("the first list row", ring_out(|| list_inner(None, (0..many).map(line).collect(), 240.0), (240.0, 400.0), super::size(S::ListRow), 0));
    look("the first window", ring_out(|| windows_list(vec![tile(0), tile(1)]), (300.0, 400.0), tile_height(), 0));
    look("the last window", ring_out(|| windows_list(vec![tile(0), tile(1)]), (300.0, 2.0 * (tile_height() + ring.max(style::bar_strip_pad())) + style::bar_gap() + 1.0), tile_height(), 1));
    for at in 0..2 {
        look("a picture", ring_out(|| grid(two_pictured()), (600.0, 300.0), pictures::tile_size(true).1, at));
        look("an app's menu", ring_out(|| super::super::menu::app_menu_frame(vec![label("Editor")], vec![tool("window-new-symbolic"), tool("view-pin-symbolic")], None, Vec::new()), (300.0, 200.0), crate::ring::menu_button(), at));
    }
    assert!(cut.is_empty(), "the ring comes {ring} out at every side, but:\n{}", cut.join("\n"));
}
