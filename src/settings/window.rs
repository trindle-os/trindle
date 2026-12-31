//! Opening the Settings window, for this run alone or shared so that a second call reuses the open one.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use super::ui::{Do, Kit};
use super::{own_pages, Settings, LEAST, NAME, PATH, SIZE};
use crate::common::files;
use crate::toolkit::bus::{Bus, Served};
use crate::toolkit::event::{Flow, Loop, Post};
use crate::toolkit::t;
use crate::toolkit::ui::Shown;
use crate::toolkit::watch::Watch;
use crate::toolkit::window::{Display, Kind};

type Slot = Rc<RefCell<Weak<Shown<Settings>>>>;

pub(super) fn share(events: &Loop, bus: &Bus, args: Vec<String>) -> i32 {
    let code = Rc::new(Cell::new(0));
    let (ev, c) = (events.clone(), code.clone());
    let kept = Rc::new(RefCell::new(None));
    let (k, b) = (kept.clone(), bus.clone());
    let first = RefCell::new(Some(args.clone()));
    let ev2 = ev.clone();
    crate::toolkit::once::claim(bus, events, NAME, PATH, move || {
        crate::common::renewed::closed_now(super::PART);
        match start(&ev, &b, first.borrow_mut().take().unwrap_or_default()) {
            Some(running) => *k.borrow_mut() = Some(running),
            None => {
                c.set(1);
                ev.quit();
            }
        }
    }, move || {
        crate::common::hand_on::hand_on(super::PART, &args);
        ev2.quit();
    });
    events.run();
    drop(kept);
    code.get()
}

struct Running {
    _shown: Rc<Shown<Settings>>,
    _heard: Option<crate::common::hand_on::Hearing>,
    _raise: Option<Served>,
}

fn start(events: &Loop, bus: &Bus, args: Vec<String>) -> Option<Running> {
    let (shown, asks) = window(events, args, Some(bus.clone()))?;
    let heard = crate::common::hand_on::hear(events, super::PART, move |args, unasked, _| {
        asks.send(Do::Open(args));
        if !unasked {
            asks.send(Do::Show);
        }
    });
    let raise = crate::toolkit::once::serve_window(bus, PATH, &shown.window).ok();
    Some(Running { _shown: shown, _heard: heard, _raise: raise })
}

pub(super) fn open(events: &Loop, args: Vec<String>) -> i32 {
    let Some(_running) = window(events, args, None) else { return 1 };
    events.run();
    0
}

fn window(events: &Loop, args: Vec<String>, bus: Option<Bus>) -> Option<(Rc<Shown<Settings>>, Post<Do>)> {
    let gone = events.clone();
    let display = Display::connect(events, move || gone.quit())?;
    let slot: Slot = Rc::new(RefCell::new(Weak::new()));
    let asks = answering(events, &slot);
    let told = asks.clone();
    display.on_screens(move || {
        told.send(Do::Screens);
    });
    let system = Bus::system(events).ok();
    let mut kit = Kit::new(events.clone(), asks.clone(), bus, system);
    let pages = own_pages();
    kit.current = pages[0].id().to_string();
    kit.icon = pages[0].icon();
    let app = Settings { kit, pages, current: 0, search: String::new(), wide: 0.0, tall: 0.0 };
    let kind = Kind::Window { title: t!("settings-window-title").into(), app_id: NAME.into() };
    let shown = Rc::new(Shown::open(events, &display, kind, SIZE, app)?);
    shown.window.limit(Some(LEAST), None);
    *slot.borrow_mut() = Rc::downgrade(&shown);
    stop_pages_on_close(events, &shown);
    shown.change(|s| {
        let at = s.current;
        s.pages[at].shown(&mut s.kit);
        s.handle(Do::Open(args));
    });
    tick(events, &shown, &asks);
    watch_conf(events, asks.clone());
    Some((shown, asks))
}

fn answering(events: &Loop, slot: &Slot) -> Post<Do> {
    let s = slot.clone();
    events.post(move |ask: Do| {
        let Some(shown) = s.borrow().upgrade() else { return };
        match ask {
            Do::Show => {
                shown.window.raise();
            }
            Do::Tick => {
                if shown.with(|s| s.moving() && s.turn()) {
                    shown.change(|_| {});
                }
            }
            Do::Say(words) => shown.announce(&words),
            Do::Look(f) => {
                shown.change_if(move |s| {
                    let news = f(s);
                    let moves = s.kit.want.is_some() || s.kit.back;
                    s.follow();
                    news || moves
                });
            }
            Do::Conf => {
                shown.restyle();
                shown.change(|s| s.handle(Do::Conf));
            }
            ask => shown.change(|s| s.handle(ask)),
        }
    })
}

fn stop_pages_on_close(events: &Loop, shown: &Rc<Shown<Settings>>) {
    let (ev, w) = (events.clone(), Rc::downgrade(shown));
    shown.window.on_close(move || {
        if let Some(shown) = w.upgrade() {
            shown.change(|s| {
                let at = s.current;
                s.pages[at].hidden(&mut s.kit);
            });
        }
        ev.quit();
    });
}

fn tick(events: &Loop, shown: &Rc<Shown<Settings>>, asks: &Post<Do>) {
    let (t, w) = (asks.clone(), Rc::downgrade(shown));
    let mut ticks = 0u32;
    events.every(crate::common::filling::TURN, move || {
        let Some(shown) = w.upgrade() else { return Flow::Stop };
        ticks = ticks.wrapping_add(1);
        if ticks % 4 == 0 {
            shown.change_if(Settings::second);
        }
        if shown.with(Settings::moving) && !t.send(Do::Tick) {
            return Flow::Stop;
        }
        Flow::Continue
    });
}

fn watch_conf(events: &Loop, asks: Post<Do>) {
    let Ok(mut watch) = Watch::new() else { return };
    let folder = files::trindle_config();
    let _ = std::fs::create_dir_all(&folder);
    if watch.folder(&folder).is_err() {
        return;
    }
    let conf = files::trindle_conf();
    events.watch(watch.fd(), move |hung_up| {
        if hung_up {
            return Flow::Stop;
        }
        if watch.changed().contains(&conf) && !asks.send(Do::Conf) {
            return Flow::Stop;
        }
        Flow::Continue
    });
}
