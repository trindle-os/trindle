//! Starting the Store.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::time::Duration;

use crate::toolkit::bus::{Bus, Served};
use crate::toolkit::event::{Flow, Loop, Post};
use crate::toolkit::t;
use crate::toolkit::ui::Shown;
use crate::toolkit::window::{Display, Kind};
use super::opts::Opts;
use super::spot::bring_into_view;
use super::{boxed, cli, steam, Do, Store, NAME, PATH, SIZE, TICK};

const SETTLED: Duration = Duration::from_millis(1500);

pub(super) fn folders_that_change() -> Vec<PathBuf> {
    let mut all = Vec::new();
    for place in crate::common::access::flatpak_places() {
        all.extend([place.join("app"), place.join("overrides"), place]);
    }
    all.extend([boxed::folders(), crate::plugins::folders()]);
    all
}

fn watch_what_is_installed(events: &Loop, asks: Post<Do>) {
    let Ok(mut watch) = crate::toolkit::watch::Watch::new() else { return };
    let watched = folders_that_change().iter().filter(|f| watch.folder(f).is_ok()).count();
    if watched == 0 {
        return;
    }
    let last = Rc::new(Cell::new(0u64));
    let lp = events.clone();
    events.watch(watch.fd(), move |hung_up| {
        if hung_up {
            return Flow::Stop;
        }
        if watch.changed().is_empty() {
            return Flow::Continue;
        }
        let mine = last.get() + 1;
        last.set(mine);
        let (last, asks) = (last.clone(), asks.clone());
        lp.after(SETTLED, move || {
            if last.get() == mine {
                asks.send(Do::Then(Box::new(|s: &mut Store| s.apps_changed())));
            }
        });
        Flow::Continue
    });
}

struct Running {
    _shown: Rc<Shown<Store>>,
    _heard: Option<crate::common::hand_on::Hearing>,
    _raise: Option<Served>,
}

pub(crate) const PART: &str = "trindle-apps";

pub fn main(args: Vec<String>) -> i32 {
    let args = super::opts::whole_paths(&args);
    let opts = Opts::read(&args);
    if opts.renew_steam {
        crate::common::renewed::closed_now(PART);
        return steam::renew_when_free();
    }
    let events = Loop::new();
    if let Some(code) = cli::command_line_work(&opts, &events) {
        return code;
    }
    if crate::common::handed::reopened(PART, &args) {
        return 0;
    }
    let Some(bus) = Bus::session(&events).ok() else {
        crate::common::renewed::closed_now(PART);
        return open(&events, opts);
    };
    let code = Rc::new(Cell::new(0));
    let (ev, c) = (events.clone(), code.clone());
    let kept = Rc::new(RefCell::new(None));
    let (k, b) = (kept.clone(), bus.clone());
    let opts = RefCell::new(Some(opts));
    let ev2 = ev.clone();
    crate::toolkit::once::claim(&bus, &events, NAME, PATH, move || {
        crate::common::renewed::closed_now(PART);
        match start(&ev, &b, opts.borrow_mut().take().unwrap_or_default()) {
            Some(running) => *k.borrow_mut() = Some(running),
            None => {
                c.set(1);
                ev.quit();
            }
        }
    }, move || {
        crate::common::hand_on::hand_on(PART, &args);
        ev2.quit();
    });
    events.run();
    drop(kept);
    code.get()
}

fn start(events: &Loop, bus: &Bus, opts: Opts) -> Option<Running> {
    let (shown, asks) = window(events, opts, Some(bus.clone()))?;
    let heard = crate::common::hand_on::hear(events, PART, move |args, unasked, press| {
        for ask in asked_again(args, unasked, press) {
            asks.send(ask);
        }
    });
    let raise = crate::toolkit::once::serve_window(bus, PATH, &shown.window).ok();
    Some(Running { _shown: shown, _heard: heard, _raise: raise })
}

fn asked_again(args: Vec<String>, unasked: bool, press: Option<String>) -> Vec<Do> {
    if let Some(press) = press {
        return vec![Do::Pressed(args, press)];
    }
    let mut asks = vec![Do::Open(args)];
    if !unasked {
        asks.push(Do::Show);
    }
    asks
}

fn open(events: &Loop, opts: Opts) -> i32 {
    let Some(_running) = window(events, opts, None) else { return 1 };
    events.run();
    0
}

fn window(events: &Loop, opts: Opts, bus: Option<Bus>) -> Option<(Rc<Shown<Store>>, Post<Do>)> {
    let gone = events.clone();
    let display = Display::connect(events, move || gone.quit())?;
    let slot: Rc<RefCell<Weak<Shown<Store>>>> = Rc::new(RefCell::new(Weak::new()));
    let asks = answer_asks(events, slot.clone());
    let deb = opts.deb.clone();
    let mut app = Store::new(events, asks.clone(), Some(display.clone()));
    let back = asks.clone();
    let settings_asks = events.post(move |d: crate::settings::ui::Do| {
        back.send(Do::Settings(d));
    });
    app.hosted = Some(crate::settings::Hosted::new(events, settings_asks, bus.clone(), Bus::system(events).ok()));
    app.bus = bus;
    let kind = Kind::Window { title: t!("store-title").into(), app_id: NAME.into() };
    let shown = Rc::new(Shown::open(events, &display, kind, SIZE, app)?);
    if deb.is_some() {
        shown.window.set_visible(false);
    }
    *slot.borrow_mut() = Rc::downgrade(&shown);
    hide_while_working_on_close(events, &shown);
    tick_while_moving(events, &asks, &shown);
    watch_what_is_installed(events, asks.clone());
    std::thread::spawn(|| boxed::take_back::settle(&boxed::folders()));
    shown.change(|s| {
        s.load_catalogue();
        super::debian::look_again(s);
        s.want_listed();
        s.read_what_is_known();
        s.apply(Opts { deb: None, ..opts });
    });
    if deb.is_none() {
        bring_into_view(&shown);
    }
    if deb.is_some() {
        shown.change(|s| {
            s.hidden = true;
            s.apply(Opts { deb, ..Opts::default() });
        });
    }
    Some((shown, asks))
}

fn answer_asks(events: &Loop, slot: Rc<RefCell<Weak<Shown<Store>>>>) -> Post<Do> {
    events.post(move |ask: Do| {
        let Some(shown) = slot.borrow().upgrade() else { return };
        match ask {
            Do::Show => {
                let mut was_hidden = false;
                shown.change(|s| was_hidden = s.back_in_sight());
                if was_hidden {
                    shown.window.set_visible(true);
                }
                shown.window.raise();
            }
            Do::ThenIf(f) => shown.change_if(f),
            Do::Pressed(args, press) => open_at_press(&shown, args, &press),
            Do::Tick => {
                if shown.with(|s| s.moving() && s.turn()) {
                    shown.change(|_| {});
                    bring_into_view(&shown);
                }
            }
            Do::Pulse => {
                if shown.with(|s| s.pulse.on.get() && !s.hidden) && shown.window.seen() {
                    shown.window.patch();
                }
            }
            ask => {
                shown.change(|s| {
                    let was = s.page_key();
                    s.handle(ask);
                    s.turned(&was);
                });
                bring_into_view(&shown);
            }
        }
    })
}

fn open_at_press(shown: &Rc<Shown<Store>>, args: Vec<String>, press: &str) {
    let had = shown.with(|s| s.debs.len());
    shown.change(|s| {
        let was = s.page_key();
        s.handle(Do::Open(args));
        s.turned(&was);
    });
    bring_into_view(shown);
    shown.with(|s| {
        if let Some(package) = s.debs.get(had..).and_then(<[_]>::last) {
            package.window.expect_pass(press);
            package.window.raise();
        }
    });
}

fn hide_while_working_on_close(events: &Loop, shown: &Rc<Shown<Store>>) {
    let (ev, w) = (events.clone(), Rc::downgrade(shown));
    shown.window.on_close(move || match w.upgrade() {
        Some(shown) => hide_or_quit(&ev, &shown),
        None => ev.quit(),
    });
}

fn hide_or_quit(ev: &Loop, shown: &Shown<Store>) {
    if shown.with(|s| s.working > 0) {
        shown.window.set_visible(false);
        shown.change(|s| s.hidden = true);
        return;
    }
    ev.quit();
}

fn tick_while_moving(events: &Loop, asks: &Post<Do>, shown: &Rc<Shown<Store>>) {
    let (t, w) = (asks.clone(), Rc::downgrade(shown));
    let mut ticks = 0u32;
    events.every(TICK, move || {
        let Some(shown) = w.upgrade() else { return Flow::Stop };
        ticks = ticks.wrapping_add(1);
        if ticks % 4 == 0 {
            if shown.window.seen() {
                shown.change_if(Store::preload);
            }
            shown.change_if(Store::second);
        }
        if ticks % 20 == 0 {
            shown.change_if(Store::net);
        }
        if shown.with(Store::moving) && !t.send(Do::Tick) {
            return Flow::Stop;
        }
        Flow::Continue
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_at_the_persons_press_are_opened_with_its_token() {
        let args = || vec!["--deb".to_string(), "/home/john/a.deb".to_string()];
        let asks = asked_again(args(), true, Some("token".into()));
        assert!(matches!(&asks[..], [Do::Pressed(a, t)] if *a == args() && t == "token"), "the press's token was dropped");
        assert!(matches!(&asked_again(args(), true, None)[..], [Do::Open(_)]));
        assert!(matches!(&asked_again(args(), false, None)[..], [Do::Open(_), Do::Show]));
    }
}
