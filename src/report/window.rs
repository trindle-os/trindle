//! Opening the report window.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Duration;

use super::picture;
use super::room;
use super::probe::{self, Crash};
use super::scrub::Who;
use super::send::{self, Answer};
use super::{
    github, home, log_lines, model, offered, pending_dir, read_log, server, title_crash, title_note, username, Do,
    Mode, Reporter, NAME, PATH, SIZE,
};
use crate::toolkit::bus::{Bus, Served};
use crate::toolkit::event::{Loop, Post};
use crate::toolkit::ui::Shown;
use crate::toolkit::window::Kind;

const SHOT_WAIT: Duration = Duration::from_millis(800);

type Slot = Rc<RefCell<Weak<Shown<Reporter>>>>;

type Kept = Option<(Rc<Shown<Reporter>>, Option<Served>, Option<crate::common::hand_on::Hearing>)>;

pub(super) fn share(events: &Loop, bus: &Bus, mode: Mode, program: String, words: Vec<String>) -> i32 {
    let code = Rc::new(Cell::new(0));
    let kept: Rc<RefCell<Kept>> = Rc::new(RefCell::new(None));
    let (ev, b, k, c) = (events.clone(), bus.clone(), kept.clone(), code.clone());
    let ev2 = events.clone();
    let (k2, c2, program2) = (kept.clone(), code.clone(), program.clone());
    crate::toolkit::once::claim(bus, events, NAME, PATH, move || {
        match serve_first(&ev, &b, mode, program) {
            Some(first) => *k.borrow_mut() = Some(first),
            None => {
                c.set(1);
                ev.quit();
            }
        }
    }, move || {
        if crate::common::hand_on::hand_on(super::PART, &words) {
            return ev2.quit();
        }
        match open(&ev2, mode, program2) {
            Some(shown) => *k2.borrow_mut() = Some((shown, None, None)),
            None => {
                c2.set(1);
                ev2.quit();
            }
        }
    });
    events.run();
    drop(kept);
    code.get()
}

fn serve_first(events: &Loop, bus: &Bus, mode: Mode, program: String) -> Option<(Rc<Shown<Reporter>>, Option<Served>, Option<crate::common::hand_on::Hearing>)> {
    let shown = open(events, mode, program)?;
    let served = crate::toolkit::once::serve_window(bus, PATH, &shown.window).ok();
    let shown_again = Rc::downgrade(&shown);
    let heard = crate::common::hand_on::hear(events, super::PART, move |words, unasked, _| {
        let Some(shown) = shown_again.upgrade() else { return };
        let mut apart = None;
        shown.change(|r| apart = super::second_start(r.mode, &r.program, &words));
        match apart {
            Some(argv) if unasked => {
                crate::common::handed::start_as_the_desktop(&argv, "");
            }
            Some(argv) => {
                let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
                crate::common::run::spawn(&argv);
            }
            None if unasked => {}
            None => {
                shown.window.raise();
                std::thread::spawn(|| { crate::ring::windows::Windows::raise_key("report"); });
            }
        }
    });
    Some((shown, served, heard))
}

pub(super) fn open(events: &Loop, mode: Mode, program: String) -> Option<Rc<Shown<Reporter>>> {
    let gone = events.clone();
    let display = crate::common::screen::connect(events, move || gone.quit())?;
    let events = events.clone();
    let slot: Slot = Rc::new(RefCell::new(Weak::new()));
    let asks = answering(&events, &slot);
    let mut app = Reporter::new(Who::quick(), model(), home().join("Downloads"));
    app.mode = mode;
    app.program = program.clone();
    app.username = username();
    app.plugins = crate::plugins::installed().into_iter().map(|p| (p.id, p.name)).collect();
    app.github = github();
    app.switch = offered();
    app.keeps_username = true;
    app.waiting_dir = pending_dir();
    app.events = Some(events.clone());
    app.asks = Some(asks.clone());
    let title = match mode {
        Mode::Crash => title_crash(),
        Mode::Note => title_note(),
    };
    let kind = Kind::Window { title: title.into(), app_id: NAME.into() };
    let shown = Rc::new(Shown::open(&events, &display, kind, SIZE, app)?);
    *slot.borrow_mut() = Rc::downgrade(&shown);
    let ev = events.clone();
    shown.window.on_close(move || ev.quit());
    let fitted = Rc::downgrade(&shown);
    display.on_screens(move || {
        if let Some(shown) = fitted.upgrade() {
            refit(&shown);
        }
    });
    refit(&shown);
    read_in_background(&asks, mode, program);
    Some(shown)
}

fn refit(shown: &Shown<Reporter>) {
    let (now, high) = shown.window.size();
    let wide = room::laid_width(now, &shown.window.display().places());
    if wide < now {
        shown.window.resize((wide, high));
    }
    let tall = shown.window.room_tall().map(|r| r as f32);
    shown.change(|r| r.fit_to(wide as f32, tall));
    shown.fit();
}

fn answering(events: &Loop, slot: &Slot) -> Post<Do> {
    let (s, t) = (slot.clone(), slot.clone());
    let answer = events.post(move |result: Answer| {
        let Some(shown) = t.borrow().upgrade() else { return };
        shown.change(|r| r.answered(result));
        refit(&shown);
    });
    events.post(move |ask: Do| {
        let Some(shown) = s.borrow().upgrade() else { return };
        match ask {
            Do::Who(who) => shown.change(|r| r.who = who),
            Do::Log(raw) => shown.change(|r| r.log = Some(log_lines(&raw, &r.who))),
            Do::Hardware(h) => shown.change(|r| r.hardware = h),
            Do::Crash(found, raw) => {
                shown.change(|r| {
                    r.log = Some(log_lines(&raw, &r.who));
                    r.crash = Some(found);
                });
            }
            Do::Copy(text) => shown.window.copy(&text),
            Do::Post(body) => {
                let back = answer.clone();
                std::thread::spawn(move || {
                    back.send(send::post(&server(), &body));
                });
            }
            Do::Chosen(path) => {
                let mut asks = None;
                shown.change(|r| {
                    r.chooser = None;
                    asks = r.asks.clone();
                    r.picture_busy = path.is_some();
                    r.picture_fault = None;
                });
                if let (Some(path), Some(asks)) = (path, asks) {
                    std::thread::spawn(move || asks.send(Do::Picture(picture::read(&path))));
                }
            }
            Do::Shoot => {
                let mut asks = None;
                shown.change(|r| asks = r.asks.clone());
                if let Some(asks) = asks {
                    shown.window.minimise();
                    std::thread::spawn(move || {
                        std::thread::sleep(SHOT_WAIT);
                        let photo = picture::screen();
                        asks.send(Do::Picture(photo));
                        crate::ring::windows::Windows::raise_key("report");
                    });
                }
            }
            Do::Picture(result) => shown.change(|r| r.picture_is(result)),
            Do::Status(open) => shown.change(|r| r.gate_is(open)),
            Do::Fit => {}
        }
        refit(&shown);
    })
}

fn read_in_background(asks: &Post<Do>, mode: Mode, program: String) {
    if mode == Mode::Note {
        let ask = asks.clone();
        std::thread::spawn(move || {
            ask.send(Do::Status(send::accepting(&server())));
        });
    }
    let reads = asks.clone();
    std::thread::spawn(move || {
        reads.send(Do::Who(Who::here()));
        match mode {
            Mode::Crash => {
                let found = probe::coredump();
                let raw = probe::log_before(found.as_ref().map(|f| (f.0.program.as_str(), f.1)));
                let crash = found.map(|f| f.0).unwrap_or(Crash { program, signal: String::new(), trace: String::new() });
                let to = server();
                reads.send(Do::Crash(crash, raw));
                reads.send(Do::Status(send::accepting(&to)));
            }
            Mode::Note => {
                reads.send(Do::Log(read_log()));
            }
        }
        reads.send(Do::Hardware(Some(probe::hardware_summary())));
    });
}
