// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! Where windows go: first placement, dialogs over their owners, and fitting them to the screens.

use super::{FullscreenSurface, WindowElement};

use smithay::{
    desktop::{layer_map_for_output, space::SpaceElement, Space},
    output::Output,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point, Rectangle, Size},
};

use crate::state::{Compose, Backend};

struct Placed;

fn parent_of(space: &Space<WindowElement>, window: &WindowElement) -> Option<WindowElement> {
    if let Some(toplevel) = window.0.toplevel() {
        let parent = toplevel.parent()?;
        return space.elements().find(|w| w.wl_surface().as_deref() == Some(&parent)).cloned();
    }
    if let Some(x11) = window.0.x11_surface() {
        let parent = x11.is_transient_for()?;
        let windows = space.elements().filter_map(|w| w.0.x11_surface().map(|p| (p.xwm_id(), p.window_id(), w)));
        return crate::xrooms::x11_window(windows, x11.xwm_id(), parent).cloned();
    }
    None
}

pub fn place_keeping_order(space: &mut Space<WindowElement>, window: WindowElement, loc: Point<i32, Logical>) {
    let order: Vec<WindowElement> = space.elements().cloned().collect();
    space.map_element(window, loc, false);
    for w in &order {
        space.raise_element(w, false);
    }
}

pub fn dialogs_of(space: &Space<WindowElement>, window: &WindowElement) -> Vec<WindowElement> {
    let mut found: Vec<WindowElement> = Vec::new();
    let mut owners = vec![window.clone()];
    while let Some(owner) = owners.pop() {
        for w in space.elements() {
            if parent_of(space, w).as_ref() == Some(&owner) && w != window && !found.contains(w) {
                found.push(w.clone());
                owners.push(w.clone());
            }
        }
    }
    found
}

pub(super) fn room_inside(area: Size<i32, Logical>, extra: Size<i32, Logical>) -> Size<i32, Logical> {
    ((area.w - extra.w).max(1), (area.h - extra.h).max(1)).into()
}

pub(super) fn place_new_window(
    space: &mut Space<WindowElement>,
    pointer_location: Point<f64, Logical>,
    window: &WindowElement,
    activate: bool,
) -> Rectangle<i32, Logical> {
    let parent = parent_of(space, window)
        .and_then(|p| Some(Rectangle::new(space.element_location(&p)?, p.geometry().size)));
    let anchor = parent.map_or(pointer_location, |r| {
        let mid = r.loc + r.size.downscale(2).to_point();
        Point::from((f64::from(mid.x), f64::from(mid.y)))
    });
    let area = free_area_under(space, anchor);

    if let Some(toplevel) = window.0.toplevel() {
        let room = room_inside(area.size, window.deco_extra());
        toplevel.with_pending_state(|state| {
            state.bounds = Some(room);
        });
    }

    let size = window.geometry().size;
    let mut loc = centred_in(area, size);
    let far = area.loc + area.size - size.to_point();
    loc.x = loc.x.min(far.x).max(area.loc.x);
    loc.y = loc.y.min(far.y).max(area.loc.y);

    if activate {
        space.map_element(window.clone(), loc, true);
    } else {
        place_keeping_order(space, window.clone(), loc);
    }
    area
}

fn free_area_under(space: &Space<WindowElement>, pointer_location: Point<f64, Logical>) -> Rectangle<i32, Logical> {
    let output = space
        .output_under(pointer_location)
        .next()
        .or_else(|| space.outputs().next())
        .cloned();
    output
        .and_then(|o| {
            let geo = space.output_geometry(&o)?;
            let map = layer_map_for_output(&o);
            let zone = map.non_exclusive_zone();
            Some(Rectangle::new(geo.loc + zone.loc, zone.size))
        })
        .unwrap_or_else(|| Rectangle::from_size((800, 800).into()))
}

fn centred_in(over: Rectangle<i32, Logical>, size: Size<i32, Logical>) -> Point<i32, Logical> {
    over.loc + (over.size.to_point() - size.to_point()).downscale(2)
}

pub struct Serial(pub String);

fn identity_of(output: &Output) -> String {
    let p = output.physical_properties();
    let serial = output.user_data().get::<Serial>().map_or("", |s| s.0.as_str());
    crate::main_screen::identity(&p.make, &p.model, serial)
}

impl<BackendData: Backend> Compose<BackendData> {
    pub(crate) fn main_output(&self) -> Option<Output> {
        let outputs: Vec<Output> = self.space.outputs().cloned().collect();
        let ids: Vec<String> = outputs.iter().map(identity_of).collect();
        let pointer = self.pointer.current_location();
        let under = self.space.output_under(pointer).next().and_then(|o| outputs.iter().position(|x| x == o));
        crate::main_screen::pick(&self.config.main_screen, &ids, under).map(|i| outputs[i].clone())
    }

    pub(super) fn new_window_anchor(&self) -> Point<f64, Logical> {
        let pointer = self.pointer.current_location();
        self.main_output()
            .and_then(|o| self.space.output_geometry(&o))
            .map_or(pointer, |g| Point::from((f64::from(g.loc.x + g.size.w / 2), f64::from(g.loc.y + g.size.h / 2))))
    }

    pub fn tell_main_screen(&mut self) {
        let main = self.main_output().map(|o| o.name());
        if self.main_told.as_ref() != Some(&main) {
            crate::main_screen::tell(main.as_deref());
            self.main_told = Some(main);
        }
    }

    pub(super) fn place_when_ready(&mut self, window: &WindowElement) {
        if window.user_data().get::<Placed>().is_some() || window.0.geometry().is_empty() {
            return;
        }
        window.user_data().insert_if_missing(|| Placed);
        if !window.is_maximized() && !window.is_fullscreen() {
            let anchor = self.new_window_anchor();
            let area = place_new_window(&mut self.space, anchor, window, true);
            let gap = self.config.gap;
            let room = room_inside((area.size.w - 2 * gap, area.size.h - 2 * gap).into(), window.deco_extra());
            let have = window.client_size();
            if have.w > room.w || have.h > room.h {
                if let Some(toplevel) = window.0.toplevel() {
                    toplevel.with_pending_state(|state| state.size = Some((have.w.min(room.w), have.h.min(room.h)).into()));
                    toplevel.send_pending_configure();
                }
                self.space.map_element(window.clone(), area.loc + Point::from((gap, gap)), true);
            }
        }
        if window.wl_surface().is_some_and(|s| crate::trusted::window_kept_for_the_person(&s)) {
            self.leave_full_screen_for_a_question();
            self.drop_window_grabs();
            if let Some(keyboard) = self.seat.get_keyboard() {
                if keyboard.is_grabbed() {
                    keyboard.unset_grab(self);
                }
            }
        }
        if self.follows_unchosen(window) {
            crate::panel::not_chosen_yet(window);
        }
        if self.question_window_has_keys(window) || self.started_unasked(window) {
            if self.started_unasked(window) {
                crate::panel::not_chosen_yet(window);
            }
            self.open_behind(window);
            self.ask_attention_of(window);
        } else if self.started_forward(window) {
            self.forward_without_keys(window);
        } else if !self.opens_behind(window) {
            self.focus_window(window);
        }
    }

    fn follows_unchosen(&self, window: &WindowElement) -> bool {
        let part = |w: &WindowElement| {
            let client = w.wl_surface().and_then(|s| self.display_handle.get_client(smithay::reexports::wayland_server::Resource::id(&*s)).ok());
            client.is_some_and(|c| crate::trusted::desktops_own(&c))
        };
        let away = self.minimized.iter().chain(&self.hidden).map(|(w, _)| w);
        let mut others = self.space.elements().chain(away).filter(|w| *w != window && w.app_id() == window.app_id() && part(w)).peekable();
        part(window) && others.peek().is_some() && others.all(|w| !crate::panel::chosen(w))
    }

    pub(crate) fn leave_full_screen_for_a_question(&mut self) {
        let filling: Vec<WlSurface> = self
            .space
            .outputs()
            .filter_map(|o| o.user_data().get::<FullscreenSurface>().and_then(|f| f.get()))
            .filter_map(|w| w.wl_surface().map(|s| s.into_owned()))
            .collect();
        for surface in filling {
            self.fullscreen_window(&surface, false);
        }
        for output in self.space.outputs() {
            if let Some(f) = output.user_data().get::<FullscreenSurface>() {
                f.clear();
            }
        }
    }
}

pub fn fixup_positions(space: &mut Space<WindowElement>, pointer_location: Point<f64, Logical>) {
    let mut offset = Point::<i32, Logical>::from((0, 0));
    for output in space.outputs().cloned().collect::<Vec<_>>().into_iter() {
        let size = space
            .output_geometry(&output)
            .map(|geo| geo.size)
            .unwrap_or_else(|| Size::from((0, 0)));
        space.map_output(&output, offset);
        output.change_current_state(None, None, None, Some(offset));
        layer_map_for_output(&output).arrange();
        offset.x += size.w;
    }
    fixup_windows(space, pointer_location);
}

pub fn tell_x11_places(space: &Space<WindowElement>) {
    for window in space.elements() {
        let Some(x11) = window.0.x11_surface() else { continue };
        if x11.is_override_redirect() || window.is_fullscreen() {
            continue;
        }
        let Some(loc) = space.element_location(window) else { continue };
        let (want, have) = (loc + window.deco_offset(), x11.geometry());
        if have.loc != want {
            let _ = x11.configure(Rectangle::new(want, have.size));
        }
    }
}

pub fn fixup_windows(space: &mut Space<WindowElement>, pointer_location: Point<f64, Logical>) {
    let mut orphaned_windows = Vec::new();
    let outputs = space
        .outputs()
        .flat_map(|o| {
            let geo = space.output_geometry(o)?;
            let map = layer_map_for_output(o);
            let zone = map.non_exclusive_zone();
            Some(Rectangle::new(geo.loc + zone.loc, zone.size))
        })
        .collect::<Vec<_>>();
    for window in space.elements() {
        let window_location = match space.element_location(window) {
            Some(loc) => loc,
            None => continue,
        };
        let geo_loc = window.bbox().loc + window_location;

        if !outputs.iter().any(|o_geo| o_geo.contains(geo_loc)) {
            orphaned_windows.push(window.clone());
        }
    }
    for window in orphaned_windows.into_iter() {
        place_new_window(space, pointer_location, &window, false);
    }

    let mut moves = Vec::new();
    for window in space.elements() {
        let Some(at) = space.element_location(window) else { continue };
        let size = window.geometry().size;
        let Some(zone) = outputs.iter().find(|z| z.contains(at)) else { continue };
        let far = zone.loc + zone.size - size.to_point();
        let (right, bottom) = (far.x.max(zone.loc.x), far.y.max(zone.loc.y));
        let to = Point::from((at.x.min(right), at.y.min(bottom)));
        if to != at {
            moves.push((window.clone(), to));
        }
    }
    for (window, to) in moves {
        place_keeping_order(space, window, to);
    }
}

#[cfg(test)]
mod order_tests {
    #[test]
    fn nothing_but_the_helper_maps_a_shown_window_without_choosing_to_raise_it() {
        let mut found = Vec::new();
        let mut dirs = vec![std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/compose")];
        while let Some(dir) = dirs.pop() {
            for e in std::fs::read_dir(&dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    dirs.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    let text = std::fs::read_to_string(&p).unwrap();
                    let code = text.split("#[cfg(test)]").next().unwrap();
                    for (n, l) in code.lines().enumerate() {
                        if l.contains(".map_element(") && l.trim_end().ends_with("false);") {
                            found.push(format!("{}:{}", p.display(), n + 1));
                        }
                    }
                }
            }
        }
        found.sort();
        let helper = found.iter().filter(|f| f.contains("/shell/placement.rs:")).count();
        assert_eq!(helper, 1, "the helper is the only such call in placement.rs: {found:?}");
        const FIRST_SHOWN: [&str; 3] = ["/compose/wm.rs:", "/compose/panel.rs:", "/shell/x11.rs:"];
        let others: Vec<_> = found
            .iter()
            .filter(|f| !f.contains("/shell/placement.rs:") && !FIRST_SHOWN.iter().any(|a| f.contains(a)))
            .collect();
        assert!(others.is_empty(), "moves that raise a window by accident: {others:?}");
        for a in FIRST_SHOWN {
            assert_eq!(found.iter().filter(|f| f.contains(a)).count(), 1, "one first showing in {a}: {found:?}");
        }
    }
}

#[cfg(test)]
mod arrangement_tests {
    use super::*;
    use smithay::output::{Mode, Output, PhysicalProperties, Subpixel};

    fn screen(name: &str) -> Output {
        let o = Output::new(name.into(), PhysicalProperties { size: (300, 200).into(), subpixel: Subpixel::Unknown, make: "t".into(), model: "t".into() });
        o.change_current_state(Some(Mode { size: (800, 600).into(), refresh: 60_000 }), None, None, Some((0, 0).into()));
        o
    }

    #[test]
    fn two_screens_set_on_top_of_each_other_stay_so() {
        let mut space = Space::<WindowElement>::default();
        let (a, b) = (screen("a"), screen("b"));
        space.map_output(&a, (0, 0));
        space.map_output(&b, (0, 0));
        fixup_windows(&mut space, Point::from((0.0, 0.0)));
        assert_eq!(space.output_geometry(&b).unwrap().loc, Point::from((0, 0)));
        fixup_positions(&mut space, Point::from((0.0, 0.0)));
        assert_eq!(space.output_geometry(&b).unwrap().loc, Point::from((800, 0)), "a row is what a plugged-in change gets");
    }

    #[test]
    fn screens_laid_in_a_row_are_told_where_they_are() {
        let mut space = Space::<WindowElement>::default();
        let (a, b) = (screen("a"), screen("b"));
        a.change_current_state(None, None, None, Some((1290, 0).into()));
        b.change_current_state(None, None, None, Some((3210, 0).into()));
        space.map_output(&a, (1290, 0));
        space.map_output(&b, (3210, 0));
        fixup_positions(&mut space, Point::from((0.0, 0.0)));
        for o in [&a, &b] {
            assert_eq!(Some(o.current_location()), space.output_geometry(o).map(|g| g.loc), "{} is not where programs are told it is", o.name());
        }
    }
}
