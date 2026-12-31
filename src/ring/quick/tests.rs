//! Tests of the quick panels.

include!("../quick_site_shots_test.rs");

use super::*;
use super::battery::hours;
use super::bluetooth::parse_bt;
use super::clip_panel::{forget_one, preview};
use super::notifications::newest_first;
use super::shortcuts::shortcut_lines;
use super::sound::{heard_level, short_names};
use trindle_common::wifi::{self, signal_level, Net, Seen};

pub(in crate::ring) fn quick_code() -> &'static str {
    static CODE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CODE.get_or_init(|| {
        let files = [include_str!("battery.rs"), include_str!("bluetooth.rs"), include_str!("clip_panel.rs"), include_str!("notifications.rs"),
                     include_str!("shortcuts.rs"), include_str!("sound.rs"), include_str!("wifi.rs"), include_str!("mod.rs")];
        files.iter().map(|text| crate::common::source::code(text).split("\n#[cfg(test)]\nmod tests {").next().unwrap_or_default().replace("#[cfg(test)]\nmod tests;\n", "")).collect::<Vec<_>>().join("\n")
    })
}

#[test]
fn a_panel_keeps_its_size_when_something_is_said() {
    use crate::toolkit::theme::Theme;
    use crate::toolkit::ui::Ui;
    let panel = |said: &str| {
        let body = vec![row(vec![label("Headphones").width(Length::Fill), crate::toolkit::widget::word_button("Connect").key("connect")]).gap(ROW_GAP)];
        framed(row(vec![title("Bluetooth")]).width(Length::Shrink).key("head"), body, vec![], said, Frame { fits: false, width: Some(340.0), disc: None, gap: None, spread: false })
    };
    let height = |said: &str| Ui::new(panel(said), Theme::new(true, "#fbc711")).natural_height(340.0);
    let quiet = height("");
    assert_eq!(height("Connecting Headphones..."), quiet);
    assert_eq!(height("Joining Home..."), quiet);
    let mut ui = Ui::new(panel(""), Theme::new(true, "#fbc711"));
    ui.lay_at(340, 400);
    let place = |ui: &Ui<Msg>, key: &str| ui.boxes().into_iter().find(|b| b.0.ends_with(key)).map(|b| b.1);
    let (head, press) = (place(&ui, "head"), place(&ui, "connect"));
    assert!(press.is_some());
    ui.set_view(panel("Connecting Headphones..."));
    ui.lay_at(340, 400);
    assert_eq!((place(&ui, "head"), place(&ui, "connect")), (head, press));
    let long = "This went wrong in a way that takes a great many words to say, far more than two lines of this panel hold, \
                and then some more besides, and more again after that.";
    assert!(height(long) <= quiet + LINE_HEIGHT + 4.0, "at most one line more: {} against {quiet}", height(long));
}

#[test]
fn the_shortcut_list_is_read_row_by_row_with_headings() {
    use crate::common::key_list::{Group, Row};
    let row_of = |group, words: &str, keys: &str| Row { group, words: words.into(), keys: keys.into() };
    let rows = [row_of(Group::Trindle, "Take a screenshot", "Print, Ctrl+Alt+Shift+S"), row_of(Group::Plugin, "Flow: Switch computer", "Ctrl+Alt+S"),
                row_of(Group::Yours, "Runs foot", "Ctrl+Alt+G")];
    let said: Vec<String> = shortcut_lines(&rows).into_iter().flatten().collect();
    assert_eq!(said, ["Take a screenshot", "Print, Ctrl+Alt+Shift+S", "Plugins", "Flow: Switch computer", "Ctrl+Alt+S", "Custom", "Runs foot", "Ctrl+Alt+G"]);
    assert_eq!(shortcut_rows(&rows).len(), 5);
}

#[test]
fn a_quick_list_keeps_its_order_when_a_row_changes_state() {
    let mut order = KeptOrder::default();
    let read = |out: &str, order: &mut KeptOrder| {
        let (_, mut devices, _) = parse_bt(out);
        order.keep(&mut devices, |d| d.mac.clone());
        devices.into_iter().map(|d| (d.name, d.connected)).collect::<Vec<_>>()
    };
    let all = "on\n#all\nDevice AA:01 Mouse\nDevice AA:02 Headphones\nDevice AA:03 Keyboard\n#paired\nDevice AA:01 Mouse\n\
               Device AA:02 Headphones\nDevice AA:03 Keyboard\n#connected\n";
    let first = read(&format!("{all}Device AA:02 Headphones\n"), &mut order);
    assert_eq!(first, [("Headphones".to_string(), true), ("Keyboard".to_string(), false), ("Mouse".to_string(), false)]);
    let next = read(&format!("{all}Device AA:01 Mouse\n"), &mut order);
    assert_eq!(next, [("Headphones".to_string(), false), ("Keyboard".to_string(), false), ("Mouse".to_string(), true)]);

    let mut order = KeptOrder::default();
    let read = |out: &str, order: &mut KeptOrder| {
        let mut nets = wifi::parse(out).near;
        order.keep(&mut nets, |n| n.ssid.clone());
        nets.into_iter().map(|n| n.ssid).collect::<Vec<_>>()
    };
    assert_eq!(read("enabled\n#saved\n#near\n*:80:WPA2:Home\n :60:WPA2:Cafe\n :40::Open\n", &mut order), ["Home", "Cafe", "Open"]);
    assert_eq!(read("enabled\n#saved\n#near\n :80:WPA2:Home\n*:95:WPA2:Cafe\n :99::Open\n :99::New\n", &mut order),
               ["Home", "Cafe", "Open", "New"]);
}

#[test]
fn quick_short_names_drop_shared_words() {
    let names = vec!["Built-in Audio Analog Stereo".to_string(), "Built-in Audio HDMI".to_string()];
    assert_eq!(short_names(&names), vec!["Analog Stereo", "HDMI"]);
    let long = vec!["a".repeat(40)];
    assert_eq!(short_names(&long)[0].chars().count(), 30);
}

#[test]
fn quick_hours_read_well() {
    assert_eq!(hours(600), "10 min");
    assert_eq!(hours(3600), "1 h");
    assert_eq!(hours(5400), "1 h 30 min");
}

#[test]
fn quick_bluetooth_list_parses() {
    let out = "on\n#all\nDevice AA:BB Phone\nDevice CC:DD CC-DD\nDevice EE:FF Keyboard\n#paired\nDevice EE:FF Keyboard\n\
               #connected\nDevice AA:BB Phone\n";
    let (on, devices, names) = parse_bt(out);
    assert!(on);
    assert_eq!(names.len(), 3);
    assert_eq!(devices.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), vec!["Phone", "Keyboard"]);
    assert!(devices[0].connected && devices[1].paired);
    assert!(!parse_bt("#all\n").0);
}

#[test]
fn quick_signal_and_pages() {
    assert_eq!(signal_level(76), "excellent");
    assert_eq!(signal_level(51), "good");
    assert_eq!(signal_level(26), "ok");
    assert_eq!(signal_level(25), "weak");
    assert_eq!(settings_page("notes"), "ring");
    assert_eq!(settings_page("brightness"), "display");
    assert_eq!(settings_page("audio"), "audio");
}

#[test]
fn the_notifications_list_starts_with_the_newest() {
    let plain = |id: u32, summary: &str| {
        let mut n = a_note(id, "Mail", summary, "");
        n.pinned = false;
        n
    };
    let mut pinned = plain(1, "old pinned");
    pinned.pinned = true;
    let list = vec![plain(4, "newest"), plain(3, "middle"), pinned, plain(2, "oldest")];
    let ids: Vec<u32> = newest_first(list).iter().map(|n| n.id).collect();
    assert_eq!(ids, vec![1, 4, 3, 2], "pinned first, then newest to oldest");
}

fn a_note(id: u32, app: &str, summary: &str, body: &str) -> Note {
    Note { id, app: app.into(), icon: String::new(), desktop: String::new(), summary: summary.into(), body: body.into(),
           at: crate::common::clock::Local::at(crate::common::test_clock::unix()), urgent: false, pinned: id % 2 == 0, handoff: String::new(), drive: String::new(),
           allow: String::new(), clicker: false, settings: String::new() }
}

pub(in crate::ring) fn pages() -> Vec<(&'static str, Quick)> {
    const LONG: &str = "Pneumonoultramicroscopicsilicovolcanoconiosis-and-then-some-more.example.com";
    let page = |panel: &'static str, title: &'static str, body: Body| {
        let mut q = Quick::with(None);
        q.panel = Some(panel);
        q.head = ("preferences-system-notifications-symbolic", title);
        q.body = body;
        q
    };
    let icon_name = || "preferences-system-notifications-symbolic".to_string();
    let notes: Vec<(Note, String)> = (0..9).map(|i| {
        (a_note(i, "Example", &format!("John Smith sent message {i} with a long heading"), "A body that goes on for some while, to the row's end and past it"), icon_name())
    }).collect();
    let whole = a_note(4, "Example", "The build has finished and its heading is a long one", &format!("All 12 steps passed. {LONG} The pictures are in the folder."));
    let (mut drive, mut crash, mut plugin) = (whole.clone(), whole.clone(), whole.clone());
    drive.drive = "/org/example/drive".into();
    crash.handoff = "something to copy".into();
    plugin.allow = "example-plugin".into();
    let mut long_whole = whole.clone();
    long_whole.app = format!("{LONG} {LONG}");
    long_whole.summary = LONG.into();
    let level = |name: &'static str, out: bool| Level {
        name, target: "", out, value: 60.0, pct: "60%".into(), muted: false, touched: None,
        nodes: vec![(1, "Built-in Audio Analogue Stereo".into()), (2, "John Smith's Headphones Hands-Free".into())], chosen: 0,
    };
    let devs: Vec<Dev> = (0..8).map(|i| Dev { mac: format!("AA:BB:CC:DD:EE:0{i}"), name: format!("John Smith's Headphones number {i}"), paired: i < 3, connected: i == 0 }).collect();
    let nets: Vec<Net> = (0..8).map(|i| Net { ssid: format!("Example network with a long name {i}"), signal: 90 - 10 * i, inuse: i == 0, secured: i % 2 == 0 }).collect();
    let clips: Vec<clipboard::Item> = (0..8).map(|i| clipboard::Item { id: i, time: 0, text: format!("{LONG} copied text {i}"), picture: None, pinned: i == 1 }).collect();
    let mut said = page("notes", "Notifications", Body::Notes(notes.clone()));
    said.said = "This went wrong in a way that takes a great many words to say, far more than one line of this panel holds.".into();
    vec![
        ("notes", page("notes", "Notifications", Body::Notes(notes))),
        ("notes-none", page("notes", "Notifications", Body::Notes(vec![]))),
        ("notes-said", said),
        ("note", page("notes", "Notifications", Body::Whole(Box::new(whole), icon_name()))),
        ("note-long", page("notes", "Notifications", Body::Whole(Box::new(long_whole), icon_name()))),
        ("note-drive", page("notes", "Notifications", Body::Whole(Box::new(drive), icon_name()))),
        ("note-crash", page("notes", "Notifications", Body::Whole(Box::new(crash), icon_name()))),
        ("note-plugin", page("notes", "Notifications", Body::Whole(Box::new(plugin), icon_name()))),
        ("clipboard", page("clipboard", "Clipboard", Body::Clip(clips, String::new()))),
        ("sound", page("sound", "Sound", Body::Sound(vec![level("Speakers", true), level("Microphone", false)]))),
        ("bluetooth", page("bluetooth", "Bluetooth", Body::Bt(Some(true), devs))),
        ("bluetooth-off", page("bluetooth", "Bluetooth", Body::Bt(Some(false), vec![]))),
        ("wifi", page("wifi", "Wi-Fi", Body::Wifi(Some(true), Seen { near: nets.clone(), ..Seen::default() }))),
        ("wifi-password", {
            let mut q = page("wifi", "Wi-Fi", Body::Wifi(Some(true), Seen { near: nets.clone(), ..Seen::default() }));
            q.wifi_typing = Some((nets[2].ssid.clone(), Zeroizing::new("secret".into()), "Incorrect password."));
            q
        }),
        ("wifi-joining", {
            let mut q = page("wifi", "Wi-Fi", Body::Wifi(Some(true), Seen { near: nets.clone(), ..Seen::default() }));
            q.wifi_joining = Some(nets[2].ssid.clone());
            q
        }),
        ("battery", page("power", "Battery", Body::Battery { big: "82%".into(), state: "About 5 hours 20 minutes left".into(),
                                                             health: "Health 91% of new".into(), mode: Some("balanced".into()) })),
        ("battery-charging", page("power", "Battery", Body::Battery { big: "78%".into(), state: "Charging: full in about 25 min".into(),
                                                             health: "Health: good. It holds 82% of what it did when new. Charged 244 times.".into(), mode: Some("balanced".into()) })),
        ("brightness", page("brightness", "Brightness", Body::Bright(70.0, "70%".into()))),
    ]
}

fn on_disc(q: &Quick, across: f32, room: f32, scale: f32, disc: bool) -> tiny_skia::Pixmap {
    use crate::toolkit::theme::Theme;
    use crate::toolkit::ui::Ui;
    use crate::toolkit::widget::{layers, placed};
    let room = if disc { room.max(crate::ring::view::paint::DISC_ROOM) } else { room };
    let side = across + 2.0 * room;
    let middle = |n: Node<Msg>| placed(n, |(w, h), (aw, ah)| ((aw - w) / 2.0, (ah - h) / 2.0));
    let mut all = Vec::new();
    if disc {
        all.push(middle(crate::ring::view::paint::disc(across, |t| t.raised)));
    }
    all.push(middle(q.view()));
    let theme = Theme::new(false, "");
    let px = (side * scale).round() as u32;
    let mut pix = tiny_skia::Pixmap::new(px, px).unwrap();
    if disc {
        pix.fill(theme.bg.to_skia());
    }
    let mut ui = Ui::new(layers(all).width(Length::Fixed(side)).height(Length::Fixed(side)), theme);
    ui.see_through = true;
    ui.paint(&mut pix.as_mut(), scale);
    pix
}

const DISCS: [f32; 7] = [340.0, 356.0, 372.0, 404.0, 436.0, 520.0, 700.0];
const SCALES: [f32; 4] = [1.0, 1.25, 1.5, 2.0];

#[test]
fn nothing_on_a_page_is_drawn_outside_its_disc() {
    let room = 40.0;
    let mut out: Vec<String> = Vec::new();
    for across in DISCS {
        for scale in SCALES {
            for (name, mut q) in pages() {
                q.set_size(across as i32);
                let on = q.disc().unwrap_or(across);
                let pix = on_disc(&q, across, room, scale, false);
                let (side, c, r) = (pix.width() as usize, pix.width() as f32 / 2.0, on * scale / 2.0);
                let stray = pix.pixels().iter().enumerate().filter(|(i, p)| {
                    let (x, y) = ((i % side) as f32 + 0.5 - c, (i / side) as f32 + 0.5 - c);
                    p.alpha() > 0 && (x * x + y * y).sqrt() > r + 0.5
                }).count();
                if stray > 0 {
                    out.push(format!("{name} on a {across} disc at {scale}: {stray} pixels outside"));
                }
            }
        }
    }
    assert!(out.is_empty(), "{} of {} pages reach outside their disc:\n{}", out.len(), DISCS.len() * SCALES.len() * pages().len(), out.join("\n"));
}

#[test]
fn every_page_has_the_rings_whole_disc() {
    for (name, mut q) in pages() {
        q.set_size(436);
        assert_eq!(q.disc(), Some(436.0), "{name}");
    }
}

#[test]
fn the_rings_pages_draw_only_pairs_the_table_holds() {
    use crate::toolkit::theme::drawn;
    drawn::none(drawn::in_every_look("the ring's pages", 100, || {
        for (name, mut q) in pages() {
            q.set_size(436);
            drawn::page(name);
            let _ = on_disc(&q, 436.0, 24.0, 1.0, true);
        }
    }));
}

#[test]
fn every_button_on_every_page_stands_out_from_the_disc() {
    use crate::toolkit::colour::Colour;
    use crate::toolkit::theme::{contrast, Theme};
    use crate::toolkit::ui::Ui;
    use crate::toolkit::widget::{layers, placed};
    const LEAST: f32 = 1.15;
    let across = 436.0_f32;
    let middle = |n: Node<Msg>| placed(n, |(w, h), (aw, ah)| ((aw - w) / 2.0, (ah - h) / 2.0));
    let colour_at = |pix: &tiny_skia::Pixmap, x: f32, y: f32| {
        let p = pix.pixel(x as u32, y as u32).unwrap().demultiply();
        Colour { r: f32::from(p.red()) / 255.0, g: f32::from(p.green()) / 255.0, b: f32::from(p.blue()) / 255.0, a: 1.0 }
    };
    let (mut checked, mut faults) = (0, Vec::new());
    for light in [false, true] {
        for (name, mut q) in pages() {
            q.set_size(across as i32);
            let disc = |on: bool| {
                let mut all = vec![middle(crate::ring::view::paint::disc(across, |t| t.raised))];
                if on {
                    all.push(middle(q.view()));
                }
                let mut ui = Ui::new(layers(all).width(Length::Fixed(across)).height(Length::Fixed(across)), Theme::new(light, ""));
                let mut pix = tiny_skia::Pixmap::new(across as u32, across as u32).unwrap();
                ui.see_through = true;
                ui.paint(&mut pix.as_mut(), 1.0);
                (ui, pix)
            };
            let (ui, pix) = disc(true);
            let (_, bare) = disc(false);
            let boxes = ui.boxes();
            for (id, kind) in ui.pressables() {
                if kind != "button" {
                    continue;
                }
                let Some((_, r, clip)) = boxes.iter().find(|b| b.0 == id) else { continue };
                if r.w < 8.0 || clip.is_some_and(|c| r.x < c.x || r.y < c.y || r.x + r.w > c.x + c.w || r.y + r.h > c.y + c.h) {
                    continue;
                }
                let (y, inside, outside) = (r.y + r.h / 2.0, r.x + r.w * 0.12, (r.x - 1.5).max(0.0));
                let best = [inside, outside].iter().map(|&x| contrast(colour_at(&pix, x, y), colour_at(&bare, x, y))).fold(0.0_f32, f32::max);
                if best < LEAST {
                    faults.push(format!("{name} ({}): {id} at ({:.0}, {y:.0}) stands {best:.2} from the disc", if light { "light" } else { "dark" }, r.x));
                }
                checked += 1;
            }
        }
    }
    assert!(checked >= 60, "only {checked} buttons were checked");
    assert!(faults.is_empty(), "{} buttons do not stand out:\n{}", faults.len(), faults.join("\n"));
}

#[test]
#[ignore]
fn shoot_ring_pages() {
    let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/shots-b".into()));
    let prefix = std::env::var("TRINDLE_SHOT_PREFIX").unwrap_or_default();
    std::fs::create_dir_all(&out).unwrap();
    for across in [340.0, 436.0, 520.0] {
        for (name, mut q) in pages() {
            q.set_size(across as i32);
            on_disc(&q, q.disc().unwrap_or(across), 24.0, 2.0, true).save_png(out.join(format!("{prefix}ring-page-{name}-{across}.png"))).unwrap();
        }
    }
}

fn pointing(q: &Quick, across: u32) -> crate::toolkit::ui::Ui<Msg> {
    use crate::toolkit::theme::Theme;
    use crate::toolkit::ui::Ui;
    let mut ui = Ui::new(q.view().width(Length::Fixed(across as f32)), Theme::new(false, ""));
    let mut pix = tiny_skia::Pixmap::new(across, across + 200).unwrap();
    ui.paint(&mut pix.as_mut(), 1.0);
    ui
}

#[test]
fn every_line_cut_short_on_every_page_shows_whole_on_pointing() {
    let (mut all, mut out) = (0, Vec::new());
    for (name, mut q) in pages().into_iter().filter(|(name, _)| !name.starts_with("notes")) {
        q.set_size(340);
        let mut ui = pointing(&q, 340);
        let (cut, unsaid) = ui.cut_unsaid();
        all += cut;
        out.extend(unsaid.into_iter().map(|(whole, label)| format!("{name}: {whole:?} shows {label:?}")));
    }
    assert!(all >= 12, "only {all} lines that can be pointed at were cut on all the pages");
    assert!(out.is_empty(), "{} of {all} cut lines do not show whole:\n{}", out.len(), out.join("\n"));
}

#[test]
fn a_thing_copied_shows_whole_on_pointing_with_its_line_breaks() {
    const LINES: &str = "Dear John Smith,\n\n    Thank you for the letter.\nYours";
    const LONG: &str = "A sentence copied from a page that runs on for a good deal longer than one row of the list of things copied";
    let item = |id: u64, text: &str, picture: Option<&str>| clipboard::Item { id, time: 0, text: text.into(), picture: picture.map(str::to_string), pinned: false };
    let mut q = Quick::with(None);
    q.panel = Some("clipboard");
    q.head = ("edit-paste-symbolic", "Clipboard");
    q.body = Body::Clip(vec![item(1, LINES, None), item(2, "Short", None), item(3, LONG, None), item(4, "", Some("1.png")), item(5, "\nTwo words\n", None)], String::new());
    q.set_size(436);
    let mut ui = pointing(&q, 436);
    let mut seen: Vec<String> = Vec::new();
    let mut x = 30.0;
    while x < 436.0 {
        let mut y = 0.0;
        while y < 636.0 {
            if let Some(label) = ui.label_over(x, y) {
                if !seen.contains(&label) {
                    seen.push(label);
                }
            }
            y += 3.0;
        }
        x += 12.0;
    }
    for whole in [LINES, LONG] {
        assert!(seen.iter().any(|l| l == whole), "{whole:?} is not among {seen:?}");
    }
    for none in ["Short", "A picture", "Two words", "\nTwo words\n"] {
        assert!(!seen.iter().any(|l| l == none), "{none:?} is a label: {seen:?}");
    }
    for name in ["Copy again", forget_one()] {
        assert!(seen.iter().any(|l| l == name), "{name:?} is not among {seen:?}");
    }
}

#[test]
#[ignore]
fn shoot_clipboard_labels() {
    use crate::toolkit::input::Input;
    use crate::toolkit::theme::Theme;
    use crate::toolkit::ui::{tip_rest, Ui};
    use crate::toolkit::widget::{layers, placed};
    let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/shots-b".into()));
    std::fs::create_dir_all(&out).unwrap();
    let letter: String = (1..=40).map(|i| format!("Line {i} of a letter to John Smith at john.smith@example.com")).collect::<Vec<_>>().join("\n");
    let texts = ["Meet at four", "A sentence copied from a page that runs on for a good deal longer than one row of the list of things copied has room for",
                 "Dear John Smith,\n\n    Thank you for the letter.\nYours", letter.as_str(), "07700 900123"];
    let items: Vec<clipboard::Item> = texts.iter().enumerate()
        .map(|(i, t)| clipboard::Item { id: i as u64, time: 0, text: t.to_string(), picture: None, pinned: i == 0 }).collect();
    for (row, name) in [(0, "clipboard-short-item"), (1, "clipboard-item-cut-on-its-line"), (2, "clipboard-item-of-a-few-lines"), (3, "clipboard-long-item-at-the-line-limit")] {
        let mut q = Quick::with(None);
        q.panel = Some("clipboard");
        q.head = ("edit-paste-symbolic", "Clipboard");
        q.body = Body::Clip(items.clone(), String::new());
        q.set_size(436);
        let (across, room, scale) = (436.0_f32, 60.0_f32, 2.0_f32);
        let side = across + 2.0 * room;
        let middle = |n: Node<Msg>| placed(n, |(w, h), (aw, ah)| ((aw - w) / 2.0, (ah - h) / 2.0));
        let theme = Theme::new(false, "");
        let px = (side * scale).round() as u32;
        let mut pix = tiny_skia::Pixmap::new(px, px).unwrap();
        pix.fill(theme.bg.to_skia());
        let mut ui = Ui::new(layers(vec![middle(crate::ring::view::paint::disc(across, |t| t.raised)), middle(q.view())])
                                 .width(Length::Fixed(side)).height(Length::Fixed(side)), theme);
        ui.see_through = true;
        ui.paint(&mut pix.as_mut(), scale);
        let x = px as f32 * 0.4;
        let mut rows: Vec<(f32, f32)> = Vec::new();
        let (mut y, mut from) = (0.0, None);
        while y < px as f32 {
            match (ui.pressable_at(x, y), from) {
                (true, None) => from = Some(y),
                (false, Some(top)) => {
                    rows.push((x, (top + y) / 2.0));
                    from = None;
                }
                _ => {}
            }
            y += 2.0;
        }
        let (x, y) = rows[row];
        let now = crate::common::test_clock::origin();
        ui.input(&Input::PointerIn { x: x / scale, y: y / scale }, now);
        ui.tick(now + tip_rest());
        pix.fill(Theme::new(false, "").bg.to_skia());
        ui.paint(&mut pix.as_mut(), scale);
        pix.save_png(out.join(format!("{name}.png"))).unwrap();
    }
}

#[test]
fn the_microphone_bar_changes_only_by_steps_it_can_show() {
    assert_eq!(heard_level(None), 0.0);
    assert_eq!(heard_level(Some(f32::NAN)), 0.0);
    assert_eq!(heard_level(Some(7.0)), 1.0);
    assert_eq!(heard_level(Some(-1.0)), 0.0);
    assert_eq!(heard_level(Some(0.5001)), heard_level(Some(0.5)));
}

#[test]
fn a_huge_copy_is_cut_for_showing_and_searching() {
    let huge = format!("start {}", "word ".repeat(1_000_000));
    let shown = preview(&huge);
    assert!(shown.chars().count() <= 2000 && shown.starts_with("start word"));
    assert_eq!(preview("one\n two\t three"), "one two three");
    assert_eq!(preview(&"x".repeat(1_000_000)).chars().count(), 2000);
}

fn with_fake_nmcli(script: &str) -> (String, String) {
    let dir = std::env::temp_dir().join(format!("trindle-nmcli-{}-{:?}", std::process::id(), std::thread::current().id()));
    std::fs::create_dir_all(&dir).unwrap();
    let fake = dir.join("nmcli");
    crate::common::test_tmp::write_program(&fake, "#!/bin/sh\necho \"$LC_ALL $*\" >> \"$LOG\"\ncase \"$*\" in\n\
        \"-t -f UUID,TYPE con show\") printf 'u1:802-11-wireless\\nu2:ethernet\\nu3:802-11-wireless\\n';;\n\
        \"-g 802-11-wireless.ssid con show uuid u1\") echo 'Home';;\n\
        \"-g 802-11-wireless.ssid con show uuid u3\") echo 'Cafe';;\n\
        \"-t -f DEVICE,TYPE dev\") printf 'wlan0:wifi\\neth0:ethernet\\n';;\nesac\n");
    let log = dir.join("log");
    let out = crate::common::test_script::program(&dir, "env").stubs(&dir)
        .env("LOG", &log).env("LC_ALL", "fr_FR.UTF-8").env("LANG", "fr_FR.UTF-8")
        .args(crate::ring::plain(&["sh", "-c", script])).output();
    let said = String::from_utf8_lossy(&out.stdout).to_string();
    let logged = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::remove_dir_all(&dir).unwrap();
    (said, logged)
}

#[test]
fn the_saved_networks_are_found_by_the_name_they_broadcast_and_nmcli_is_asked_in_english() {
    let (said, logged) = with_fake_nmcli(wifi::LOOK);
    let saved: Vec<&str> = said.lines().skip_while(|l| *l != "#saved").skip(1).take_while(|l| *l != "#near").collect();
    assert_eq!(saved, ["Home", "Cafe"], "{said}");
    assert!(logged.lines().all(|l| l.starts_with("C ")), "run in the C locale: {logged}");
}

#[test]
fn leaving_a_network_lets_go_on_each_wifi_adapter_whatever_its_connection_is_called() {
    let (_, logged) = with_fake_nmcli(super::wifi::WIFI_LEAVE);
    assert!(logged.contains("C dev disconnect wlan0") && !logged.contains("eth0"), "{logged}");
}

#[test]
fn the_wifi_password_is_typed_under_its_network_and_joining_shows_a_spinner() {
    let nets: Vec<Net> = (0..3).map(|i| Net { ssid: format!("John Smith's network {i}"), signal: 80, inuse: false, secured: true }).collect();
    let mut q = Quick::with(None);
    q.panel = Some("wifi");
    q.head = ("network-wireless-symbolic", "Wi-Fi");
    q.body = Body::Wifi(Some(true), Seen { near: nets.clone(), ..Seen::default() });
    q.wifi_connect(&nets[1].ssid, true);
    assert!(q.wifi_typing.as_ref().is_some_and(|(s, _, _)| *s == nets[1].ssid));
    let secret = |q: &Quick| q.view().said().iter().any(|w| w.starts_with("secret: "));
    assert!(secret(&q), "no password box in the list");
    q.password_typed("not it");
    q.password_done(false);
    assert!(q.wifi_typing.is_none() && q.wifi_joining.is_none(), "Cancel did not put the box away");

    q.wifi_joining = Some(nets[1].ssid.clone());
    assert!(!secret(&q), "the password box stayed while joining");
    let connects = q.view().said().iter().filter(|w| w.as_str() == "button: Connect").count();
    assert_eq!(connects, 2, "the network being joined still offered Connect instead of the spinner");
    assert!(q.wifi_busy(), "the list could move while joining");
    let said = q.view().said();
    assert!(said.iter().any(|w| w.contains("Joining John Smith's network 1")), "joining says so in words: {said:?}");
}

#[test]
fn a_notification_row_never_carries_a_tip() {
    use crate::toolkit::input::Input;
    let (_, q) = pages().into_iter().find(|(name, _)| *name == "notes").expect("the notifications page");
    let mut ui = crate::toolkit::ui::Ui::new(q.view(), crate::toolkit::theme::Theme::new(false, ""));
    ui.lay_at(400, 600);
    ui.paint(&mut tiny_skia::Pixmap::new(400, 600).unwrap().as_mut(), 1.0);
    let now = crate::common::test_clock::origin();
    for y in (60..520).step_by(10) {
        let (x, y) = (150.0, y as f32);
        ui.input(&Input::PointerIn { x, y }, now);
        ui.input(&Input::PointerMove { x, y }, now);
        let tip = ui.label_over(x, y);
        let foot = [crate::toolkit::t!("ring-quick-notes-on"), crate::toolkit::t!("ring-quick-notes-off"), crate::toolkit::t!("ring-quick-forget-all"), crate::toolkit::t!("ring-close")];
        let foot_tip = tip.as_deref().is_some_and(|t| foot.iter().any(|f| t.starts_with(f)));
        assert!(tip.as_deref().is_none_or(str::is_empty) || foot_tip, "a tip over a notification row at {y}: {tip:?}");
    }
}

#[test]
fn a_long_notification_is_shown_whole_in_a_row_that_grows_with_it() {
    let long = "All 12 steps passed and then the build kept going with a great deal more to say about each one of them, \
                far more than a single line of this page holds, and ended with the last words here: FINAL-WORDS-OF-THE-MESSAGE";
    let page = |body: &str| {
        let (_, mut q) = pages().into_iter().find(|(name, _)| *name == "notes").expect("the notifications page");
        let icon = "preferences-system-notifications-symbolic".to_string();
        q.body = Body::Notes(vec![(a_note(1, "Example", "The build", body), icon)]);
        q.set_size(340);
        q
    };
    let more = |q: &Quick| {
        let mut ui = crate::toolkit::ui::Ui::new(q.view(), crate::toolkit::theme::Theme::new(false, ""));
        ui.lay_at(340, 600);
        ui.places().into_iter().find(|(id, _, _)| id.contains("quick:notes")).map(|(_, _, most)| most).expect("the list scrolls")
    };
    let (short, whole) = (page("Done."), page(long));
    assert!(more(&whole) > more(&short) + 20.0, "the row grows with the message: {} against {}", more(&whole), more(&short));
    assert!(whole.view().said().iter().any(|s| s.contains("FINAL-WORDS-OF-THE-MESSAGE")), "the whole message is there");
}

#[test]
fn a_question_disc_is_never_under_300_points_and_a_list_on_a_disc_never_under_64() {
    use crate::toolkit::theme::Theme;
    use crate::toolkit::ui::Ui;
    use crate::toolkit::widget::{item, list, scroll};
    let q = Quick::with(None);
    for across in [200, 300, 440, 600, 900, 1400] {
        let disc = q.pop_size(across);
        assert!(disc >= 300 || disc == across, "a question's disc on a ring {across} across is {disc}");
        assert!(disc <= across, "and never wider than the page's own disc");
        assert_eq!(disc, ((across as f32 * 0.68).max(300.0).min(across as f32)) as i32, "it is 0.68 of the page's");
    }
    let rows = (0..40).map(|n| item(format!("Row {n}"))).collect();
    let mut page: Vec<Node<Msg>> = (0..14).map(|n| label(format!("Line {n}"))).collect();
    page.push(scroll("pressed-list", list(rows, None, |_| Msg::idle())).height(Length::Fixed(160.0)));
    let mut ui = Ui::new(super::on_disc(column(page).gap(ROW_GAP), Some(300.0)), Theme::new(true, "#fbc711"));
    ui.lay_at(300, 300);
    let at = ui.boxes().into_iter().find(|b| b.0.ends_with("pressed-list")).map(|b| b.1).expect("the list is laid out");
    assert!(at.h >= 64.0, "the list was squeezed to {} points", at.h);
}

#[test]
fn a_bar_card_is_as_tall_as_its_rows_need_and_no_taller_than_its_share() {
    let icon = "preferences-system-notifications-symbolic".to_string();
    let with = |n: u32, card: bool| {
        let (_, mut q) = pages().into_iter().find(|(name, _)| *name == "notes").expect("the notifications page");
        q.body = Body::Notes((0..n).map(|i| (a_note(i, "Example", "The build", "Done"), icon.clone())).collect());
        if card { q.set_card(380.0) } else { q.set_size(487) }
        let tall = crate::toolkit::ui::Ui::new(q.view(), crate::toolkit::theme::Theme::new(false, "")).natural_height(q.width.unwrap());
        (tall, q.list_height)
    };
    let (one, share) = with(1, true);
    let (three, _) = with(3, true);
    let (many, _) = with(40, true);
    let (more, _) = with(80, true);
    assert!(one < three && three < many, "{one} {three} {many}");
    assert_eq!(many, more, "past its share the list scrolls");
    assert_eq!(with(MEASURED_ROWS as u32 + 1, true).0, many, "a list too long to be measured already fills its share");
    assert!(with(MEASURED_ROWS as u32, true).0 <= many);
    assert!(many - one > share * 0.6, "one row leaves most of the share out: {one} against {many}, share {share}");
    let page = |name: &str, card: bool, said: &str| {
        let (_, mut q) = pages().into_iter().find(|(n, _)| *n == name).expect("the page");
        if card { q.set_card(380.0) } else { q.set_size(487) }
        q.said = said.into();
        crate::toolkit::ui::Ui::new(q.view(), crate::toolkit::theme::Theme::new(false, "")).natural_height(q.width.unwrap())
    };
    assert!(page("battery", true, "") < page("battery", true, "Something to say"), "the line comes with the words");
    assert_eq!(page("battery", false, ""), page("battery", false, "Something to say"), "the circle keeps the line, so nothing moves");
    let (ring_one, _) = with(1, false);
    let (ring_many, _) = with(40, false);
    assert_eq!(ring_one, ring_many, "the ring's circle has one size");
    let other = |rows: u32| {
        let (_, mut q) = pages().into_iter().find(|(name, _)| *name == "clipboard").expect("the clipboard page");
        q.body = Body::Clip((0..rows).map(|i| clipboard::Item { id: u64::from(i), time: 0, text: "Remember to bring the charger".into(), picture: None, pinned: false }).collect(), String::new());
        q.set_size(487);
        crate::toolkit::ui::Ui::new(q.view(), crate::toolkit::theme::Theme::new(false, "")).natural_height(q.width.unwrap())
    };
    assert_eq!(other(1), other(40), "the ring's other lists have one size");
}

#[test]
#[ignore]
fn shoot_the_bars_notifications_card() {
    use crate::toolkit::theme::Theme;
    use crate::toolkit::widget::card;
    let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/shots-b".into()));
    std::fs::create_dir_all(&out).unwrap();
    let icon = "preferences-system-notifications-symbolic".to_string();
    for (name, mut q) in pages().into_iter().filter(|(name, _)| ["battery", "sound", "notes-said", "wifi"].contains(name)) {
        q.set_card(380.0);
        let mut ui = crate::toolkit::ui::Ui::new(card(q.view()).width(Length::Fixed(380.0)), Theme::new(false, ""));
        let tall = ui.natural_height(380.0).ceil() as u32;
        let mut pix = tiny_skia::Pixmap::new(380, tall).unwrap();
        ui.paint(&mut pix.as_mut(), 1.0);
        pix.save_png(out.join(format!("bar-card-{name}.png"))).unwrap();
    }
    for n in [1, 2, 3, 30] {
        let (_, mut q) = pages().into_iter().find(|(name, _)| *name == "notes").expect("the notifications page");
        q.body = Body::Notes((0..n).map(|i| if n == 2 { (a_note(i, "Trindle", "Example update", "New pictures for the bar"), icon.clone()) } else { (a_note(i, "Example", "John Smith", "Okay, calling in a bit"), icon.clone()) }).collect());
        q.set_card(380.0);
        let mut ui = crate::toolkit::ui::Ui::new(card(q.view()).width(Length::Fixed(380.0)), Theme::new(false, ""));
        let tall = ui.natural_height(380.0).ceil() as u32;
        let mut pix = tiny_skia::Pixmap::new(380, tall).unwrap();
        ui.paint(&mut pix.as_mut(), 1.0);
        pix.save_png(out.join(format!("bar-notes-card-{n}.png"))).unwrap();
    }
}

fn opened(body: &str) -> (f32, Vec<(String, crate::toolkit::widget::Rect, Option<crate::toolkit::widget::Rect>)>, Quick) {
    let (_, mut q) = pages().into_iter().find(|(name, _)| *name == "notes").expect("the notifications page");
    q.body = Body::Whole(Box::new(a_note(1, "Joplin", "Scheduled task failed", body)), "preferences-system-notifications-symbolic".to_string());
    q.set_card(380.0);
    let mut ui = crate::toolkit::ui::Ui::new(crate::toolkit::widget::card(q.view()).width(Length::Shrink), crate::toolkit::theme::Theme::new(true, "#fbc711"));
    let tall = ui.natural_height(520.0);
    ui.lay_at(520, tall.ceil() as u32);
    (tall, ui.boxes(), q)
}

const OPENED_SHORT_MOST: f32 = 215.0;
const NOTES_LIST_MOST: f32 = 285.0;

const LONG_NOTE: &str = "All 12 steps passed and then the build kept going with a great deal more to say about each one of them, far more than a \
                         single line of this page holds, and ended with the last words here: FINAL-WORDS-OF-THE-MESSAGE";

#[test]
fn an_opened_notification_is_only_as_tall_as_its_words() {
    let (short, ..) = opened("\"Trindle github check\"");
    let (long, ..) = opened(LONG_NOTE);
    assert!(short <= OPENED_SHORT_MOST, "a short message makes a card {short} points tall");
    assert!(long > short + 2.0 * LINE_HEIGHT, "a long message makes it taller: {long} against {short}");
}

#[test]
fn an_opened_notifications_buttons_share_one_row_with_close_at_the_right() {
    let (_, boxes, _) = opened("\"Trindle github check\"");
    let at = |key: &str| boxes.iter().find(|b| b.0.ends_with(key)).map(|b| b.1).unwrap_or_else(|| panic!("no {key}"));
    let (back, delete, close) = (at("note-back"), at("forget-whole-1"), at("quick-close"));
    for other in [delete, close] {
        assert_eq!(back.y, other.y, "one row");
    }
    assert!(boxes.iter().any(|b| b.1.y == back.y && b.1.x > back.x && b.1.x + b.1.w < delete.x), "pin stands between back and delete");
    assert!(back.x < delete.x && delete.x + delete.w < close.x, "left to right: back, pin, delete, then close");
    let page = boxes.iter().find(|b| b.0.ends_with("note:1")).map(|b| b.1).expect("the page");
    assert!(close.x + close.w >= page.x + page.w - 4.0 * ROW_GAP, "Close is at the right edge: {close:?} in {page:?}");
    assert!(back.x <= page.x + 4.0 * ROW_GAP + 20.0, "back is at the left edge: {back:?} in {page:?}");
}

#[test]
fn an_opened_notice_that_leads_to_settings_has_more_in_settings_at_the_left() {
    let (_, plain, _) = opened("\"Trindle github check\"");
    assert!(!plain.iter().any(|b| b.0.ends_with("note-settings")));
    let (_, mut q) = pages().into_iter().find(|(name, _)| *name == "notes").expect("the notifications page");
    let note = Note { settings: "hardware".into(), ..a_note(1, "Trindle", "Security chip", "Waiting for the disk password. Until then, the chip unlocks as before.") };
    q.body = Body::Whole(Box::new(note), crate::common::icons::SETTINGS_ICON.to_string());
    q.set_card(380.0);
    let mut ui = crate::toolkit::ui::Ui::new(crate::toolkit::widget::card(q.view()).width(Length::Shrink), crate::toolkit::theme::Theme::new(true, "#fbc711"));
    let tall = ui.natural_height(520.0);
    ui.lay_at(520, tall.ceil() as u32);
    let boxes = ui.boxes();
    let at = |key: &str| boxes.iter().find(|b| b.0.ends_with(key)).map(|b| b.1).unwrap_or_else(|| panic!("no {key}"));
    let (back, more, delete, close) = (at("note-back"), at("note-settings"), at("forget-whole-1"), at("quick-close"));
    assert!(delete.y == back.y && close.y == back.y, "one row: {back:?} {delete:?} {close:?}");
    assert!(more.y < back.y + back.h && back.y < more.y + more.h, "More in Settings is on that row: {more:?} beside {back:?}");
    assert!(back.x < more.x && more.x + more.w <= delete.x && delete.x + delete.w < close.x, "left to right: back, More in Settings, pin and delete, then Close");
    let names: Vec<String> = ui.access("Notifications").nodes.iter().filter(|(_, n)| n.role() == accesskit::Role::Button).map(|(_, n)| n.label().unwrap_or("").to_string()).collect();
    assert!(names.iter().any(|n| n == "More in Settings"), "the screen reader has the button by its name: {names:?}");
}

#[test]
fn an_opened_notifications_buttons_are_as_far_below_the_words_as_the_first_notification_is_below_the_heading() {
    let (_, boxes, _) = opened("\"Trindle github check\"");
    let at = |boxes: &[(String, crate::toolkit::widget::Rect, Option<crate::toolkit::widget::Rect>)], key: &str| boxes.iter().find(|b| b.0.ends_with(key)).map(|b| b.1).unwrap_or_else(|| panic!("no {key}"));
    let (words, back) = (at(&boxes, "note:1"), at(&boxes, "note-back"));
    let below = back.y - (words.y + words.h);
    let (_, mut q) = pages().into_iter().find(|(name, _)| *name == "notes").expect("the notifications page");
    q.body = Body::Notes(vec![(a_note(0, "Joplin", "Scheduled task failed", "Done"), "preferences-system-notifications-symbolic".to_string())]);
    q.set_card(380.0);
    let mut ui = crate::toolkit::ui::Ui::new(crate::toolkit::widget::card(q.view()).width(Length::Shrink), crate::toolkit::theme::Theme::new(true, "#fbc711"));
    let tall = ui.natural_height(520.0);
    ui.lay_at(520, tall.ceil() as u32);
    let list = ui.boxes();
    let (head, row) = (at(&list, "quick-settings"), at(&list, "forget-note-0"));
    let under = row.y - (head.y + head.h);
    assert!((below - under).abs() <= 1.5, "{below} points under the words, {under} under the heading");
    assert!((crate::ring::circles::UNDER_WORDS - below).abs() <= 1.5, "the pop-up keeps {} under its words", crate::ring::circles::UNDER_WORDS);
}

#[test]
fn a_notifications_remove_shows_the_tick_when_pressed_once() {
    use crate::toolkit::ui::Ui;
    use crate::toolkit::widget::{card, Rect};
    use crate::toolkit::input::{Button, Input};
    let shot = |tree: crate::toolkit::widget::Node<Msg>, arm: bool| {
        let mut ui = Ui::new(card(tree).width(Length::Shrink), crate::toolkit::theme::Theme::new(true, "#fbc711"));
        let tall = ui.natural_height(200.0);
        ui.lay_at(200, tall.ceil() as u32);
        if arm {
            let r: Rect = ui.boxes().iter().find(|b| b.0.ends_with("forget-whole-1")).map(|b| b.1).expect("the remove button");
            let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
            let now = crate::common::test_clock::origin();
            ui.input(&Input::Press { button: Button::Left, x, y }, now);
            ui.input(&Input::Release { button: Button::Left, x, y }, now);
        }
        let mut pix = tiny_skia::Pixmap::new(200, 80).unwrap();
        ui.paint(&mut pix.as_mut(), 1.0);
        pix.data().to_vec()
    };
    let make = |icon: &str| crate::toolkit::widget::remove(icon, "Remove").key("forget-whole-1").on_press(m(|_| {}));
    let armed = shot(make(crate::common::icons::REMOVE_ICON), true);
    assert_ne!(armed, shot(make(crate::common::icons::REMOVE_ICON), false), "the first press changes the button");
    assert_eq!(armed, shot(make(crate::common::no_tick::CONFIRM_ICON), true), "armed, the button shows the tick and not the dash");
}

#[test]
fn a_long_opened_notification_is_not_cut() {
    let (_, _, q) = opened(LONG_NOTE);
    assert!(q.view().said().iter().any(|s| s.contains("FINAL-WORDS-OF-THE-MESSAGE")), "the whole message is there");
}

#[test]
fn the_notifications_pages_keep_little_room_between_their_parts() {
    let icon = "preferences-system-notifications-symbolic".to_string();
    let (_, mut q) = pages().into_iter().find(|(name, _)| *name == "notes").expect("the notifications page");
    q.body = Body::Notes((0..3).map(|i| (a_note(i, "Joplin", "Scheduled task failed", "Done"), icon.clone())).collect());
    q.set_card(380.0);
    let tall = crate::toolkit::ui::Ui::new(crate::toolkit::widget::card(q.view()).width(Length::Shrink), crate::toolkit::theme::Theme::new(true, "#fbc711")).natural_height(520.0);
    assert!(tall <= NOTES_LIST_MOST, "three notifications make a card {tall} points tall");
}

#[test]
fn the_ring_notifications_card_keeps_every_corner_inside_the_disc() {
    let icon = "preferences-system-notifications-symbolic".to_string();
    let medium = "The build has finished and everything passed, so the pictures are in the folder and ready to look at.";
    let long = LONG_NOTE.repeat(4);
    for across in [340, 436, 487, 600, 900] {
        for (name, body) in [("short", "Done."), ("medium", medium), ("long", long.as_str())] {
            for said in ["", "Copied"] {
                let (_, mut q) = pages().into_iter().find(|(n, _)| *n == "notes").expect("the notifications page");
                q.body = Body::Whole(Box::new(a_note(1, "Joplin", "Scheduled task failed", body)), icon.clone());
                q.set_size(across);
                q.said = said.into();
                let ui = crate::toolkit::ui::Ui::new(q.view(), crate::toolkit::theme::Theme::chosen());
                let (wide, tall) = (q.ring_card.get().width, ui.natural_height(across as f32));
                let corner = (wide / 2.0).hypot(tall / 2.0) + q.corner_room();
                assert!(corner <= across as f32 / 2.0 + 0.5, "{name} said {said:?} on a {across} disc: a {wide} by {tall} card has its corner {corner} from the middle");
                assert!(wide >= across as f32 * NOTE_CARD_LEAST_SHARE - 0.5, "{name} on a {across} disc: {wide} wide is under the least");
            }
        }
    }
}

#[test]
fn the_bars_card_is_measured_at_the_width_it_is_drawn() {
    let (_, mut q) = pages().into_iter().find(|(name, _)| *name == "notes").expect("the notifications page");
    q.set_card(380.0);
    assert_eq!(q.width, Some(380.0 - 2.0 * crate::toolkit::theme::sheet().card_padding));
    let code = crate::common::source::code(include_str!("../view/bar.rs"));
    assert!(code.contains("column(vec![self.quick.view()]).padding(crate::toolkit::theme::sheet().card_padding).width(Length::Fixed(style::bar_card()))"), "the card is drawn at the style sheet's width");
    let icon = "preferences-system-notifications-symbolic".to_string();
    q.body = Body::Notes((0..2).map(|i| (a_note(i, "Trindle", "Example update", "New pictures for the bar"), icon.clone())).collect());
    let mut ui = crate::toolkit::ui::Ui::new(crate::toolkit::widget::card(q.view()).width(Length::Fixed(380.0)), crate::toolkit::theme::Theme::new(false, ""));
    ui.lay_at(380, 2000);
    let (_, _, most) = ui.places().into_iter().find(|(id, _, _)| id.contains("quick:notes")).expect("the list");
    assert!(most <= 1.0, "the list holds its rows with nothing to scroll and no room left over: {most}");
}

#[test]
fn a_failed_join_says_its_cause() {
    use super::wifi::failed_words;
    let words = [failed_words("Error: Timeout expired (60 seconds)"), failed_words("Error: Connection activation failed: (8) supplicant disconnected"),
                 failed_words("Error: No network with SSID 'x' found."), failed_words("Error: other")];
    for (i, a) in words.iter().enumerate() {
        for b in &words[i + 1..] {
            assert_ne!(a, b, "each cause has its own words");
        }
    }
}
