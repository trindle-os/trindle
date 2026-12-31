// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! The lock screen, as the compositor keeps it (ext-session-lock-v1).
//! trindle-lock asks for a lock and draws one surface on every screen; from
//! that moment the screens show nothing but those surfaces, black where one
//! has not come yet, and the keyboard and pointer go only to them.
//!
//! Any program outside every box may ask for a lock, and the screens go dark
//! at once, but only the lock screen the compositor started itself, on a
//! connection of its own, holds the lock, draws on it and unlocks it.
//!
//! The lock belongs to the compositor, not to trindle-lock: if trindle-lock
//! crashes or is killed, the screens stay locked and dark, and only a new
//! lock screen can unlock them. Nothing but the lock that holds can unlock,
//! so another program asking for a lock and then letting it go opens nothing.
//!
//! One exception, Pocketkey's unlock question: drawn over the lock on its
//! screen and given a press from a plugged-in device on its own area.

use std::time::{Duration, Instant};

use smithay::{
    backend::renderer::{
        element::{
            surface::{render_elements_from_surface_tree, WaylandSurfaceRenderElement},
            AsRenderElements, Kind,
        },
        Color32F, ImportAll, Renderer,
    },
    desktop::{layer_map_for_output, LayerSurface, WindowSurfaceType},
    input::{keyboard::Keysym, pointer::MotionEvent},
    output::Output,
    reexports::{
        wayland_protocols::ext::session_lock::v1::server::{
            ext_session_lock_manager_v1::ExtSessionLockManagerV1,
            ext_session_lock_surface_v1::ExtSessionLockSurfaceV1,
            ext_session_lock_v1::{self, ExtSessionLockV1},
        },
        wayland_server::{
            protocol::{wl_output::WlOutput, wl_surface::WlSurface},
            Client, DataInit, Dispatch, DisplayHandle, Resource,
        },
    },
    utils::{IsAlive, Logical, Point, Scale, Size, SERIAL_COUNTER},
    wayland::{
        session_lock::{
            ExtLockSurfaceUserData, LockSurface, SessionLockHandler, SessionLockManagerGlobalData,
            SessionLockManagerState, SessionLockState, SessionLocker,
        },
        shell::wlr_layer::Layer,
    },
};
use tracing::info;

pub const LOG: &str = module_path!();

use crate::{
    focus::{KeyboardFocusTarget, PointerFocusTarget},
    state::{ClientState, Compose, Backend},
};

pub const LOCK_COLOR: Color32F = Color32F::new(0.0, 0.0, 0.0, 1.0);

pub const UNLOCK_QUESTION: &str = "trindle-pocketkey-unlock";

pub const SETTLE: Duration = Duration::from_millis(600);

#[derive(Debug, Default)]
pub struct Plugged {
    pub(crate) now: bool,
    pub(crate) at: Option<Point<f64, Logical>>,
    pub(crate) kept: Vec<u32>,
}

pub fn is_unlock_question(layer: &LayerSurface) -> bool {
    layer.layer() == Layer::Overlay && layer.namespace() == UNLOCK_QUESTION && crate::trusted::counts(layer)
}

pub fn reaches_question(plugged: bool, placed: bool, shown_for: Duration) -> bool {
    plugged && placed && shown_for >= SETTLE
}

fn root_of(surface: &WlSurface) -> WlSurface {
    let mut root = surface.clone();
    while let Some(parent) = smithay::wayland::compositor::get_parent(&root) {
        root = parent;
    }
    root
}

#[derive(Debug, Default)]
pub struct SessionLock {
    active: bool,
    lock: Option<ExtSessionLockV1>,
    pending: Option<SessionLocker>,
    askers: Vec<SessionLocker>,
    resting: bool,
    blanked: Vec<Output>,
    surfaces: Vec<(Output, LockSurface)>,
    focus_before: Option<KeyboardFocusTarget>,
    pub(crate) locked_at: Option<std::time::Instant>,
    questions: Vec<(WlSurface, Instant)>,
    revive: Revive,
    first_drawn: std::cell::Cell<Option<Instant>>,
    pub(crate) count: crate::lock_tries::Keeper,
    pub(crate) hands: bool,
}

const MOST_ASKERS: usize = 4;

thread_local! {
    static UNLOCKED: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

pub fn unlock_shade() -> Option<f32> {
    let shade = shade_at(UNLOCKED.with(|u| u.get())?, Instant::now(), crate::animate::pace());
    if shade.is_none() {
        UNLOCKED.with(|u| u.set(None));
    }
    shade
}

fn shade_at(unlocked: Instant, now: Instant, pace: crate::animate::Pace) -> Option<f32> {
    let p = pace.at_from(unlocked, now);
    (p < 1.0).then_some((1.0 - p) as f32)
}

fn lock_solid(since: Instant, now: Instant, pace: crate::animate::Pace) -> f32 {
    pace.at_from(since, now) as f32
}

const LOCK_SCREEN: &str = "trindle-lock";
const FIRST_REVIVE_WAIT: Duration = Duration::from_secs(2);
const LONGEST_REVIVE_WAIT: Duration = Duration::from_secs(60);

#[derive(Debug, Default)]
struct Revive {
    starts: u32,
    next: Option<Instant>,
}

impl Revive {
    fn due(&mut self, active: bool, held: bool, now: Instant) -> bool {
        if !active || held || self.next.is_some_and(|next| now < next) {
            return false;
        }
        let wait = FIRST_REVIVE_WAIT.checked_mul(1u32.checked_shl(self.starts).unwrap_or(u32::MAX))
            .map_or(LONGEST_REVIVE_WAIT, |w| w.min(LONGEST_REVIVE_WAIT));
        self.starts = self.starts.saturating_add(1);
        self.next = Some(now + wait);
        true
    }
}

fn locked_hint(locked: bool) {
    use std::sync::{mpsc, OnceLock};
    if cfg!(test) {
        return;
    }
    static HINTS: OnceLock<Option<mpsc::Sender<bool>>> = OnceLock::new();
    let tx = HINTS.get_or_init(|| {
        let (tx, rx) = mpsc::channel();
        let started = std::thread::Builder::new().name("locked-hint".into())
            .spawn(move || send_hints(&rx, zbus::blocking::Connection::system));
        started.map_err(|e| tracing::warn!("the lock cannot be told to logind: {e}")).ok().map(|_| tx)
    });
    if tx.as_ref().is_none_or(|tx| tx.send(locked).is_err()) {
        tracing::warn!(locked, "logind was not told whether the screen is locked");
    }
}

fn send_hints(rx: &std::sync::mpsc::Receiver<bool>, connect: impl Fn() -> zbus::Result<zbus::blocking::Connection>) {
    let mut bus = None;
    while let Ok(mut locked) = rx.recv() {
        while let Ok(newer) = rx.try_recv() {
            locked = newer;
        }
        if bus.is_none() {
            bus = connect().map_err(|e| tracing::warn!("no system bus to tell logind the lock: {e}")).ok();
        }
        let Some(conn) = &bus else { continue };
        let said = conn.call_method(Some("org.freedesktop.login1"), "/org/freedesktop/login1/session/auto",
                                    Some("org.freedesktop.login1.Session"), "SetLockedHint", &(locked,));
        if let Err(e) = said {
            tracing::warn!(locked, "logind's locked hint was not set: {e}");
            bus = None;
        }
    }
}

impl SessionLock {
    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn surface_on(&self, output: &Output) -> Option<&WlSurface> {
        self.surfaces
            .iter()
            .find(|(o, s)| o == output && s.alive())
            .map(|(_, s)| s.wl_surface())
    }

    fn is_lock_surface(&self, surface: &WlSurface) -> bool {
        self.surfaces.iter().any(|(_, s)| s.wl_surface() == surface)
    }

    pub fn render_elements<R>(&self, renderer: &mut R, output: &Output) -> Vec<WaylandSurfaceRenderElement<R>>
    where
        R: Renderer + ImportAll,
        R::TextureId: Clone + 'static,
    {
        let scale: Scale<f64> = output.current_scale().fractional_scale().into();
        let mut shown = Vec::new();
        {
            let map = layer_map_for_output(output);
            for layer in map.layers().rev().filter(|l| is_unlock_question(l)) {
                let Some(geo) = map.layer_geometry(layer) else { continue };
                let loc = geo.loc.to_physical_precise_round(scale);
                shown.extend(AsRenderElements::<R>::render_elements::<WaylandSurfaceRenderElement<R>>(layer, renderer, loc, scale, 1.0));
            }
        }
        if let Some(surface) = self.surface_on(output) {
            let since = self.first_drawn.get().unwrap_or_else(Instant::now);
            self.first_drawn.set(Some(since));
            let alpha = lock_solid(since, Instant::now(), crate::animate::pace());
            shown.extend(render_elements_from_surface_tree(renderer, surface, (0, 0), scale, alpha, Kind::Unspecified));
        }
        shown
    }
}

fn all_blank<'a>(
    screens: impl IntoIterator<Item = &'a Output>,
    blanked: &[Output],
    is_off: impl Fn(&Output) -> bool,
) -> bool {
    screens.into_iter().all(|o| blanked.contains(o) || is_off(o))
}

pub fn works_while_locked(keysym: Keysym) -> bool {
    (Keysym::XF86_Switch_VT_1.raw()..=Keysym::XF86_Switch_VT_12.raw()).contains(&keysym.raw())
}

impl<BackendData: Backend> Compose<BackendData> {
    pub fn is_locked(&self) -> bool {
        self.session_lock.active
    }

    #[cfg(test)]
    pub(crate) fn lock_for_rig(&mut self) {
        self.session_lock.hands = false;
        self.session_lock.active = true;
    }

    #[cfg(test)]
    pub(crate) fn unlock_for_rig(&mut self) {
        self.session_lock.active = false;
    }

    fn lock_size(&self, output: &Output) -> Size<u32, Logical> {
        let size = self.space.output_geometry(output).map(|g| g.size).unwrap_or_default();
        Size::from((size.w.max(1) as u32, size.h.max(1) as u32))
    }

    pub fn lock_frame_shown(&mut self, output: &Output) {
        let lock = &mut self.session_lock;
        if lock.active && !lock.blanked.contains(output) {
            lock.blanked.push(output.clone());
            self.confirm_lock_if_blank();
        }
    }

    fn confirm_lock_if_blank(&mut self) {
        let lock = &self.session_lock;
        if lock.pending.is_none() && lock.askers.is_empty() {
            return;
        }
        let backend = &self.backend_data;
        if all_blank(self.space.outputs(), &lock.blanked, |o| backend.output_power(o) == Some(false)) {
            if let Some(locker) = self.session_lock.pending.take() {
                locker.lock();
                info!("Screen locked");
            }
            self.session_lock.askers.clear();
        }
    }

    pub fn focus_lock_at(&mut self, location: Point<f64, Logical>) {
        let lock = &self.session_lock;
        let under = self.space.output_under(location).next();
        let surface = under
            .and_then(|o| lock.surface_on(o))
            .or_else(|| lock.surfaces.iter().find(|(_, s)| s.alive()).map(|(_, s)| s.wl_surface()))
            .cloned();
        let target = surface.map(KeyboardFocusTarget::LockSurface);
        let keyboard = self.seat.get_keyboard().unwrap();
        if keyboard.current_focus() != target {
            info!(on_lock_surface = target.is_some(), "the keyboard goes to the lock screen");
            self.give_keyboard(target, SERIAL_COUNTER.next_serial());
        }
    }

    pub fn lock_surface_under(
        &self,
        location: Point<f64, Logical>,
    ) -> Option<(PointerFocusTarget, Point<f64, Logical>)> {
        self.question_under(location).or_else(|| self.lock_only_under(location))
    }

    pub fn lock_only_under(
        &self,
        location: Point<f64, Logical>,
    ) -> Option<(PointerFocusTarget, Point<f64, Logical>)> {
        let output = self.space.output_under(location).next()?;
        let origin = self.space.output_geometry(output)?.loc.to_f64();
        let surface = self.session_lock.surface_on(output)?;
        Some((PointerFocusTarget::WlSurface(surface.clone()), origin))
    }

    fn question_under(&self, location: Point<f64, Logical>) -> Option<(PointerFocusTarget, Point<f64, Logical>)> {
        if !self.session_lock.active {
            return None;
        }
        let output = self.space.output_under(location).next()?;
        let origin = self.space.output_geometry(output)?.loc;
        let map = layer_map_for_output(output);
        let at = location - origin.to_f64();
        let layer = crate::shell::layer_taking_input(&map, &[Layer::Overlay], at, is_unlock_question)?;
        let loc = map.layer_geometry(layer)?.loc;
        let (surface, inner) = layer.surface_under(at - loc.to_f64(), WindowSurfaceType::ALL)?;
        Some((PointerFocusTarget::from(surface), (inner + loc + origin).to_f64()))
    }

    fn note_questions(&mut self) {
        if !self.session_lock.active {
            return;
        }
        let out: Vec<WlSurface> = self
            .space
            .outputs()
            .flat_map(|o| layer_map_for_output(o).layers().filter(|l| is_unlock_question(l)).map(|l| l.wl_surface().clone()).collect::<Vec<_>>())
            .collect();
        let now = crate::instant::now();
        let seen = &mut self.session_lock.questions;
        seen.retain(|(s, _)| out.contains(s));
        for surface in out {
            if !seen.iter().any(|(s, _)| *s == surface) {
                seen.push((surface, now));
            }
        }
    }

    pub(crate) fn press_on_question(&mut self, targets: &[Option<PointerFocusTarget>], mouse: bool) -> Option<bool> {
        let placed = !mouse || self.plugged.at == Some(self.pointer.current_location());
        if !self.session_lock.active {
            let on = targets.iter().flatten().any(|t| matches!(t, PointerFocusTarget::WlSurface(s) if crate::trusted::is_trusted(&root_of(s))));
            return on.then(|| reaches_question(self.plugged.now, placed, SETTLE));
        }
        self.note_questions();
        let shown_for = targets.iter().flatten().find_map(|t| match t {
            PointerFocusTarget::WlSurface(s) => {
                let root = root_of(s);
                self.session_lock.questions.iter().find(|(q, _)| *q == root).map(|(_, at)| crate::instant::now().saturating_duration_since(*at))
            }
            _ => None,
        })?;
        Some(reaches_question(self.plugged.now, placed, shown_for))
    }

    pub(crate) fn through_door(&mut self, plugged: bool, moves: bool, pressed: bool, handle: impl FnOnce(&mut Self)) {
        if pressed {
            self.session_lock.hands = true;
        }
        let before = std::mem::replace(&mut self.plugged.now, plugged);
        handle(self);
        self.plugged.now = before;
        if plugged && moves {
            self.plugged.at = Some(self.pointer.current_location());
        }
    }

    pub fn refresh_session_lock(&mut self) {
        if !self.session_lock.active {
            return;
        }
        self.note_questions();
        let lock = &mut self.session_lock;
        lock.surfaces.retain(|(_, s)| s.alive());
        if lock.pending.as_ref().is_some_and(|p| !p.ext_session_lock().is_alive()) {
            lock.pending = None;
        }
        lock.askers.retain(|a| a.ext_session_lock().is_alive());
        let held = lock.lock.as_ref().is_some_and(|l| l.is_alive());
        if lock.revive.due(lock.active, held, Instant::now()) {
            let resting = std::mem::take(&mut lock.resting);
            info!("Locked with no lock screen; starting one");
            if !cfg!(test) {
                self.start_lock_screen(resting);
            }
        }

        let surfaces: Vec<(Output, LockSurface)> = self.session_lock.surfaces.clone();
        for (output, surface) in surfaces {
            let size = self.lock_size(&output);
            surface.with_pending_state(|state| state.size = Some(size));
            surface.send_configure();
        }

        self.confirm_lock_if_blank();

        let keyboard = self.seat.get_keyboard().unwrap();
        let on_lock = keyboard.current_focus().is_some_and(|f| match f {
            KeyboardFocusTarget::LockSurface(s) => s.alive() && self.session_lock.is_lock_surface(&s),
            _ => false,
        });
        let location = self.pointer.current_location();
        if !on_lock {
            self.focus_lock_at(location);
        }
        self.repoint(location);
    }

    fn repoint(&mut self, location: Point<f64, Logical>) {
        let under = self.surface_under(location);
        let pointer = self.pointer.clone();
        if pointer.current_focus() == under.as_ref().map(|(target, _)| target.clone()) {
            return;
        }
        pointer.motion(
            self,
            under,
            &MotionEvent {
                location,
                serial: SERIAL_COUNTER.next_serial(),
                time: self.clock.now().as_millis(),
            },
        );
        pointer.frame(self);
    }

    fn start_lock_screen(&mut self, resting: bool) where BackendData: 'static {
        let Some(program) = crate::session::launch().ring.or_else(crate::own_ring::program) else {
            tracing::error!("there is no lock screen to start beside the compositor");
            return;
        };
        let mut words = vec!["--now".to_string()];
        words.extend(resting.then(|| "--resting".into()));
        let state = ClientState { lock_screen: true, ..ClientState::default() };
        let mut display = self.display_handle.clone();
        let count = self.count_socket();
        self.session_lock.count.new_lock_screen();
        let more: Vec<_> = count.iter().map(|c| (crate::lock_tries::NAME, c)).collect();
        let started = crate::own_ring::start_on(&program, LOCK_SCREEN, std::os::unix::net::UnixStream::pair(), None, None, &more, &words, |ours| {
            display.insert_client(ours, std::sync::Arc::new(state)).map(|_| ())
        });
        match started {
            Ok(child) => crate::session::let_go(child),
            Err(e) => tracing::error!("the lock screen could not be started: {e}"),
        }
    }

    pub(crate) fn count_socket(&mut self) -> Option<std::os::fd::OwnedFd> where BackendData: 'static {
        use smithay::reexports::calloop::{generic::Generic, Interest, Mode, PostAction};
        use std::io::{Read, Write};
        let (ours, theirs) = std::os::unix::net::UnixStream::pair().ok()?;
        ours.set_nonblocking(true).ok()?;
        let mut talk = ours.try_clone().ok()?;
        let mut inbox = Vec::new();
        let source = Generic::new(ours, Interest::READ, Mode::Level);
        let added = self.handle.insert_source(source, move |_, _, data| {
            let mut buf = [0u8; 64];
            let ours = &mut talk;
            loop {
                match ours.read(&mut buf) {
                    Ok(0) => return Ok(PostAction::Remove),
                    Ok(n) => inbox.extend_from_slice(&buf[..n]),
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(_) => return Ok(PostAction::Remove),
                }
                let Some(out) = data.session_lock.count.hear(&mut inbox, crate::lock_tries::boot_now()) else {
                    tracing::warn!("the lock screen said something that is not ours about the count; its socket is closed");
                    return Ok(PostAction::Remove);
                };
                if ours.write_all(&out).is_err() {
                    return Ok(PostAction::Remove);
                }
            }
            Ok(PostAction::Continue)
        });
        if let Err(e) = added {
            tracing::warn!("the lock's count cannot be asked: {e}");
            return None;
        }
        Some(theirs.into())
    }

    fn go_dark(&mut self) {
        if self.session_lock.active {
            return;
        }
        info!("Locking the screen");
        self.session_lock.locked_at = Some(std::time::Instant::now());
        self.session_lock.count.begin(crate::lock_tries::boot_now().unwrap_or(0));
        self.end_capture(Some(crate::protocols::input_capture::capture::DeactivatedReason::Locked), None);
        let keyboard = self.seat.get_keyboard().unwrap();
        self.session_lock.focus_before = keyboard.current_focus();
        keyboard.unset_grab(self);
        let pointer = self.pointer.clone();
        pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), self.clock.now().as_millis());
        self.dnd_icon = None;
        self.cursor_status = smithay::input::pointer::CursorImageStatus::default_named();
        self.release_key = None;
        self.released_bind = None;
        crate::locked::mark(true);
        locked_hint(true);
        self.session_lock.hands = false;
        self.session_lock.active = true;
    }

    pub fn focus_after_unlock(&mut self, target: KeyboardFocusTarget) {
        self.session_lock.focus_before = Some(target);
    }
}

fn is_lock_screen(client: &Client) -> bool {
    client.get_data::<ClientState>().is_some_and(|s| s.lock_screen)
}

const MOST_WORDS: u64 = 4096;

fn asks_for_rest(client: &Client, display: &DisplayHandle) -> bool {
    let Ok(c) = client.get_credentials(display) else { return false };
    let Some(pidfd) = u32::try_from(c.pid).ok().and_then(crate::peer::pidfd_open) else { return false };
    words_ask_for_rest(&format!("/proc/{}/cmdline", c.pid)) && crate::peer::signal(&pidfd, 0)
}

fn words_ask_for_rest(at: &str) -> bool {
    use std::io::Read;
    let mut words = Vec::new();
    std::fs::File::open(at).and_then(|f| f.take(MOST_WORDS).read_to_end(&mut words)).is_ok()
        && words.split(|b| *b == 0).any(|w| w == b"--resting")
}

pub fn is_flow_client(client: &Client) -> bool {
    crate::virtual_input::from_box(client)
        && crate::virtual_input::may_control(client)
        && crate::virtual_input::app_id_of(client).is_some_and(|id| crate::own_hands::is_flow(&id))
}

impl<BackendData: Backend + 'static> crate::protocols::unlock::UnlockHandler for Compose<BackendData> {
    fn unlock_with_pin(&mut self, client: &Client, pin: &str) -> Result<(), String> {
        use crate::flow_unlock::{judge, Verdict};
        if !is_flow_client(client) {
            info!("An unlock was asked for by a program that is not Flow; refused");
            return Err(String::new());
        }
        let lock = &self.session_lock;
        let holds = lock.active && lock.pending.is_none() && lock.lock.as_ref().is_some_and(|l| l.is_alive());
        let since = lock.locked_at.map_or(std::time::Duration::MAX, |at| at.elapsed());
        let pins = lock.count.tries().pins();
        match judge(holds, crate::pin::is_set(), since, crate::pin::minutes(), pins, pin, crate::pin::check) {
            Verdict::No(words, tried) => {
                if tried {
                    self.session_lock.count.wrong(crate::lock_tries::boot_now(), true);
                }
                info!("Flow asked to unlock; refused: {words}");
                Err(words)
            }
            Verdict::Unlock => {
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
                if let Err(e) = crate::flow_unlock::note(&crate::flow_unlock::notes(), now) {
                    tracing::warn!("Flow's unlock was not written to the unlock notes: {e}");
                }
                self.session_lock.count.by_pin();
                info!("Flow unlocked the screen with the PIN");
                if let Some(lock) = self.session_lock.lock.clone() {
                    lock.finished();
                }
                self.unlock();
                Ok(())
            }
        }
    }
}

crate::delegate_unlock!(@<BackendData: Backend + 'static> Compose<BackendData>);

impl<BackendData: Backend + 'static> SessionLockHandler for Compose<BackendData> {
    fn lock_state(&mut self) -> &mut SessionLockManagerState {
        &mut self.session_lock_state
    }

    fn lock(&mut self, confirmation: SessionLocker) {
        let held = self.session_lock.lock.as_ref().is_some_and(|l| l.is_alive());
        let client = confirmation.ext_session_lock().client();
        if client.as_ref().is_some_and(is_lock_screen) {
            if held {
                info!("A second lock screen; refused");
                return;
            }
            self.go_dark();
            self.session_lock.lock = Some(confirmation.ext_session_lock().clone());
            self.session_lock.pending = Some(confirmation);
        } else {
            let lock = &self.session_lock;
            if lock.askers.len() >= MOST_ASKERS || lock.askers.iter().any(|a| a.ext_session_lock().client() == client) {
                info!("A lock asked for again while others wait; refused");
                return;
            }
            info!(held, "A program asked for the lock");
            self.go_dark();
            self.session_lock.resting = !held && client.as_ref().is_some_and(|c| asks_for_rest(c, &self.display_handle));
            self.session_lock.askers.push(confirmation);
        }
        self.session_lock.surfaces.retain(|(_, s)| s.alive());
        self.note_questions();
        self.confirm_lock_if_blank();
        let location = self.pointer.current_location();
        self.focus_lock_at(location);
        self.repoint(location);
    }

    fn unlock(&mut self) {
        info!("Unlocking the screen");
        let mut lock = std::mem::take(&mut self.session_lock);
        self.session_lock.count = std::mem::take(&mut lock.count);
        self.session_lock.count.ended();
        if crate::animate::pace().moves() {
            UNLOCKED.with(|u| u.set(Some(Instant::now())));
        }
        crate::locked::mark(false);
        locked_hint(false);
        self.backend_data.unlocked();
        let keyboard = self.seat.get_keyboard().unwrap();
        match lock.focus_before.filter(|f| f.alive() && crate::panel::may_have_keys(f)) {
            Some(target) => keyboard.set_focus(self, Some(target), SERIAL_COUNTER.next_serial()),
            None => self.focus_topmost(),
        }
        self.repoint(self.pointer.current_location());
    }

    fn new_surface(&mut self, surface: LockSurface, wl_output: WlOutput) {
        let Some(output) = Output::from_resource(&wl_output) else {
            return;
        };
        let from_holder = self.session_lock.lock.as_ref().is_some_and(|lock| {
            let owner = lock.client();
            owner.is_some() && owner == surface.wl_surface().client()
        });
        if !self.session_lock.active || !from_holder {
            return;
        }
        let size = self.lock_size(&output);
        surface.with_pending_state(|state| state.size = Some(size));
        output.enter(surface.wl_surface());
        let lock = &mut self.session_lock;
        lock.surfaces.retain(|(o, s)| s.alive() && o != &output);
        lock.surfaces.push((output, surface));
        let location = self.pointer.current_location();
        self.focus_lock_at(location);
        self.repoint(location);
    }
}

impl<BackendData: Backend + 'static> Dispatch<ExtSessionLockV1, SessionLockState> for Compose<BackendData> {
    fn request(
        state: &mut Self,
        client: &Client,
        resource: &ExtSessionLockV1,
        request: ext_session_lock_v1::Request,
        data: &SessionLockState,
        dh: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        if let ext_session_lock_v1::Request::UnlockAndDestroy = request {
            let lock = &state.session_lock;
            let holds = lock.active && lock.pending.is_none() && lock.lock.as_ref() == Some(resource);
            if !holds {
                resource.post_error(ext_session_lock_v1::Error::InvalidUnlock, "This lock does not hold the session.");
                return;
            }
        }
        <SessionLockManagerState as Dispatch<ExtSessionLockV1, SessionLockState, Self>>::request(
            state, client, resource, request, data, dh, data_init,
        );
    }
}

smithay::reexports::wayland_server::delegate_global_dispatch!(@<BackendData: Backend + 'static> Compose<BackendData>: [
    ExtSessionLockManagerV1: SessionLockManagerGlobalData
] => SessionLockManagerState);
smithay::reexports::wayland_server::delegate_dispatch!(@<BackendData: Backend + 'static> Compose<BackendData>: [
    ExtSessionLockManagerV1: ()
] => SessionLockManagerState);
smithay::reexports::wayland_server::delegate_dispatch!(@<BackendData: Backend + 'static> Compose<BackendData>: [
    ExtSessionLockSurfaceV1: ExtLockSurfaceUserData
] => SessionLockManagerState);

#[cfg(test)]
mod tests {
    use super::*;
    use smithay::output::{PhysicalProperties, Subpixel};

    fn screen(name: &str) -> Output {
        Output::new(
            name.into(),
            PhysicalProperties { size: (0, 0).into(), subpixel: Subpixel::Unknown, make: "".into(), model: "".into() },
        )
    }

    fn paced(reduced: bool) -> crate::animate::Pace {
        crate::animate::Pace { time: Duration::from_millis(240), ease: trindle_toolkit::motion::Ease::Out, reduced }
    }

    #[test]
    fn the_lock_screen_fades_in_over_the_dark_and_the_dark_fades_off_after_unlocking() {
        let now = crate::rig::origin();
        assert!(lock_solid(now, now, paced(false)) < 0.2, "the lock screen came at once");
        assert_eq!(lock_solid(now - Duration::from_millis(240), now, paced(false)), 1.0);
        let shade = shade_at(now, now, paced(false)).expect("the dark is there as the lock goes");
        assert!(shade > 0.8, "{shade}");
        assert_eq!(shade_at(now - Duration::from_millis(240), now, paced(false)), None);
    }

    #[test]
    fn with_motion_reduced_the_lock_comes_and_goes_at_once() {
        let now = crate::rig::origin();
        assert_eq!(lock_solid(now, now, paced(true)), 1.0);
        assert_eq!(shade_at(now, now, paced(true)), None);
    }

    #[test]
    fn locked_only_once_every_screen_is_blank_or_off() {
        let (a, b) = (screen("A"), screen("B"));
        let screens = [a.clone(), b.clone()];
        let on = |_: &Output| false;
        assert!(!all_blank(&screens, &[], on));
        assert!(!all_blank(&screens, std::slice::from_ref(&a), on));
        assert!(all_blank(&screens, &[a.clone(), b.clone()], on));
        let b_off = |o: &Output| o.name() == "B";
        assert!(all_blank(&screens, std::slice::from_ref(&a), b_off));
        assert!(all_blank(&[], &[], on));
    }

    #[test]
    fn a_press_reaches_the_question_only_when_plugged_in_placed_and_settled() {
        let long = SETTLE + Duration::from_millis(1);
        assert!(reaches_question(true, true, long));
        assert!(reaches_question(true, true, SETTLE));
        assert!(!reaches_question(false, true, long), "a press no plugged-in device made");
        assert!(!reaches_question(true, false, long), "a click after a made-up move");
        assert!(!reaches_question(true, true, SETTLE - Duration::from_millis(1)), "a click before it settled");
    }

    mod live {
        use std::time::Duration;

        use crate::rig::{alone, Rig, KEY_A};
        use crate::state::ClientState;

        use super::super::{SETTLE, UNLOCK_QUESTION};

        const BTN_LEFT: u32 = 0x110;
        const KEY_ENTER: u32 = 28;
        const KEY_ESC: u32 = 1;
        const SIZE: (i32, i32) = (400, 300);
        const AREA: [i32; 4] = [100, 200, 200, 60];
        const YES: (f64, f64) = (0.5, 0.6);
        const ABOVE: (f64, f64) = (0.5, 0.375);
        const NONE: [u32; 0] = [];

        fn root(rig: &mut Rig) -> usize {
            rig.join(ClientState { from_root: true, ..ClientState::default() })
        }

        fn locked(rig: &mut Rig) -> usize {
            let locker = rig.lock_screen();
            rig.lock_by(locker);
            rig.lock_surfaces(locker);
            locker
        }

        fn turn(rig: &mut Rig) {
            rig.state.refresh_session_lock();
            rig.pump();
        }

        fn settle(rig: &mut Rig) {
            crate::instant::pass(SETTLE + Duration::from_millis(100));
            turn(rig);
        }

        #[test]
        fn a_plugged_in_press_reaches_the_unlock_question_once_it_has_settled() {
            alone("lock::tests::live::a_plugged_in_press_reaches_the_unlock_question_once_it_has_settled", |dir| {
                let mut rig = Rig::new(dir);
                let question = root(&mut rig);
                let locker = locked(&mut rig);
                rig.panel_with_area(question, UNLOCK_QUESTION, 0, SIZE, AREA);
                turn(&mut rig);
                rig.move_by_hand(YES.0, YES.1);
                rig.click_by_hand();
                assert_eq!(rig.clicked(question), NONE, "a click reached the question before it had settled");
                assert_eq!(rig.clicked(locker), NONE, "a click on the question went to the lock instead");
                settle(&mut rig);
                rig.click_by_hand();
                assert_eq!(rig.clicked(question), [BTN_LEFT], "a real click on the settled question did not reach it");
                assert_eq!(rig.clicked(locker), NONE);
                for key in [KEY_A, KEY_ENTER, KEY_ESC] {
                    rig.key_by_hand(key);
                }
                assert_eq!(rig.pressed(locker), [KEY_A, KEY_ENTER, KEY_ESC]);
                assert_eq!(rig.pressed(question), NONE, "a key reached the question under the lock");
                assert!(rig.state.is_locked(), "the question's click unlocked the screen");
            });
        }

        #[test]
        fn no_key_ever_reaches_the_unlock_question_while_the_screen_is_locked() {
            alone("lock::tests::live::no_key_ever_reaches_the_unlock_question_while_the_screen_is_locked", |dir| {
                let mut rig = Rig::new(dir);
                let question = root(&mut rig);
                let locker = locked(&mut rig);
                rig.panel_with_area(question, UNLOCK_QUESTION, 0, SIZE, AREA);
                turn(&mut rig);
                let keys = [KEY_A, KEY_ENTER, KEY_ESC, KEY_A, KEY_ENTER];
                let mut typed = Vec::new();
                for (x, y) in [YES, ABOVE, (0.05, 0.05)] {
                    rig.move_by_hand(x, y);
                    for key in keys {
                        rig.key_by_hand(key);
                        typed.push(key);
                    }
                    assert_eq!(rig.pressed(locker), typed, "a key did not stay with the lock screen");
                    assert_eq!(rig.pressed(question), NONE, "a key reached the question before it had settled");
                }
                for (_, since) in rig.state.session_lock.questions.iter_mut() {
                    *since = crate::rig::before(SETTLE * 2);
                }
                rig.move_by_hand(YES.0, YES.1);
                rig.click_by_hand();
                assert_eq!(rig.clicked(question), [BTN_LEFT], "the settled question did not take the click");
                for key in keys {
                    rig.key_by_hand(key);
                    typed.push(key);
                }
                assert_eq!(rig.pressed(locker), typed, "a key after the click did not stay with the lock screen");
                assert_eq!(rig.pressed(question), NONE, "a key reached the question after a click on it");
                assert!(rig.state.is_locked());
            });
        }

        #[test]
        fn no_made_up_or_unplugged_press_reaches_the_unlock_question() {
            alone("lock::tests::live::no_made_up_or_unplugged_press_reaches_the_unlock_question", |dir| {
                let mut rig = Rig::new(dir);
                let question = root(&mut rig);
                let locker = locked(&mut rig);
                rig.panel_with_area(question, UNLOCK_QUESTION, 0, SIZE, AREA);
                turn(&mut rig);
                settle(&mut rig);
                rig.move_by_hand(YES.0, YES.1);
                rig.made_up_click();
                rig.click_by_a_program();
                rig.click_through_no_door();
                assert_eq!(rig.clicked(question), NONE, "a press no plugged-in device made reached the question");
                let at = rig.state.pointer.current_location();
                rig.made_up_move(0.1, 0.1);
                assert_eq!(rig.state.pointer.current_location(), at, "a made-up mouse moved the pointer over the lock");
                assert_eq!(rig.clicked(locker), NONE, "a press kept from the question went to the lock");
                rig.move_by_hand(YES.0, YES.1);
                rig.click_by_hand();
                assert_eq!(rig.clicked(question), [BTN_LEFT]);
                assert!(rig.state.plugged.kept.is_empty(), "a release was left waiting");
            });
        }

        #[test]
        fn without_an_unlock_question_a_click_goes_to_the_lock_as_before() {
            alone("lock::tests::live::without_an_unlock_question_a_click_goes_to_the_lock_as_before", |dir| {
                let mut rig = Rig::new(dir);
                let root_other = root(&mut rig);
                let stranger = rig.join(ClientState::default());
                let locker = locked(&mut rig);
                rig.move_by_hand(YES.0, YES.1);
                rig.click_by_hand();
                assert_eq!(rig.clicked(locker), [BTN_LEFT], "with no question the lock lost its click");
                rig.panel_with_area(root_other, "trindle-pocketkey", 0, SIZE, AREA);
                rig.panel_with_area(stranger, UNLOCK_QUESTION, 0, SIZE, AREA);
                turn(&mut rig);
                settle(&mut rig);
                rig.move_by_hand(YES.0, YES.1);
                rig.click_by_hand();
                assert_eq!(rig.clicked(locker), [BTN_LEFT, BTN_LEFT]);
                assert_eq!(rig.clicked(root_other), NONE, "root's question of another name was pressed under the lock");
                assert_eq!(rig.clicked(stranger), NONE, "a stranger took the name and was pressed under the lock");
                let map = smithay::desktop::layer_map_for_output(&rig.output);
                assert_eq!(map.layers().filter(|l| super::super::is_unlock_question(l)).count(), 0);
            });
        }

        #[test]
        fn a_click_on_the_question_outside_its_area_goes_to_the_lock() {
            alone("lock::tests::live::a_click_on_the_question_outside_its_area_goes_to_the_lock", |dir| {
                let mut rig = Rig::new(dir);
                let question = root(&mut rig);
                let locker = locked(&mut rig);
                rig.panel_with_area(question, UNLOCK_QUESTION, 0, SIZE, AREA);
                turn(&mut rig);
                settle(&mut rig);
                for (x, y) in [ABOVE, (0.1, 0.1)] {
                    rig.move_by_hand(x, y);
                    rig.click_by_hand();
                }
                assert_eq!(rig.clicked(question), NONE, "a click outside the yes/no area reached the question");
                assert_eq!(rig.clicked(locker), [BTN_LEFT, BTN_LEFT]);
            });
        }

        #[test]
        fn unlocked_the_question_is_an_ordinary_trusted_panel() {
            alone("lock::tests::live::unlocked_the_question_is_an_ordinary_trusted_panel", |dir| {
                let mut rig = Rig::new(dir);
                let question = root(&mut rig);
                rig.panel_with_area(question, UNLOCK_QUESTION, 0, SIZE, AREA);
                rig.move_by_hand(YES.0, YES.1);
                let under = [rig.state.surface_under(rig.state.pointer.current_location()).map(|u| u.0)];
                assert_eq!(rig.state.press_on_question(&under, true), Some(false), "a press from no plugged-in device passed root's question");
                rig.click_by_hand();
                assert_eq!(rig.clicked(question), [BTN_LEFT]);
                assert!(rig.state.plugged.kept.is_empty());
            });
        }

        #[test]
        fn with_two_screens_the_question_takes_presses_only_on_its_own() {
            alone("lock::tests::live::with_two_screens_the_question_takes_presses_only_on_its_own", |dir| {
                let mut rig = Rig::new(dir);
                rig.second_screen("rig2");
                let question = root(&mut rig);
                let locker = locked(&mut rig);
                rig.panel_with_area(question, UNLOCK_QUESTION, 1, SIZE, AREA);
                turn(&mut rig);
                settle(&mut rig);
                rig.move_by_hand(YES.0, YES.1);
                rig.click_by_hand();
                assert_eq!(rig.clicked(question), NONE, "the question took a click on the other screen");
                assert_eq!(rig.clicked(locker), [BTN_LEFT]);
                rig.move_by_hand_on("rig2", YES.0, YES.1);
                rig.click_by_hand();
                assert_eq!(rig.clicked(question), [BTN_LEFT], "the question on the second screen was not reached");
                assert_eq!(rig.clicked(locker), [BTN_LEFT]);
            });
        }

        #[test]
        fn a_crashed_question_gives_its_screen_back_to_the_lock() {
            alone("lock::tests::live::a_crashed_question_gives_its_screen_back_to_the_lock", |dir| {
                let mut rig = Rig::new(dir);
                let question = root(&mut rig);
                let locker = locked(&mut rig);
                rig.panel_with_area(question, UNLOCK_QUESTION, 0, SIZE, AREA);
                turn(&mut rig);
                settle(&mut rig);
                rig.move_by_hand(YES.0, YES.1);
                rig.crash(question);
                turn(&mut rig);
                rig.click_by_hand();
                assert_eq!(rig.clicked(locker), [BTN_LEFT], "the lock did not have its screen back");
                assert!(rig.state.is_locked());
            });
        }

        #[test]
        fn a_lock_screen_that_dies_is_started_again_once_and_the_screens_stay_locked() {
            alone("lock::tests::live::a_lock_screen_that_dies_is_started_again_once_and_the_screens_stay_locked", |dir| {
                let mut rig = Rig::new(dir);
                let locker = locked(&mut rig);
                turn(&mut rig);
                assert_eq!(rig.state.session_lock.revive.starts, 0, "started again while it still holds");
                rig.crash(locker);
                turn(&mut rig);
                turn(&mut rig);
                assert!(rig.state.is_locked());
                assert_eq!(rig.state.session_lock.revive.starts, 1, "started once, not again before its wait");
            });
        }

        #[test]
        fn only_the_lock_screen_trindle_started_may_hold_the_lock() {
            alone("lock::tests::live::only_the_lock_screen_trindle_started_may_hold_the_lock", |dir| {
                let mut rig = Rig::new(dir);
                let asker = rig.join(ClientState::default());
                rig.ask_lock(asker);
                rig.lock_surfaces(asker);
                turn(&mut rig);
                assert!(rig.state.is_locked(), "an ask did not lock the screens");
                assert_eq!(rig.state.session_lock.revive.starts, 1, "Trindle's lock screen was not started for it");
                assert_eq!(rig.lock_told(asker), (false, false), "it was answered before the screens were dark");
                rig.screens_show_the_lock();
                turn(&mut rig);
                assert_eq!(rig.lock_told(asker), (false, true), "another program was told its lock holds");
                assert!(rig.state.session_lock.surfaces.is_empty(), "another program covered the locked screen");
                rig.key_by_hand(KEY_A);
                assert_eq!(rig.pressed(asker), NONE);
                let own = locked(&mut rig);
                rig.key_by_hand(KEY_A);
                assert_eq!(rig.pressed(own), [KEY_A]);
                rig.unlock_by(own);
                assert!(!rig.state.is_locked(), "Trindle's lock screen could not unlock");
            });
        }

        #[test]
        fn a_second_lock_screen_is_refused_while_one_holds() {
            alone("lock::tests::live::a_second_lock_screen_is_refused_while_one_holds", |dir| {
                let mut rig = Rig::new(dir);
                let first = locked(&mut rig);
                let second = rig.lock_screen();
                rig.ask_lock(second);
                rig.screens_show_the_lock();
                assert_eq!(rig.lock_told(second), (false, true), "a second lock screen was let hold");
                rig.lock_surfaces(second);
                let holder = rig.state.session_lock.lock.as_ref().and_then(smithay::reexports::wayland_server::Resource::client);
                assert!(rig.state.session_lock.surfaces.iter().all(|(_, s)| smithay::reexports::wayland_server::Resource::client(s.wl_surface()) == holder), "the second covered a screen");
                rig.unlock_by(first);
                assert!(!rig.state.is_locked(), "the first lock screen could not unlock");
            });
        }

        #[test]
        fn locks_asked_for_again_and_again_are_told_at_once_they_are_over() {
            alone("lock::tests::live::locks_asked_for_again_and_again_are_told_at_once_they_are_over", |dir| {
                let mut rig = Rig::new(dir);
                let asker = rig.join(ClientState::default());
                rig.ask_lock(asker);
                assert_eq!(rig.lock_told(asker), (false, false));
                for _ in 0..50 {
                    rig.ask_lock(asker);
                }
                assert_eq!(rig.lock_told(asker), (false, true), "a second ask was kept waiting");
                assert_eq!(rig.state.session_lock.askers.len(), 1, "one program kept many locks waiting");
                let others: Vec<usize> = (0..super::super::MOST_ASKERS + 3).map(|_| rig.join(ClientState::default())).collect();
                for &other in &others {
                    rig.ask_lock(other);
                }
                assert_eq!(rig.state.session_lock.askers.len(), super::super::MOST_ASKERS);
                assert_eq!(rig.lock_told(others[others.len() - 1]), (false, true), "an ask past the most was kept");
                assert!(rig.state.is_locked());
                rig.lock_surfaces(asker);
                assert!(rig.state.session_lock.surfaces.is_empty(), "a program whose lock does not hold covered a screen");
                rig.screens_show_the_lock();
                assert!(rig.state.session_lock.askers.is_empty());
            });
        }

        #[test]
        fn locked_no_made_up_key_or_mouse_reaches_the_lock_screen() {
            alone("lock::tests::live::locked_no_made_up_key_or_mouse_reaches_the_lock_screen", |dir| {
                use crate::own_helpers::{kept_at, Helper};
                use crate::own_helpers_set::switch;
                let mut rig = Rig::new(dir);
                let on_screen = rig.join(ClientState::default());
                rig.flow_from_the_catalogue();
                let makers = [
                    crate::virtual_input::Maker::default(),
                    rig.maker(Some(crate::sandbox::CONTROL), Some(crate::own_hands::FLOW)),
                    rig.maker(Some(crate::sandbox::CONTROL), Some("org.example.plugin")),
                ];
                let locker = locked(&mut rig);
                rig.move_by_hand(0.3, 0.3);
                let nothing = |rig: &mut Rig, name: &str| {
                    for maker in &makers {
                        rig.made_key(maker, KEY_A);
                        rig.made_move(maker, 0.6, 0.6);
                        rig.made_click(maker);
                    }
                    rig.on_screen_key(on_screen, KEY_A);
                    assert_eq!(rig.pressed(locker), NONE, "{name}: a made-up key reached the lock screen");
                    assert_eq!(rig.clicked(locker), NONE, "{name}: a made-up click reached the lock screen");
                    assert_eq!(rig.state.pointer.current_location().x, 0.3 * 1280.0, "{name}: a made-up mouse moved the pointer");
                };
                nothing(&mut rig, "nothing switched on");
                kept_at(&dir.join("home/.local/state/trindle/own-helpers"), || {
                    switch(Helper::Keyboard, true, true).unwrap();
                    rig.a_moment();
                    nothing(&mut rig, "the on-screen keyboard switched on");
                    crate::hands_kept::set_clicker(true);
                    rig.a_moment();
                    rig.made_key(&makers[0], KEY_A);
                    rig.made_up_move(0.6, 0.6);
                    rig.made_up_click();
                    assert_eq!(rig.pressed(locker), NONE);
                    assert_eq!(rig.clicked(locker), [BTN_LEFT], "the clicking helper could not press the PIN buttons");
                });
                let held = |rig: &Rig| rig.state.seat.get_keyboard().unwrap().pressed_keys().len();
                rig.key_by_hand_only(KEY_A, true);
                assert_eq!(held(&rig), 1);
                rig.made_key_up(&makers[1], KEY_A);
                assert_eq!(held(&rig), 0, "a key let go while locked stayed held");
            });
        }

        #[test]
        fn a_carried_clicking_helper_still_presses_the_pin_buttons() {
            alone("lock::tests::live::a_carried_clicking_helper_still_presses_the_pin_buttons", |dir| {
                let mut rig = Rig::new(dir);
                rig.clicker_carried();
                let locker = locked(&mut rig);
                rig.key_by_hand(KEY_A);
                rig.a_moment();
                rig.made_key(&crate::virtual_input::Maker::default(), KEY_A);
                rig.made_up_move(0.6, 0.6);
                rig.made_up_click();
                assert_eq!(rig.pressed(locker), [KEY_A], "a made-up key reached the lock screen");
                assert_eq!(rig.clicked(locker), [BTN_LEFT], "the carried clicking helper could not press the PIN buttons");
            });
        }

        #[test]
        fn a_carried_clicking_helper_presses_the_pin_buttons_only_after_real_hands_at_this_lock() {
            alone("lock::tests::live::a_carried_clicking_helper_presses_the_pin_buttons_only_after_real_hands_at_this_lock", |dir| {
                let mut rig = Rig::new(dir);
                rig.clicker_carried();
                let locker = locked(&mut rig);
                rig.made_up_move(0.6, 0.6);
                rig.made_up_click();
                assert_eq!(rig.clicked(locker), NONE, "a carried click spent a PIN try before any real hands");
                rig.move_by_hand(0.3, 0.3);
                rig.a_moment();
                rig.made_up_move(0.6, 0.6);
                rig.made_up_click();
                assert_eq!(rig.clicked(locker), NONE, "a real mouse only moved let a carried click spend a PIN try");
                rig.key_by_hand(KEY_A);
                rig.a_moment();
                rig.made_up_move(0.6, 0.6);
                rig.made_up_click();
                assert_eq!(rig.clicked(locker), [BTN_LEFT], "after a real key the carried helper could not press");
                rig.unlock_by(locker);
                turn(&mut rig);
                let again = locked(&mut rig);
                rig.made_up_move(0.6, 0.6);
                rig.made_up_click();
                assert_eq!(rig.clicked(again), NONE, "the hands of an earlier lock counted at a new one");
                rig.move_by_hand(0.3, 0.3);
                rig.click_by_hand();
                rig.a_moment();
                let real = rig.clicked(again).len();
                rig.made_up_move(0.6, 0.6);
                rig.made_up_click();
                assert_eq!(rig.clicked(again).len(), real + 1, "after a real click the carried helper could not press");
            });
        }

        #[test]
        fn the_lock_screen_is_started_on_a_connection_of_its_own() {
            alone("lock::tests::live::the_lock_screen_is_started_on_a_connection_of_its_own", |dir| {
                let mut rig = Rig::new(dir);
                let out = dir.join("lock-started");
                crate::test_tmp::write_program(dir.join("trindle"), format!(
                    "#!/bin/sh\n{{ echo \"$*\"; test -e /proc/self/fd/$WAYLAND_SOCKET && echo connection; test -S /proc/self/fd/${1} && echo count; }} > {0}.new\nmv {0}.new {0}\n", out.display(), crate::lock_tries::NAME));
                rig.state.start_lock_screen(true);
                assert!(rig.until(Duration::from_secs(5), |_| out.exists()), "no lock screen was started");
                assert_eq!(std::fs::read_to_string(&out).unwrap(), "--now --resting\nconnection\ncount\n");
            });
        }

        #[test]
        fn after_the_lock_screen_ends_only_another_of_trindles_takes_the_screens() {
            alone("lock::tests::live::after_the_lock_screen_ends_only_another_of_trindles_takes_the_screens", |dir| {
                let mut rig = Rig::new(dir);
                let first = locked(&mut rig);
                rig.crash(first);
                turn(&mut rig);
                let other = rig.join(ClientState::default());
                rig.ask_lock(other);
                rig.screens_show_the_lock();
                turn(&mut rig);
                assert_eq!(rig.lock_told(other), (false, true));
                rig.unlock_by(other);
                turn(&mut rig);
                assert!(rig.state.is_locked(), "another program unlocked the screen");
                let second = locked(&mut rig);
                rig.unlock_by(second);
                assert!(!rig.state.is_locked(), "the lock screen started again could not unlock");
            });
        }

        #[test]
        fn an_unmarked_bluetooth_mouse_answers_the_unlock_question() {
            alone("lock::tests::live::an_unmarked_bluetooth_mouse_answers_the_unlock_question", |dir| {
                let mut rig = Rig::new(dir);
                let question = root(&mut rig);
                let _locker = locked(&mut rig);
                rig.panel_with_area(question, UNLOCK_QUESTION, 0, SIZE, AREA);
                turn(&mut rig);
                settle(&mut rig);
                rig.click_by_unmarked_bluetooth(YES.0, YES.1);
                assert_eq!(rig.clicked(question), [BTN_LEFT], "an unmarked Bluetooth mouse could not answer the lock");
            });
        }

        #[test]
        fn a_device_a_program_made_is_never_plugged_in_even_when_allowed() {
            alone("lock::tests::live::a_device_a_program_made_is_never_plugged_in_even_when_allowed", |dir| {
                let mut rig = Rig::new(dir);
                let devices = &mut rig.state.keys_changed;
                devices.arrived("event3".into(), "USB mouse".into(), false, None);
                devices.arrived("event9".into(), "Kernel typer".into(), true, Some("0FAC:0ADE".into()));
                assert!(devices.plugged_in("event3"));
                assert!(!devices.plugged_in("event9") && devices.not_allowed("event9", true));
                assert!(!devices.plugged_in("event12"), "a device never seen counted as plugged in");
                devices.arrived("event20".into(), "Bluetooth keyboard".into(), false, None);
                assert!(devices.plugged_in("event20") && !devices.not_allowed("event20", true), "a Bluetooth keyboard was taken for a program's");
                let file = dir.join("home/.local/state/trindle/own-helpers");
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                use crate::own_helpers_set::allow_device as allow_by_id;
                crate::own_helpers::kept_at(&file, || {
                    allow_by_id("0fac:0ade", true, true).unwrap();
                    rig.state.keys_reread();
                });
                assert!(!rig.state.keys_changed.not_allowed("event9", true), "the device was not allowed by maker and model");
                assert!(!rig.state.keys_changed.plugged_in("event9"), "allowing a made device made it plugged in");
            });
        }
    }

    #[test]
    fn a_lock_screen_is_started_again_at_once_then_after_a_growing_wait() {
        let now = crate::rig::origin();
        let mut r = Revive::default();
        assert!(!r.due(false, false, now), "unlocked: nothing to start");
        assert!(!r.due(true, true, now), "a lock screen holds");
        assert!(r.due(true, false, now));
        assert!(!r.due(true, false, now + Duration::from_secs(1)));
        assert!(r.due(true, false, now + FIRST_REVIVE_WAIT));
        let mut at = now + FIRST_REVIVE_WAIT;
        for _ in 0..40 {
            at += LONGEST_REVIVE_WAIT;
            assert!(r.due(true, false, at), "it never gives up");
        }
        assert!(!r.due(true, false, at + LONGEST_REVIVE_WAIT - Duration::from_millis(1)));
    }

    #[test]
    fn the_lock_is_told_to_logind_in_order() {
        use std::sync::{Arc, Mutex};
        struct Session(Arc<Mutex<Vec<bool>>>);
        #[zbus::interface(name = "org.freedesktop.login1.Session")]
        impl Session {
            fn set_locked_hint(&self, locked: bool) {
                self.0.lock().unwrap().push(locked);
            }
        }
        let daemon = trindle_toolkit::bus::testing::own_daemon();
        let address = daemon.1.clone();
        assert!(address.starts_with("unix:"), "{address}");
        let heard = Arc::new(Mutex::new(Vec::new()));
        let _logind = zbus::blocking::connection::Builder::address(address.as_str()).unwrap()
            .name("org.freedesktop.login1").unwrap()
            .serve_at("/org/freedesktop/login1/session/auto", Session(heard.clone())).unwrap()
            .build().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        tx.send(true).unwrap();
        drop(tx);
        send_hints(&rx, || zbus::blocking::connection::Builder::address(address.as_str())?.build());
        let (tx, rx) = std::sync::mpsc::channel();
        for locked in [true, false, true, false] {
            tx.send(locked).unwrap();
        }
        drop(tx);
        send_hints(&rx, || zbus::blocking::connection::Builder::address(address.as_str())?.build());
        assert_eq!(*heard.lock().unwrap(), [true, false], "the newest of those waiting is the one told");
    }

    #[test]
    fn only_the_start_of_an_askers_words_is_read() {
        let dir = crate::files::private_temp("lock-words").unwrap();
        let at = dir.join("cmdline");
        std::fs::write(&at, b"trindle-idle\0--resting\0").unwrap();
        assert!(words_ask_for_rest(&at.to_string_lossy()));
        let mut long = vec![b'x'; MOST_WORDS as usize];
        long.extend_from_slice(b"\0--resting\0");
        std::fs::write(&at, long).unwrap();
        assert!(!words_ask_for_rest(&at.to_string_lossy()));
        assert!(!words_ask_for_rest(&dir.join("gone").to_string_lossy()));
    }

    #[test]
    fn only_console_switching_works_while_locked() {
        assert!(works_while_locked(Keysym::XF86_Switch_VT_1));
        assert!(works_while_locked(Keysym::XF86_Switch_VT_12));
        assert!(!works_while_locked(Keysym::Super_L));
        assert!(!works_while_locked(Keysym::Return));
        assert!(!works_while_locked(Keysym::Escape));
    }
}
