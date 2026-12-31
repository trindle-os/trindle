//! The ring's panel.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use crate::common::style;
use crate::ring::kept;
use crate::ring::ticker::Ticker;
use crate::ring::ctx::{Ctx, time_and_date};
use crate::ring::windows::Windows;
use crate::toolkit::event::Flow;
use crate::toolkit::motion::{self, Tween};
use crate::toolkit::ui::Shown;
use crate::toolkit::window::{Edges, Keys, Kind, Layer, Panel};

use super::{ALL, Face};
use super::app::look;

pub struct Ring {
    ctx: Rc<Ctx>,
    shown: RefCell<Option<Shown<Face>>>,
    spare: RefCell<Option<Face>>,
    open: Cell<bool>,
    windows: Option<Rc<Windows>>,
    fade: RefCell<Option<Tween>>,
    tick: Ticker,
    popup_only: Cell<bool>,
    popup: Cell<bool>,
    by_pointer: Cell<bool>,
    screen: RefCell<Option<String>>,
    bars: RefCell<Vec<Option<String>>>,
    me: std::rc::Weak<Ring>,
}

impl Ring {
    pub fn start(ctx: &Rc<Ctx>, windows: Option<Rc<Windows>>) -> Rc<Ring> {
        let face = Face::fresh(ctx, windows.clone());
        let ring = Rc::new_cyclic(|me| Ring { ctx: ctx.clone(), shown: RefCell::new(None), spare: RefCell::new(Some(face)), open: Cell::new(false), windows, fade: RefCell::new(None), tick: Ticker::default(), popup_only: Cell::new(false), popup: Cell::new(false), by_pointer: Cell::new(false), screen: RefCell::default(), bars: RefCell::default(), me: me.clone() });
        if let Some(ws) = ring.windows() {
            let weak = Rc::downgrade(&ring);
            ws.on_change(move || {
                if let Some(r) = weak.upgrade() {
                    r.redraw();
                }
            });
        }
        ring
    }
    fn look_at_the_clock(&self) {
        let now = time_and_date();
        let using = crate::common::in_use::read_all();
        self.change_if(Box::new(move |f| f.look_at_clock(now, using)));
    }

    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    fn size(&self) -> (f64, f64) {
        if let Some(s) = self.shown.borrow().as_ref() {
            let (w, h) = s.window.size();
            if w > 0 && h > 0 {
                return (w as f64, h as f64);
            }
        }
        let places = self.ctx.display.places();
        let place = self.screen.borrow().as_deref().and_then(|n| crate::ring::bar::place_of(&self.ctx.display.screens(), &places, n));
        place.or(places.first().copied()).map(|p| (p[2] as f64, p[3] as f64)).unwrap_or((1280.0, 800.0))
    }

    pub fn set_bars(&self, bars: Vec<Option<String>>) {
        *self.bars.borrow_mut() = bars;
    }

    fn bar_screen(&self) -> Option<String> {
        crate::ring::bar::popup_screen(super::bar::pressed_screen().as_deref(), &self.bars.borrow())
    }

    fn elsewhere(&self) -> bool {
        self.is_open() && *self.screen.borrow() != self.bar_screen()
    }

    pub fn use_popups(&self, on: bool) -> bool {
        crate::ring::bar::set_popups_only(on);
        self.popup_only.replace(on) != on
    }

    pub fn open_fresh(&self) {
        self.open_as(self.popup_only.get(), true);
    }

    fn open_page(&self) {
        if !self.is_open() {
            self.open_as(self.popup_only.get(), false);
        }
    }

    pub fn status(&self, panel: &'static str) {
        if !self.popup_only.get() {
            return;
        }
        self.by_pointer.set(false);
        self.popup_keys();
        if !self.is_open() || self.elsewhere() {
            self.open_as(true, false);
        }
        self.change(Box::new(move |f| f.status_page(panel)));
    }

    pub fn over(&self, over: super::bar::Over, x: f32, w: f32) {
        if !self.popup_only.get() {
            return;
        }
        self.by_pointer.set(false);
        self.popup_keys();
        if !self.is_open() || self.elsewhere() {
            self.open_as(true, false);
        }
        self.change(Box::new(move |f| f.over_page(over, x, w)));
    }

    pub fn pictures(&self, key: Vec<crate::ring::windows::Handle>, x: f32, w: f32) {
        if !self.popup_only.get() {
            return;
        }
        let (out, elsewhere) = (self.is_open(), self.elsewhere());
        let give_way = self.shown.borrow().as_ref().is_some_and(|s| s.with(|f| f.pictures_give_way()));
        if elsewhere && !give_way {
            return super::bar::note_screen(self.screen.borrow().as_deref());
        }
        if !out || give_way {
            self.by_pointer.set(true);
        }
        if !out || elsewhere {
            self.open_as(true, false);
        } else if give_way {
            self.popup_keys();
        }
        self.change(Box::new(move |f| f.pictures_by_pointer(key, x, w)));
    }

    pub fn menu_button(&self) {
        if !self.popup_only.get() {
            return;
        }
        self.by_pointer.set(false);
        self.popup_keys();
        if !self.is_open() || self.elsewhere() {
            return self.open_as(true, true);
        }
        self.change(Box::new(|f| f.menu_button()));
    }

    fn popup_keys(&self) {
        if let Some(s) = self.shown.borrow().as_ref() {
            s.window.set_keys(if self.by_pointer.get() { Keys::OnClick } else { Keys::Always });
        }
    }

    pub fn show_words(&self) {
        if self.popup_only.get() && !self.is_open() {
            self.open_as(true, false);
        }
    }

    pub fn popup_gone(&self) {
        let risen = self.shown.borrow().as_ref().is_some_and(|s| s.with(|f| f.bar.menu && !f.bar.falling));
        if risen || !self.open.replace(false) {
            return;
        }
        self.popup.set(false);
        self.by_pointer.set(false);
        self.tick.stop();
        if let Some(s) = self.shown.borrow().as_ref() {
            s.change(|f| f.popup_gone());
            s.window.set_visible(false);
        }
    }

    fn open_as(&self, popup: bool, menu: bool) {
        kept::pulse();
        let screen = popup.then(|| self.bar_screen()).flatten();
        if *self.screen.borrow() != screen {
            *self.shown.borrow_mut() = None;
        }
        if self.shown.borrow().is_none() {
            *self.screen.borrow_mut() = screen.clone();
            let face = self.spare.borrow_mut().take().unwrap_or_else(|| Face::fresh(&self.ctx, self.windows.clone()));
            let (w, h) = self.size();
            let kind = Kind::Panel(Panel { layer: Layer::Overlay, edges: Edges::ALL, keep: 0, margins: [0; 4], keys: Keys::Always,
                                           name: "trindle-ring".into(), screen });
            match Shown::open(&self.ctx.lp, &self.ctx.display, kind, (w as u32, h as u32), face) {
                Some(s) => {
                    s.see_through();
                    s.spoken("trindle-ring");
                    *self.shown.borrow_mut() = Some(s);
                }
                None => {
                    eprintln!("trindle-ring: the ring panel could not open");
                    crate::common::ring_said::leave(crate::common::ring_said::Said::NotStarted);
                    return;
                }
            }
        }
        let size = self.size();
        self.open.set(true);
        self.popup_keys();
        let weak = self.me.clone();
        self.tick.start(&self.ctx.lp, Duration::from_secs(1), move || match weak.upgrade() {
            Some(r) => {
                r.look_at_the_clock();
                Flow::Continue
            }
            None => Flow::Stop,
        });
        self.popup.set(popup);
        if let Some(s) = self.shown.borrow().as_ref() {
            s.change(move |f| {
                f.opened(size);
                if popup {
                    f.popup_opened(menu);
                }
            });
            s.set_look(look);
            s.window.set_visible(true);
        }
        if popup {
            if let Some(t) = self.fade.borrow_mut().take() {
                t.stop();
            }
            if let Some(s) = self.shown.borrow().as_ref() {
                s.set_shown(1.0);
            }
        } else {
            self.fade_to(true);
        }
    }

    fn fade_to(&self, show: bool) {
        if let Some(t) = self.fade.borrow_mut().take() {
            t.stop();
        }
        let (step, done) = (self.me.clone(), self.me.clone());
        let t = motion::fade(&self.ctx.lp, move |k| {
            if let Some(r) = step.upgrade() {
                if let Some(s) = r.shown.borrow().as_ref() {
                    s.set_shown(if show { k } else { 1.0 - k });
                }
            }
        }, move || {
            if show {
                return;
            }
            if let Some(r) = done.upgrade() {
                if let Some(s) = r.shown.borrow().as_ref() {
                    s.window.set_visible(false);
                }
            }
        });
        *self.fade.borrow_mut() = Some(t);
    }

    pub fn close(&self) {
        if self.popup.get() {
            if self.is_open() {
                self.change(Box::new(|f| f.popup_close()));
            }
            return;
        }
        if !self.open.replace(false) {
            return;
        }
        self.tick.stop();
        if let Some(s) = self.shown.borrow().as_ref() {
            s.change(|f| f.closed());
        }
        self.fade_to(false);
    }
    pub fn redraw(&self) {
        if !self.is_open() {
            return;
        }
        let size = self.size();
        self.change(Box::new(move |f| {
            f.size = size;
            f.read_favourites(false);
            f.relayout();
            f.empty_pictures_go();
        }));
    }
    pub fn restyle(&self) {
        if let Some(s) = self.shown.borrow().as_ref() {
            s.set_look(look);
            s.change(|f| f.dim = style::palette().dim as f32);
            s.reload_icons();
        }
    }
    pub fn reload_icons(&self) {
        if let Some(s) = self.shown.borrow().as_ref() {
            s.reload_icons();
        }
    }
    pub fn listen_now(&self, seconds: u32) {
        self.change(Box::new(move |f| f.listen(seconds)));
    }
    pub fn heard_words(&self, words: &str) {
        let words = words.to_string();
        self.change(Box::new(move |f| f.heard(&words)));
    }
    pub fn show_power_choice(&self) {
        self.open_page();
        self.change(Box::new(|f| f.show_power(true)));
    }
    pub fn toggle_shortcuts(&self) {
        let was_open = self.is_open();
        self.open_page();
        self.change(Box::new(move |f| f.toggle_shortcuts(was_open)));
    }
    pub fn show_all(&self) {
        if !self.is_open() {
            self.open_fresh();
        }
        self.change(Box::new(|f| f.set_level(ALL)));
    }
    pub fn show_note(&self, id: u32) {
        self.open_page();
        self.change(Box::new(move |f| {
            f.show_power(false);
            f.quick.show_note(id);
        }));
    }
    pub fn resting(&self) -> bool {
        !self.is_open()
    }
    pub fn windows(&self) -> Option<Rc<Windows>> {
        self.windows.clone()
    }
    pub fn change(&self, f: Box<dyn FnOnce(&mut Face)>) {
        if let Some(s) = self.shown.borrow().as_ref() {
            return s.change(|face| face.watching(f));
        }
        if let Some(face) = self.spare.borrow_mut().as_mut() {
            face.watching(f);
        }
    }

    pub fn change_if(&self, f: Box<dyn FnOnce(&mut Face) -> bool>) {
        if let Some(s) = self.shown.borrow().as_ref() {
            return s.change_if(|face| {
                let mut changed = false;
                face.watching(|face| changed = f(face));
                changed
            });
        }
        if let Some(face) = self.spare.borrow_mut().as_mut() {
            face.watching(|face| {
                let _ = f(face);
            });
        }
    }
}

pub fn session_end(ctx: &Rc<Ctx>, what: &str) {
    let (ctx, what) = (ctx.clone(), what.to_string());
    crate::common::sounds::play_then("logout", move || session_end_now(&ctx, &what));
}

fn session_end_now(ctx: &Rc<Ctx>, what: &str) {
    if what == "logout" {
        return crate::common::compositor::end_session();
    }
    let known = matches!(what, "Suspend" | "Hibernate" | "Reboot" | "PowerOff");
    let Some(bus) = ctx.system.as_ref().filter(|_| known) else {
        eprintln!("trindle-ring: {what} cannot be asked for");
        return crate::common::ring_said::leave(crate::common::ring_said::Said::NotDone);
    };
    let what = what.to_string();
    bus.call("org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager")
        .method(&what.clone(), &(true,), true, Some(Duration::from_secs(10)), &ctx.lp, move |r| {
            if let Err(e) = r {
                eprintln!("trindle-ring: {what} refused: {}", e.text);
                crate::common::ring_said::leave(crate::common::ring_said::Said::NotDone);
            }
        });
}
