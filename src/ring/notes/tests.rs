//! Tests of the notification circles.

use crate::toolkit::input::{Input, Keysym};

use super::*;
use crate::toolkit::ui::App;
use super::icons::{FALLBACK_ICON, named_icon};

pub(in crate::ring) fn notes_code() -> &'static str {
    static CODE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CODE.get_or_init(|| {
        let files = [include_str!("actions.rs"), include_str!("card.rs"), include_str!("icons.rs"), include_str!("keyboard.rs"), include_str!("moving.rs"), include_str!("mod.rs")];
        files.iter().map(|text| crate::common::source::code(text).split("\n#[cfg(test)]\nmod tests {").next().unwrap_or_default().replace("#[cfg(test)]\nmod tests;\n", "")).collect::<Vec<_>>().join("\n")
    })
}
use crate::toolkit::input::{Button, Mods};
use crate::toolkit::theme::Theme;
use crate::toolkit::ui::Ui;

fn content(title: &str, body: &str) -> Content {
    Content {
        icons: vec!["drive-removable-media-symbolic".into()], title: title.into(), body: body.into(), id: 1,
        handoff: String::new(), drive: String::new(), allow: String::new(), clicker: false, settings: String::new(), why: String::new(),
    }
}

fn card(many: bool, hover: bool) -> Card {
    card_with(Buttons { many, extra: None }, hover, content("Backup finished", "Everything was copied."))
}

fn card_with(buttons: Buttons, hover: bool, content: Content) -> Card {
    let d = Shape::square(260.0, circles::TEXT);
    Card {
        lp: crate::toolkit::event::Loop::new(), notes: Weak::new(), content,
        look: Look { shape: d, at: (0.0, 0.0), fading: None, face: Face::Note, buttons, hover, pinned: false, hot: None, copied: false, moving: false },
        inside: Cell::new(false), on: Cell::new(None), grab: 0, press: Rc::new(Cell::new(0)), last: Cell::new((0.0, 0.0)),
    }
}

fn spot(c: &Card, act: Act) -> (f32, f32) {
    let p = circles::parts(c.look.face, c.look.buttons, Sizes::sheet(), c.look.shape).into_iter().find(|p| p.act == act).unwrap();
    (p.at.x + p.at.w / 2.0, p.at.y + p.at.h / 2.0)
}

#[test]
fn the_screen_reader_hears_the_words_of_the_notification() {
    let c = content("Stick is ready", "John Smith's photos");
    assert_eq!(c.said(), "Stick is ready. John Smith's photos");
    assert_eq!(content("Battery at 10%", "").said(), "Battery at 10%");
}

#[test]
fn a_click_that_cannot_go_anywhere_says_why_in_the_circle_itself() {
    let mut c = content("Message from John Smith", "Hello there");
    assert_eq!(c.said(), "Message from John Smith. Hello there");
    c.why = crate::ring::note_goes::no_program().into();
    assert_eq!(c.said(), "Message from John Smith. No program found");
    assert_eq!(c.shown(), "No program found");
    assert!(c.whole().contains("Hello there"), "Copy still gives what the program sent");
}

#[test]
fn a_notification_is_one_picture_that_fills_its_window() {
    let k = card(false, false);
    let d = k.look.shape.h as u32;
    let mut ui = Ui::new(k.view(), Theme::new(false, ""));
    let mut pix = tiny_skia::Pixmap::new(d, d).unwrap();
    ui.paint(&mut pix.as_mut(), 1.0);
    let r = d as f32 / 2.0;
    let centre = pix.pixel(r as u32, r as u32).unwrap();
    assert!(centre.alpha() > 0, "the middle of it is painted");
}

#[test]
fn a_notification_in_a_bigger_window_takes_the_pointer_where_it_is_drawn() {
    let mut c = card(false, false);
    c.look.at = (100.0, 40.0);
    assert_eq!(c.intercept(&Input::PointerIn { x: 50.0, y: 20.0 }, false), None, "the window's room round it is not it");
    assert_eq!(c.intercept(&Input::PointerMove { x: 102.0, y: 42.0 }, false), Some(Msg::At { inside: true, hot: None }), "its own corner is");
    assert_eq!(c.on_card(102.0, 42.0), (2.0, 2.0));
}

#[test]
fn a_window_in_the_column_is_held_to_its_start_and_covers_where_its_notification_is_going() {
    let d = |w, h| Shape { w, h, words: circles::TEXT };
    let now = Room::of((900.0, 500.0), d(160.0, 160.0));
    let end = Room::of((900.0, 380.0), d(160.0, 160.0));
    let anchor = (1060.0, 700.0);
    let room = room_for(now, Some(end), Some(anchor), None, false);
    assert_eq!(room, Room { x: 900.0, y: 380.0, w: 160.0, h: 320.0 }, "from where it is going down to the column's start");
    let held = room_for(Room::of((900.0, 440.0), d(160.0, 160.0)), Some(end), Some(anchor), Some(room), false);
    assert_eq!(held, room, "while anything moves it never shrinks step by step");
    assert_eq!(room_for(now, Some(end), Some(anchor), Some(room), true), now, "one held by the pointer is just itself");
    let moved = room_for(now, None, None, None, false);
    assert_eq!(moved, now, "one moved out of the column is held to nothing else");
}

#[test]
fn pointing_on_a_notification_brings_the_buttons_and_off_its_outline_does_not() {
    let c = card(false, false);
    let d = c.look.shape.h;
    assert_eq!(c.intercept(&Input::PointerIn { x: 2.0, y: 2.0 }, false), Some(Msg::At { inside: true, hot: None }), "a notification is a rectangle: its corner is on it");
    assert!(c.inside.get());
    assert_eq!(c.intercept(&Input::PointerMove { x: d + 5.0, y: 2.0 }, false), Some(Msg::At { inside: false, hot: None }), "off it is not");
    assert_eq!(c.intercept(&Input::PointerOut, false), None);
}

const WITH_EVERYTHING: Buttons = Buttons { many: true, extra: Some(Act::Drive) };

fn drive() -> Content {
    Content { drive: "/org/freedesktop/UDisks2/block_devices/sdb1".into(), ..content("Stick is ready", "John Smith's photos") }
}

fn tab() -> Input {
    key(Keysym::Tab, false)
}

fn key(sym: Keysym, shift: bool) -> Input {
    Input::Key { sym, text: None, mods: Mods { shift, ..Default::default() }, repeat: false }
}

fn click(button: Button, x: f32, y: f32) -> (Input, Input) {
    (Input::Press { button, x, y }, Input::Release { button, x, y })
}

fn laid(c: &Card) -> Ui<Msg> {
    let mut ui = Ui::new(c.view(), Theme::new(false, ""));
    ui.lay_at(c.look.shape.w as u32, c.look.shape.h as u32);
    ui
}

#[test]
fn a_press_and_release_on_a_button_is_the_buttons_own_and_the_circle_does_not_act_twice() {
    let c = card_with(WITH_EVERYTHING, true, drive());
    c.inside.set(true);
    let mut ui = laid(&c);
    let now = crate::common::test_clock::origin();
    for act in [Act::Close, Act::Pin, Act::Snooze, Act::Copy, Act::Drive, Act::ClearAll] {
        let (x, y) = spot(&c, act);
        assert_eq!(c.intercept(&Input::PointerMove { x, y }, false), Some(Msg::At { inside: true, hot: Some(act) }));
        let (down, up) = click(Button::Left, x, y);
        assert_eq!(c.intercept(&down, false), None);
        assert_eq!(c.intercept(&up, false), None);
        ui.input(&Input::PointerMove { x, y }, now);
        assert!(ui.input(&down, now).messages.is_empty());
        assert_eq!(ui.input(&up, now).messages, vec![Msg::Act(act)], "{act:?}");
    }
    let ((px, py), (cx, cy)) = (spot(&c, Act::Pin), spot(&c, Act::Close));
    ui.input(&click(Button::Left, px, py).0, now);
    assert!(ui.input(&click(Button::Left, cx, cy).1, now).messages.is_empty());
    let r = c.look.shape.h / 2.0;
    let (down, up) = click(Button::Left, r, r * 0.7);
    ui.input(&down, now);
    assert_eq!(ui.input(&up, now).messages, vec![Msg::Act(Act::Open)]);
}

#[test]
fn at_rest_a_notification_already_has_its_buttons_and_pointing_only_adds_labels() {
    let k = Sizes::sheet();
    let acts = |b: Buttons| -> Vec<Act> { circles::parts(Face::Note, b, k, Shape::square(k.across, circles::TEXT)).iter().map(|p| p.act).filter(|a| *a != Act::Open).collect() };
    let many = Buttons { many: true, extra: None };
    assert_eq!(acts(many), vec![Act::Pin, Act::Snooze, Act::Copy, Act::ClearAll, Act::Close]);
    assert_eq!(acts(Buttons { many: false, extra: None }), vec![Act::Pin, Act::Snooze, Act::Copy, Act::Close]);
    assert_eq!(acts(Buttons { many: false, extra: Some(Act::Drive) }), vec![Act::Pin, Act::Snooze, Act::Copy, Act::Drive, Act::Close]);
    assert_eq!(acts(Buttons { many: true, extra: Some(Act::Allow) }), vec![Act::Pin, Act::Snooze, Act::Copy, Act::Allow, Act::ClearAll, Act::Close]);
    assert_eq!((drive().extra(), content("A", "b").extra()), (Some(Act::Drive), None));
    assert_eq!(Content { allow: "example-plugin".into(), ..content("A", "b") }.extra(), Some(Act::Allow));
}

#[test]
fn a_notice_that_leads_to_settings_has_more_in_settings_beside_the_rest() {
    let k = Sizes::sheet();
    let leads = Content { settings: "hardware".into(), ..content("Security chip", "Waiting for the disk password. Until then, the chip unlocks as before.") };
    assert_eq!(leads.extra(), Some(Act::Settings));
    let acts: Vec<Act> = circles::parts(Face::Note, Buttons { many: false, extra: leads.extra() }, k, Shape::square(k.across, circles::TEXT)).iter().map(|p| p.act).filter(|a| *a != Act::Open).collect();
    assert_eq!(acts, vec![Act::Pin, Act::Snooze, Act::Copy, Act::Settings, Act::Close]);
    assert_eq!(Act::Settings.name(false, false), "More in Settings");
    assert_eq!(leads.said(), "Security chip. Waiting for the disk password. Until then, the chip unlocks as before.", "what the screen reader is told as it arrives");
    let c = card_with(Buttons { many: false, extra: leads.extra() }, true, leads);
    let mut ui = laid(&c);
    assert_eq!(ui.label_at("circle-Settings").as_deref(), Some("More in Settings"));
    let names: Vec<String> = ui.access("Notification").nodes.iter().filter(|(_, n)| n.role() == accesskit::Role::Button).map(|(_, n)| n.label().unwrap_or("").to_string()).collect();
    assert_eq!(names, vec!["Security chip. Waiting for the disk password. Until then, the chip unlocks as before.", "Pin", "Snooze", "Copy message", "More in Settings", "Close"]);
    let now = crate::common::test_clock::origin();
    let (x, y) = spot(&c, Act::Settings);
    let (down, up) = click(Button::Left, x, y);
    ui.input(&Input::PointerMove { x, y }, now);
    ui.input(&down, now);
    assert_eq!(ui.input(&up, now).messages, vec![Msg::Act(Act::Settings)], "a press on the button is the button's own");
}

#[test]
fn every_part_of_a_notification_is_named_for_the_screen_reader_and_reached_and_pressed_by_keys() {
    use accesskit::Role;
    let c = card_with(WITH_EVERYTHING, true, drive());
    let mut ui = laid(&c);
    let tree = ui.access("Notification");
    let names: Vec<String> = tree.nodes.iter().filter(|(_, n)| n.role() == Role::Button).map(|(_, n)| n.label().unwrap_or("").to_string()).collect();
    assert_eq!(names, vec!["Stick is ready. John Smith's photos", "Pin", "Snooze", "Copy message", "Open", "Remove all", "Close"], "the message whole, then each button");
    let now = crate::common::test_clock::origin();
    let order = [Act::Open, Act::Pin, Act::Snooze, Act::Copy, Act::Drive, Act::ClearAll, Act::Close];
    for (i, act) in order.iter().enumerate() {
        assert!(ui.input(&tab(), now).messages.is_empty());
        let press = if i % 2 == 0 { Keysym::space } else { Keysym::Return };
        assert_eq!(ui.input(&key(press, false), now).messages, vec![Msg::Act(*act)], "{act:?}");
    }
    ui.input(&tab(), now);
    assert_eq!(ui.input(&key(Keysym::space, false), now).messages, vec![Msg::Act(Act::Open)]);
    ui.input(&key(Keysym::ISO_Left_Tab, true), now);
    assert_eq!(ui.input(&key(Keysym::space, false), now).messages, vec![Msg::Act(Act::Close)]);
    assert_eq!(ui.input(&key(Keysym::Escape, false), now).messages, vec![Msg::Leave]);
}

#[test]
fn the_clicking_helpers_keep_and_switch_off_are_pressed_by_a_click_or_by_keys() {
    use accesskit::Role;
    let notice = Content { clicker: true, ..content("Clicking aid on", "") };
    assert_eq!(notice.extra(), Some(Act::TurnOff));
    assert_eq!(notice.said(), "Clicking aid on");
    let c = card_with(Buttons { many: false, extra: notice.extra() }, false, notice);
    let mut ui = laid(&c);
    let names: Vec<String> = ui.access("Notification").nodes.iter().filter(|(_, n)| n.role() == Role::Button).map(|(_, n)| n.label().unwrap_or("").to_string()).collect();
    for name in ["Keep", "Switch off"] {
        assert!(names.iter().any(|n| n == name), "{name}: {names:?}");
    }
    let now = crate::common::test_clock::origin();
    for act in [Act::Keep, Act::TurnOff] {
        let mut ui = laid(&c);
        let (x, y) = spot(&c, act);
        let (down, up) = click(Button::Left, x, y);
        ui.input(&Input::PointerMove { x, y }, now);
        ui.input(&down, now);
        assert_eq!(ui.input(&up, now).messages, vec![Msg::Act(act)], "a click did not press {act:?}");
    }
    for _ in [Act::Open, Act::Pin, Act::Snooze, Act::Copy, Act::Keep] {
        ui.input(&tab(), now);
    }
    assert_eq!(ui.input(&key(Keysym::space, false), now).messages, vec![Msg::Act(Act::Keep)], "the keyboard did not reach Keep");
    ui.input(&tab(), now);
    assert_eq!(ui.input(&key(Keysym::space, false), now).messages, vec![Msg::Act(Act::TurnOff)], "the keyboard did not reach Switch off");
}

#[test]
fn the_keyboard_lands_on_close_when_a_notification_is_given_it() {
    let mut c = card_with(Buttons { many: false, extra: None }, true, content("Backup finished", "Done."));
    c.grab = 1;
    let mut ui = laid(&c);
    let now = crate::common::test_clock::origin();
    assert_eq!(ui.input(&key(Keysym::space, false), now).messages, vec![Msg::Act(Act::Close)], "Close, with no Tab first");
    c.look.face = Face::Snooze;
    c.grab = 2;
    let mut ui = laid(&c);
    let tree = ui.access("Notification");
    let names: Vec<String> = tree.nodes.iter().filter(|(_, n)| n.role() == accesskit::Role::Button).map(|(_, n)| n.label().unwrap_or("").to_string()).collect();
    assert_eq!(names[1..], ["Snooze for 10 minutes", "Snooze for 1 hour", "Snooze for 6 hours", "Snooze until morning", "Back to the message"]);
    assert_eq!(ui.input(&key(Keysym::space, false), now).messages, vec![Msg::Act(Act::Pick(circles::Snooze::Minutes10))]);
}

#[test]
fn pointing_on_a_button_names_it() {
    let c = card_with(WITH_EVERYTHING, true, drive());
    let mut ui = laid(&c);
    for (act, name) in [(Act::Close, "Close"), (Act::Pin, "Pin"), (Act::Snooze, "Snooze"), (Act::Copy, "Copy message"), (Act::Drive, "Open"), (Act::ClearAll, "Remove all")] {
        assert_eq!(ui.label_at(&format!("circle-{act:?}")).as_deref(), Some(name));
    }
    assert_eq!(ui.label_at("circle-message"), None, "the message needs no label repeating it");
}

#[test]
fn a_circle_can_be_copied_by_its_button_by_ctrl_and_c_and_by_a_right_click() {
    let c = card(false, true);
    assert_eq!(c.content.whole(), "Backup finished\nEverything was copied.");
    assert_eq!(content("Code", "").whole(), "Code");
    let ctrl_c = Input::Key { sym: Keysym::c, text: None, mods: Mods { ctrl: true, ..Default::default() }, repeat: false };
    assert_eq!(c.intercept(&ctrl_c, true), Some(Msg::Act(Act::Copy)));
    let plain_c = Input::Key { sym: Keysym::c, text: None, mods: Default::default(), repeat: false };
    assert_eq!(c.intercept(&plain_c, true), None);
    let mut ui = laid(&c);
    let r = c.look.shape.h / 2.0;
    let (down, up) = click(Button::Right, r, r * 0.7);
    let (a, b) = (ui.input(&down, crate::common::test_clock::origin()), ui.input(&up, crate::common::test_clock::origin()));
    assert!(a.redraw || b.redraw, "a right click on the message offers a menu");
    let name = |copied| Act::Copy.name(false, copied);
    assert_eq!((name(false).as_str(), name(true).as_str()), ("Copy message", "Copied"));
}

#[test]
fn a_pin_made_on_the_circle_or_in_the_list_is_the_same_pin_in_both() {
    let stack = Rc::new(RefCell::new(Stack::new(Sizes::sheet(), 0)));
    notify::say_here("Backup finished", "Done.");
    let id = notify::list()[0].id;
    stack.borrow_mut().add(id, 0, 0);
    let there = stack.clone();
    notify::on_pinned(move |n, pinned| {
        there.borrow_mut().set_pin(n, pinned, 0);
    });
    let in_list = || notify::list().iter().find(|n| n.id == id).is_some_and(|n| n.pinned);
    let pinned = stack.borrow_mut().toggle_pin(id, 0);
    notify::set_pinned(id, pinned);
    assert!(stack.borrow().pinned(id) && in_list(), "pinned on the circle: pinned in the list");
    let pinned = stack.borrow_mut().toggle_pin(id, 0);
    notify::set_pinned(id, pinned);
    assert!(!stack.borrow().pinned(id) && !in_list());
    notify::set_pinned(id, true);
    assert!(stack.borrow().pinned(id) && in_list(), "pinned in the list: pinned on the circle");
    notify::set_pinned(id, true);
    assert!(stack.borrow().pinned(id), "the same pin again changes nothing");
    notify::set_pinned(id, false);
    assert!(!stack.borrow().pinned(id) && !in_list());
}

fn pinned_card() -> Card {
    let mut c = card(false, true);
    c.look.pinned = true;
    c
}

fn moving_card() -> Card {
    let mut c = pinned_card();
    c.look.moving = true;
    c
}

fn alt(sym: Keysym) -> Input {
    Input::Key { sym, text: None, mods: Mods { alt: true, ..Default::default() }, repeat: false }
}

#[test]
fn holding_a_pinned_circle_shorter_than_the_time_does_nothing() {
    let c = pinned_card();
    let (down, up) = click(Button::Left, 40.0, 40.0);
    assert_eq!(c.intercept(&down, false), None);
    let token = c.press.get();
    assert!(c.press.get() == token, "still held");
    assert_eq!(c.intercept(&up, false), None);
    assert!(c.press.get() != token, "let go before the time: the hold finds it is not that press");
    c.intercept(&down, false);
    let token = c.press.get();
    c.intercept(&Input::PointerOut, false);
    assert!(c.press.get() != token, "the pointer leaving ends it too");
    c.intercept(&Input::Press { button: Button::Right, x: 5.0, y: 5.0 }, false);
    let after_right = c.press.get();
    c.intercept(&down, false);
    assert_eq!(c.press.get(), after_right.wrapping_add(1), "the left press starts one");
    let token = c.press.get();
    c.intercept(&Input::Press { button: Button::Right, x: 5.0, y: 5.0 }, false);
    assert!(c.press.get() != token, "any other press ends it");
}

#[test]
fn a_circle_that_is_not_pinned_starts_no_hold_and_its_move_keys_say_why() {
    let c = card(false, true);
    let before = c.press.get();
    c.intercept(&Input::Press { button: Button::Left, x: 40.0, y: 40.0 }, false);
    assert_eq!(c.press.get(), before.wrapping_add(1), "a press only ends: no hold is begun for it");
    assert_eq!(c.intercept(&alt(Keysym::Left), false), Some(Msg::Nudge { right: -1, down: 0 }));
}

#[test]
fn a_held_circle_follows_the_pointer_is_dropped_by_release_and_escape_puts_it_back() {
    let c = moving_card();
    assert_eq!(c.intercept(&Input::PointerMove { x: 90.0, y: 70.0 }, false), Some(Msg::Drag { x: 90.0, y: 70.0 }));
    assert_eq!(c.intercept(&Input::Release { button: Button::Left, x: 90.0, y: 70.0 }, false), Some(Msg::Drop));
    assert_eq!(c.intercept(&key(Keysym::Escape, false), false), Some(Msg::PutBack));
    let (x, y) = spot(&c, Act::Close);
    let (down, _) = click(Button::Left, x, y);
    assert!(matches!(c.intercept(&down, false), Some(Msg::Drag { .. })), "nothing reaches its buttons while held");
    assert_eq!(c.intercept(&key(Keysym::Tab, false), false), None);
    assert!(matches!(c.intercept(&Input::Scroll { x: 1.0, y: 1.0, steps: true }, false), Some(Msg::Drag { .. })));
}

#[test]
fn the_compositor_taking_up_a_move_is_heard_whether_or_not_the_circle_is_held() {
    assert_eq!(moving_card().intercept(&Input::Placed, false), Some(Msg::Placed));
    assert_eq!(pinned_card().intercept(&Input::Placed, false), Some(Msg::Placed));
}

#[test]
fn alt_and_the_arrows_move_a_circle_by_keys() {
    let c = pinned_card();
    assert_eq!(c.intercept(&alt(Keysym::Left), false), Some(Msg::Nudge { right: -1, down: 0 }));
    assert_eq!(c.intercept(&alt(Keysym::Right), false), Some(Msg::Nudge { right: 1, down: 0 }));
    assert_eq!(c.intercept(&alt(Keysym::Up), false), Some(Msg::Nudge { right: 0, down: -1 }));
    assert_eq!(c.intercept(&alt(Keysym::Down), false), Some(Msg::Nudge { right: 0, down: 1 }));
}

#[test]
fn the_hold_time_and_the_step_are_the_style_sheets_and_held_to_safe_limits() {
    let s = theme::sheet();
    assert!((1000.0..=4000.0).contains(&s.circle_hold) && (8.0..=96.0).contains(&s.circle_step));
    assert_eq!(s.circle_hold, 2000.0);
}

#[test]
fn a_window_is_held_to_the_two_edges_of_its_corner_and_slides_with_its_margins() {
    let screen = (1280.0f32, 800.0f32);
    let (x, y, d) = (1280.0 - 16.0 - 160.0, 800.0 - 16.0 - 160.0, Shape::square(160.0, circles::TEXT));
    assert_eq!(Notes::margins(Corner::BottomRight, screen, (x, y, d)), [0, 16, 16, 0]);
    assert_eq!(Notes::margins(Corner::BottomLeft, screen, (16.0, y, d)), [0, 0, 16, 16]);
    assert_eq!(Notes::margins(Corner::TopLeft, screen, (16.0, 16.0, d)), [16, 0, 0, 16]);
    assert_eq!(Notes::margins(Corner::TopRight, screen, (x, 16.0, d)), [16, 16, 0, 0]);
    assert_eq!(Notes::margins(Corner::BottomRight, screen, (x, y - 172.0, d)), [0, 16, 188, 0]);
}

#[test]
fn a_notification_draws_only_pairs_the_table_holds() {
    use crate::toolkit::theme::drawn;
    drawn::none(drawn::in_every_look("a notification circle window", 2, || {
        let scenes: [(&str, Face, Buttons, bool, usize, bool); 6] = [
            ("at rest", Face::Note, WITH_EVERYTHING, false, 0, false),
            ("pointed", Face::Note, WITH_EVERYTHING, true, 0, false),
            ("ring on a button", Face::Note, WITH_EVERYTHING, true, 3, false),
            ("copied", Face::Note, Buttons { many: false, extra: None }, true, 0, true),
            ("snooze choices", Face::Snooze, WITH_EVERYTHING, true, 0, false),
            ("ring on a choice", Face::Snooze, WITH_EVERYTHING, true, 2, false),
        ];
        for (state, face, buttons, hover, tabs, copied) in scenes {
            let mut c = card_with(buttons, hover, drive());
            c.look.face = face;
            c.look.copied = copied;
            c.look.shape = Shape::square(200.0, circles::TEXT);
            let side = c.look.shape.h as u32;
            let mut ui = Ui::new(c.view(), Theme::chosen());
            ui.see_through = true;
            let mut pix = tiny_skia::Pixmap::new(side, side).unwrap();
            ui.paint(&mut pix.as_mut(), 1.0);
            for _ in 0..tabs {
                ui.input(&tab(), crate::common::test_clock::origin());
            }
            drawn::page(state);
            ui.paint(&mut pix.as_mut(), 1.0);
        }
    }));
}

#[test]
fn a_program_can_name_only_a_picture_as_its_icon() {
    let note = |icon: &str| Note { id: 1, app: String::new(), icon: icon.into(), desktop: String::new(), summary: String::new(), body: String::new(),
        at: crate::common::clock::Local::at(crate::common::test_clock::unix()), urgent: false, pinned: false, handoff: String::new(), drive: String::new(), allow: String::new(), clicker: false, settings: String::new() };
    assert_eq!(named_icon(&note("file:///usr/share/pixmaps/My%20Pic.PNG")), "/usr/share/pixmaps/My Pic.PNG");
    assert_eq!(named_icon(&note("file:///home/john/.ssh/id_ed25519")), FALLBACK_ICON);
    assert_eq!(named_icon(&note("/etc/shadow")), FALLBACK_ICON);
    assert_eq!(named_icon(&note("/usr/share/pixmaps/a.svg")), "/usr/share/pixmaps/a.svg");
    assert_eq!(named_icon(&note("mail-unread")), "mail-unread");
    assert_eq!(named_icon(&note("")), FALLBACK_ICON);
}

#[test]
fn the_corner_setting_is_read_again_only_when_a_second_has_passed() {
    assert!(corner_due(0, CORNER_LOOK_MS) && corner_due(5_000, 5_000 + CORNER_LOOK_MS));
    assert!(!corner_due(5_000, 5_000) && !corner_due(5_000, 5_000 + CORNER_LOOK_MS - 1));
    assert!(corner_due(5_000, 4_000), "a clock that went back reads it");
}

#[test]
fn a_notification_never_carries_a_tip_even_when_its_message_is_cut() {
    let long = "John Smith wrote a very long message that cannot possibly fit in the circle however big it grows, and then went on and on past every limit of any screen at all, again and again.";
    for (hot, body) in [(false, "Short"), (true, "Short"), (true, long)] {
        let c = card_with(WITH_EVERYTHING, hot, content("Message from John Smith", body));
        let mut ui = laid(&c);
        let side = c.look.shape.h as u32;
        ui.paint(&mut tiny_skia::Pixmap::new(side, side).unwrap().as_mut(), 1.0);
        let now = crate::common::test_clock::origin();
        let mid = c.look.shape.h / 2.0;
        for y in [mid * 0.6, mid, mid * 1.2] {
            ui.input(&Input::PointerIn { x: mid, y }, now);
            ui.input(&Input::PointerMove { x: mid, y }, now);
            let tip = ui.label_over(mid, y);
            assert!(tip.as_deref().is_none_or(str::is_empty), "a tip on the circle's message ({hot}, {body:.12}): {tip:?}");
        }
    }
}

#[test]
fn every_notification_opens_on_the_screen_its_place_was_worked_out_for() {
    let names = vec!["DP-1".to_string(), "HDMI-A-1".to_string()];
    let places = [[0, 0, 2560, 1440], [2560, 0, 1920, 1080]];
    assert_eq!(note_screen(&names, &places), (Some("DP-1".to_string()), (2560.0, 1440.0)), "the first screen, by name, with its own size");
    assert_eq!(note_screen(&names, &places[..1]).0, None, "names and sizes out of step name none");
    let code = notes_code();
    let open = &code[code.find("fn open_window(").unwrap()..];
    let open = &open[..open.find("\n    }\n").unwrap()];
    assert!(open.contains("name: NAME.into(), screen });") && open.contains("note_screen("), "the window is opened on that screen, never left to the compositor");
    let measured = &code[code.find("fn screen(&self)").unwrap()..];
    assert!(measured[..measured.find("\n    }\n").unwrap()].contains("note_screen("), "and its place is worked out on that same screen");
}
