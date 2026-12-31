//! trindle_own_press_v1 (own_press.xml).

use super::Filtered;
use trindle_shared::hands_record::CLICKING_HELPER;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::{Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource};

#[allow(dead_code, non_camel_case_types, unused_unsafe, unused_variables, non_upper_case_globals, non_snake_case,
        unused_imports, missing_docs, clippy::all)]
pub mod server {
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;

    pub mod __interfaces {
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("src/compose/protocols/own_press.xml");
    }
    use self::__interfaces::*;

    wayland_scanner::generate_server_code!("src/compose/protocols/own_press.xml");
}

pub use server::trindle_own_press_v1::{self as own, TrindleOwnPressV1};

const VERSION: u32 = 9;
const TELLS_PRESS: u32 = 9;
pub const DESKTOPS: i32 = 0;
pub const SWITCH_WITHIN: std::time::Duration = std::time::Duration::from_secs(3);
const PRESSES_KEPT: usize = 16;
pub const PASSWORD_WITHIN: std::time::Duration = std::time::Duration::from_secs(120);
pub const WAITING: u32 = 2;
const REFUSED_EVERY: std::time::Duration = std::time::Duration::from_secs(1);
const NOTHING: (Option<bool>, Option<bool>) = (None, None);

pub trait OwnPressHandler {
    fn own_press_state(&mut self) -> &mut OwnPressState;
    fn trindles_own(&mut self, client: &Client) -> Option<i32>;
    fn hand_out(&mut self, end: std::os::fd::OwnedFd, asker: crate::state::Asker, token: Option<String>);
    fn vouched(&mut self, token: &str) -> bool;
    fn hand_on(&mut self, from: &Client, part: &str, words: Vec<String>) -> bool;
    fn hands_changed(&mut self);
}

#[derive(Debug, Clone, Copy)]
struct OnQuestion {
    serial: u32,
    pid: i32,
    at: std::time::Instant,
}

#[derive(Debug, Clone)]
struct Waiting {
    serial: u32,
    pid: i32,
    app_id: String,
    asked: (Option<bool>, Option<bool>),
    at: std::time::Instant,
}

#[derive(Debug, Default)]
pub struct OwnPressState {
    waiting: Vec<Waiting>,
    told: Vec<TrindleOwnPressV1>,
    refused: Vec<(smithay::reexports::wayland_server::backend::ClientId, std::time::Instant)>,
    on_questions: std::collections::VecDeque<OnQuestion>,
    pub(crate) last_by_hand: Option<smithay::reexports::wayland_server::backend::ClientId>,
    pub(crate) last_on_own: Option<std::time::Instant>,
    bar_presses: Vec<u32>,
    pub(crate) leave_given_for: Option<std::time::Instant>,
    hearing: Vec<(String, TrindleOwnPressV1)>,
    #[cfg(test)]
    pub(crate) handed_out: Option<Client>,
}

impl OwnPressState {
    pub fn new<D, F>(display: &DisplayHandle, filter: F) -> OwnPressState
    where
        D: GlobalDispatch<TrindleOwnPressV1, Filtered> + Dispatch<TrindleOwnPressV1, ()> + OwnPressHandler + 'static,
        F: for<'c> Fn(&'c Client) -> bool + Send + Sync + 'static,
    {
        display.create_global::<D, TrindleOwnPressV1, _>(VERSION, Filtered::new(filter));
        OwnPressState::default()
    }

    pub fn tell(&mut self, to: &WlSurface, serial: u32) {
        let Some(whose) = to.client().map(|c| c.id()) else { return };
        self.told.retain(|t| t.is_alive());
        for told in self.told.iter().filter(|t| t.client().is_some_and(|c| c.id() == whose)) {
            told.own(serial);
        }
    }

    pub fn refused(&mut self, to: &WlSurface, now: std::time::Instant) -> bool {
        let Some(whose) = to.client().map(|c| c.id()) else { return false };
        self.told.retain(|t| t.is_alive());
        self.refused.retain(|(_, at)| now.saturating_duration_since(*at) < REFUSED_EVERY);
        if self.refused.iter().any(|(who, _)| *who == whose) {
            return false;
        }
        let mut said = false;
        for told in self.told.iter().filter(|t| t.version() >= 2 && t.client().is_some_and(|c| c.id() == whose)) {
            told.refused(to);
            said = true;
        }
        if said {
            self.refused.push((whose, now));
        }
        said
    }

    pub fn pressed_on_a_question(&mut self, serial: u32, pid: i32, at: std::time::Instant) {
        if self.on_questions.len() >= PRESSES_KEPT {
            self.on_questions.pop_front();
        }
        self.on_questions.push_back(OnQuestion { serial, pid, at });
    }

    fn pressed_for(&mut self, serial: u32, pid: i32, now: std::time::Instant) -> bool {
        self.on_questions.retain(|p| now.saturating_duration_since(p.at) <= SWITCH_WITHIN);
        self.on_questions.iter().any(|p| p.serial == serial && p.pid == pid)
    }

    fn wait_for_password(&mut self, serial: u32, pid: i32, app_id: &str, asked: (Option<bool>, Option<bool>), at: std::time::Instant) {
        self.waiting.retain(|w| w.app_id != app_id);
        if self.waiting.len() >= PRESSES_KEPT {
            self.waiting.remove(0);
        }
        self.waiting.push(Waiting { serial, pid, app_id: app_id.to_string(), asked, at });
    }

    fn password_given(&mut self, serial: u32, pid: i32, app_id: &str, asked: (Option<bool>, Option<bool>), now: std::time::Instant) -> bool {
        self.waiting.retain(|w| now.saturating_duration_since(w.at) <= PASSWORD_WITHIN);
        let found = self.waiting.iter().position(|w| w.serial == serial && w.pid == pid && w.app_id == app_id && w.asked == asked);
        found.map(|at| self.waiting.remove(at)).is_some()
    }

    fn clicker_waits(&self, serial: u32, pid: i32) -> bool {
        self.waiting.iter().any(|w| w.serial == serial && w.pid == pid && w.app_id == CLICKING_HELPER && w.asked == NOTHING)
    }

    fn drop_clicker_wait(&mut self) {
        self.waiting.retain(|w| w.app_id != CLICKING_HELPER || w.asked != NOTHING);
    }

    fn waits(&self, app_id: &str) -> (bool, bool) {
        self.waiting.iter().filter(|w| w.app_id == app_id).fold((false, false), |(c, p), w| (c || w.asked.0 == Some(true), p || w.asked.1 == Some(true)))
    }

    pub(crate) fn pressed_by_hand(&mut self, serial: u32, on_bar: bool) {
        if !on_bar || self.bar_presses.len() >= PRESSES_KEPT {
            self.bar_presses.clear();
        }
        if on_bar {
            self.bar_presses.push(serial);
        }
    }

    pub(crate) fn on_bar(&self, serial: u32) -> bool {
        self.bar_presses.contains(&serial)
    }

    pub(crate) fn spend_on_bar(&mut self, serial: u32) -> bool {
        let pressed = self.on_bar(serial);
        if pressed {
            self.bar_presses.clear();
        }
        pressed
    }

    pub(crate) fn tell_heard(&mut self, part: &str, words: &[String], unasked: bool, press: Option<&str>) -> Option<Client> {
        self.hearing.retain(|(_, t)| t.is_alive());
        let (_, told) = self.hearing.iter().find(|(p, _)| p == part)?;
        let carried = crate::desktop_word::handed_on(words)?;
        if let Some(press) = press.filter(|_| told.version() >= TELLS_PRESS) {
            told.press(press.into());
        }
        told.handed(carried, u32::from(unasked));
        told.client()
    }

    pub fn tell_was(&mut self, to: &WlSurface, serial: u32, code: u32) {
        let Some(whose) = to.client().map(|c| c.id()) else { return };
        self.told.retain(|t| t.is_alive());
        for told in self.told.iter().filter(|t| t.version() >= 3 && t.client().is_some_and(|c| c.id() == whose)) {
            told.was(serial, code);
        }
    }
}

impl<D> GlobalDispatch<TrindleOwnPressV1, Filtered, D> for OwnPressState
where
    D: GlobalDispatch<TrindleOwnPressV1, Filtered> + Dispatch<TrindleOwnPressV1, ()> + OwnPressHandler + 'static,
{
    fn bind(
        state: &mut D,
        _: &DisplayHandle,
        _: &Client,
        resource: New<TrindleOwnPressV1>,
        _: &Filtered,
        data_init: &mut DataInit<'_, D>,
    ) {
        let told = data_init.init(resource, ());
        if told.version() >= 4 {
            told.clicking_helper(u32::from(crate::hands_kept::clicker()));
        }
        state.own_press_state().told.push(told);
    }

    fn can_view(client: Client, global_data: &Filtered) -> bool {
        global_data.can_view(&client)
    }
}

impl<D> Dispatch<TrindleOwnPressV1, (), D> for OwnPressState
where
    D: Dispatch<TrindleOwnPressV1, ()> + OwnPressHandler + 'static,
{
    fn request(state: &mut D, client: &Client, told: &TrindleOwnPressV1, request: own::Request, _: &(), _: &DisplayHandle, _: &mut DataInit<'_, D>) {
        match request {
            own::Request::Destroy => {}
            own::Request::HandOut { fd } => {
                if state.trindles_own(client).is_some() {
                    state.hand_out(fd, no_more_than(client, crate::state::Asker::Person), None);
                }
            }
            own::Request::HandOutUnasked { fd } => {
                if state.trindles_own(client).is_some() {
                    state.hand_out(fd, crate::state::Asker::Program, None);
                }
            }
            own::Request::HandOutVouched { fd, token } => {
                if state.trindles_own(client).is_some() {
                    let vouched = state.vouched(&token);
                    let asker = if vouched { crate::state::Asker::ProgramAtPress } else { crate::state::Asker::Program };
                    state.hand_out(fd, no_more_than(client, asker), Some(token));
                }
            }
            own::Request::Hear { part } => {
                let heard_here = crate::desktop_word::HEARD.contains(&part.as_str()) && part != crate::desktop_word::RING_PART;
                if heard_here && state.trindles_own(client).is_some() {
                    let hearing = &mut state.own_press_state().hearing;
                    hearing.retain(|(p, t)| *p != part && t.is_alive());
                    hearing.push((part, told.clone()));
                }
            }
            own::Request::HandOn { part, words } => {
                let words = crate::desktop_word::words_handed_on(&words);
                let taken = state.trindles_own(client).is_some() && words.is_some_and(|w| state.hand_on(client, &part, w));
                told.heard(u32::from(taken));
            }
            own::Request::SwitchClickingHelper { serial, on } => {
                let now = switch_clicker(state, client, serial, on != 0);
                told.clicking_helper(now);
            }
            own::Request::DropClickingWait => {
                if state.trindles_own(client).is_some() {
                    state.own_press_state().drop_clicker_wait();
                }
            }
            own::Request::AllowSteering { serial, app_id, control, capture } => {
                let want = |v: u32| match v {
                    0 => Some(false),
                    1 => Some(true),
                    _ => None,
                };
                let (control, capture) = (want(control), want(capture));
                let had = crate::hands_kept::steers(&app_id);
                let gives = trindle_shared::hands_record::plain_id(&app_id) && ((control == Some(true) && !had.0) || (capture == Some(true) && !had.1));
                let own = state.trindles_own(client);
                let now = crate::instant::now();
                let given = gives && crate::hands_kept::root_holds(&app_id, (control, capture))
                    && own.is_some_and(|pid| state.own_press_state().password_given(serial, pid, &app_id, (control, capture), now));
                if gives && !given {
                    if let Some(pid) = own.filter(|_| pressed(state, client, serial)) {
                        state.own_press_state().wait_for_password(serial, pid, &app_id, (control, capture), now);
                    }
                } else if (given || own.is_some()) && crate::hands_kept::set_steering(&app_id, control, capture) {
                    state.hands_changed();
                }
                if !gives && own.is_some() {
                    state.own_press_state().waiting.retain(|w| w.app_id != app_id);
                }
                let (control, capture) = crate::hands_kept::steers(&app_id);
                let (waits_control, waits_capture) = state.own_press_state().waits(&app_id);
                let said = |on: bool, waits: bool| if on { 1 } else if waits { WAITING } else { 0 };
                told.steering(app_id, said(control, waits_control), said(capture, waits_capture));
            }
        }
    }

    fn destroyed(state: &mut D, _: smithay::reexports::wayland_server::backend::ClientId, gone: &TrindleOwnPressV1, _: &()) {
        state.own_press_state().told.retain(|t| t != gone);
        state.own_press_state().hearing.retain(|(_, t)| t != gone);
    }
}

fn switch_clicker<D: OwnPressHandler>(state: &mut D, client: &Client, serial: u32, on: bool) -> u32 {
    let Some(pid) = state.trindles_own(client) else { return u32::from(crate::hands_kept::clicker()) };
    let now = crate::instant::now();
    let kept = on && (crate::hands_kept::confirmed_by_root()
        || crate::hands_kept::root_holds_clicker() && state.own_press_state().password_given(serial, pid, CLICKING_HELPER, NOTHING, now));
    if kept || !on {
        state.own_press_state().drop_clicker_wait();
        crate::hands_kept::set_clicker(on);
        state.hands_changed();
    } else if !crate::hands_kept::clicker() && pressed(state, client, serial) {
        state.own_press_state().wait_for_password(serial, pid, CLICKING_HELPER, NOTHING, now);
    }
    match crate::hands_kept::clicker() {
        true => 1,
        false if state.own_press_state().clicker_waits(serial, pid) => WAITING,
        false => 0,
    }
}

fn no_more_than(client: &Client, asked: crate::state::Asker) -> crate::state::Asker {
    use crate::state::Asker;
    match client.get_data::<crate::state::ClientState>().map(|s| (s.unasked, s.forward)) {
        Some((true, _)) => Asker::Program,
        Some((false, true)) if asked == Asker::Person => Asker::ProgramAtPress,
        _ => asked,
    }
}

fn pressed<D: OwnPressHandler>(state: &mut D, client: &Client, serial: u32) -> bool {
    let Some(pid) = state.trindles_own(client) else { return false };
    state.own_press_state().pressed_for(serial, pid, crate::instant::now())
}

#[macro_export]
macro_rules! delegate_own_press {
    ($(@<$( $lt:tt $( : $clt:tt $(+ $dlt:tt )* )? ),+>)? $ty: ty) => {
        smithay::reexports::wayland_server::delegate_global_dispatch!($(@< $( $lt $( : $clt $(+ $dlt )* )? ),+ >)? $ty: [
            $crate::protocols::own_press::TrindleOwnPressV1: $crate::protocols::Filtered
        ] => $crate::protocols::own_press::OwnPressState);
        smithay::reexports::wayland_server::delegate_dispatch!($(@< $( $lt $( : $clt $(+ $dlt )* )? ),+ >)? $ty: [
            $crate::protocols::own_press::TrindleOwnPressV1: ()
        ] => $crate::protocols::own_press::OwnPressState);
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_press_on_a_question_counts_for_its_own_process_and_only_soon_after() {
        let (at, mut kept) = (crate::instant::now(), OwnPressState::default());
        kept.pressed_on_a_question(7, 100, at);
        assert!(!kept.pressed_for(7, 101, at), "another process used the question's press");
        assert!(!kept.pressed_for(8, 100, at), "a press never made on a question counted");
        assert!(kept.pressed_for(7, 100, at + SWITCH_WITHIN));
        assert!(!kept.pressed_for(7, 100, at + SWITCH_WITHIN + Duration::from_millis(1)), "a press long gone counted");
        for serial in 0..=PRESSES_KEPT as u32 {
            kept.pressed_on_a_question(serial + 20, 100, at);
        }
        assert!(!kept.pressed_for(20, 100, at), "more presses were kept than the room for them");
    }
}
