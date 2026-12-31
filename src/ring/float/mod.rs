//! A plugin's floating button.

mod ask;
mod button;
mod closed;
mod core;
mod keyboard;
mod keys;
mod menu;
pub(crate) mod places;
mod socket;
#[cfg(test)]
mod tests;
mod typist;

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::os::fd::{AsRawFd, OwnedFd};
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use crate::ring::fading;

use self::button::{Button, Gesture};
use self::core::{Asked, Conn, Effect, Floats, Outside};
use self::menu::{Menu, Why};
use self::typist::{NoTypist, Typist};
use super::ctx::Ctx;
use crate::common::float::{self, Said};
use crate::common::{float_socket, style, summon};
use crate::plugins::{self, Float, Plugin};
use crate::toolkit::event::Flow;
use crate::toolkit::ui::Shown;

const PACKETS: usize = 64;
const READS: usize = 4;
const ACCEPTS: usize = 8;

#[derive(Clone, Debug, PartialEq)]
struct Key {
    icon: PathBuf,
    label: String,
    menu: Vec<String>,
}

fn key_of(float: Option<&Float>, allowed: &[String]) -> Option<Key> {
    let f = float.filter(|_| allowed.iter().any(|a| a == plugins::FLOAT))?;
    Some(Key { icon: f.icon.clone(), label: f.label.clone(), menu: f.menu.clone() })
}

fn wanted(all: &[Plugin], allowed: impl Fn(&Plugin) -> Vec<String>) -> BTreeMap<String, Key> {
    all.iter().filter_map(|p| Some((p.id.clone(), key_of(p.float.as_ref(), &allowed(p))?))).collect()
}

fn changes(have: &BTreeMap<String, Key>, want: &BTreeMap<String, Key>) -> (Vec<String>, Vec<String>) {
    let drop = have.iter().filter(|(id, k)| want.get(*id) != Some(k)).map(|(id, _)| id.clone()).collect();
    let add = want.iter().filter(|(id, k)| have.get(*id) != Some(k)).map(|(id, _)| id.clone()).collect();
    (drop, add)
}

pub(super) fn room(whole: (f64, f64), bar: Option<u32>) -> (f64, f64) {
    (whole.0, (whole.1 - f64::from(bar.unwrap_or(0))).max(0.0))
}

pub(super) fn stacked(at: (f64, f64), shown: usize, step: f64, edge: f64) -> (f64, f64) {
    (at.0, (at.1 - shown as f64 * step).max(edge))
}

fn after_no_typist(why: NoTypist) -> Typing {
    match why {
        NoTypist::Missing => Typing::Absent,
        NoTypist::Failed => Typing::Unknown,
    }
}

struct Listener {
    fd: OwnedFd,
    turn: u64,
}

enum Typing {
    Unknown,
    Absent,
    Present(Rc<Typist>),
}

struct Io {
    hub: Weak<Hub>,
    ctx: Rc<Ctx>,
    keys: BTreeMap<String, Key>,
    listeners: HashMap<String, Listener>,
    conns: HashMap<Conn, OwnedFd>,
    buttons: HashMap<String, Shown<Button>>,
    menu: Option<(String, Shown<Menu>)>,
    held: Option<String>,
    typing: Typing,
    turn: u64,
    reading: usize,
}

struct Hub {
    core: RefCell<Floats>,
    io: RefCell<Io>,
}

thread_local! {
    static HUB: RefCell<Option<Rc<Hub>>> = const { RefCell::new(None) };
}

pub fn take_keyboard() {
    if let Some(hub) = HUB.with(|h| h.borrow().clone()) {
        hub.io.borrow_mut().take_keyboard();
    }
}

pub fn shortcut_turn(id: &str) {
    if !crate::common::summon::good(id) || is_closed(id) {
        return;
    }
    if let Some(hub) = HUB.with(|h| h.borrow().clone()) {
        hub.core.borrow_mut().shortcut(id, Instant::now());
    }
}

pub fn show_bubble(id: &str) {
    if let Some(hub) = HUB.with(|h| h.borrow().clone()) {
        hub.reveal(id);
    }
}

pub fn is_closed(id: &str) -> bool {
    closed::is_in(&closed::file(), id)
}

pub use self::ask::choose;

pub fn sync(ctx: &Rc<Ctx>, all: &[Plugin]) {
    let hub = HUB.with(|h| h.borrow_mut().get_or_insert_with(|| {
        Rc::new_cyclic(|me| Hub {
            core: RefCell::new(Floats::default()),
            io: RefCell::new(Io {
                hub: me.clone(), ctx: ctx.clone(), keys: BTreeMap::new(), listeners: HashMap::new(), conns: HashMap::new(),
                buttons: HashMap::new(), menu: None, held: None, typing: Typing::Unknown, turn: 0, reading: 0,
            }),
        })
    }).clone());
    hub.sync(all);
}

impl Hub {
    fn run(&self, make: impl FnOnce(&mut Floats) -> Vec<Effect>) {
        let mut core = self.core.borrow_mut();
        let fx = make(&mut core);
        core.apply(fx, Instant::now(), &mut *self.io.borrow_mut());
    }

    fn sync(self: &Rc<Self>, all: &[Plugin]) {
        let want = wanted(all, plugins::allowed);
        let (drop, add) = changes(&self.io.borrow().keys, &want);
        for id in &drop {
            self.run(|c| c.remove_plugin(id, Instant::now()));
            self.io.borrow_mut().forget(id);
        }
        for id in add {
            let Some(p) = all.iter().find(|p| p.id == id) else { continue };
            self.io.borrow_mut().listen(self, p, want[&id].clone());
        }
    }

    fn accepted(self: &Rc<Self>, id: &str, turn: u64) -> Flow {
        for _ in 0..ACCEPTS {
            let raw = match self.io.borrow().listeners.get(id) {
                Some(l) if l.turn == turn => l.fd.as_raw_fd(),
                _ => return Flow::Stop,
            };
            let Some(fd) = socket::accept(raw) else { return Flow::Continue };
            let taken = self.core.borrow_mut().accept(id, Instant::now());
            let Some((conn, fx)) = taken else {
                // Told it is one too many; if that cannot be sent it is closed all the same.
                let _ = socket::send(fd.as_raw_fd(), &float::err(float::BUSY));
                continue;
            };
            let raw = fd.as_raw_fd();
            self.io.borrow_mut().conns.insert(conn, fd);
            self.watch_conn(conn, raw);
            self.run(|_| fx);
        }
        Flow::Continue
    }

    fn watch_conn(self: &Rc<Self>, conn: Conn, raw: i32) {
        let (me, lp) = (Rc::downgrade(self), self.io.borrow().ctx.lp.clone());
        lp.watch(raw, move |_| {
            let Some(hub) = me.upgrade() else { return Flow::Stop };
            crate::ring::kept::hear_desktop_now();
            if hub.io.borrow().conns.get(&conn).map(AsRawFd::as_raw_fd) != Some(raw) {
                return Flow::Stop;
            }
            hub.readable(conn);
            if hub.io.borrow().conns.contains_key(&conn) { Flow::Continue } else { Flow::Stop }
        });
    }

    fn readable(&self, conn: Conn) {
        for _ in 0..PACKETS {
            let Some(raw) = self.io.borrow().conns.get(&conn).map(AsRawFd::as_raw_fd) else { return };
            match socket::read(raw) {
                socket::Read::Packet(body) => self.run(|c| c.packet(conn, &body, Instant::now(), may_type)),
                socket::Read::Bad => self.run(|c| c.bad(conn, Instant::now())),
                socket::Read::Gone => return self.run(|c| c.closed(conn, Instant::now())),
                socket::Read::Empty => return,
            }
        }
    }

    fn typing_heard(&self, mine: &Rc<Typist>, hung_up: bool) -> Flow {
        if !matches!(&self.io.borrow().typing, Typing::Present(t) if Rc::ptr_eq(t, mine)) {
            return Flow::Stop;
        }
        let (alive, answers) = mine.hear(hung_up);
        for typed in answers {
            self.run(|c| c.answer(typed));
        }
        if alive {
            return Flow::Continue;
        }
        self.io.borrow_mut().typing = Typing::Unknown;
        self.run(|c| c.refuse_all());
        Flow::Stop
    }

    fn gesture(self: &Rc<Self>, id: &str, what: Gesture) {
        let (me, id, lp) = (Rc::downgrade(self), id.to_string(), self.io.borrow().ctx.lp.clone());
        lp.after(Duration::ZERO, move || {
            let Some(hub) = me.upgrade() else { return };
            let had_menu = matches!(what, Gesture::Press { .. } | Gesture::Menu { .. }) && hub.io.borrow_mut().put_menu_away().is_some_and(|m| m == id);
            if had_menu {
                return;
            }
            match what {
                Gesture::Press { own } => {
                    let mut io = hub.io.borrow_mut();
                    if matches!(io.typing, Typing::Absent) {
                        io.typing = Typing::Unknown;
                    }
                    drop(io);
                    hub.run(|c| c.press(&id, own, Instant::now()))
                }
                Gesture::Placed(place) => hub.io.borrow_mut().placed(&id, place),
                Gesture::Menu { by_key } => hub.open_menu(&id, by_key),
                Gesture::Leave => hub.io.borrow_mut().leave_from(&id),
            }
        });
    }

    fn tray(&self) {
        let list = {
            let (core, io) = (self.core.borrow(), self.io.borrow());
            core.connected().into_iter().filter_map(|id| io.keys.get(&id).map(|k| (id, k.icon.to_string_lossy().into_owned(), k.label.clone()))).collect()
        };
        super::plugins::set_floats(list);
    }

    fn reveal(&self, id: &str) {
        if let Err(e) = closed::keep_in(&closed::file(), id, false) {
            eprintln!("trindle-ring: a floating button was not shown again: {e}");
            return;
        }
        let connected = self.core.borrow().connected().iter().any(|c| c == id);
        if connected && !self.io.borrow().buttons.contains_key(id) {
            let said = self.core.borrow().said(id);
            self.io.borrow_mut().open_window(id, said);
        }
    }

    fn open_menu(self: &Rc<Self>, id: &str, by_key: bool) {
        let mut io = self.io.borrow_mut();
        io.put_menu_away();
        if by_key {
            io.leave_from(id);
        }
        let Some(win) = io.buttons.get(id) else { return };
        let (at, size, screen) = (win.with(Button::at), f64::from(style::float_size()), io.screen());
        let items = plugins::float_menu_of(&plugins::folder(id).join("app"));
        let (me, lp, button) = (Rc::downgrade(self), io.ctx.lp.clone(), id.to_string());
        let done = Rc::new(move |why: Why| {
            let (me, button) = (me.clone(), button.clone());
            lp.after(Duration::ZERO, move || {
                let Some(hub) = me.upgrade() else { return };
                let mut io = hub.io.borrow_mut();
                io.put_menu_away();
                match why {
                    Why::Hide => {
                        hub.core.borrow_mut().closed_button(&button);
                        io.close_bubble(&button);
                    }
                    Why::Escape if by_key => io.focus_on(&button),
                    _ => {}
                }
            });
        });
        let ctx = io.ctx.clone();
        let closable = self.core.borrow().closable(id);
        if let Some(shown) = menu::open(&ctx, id, items, (at.0, at.1, size), screen, by_key, closable, done) {
            let me = io.hub.clone();
            fading::fade_in(&ctx.lp, &shown, move |set| if let Some(hub) = me.upgrade() {
                if let Some((_, m)) = &hub.io.borrow().menu {
                    set(m);
                }
            });
            io.menu = Some((id.to_string(), shown));
        }
    }
}

fn may_type(id: &str) -> bool {
    summon::record_says(&plugins::folders(), id, &[plugins::FLOAT, plugins::TYPE])
}

impl Io {
    fn screen(&self) -> (f64, f64) {
        let whole = self.ctx.display.places().first().map_or((1280.0, 800.0), |p| (f64::from(p[2]), f64::from(p[3])));
        room(whole, crate::common::ring_or_bar::bar_chosen().then(crate::ring::view::bar::strip_height))
    }

    fn listen(&mut self, hub: &Rc<Hub>, p: &Plugin, key: Key) {
        let Some((fd, _)) = socket::listen(&p.id) else { return };
        self.turn += 1;
        let (me, id, turn, raw) = (Rc::downgrade(hub), p.id.clone(), self.turn, fd.as_raw_fd());
        self.ctx.lp.watch(raw, move |_| match me.upgrade() {
            Some(hub) => hub.accepted(&id, turn),
            None => Flow::Stop,
        });
        self.listeners.insert(p.id.clone(), Listener { fd, turn });
        self.keys.insert(p.id.clone(), key);
    }

    fn forget(&mut self, id: &str) {
        if self.listeners.remove(id).is_some() {
            if let Some(path) = float_socket::path_of(id) {
                socket::remove(&path);
            }
        }
        self.keys.remove(id);
    }

    fn open_window(&mut self, id: &str, said: Said) {
        let Some(key) = self.keys.get(id) else { return };
        let (size, edge, screen) = (f64::from(style::float_size()), f64::from(style::float_edge()), self.screen());
        let at = match places::kept_in(&places::file(), id) {
            Some(place) => float::corner(place, size, screen, edge),
            None => stacked(float::corner(float::START, size, screen, edge), self.buttons.len(), size + edge, edge),
        };
        let (me, name) = (self.hub.clone(), id.to_string());
        let on = Rc::new(move |g| {
            if let Some(hub) = me.upgrade() {
                hub.gesture(&name, g);
            }
        });
        let Some(shown) = button::open(&self.ctx, key.icon.to_string_lossy().into(), key.label.clone(), said, at, screen, on) else { return };
        shown.window.set_visible(true);
        let (me, name) = (self.hub.clone(), id.to_string());
        fading::fade_in(&self.ctx.lp, &shown, move |set| if let Some(hub) = me.upgrade() {
            if let Some(b) = hub.io.borrow().buttons.get(&name) {
                set(b);
            }
        });
        self.buttons.insert(id.to_string(), shown);
    }

    fn placed(&mut self, id: &str, place: float::Place) {
        if let Err(e) = places::keep_in(&places::file(), id, place) {
            eprintln!("trindle-ring: a floating button's place was not kept: {e}");
        }
    }

    fn close_bubble(&mut self, id: &str) {
        if let Err(e) = closed::keep_in(&closed::file(), id, true) {
            eprintln!("trindle-ring: a closed floating button was not kept: {e}");
        }
        self.drop_window(id);
    }

    fn drop_window(&mut self, id: &str) {
        if let Some(gone) = self.buttons.remove(id) {
            fading::fade_out(&self.ctx.lp, gone);
        }
        self.held = keys::still_held(self.held.take(), id);
        if self.menu.as_ref().is_some_and(|(m, _)| m == id) {
            self.put_menu_away();
        }
    }

    fn put_menu_away(&mut self) -> Option<String> {
        let (id, menu) = self.menu.take()?;
        fading::fade_out(&self.ctx.lp, menu);
        Some(id)
    }

    fn tray_soon(&self) {
        let me = self.hub.clone();
        self.ctx.lp.after(Duration::ZERO, move || {
            if let Some(hub) = me.upgrade() {
                hub.tray();
            }
        });
    }
}

impl Outside for Io {
    fn send(&mut self, conn: Conn, text: &str) -> bool {
        self.conns.get(&conn).is_some_and(|fd| socket::send(fd.as_raw_fd(), text))
    }

    fn close(&mut self, conn: Conn) {
        self.conns.remove(&conn);
    }

    fn show(&mut self, id: &str) {
        self.tray_soon();
        if closed::is_in(&closed::file(), id) {
            return;
        }
        self.open_window(id, Said::default());
    }

    fn hide(&mut self, id: &str) {
        self.drop_window(id);
        self.tray_soon();
    }

    fn redraw(&mut self, id: &str, said: &Said) {
        let Some(win) = self.buttons.get(id) else { return };
        win.change(|b| b.set_said(said.clone()));
    }

    fn redraw_in(&mut self, id: &str, wait: Duration) {
        let (me, id) = (self.hub.clone(), id.to_string());
        self.ctx.lp.after(wait, move || {
            if let Some(hub) = me.upgrade() {
                hub.run(|c| c.tick(&id, Instant::now()));
            }
        });
    }

    fn ask(&mut self, words: &str) -> Asked {
        if matches!(self.typing, Typing::Unknown) {
            self.typing = match Typist::connect() {
                Ok(t) => {
                    let (t, me) = (Rc::new(t), self.hub.clone());
                    let mine = t.clone();
                    self.ctx.lp.watch(t.fd(), move |hup| match me.upgrade() {
                        Some(hub) => hub.typing_heard(&mine, hup),
                        None => Flow::Stop,
                    });
                    Typing::Present(t)
                }
                Err(why) => after_no_typist(why),
            };
        }
        match &self.typing {
            Typing::Present(t) if t.words(words) => Asked::Sent,
            Typing::Present(_) | Typing::Unknown => {
                self.typing = Typing::Unknown;
                Asked::Failed
            }
            Typing::Absent => Asked::Missing,
        }
    }

    fn copy(&mut self, words: &str) -> bool {
        crate::common::clipboard::copy_text(words)
    }

    fn selection(&mut self, conn: Conn, id: &str) -> Result<(), &'static str> {
        if !summon::record_says(&plugins::folders(), id, &[plugins::FLOAT, plugins::SELECTION]) {
            return Err(float::NOT_ALLOWED);
        }
        if self.reading >= READS {
            return Err(float::SLOW_DOWN);
        }
        self.reading += 1;
        let me = self.hub.clone();
        crate::common::run::capture(&["trindle-clipboard", "primary"], None, move |ok, out, _| {
            let Some(hub) = me.upgrade() else { return };
            hub.io.borrow_mut().reading -= 1;
            hub.run(|c| c.selected(conn, ok.then_some(out.as_str())));
        });
        Ok(())
    }

}
