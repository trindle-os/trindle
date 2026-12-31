//! The bar, the ring's alternative.

use crate::toolkit::t;

pub const NAMES: &str = "bar_window_names";
pub const SCREENS: &str = "bar_screens";

pub fn titles_on() -> bool {
    crate::common::files::setting(NAMES) != "no"
}

thread_local! {
    static POPUPS_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn set_popups_only(on: bool) {
    POPUPS_ONLY.with(|p| p.set(on));
}

pub fn popups_only() -> bool {
    POPUPS_ONLY.with(|p| p.get())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Ring,
    Bar,
}

impl Style {
    pub fn value(self) -> &'static str {
        if self == Style::Bar { crate::common::ring_or_bar::BAR } else { crate::common::ring_or_bar::RING }
    }

    pub fn chosen() -> Style {
        if crate::common::ring_or_bar::bar_chosen() { Style::Bar } else { Style::Ring }
    }

    pub fn opens_ring(self) -> bool {
        self == Style::Ring
    }

    pub fn shows_bar(self) -> bool {
        self == Style::Bar
    }
}

pub fn title_room(share: f32, icon: f32, gap: f32, edge: f32) -> f32 {
    share - 2.0 * edge - icon - gap
}

pub fn titles_fit(room: f32, five: f32) -> bool {
    room >= five
}

pub fn cross_over(k: f32) -> (f32, f32) {
    let k = k.clamp(0.0, 1.0);
    ((2.0 * k).min(1.0), (2.0 * k - 1.0).max(0.0))
}

pub fn columns(width: f32, tile: f32, gap: f32) -> usize {
    (((width + gap) / (tile.max(1.0) + gap)).floor() as usize).max(1)
}

pub fn tile_height(pad: f32, icon: f32, gap: f32, name: f32) -> f32 {
    2.0 * pad + icon + gap + name
}

pub fn row_gap(space: f32, pad: f32) -> f32 {
    (space - 2.0 * pad).max(0.0)
}

pub fn edge_room(space: f32, pad: f32) -> f32 {
    (space - pad).max(0.0)
}

pub fn over_x(x: f32, w: f32, size: f32, across: f32, edge: f32) -> f32 {
    (x + (w - size) / 2.0).clamp(edge, (across - size - edge).max(edge))
}

pub fn badge_words(count: usize) -> Option<String> {
    match count {
        0 => None,
        1..=9 => Some(count.to_string()),
        _ => Some("9+".to_string()),
    }
}

pub const TOOLS_HIDDEN: &str = "bar_tools_hidden";

pub fn hidden_from(text: &str, known: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for key in text.split(',').map(str::trim) {
        if known.contains(&key) && !out.iter().any(|k| k == key) {
            out.push(key.to_string());
        }
    }
    out
}

pub fn hidden_text(list: &[String]) -> String {
    list.join(",")
}

pub fn hide(list: &mut Vec<String>, key: &str) {
    if !list.iter().any(|k| k == key) {
        list.push(key.to_string());
    }
}

pub fn show(list: &mut Vec<String>, key: &str) {
    list.retain(|k| k != key);
}

pub fn eye_shown(hidden: &[String]) -> bool {
    !hidden.is_empty()
}

pub fn tools_listed<'a>(tools: &[&'a str], hidden: &[String], eye: bool) -> Vec<(&'a str, bool)> {
    tools.iter().map(|t| (*t, hidden.iter().any(|h| h == t))).filter(|(_, h)| eye || !h).collect()
}

pub fn list_height(rows: usize, row: f32, head: Option<f32>, pad: f32, room: f32) -> f32 {
    (rows as f32 * row + head.unwrap_or(0.0) + 2.0 * pad).min(room).max(0.0)
}

pub fn glided(from: f32, to: f32, k: f32) -> f32 {
    from + (to - from) * k.clamp(0.0, 1.0)
}

pub fn menu_height(wanted: f32, room: f32) -> f32 {
    wanted.min(room).max(0.0)
}

fn letters_lowering_to(letters: &[char], want: &[char]) -> Option<usize> {
    let (mut done, mut used) = (0, 0);
    for c in letters {
        if done == want.len() {
            break;
        }
        for l in c.to_lowercase() {
            if want.get(done) != Some(&l) {
                return None;
            }
            done += 1;
        }
        used += 1;
    }
    (done == want.len()).then_some(used)
}

pub fn marked(name: &str, typed: &str) -> Vec<(usize, usize)> {
    let letters: Vec<char> = name.chars().collect();
    let mut starts = Vec::new();
    for (at, c) in letters.iter().enumerate() {
        if c.is_alphanumeric() && (at == 0 || !letters[at - 1].is_alphanumeric()) {
            starts.push(at);
        }
    }
    let mut out: Vec<(usize, usize)> = Vec::new();
    for word in typed.split_whitespace() {
        let want: Vec<char> = word.chars().flat_map(char::to_lowercase).collect();
        let found = starts.iter().find_map(|&at| Some((at, letters_lowering_to(&letters[at..], &want)?)));
        if let Some((at, count)) = found {
            if !out.iter().any(|&(a, b)| at < b && a < at + count) {
                out.push((at, at + count));
            }
        }
    }
    out.sort();
    out
}

pub fn menu_wanted(edges: f32, rows: f32, typing: bool, controls: f32, typed: f32) -> f32 {
    edges + rows.max(if typing { typed } else { controls })
}

const RIGHT_TO_LEFT: [&str; 6] = ["ar", "ur", "he", "fa", "ps", "ckb"];

pub fn right_to_left(tags: &[String]) -> bool {
    tags.first().and_then(|t| t.split(['-', '_']).next()).is_some_and(|l| RIGHT_TO_LEFT.contains(&l.to_ascii_lowercase().as_str()))
}

pub fn in_reading_order<T>(mut items: Vec<T>, mirrored: bool) -> Vec<T> {
    if mirrored {
        items.reverse();
    }
    items
}

pub fn windows_placed(count: usize, middle: f32, least: f32, gap: f32) -> usize {
    if middle <= 0.0 || !middle.is_finite() {
        return count;
    }
    let fit = ((middle + gap) / (least.max(1.0) + gap)).floor().max(0.0) as usize;
    if count <= fit { count } else { fit.saturating_sub(1) }
}

pub fn window_button_width(middle: f32, placed: usize, more: bool, least: f32, gap: f32) -> f32 {
    if middle <= 0.0 || !middle.is_finite() || placed == 0 {
        return least;
    }
    let others = if more { least + gap } else { 0.0 };
    ((middle - others - gap * (placed as f32 - 1.0)) / placed as f32).max(least)
}

pub fn drag_shift(token: &str, shifts: &std::collections::HashMap<String, f32>, dragging: bool, dropped: Option<&str>) -> f32 {
    if dragging || dropped == Some(token) { shifts.get(token).copied().unwrap_or(0.0) } else { 0.0 }
}

pub fn kept_carries(all: &[crate::common::apps::Entry], kept: &[&crate::common::apps::Entry], app_id: &str) -> bool {
    kept.iter().any(|app| crate::common::apps::owns(all, app, app_id))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeptPress {
    Start,
    Raise,
    Pictures,
}

pub fn kept_press(windows: usize) -> KeptPress {
    match windows {
        0 => KeptPress::Start,
        1 => KeptPress::Raise,
        _ => KeptPress::Pictures,
    }
}

pub fn hover_shows_pictures(windows: usize) -> bool {
    windows > 0
}

pub fn middle_buttons(apps: &[String], titles: bool) -> Vec<Vec<usize>> {
    let mut buttons: Vec<Vec<usize>> = Vec::new();
    for (k, app) in apps.iter().enumerate() {
        match buttons.iter_mut().find(|b| !titles && !app.is_empty() && apps[b[0]] == *app) {
            Some(b) => b.push(k),
            None => buttons.push(vec![k]),
        }
    }
    buttons
}

pub fn past_the_room(buttons: &[Vec<usize>], placed: usize) -> Vec<usize> {
    buttons.iter().skip(placed).flatten().copied().collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MiddlePress {
    Raise,
    Pictures,
}

pub fn middle_press(windows: usize) -> MiddlePress {
    if windows > 1 { MiddlePress::Pictures } else { MiddlePress::Raise }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PicturesClick {
    Open,
    Keep,
    Close,
}

pub fn pictures_click(shown: bool, by_pointer: bool) -> PicturesClick {
    match (shown, by_pointer) {
        (false, _) => PicturesClick::Open,
        (true, true) => PicturesClick::Keep,
        (true, false) => PicturesClick::Close,
    }
}

pub fn pictures_leave(by_pointer: bool, on_icon: bool, on_pictures: bool) -> bool {
    by_pointer && !on_icon && !on_pictures
}

pub fn in_column(column: Option<(f32, f32)>, x: f32) -> bool {
    column.is_some_and(|(at, w)| x >= at && x < at + w)
}

pub fn window_spoken(title: &str, front: bool, minimised: bool, attention: bool) -> String {
    let states = [(front, t!("ring-bar-window-front")), (minimised, t!("ring-bar-window-minimised")), (attention, t!("ring-bar-window-attention"))];
    crate::common::words_list::names(&std::iter::once(title).chain(states.iter().filter(|(on, _)| *on).map(|(_, w)| *w)).collect::<Vec<_>>())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuButton {
    Nothing,
    Close,
    Open,
}

pub fn menu_button_does(press_closed: bool, menu: bool, falling: bool) -> MenuButton {
    if press_closed {
        MenuButton::Nothing
    } else if menu && !falling {
        MenuButton::Close
    } else {
        MenuButton::Open
    }
}

pub fn press_closes_menu(popup: bool, menu: bool, falling: bool) -> bool {
    popup && menu && !falling
}

pub fn power_place(across: f32, button: f32, gap: f32, rtl: bool) -> (f32, f32) {
    let end = 2.0 * gap;
    (if rtl { end } else { (across - end - button).max(0.0) }, button)
}

pub fn left_letters(typed: &str, words: Option<&str>) -> (String, bool) {
    if typed.is_empty() { (words.unwrap_or_default().to_string(), false) } else { (typed.to_string(), true) }
}

pub fn title_places(share: f32, icon: f32, gap: f32, title: f32, rtl: bool) -> (f32, f32) {
    let x = (share - icon - gap - title) / 2.0;
    if rtl { (x + title + gap, x) } else { (x, x + icon + gap) }
}

pub fn new_height(was: u32, now: u32) -> bool {
    was != now
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Where {
    #[default]
    Every,
    Main,
    Named(String),
}

impl Where {
    pub fn of(value: &str) -> Where {
        match value.trim() {
            "" | "every" => Where::Every,
            "main" => Where::Main,
            name => Where::Named(name.to_string()),
        }
    }

    pub fn chosen() -> Where {
        Where::of(&crate::common::files::setting(SCREENS))
    }

    pub fn value(&self) -> &str {
        match self {
            Where::Every => "every",
            Where::Main => "main",
            Where::Named(name) => name,
        }
    }
}

pub fn main_screen<'a>(names: &'a [String], main: Option<&str>) -> Option<&'a String> {
    main.and_then(|m| names.iter().find(|n| *n == m)).or(names.first())
}

pub fn bar_screens(choice: &Where, names: &[String], main: Option<&str>) -> Vec<String> {
    let first = main_screen(names, main).cloned();
    let main = first.clone().into_iter().collect();
    match choice {
        Where::Every => first.iter().chain(names.iter().filter(|n| Some(*n) != first.as_ref())).cloned().collect(),
        Where::Main => main,
        Where::Named(n) if names.contains(n) => vec![n.clone()],
        Where::Named(_) => main,
    }
}

pub fn listed_on(on: &[String], mine: Option<&str>, bars: &[String]) -> bool {
    let Some(mine) = mine.filter(|_| bars.len() > 1) else { return true };
    let home = on.iter().find(|s| bars.contains(s)).or(bars.first());
    home.is_some_and(|h| h == mine)
}

pub fn place_of(names: &[String], places: &[[i32; 4]], name: &str) -> Option<[i32; 4]> {
    (names.len() == places.len()).then(|| names.iter().position(|n| n == name).map(|i| places[i])).flatten()
}

pub fn bars_wanted(choice: &Where, names: &[String], main: Option<&str>, sized: bool, have: &[Option<String>]) -> Vec<Option<String>> {
    if !sized && !have.is_empty() {
        return have.to_vec();
    }
    let want = bar_screens(choice, names, main);
    if want.is_empty() || !sized { vec![None] } else { want.into_iter().map(Some).collect() }
}

pub fn bars_changed(have: &[Option<String>], want: &[Option<String>]) -> (Vec<usize>, Vec<Option<String>>) {
    let gone = have.iter().enumerate().filter(|(_, s)| !want.contains(s)).map(|(i, _)| i).collect();
    let new = want.iter().filter(|s| !have.contains(s)).cloned().collect();
    (gone, new)
}

pub fn popup_screen(pressed: Option<&str>, bars: &[Option<String>]) -> Option<String> {
    pressed.filter(|p| bars.iter().any(|b| b.as_deref() == Some(*p))).map(str::to_string).or_else(|| bars.first().cloned().flatten())
}

pub fn favourite_steps(dx: f32, step: f32, rtl: bool) -> i32 {
    if !dx.is_finite() || step.is_nan() || step <= 0.0 {
        return 0;
    }
    let n = (dx / step).round().clamp(-1000.0, 1000.0) as i32;
    if rtl { -n } else { n }
}

pub fn moved_to(ids: &[String], id: &str, steps: i32) -> Option<String> {
    let at = ids.iter().position(|x| x == id)? as i64;
    let to = (at + steps as i64).clamp(0, ids.len() as i64 - 1);
    (to != at).then(|| ids[to as usize].clone())
}

pub use crate::common::icons::{HIDE_ICON, SHOW_ICON as UNHIDE_ICON};

pub fn button_place(pointer: f32, inside: f32, across: f32) -> (f32, f32) {
    (pointer - inside, across)
}

pub fn within(r: [f32; 4], (x, y): (f32, f32)) -> bool {
    x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]
}

pub fn sunk_by(tall: f32, sunk: f32) -> f32 {
    tall.max(0.0) * sunk.clamp(0.0, 1.0)
}

pub fn drawn_top(alphas: impl Iterator<Item = u8>, width: usize) -> Option<usize> {
    alphas.enumerate().find(|(_, a)| *a > 0).map(|(i, _)| i / width.max(1))
}

pub fn first_letters<'a>(names: impl Iterator<Item = &'a str>) -> Vec<char> {
    let mut letters: Vec<char> = names.filter_map(first_letter).collect();
    letters.sort_unstable();
    letters.dedup();
    letters
}

pub fn letter_line<'a>(names: impl Iterator<Item = &'a str>) -> Vec<(char, bool)> {
    let have = first_letters(names);
    let mut all: Vec<char> = ('A'..='Z').chain(have.iter().copied()).collect();
    all.sort_unstable();
    all.dedup();
    all.into_iter().map(|c| (c, have.binary_search(&c).is_ok())).collect()
}

pub fn first_letter(name: &str) -> Option<char> {
    let c = name.trim_start().chars().next().filter(|c| c.is_alphanumeric())?;
    if c.is_numeric() { Some(FIGURES) } else { c.to_uppercase().next() }
}

pub const FIGURES: char = '#';

pub const LETTER_ROWS: usize = 2;

pub fn letter_at(x: f32, y: f32, (width, height): (f32, f32), n: usize) -> Option<usize> {
    let inside = |at: f32, room: f32| room.is_finite() && room > 0.0 && (0.0..room).contains(&at);
    if n == 0 || !inside(x, width) || !inside(y, height) {
        return None;
    }
    let cols = n.div_ceil(LETTER_ROWS);
    let (col, line) = (((x / width * cols as f32) as usize).min(cols - 1), ((y / height * LETTER_ROWS as f32) as usize).min(LETTER_ROWS - 1));
    Some(line * cols + col).filter(|&k| k < n)
}

pub fn letter_line_shown(apps: usize, columns: usize) -> bool {
    columns > 0 && apps > columns
}

#[cfg(test)]
pub(crate) mod tests {

    pub(crate) fn entry(id: &str) -> crate::common::apps::Entry {
        crate::common::apps::Entry { id: id.into(), name: id.into(), icon: None, exec: String::new(), try_exec: None, wm_class: String::new(), program: String::new(),
                                     kinds: Vec::new(), path: Default::default(), category: "", keywords: Vec::new(), flatpak: None, appimage: None, terminal: false }
    }

    #[test]
    fn a_kept_app_that_is_open_is_drawn_once_by_its_kept_icon_matched_by_app_id_not_title() {
        let (brave, joplin, folders) = (entry("com.brave.Browser.desktop"), entry("org.example.Joplin.desktop"), entry("trindle-folders.desktop"));
        let all = [brave.clone(), joplin.clone(), folders.clone()];
        let kept = [&folders, &brave];
        assert!(kept_carries(&all, &kept, "com.brave.Browser"), "Brave's window is its kept icon's");
        assert!(kept_carries(&all, &kept, "com.brave.Browser.desktop"), "with or without the launcher's ending");
        assert!(!kept_carries(&all, &kept, "org.example.Joplin"), "an app not kept keeps its window button");
        assert!(!kept_carries(&all, &[], "com.brave.Browser"), "with nothing kept every window has its button");
        assert!(!kept_carries(&all, &kept, ""), "a window with no app id is never taken for a kept app");
        assert!(!kept_carries(&all, &kept, "Brave"), "the window's title is never used");
    }

    #[test]
    fn a_kept_flatpak_carries_its_window_by_launcher_id_window_class_or_flatpak_id() {
        let brave = crate::common::apps::Entry { wm_class: "brave-browser".into(), flatpak: Some("com.brave.Browser".into()),
                                                 ..entry("com.brave.Browser.desktop") };
        let (joplin, chromium) = (entry("org.example.Joplin.desktop"), entry("chromium.desktop"));
        let all = [brave.clone(), joplin, chromium];
        for id in ["brave-browser", "Brave-browser", "com.brave.Browser", "com.brave.Browser.desktop"] {
            assert!(kept_carries(&all, &[&brave], id), "{id} is kept Brave's window");
        }
        for id in ["chromium", "org.example.Joplin", "brave", ""] {
            assert!(!kept_carries(&all, &[&brave], id), "{id} is not Brave's window");
        }
    }

    #[test]
    fn once_a_drag_is_let_go_only_the_dropped_item_eases_home_and_none_leaves_a_hole() {
        let step = 32.0;
        let left_over: std::collections::HashMap<String, f32> = [("b:tools", -2.0), ("f:folders", step), ("f:brave", step), ("f:joplin", step)]
            .iter().map(|(k, v)| (k.to_string(), *v)).collect();
        let order = ["b:favourites", "b:tools", "f:folders", "f:brave", "f:joplin"];
        let places: Vec<f32> = order.iter().enumerate().map(|(k, t)| k as f32 * step + drag_shift(t, &left_over, false, Some("b:tools"))).collect();
        assert_eq!(drag_shift("b:tools", &left_over, false, Some("b:tools")), -2.0, "the dropped one eases the last bit home");
        for (k, at) in places.iter().enumerate().filter(|(k, _)| *k != 1) {
            assert_eq!(*at, k as f32 * step, "item {k} stands in its own place");
        }
        assert_eq!(drag_shift("f:brave", &left_over, true, None), step, "while dragging the others glide aside");
        assert_eq!(drag_shift("f:brave", &left_over, false, None), 0.0, "with nothing dragged nothing is out of place");
    }

    #[test]
    fn a_favourite_dragged_along_the_bar_moves_by_whole_places_and_stays_in_the_list() {
        let ids: Vec<String> = ["a", "b", "c", "d"].iter().map(|s| s.to_string()).collect();
        assert_eq!(favourite_steps(70.0, 32.0, false), 2);
        assert_eq!(favourite_steps(70.0, 32.0, true), -2);
        assert_eq!(favourite_steps(10.0, 32.0, false), 0);
        assert_eq!(favourite_steps(f32::NAN, 32.0, false), 0);
        assert_eq!(favourite_steps(1e30, 32.0, false), 1000);
        assert_eq!(favourite_steps(5.0, 0.0, false), 0);
        assert_eq!(moved_to(&ids, "a", 2).as_deref(), Some("c"));
        assert_eq!(moved_to(&ids, "c", -5).as_deref(), Some("a"));
        assert_eq!(moved_to(&ids, "d", 9), None);
        assert_eq!(moved_to(&ids, "z", 1), None);
        assert_eq!(moved_to(&ids, "b", 0), None);
    }

    #[test]
        fn the_letter_line_offers_a_to_z_marks_the_empty_letters_and_finds_the_one_under_the_pointer() {
        assert_eq!(first_letters(["firefox", "Files", " brave", "2048", "7zip", "", "#tag"].into_iter()), vec!['#', 'B', 'F']);
        assert_eq!(first_letter("élan"), Some('É'));
        let line = letter_line(["firefox", "élan", "2048"].into_iter());
        assert_eq!(line.len(), 28, "A to Z, the figures' mark and É");
        assert_eq!(line[0], ('#', true));
        assert!(line.contains(&('F', true)) && line.contains(&('Q', false)) && line.contains(&('É', true)));
        let room = (100.0, 40.0);
        assert_eq!(letter_at(0.0, 0.0, room, 8), Some(0));
        assert_eq!(letter_at(99.9, 0.0, room, 8), Some(3));
        assert_eq!(letter_at(0.0, 39.9, room, 8), Some(4), "the second row");
        assert_eq!(letter_at(99.9, 39.9, room, 7), None, "past the last letter of a short second row");
        assert_eq!(letter_at(-1.0, 0.0, room, 8), None);
        assert_eq!(letter_at(100.0, 0.0, room, 8), None);
        assert_eq!(letter_at(10.0, 40.0, room, 8), None);
        assert_eq!(letter_at(10.0, 10.0, (0.0, 40.0), 8), None);
        assert_eq!(letter_at(10.0, 10.0, (f32::NAN, 40.0), 8), None);
        assert_eq!(letter_at(10.0, 10.0, (100.0, f32::INFINITY), 8), None);
        assert_eq!(letter_at(f32::NAN, 10.0, room, 8), None);
        assert_eq!(letter_at(10.0, 10.0, room, 0), None);
        assert!(!letter_line_shown(5, 5) && letter_line_shown(6, 5) && !letter_line_shown(6, 0));
    }
    use super::*;

    #[test]
    fn a_pop_up_on_its_way_out_sinks_by_its_own_height_and_is_found_where_it_is_drawn() {
        assert_eq!(sunk_by(200.0, 0.0), 0.0, "where it was");
        assert_eq!(sunk_by(200.0, 0.5), 100.0);
        assert_eq!(sunk_by(200.0, 1.0), 200.0, "all of it behind the bar");
        assert_eq!(sunk_by(200.0, 7.0), 200.0, "never further");
        assert_eq!(sunk_by(-5.0, 0.5), 0.0);
        assert_eq!(drawn_top([0u8, 0, 0, 0, 0, 9, 0, 0].into_iter(), 2), Some(2), "the third row");
        assert_eq!(drawn_top([0u8; 6].into_iter(), 3), None, "nothing drawn");
    }

    #[test]
    fn the_power_tab_rises_over_the_power_button_at_the_bars_end() {
        assert_eq!(power_place(1000.0, 40.0, 6.0, false), (948.0, 40.0));
        assert_eq!(power_place(1000.0, 40.0, 6.0, true), (12.0, 40.0), "first where the language reads from the right");
        assert_eq!(power_place(30.0, 40.0, 6.0, false), (0.0, 40.0), "never off the screen's start");
    }

    #[test]
    fn only_the_word_bar_chooses_the_bar() {
        use crate::common::ring_or_bar::{is_bar, with_bar};
        assert!(is_bar(Style::Bar.value()));
        for other in [Style::Ring.value(), "", "Bar", "bottom", " bar"] {
            assert!(!is_bar(other), "{other:?}");
        }
        assert_eq!((with_bar(true, Style::chosen), with_bar(false, Style::chosen)), (Style::Bar, Style::Ring));
    }

    #[test]
    fn the_ring_and_the_bar_never_both_run() {
        for style in [Style::Ring, Style::Bar] {
            assert_ne!(style.opens_ring(), style.shows_bar());
        }
        assert!(Style::Ring.opens_ring() && Style::Bar.shows_bar());
    }

    #[test]
    fn titles_go_when_there_is_not_room_for_five_letters() {
        let five = 40.0;
        let room = |share| title_room(share, 20.0, 6.0, 8.0);
        assert!(titles_fit(room(82.0), five), "exactly room");
        assert!(!titles_fit(room(81.9), five));
        assert!(titles_fit(room(900.0), five) && !titles_fit(room(0.0), five) && !titles_fit(room(-10.0), five));
    }

    #[test]
    fn the_left_columns_faces_cross_over_one_after_the_other() {
        assert_eq!(cross_over(0.0), (0.0, 0.0));
        assert_eq!(cross_over(0.5), (1.0, 0.0), "the face going out is gone before the next begins");
        assert_eq!(cross_over(0.75), (1.0, 0.5));
        assert_eq!(cross_over(1.0), (1.0, 1.0));
    }

    #[test]
    fn the_menu_never_passes_the_room_above_the_bar() {
        assert_eq!(menu_height(2000.0, 900.0), 900.0);
        assert_eq!(menu_height(300.0, 900.0), 300.0);
        assert_eq!(menu_height(300.0, -5.0), 0.0);
        assert_eq!(columns(1920.0, 92.0, 2.0), 20);
        assert_eq!(columns(94.0, 92.0, 2.0), 1);
        assert_eq!(columns(50.0, 92.0, 2.0), 1);
    }

    #[test]
    fn the_space_above_between_and_below_is_one_value_once_tile_room_is_counted() {
        let (space, pad) = (10.0, 4.0);
        assert_eq!(tile_height(pad, 40.0, 2.0, 16.0), 8.0 + 40.0 + 2.0 + 16.0);
        assert_eq!(edge_room(space, pad) + pad, space);
        assert_eq!(row_gap(space, pad) + 2.0 * pad, space);
        assert_eq!((row_gap(2.0, 4.0), edge_room(2.0, 4.0)), (0.0, 0.0), "never negative");
    }

    #[test]
    fn hide_and_unhide_and_the_eye_shows_only_while_something_is_hidden() {
        let known = ["settings", "store", "keep-awake"];
        let mut hidden = hidden_from("", &known);
        assert!(!eye_shown(&hidden), "no eye while nothing is hidden");
        hide(&mut hidden, "store");
        hide(&mut hidden, "store");
        hide(&mut hidden, "keep-awake");
        assert_eq!(hidden, ["store", "keep-awake"]);
        assert!(eye_shown(&hidden));
        show(&mut hidden, "store");
        assert_eq!(hidden, ["keep-awake"]);
        show(&mut hidden, "keep-awake");
        assert!(!eye_shown(&hidden), "the eye goes when the last is shown again");
    }

    #[test]
    fn hidden_tools_are_listed_greyed_only_while_the_eye_is_on_and_in_their_own_place() {
        let tools = ["keep-awake", "settings", "magnifier", "report"];
        let hidden = vec!["magnifier".to_string()];
        assert_eq!(tools_listed(&tools, &hidden, false), [("keep-awake", false), ("settings", false), ("report", false)]);
        assert_eq!(tools_listed(&tools, &hidden, true), [("keep-awake", false), ("settings", false), ("magnifier", true), ("report", false)]);
        assert_eq!(list_height(4, 34.0, Some(26.0), 4.0, 900.0), 4.0 * 34.0 + 26.0 + 8.0, "the eye's line only while it shows");
        assert_eq!(list_height(4, 34.0, None, 4.0, 900.0), 4.0 * 34.0 + 8.0);
        assert_eq!(list_height(400, 34.0, None, 4.0, 900.0), 900.0, "never past the room above the bar: it scrolls");
    }

    #[test]
    fn what_is_read_back_holds_only_tools_there_are_each_once() {
        let known = ["settings", "store"];
        assert_eq!(hidden_from("store, nothing,settings,store,", &known), ["store", "settings"]);
        assert_eq!(hidden_from(&hidden_text(&["store".into(), "settings".into()]), &known), ["store", "settings"]);
    }

    #[test]
    fn the_choice_is_kept_in_the_settings_file_and_survives_a_restart() {
        let dir = std::env::temp_dir().join(format!("trindle-bar-hidden-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let conf = dir.join("trindle.conf");
        let known = ["settings", "store", "keep-awake"];
        let mut hidden = Vec::new();
        hide(&mut hidden, "settings");
        hide(&mut hidden, "keep-awake");
        crate::common::files::update_env(&conf, &[(TOOLS_HIDDEN, Some(hidden_text(&hidden).as_str()))]).unwrap();
        let back = hidden_from(crate::common::files::read_env(&conf).get(TOOLS_HIDDEN).map(String::as_str).unwrap_or(""), &known);
        assert_eq!(back, hidden);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_card_sits_exactly_over_its_button_and_stays_on_the_screen() {
        assert_eq!(over_x(1000.0, 30.0, 100.0, 1920.0, 8.0), 965.0, "centred over the button");
        assert_eq!(over_x(1000.0, 30.0, 30.0, 1920.0, 8.0), 1000.0, "a button as wide: exactly over it");
        assert_eq!(over_x(2.0, 30.0, 100.0, 1920.0, 8.0), 8.0, "kept off the left edge");
        assert_eq!(over_x(1900.0, 30.0, 100.0, 1920.0, 8.0), 1812.0, "kept off the right edge");
        assert_eq!(over_x(10.0, 30.0, 5000.0, 1920.0, 8.0), 8.0, "wider than the screen: the left edge");
    }

    #[test]
    fn the_count_over_the_bell_and_the_clipboard_is_none_when_nothing_waits() {
        assert_eq!(badge_words(0), None);
        assert_eq!(badge_words(2).as_deref(), Some("2"));
        assert_eq!(badge_words(9).as_deref(), Some("9"));
        assert_eq!(badge_words(10).as_deref(), Some("9+"));
        assert_eq!(badge_words(4000).as_deref(), Some("9+"));
    }

    #[test]
    fn the_letters_typed_are_marked_where_they_begin_a_word_of_the_name() {
        assert_eq!(marked("Calculator", "ca"), [(0, 2)]);
        assert_eq!(marked("Documents viewer", "vi"), [(10, 12)]);
        assert_eq!(marked("Password manager", "man pa"), [(0, 2), (9, 12)]);
        assert_eq!(marked("Firefox", "x"), []);
        assert_eq!(marked("Audio editor", ""), []);
        assert_eq!(marked("Email", "emailx"), []);
    }

    #[test]
    fn a_letter_that_lower_cases_to_two_is_marked_as_one_letter() {
        assert_eq!(marked("\u{130}stanbul", "i\u{307}s"), [(0, 2)]);
        assert_eq!(marked("\u{130}stanbul", "i\u{307}"), [(0, 1)]);
    }

    #[test]
    fn the_menu_is_one_row_tall_for_a_few_matches_and_tall_enough_for_the_controls_otherwise() {
        let (edges, row, controls, typed) = (12.0, 70.0, 170.0, 56.0);
        assert_eq!(menu_wanted(edges, row, true, controls, typed), edges + row, "typing with one row of matches: one row");
        assert_eq!(menu_wanted(edges, 0.0, true, controls, typed), edges + typed, "no match: the letters still fit");
        assert_eq!(menu_wanted(edges, row, false, controls, typed), edges + controls, "the controls always fit");
        assert_eq!(menu_wanted(edges, 600.0, false, controls, typed), edges + 600.0);
    }

    #[test]
    fn arabic_and_urdu_mirror_the_bar_and_other_languages_do_not() {
        let tags = |t: &[&str]| t.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for rtl in [&["ar"][..], &["ur-PK"], &["ar_EG", "en"], &["he"]] {
            assert!(right_to_left(&tags(rtl)), "{rtl:?}");
        }
        for ltr in [&["en"][..], &["fr", "ar"], &[], &["arn"], &["urd"]] {
            assert!(!right_to_left(&tags(ltr)), "{ltr:?}");
        }
        assert_eq!(in_reading_order(vec![1, 2, 3], true), [3, 2, 1]);
        assert_eq!(in_reading_order(vec![1, 2, 3], false), [1, 2, 3]);
    }

    #[test]
    fn windows_past_the_room_go_behind_one_button_and_none_is_narrower_than_the_least() {
        let (least, gap) = (44.0, 6.0);
        assert_eq!(windows_placed(5, 0.0, least, gap), 5, "the width not known yet");
        assert_eq!(windows_placed(5, 1000.0, least, gap), 5);
        assert_eq!(windows_placed(30, 1000.0, least, gap), 19, "twenty fit, one place for the rest");
        for (count, middle) in [(30, 1000.0f32), (100, 300.0), (8, 100.0), (21, 1000.0)] {
            let placed = windows_placed(count, middle, least, gap);
            let shown = placed + usize::from(placed < count);
            assert!(shown as f32 * least + (shown as f32 - 1.0) * gap <= middle + 0.01, "{count} over {middle}: {shown} buttons");
        }
        assert_eq!(windows_placed(3, 30.0, least, gap), 0, "too narrow for any: only the button for all of them");
        assert_eq!(windows_placed(2, f32::NAN, least, gap), 2);
    }

    #[test]
    fn a_window_button_says_its_title_and_its_state() {
        assert_eq!(window_spoken("Terminal", false, false, false), "Terminal");
        assert_eq!(window_spoken("Terminal", true, false, false), format!("Terminal, {}", t!("ring-bar-window-front")));
        assert_eq!(window_spoken("Mail", false, true, true), format!("Mail, {}, {}", t!("ring-bar-window-minimised"), t!("ring-bar-window-attention")));
    }

    #[test]
    fn resting_on_a_kept_icon_raises_its_pictures_and_they_go_when_the_pointer_is_on_neither() {
        assert!(!hover_shows_pictures(0), "nothing open: nothing to show");
        assert!(hover_shows_pictures(1) && hover_shows_pictures(2), "one window or more: a picture of each");
        assert!(pictures_leave(true, false, false), "off the icon and off the pictures: they go");
        assert!(!pictures_leave(true, true, false) && !pictures_leave(true, false, true), "on either: they stay");
        assert!(!pictures_leave(false, false, false), "raised by a click: they stay until a press elsewhere");
    }

    #[test]
    fn a_click_on_the_icon_keeps_pictures_the_pointer_raised_and_a_second_click_puts_clicked_ones_away() {
        assert_eq!(pictures_click(false, false), PicturesClick::Open);
        assert_eq!(pictures_click(true, true), PicturesClick::Keep, "a click while resting there must not take them away");
        assert_eq!(pictures_click(true, false), PicturesClick::Close);
    }

    #[test]
    fn with_icons_alone_an_app_not_kept_has_one_button_for_all_its_windows() {
        let apps: Vec<String> = ["alacritty", "brave", "alacritty"].iter().map(|s| s.to_string()).collect();
        assert_eq!(middle_buttons(&apps, false), [vec![0, 2], vec![1]], "one icon for both terminals, where the first stands");
        assert_eq!(middle_buttons(&apps, true), [vec![0], vec![1], vec![2]], "with titles, one button for each window as before");
    }

    #[test]
    fn a_click_on_an_app_with_several_windows_offers_their_pictures_and_with_one_raises_it() {
        assert_eq!(middle_press(1), MiddlePress::Raise);
        assert_eq!(middle_press(2), MiddlePress::Pictures, "several windows: pictures to pick from, not a raise");
        assert_eq!(middle_press(5), MiddlePress::Pictures);
    }

    #[test]
    fn the_windows_past_the_room_are_those_of_the_apps_with_no_room() {
        let buttons = [vec![0, 2], vec![1], vec![3, 4]];
        assert_eq!(past_the_room(&buttons, 1), [1, 3, 4], "every window of each app past the room");
        assert_eq!(past_the_room(&buttons, 3), Vec::<usize>::new());
        assert_eq!(past_the_room(&[vec![0], vec![1]], 1), [1], "one window a button, as before");
    }

    #[test]
    fn a_kept_icon_starts_its_app_raises_its_one_window_or_offers_a_picture_of_each() {
        assert_eq!(kept_press(0), KeptPress::Start);
        assert_eq!(kept_press(1), KeptPress::Raise, "one window, minimised or not, keeps the old click");
        assert_eq!(kept_press(2), KeptPress::Pictures, "two windows: pictures to pick from");
        assert_eq!(kept_press(usize::MAX), KeptPress::Pictures);
    }

    #[test]
    fn the_menu_button_opens_closes_or_turns_a_card_into_the_menu() {
        assert_eq!(menu_button_does(false, false, false), MenuButton::Open, "a card is out: the menu takes its place");
        assert_eq!(menu_button_does(false, true, false), MenuButton::Close, "the menu is up: it goes");
        assert_eq!(menu_button_does(false, true, true), MenuButton::Open, "going down: it comes back up");
        assert_eq!(menu_button_does(true, false, true), MenuButton::Nothing, "the press on it already put the menu away");
        assert!(press_closes_menu(true, true, false));
        assert!(!press_closes_menu(true, false, false), "a press on the bar leaves a card to its own button");
        assert!(!press_closes_menu(false, true, false) && !press_closes_menu(true, true, true));
    }

    #[test]
    fn letters_replace_the_controls_and_clearing_them_brings_the_controls_back() {
        assert_eq!(left_letters("ca", None), ("ca".to_string(), true));
        assert_eq!(left_letters("ca", Some("Listening")), ("ca".to_string(), true), "typing wins over the ring's words");
        assert_eq!(left_letters("", Some("Listening")), ("Listening".to_string(), false), "the voice's words show where letters do");
        assert_eq!(left_letters("", None), (String::new(), false), "nothing: the controls");
    }

    #[test]
    fn a_window_buttons_icon_and_title_are_centred_and_mirrored_for_right_to_left() {
        let (icon_x, text_x) = title_places(200.0, 24.0, 6.0, 70.0, false);
        assert_eq!((icon_x, text_x), (50.0, 80.0));
        let (icon_r, text_r) = title_places(200.0, 24.0, 6.0, 70.0, true);
        assert_eq!((icon_r, text_r), (126.0, 50.0), "the title first, the icon at its right");
        assert_eq!(icon_x - 0.0, 200.0 - (icon_r + 24.0), "the same room at each end");
    }

    fn names(n: &[&str]) -> Vec<String> {
        n.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_choice_of_screens_reads_back_and_anything_else_is_a_screens_name() {
        assert_eq!(Where::of(""), Where::Every);
        assert_eq!(Where::of("every"), Where::Every);
        assert_eq!(Where::of(" main "), Where::Main);
        assert_eq!(Where::of("HDMI-A-1"), Where::Named("HDMI-A-1".into()));
        for w in [Where::Every, Where::Main, Where::Named("DP-2".into())] {
            assert_eq!(Where::of(w.value()), w, "{w:?} survives being kept");
        }
    }

    #[test]
    fn bars_come_and_go_with_the_screens_and_a_chosen_screen_gone_falls_back_to_the_main_one() {
        let two = names(&["eDP-1", "HDMI-A-1"]);
        assert_eq!(bar_screens(&Where::Every, &two, None), two, "a bar on every screen, the main one first");
        assert_eq!(bar_screens(&Where::Every, &names(&["eDP-1"]), None), names(&["eDP-1"]), "one unplugged: its bar goes");
        assert_eq!(bar_screens(&Where::Every, &names(&["eDP-1", "HDMI-A-1", "DP-2"]), None).len(), 3, "one plugged in: a bar comes");
        assert_eq!(bar_screens(&Where::Main, &two, None), names(&["eDP-1"]));
        let tv = Where::Named("HDMI-A-1".into());
        assert_eq!(bar_screens(&tv, &two, None), names(&["HDMI-A-1"]));
        assert_eq!(bar_screens(&tv, &names(&["eDP-1"]), None), names(&["eDP-1"]), "the chosen screen unplugged: the main one has it");
        assert_eq!(bar_screens(&tv, &two, None), names(&["HDMI-A-1"]), "and it goes back when the screen is back");
        assert!(bar_screens(&Where::Every, &[], None).is_empty() && bar_screens(&tv, &[], None).is_empty());
    }

    #[test]
    fn the_main_screen_is_the_one_the_compositor_names_while_it_is_plugged_in() {
        let three = names(&["eDP-1", "HDMI-A-1", "DP-2"]);
        assert_eq!(main_screen(&three, Some("DP-2")), Some(&three[2]));
        assert_eq!(main_screen(&three, Some("DP-9")), Some(&three[0]), "named but unplugged: the first");
        assert_eq!(main_screen(&three, None), Some(&three[0]));
        assert_eq!(bar_screens(&Where::Main, &three, Some("HDMI-A-1")), names(&["HDMI-A-1"]));
        assert_eq!(bar_screens(&Where::Every, &three, Some("DP-2")), names(&["DP-2", "eDP-1", "HDMI-A-1"]), "the main one first");
        assert_eq!(bar_screens(&Where::Named("DP-9".into()), &three, Some("HDMI-A-1")), names(&["HDMI-A-1"]), "the chosen one gone: the main one");
    }

    #[test]
    fn each_bar_lists_the_windows_on_its_own_screen_and_a_lone_bar_lists_them_all() {
        let bars = names(&["eDP-1", "HDMI-A-1"]);
        let on = |s: &[&str], mine| listed_on(&names(s), Some(mine), &bars);
        assert!(on(&["eDP-1"], "eDP-1") && !on(&["eDP-1"], "HDMI-A-1"));
        assert!(on(&["HDMI-A-1"], "HDMI-A-1") && !on(&["HDMI-A-1"], "eDP-1"));
        assert!(on(&["HDMI-A-1", "eDP-1"], "HDMI-A-1") && !on(&["HDMI-A-1", "eDP-1"], "eDP-1"), "across two screens: on one bar only");
        assert!(on(&[], "eDP-1") && !on(&[], "HDMI-A-1"), "a window on no screen yet is on the main screen's bar");
        assert!(on(&["DP-9"], "eDP-1"), "a window on a screen with no bar too");
        assert!(listed_on(&names(&["HDMI-A-1"]), Some("eDP-1"), &names(&["eDP-1"])), "a lone bar lists every window");
        assert!(listed_on(&names(&["eDP-1"]), None, &bars), "a bar the compositor placed lists every window");
    }

    #[test]
    fn bars_are_made_only_for_new_screens_and_taken_only_for_screens_gone() {
        let s = |n: &str| Some(n.to_string());
        assert_eq!(bars_changed(&[s("a")], &[s("a"), s("b")]), (vec![], vec![s("b")]));
        assert_eq!(bars_changed(&[s("a"), s("b")], &[s("a")]), (vec![1], vec![]));
        assert_eq!(bars_changed(&[s("a"), s("b")], &[s("b"), s("a")]), (vec![], vec![]), "the same screens: nothing is made again");
        assert_eq!(bars_changed(&[None], &[s("a")]), (vec![0], vec![s("a")]));
    }

    #[test]
    fn bars_wait_for_a_screen_with_no_size_yet_and_one_is_placed_by_the_compositor_with_none_known() {
        let two = names(&["eDP-1", "HDMI-A-1"]);
        let had = [Some("eDP-1".to_string())];
        assert_eq!(bars_wanted(&Where::Every, &two, None, true, &had), [Some("eDP-1".to_string()), Some("HDMI-A-1".to_string())]);
        assert_eq!(bars_wanted(&Where::Every, &two, None, false, &had), had, "the new screen has no size yet");
        assert_eq!(bars_wanted(&Where::Every, &two, None, false, &[]), [None], "none yet: the compositor places one");
        assert_eq!(bars_wanted(&Where::Main, &[], None, true, &had), [None], "no screen named at all");
    }

    #[test]
    fn a_menu_rises_on_the_bar_it_was_asked_from() {
        let bars = [Some("eDP-1".to_string()), Some("HDMI-A-1".to_string())];
        assert_eq!(popup_screen(Some("HDMI-A-1"), &bars).as_deref(), Some("HDMI-A-1"));
        assert_eq!(popup_screen(None, &bars).as_deref(), Some("eDP-1"), "nothing pressed yet: the main screen's bar");
        assert_eq!(popup_screen(Some("DP-2"), &bars).as_deref(), Some("eDP-1"), "a bar since gone: the main screen's");
        assert_eq!(popup_screen(Some("a"), &[None]), None, "a bar the compositor placed: its menu too");
    }

    #[test]
    fn a_screens_place_is_found_by_its_name_only_while_every_screen_has_a_size() {
        let n = names(&["a", "b"]);
        assert_eq!(place_of(&n, &[[0, 0, 1920, 1080], [1920, 0, 1280, 800]], "b"), Some([1920, 0, 1280, 800]));
        assert_eq!(place_of(&n, &[[0, 0, 1920, 1080]], "a"), None, "one screen has no size yet");
        assert_eq!(place_of(&n, &[[0, 0, 1, 1], [1, 0, 1, 1]], "c"), None);
    }
}
