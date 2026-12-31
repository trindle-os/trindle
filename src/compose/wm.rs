// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! What the keyboard shortcuts and the window buttons ask for: start a
//! program, close, fill the screen, fill half of it, go full screen, and step
//! through the open windows.

use std::cell::RefCell;
use std::process::Stdio;

use smithay::desktop::{layer_map_for_output, space::SpaceElement};
use smithay::output::{Output, WeakOutput};
use smithay::utils::{Logical, Point, Rectangle, Size};

use crate::config::Action;
use crate::focus::KeyboardFocusTarget;
use crate::shell::{mark_filling, Fills, WindowElement};
use crate::state::{Compose, Backend};

pub(crate) const READER_COMMAND: &str = "trindle-settings --screen-reader";

const ACTIVATION_ENV: &str = "XDG_ACTIVATION_TOKEN";
pub(crate) const TOKEN_LIFE: std::time::Duration = std::time::Duration::from_secs(10);

thread_local! {
    static PLUGIN_KEYS: RefCell<crate::limits::Rate> =
        RefCell::new(crate::limits::Rate::new(crate::limits::SHORTCUTS_PER_SECOND, std::time::Duration::from_secs(1)));
}

#[derive(Default)]
struct Before(RefCell<Option<Rectangle<i32, Logical>>>);

#[derive(Default)]
struct Squeezed(RefCell<Kept>);

#[derive(Default)]
struct PutOn(RefCell<Option<(Point<i32, Logical>, WeakOutput)>>);

type Kept = Option<(Rectangle<i32, Logical>, Point<i32, Logical>)>;

pub fn kept_here(kept: Kept, now_at: Point<i32, Logical>) -> Kept {
    kept.filter(|(_, left)| *left == now_at)
}

pub fn put_back(kept: Kept, room: Rectangle<i32, Logical>) -> Option<Rectangle<i32, Logical>> {
    kept.map(|(before, _)| before).filter(|b| (b.loc + b.size).y <= (room.loc + room.size).y)
}

pub fn screen_for(frame: Option<Rectangle<i32, Logical>>, at: Option<Point<i32, Logical>>, screens: &[Rectangle<i32, Logical>]) -> Option<usize> {
    let share = |g: &Rectangle<i32, Logical>| frame.and_then(|f| f.intersection(*g)).map_or(0, |r| i64::from(r.size.w) * i64::from(r.size.h));
    let mut best: Option<(i64, usize)> = None;
    for (i, g) in screens.iter().enumerate() {
        let s = share(g);
        if s > 0 && best.is_none_or(|(b, _)| s > b) {
            best = Some((s, i));
        }
    }
    best.map(|(_, i)| i).or_else(|| screens.iter().position(|g| at.is_some_and(|p| g.contains(p))))
}

pub const BACK_SHARE: f64 = 0.8;

pub fn going_back(was: Option<Rectangle<i32, Logical>>, room: Rectangle<i32, Logical>, extra: Size<i32, Logical>) -> Rectangle<i32, Logical> {
    let own = was.filter(|r| !r.size.is_empty() && ((r.size + extra).w < room.size.w || (r.size + extra).h < room.size.h));
    own.unwrap_or_else(|| {
        let share = |n: i32| (f64::from(n) * BACK_SHARE).round() as i32;
        let frame = Size::<i32, Logical>::from((share(room.size.w), share(room.size.h)));
        let loc = room.loc + Point::from(((room.size.w - frame.w) / 2, (room.size.h - frame.h) / 2));
        Rectangle::new(loc, ((frame.w - extra.w).max(1), (frame.h - extra.h).max(1)).into())
    })
}

pub const PLACED_LOG: &str = "trindle_compose::placed";

#[derive(Default)]
struct Fitted(RefCell<Option<Rectangle<i32, Logical>>>);

fn tell_content(window: &WindowElement, content: Rectangle<i32, Logical>) {
    if let Some(toplevel) = window.0.toplevel() {
        toplevel.with_pending_state(|state| state.size = Some(content.size));
        if toplevel.is_initial_configure_sent() {
            toplevel.send_pending_configure();
        }
    } else if let Some(x11) = window.0.x11_surface() {
        let _ = x11.configure(content);
    }
}

fn content_in(window: &WindowElement, area: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
    let extra = window.deco_extra_to_come();
    Rectangle::new(
        area.loc + window.deco_offset_to_come(),
        ((area.size.w - extra.w).max(1), (area.size.h - extra.h).max(1)).into(),
    )
}

pub fn squeezed(frame: Rectangle<i32, Logical>, room: Rectangle<i32, Logical>, screen: Rectangle<i32, Logical>) -> Option<Rectangle<i32, Logical>> {
    let foot = room.loc.y + room.size.h;
    if !screen.overlaps(frame) || frame.loc.y + frame.size.h <= foot {
        return None;
    }
    let y = (foot - frame.size.h).max(room.loc.y);
    let h = (foot - y).max(1);
    Some(Rectangle::new((frame.loc.x, y).into(), (frame.size.w, h).into()))
}

const ADJUSTERS: [&str; 6] = ["wpctl", "pactl", "playerctl", "brightnessctl", "trindle-brightness", "trindle-display"];

fn only_adjusts(command: &str) -> bool {
    command.chars().all(|c| c.is_ascii_alphanumeric() || " @_-.%+:/=".contains(c))
        && command.split_whitespace().next().is_some_and(|p| ADJUSTERS.contains(&p))
}

impl<BackendData: Backend> Compose<BackendData> {
    pub fn do_action(&mut self, action: Action) {
        let focused = self.focused_window();
        match action {
            Action::Execute(cmd) => match crate::level::kind_of(&cmd) {
                Some(kind) => {
                    if let Some(child) = self.start(&cmd) {
                        crate::level::show_after(child, kind);
                    }
                }
                None => self.spawn(&cmd),
            },
            Action::Plugin(cmd) => {
                let allowed = PLUGIN_KEYS.with(|r| r.borrow_mut().allow());
                if self.capture.from_box {
                    tracing::warn!("a plugin shortcut was typed by a plugin's made-up keyboard: left unrun");
                } else if allowed {
                    self.spawn(&cmd);
                } else {
                    tracing::warn!("a plugin shortcut was left unrun: too many in a second");
                }
            }
            Action::Close => focused.iter().for_each(|w| self.close_window(w)),
            Action::ToggleMaximize => {
                if let Some(w) = focused { self.toggle_maximize(&w) }
            }
            Action::ToggleFullscreen => {
                if let Some(w) = focused { self.toggle_fullscreen(&w) }
            }
            Action::SnapLeft | Action::SnapRight => {
                if let Some(w) = focused { self.snap(&w, action == Action::SnapLeft) }
            }
            Action::PreviousDesktop | Action::NextDesktop => self.step_desktop(action == Action::NextDesktop, None),
            Action::WindowToPreviousDesktop | Action::WindowToNextDesktop => self.step_desktop(action == Action::WindowToNextDesktop, focused),
            Action::NextWindow => self.cycle_windows(true),
            Action::PreviousWindow => self.cycle_windows(false),
            Action::Iconify => {
                if let Some(surface) = focused.and_then(|w| w.wl_surface().map(|s| s.into_owned())) {
                    self.set_window_minimized(&surface, true);
                }
            }
            Action::RestartParts => {
                let env = self.socket_name.iter().map(|n| ("WAYLAND_DISPLAY".to_string(), n.clone()))
                    .chain(self.xdisplay.map(|x| ("DISPLAY".to_string(), format!(":{x}")))).collect();
                crate::restart::parts(env, "the restart-the-parts keys");
            }
            Action::RestartAll => self.spawn(crate::restart::ASK_COMMAND),
            Action::Touchpad(wanted) => {
                use crate::common::pointer;
                let on = pointer::touchpad_after(self.config.pointer.touchpad_on, wanted);
                match crate::common::files::set_setting(pointer::TOUCHPAD_ON, if on { "yes" } else { "no" }) {
                    Ok(()) => {
                        self.reconfigure();
                        crate::level::show_touchpad(on);
                    }
                    Err(e) => tracing::warn!("the touchpad key could not be kept: {e}"),
                }
            }
            Action::Exit => self.running.store(false, std::sync::atomic::Ordering::SeqCst),
            Action::Nothing => {}
        }
    }

    pub fn spawn(&mut self, command: &str) {
        if let Some(child) = self.start(command) {
            crate::session::let_go(child);
        }
    }

    fn start(&mut self, command: &str) -> Option<std::process::Child> {
        if self.ring_asked_for(command) || self.screenshot_asked_for(command) || self.word_to_ring(command) {
            return None;
        }
        let (mut cmd, _handed) = self.command_for(command, self.ring.by_hand);
        cmd.stdin(Stdio::null());
        crate::session::usual_files(&mut cmd);
        cmd.env_remove(crate::own_helpers::OWN_KEY);
        if self.ring.by_hand && command.trim() == crate::wm::READER_COMMAND {
            cmd.env(crate::own_helpers::OWN_KEY, "1");
        }
        cmd.env_remove(ACTIVATION_ENV);
        if self.ring.by_hand {
            cmd.env(ACTIVATION_ENV, self.key_token());
            if !only_adjusts(command) {
                self.person_started_something();
            }
        }
        if self.ring.keeps() {
            cmd.env(crate::ring_pulse::KEEPER, "1");
        } else {
            cmd.env_remove(crate::ring_pulse::KEEPER);
        }
        if let Some(name) = &self.socket_name {
            cmd.env("WAYLAND_DISPLAY", name);
        }
        if let Some(x) = self.xdisplay {
            cmd.env("DISPLAY", format!(":{x}"));
        }
        match cmd.spawn() {
            Ok(child) => Some(child),
            Err(e) => {
                tracing::warn!(command, "could not start: {e}");
                None
            }
        }
    }

    fn key_token(&mut self) -> String {
        self.xdg_activation_state.retain_tokens(|_, data| data.timestamp.elapsed() < TOKEN_LIFE);
        self.xdg_activation_state.create_external_token(None).0.as_str().to_string()
    }

    pub fn focused_window(&self) -> Option<WindowElement> {
        match self.seat.get_keyboard()?.current_focus()? {
            KeyboardFocusTarget::Window(w) => self.space.elements().find(|e| e.0 == w).cloned(),
            _ => None,
        }
    }

    pub fn close_window(&self, window: &WindowElement) {
        if let Some(toplevel) = window.0.toplevel() {
            toplevel.send_close();
        } else if let Some(x11) = window.0.x11_surface() {
            let _ = x11.close();
        }
    }

    pub fn screen_of(&self, window: &WindowElement) -> Option<Output> {
        let outputs: Vec<&Output> = self.space.outputs().collect();
        let screens: Vec<Rectangle<i32, Logical>> = outputs.iter().filter_map(|o| self.space.output_geometry(o)).collect();
        if screens.len() != outputs.len() {
            return outputs.first().map(|o| (*o).clone());
        }
        let at = screen_for(self.space.element_geometry(window), self.space.element_location(window), &screens);
        outputs.get(at.unwrap_or(0)).map(|o| (*o).clone())
    }

    pub fn screen_shown_on(&self, window: &WindowElement) -> Option<Output> {
        self.screen_of(window).filter(|_| !self.space.outputs_for_element(window).is_empty())
    }

    fn screen_filled(&self, window: &WindowElement) -> Option<Output> {
        let stands = self.space.element_location(window);
        let put = window.0.user_data().get::<PutOn>().and_then(|p| p.0.borrow().clone());
        put.filter(|(loc, _)| Some(*loc) == stands)
            .and_then(|(_, output)| self.space.outputs().find(|o| output == **o).cloned())
            .or_else(|| self.screen_of(window))
    }

    fn put_on(window: &WindowElement, at: Point<i32, Logical>, output: &Output) {
        window.0.user_data().get_or_insert(PutOn::default).0.replace(Some((at, output.downgrade())));
    }

    fn left_its_place(window: &WindowElement) {
        if let Some(put) = window.0.user_data().get::<PutOn>() {
            put.0.take();
        }
    }

    fn usable_area(&self, window: &WindowElement) -> Option<(Output, Rectangle<i32, Logical>)> {
        let output = self.screen_filled(window)?;
        let room = self.room_of(&output)?;
        Some((output, room))
    }

    fn place(&mut self, window: &WindowElement, output: &Output, area: Rectangle<i32, Logical>, fills: Fills) {
        let area = self.inside_gap(area);
        crate::animate::reshaping(window, self.frame_of(window).unwrap_or(area), area);
        let before = window.0.user_data().get_or_insert(Before::default);
        if before.0.borrow().is_none() {
            if let Some(loc) = self.space.element_location(window) {
                *before.0.borrow_mut() = Some(Rectangle::new(loc, window.client_size()));
            }
        }
        self.mark_filling(window, Some(fills));
        let content = content_in(window, area);
        tracing::info!(target: PLACED_LOG, "{} {}: told {}x{} in a free room of {}x{}", window.app_id(), if fills == Fills::Room { "maximised" } else { "placed" },
                       content.size.w, content.size.h, area.size.w, area.size.h);
        tell_content(window, content);
        self.space.map_element(window.clone(), area.loc, true);
        Self::put_on(window, area.loc, output);
    }

    fn restore(&mut self, window: &WindowElement, at: Option<Point<i32, Logical>>) {
        self.mark_filling(window, None);
        let before = window.0.user_data().get_or_insert(Before::default);
        let kept = before.0.borrow_mut().take();
        let was = self.back_to(window, kept);
        Self::left_its_place(window);
        let loc = at.or(was.map(|r| r.loc));
        if let (None, Some(r), Some(now)) = (at, was, self.frame_of(window)) {
            let extra = window.deco_extra_to_come();
            crate::animate::reshaping(window, now, Rectangle::new(r.loc, r.size + extra));
        }
        if let Some(toplevel) = window.0.toplevel() {
            toplevel.with_pending_state(|state| state.size = was.map(|r| r.size));
            if toplevel.is_initial_configure_sent() {
                toplevel.send_pending_configure();
            }
        } else if let Some(x11) = window.0.x11_surface() {
            if let (Some(r), Some(loc)) = (was, loc) {
                let _ = x11.configure(Rectangle::new(loc + window.deco_offset(), r.size));
            }
        }
        if let Some(loc) = loc {
            self.space.map_element(window.clone(), loc, true);
        }
    }

    pub(crate) fn let_go_of_half(&mut self, window: &WindowElement) -> Option<Size<i32, Logical>> {
        if !window.half_to_come() {
            return None;
        }
        let frame = Rectangle::new(self.space.element_location(window)?, window.whole_size());
        self.mark_filling(window, None);
        if let Some(before) = window.0.user_data().get::<Before>() {
            before.0.take();
        }
        Self::left_its_place(window);
        let content = content_in(window, frame);
        tell_content(window, content);
        Some(content.size)
    }

    fn mark_filling(&mut self, window: &WindowElement, fills: Option<Fills>) {
        if let Some(toplevel) = window.0.toplevel() {
            toplevel.with_pending_state(|state| mark_filling(&mut state.states, fills));
        } else if let Some(x11) = window.0.x11_surface() {
            let _ = x11.set_maximized(fills == Some(Fills::Room));
            window.mark_older_half(fills.is_some_and(|f| f != Fills::Room));
            self.panel_stale = true;
        }
    }

    fn back_to(&self, window: &WindowElement, kept: Option<Rectangle<i32, Logical>>) -> Option<Rectangle<i32, Logical>> {
        match self.usable_area(window) {
            Some((_, room)) => Some(going_back(kept, room, window.deco_extra_to_come())),
            None => kept,
        }
    }

    fn is_placed(window: &WindowElement) -> bool {
        let snapped = window.0.user_data().get::<Before>().is_some_and(|b| b.0.borrow().is_some());
        window.is_maximized() || snapped
    }

    pub fn toggle_maximize(&mut self, window: &WindowElement) {
        if Self::is_placed(window) {
            self.restore(window, None);
        } else {
            self.maximize(window);
        }
    }

    pub fn fit_windows_to_room(&mut self) {
        let outputs: Vec<Output> = self.space.outputs().cloned().collect();
        for output in outputs {
            let Some(screen) = self.space.output_geometry(&output) else { continue };
            let Some(room) = self.room_of(&output) else { continue };
            let fitted = output.user_data().get_or_insert(Fitted::default);
            let was = fitted.0.replace(Some(room));
            if was.is_none_or(|w| w == room) {
                continue;
            }
            let on_it = |w: &&WindowElement| match w.is_maximized() {
                true => self.screen_filled(w).as_ref() == Some(&output),
                false => self.space.outputs_for_element(w).contains(&output),
            };
            let windows: Vec<WindowElement> = self.space.elements().filter(on_it).cloned().collect();
            for window in windows {
                self.fit_one(&window, &output, room, screen);
            }
        }
        self.keep_maximised_filling();
    }

    fn keep_maximised_filling(&mut self) {
        let filling: Vec<WindowElement> = self.space.elements()
            .filter(|w| w.is_maximized() && !w.fullscreen_to_come())
            .cloned().collect();
        for window in filling {
            let Some((output, room)) = self.usable_area(&window) else { continue };
            let area = self.inside_gap(room);
            let content = content_in(&window, area);
            if let Some(toplevel) = window.0.toplevel() {
                if toplevel.with_pending_state(|s| s.size) != Some(content.size) {
                    toplevel.with_pending_state(|s| s.size = Some(content.size));
                    if toplevel.is_initial_configure_sent() {
                        toplevel.send_pending_configure();
                    }
                }
            } else if let Some(x11) = window.0.x11_surface() {
                if x11.geometry() != content {
                    let _ = x11.configure(content);
                }
            }
            Self::put_on(&window, area.loc, &output);
            if self.space.element_location(&window) != Some(area.loc) {
                crate::shell::place_keeping_order(&mut self.space, window, area.loc);
            }
        }
    }

    fn room_of(&self, output: &Output) -> Option<Rectangle<i32, Logical>> {
        let screen = self.space.output_geometry(output)?;
        let zone = layer_map_for_output(output).non_exclusive_zone();
        Some(Rectangle::new(screen.loc + zone.loc, zone.size))
    }

    fn inside_gap(&self, area: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
        let gap = self.config.gap;
        Rectangle::new(
            (area.loc.x + gap, area.loc.y + gap).into(),
            ((area.size.w - 2 * gap).max(1), (area.size.h - 2 * gap).max(1)).into(),
        )
    }

    pub fn fit_window_to_room(&mut self, window: &WindowElement) {
        let Some(output) = self.screen_filled(window) else { return };
        let (Some(screen), Some(room)) = (self.space.output_geometry(&output), self.room_of(&output)) else { return };
        self.fit_one(window, &output, room, screen);
    }

    fn fit_one(&mut self, window: &WindowElement, output: &Output, room: Rectangle<i32, Logical>, screen: Rectangle<i32, Logical>) {
        if window.fullscreen_to_come() {
            return;
        }
        if window.is_maximized() {
            self.place(window, output, room, Fills::Room);
            return;
        }
        let Some(loc) = self.space.element_location(window) else { return };
        let frame = Rectangle::new(loc, window.geometry().size);
        let kept = window.0.user_data().get_or_insert(Squeezed::default);
        let saved = kept_here(*kept.0.borrow(), loc);
        let to = match put_back(saved, room) {
            Some(before) => {
                kept.0.replace(None);
                Some(before)
            }
            None => {
                let to = squeezed(frame, room, screen);
                let next = match (to, saved) {
                    (Some(to), Some((before, _))) => Some((before, to.loc)),
                    (Some(to), None) => Some((frame, to.loc)),
                    (None, saved) => saved,
                };
                kept.0.replace(next);
                to
            }
        };
        if let Some(to) = to {
            self.set_frame(window, to);
        }
    }

    pub(crate) fn frame_of(&self, window: &WindowElement) -> Option<Rectangle<i32, Logical>> {
        Some(Rectangle::new(self.space.element_location(window)?, window.geometry().size))
    }

    fn set_frame(&mut self, window: &WindowElement, frame: Rectangle<i32, Logical>) {
        crate::animate::reshaping(window, self.frame_of(window).unwrap_or(frame), frame);
        let content = content_in(window, frame);
        if window.is_x11() || window.client_size() != content.size {
            tell_content(window, content);
        }
        self.space.map_element(window.clone(), frame.loc, false);
    }

    pub fn maximize(&mut self, window: &WindowElement) {
        if let Some((output, area)) = self.usable_area(window) {
            self.place(window, &output, area, Fills::Room);
        }
    }

    pub fn unmaximize(&mut self, window: &WindowElement) {
        tracing::info!(target: PLACED_LOG, "{} asks to go back: {}", window.app_id(), if Self::is_placed(window) { "goes back" } else { "was not filling anything" });
        if Self::is_placed(window) {
            self.restore(window, None);
        }
    }

    pub fn restore_for_drag(&mut self, window: &WindowElement, pointer: Point<f64, Logical>) -> Option<Point<i32, Logical>> {
        if !Self::is_placed(window) {
            return None;
        }
        let loc = self.space.element_location(window)?;
        let width = window.geometry().size.w.max(1) as f64;
        let across = ((pointer.x - loc.x as f64) / width).clamp(0.0, 1.0);
        let kept = window.0.user_data().get::<Before>().and_then(|b| *b.0.borrow());
        self.mark_filling(window, None);
        let was = self.back_to(window, kept);
        let new_width = was.map_or(width, |r| f64::from((r.size + window.deco_extra_to_come()).w));
        let at = Point::from(((pointer.x - across * new_width).round() as i32, loc.y));
        self.restore(window, Some(at));
        Some(at)
    }

    pub fn snap(&mut self, window: &WindowElement, left: bool) {
        if let Some((output, area)) = self.usable_area(window) {
            let half = area.size.w / 2;
            let x = if left { area.loc.x } else { area.loc.x + half };
            let w = if left { half } else { area.size.w - half };
            let rect = Rectangle::new((x, area.loc.y).into(), (w, area.size.h).into());
            self.place(window, &output, rect, if left { Fills::LeftHalf } else { Fills::RightHalf });
        }
    }

    pub fn toggle_fullscreen(&mut self, window: &WindowElement) {
        if let Some(toplevel) = window.0.toplevel() {
            if window.fullscreen_to_come() {
                smithay::wayland::shell::xdg::XdgShellHandler::unfullscreen_request(self, toplevel.clone());
            } else {
                smithay::wayland::shell::xdg::XdgShellHandler::fullscreen_request(self, toplevel.clone(), None);
            }
        } else if let Some(x11) = window.0.x11_surface().cloned() {
            use smithay::xwayland::XwmHandler;
            let Some(xwm) = x11.xwm_id() else { return };
            if x11.is_fullscreen() {
                self.unfullscreen_request(xwm, x11);
            } else {
                self.fullscreen_request(xwm, x11);
            }
        }
    }

    pub fn cycle_windows(&mut self, forward: bool) {
        if forward {
            if let Some(i) = self.minimized.iter().position(|(w, _)| self.workspace_of(w) == self.active_workspace) {
                let (window, loc) = self.minimized.remove(i);
                self.bring_back(window.clone(), loc);
                self.choose_window(&window);
                return;
            }
        }
        let windows: Vec<WindowElement> = self.space.elements().filter(|w| crate::panel::is_listed(w)).cloned().collect();
        if windows.len() < 2 {
            if let Some(w) = windows.first() {
                self.choose_window(w);
            }
            return;
        }
        if forward {
            let back = windows[0].clone();
            self.choose_window(&back);
        } else {
            let front = windows[windows.len() - 1].clone();
            let rest: Vec<WindowElement> = windows[..windows.len() - 1].to_vec();
            self.space.raise_element(&front, false);
            for w in rest {
                self.space.raise_element(&w, false);
            }
            let top = windows[windows.len() - 2].clone();
            self.choose_window(&top);
        }
    }
}

#[cfg(test)]
mod room_tests {
    use super::*;

    fn r(x: i32, y: i32, w: i32, h: i32) -> Rectangle<i32, Logical> {
        Rectangle::new((x, y).into(), (w, h).into())
    }

    #[test]
    fn a_window_goes_back_to_where_it_was_or_smaller_than_the_room() {
        let room = r(100, 0, 1000, 500);
        let none = Size::from((0, 0));
        assert_eq!(going_back(Some(r(200, 50, 600, 300)), room, none), r(200, 50, 600, 300), "its own size is kept");
        assert_eq!(going_back(Some(r(100, 0, 1000, 400)), room, none), r(100, 0, 1000, 400), "shorter than the room is its own");
        assert_eq!(going_back(Some(room), room, none), r(200, 50, 800, 400), "as big as the room it goes to four fifths");
        assert_eq!(going_back(Some(r(0, 0, 1400, 900)), room, none), r(200, 50, 800, 400), "bigger than the room the same");
        assert_eq!(going_back(None, room, none), r(200, 50, 800, 400), "never placed, the same");
        assert_eq!(going_back(Some(r(5, 5, 0, 0)), room, none), r(200, 50, 800, 400), "no size yet, the same");
        assert_eq!(going_back(Some(r(100, 0, 990, 470)), room, Size::from((10, 30))), r(200, 50, 790, 370), "with a title bar of ours");
    }

    #[test]
    fn a_window_with_no_size_yet_is_on_the_screen_it_was_placed_on() {
        let (laptop, monitor) = (r(0, 0, 1500, 1000), r(1500, 0, 1920, 1080));
        let screens = [laptop, monitor];
        assert_eq!(screen_for(Some(r(2460, 540, 0, 0)), Some((2460, 540).into()), &screens), Some(1));
        assert_eq!(screen_for(Some(r(100, 100, 0, 0)), Some((100, 100).into()), &screens), Some(0));
        assert_eq!(screen_for(Some(r(1400, 0, 800, 600)), Some((1400, 0).into()), &screens), Some(1), "most of it is on the monitor");
        assert_eq!(screen_for(Some(r(9000, 0, 0, 0)), Some((9000, 0).into()), &screens), None, "off every screen: the caller takes the first");
        assert_eq!(screen_for(None, None, &screens), None);
    }

    #[test]
    fn a_window_under_the_keyboard_moves_up_then_shrinks() {
        let screen = r(0, 0, 1000, 800);
        let room = r(0, 0, 1000, 500);
        assert_eq!(squeezed(r(10, 400, 300, 200), room, screen), Some(r(10, 300, 300, 200)), "moved up whole");
        assert_eq!(squeezed(r(10, 100, 300, 700), room, screen), Some(r(10, 0, 300, 500)), "too tall, so shorter");
        assert_eq!(squeezed(r(10, 50, 300, 200), room, screen), None, "already fits");
        assert_eq!(squeezed(r(1200, 400, 300, 300), room, screen), None, "on another screen");
        let top_bar = r(0, 30, 1000, 470);
        assert_eq!(squeezed(r(0, 0, 300, 900), top_bar, screen), Some(r(0, 30, 300, 470)), "never above the room's top");
    }

    #[test]
    fn a_squeezed_window_goes_back_unless_the_person_moved_it() {
        let before = r(10, 400, 300, 200);
        let kept = Some((before, (10, 300).into()));
        let big = r(0, 0, 1000, 800);
        let small = r(0, 0, 1000, 500);
        assert_eq!(put_back(kept_here(kept, (10, 300).into()), big), Some(before));
        assert_eq!(put_back(kept_here(kept, (10, 300).into()), small), None, "the room is still too small");
        assert_eq!(kept_here(kept, (200, 120).into()), None, "dragged elsewhere: left where the person put it");
        assert_eq!(put_back(None, big), None);
    }

    #[test]
    fn every_window_fits_above_the_keyboard_each_time_it_comes_out() {
        use crate::rig::{alone, Rig};
        alone("wm::room_tests::every_window_fits_above_the_keyboard_each_time_it_comes_out", |dir| {
            let mut rig = Rig::new(dir);
            let who = rig.join(Default::default());
            let surface = rig.window_first_drawn(who, false, (300, 600));
            let window = rig.state.space.elements().last().cloned().unwrap();
            let screen = rig.state.space.output_geometry(&rig.output).unwrap();
            let frame = |rig: &mut Rig| {
                rig.pump();
                let size = window.0.toplevel().unwrap().with_pending_state(|s| s.size)
                    .unwrap_or_else(|| window.client_size());
                rig.show(who, &surface, size.w, size.h);
                Rectangle::new(rig.state.space.element_location(&window).unwrap(), window.geometry().size)
            };
            let foot = |r: Rectangle<i32, Logical>| r.loc.y + r.size.h;
            let start = frame(&mut rig);
            assert!(foot(start) > 480, "the window reaches under where the keyboard goes: {start:?}");

            let keys = rig.keyboard_panel(who, 320);
            let room = 800 - 320;
            assert!(foot(frame(&mut rig)) <= room, "the keyboard's first time out");

            rig.put_away(&keys);
            assert_eq!(frame(&mut rig), start, "back where it was once the keyboard goes");

            rig.state.space.map_element(window.clone(), (start.loc.x, 0), true);
            rig.show(who, &surface, 300, 800);
            keys.commit();
            rig.pump();
            rig.show(who, &keys, screen.size.w, 320);
            assert!(foot(frame(&mut rig)) <= room, "the keyboard's second time out, after a resize");

            rig.state.maximize(&window);
            let full = frame(&mut rig);
            assert!(foot(full) <= room && full.size.h > room - 100, "filled the room above the keys: {full:?}");
            rig.put_away(&keys);
            let full = frame(&mut rig);
            assert!(foot(full) > room, "filled the whole screen once the keyboard went: {full:?}");
            keys.commit();
            rig.pump();
            rig.show(who, &keys, screen.size.w, 320);
            assert!(foot(frame(&mut rig)) <= room, "filled only the room again when it came back");
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_a_plain_adjuster_counts() {
        for plain in ["wpctl set-volume -l 1.0 @DEFAULT_AUDIO_SINK@ 5%+", "wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle",
                      "trindle-brightness kbd up", "trindle-display switch"] {
            assert!(super::only_adjusts(plain), "{plain}");
        }
        for more in ["wpctl set-volume 1 1 > ~/x", "wpctl < /x", "wpctl (x)", "wpctl {x}", "wpctl x\rfoot", "wpctl a; b",
                     "wpctl $(x)", "wpctl `x`", "wpctl a && b", "wpctl 'a'", "wpctl \"a\"", "wpctl a\\b", "wpctl a*", "foot"] {
            assert!(!super::only_adjusts(more), "{more:?}");
        }
    }
}
