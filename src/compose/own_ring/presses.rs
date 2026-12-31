// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! Telling the ring and other programs which presses were the person's own.

use smithay::reexports::wayland_server::backend::ObjectId;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::Resource;

use super::start_of;

const QUESTIONS: [&str; 2] = ["org.trindle.Settings", "org.trindle.Store"];
use crate::state::{Compose, Backend};

pub(crate) const SETTLE_INPUTS: u64 = 4;
pub(crate) const SETTLE_MS: u32 = 400;

#[derive(Debug, Default)]
pub(crate) struct Settle {
    inputs: u64,
    pointer: Option<(ObjectId, u64, u32)>,
    keys: Option<(ObjectId, u64, u32, bool)>,
    held: bool,
    up_at: u32,
}

impl Settle {
    pub(crate) fn note(&mut self, pointer: Option<ObjectId>, keys: Option<ObjectId>, ms: u32, held: bool) {
        self.inputs += 1;
        let inputs = self.inputs;
        if self.pointer.as_ref().map(|w| &w.0) != pointer.as_ref() {
            self.pointer = pointer.map(|id| (id, inputs, ms));
        }
        if self.keys.as_ref().map(|w| &w.0) != keys.as_ref() {
            self.keys = keys.map(|id| (id, inputs, ms, false));
        }
        let paused = self.keys.as_ref().is_some_and(|k| self.paused(k, ms));
        if let Some(k) = self.keys.as_mut() {
            k.3 |= paused;
        }
        if self.held && !held {
            self.up_at = ms;
        }
        self.held = held;
    }

    fn paused(&self, keys: &(ObjectId, u64, u32, bool), ms: u32) -> bool {
        let quiet_from = if self.up_at.wrapping_sub(keys.2) < u32::MAX / 2 { self.up_at } else { keys.2 };
        keys.3 || (!self.held && ms.wrapping_sub(quiet_from) >= SETTLE_MS)
    }

    fn settled(&self, root: &ObjectId, click: bool, ms: u32) -> bool {
        let long = |at: u64, since: u32| self.inputs - at >= SETTLE_INPUTS && ms.wrapping_sub(since) >= SETTLE_MS;
        if click {
            return self.pointer.as_ref().is_some_and(|(id, at, since)| id == root && long(*at, *since));
        }
        self.keys.as_ref().is_some_and(|k| &k.0 == root && long(k.1, k.2) && self.paused(k, ms))
    }
}

fn root_of(surface: &WlSurface) -> WlSurface {
    let mut root = surface.clone();
    while let Some(parent) = smithay::wayland::compositor::get_parent(&root) {
        root = parent;
    }
    root
}

impl<BackendData: Backend + 'static> Compose<BackendData> {
    pub fn own_press(&mut self, serial: u32, to: Option<&WlSurface>, placed: bool, click: bool) {
        let ms = self.ring.input_ms;
        if let (Some(to), Some(real)) = (to, self.keys_changed.was) {
            self.own_press_state.tell_was(to, serial, real);
        }
        if !self.ring.by_hand || !placed {
            return;
        }
        self.own_press_state.last_by_hand = to.and_then(Resource::client).map(|c| c.id());
        if to.and_then(Resource::client).is_some_and(|c| crate::trusted::desktops_own(&c)) {
            self.own_press_state.last_on_own = Some(crate::instant::now());
        }
        let on_bar = to.is_some_and(|t| t.client().is_some_and(|c| crate::trusted::is_own_program(&c))
            && (!self.ring.worded || self.ring.settled.settled(&root_of(t).id(), click, ms)));
        self.own_press_state.pressed_by_hand(serial, on_bar);
        if let Some(to) = to {
            self.own_press_state.tell(to, serial);
            self.panel_pressed(serial, to);
            if !self.ring.helped {
                self.question_pressed(serial, to, click, ms);
            }
        }
        self.tell_ring(serial, to, click, ms);
    }

    fn question_pressed(&mut self, serial: u32, to: &WlSurface, click: bool, ms: u32) {
        use smithay::desktop::{layer_map_for_output, WindowSurfaceType};
        use smithay::wayland::shell::xdg::XdgToplevelSurfaceData;
        let Some(client) = to.client() else { return };
        let root = root_of(to);
        let app_id = smithay::wayland::compositor::with_states(&root, |states| {
            states.data_map.get::<XdgToplevelSurfaceData>().and_then(|data| data.lock().ok().and_then(|d| d.app_id.clone()))
        });
        let panel = self.space.outputs()
            .find_map(|o| layer_map_for_output(o).layer_for_surface(&root, WindowSurfaceType::TOPLEVEL).map(|l| l.namespace().to_string()));
        let question = app_id.as_deref().is_some_and(|a| QUESTIONS.contains(&a)) || panel.as_deref() == Some(crate::person_only::PERMISSIONS);
        let settled = self.ring.settled.settled(&root.id(), click, ms);
        if !settled && question {
            tracing::info!("a press on a question that has only just come under the pointer or to the keyboard is not taken as the person's");
        }
        if question && settled && crate::trusted::desktops_own(&client) {
            self.own_press_state.pressed_on_a_question(serial, crate::protocols::own_press::DESKTOPS, crate::instant::now());
        }
    }

    pub(crate) fn note_settled(&mut self, ms: u32) {
        use smithay::wayland::seat::WaylandFocus;
        let pointer = self.pointer.current_focus().and_then(|f| f.wl_surface().map(|s| root_of(&s).id()));
        let keyboard = self.seat.get_keyboard();
        let keys = keyboard.as_ref().and_then(|k| k.current_focus()).and_then(|f| f.wl_surface().map(|s| root_of(&s).id()));
        let held = keyboard.is_some_and(|k| !k.pressed_keys().is_empty());
        self.ring.settled.note(pointer, keys, ms, held);
    }

    fn tell_ring(&mut self, serial: u32, to: Option<&WlSurface>, click: bool, ms: u32) {
        let running = self.ring.running.as_ref().map(|r| r.0);
        let Some(to) = to.filter(|t| running.is_some() && start_of(t) == running) else { return };
        if self.ring.worded && !self.ring.settled.settled(&root_of(to).id(), click, ms) {
            tracing::info!("a press on the ring out for words handed on, before it settled, is not taken as the person's");
            return;
        }
        if self.ring.hand.as_mut().is_some_and(|pipe| !crate::own_press::write(pipe, serial)) {
            self.ring.hand = None;
        }
    }

    pub fn on_screen_key_coming(&mut self) -> Option<(u32, u32)> {
        use smithay::utils::SERIAL_COUNTER;
        let to = self.seat.get_keyboard().and_then(|k| k.current_focus()).and_then(|f| {
            use smithay::wayland::seat::WaylandFocus;
            f.wl_surface().map(|s| s.into_owned())
        });
        let to = to?;
        let before: u32 = SERIAL_COUNTER.next_serial().into();
        let after = |n: u32| match n.wrapping_add(1) {
            0 => 1,
            next => next,
        };
        let (first, second) = (after(before), after(after(before)));
        for named in [first, second] {
            self.own_press_state.tell(&to, named);
            self.tell_ring(named, Some(&to), false, self.ring.input_ms);
            self.panel_pressed(named, &to);
        }
        Some((before, second))
    }

    pub fn on_screen_key_passed_on(&mut self, named: Option<(u32, u32)>) {
        let Some((before, last)) = named else { return };
        for _ in 0..4 {
            let taken: u32 = smithay::utils::SERIAL_COUNTER.next_serial().into();
            if taken >= last || taken < before {
                break;
            }
        }
    }

    pub fn pointer_put_by_hand(&self) -> bool {
        self.ring.hand_at == Some(self.pointer.current_location())
    }
}

impl<BackendData: Backend + 'static> crate::protocols::own_press::OwnPressHandler for Compose<BackendData> {
    fn own_press_state(&mut self) -> &mut crate::protocols::own_press::OwnPressState {
        &mut self.own_press_state
    }

    fn trindles_own(&mut self, client: &smithay::reexports::wayland_server::Client) -> Option<i32> {
        crate::trusted::desktops_own(client).then_some(crate::protocols::own_press::DESKTOPS)
    }

    fn hand_out(&mut self, end: std::os::fd::OwnedFd, asker: crate::state::Asker, token: Option<String>) {
        let now = crate::instant::now();
        let pressed = self.own_press_state.last_on_own.filter(|at| now.checked_duration_since(*at).is_some_and(|d| d <= crate::capture::GRANT_LIFE));
        let client = self.take_handed(std::os::unix::net::UnixStream::from(end), asker, pressed);
        #[cfg(test)]
        {
            self.own_press_state.handed_out = client.clone();
        }
        let state = client.as_ref().and_then(|c| c.get_data::<crate::state::ClientState>());
        if let (Some(state), Some(token)) = (state, token.filter(|_| asker == crate::state::Asker::ProgramAtPress)) {
            let _ = state.press_token.set(token);
        }
    }

    fn hands_changed(&mut self) {
        self.ring.hands_seen = None;
    }

    fn vouched(&mut self, token: &str) -> bool {
        use smithay::wayland::xdg_activation::{XdgActivationHandler, XdgActivationToken};
        let token = XdgActivationToken::from(token.to_string());
        let Some(data) = self.activation_state().data_for_token(&token) else { return false };
        crate::state::spend_chosen(data);
        data.timestamp.elapsed() < crate::wm::TOKEN_LIFE
    }

    fn hand_on(&mut self, from: &smithay::reexports::wayland_server::Client, part: &str, words: Vec<String>) -> bool {
        use crate::desktop_word::{tell, Word, RING_PART};
        let state = from.get_data::<crate::state::ClientState>();
        let (unasked, forward) = state.map_or((false, false), |s| (s.unasked, s.forward));
        let chooses = state.is_some_and(|s| s.chooses.swap(false, std::sync::atomic::Ordering::Relaxed));
        if part == RING_PART {
            let opens = super::opens(&words);
            let Some(pipe) = self.ring.word.as_mut() else { return false };
            let told = tell(pipe, &Word::Ring { words, own: false });
            self.ring.worded |= told && opens;
            return told;
        }
        let press = state.and_then(|s| s.press_token.get());
        let told = self.own_press_state.tell_heard(part, &words, unasked || forward, press.map(String::as_str)).is_some();
        if told && (unasked || forward) {
            self.come_for(part, forward);
        } else if told && chooses {
            self.choose_part(part);
        }
        told
    }
}

const PART_WINDOWS: [(&str, &str); 7] = [("trindle-settings", QUESTIONS[0]), ("trindle-apps", QUESTIONS[1]), ("trindle-text", "org.trindle.Text"),
    ("trindle-activity", "org.trindle.Activity"), ("trindle-drives", "org.trindle.Drives"), ("trindle-report", "org.trindle.report"),
    ("trindle-eye-dropper", "org.trindle.EyeDropperList")];

impl<BackendData: Backend + 'static> Compose<BackendData> {
    fn come_for(&mut self, part: &str, forward: bool) {
        let Some((showing, away)) = self.windows_of_part(part) else { return };
        for w in &showing {
            if forward {
                self.forward_without_keys(w);
            } else {
                self.ask_attention_of(w);
            }
        }
        for w in &away {
            self.ask_attention_of(w);
        }
        for w in showing.iter().chain(&away) {
            crate::panel::not_chosen_yet(w);
        }
    }

    fn choose_part(&mut self, part: &str) {
        let Some((showing, away)) = self.windows_of_part(part) else { return };
        for w in showing.iter().chain(&away) {
            crate::panel::chosen_now(w);
        }
        if let Some(surface) = showing.last().or(away.last()).and_then(|w| w.wl_surface()).map(|s| s.into_owned()) {
            self.bring_forward(&surface, true);
        }
    }

    fn windows_of_part(&self, part: &str) -> Option<(Vec<crate::shell::WindowElement>, Vec<crate::shell::WindowElement>)> {
        let app_id = PART_WINDOWS.iter().find(|(p, _)| *p == part).map(|(_, a)| *a)?;
        let own = |w: &crate::shell::WindowElement| {
            w.app_id() == app_id && w.wl_surface().and_then(|s| s.client()).is_some_and(|c| crate::trusted::desktops_own(&c))
        };
        let showing = self.space.elements().filter(|w| own(w)).cloned().collect();
        let away = self.minimized.iter().chain(&self.hidden).map(|(w, _)| w).filter(|w| own(w)).cloned().collect();
        Some((showing, away))
    }
}
crate::delegate_own_press!(@<BackendData: Backend + 'static> Compose<BackendData>);
