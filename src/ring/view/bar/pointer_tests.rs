//! The pointer on the bar's icons and the pictures it raises, with the real faces.

use super::*;
use crate::common::test_clock;
use crate::ring::stand::{self, Desk, Stand, SCREEN, SCREENS};
use crate::ring::view::panel::Ring;
use crate::toolkit::event::Loop;
use crate::toolkit::input::Button;
use crate::toolkit::ui::{App, Ui};
use crate::toolkit::window::Display;

struct Bench {
    lp: Loop,
    ring: Rc<Ring>,
    strips: Vec<Hand>,
    asked: Rc<RefCell<Vec<Do>>>,
    asks: usize,
    desk: Stand,
}

struct Hand {
    face: Face,
    ui: Ui<Msg>,
}

impl Hand {
    fn new(face: Face) -> Hand {
        let ui = Ui::new(face.view(), super::super::app::look());
        let mut hand = Hand { face, ui };
        hand.draw();
        hand.draw();
        hand
    }

    fn draw(&mut self) {
        let mut pix = tiny_skia::Pixmap::new(SCREEN.0 as u32, strip_height()).unwrap();
        self.ui.set_view(self.face.view());
        self.ui.paint(&mut pix.as_mut(), 1.0);
    }

    fn feed(&mut self, input: Input) {
        let mut messages: Vec<Msg> = self.face.intercept(&input, false).into_iter().collect();
        if messages.is_empty() {
            messages = self.ui.input(&input, test_clock::origin()).messages;
        }
        if let Some(place) = self.ui.take_pressed() {
            self.face.pressed(place);
        }
        for m in messages {
            if !self.face.unchanged(&m) {
                self.face.update(m);
            }
        }
        self.draw();
    }

    fn place(&mut self, name: &str) -> Rect {
        let tree = self.ui.access("Bar");
        let found = tree.nodes.iter().find(|(_, p)| p.label() == Some(name)).and_then(|(_, p)| p.bounds());
        let b = found.unwrap_or_else(|| panic!("no button called {name}"));
        Rect { x: b.x0 as f32, y: b.y0 as f32, w: (b.x1 - b.x0) as f32, h: (b.y1 - b.y0) as f32 }
    }

    fn rest_on(&mut self, name: &str) -> (f32, f32) {
        let r = self.place(name);
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        self.feed(Input::PointerMove { x, y });
        (x, y)
    }

    fn click(&mut self, (x, y): (f32, f32)) {
        self.feed(Input::Press { button: Button::Left, x, y });
        self.feed(Input::Release { button: Button::Left, x, y });
    }
}

impl Bench {
    fn new(desk: Stand, titles: bool) -> Bench {
        let lp = Loop::new();
        let display = Display::connect(&lp, || {}).expect("the stand-in desktop");
        let windows = Windows::start(&lp);
        let asked: Rc<RefCell<Vec<Do>>> = Rc::default();
        let heard = asked.clone();
        let tell = lp.post(move |d| heard.borrow_mut().push(d));
        let ctx = Ctx::new(lp.clone(), display, None, None, tell);
        let ring = Ring::start(&ctx, windows.clone());
        ring.use_popups(true);
        ring.set_bars(SCREENS.map(|s| Some(s.to_string())).to_vec());
        let strips = SCREENS.map(|s| {
            let mut face = strip_face(&ctx, windows.clone(), Some(s.to_string()));
            face.bar.titles = titles;
            Hand::new(face)
        }).into();
        Bench { lp, ring, strips, asked, asks: 0, desk }
    }

    fn turn(&mut self) {
        let quit = self.lp.clone();
        self.lp.after(std::time::Duration::ZERO, move || quit.quit());
        self.lp.run();
        for d in std::mem::take(&mut *self.asked.borrow_mut()) {
            match d {
                Do::Pictures(key, x, w) => {
                    self.asks += 1;
                    self.ring.pictures(key, x, w);
                }
                Do::Over(over, x, w) => self.ring.over(over, x, w),
                Do::Face(f) => self.ring.change(f),
                Do::FaceIf(f) => self.ring.change_if(f),
                Do::CloseRing => self.ring.close(),
                Do::PopupGone => self.ring.popup_gone(),
                _ => {}
            }
        }
    }

    fn settle(&mut self) {
        (0..6).for_each(|_| self.turn());
    }

    fn until(&mut self, what: &str, mut done: impl FnMut(&mut Bench) -> bool) {
        let came = test_clock::until(test_clock::TURNS, || {
            self.turn();
            done(self)
        });
        assert!(came, "never: {what}");
    }

    fn popup<R: 'static>(&self, look: impl FnOnce(&mut Face) -> R + 'static) -> R {
        let said = Rc::new(RefCell::new(None));
        let says = said.clone();
        self.ring.change_if(Box::new(move |f| {
            *says.borrow_mut() = Some(look(f));
            false
        }));
        let said = said.borrow_mut().take();
        said.expect("the pop-up's face")
    }

    fn pictured(&self) -> Vec<String> {
        if !self.ring.is_open() {
            return Vec::new();
        }
        self.popup(|f| {
            let key = f.bar.pictures.clone().unwrap_or_default();
            f.windows.as_ref().map_or_else(Vec::new, |ws| ws.windows().into_iter().filter(|w| key.contains(&w.handle)).map(|w| w.title).collect())
        })
    }

    fn rest_on(&mut self, name: &str) -> (f32, f32) {
        let at = self.strips[0].rest_on(name);
        self.settle();
        at
    }

    fn click(&mut self, at: (f32, f32)) {
        self.strips[0].click(at);
        self.settle();
    }

    fn move_to(&mut self, x: f32, y: f32) {
        self.strips[0].feed(Input::PointerMove { x, y });
        self.settle();
    }

    fn ask_afresh(&mut self) {
        self.popup(|f| { let turn = f.live.turn(); f.snap(turn) });
        self.settle();
    }

    fn opened(&self) -> usize {
        self.desk.ask(|d| d.opened)
    }

    fn copies_waited_for(&mut self, n: usize) {
        self.until("the copies asked for", |b| b.desk.ask(|d| d.waiting.len()) == n);
    }
}

const THREE: [(&str, &str); 3] = [("Inbox", "example-mail"), ("Draft", "example-mail"), ("Letter", "example-words")];

macro_rules! on_the_bar {
    ($(#[$said:meta])* $name:ident, $windows:expr, titles $titles:expr, $test:expr) => {
        $(#[$said])*
        #[test]
        fn $name() {
            stand::alone(module_path!(), stringify!($name), &$windows, |desk| {
                let test: fn(&mut Bench) = $test;
                test(&mut Bench::new(desk, $titles));
            });
        }
    };
}

on_the_bar!(a_click_on_a_window_button_puts_its_pictures_away_until_the_pointer_comes_back, THREE, titles true, |b| {
    let (x, y) = b.rest_on("Letter");
    assert_eq!((b.asks, b.pictured()), (1, vec!["Letter".to_string()]), "resting on it raises its picture");
    b.click((x, y));
    b.until("the pictures gone", |b| !b.ring.is_open());
    assert_eq!(b.desk.ask(|d| d.raised.clone()), ["Letter"], "the click brings the window forward");
    for step in 1..4 {
        b.move_to(x + step as f32, y);
    }
    assert_eq!((b.asks, b.ring.is_open()), (1, false), "moving about on the button asks for nothing more");
    b.rest_on("Inbox");
    b.rest_on("Letter");
    assert_eq!((b.asks, b.pictured()), (3, vec!["Letter".to_string()]), "coming back to it raises them again");
});

on_the_bar!(a_second_click_on_an_apps_icon_puts_its_pictures_away_until_the_pointer_comes_back, THREE, titles false, |b| {
    let (x, y) = b.rest_on("example-mail");
    b.click((x, y));
    assert_eq!(b.pictured(), ["Inbox", "Draft"], "the first click keeps them");
    b.click((x, y));
    b.until("the pictures gone", |b| !b.ring.is_open());
    b.move_to(x + 2.0, y);
    assert_eq!((b.asks, b.ring.is_open()), (1, false), "the pointer still there does not undo the click");
});

on_the_bar!(the_pointer_on_another_screens_bar_leaves_an_open_menu_and_what_is_typed, THREE, titles true, |b| {
    note_screen(Some(SCREENS[0]));
    b.ring.menu_button();
    b.popup(|f| f.type_more("ma"));
    b.settle();
    b.strips[1].rest_on("Letter");
    b.settle();
    assert_eq!(b.asks, 1, "the pointer did rest on the other bar");
    assert_eq!(b.popup(|f| (f.bar.menu, f.typed.clone())), (true, "ma".to_string()), "the menu and its letters stay");
    assert_eq!(pressed_screen().as_deref(), Some(SCREENS[0]), "a key still acts on the screen the menu is on");
});

on_the_bar!(pictures_raised_by_the_pointer_give_way_to_those_on_another_screens_bar, THREE, titles true, |b| {
    b.rest_on("Inbox");
    b.strips[1].rest_on("Letter");
    b.settle();
    assert_eq!(b.pictured(), ["Letter"]);
    assert_eq!(pressed_screen().as_deref(), Some(SCREENS[1]), "over the bar the pointer is on");
});

on_the_bar!(pictures_opened_by_a_click_stay_while_the_pointer_rests_on_other_icons, THREE, titles false, |b| {
    let at = b.rest_on("example-mail");
    b.click(at);
    b.rest_on("Letter");
    assert_eq!((b.asks, b.pictured()), (2, vec!["Inbox".to_string(), "Draft".to_string()]), "on the same bar");
    b.strips[1].rest_on("Letter");
    b.settle();
    assert_eq!((b.asks, b.pictured()), (3, vec!["Inbox".to_string(), "Draft".to_string()]), "and from another screen's");
    assert!(!b.popup(|f| f.bar.by_pointer), "they are still a click's");
});

on_the_bar!(the_tab_goes_with_the_last_window_it_pictures, THREE, titles false, |b| {
    let at = b.rest_on("example-mail");
    b.click(at);
    b.desk.ask(|d| d.close("Inbox"));
    b.until("one window closed", |b| b.pictured() == ["Draft"]);
    assert!(!b.popup(|f| f.bar.falling), "one window left: its picture stays out");
    b.desk.ask(|d| d.close("Draft"));
    b.until("the empty tab gone", |b| !b.ring.is_open());
});

on_the_bar!(a_window_whose_picture_is_on_its_way_is_not_asked_for_another, THREE, titles false, |b| {
    b.rest_on("example-mail");
    b.copies_waited_for(2);
    for _ in 0..3 {
        b.ask_afresh();
    }
    assert_eq!(b.opened(), 2, "none came: one ask for each window, however long");
    b.desk.ask(|d| d.copies_come());
    b.until("the pictures", |b| b.popup(|f| f.live.bytes() > 0 && f.bar.pictures.iter().flatten().all(|h| f.live.shot(h).is_some())));
    b.ask_afresh();
    b.copies_waited_for(2);
    assert_eq!(b.opened(), 4, "each came: each is asked for afresh");
});

on_the_bar!(a_picture_that_fails_or_is_called_off_frees_its_window, THREE, titles false, |b| {
    b.rest_on("example-mail");
    for (round, end) in [Desk::copies_fail as fn(&mut Desk), |d| d.sizes_told_again()].into_iter().enumerate() {
        b.copies_waited_for(2);
        assert_eq!(b.opened(), 2 * (round + 1));
        b.desk.ask(end);
        b.until("the sessions closed", |b| b.desk.ask(|d| d.sessions.is_empty()));
        b.settle();
        b.ask_afresh();
    }
    b.copies_waited_for(2);
    assert_eq!(b.opened(), 6, "asked for again after a failure and after a change of size");
    b.rest_on("Letter");
    b.copies_waited_for(1);
    assert_eq!(b.desk.ask(|d| d.sessions.len()), 1, "another icon's pictures call off those still on their way");
    b.ring.close();
    b.until("nothing left open", |b| b.desk.ask(|d| d.sessions.is_empty()));
});

on_the_bar!(windows_that_name_no_program_have_a_button_each, [("One", ""), ("Two", "")], titles false, |b| {
    for title in ["One", "Two"] {
        b.rest_on(title);
        assert_eq!(b.pictured(), [title], "a button, a name and a picture of its own");
    }
});

on_the_bar!(the_pictures_are_asked_for_at_the_style_sheets_size_and_freed_with_their_tab, THREE, titles false, |b| {
    b.rest_on("example-mail");
    b.copies_waited_for(2);
    b.desk.ask(|d| d.copies_come());
    b.until("the pictures", |b| b.popup(|f| f.live.bytes() > 0));
    assert_eq!(b.popup(|f| f.live.px()), (style::bar_picture() * 2.0).ceil() as u32);
    b.ring.close();
    b.until("the tab gone", |b| !b.ring.is_open());
    assert_eq!(b.popup(|f| (f.live.bytes(), f.live.first().is_none())), (0, true), "let go when the tab goes");
});

on_the_bar!(resting_on_a_window_button_of_an_app_not_kept_raises_that_windows_picture, THREE, titles true, |b| {
    b.rest_on("Draft");
    assert_eq!(b.pictured(), ["Draft"], "its one window, not the program's others");
    b.strips[0].feed(Input::PointerOut);
    b.until("the pictures gone", |b| !b.ring.is_open());
    let mut ui = Ui::new(b.strips[0].face.windows_card(0), super::super::app::look());
    ui.lay_at(SCREEN.0 as u32, SCREEN.1 as u32);
    let (x, y) = (style::bar_card() / 2.0, style::bar_strip_pad() + core() / 2.0);
    let said = ui.input(&Input::PointerIn { x, y }, test_clock::origin()).messages;
    assert!(!said.is_empty() && said.iter().all(|m| b.strips[0].face.unchanged(m)), "{} messages", said.len());
});

on_the_bar!(
    a_window_is_chosen_only_with_the_press_on_its_own_button_and_never_by_show_desktop, THREE, titles true, |b| {
    let at = b.rest_on("Letter");
    crate::ring::PINNED.with(|p| p.set(Some(test_clock::origin() + crate::ring::windows::SETTLED)));
    crate::toolkit::window::with_press(Some(41), || b.click(at));
    b.until("the pictures gone", |b| !b.ring.is_open());
    assert_eq!(b.desk.ask(|d| (d.raised.clone(), d.chosen.clone())), (Vec::new(), vec![("Letter".to_string(), 41)]));
    let list = Windows::connect().expect("the window list");
    list.settle();
    for _ in 0..2 {
        crate::toolkit::window::with_press(Some(42), || list.show_desktop());
        list.settle();
    }
    let (raised, chosen) = b.desk.ask(|d| (d.raised.clone(), d.chosen.clone()));
    assert_eq!(raised.len(), 1, "show-desktop brought nothing back to the front");
    assert_eq!(chosen, [("Letter".to_string(), 41)], "show-desktop chose a window");
});

fn press_after_a_slide(b: &mut Bench, after: std::time::Duration) -> (String, Vec<String>, Vec<(String, u32)>) {
    let at = b.rest_on("Inbox");
    crate::ring::PINNED.with(|p| p.set(Some(test_clock::origin())));
    b.desk.ask(|d| d.close("Inbox"));
    b.until("the window gone from the list", |b| b.strips[0].face.windows.as_ref().is_some_and(|ws| ws.windows().len() == 2));
    b.strips[0].draw();
    let under = ["Draft", "Letter"].into_iter().find(|n| b.strips[0].place(n).contains(at.0, at.1)).expect("a button slid under the pointer");
    crate::ring::PINNED.with(|p| p.set(Some(test_clock::origin() + after)));
    crate::toolkit::window::with_press(Some(41), || b.click(at));
    let asked = b.desk.ask(|d| (d.raised.clone(), d.chosen.clone()));
    (under.to_string(), asked.0, asked.1)
}

on_the_bar!(
    a_button_that_slid_under_the_pointer_just_before_the_press_is_raised_not_chosen, THREE, titles true, |b| {
    let (under, raised, chosen) = press_after_a_slide(b, crate::ring::windows::SETTLED - std::time::Duration::from_millis(300));
    assert_eq!((raised, chosen), (vec![under], Vec::new()));
});

on_the_bar!(a_button_that_stayed_under_the_pointer_long_enough_is_chosen_by_the_press, THREE, titles true, |b| {
    let (under, raised, chosen) = press_after_a_slide(b, crate::ring::windows::SETTLED);
    assert_eq!((raised, chosen), (Vec::new(), vec![(under, 41)]));
});

on_the_bar!(resting_on_an_apps_one_icon_raises_the_pictures_of_all_its_windows, THREE, titles false, |b| {
    let at = b.rest_on("example-mail");
    assert_eq!(b.pictured(), ["Inbox", "Draft"]);
    assert!(b.popup(|f| f.bar.by_pointer));
    b.click(at);
    assert_eq!(b.pictured(), ["Inbox", "Draft"], "a click opens them to pick from");
    assert!(!b.popup(|f| f.bar.by_pointer), "and they stay until a press elsewhere");
    assert!(b.desk.ask(|d| d.raised.is_empty()), "a click with several raises none");
});

on_the_bar!(pictures_out_keep_the_pop_up_that_holds_them, THREE, titles true, |b| {
    b.rest_on("Letter");
    b.popup(|f| f.update(msg(|f| f.pointer_on_pictures(false, true))));
    b.strips[0].feed(Input::PointerOut);
    b.settle();
    assert_eq!((b.pictured(), b.popup(|f| f.bar.falling)), (vec!["Letter".to_string()], false), "settling does not close them");
    b.popup(|f| f.popup_close());
    assert!(b.popup(|f| f.bar.falling), "they sink back into the bar");
});

on_the_bar!(the_strip_over_a_button_counts_as_on_it_until_the_pointer_reaches_its_pictures, THREE, titles false, |b| {
    let edge = 0.5;
    let r = b.strips[0].place("example-mail");
    assert!(r.y > edge, "the strip has an edge over the button: {}", r.y);
    let (x, _) = b.rest_on("example-mail");
    b.move_to(x, edge);
    b.move_to(x + 1.0, edge);
    assert!(b.popup(|f| f.bar.on_icon), "straight up from the button");
    b.move_to(r.x + r.w + 1.0, edge);
    assert!(!b.popup(|f| f.bar.on_icon), "beside its column");
    b.rest_on("example-mail");
    assert!(b.popup(|f| f.bar.on_icon));
    b.move_to(x, edge);
    b.strips[0].feed(Input::PointerOut);
    b.settle();
    assert!(!b.popup(|f| f.bar.on_icon), "off the strip: the tab's own hover says the rest");
});

on_the_bar!(a_kept_icon_raises_its_windows_pictures_once_each_time_the_pointer_comes, THREE, titles true, |b| {
    let id = stand::LAUNCHER.0;
    crate::common::files::set_setting(START, &format!("{FAV}{id}")).unwrap();
    b.strips[0].face.favourites = vec![id.to_string()];
    b.strips[0].draw();
    let (x, y) = b.rest_on("Words");
    assert_eq!((b.asks, b.pictured()), (1, vec!["Letter".to_string()]));
    b.move_to(x, 0.5);
    assert!(b.popup(|f| f.bar.on_icon), "straight up from the icon counts as on it");
    b.move_to(x, y);
    b.click((x, y));
    b.until("the pictures gone", |b| !b.ring.is_open());
    let asks = b.asks;
    b.move_to(x + 1.0, y);
    assert_eq!((b.asks, b.ring.is_open()), (asks, false), "the click's end is not undone");
});

#[test]
fn the_wifi_password_box_takes_the_keyboard_after_a_search_has_had_it() {
    stand::alone(module_path!(), "the_wifi_password_box_takes_the_keyboard_after_a_search_has_had_it", &[], |_desk| {
        let lp = Loop::new();
        let display = Display::connect(&lp, || {}).expect("the stand-in desktop");
        let tell = lp.post(move |_: Do| {});
        let ctx = Ctx::new(lp.clone(), display, None, None, tell);
        let mut face = Face::fresh(&ctx, None);
        face.set_level(super::super::ALL);
        let mut ui = Ui::new(face.view(), super::super::app::look());
        let mut pix = tiny_skia::Pixmap::new(SCREEN.0 as u32, SCREEN.1 as u32).unwrap();
        for typed in ["W", "Wo", "Wor", "Word", "Words"] {
            face.set_typed(typed.into());
            ui.set_view(face.view());
            ui.paint(&mut pix.as_mut(), 1.0);
        }
        assert!(face.best_match.is_some(), "the search found nothing to take the keyboard");
        face.set_level(super::super::FAVOURITES);
        face.quick.set_size(540);
        face.quick.show("network");
        face.quick.made_up_networks();
        ui.set_view(face.view());
        ui.paint(&mut pix.as_mut(), 1.0);
        let tree = ui.access("Ring");
        let connect = tree.nodes.iter().find(|(_, p)| p.label() == Some(crate::toolkit::t!("ring-quick-wifi-connect"))).and_then(|(_, p)| p.bounds()).expect("Connect");
        let (x, y) = (((connect.x0 + connect.x1) / 2.0) as f32, ((connect.y0 + connect.y1) / 2.0) as f32);
        let mut messages = ui.input(&Input::Press { button: Button::Left, x, y }, test_clock::origin()).messages;
        messages.extend(ui.input(&Input::Release { button: Button::Left, x, y }, test_clock::origin()).messages);
        for m in messages {
            face.update(m);
        }
        ui.set_view(face.view());
        ui.paint(&mut pix.as_mut(), 1.0);
        let tree = ui.access("Ring");
        let held = tree.nodes.iter().find(|(id, _)| *id == tree.focus).map(|(_, p)| p.role());
        assert_eq!(held, Some(accesskit::Role::PasswordInput), "the password box does not have the keyboard");
    });
}
