//! What a window told to fill its room, or half of it, looks like at the room's edges.

use std::cell::Cell;

use smithay::backend::renderer::element::{solid::SolidColorRenderElement, Id, Kind};
use smithay::backend::renderer::utils::{with_renderer_surface_state, CommitCounter};
use smithay::backend::renderer::Color32F;
use smithay::desktop::{space::SpaceElement, WindowSurface};
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State;
use smithay::utils::{Logical, Physical, Point, Rectangle, Scale, Size};
use smithay::wayland::shell::xdg::ToplevelStateSet;

use super::WindowElement;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fills {
    Room,
    LeftHalf,
    RightHalf,
}

const UNDRAWN: Color32F = Color32F::BLACK;

const TILED: [State; 4] = [State::TiledLeft, State::TiledRight, State::TiledTop, State::TiledBottom];

#[derive(Default)]
struct OlderHalf(Cell<bool>);

struct Undrawn([Id; 2]);

fn tiled(states: &ToplevelStateSet) -> bool {
    TILED.iter().any(|t| states.contains(*t))
}

pub fn mark(states: &mut ToplevelStateSet, fills: Option<Fills>) {
    let meets: &[State] = match fills {
        None => &[],
        Some(Fills::Room) => &[State::Maximized],
        Some(Fills::LeftHalf) => &[State::TiledLeft, State::TiledTop, State::TiledBottom],
        Some(Fills::RightHalf) => &[State::TiledRight, State::TiledTop, State::TiledBottom],
    };
    for state in TILED.into_iter().chain([State::Maximized]) {
        if meets.contains(&state) {
            states.set(state);
        } else {
            states.unset(state);
        }
    }
}

impl WindowElement {
    pub fn mark_older_half(&self, half: bool) {
        self.user_data().get_or_insert(OlderHalf::default).0.set(half);
    }

    fn older_half(&self) -> bool {
        self.user_data().get::<OlderHalf>().is_some_and(|h| h.0.get())
    }

    pub fn half_to_come(&self) -> bool {
        match self.0.underlying_surface() {
            WindowSurface::Wayland(t) => t.with_pending_state(|s| tiled(&s.states)),
            WindowSurface::X11(_) => self.older_half(),
        }
    }

    pub fn fills_its_room(&self) -> bool {
        match self.0.underlying_surface() {
            WindowSurface::Wayland(t) => {
                let states = t.current_state().states;
                states.contains(State::Maximized) || tiled(&states)
            }
            WindowSurface::X11(x) => x.is_maximized() || self.older_half(),
        }
    }

    fn told_and_drawn(&self) -> Option<(Size<i32, Logical>, Size<i32, Logical>)> {
        if self.is_fullscreen() || !self.fills_its_room() {
            return None;
        }
        match self.0.underlying_surface() {
            WindowSurface::Wayland(t) => Some((t.current_state().size?, self.client_size())),
            WindowSurface::X11(x) => {
                let drawn = with_renderer_surface_state(&x.wl_surface()?, |s| s.surface_size())??;
                Some((x.geometry().size, drawn))
            }
        }
    }
}

impl WindowElement {
    pub fn whole_size(&self) -> Size<i32, Logical> {
        let seen = SpaceElement::geometry(self).size;
        self.told_and_drawn().map_or(seen, |(told, drawn)| {
            let extra = self.deco_extra();
            Size::from((told.w.max(drawn.w), told.h.max(drawn.h))) + extra
        })
    }

    pub fn undrawn_at(&self, point: Point<f64, Logical>) -> bool {
        let Some((_, drawn)) = self.told_and_drawn() else { return false };
        let frame = SpaceElement::geometry(self).loc;
        let ends = (frame + self.deco_offset() + drawn.to_point()).to_f64();
        Rectangle::new(frame, self.whole_size()).to_f64().contains(point) && (point.x >= ends.x || point.y >= ends.y)
    }
}

pub fn undrawn(window: &WindowElement, location: Point<i32, Physical>, scale: Scale<f64>, alpha: f32) -> Vec<SolidColorRenderElement> {
    let Some((told, drawn)) = window.told_and_drawn() else { return Vec::new() };
    let physical = |size: Size<i32, Logical>| size.to_physical_precise_round::<_, i32>(scale);
    let frame = location + if window.has_ssd() { Point::default() } else { SpaceElement::geometry(&window.0).loc.to_physical_precise_round(scale) };
    let content = frame + window.deco_offset().to_physical_precise_round(scale);
    let (full, has) = (content + physical(told).to_point(), content + physical(drawn).to_point());
    let ids = &window.user_data().get_or_insert(|| Undrawn(std::array::from_fn(|_| Id::new()))).0;
    let right = Rectangle::from_extremities((has.x, frame.y), (full.x.max(has.x), full.y));
    let below = Rectangle::from_extremities((frame.x, has.y), (has.x.min(full.x), full.y.max(has.y)));
    ids.iter().zip([right, below])
        .filter(|(_, area)| !area.is_empty())
        .map(|(id, area)| SolidColorRenderElement::new(id.clone(), area, CommitCounter::default(), UNDRAWN * alpha, Kind::Unspecified))
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::rig::{alone, Rig};
    use crate::state::ClientState;

    #[test]
    fn a_window_bigger_than_any_screen_is_measured_without_turning_over() {
        alone("shell::fills::tests::a_window_bigger_than_any_screen_is_measured_without_turning_over", |dir| {
            let mut rig = Rig::new(dir);
            let who = rig.join(ClientState::default());
            for (filling, own_frame) in [(false, false), (false, true), (true, false), (true, true)] {
                let window = rig.window_of_any_size(who, i32::MAX, filling, own_frame);
                let whole = window.whole_size();
                assert!(whole.w > 1280 && whole.h > 800, "{whole:?}");
                assert!(!window.undrawn_at((1000.0, 700.0).into()));
                let _ = super::undrawn(&window, (10, 10).into(), 1.75.into(), 1.0);
                let _ = crate::shell::shadow::measured(&window);
                rig.move_by_hand(0.3, 0.3);
                rig.click_by_hand();
                let at = rig.state.pointer.current_location();
                crate::shell::fixup_windows(&mut rig.state.space, at);
                rig.state.tidy_after_a_turn();
                rig.pump();
            }
        });
    }
}
