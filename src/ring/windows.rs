//! Open windows, from the compositor's list (trindle_windows_v1), the row of desktops (trindle_workspaces_v1) and the keyboard's layouts (trindle_layouts_v1).

use std::cell::RefCell;
use std::os::fd::AsRawFd;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::toolkit::event::{Flow, Loop};
use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::{wl_output::{self, WlOutput}, wl_registry};
use wayland_client::{event_created_child, Connection, Dispatch, EventQueue, Proxy, QueueHandle};
use crate::common::wire::windows::{
    trindle_window_v1::{self, TrindleWindowV1},
    trindle_windows_manager_v1::{self, TrindleWindowsManagerV1},
};
use crate::common::wire::workspaces::trindle_workspaces_manager_v1::{self, TrindleWorkspacesManagerV1};
use crate::common::wire::layouts::trindle_layouts_manager_v1::{self, TrindleLayoutsManagerV1};

const DESKTOPS_SINCE: u32 = 2;
const CHOOSES_SINCE: u32 = 3;

pub type Handle = TrindleWindowV1;

const ACTIVE: u32 = 1;
const MINIMIZED: u32 = 2;
const MAXIMIZED: u32 = 4;
const ATTENTION: u32 = 16;

#[derive(Clone)]
pub struct Window {
    pub handle: TrindleWindowV1,
    pub title: String,
    pub app_id: String,
    pub active: bool,
    pub minimized: bool,
    pub maximized: bool,
    pub attention: bool,
    pub desktop: usize,
    pub screens: Vec<String>,
    on: Vec<WlOutput>,
}

#[derive(Default)]
struct State {
    windows: Vec<Window>,
    row: Option<(usize, usize)>,
    layouts: Option<(Vec<String>, usize)>,
    changed: bool,
    put_away: Vec<TrindleWindowV1>,
    outputs: Vec<(u32, WlOutput, String)>,
}

const NAMED_SINCE: u32 = 4;

pub const FORCE_AFTER: Duration = Duration::from_secs(4);
pub const FORCE_UNTIL: Duration = Duration::from_secs(120);

pub const SETTLED: Duration = Duration::from_millis(400);

thread_local! {
    static MOVED: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

pub fn moved() {
    MOVED.with(|m| m.set(Some(crate::ring::now())));
}

fn settled() -> bool {
    MOVED.with(std::cell::Cell::get).is_none_or(|at| crate::ring::now().saturating_duration_since(at) >= SETTLED)
}

pub fn force_now(ago: Duration, own: bool) -> bool {
    own && ago >= FORCE_AFTER
}

pub struct Windows {
    conn: Connection,
    queue: RefCell<EventQueue<State>>,
    state: RefCell<State>,
    listeners: RefCell<Vec<Box<dyn Fn()>>>,
    desktops: Option<TrindleWorkspacesManagerV1>,
    layouts: Option<TrindleLayoutsManagerV1>,
    closing: RefCell<Vec<(TrindleWindowV1, Instant)>>,
}

impl Windows {
    pub fn start(lp: &Loop) -> Option<Rc<Windows>> {
        let me = Self::connect()?;
        let fd = me.conn.backend().poll_fd().as_raw_fd();
        let weak = Rc::downgrade(&me);
        lp.watch(fd, move |hup| {
            let Some(me) = weak.upgrade() else { return Flow::Stop };
            if hup {
                eprintln!("trindle-ring: the compositor closed the window-list connection");
                return Flow::Stop;
            }
            me.pump();
            Flow::Continue
        });
        Some(me)
    }

    pub fn connect() -> Option<Rc<Windows>> {
        let conn = Connection::connect_to_env().map_err(|e| eprintln!("trindle: no window list: {e}")).ok()?;
        let (globals, mut queue) = registry_queue_init::<State>(&conn).ok()?;
        let qh = queue.handle();
        let mut state = State::default();
        globals.contents().with_list(|list| for g in list.iter().filter(|g| g.interface == "wl_output") {
            bind_output(&mut state, globals.registry(), &qh, g.name, g.version);
        });
        let _manager: Option<TrindleWindowsManagerV1> = globals.bind(&qh, 1..=CHOOSES_SINCE, ()).ok();
        let desktops: Option<TrindleWorkspacesManagerV1> = globals.bind(&qh, 1..=1, ()).ok();
        let layouts: Option<TrindleLayoutsManagerV1> = globals.bind(&qh, 1..=1, ()).ok();
        queue.roundtrip(&mut state).ok()?;
        queue.roundtrip(&mut state).ok()?;

        let me = Rc::new(Windows {
            conn,
            queue: RefCell::new(queue),
            state: RefCell::new(state),
            listeners: RefCell::new(Vec::new()),
            desktops,
            layouts,
            closing: RefCell::new(Vec::new()),
        });
        Some(me)
    }

    pub fn settle(&self) {
        let mut q = self.queue.borrow_mut();
        let _ = q.roundtrip(&mut self.state.borrow_mut());
    }

    fn pump(&self) {
        if let Some(guard) = self.conn.prepare_read() {
            let _ = guard.read();
        }
        let changed = {
            let mut q = self.queue.borrow_mut();
            let mut s = self.state.borrow_mut();
            let _ = q.dispatch_pending(&mut s);
            std::mem::take(&mut s.changed)
        };
        let _ = self.conn.flush();
        if changed {
            moved();
            for f in self.listeners.borrow().iter() {
                f();
            }
        }
    }

    pub fn on_change(&self, f: impl Fn() + 'static) {
        self.listeners.borrow_mut().push(Box::new(f));
    }

    pub fn windows(&self) -> Vec<Window> {
        let st = self.state.borrow();
        st.windows.iter().map(|w| Window { screens: screen_names(&w.on, &st.outputs), ..w.clone() }).collect()
    }

    pub fn desktops(&self) -> (usize, usize) {
        self.state.borrow().row.unwrap_or((1, 0))
    }

    pub fn layouts(&self) -> Option<(Vec<String>, usize)> {
        self.state.borrow().layouts.clone()
    }

    pub fn next_layout(&self) {
        if let Some(l) = &self.layouts {
            l.next();
            let _ = self.conn.flush();
        }
    }

    pub fn go_to_desktop(&self, index: usize) {
        if let Some(d) = &self.desktops {
            d.go(index as u32);
            let _ = self.conn.flush();
        }
    }

    pub fn move_to_desktop(&self, win: &Window, index: usize) {
        if win.handle.version() >= DESKTOPS_SINCE {
            win.handle.move_to_desktop(index as u32);
            let _ = self.conn.flush();
        }
    }

    pub fn activate(&self, win: &Window) {
        match crate::toolkit::window::press_now() {
            Some(serial) if win.handle.version() >= CHOOSES_SINCE && settled() => win.handle.choose(serial),
            _ => win.handle.raise(),
        }
        let _ = self.conn.flush();
    }

    pub fn raise(&self, win: &Window) {
        win.handle.raise();
        let _ = self.conn.flush();
    }

    pub fn show_desktop(&self) {
        let mut st = self.state.borrow_mut();
        let showing: Vec<TrindleWindowV1> =
            st.windows.iter().filter(|w| !w.minimized).map(|w| w.handle.clone()).collect();
        if showing.is_empty() {
            let back = std::mem::take(&mut st.put_away);
            let alive: Vec<_> = back.into_iter().filter(|h| st.windows.iter().any(|w| &w.handle == h)).collect();
            for h in &alive {
                h.change(0, MINIMIZED);
            }
            if let Some(last) = alive.first() {
                last.raise();
            }
        } else {
            for h in &showing {
                h.change(MINIMIZED, 0);
            }
            st.put_away = showing;
        }
        drop(st);
        let _ = self.conn.flush();
    }

    pub fn raise_newest(own: &crate::common::apps::Own) -> bool {
        let Some(list) = Windows::connect() else { return false };
        list.settle();
        let all = list.windows();
        let found = crate::common::apps::newest_of(&all, |w| w.app_id.as_str(), own);
        if let Some(w) = found {
            list.raise(w);
        }
        found.is_some()
    }

    pub fn raise_for(all: &[crate::common::apps::Entry], app: &crate::common::apps::Entry) -> bool {
        let Some(list) = Windows::connect() else { return false };
        list.settle();
        let found = list.windows().into_iter().rev().find(|w| crate::common::apps::owns(all, app, &w.app_id));
        if let Some(w) = &found {
            list.raise(w);
        }
        found.is_some()
    }

    pub fn open_ids() -> Vec<String> {
        let Some(list) = Windows::connect() else { return Vec::new() };
        list.settle();
        list.windows().into_iter().map(|w| w.app_id).collect()
    }

    pub fn raise_key(key: &str) -> bool {
        crate::common::apps::own_key(key).is_some_and(Windows::raise_newest)
    }

    pub fn minimize(&self, win: &Window) {
        win.handle.change(MINIMIZED, 0);
        let _ = self.conn.flush();
    }

    pub fn maximize(&self, win: &Window) {
        if win.maximized {
            win.handle.change(0, MAXIMIZED);
        } else {
            win.handle.change(MAXIMIZED, 0);
        }
        let _ = self.conn.flush();
    }

    pub fn close(&self, win: &Window) {
        win.handle.close();
        let _ = self.conn.flush();
    }

    pub fn close_asked(&self, win: &Window, own: bool) -> bool {
        let mut closing = self.closing.borrow_mut();
        if let Some(i) = closing.iter().position(|(h, _)| h == &win.handle) {
            if force_now(closing[i].1.elapsed(), own) {
                closing.remove(i);
                drop(closing);
                self.close(win);
            }
            return false;
        }
        closing.push((win.handle.clone(), Instant::now()));
        drop(closing);
        self.close(win);
        true
    }

    pub fn close_asked_at(&self, win: &Window) -> Option<Instant> {
        self.closing.borrow().iter().find(|(h, _)| h == &win.handle).map(|(_, t)| *t)
    }

    pub fn force_offered(&self, win: &Window) -> bool {
        self.close_asked_at(win).is_some_and(|t| t.elapsed() >= FORCE_AFTER)
    }

    pub fn forget_closes(&self) {
        let open = self.windows();
        self.closing.borrow_mut().retain(|(h, when)| when.elapsed() < FORCE_UNTIL && open.iter().any(|w| &w.handle == h));
    }
}

fn screen_names(on: &[WlOutput], outputs: &[(u32, WlOutput, String)]) -> Vec<String> {
    on.iter().filter_map(|o| outputs.iter().find(|(_, out, n)| out == o && !n.is_empty()).map(|(_, _, n)| n.clone())).collect()
}

fn bind_output(state: &mut State, registry: &wl_registry::WlRegistry, qh: &QueueHandle<State>, name: u32, version: u32) {
    if version >= NAMED_SINCE {
        let output: WlOutput = registry.bind(name, NAMED_SINCE, qh, ());
        state.outputs.push((name, output, String::new()));
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(state: &mut Self, registry: &wl_registry::WlRegistry, event: wl_registry::Event, _: &GlobalListContents,
             _: &Connection, qh: &QueueHandle<Self>) {
        match event {
            wl_registry::Event::Global { name, interface, version } if interface == "wl_output" => bind_output(state, registry, qh, name, version),
            wl_registry::Event::GlobalRemove { name } => {
                if let Some(i) = state.outputs.iter().position(|(n, _, _)| *n == name) {
                    let (_, gone, _) = state.outputs.remove(i);
                    state.windows.iter_mut().for_each(|w| w.on.retain(|o| o != &gone));
                    gone.release();
                    state.changed = true;
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<WlOutput, ()> for State {
    fn event(state: &mut Self, output: &WlOutput, event: wl_output::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wl_output::Event::Name { name } = event {
            if let Some(o) = state.outputs.iter_mut().find(|(_, o, _)| o == output) {
                o.2 = name;
                state.changed = true;
            }
        }
    }
}

impl Dispatch<TrindleWindowsManagerV1, ()> for State {
    fn event(state: &mut Self, _: &TrindleWindowsManagerV1, event: trindle_windows_manager_v1::Event,
             _: &(), _: &Connection, _: &QueueHandle<Self>) {
        let trindle_windows_manager_v1::Event::Window { window } = event;
        state.windows.push(Window { handle: window, title: String::new(), app_id: String::new(),
                                    active: false, minimized: false, maximized: false, attention: false, desktop: 0,
                                    screens: Vec::new(), on: Vec::new() });
    }

    event_created_child!(State, TrindleWindowsManagerV1, [
        trindle_windows_manager_v1::EVT_WINDOW_OPCODE => (TrindleWindowV1, ()),
    ]);
}

impl Dispatch<TrindleWindowV1, ()> for State {
    fn event(state: &mut Self, handle: &TrindleWindowV1, event: trindle_window_v1::Event,
             _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use trindle_window_v1::Event as E;
        let Some(i) = state.windows.iter().position(|w| &w.handle == handle) else { return };
        match event {
            E::Title { title } => state.windows[i].title = title,
            E::AppId { app_id } => state.windows[i].app_id = app_id,
            E::Flags { flags } => {
                state.windows[i].maximized = flags & MAXIMIZED != 0;
                state.windows[i].minimized = flags & MINIMIZED != 0;
                state.windows[i].active = flags & ACTIVE != 0;
                state.windows[i].attention = flags & ATTENTION != 0;
            }
            E::Desktop { index } => state.windows[i].desktop = index as usize,
            E::Enter { output } if !state.windows[i].on.contains(&output) => state.windows[i].on.push(output),
            E::Leave { output } => state.windows[i].on.retain(|o| o != &output),
            E::Done => state.changed = true,
            E::Gone => {
                state.windows.remove(i);
                handle.destroy();
                state.changed = true;
            }
            _ => {}
        }
    }
}

impl Dispatch<TrindleWorkspacesManagerV1, ()> for State {
    fn event(state: &mut Self, _: &TrindleWorkspacesManagerV1, event: trindle_workspaces_manager_v1::Event,
             _: &(), _: &Connection, _: &QueueHandle<Self>) {
        let trindle_workspaces_manager_v1::Event::Row { count, showing } = event;
        state.row = Some(desktop_row(count, showing));
        state.changed = true;
    }
}

impl Dispatch<TrindleLayoutsManagerV1, ()> for State {
    fn event(state: &mut Self, _: &TrindleLayoutsManagerV1, event: trindle_layouts_manager_v1::Event,
             _: &(), _: &Connection, _: &QueueHandle<Self>) {
        let trindle_layouts_manager_v1::Event::Layouts { names, typing } = event;
        state.layouts = Some(layouts_told(&names, typing));
        state.changed = true;
    }
}

const MOST_LAYOUTS: usize = 8;

pub fn layouts_told(names: &str, typing: u32) -> (Vec<String>, usize) {
    let names: Vec<String> = names.lines().take(MOST_LAYOUTS).map(str::to_string).collect();
    let typing = (typing as usize).min(names.len().saturating_sub(1));
    (names, typing)
}

pub fn desktop_row(count: u32, showing: u32) -> (usize, usize) {
    let count = (count as usize).clamp(1, crate::common::desktops::MOST);
    (count, (showing as usize).min(count - 1))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_redraw_another_program_asked_for_counts_as_moving_the_bar() {
        let code = crate::common::source::code(include_str!("mod.rs"));
        let arm = &code[code.find("Do::Redraw =>").expect("the redraw arm")..];
        assert!(arm[..arm.find('}').unwrap()].contains("windows::moved()"));
    }

    #[test]
    fn a_row_from_the_compositor_is_held_to_what_the_ring_shows() {
        assert_eq!(super::desktop_row(4, 2), (4, 2));
        assert_eq!(super::desktop_row(0, 0), (1, 0));
        assert_eq!(super::desktop_row(u32::MAX, u32::MAX), (9, 8));
        assert_eq!(super::desktop_row(3, 7), (3, 2));
    }

    #[test]
    fn layouts_from_the_compositor_are_held_to_what_the_ring_keeps() {
        assert_eq!(super::layouts_told("English (UK)\nRussian", 1), (vec!["English (UK)".to_string(), "Russian".to_string()], 1));
        assert_eq!(super::layouts_told("English (UK)", 5), (vec!["English (UK)".to_string()], 0));
        assert_eq!(super::layouts_told("", 0), (Vec::new(), 0));
        assert_eq!(super::layouts_told(&"x\n".repeat(50), u32::MAX).0.len(), super::MOST_LAYOUTS);
    }
}
