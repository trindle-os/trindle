// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! Whether a window an older (X11) program shows may take the front and the keyboard. Only when the person is
//! using that program, has just started something, or it is the program's first window: a program in the
//! background, such as JDownloader with a pop-up, never takes the keyboard from the window in use, which would
//! also have lost that window its copies (a program without the keyboard may not set the clipboard).

use std::collections::HashMap;
use std::time::{Duration, Instant};

use smithay::desktop::space::Space;
use smithay::reexports::wayland_server::{protocol::wl_surface::WlSurface, Client, Resource};
use smithay::xwayland::{xwm::XwmId, X11Surface};

use crate::{focus::KeyboardFocusTarget, instant, state::Backend, Compose};

use super::WindowElement;

type Program = (XwmId, u32);

fn program_of(window: &X11Surface) -> Option<Program> {
    Some((window.xwm_id()?, window.client_base()?))
}

pub(crate) struct OfABox;

fn is_dialog_of(space: &Space<WindowElement>, window: &X11Surface, owner: &X11Surface) -> bool {
    let xwm = window.xwm_id();
    let mut parent = window.is_transient_for();
    for _ in 0..MOST_DIALOGS_DEEP {
        let Some(id) = parent else { return false };
        if owner.xwm_id() == xwm && owner.window_id() == id {
            return true;
        }
        parent = space.elements().filter_map(|w| w.0.x11_surface()).find(|x| x.xwm_id() == xwm && x.window_id() == id).and_then(|x| x.is_transient_for());
    }
    false
}

fn is_menu_of(space: &Space<WindowElement>, menu: &WindowElement, owner: &WindowElement) -> bool {
    let Some((x, of)) = menu.0.x11_surface().zip(owner.0.x11_surface()) else { return false };
    x.is_override_redirect() && x.xwm_id().is_some() && x.xwm_id() == of.xwm_id()
        && (menu.0.user_data().get::<OfABox>().is_some() || program_of(x) == program_of(of) || is_dialog_of(space, x, of))
}

pub(crate) fn menus_over<'a>(space: &'a Space<WindowElement>, window: &'a WindowElement) -> impl Iterator<Item = &'a WindowElement> {
    space.elements().rev().take_while(move |w| *w != window).filter(move |w| is_menu_of(space, w, window))
}

#[derive(Debug, Default)]
pub struct OlderPrograms(HashMap<Program, Seen>);

#[derive(Debug, Default)]
struct Seen {
    windows: usize,
    shown: bool,
}

impl OlderPrograms {
    pub fn made(&mut self, window: &X11Surface) {
        if let Some(program) = program_of(window) {
            self.0.entry(program).or_default().windows += 1;
        }
    }

    pub fn gone(&mut self, window: &X11Surface) {
        let Some(program) = program_of(window) else { return };
        if let Some(seen) = self.0.get_mut(&program) {
            seen.windows = seen.windows.saturating_sub(1);
            if seen.windows == 0 {
                self.0.remove(&program);
            }
        }
    }

    pub fn forget(&mut self, xwm: XwmId) {
        self.0.retain(|(of, _), _| *of != xwm);
    }

    fn first_shown(&mut self, window: &X11Surface) -> bool {
        let Some(program) = program_of(window) else { return true };
        !std::mem::replace(&mut self.0.entry(program).or_default().shown, true)
    }
}

const MOST_DIALOGS_DEEP: usize = 8;

const PRESS_LIFE: Duration = Duration::from_secs(2);
const PRESSES_KEPT: usize = 4;

#[derive(Debug, Default)]
pub struct PanelPresses(Vec<(u32, Instant)>);

impl PanelPresses {
    fn made(&mut self, serial: u32, now: Instant) {
        self.0.truncate(PRESSES_KEPT - 1);
        self.0.insert(0, (serial, now));
    }

    fn used(&mut self, serial: u32, now: Instant) -> bool {
        let Some(at) = self.0.iter().position(|(s, _)| *s == serial) else { return false };
        let made = self.0[at].1;
        self.0.truncate(at);
        now.saturating_duration_since(made) < PRESS_LIFE
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Keys {
    Nowhere,
    SameProgram,
    Elsewhere,
}

pub fn may_take_front(lent: bool, first: bool, started: bool, keys: Keys) -> bool {
    !lent && (first || started || keys != Keys::Elsewhere)
}

impl<BackendData: Backend> Compose<BackendData> {
    pub(super) fn older_window_may_take_front(&mut self, window: &X11Surface) -> bool {
        let first = self.older_programs.first_shown(window);
        let keys = match self.seat.get_keyboard().and_then(|k| k.current_focus()) {
            None => Keys::Nowhere,
            Some(KeyboardFocusTarget::Window(w)) if w.x11_surface().is_some_and(|of| program_of(of).is_some_and(|p| Some(p) == program_of(window)) || is_dialog_of(&self.space, window, of)) => Keys::SameProgram,
            Some(_) => Keys::Elsewhere,
        };
        let started = self.person_started.is_some_and(|at| instant::now().saturating_duration_since(at) < crate::wm::TOKEN_LIFE);
        let lent = self.capture.is_active();
        let may = may_take_front(lent, first, started, keys);
        if may && !may_take_front(lent, first, false, keys) {
            self.person_started = None;
        }
        may
    }

    pub(crate) fn person_started_something(&mut self) {
        self.person_started = Some(instant::now());
    }

    pub(crate) fn panel_pressed(&mut self, serial: u32, to: &WlSurface) {
        if to.client().is_some_and(|c| crate::trusted::is_own_program(&c)) {
            self.panel_presses.made(serial, instant::now());
        }
    }

    pub(crate) fn token_given(&mut self, client: &Client, serial: u32) {
        if crate::trusted::is_own_program(client) && self.panel_presses.used(serial, instant::now()) {
            self.person_started_something();
        }
    }

    pub(crate) fn is_menu_of_the_program_in_use(&self, window: &WindowElement) -> bool {
        self.focused_window().is_some_and(|in_use| is_menu_of(&self.space, window, &in_use))
    }

    pub(super) fn open_behind(&mut self, window: &WindowElement) {
        let in_front = || {
            self.space.elements().rev().find(|w| *w != window && w.0.x11_surface().is_none_or(|x| !x.is_override_redirect())).cloned()
        };
        if let Some(in_use) = self.focused_window().or_else(in_front) {
            self.space.raise_element(&in_use, true);
            if let Some(x11) = in_use.0.x11_surface() {
                self.raise_x11(x11);
            }
            for dialog in super::dialogs_of(&self.space, &in_use) {
                self.space.raise_element(&dialog, false);
                if let Some(x11) = dialog.0.x11_surface() {
                    self.raise_x11(x11);
                }
            }
            self.keep_on_top();
        }
        self.ask_attention_of(window);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_on_a_panel_is_good_for_one_start_and_not_for_long() {
        let now = crate::rig::origin();
        let mut presses = PanelPresses::default();
        assert!(!presses.used(7, now), "a press never made was taken");
        presses.made(7, now);
        presses.made(8, now);
        assert!(presses.used(8, now) && !presses.used(8, now), "a press was taken twice");
        assert!(!presses.used(7, now), "a press before one used was left to use");
        presses.made(9, now);
        assert!(!presses.used(9, now + PRESS_LIFE), "a press long past was taken");
        for serial in 10..20 {
            presses.made(serial, now);
        }
        assert_eq!(presses.0.len(), PRESSES_KEPT);
        assert!(!presses.used(10, now) && presses.used(19, now), "the newest presses are not the ones kept");
    }

    #[test]
    fn only_a_program_in_use_a_new_one_or_one_just_started_takes_the_front() {
        use Keys::*;
        assert!(!may_take_front(false, false, false, Elsewhere), "a program in the background took the front");
        assert!(may_take_front(false, false, false, SameProgram), "the program in use was kept behind");
        assert!(may_take_front(false, false, false, Nowhere), "a window with nothing in use was kept behind");
        assert!(may_take_front(false, true, false, Elsewhere), "a program's first window was kept behind");
        assert!(may_take_front(false, false, true, Elsewhere), "a window the person just started was kept behind");
        for keys in [Nowhere, SameProgram, Elsewhere] {
            assert!(!may_take_front(true, true, true, keys), "a window took the front while the mouse and keyboard were lent");
        }
    }
}
