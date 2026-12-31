//! A window filling the screen, or half of it, meets the edges of the free area pixel for pixel.

#[cfg(test)]
use crate::rig::*;
use crate::rig::drawn::Shot;
use crate::shell::WindowElement;
use smithay::desktop::layer_map_for_output;
use smithay::output::{Mode as ScreenMode, Output, Scale};
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State;
use smithay::utils::Point;
use std::collections::HashMap;
use std::time::Duration;
use wayland_client::{protocol::wl_surface::WlSurface, Proxy};
use wayland_protocols::wp::viewporter::client::wp_viewport::WpViewport;
use wayland_protocols::xdg::decoration::zv1::client::zxdg_toplevel_decoration_v1::Mode;
use wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface;
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1::{Anchor, ZwlrLayerSurfaceV1};
use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{ConnectionExt as _, CreateWindowAux, EventMask, WindowClass};

const SCALES: [f64; 5] = [1.0, 1.25, 1.5, 1.75, 2.0];
pub(super) const LAPTOP: (i32, i32) = (2256, 1504);
pub(super) const MONITOR: (i32, i32) = (1920, 1080);
pub(super) const FIRST_AT: i32 = 1290;
pub(super) const BAR: i32 = 40;
const SHADOW: i32 = 10;
pub(super) const WALLPAPER: [u8; 4] = [255, 0, 255, 255];
pub(super) const WINDOW: [u8; 4] = [0, 200, 0, 255];
pub(super) const BAR_COLOUR: [u8; 4] = [200, 0, 0, 255];
const NOTHING: [u8; 3] = [11, 9, 9];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    Framed,
    Own,
    Short,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Fill {
    Maximised,
    FullScreen,
    Left,
    Right,
}

pub(super) struct Drawer {
    pub(super) who: usize,
    views: HashMap<wayland_client::backend::ObjectId, WpViewport>,
}

impl Drawer {
    pub(super) fn join(rig: &mut Rig) -> Drawer {
        Drawer { who: rig.join(ClientState::default()), views: HashMap::new() }
    }

    pub(super) fn show(&mut self, rig: &mut Rig, surface: &WlSurface, (w, h): (i32, i32), scale: f64, pixel: impl Fn(i32, i32) -> [u8; 4]) {
        let px = |v: i32| (f64::from(v) * scale).ceil() as i32;
        let bytes: Vec<u8> = (0..px(h)).flat_map(|y| (0..px(w)).map(move |x| (x, y))).flat_map(|(x, y)| pixel(x, y)).collect();
        let picture = rig.painted(self.who, px(w), px(h), Some(&bytes));
        let p = &rig.programs[self.who];
        let qh = p.queue.handle();
        let view = self.views.entry(surface.id()).or_insert_with(|| {
            p.program.viewporter.as_ref().expect("pictures can be given a size").get_viewport(surface, &qh, ())
        });
        view.set_destination(w, h);
        surface.attach(Some(&picture), 0, 0);
        surface.damage_buffer(0, 0, i32::MAX, i32::MAX);
        surface.commit();
        rig.pump();
    }

    pub(super) fn panel(&mut self, rig: &mut Rig, screen: usize, output: &Output, tall: Option<i32>, colour: [u8; 4]) -> (WlSurface, ZwlrLayerSurfaceV1) {
        let p = &rig.programs[self.who];
        let qh = p.queue.handle();
        let surface = p.program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
        let (on, name) = if tall.is_some() { (On::Top, "trindle-bar") } else { (On::Background, "wallpaper") };
        let shell = p.program.shell.as_ref().expect("the panels' global");
        let layer = shell.get_layer_surface(&surface, Some(&p.program.outputs[screen]), on, name.into(), &qh, ());
        layer.set_size(0, tall.unwrap_or(0) as u32);
        let sides = Anchor::Bottom | Anchor::Left | Anchor::Right;
        layer.set_anchor(if tall.is_some() { sides } else { sides | Anchor::Top });
        layer.set_exclusive_zone(tall.unwrap_or(-1));
        surface.commit();
        rig.pump();
        let size = {
            let map = layer_map_for_output(output);
            let layer = map.layers().last().expect("the panel placed");
            layer.layer_surface().with_pending_state(|s| s.size).expect("a size told")
        };
        self.show(rig, &surface, (size.w, size.h), output.current_scale().fractional_scale(), |_, _| colour);
        (surface, layer)
    }
}

pub(super) fn screens(rig: &mut Rig, laptop: f64, laptop_first: bool) -> (Output, Output) {
    let (first, second) = (rig.output.clone(), rig.second_screen("DP-4"));
    let sizes = if laptop_first { [(LAPTOP, laptop), (MONITOR, 1.0)] } else { [(MONITOR, 1.0), (LAPTOP, laptop)] };
    let mut x = FIRST_AT;
    for (output, (size, scale)) in [&first, &second].into_iter().zip(sizes) {
        let mode = ScreenMode { size: size.into(), refresh: 60_000 };
        output.change_current_state(Some(mode), None, Some(Scale::Fractional(scale)), Some((x, 0).into()));
        rig.state.space.map_output(output, (x, 0));
        layer_map_for_output(output).arrange();
        x += rig.state.space.output_geometry(output).expect("mapped").size.w;
    }
    rig.state.refresh_screens();
    rig.pump();
    if laptop_first { (first, second) } else { (second, first) }
}

pub(super) fn told(window: &WindowElement) -> ((i32, i32), bool) {
    use State::*;
    window.0.toplevel().expect("a toplevel").with_pending_state(|s| {
        let size = s.size.expect("a size told");
        ((size.w, size.h), [Maximized, Fullscreen, TiledLeft, TiledRight].iter().any(|t| s.states.contains(*t)))
    })
}

pub(super) fn opened(rig: &mut Rig, d: &mut Drawer, kind: Kind, output: &Output) -> (WlSurface, XdgSurface, WindowElement) {
    let p = &rig.programs[d.who];
    let qh = p.queue.handle();
    let surface = p.program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
    let xdg = p.program.wm.as_ref().expect("the windows' global").get_xdg_surface(&surface, &qh, ());
    let top = xdg.get_toplevel(&qh, ());
    let mode = if kind == Kind::Framed { Mode::ServerSide } else { Mode::ClientSide };
    p.program.decorations.as_ref().expect("title bars are offered").get_toplevel_decoration(&top, &qh, ()).set_mode(mode);
    surface.commit();
    rig.pump();
    d.show(rig, &surface, (400, 300), output.current_scale().fractional_scale(), |_, _| WINDOW);
    let window = rig.state.window_for_surface(&rig.server_side(d.who, &surface)).expect("the window");
    let at = rig.state.space.output_geometry(output).expect("mapped").loc + Point::from((60, 60));
    rig.state.space.map_element(window.clone(), at, true);
    rig.pump();
    (surface, xdg, window)
}

pub(super) fn answers(rig: &mut Rig, d: &mut Drawer, kind: Kind, surface: &WlSurface, xdg: &XdgSurface, window: &WindowElement, scale: f64) {
    let ((w, h), meets) = told(window);
    let off = if kind == Kind::Short { 1 } else { 0 };
    let room = if kind == Kind::Own && !meets { SHADOW } else { 0 };
    if kind == Kind::Own {
        xdg.set_window_geometry(room, room, w, h);
    }
    let edge = (f64::from(room) * scale).round() as i32;
    let (pw, ph) = ((f64::from(w + 2 * room) * scale).ceil() as i32, (f64::from(h + 2 * room) * scale).ceil() as i32);
    d.show(rig, surface, (w + 2 * room - off, h + 2 * room - off), scale, move |x, y| {
        let inside = x >= edge && y >= edge && x < pw - edge && y < ph - edge;
        if inside { WINDOW } else { [0; 4] }
    });
}

fn filled(rig: &mut Rig, window: &WindowElement, how: Fill) {
    match how {
        Fill::Maximised => rig.state.maximize(window),
        Fill::FullScreen => rig.state.toggle_fullscreen(window),
        Fill::Left | Fill::Right => rig.state.snap(window, how == Fill::Left),
    }
    rig.pump();
}

fn bare([b, g, r]: [u8; 3]) -> bool {
    (i32::from(b) > i32::from(g) + 25 && i32::from(r) > i32::from(g) + 25) || [b, g, r] == NOTHING
}

pub(super) fn to_cover(rig: &Rig, output: &Output, how: Fill, bar: bool) -> [i32; 4] {
    let scale = output.current_scale().fractional_scale();
    let mode = output.current_mode().expect("a mode").size;
    let wide = rig.state.space.output_geometry(output).expect("mapped").size.w;
    let tall = rig.state.space.output_geometry(output).expect("mapped").size.h;
    let half = (f64::from(wide / 2) * scale).round() as i32;
    let foot = if bar && how != Fill::FullScreen { (f64::from(tall - BAR) * scale).round() as i32 } else { mode.h };
    match how {
        Fill::Left => [0, 0, half - 1, foot],
        Fill::Right => [half + 1, 0, mode.w, foot],
        _ => [0, 0, mode.w, foot],
    }
}

pub(super) fn strips(shot: &Shot, [x0, y0, x1, y1]: [i32; 4]) -> [usize; 4] {
    const DEEP: i32 = 3;
    let count = |xs: std::ops::Range<i32>, ys: std::ops::Range<i32>| ys.flat_map(|y| xs.clone().map(move |x| (x, y))).filter(|&(x, y)| bare(shot.at(x, y))).count();
    [count(x0..x0 + DEEP, y0..y1), count(x0..x1, y0..y0 + DEEP), count(x1 - DEEP..x1, y0..y1), count(x0..x1, y1 - DEEP..y1)]
}

pub(super) fn astray(rig: &Rig, other: &Output, shot: &Shot, foot: i32) -> [usize; 2] {
    let green = |[b, g, r]: [u8; 3]| g > 100 && b < 60 && r < 60;
    let count = |of: &Shot, from: i32, wrong: &dyn Fn([u8; 3]) -> bool| (from..of.h).flat_map(|y| (0..of.w).map(move |x| (x, y))).filter(|&(x, y)| wrong(of.at(x, y))).count();
    [count(&rig.shot(other), 0, &green), count(shot, foot, &|p| p != BAR_COLOUR[..3])]
}

fn every_window_is_flush(dir: &std::path::Path, scale: f64) {
    crate::animate::disable();
    let mut wrong = Vec::new();
    for (laptop_first, bar) in [(false, true), (true, false)] {
        let mut rig = Rig::new(dir);
        let (laptop, monitor) = screens(&mut rig, scale, laptop_first);
        let mut d = Drawer::join(&mut rig);
        for (output, other) in [(&laptop, &monitor), (&monitor, &laptop)] {
            let number = usize::from(*output != rig.output);
            d.panel(&mut rig, number, output, None, WALLPAPER);
            if bar {
                d.panel(&mut rig, number, output, Some(BAR), BAR_COLOUR);
            }
            let own = output.current_scale().fractional_scale();
            for kind in [Kind::Framed, Kind::Own, Kind::Short] {
                for how in [Fill::Maximised, Fill::FullScreen, Fill::Left, Fill::Right] {
                    let (surface, xdg, window) = opened(&mut rig, &mut d, kind, output);
                    filled(&mut rig, &window, how);
                    answers(&mut rig, &mut d, kind, &surface, &xdg, &window, own);
                    let shot = rig.shot(output);
                    let area = to_cover(&rig, output, how, bar);
                    let what = format!("{kind:?} {how:?} at {own}, {} first, bar {bar}", if laptop_first { "laptop" } else { "monitor" });
                    let seen = strips(&shot, area);
                    if seen != [0; 4] {
                        wrong.push(format!("{what}: wallpaper at left, top, right, bottom {seen:?}"));
                    }
                    let foot = if bar && how != Fill::FullScreen { area[3] } else { shot.h };
                    let stray = astray(&rig, other, &shot, foot);
                    if stray != [0; 2] {
                        wrong.push(format!("{what}: pixels on the other screen, and of the bar's strip not the bar {stray:?}"));
                    }
                    surface.attach(None, 0, 0);
                    surface.commit();
                    rig.pump();
                    rig.state.space.unmap_elem(&window);
                    rig.state.leave_fullscreen_slots(&window, None);
                }
            }
        }
        rig.crash(d.who);
    }
    assert!(wrong.is_empty(), "{} of the windows do not meet their edges:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_window_meets_its_edges_at_scale_1() {
    alone("rig::tests::flush::every_window_meets_its_edges_at_scale_1", |dir| every_window_is_flush(dir, SCALES[0]));
}

#[test]
fn every_window_meets_its_edges_at_scale_1_25() {
    alone("rig::tests::flush::every_window_meets_its_edges_at_scale_1_25", |dir| every_window_is_flush(dir, SCALES[1]));
}

#[test]
fn every_window_meets_its_edges_at_scale_1_5() {
    alone("rig::tests::flush::every_window_meets_its_edges_at_scale_1_5", |dir| every_window_is_flush(dir, SCALES[2]));
}

#[test]
fn every_window_meets_its_edges_at_scale_1_75() {
    alone("rig::tests::flush::every_window_meets_its_edges_at_scale_1_75", |dir| every_window_is_flush(dir, SCALES[3]));
}

#[test]
fn every_window_meets_its_edges_at_scale_2() {
    alone("rig::tests::flush::every_window_meets_its_edges_at_scale_2", |dir| every_window_is_flush(dir, SCALES[4]));
}

#[test]
fn a_filling_window_is_pixel_sharp_at_every_scale() {
    alone("rig::tests::flush::a_filling_window_is_pixel_sharp_at_every_scale", |dir| {
        crate::animate::disable();
        let pattern = |x: i32, y: i32| [(x * 37 % 251) as u8, (y * 53 % 241) as u8, ((x + y) * 29 % 239) as u8, 255];
        for scale in SCALES {
            let mut rig = Rig::new(dir);
            let (laptop, _) = screens(&mut rig, scale, false);
            let mut d = Drawer::join(&mut rig);
            d.panel(&mut rig, 1, &laptop, Some(BAR), BAR_COLOUR);
            for how in [Fill::Maximised, Fill::Left] {
                let (surface, _, window) = opened(&mut rig, &mut d, Kind::Framed, &laptop);
                filled(&mut rig, &window, how);
                let (size, _) = told(&window);
                d.show(&mut rig, &surface, size, scale, pattern);
                let shot = rig.shot(&laptop);
                let head = (f64::from(window.deco_offset().y) * scale).round() as i32;
                let [x0, _, x1, y1] = to_cover(&rig, &laptop, how, true);
                let off = (head..y1).flat_map(|y| (x0..x1).map(move |x| (x, y)))
                    .filter(|&(x, y)| shot.at(x, y) != pattern(x, y - head)[..3]).count();
                assert_eq!(off, 0, "{how:?} at {scale}: pixels not as the program drew them");
                rig.state.space.unmap_elem(&window);
            }
            rig.crash(d.who);
        }
    });
}

#[test]
fn a_click_on_the_last_pixel_lands_on_the_window() {
    alone("rig::tests::flush::a_click_on_the_last_pixel_lands_on_the_window", |dir| {
        crate::animate::disable();
        for scale in SCALES {
            let mut rig = Rig::new(dir);
            let (laptop, _) = screens(&mut rig, scale, false);
            let mut d = Drawer::join(&mut rig);
            let (surface, xdg, window) = opened(&mut rig, &mut d, Kind::Framed, &laptop);
            filled(&mut rig, &window, Fill::Maximised);
            answers(&mut rig, &mut d, Kind::Framed, &surface, &xdg, &window, scale);
            let corner = rig.state.space.output_geometry(&laptop).expect("mapped").loc.to_f64();
            let last = corner + Point::from(((f64::from(LAPTOP.0) - 0.5) / scale, (f64::from(LAPTOP.1) - 0.5) / scale));
            let under = rig.state.surface_under(last).map(|(target, _)| target);
            assert!(matches!(&under, Some(crate::focus::PointerFocusTarget::WlSurface(s)) if *s == rig.server_side(d.who, &surface)),
                    "at {scale} the last pixel {last:?} is not the window's: {under:?}");
            rig.crash(d.who);
        }
    });
}

#[test]
fn a_full_screen_window_takes_no_click_on_the_next_screen() {
    alone("rig::tests::flush::a_full_screen_window_takes_no_click_on_the_next_screen", |dir| {
        crate::animate::disable();
        let mut rig = Rig::new(dir);
        let (laptop, monitor) = screens(&mut rig, 1.75, false);
        let mut d = Drawer::join(&mut rig);
        let (surface, xdg, window) = opened(&mut rig, &mut d, Kind::Own, &monitor);
        filled(&mut rig, &window, Fill::FullScreen);
        answers(&mut rig, &mut d, Kind::Own, &surface, &xdg, &window, 1.0);
        let next = rig.state.space.output_geometry(&laptop).expect("mapped").loc.to_f64() + Point::from((20.0, 200.0));
        assert!(rig.state.surface_under(next).is_none(), "a click on the next screen lands on the full-screen window");
    });
}

#[test]
fn a_chosen_gap_is_kept_exactly() {
    alone("rig::tests::flush::a_chosen_gap_is_kept_exactly", |dir| {
        crate::animate::disable();
        const GAP: i32 = 8;
        for scale in SCALES {
            let mut rig = Rig::new(dir);
            rig.state.config.gap = GAP;
            let (laptop, _) = screens(&mut rig, scale, false);
            let mut d = Drawer::join(&mut rig);
            d.panel(&mut rig, 1, &laptop, None, WALLPAPER);
            for how in [Fill::Maximised, Fill::Left] {
                let (surface, xdg, window) = opened(&mut rig, &mut d, Kind::Own, &laptop);
                filled(&mut rig, &window, how);
                answers(&mut rig, &mut d, Kind::Own, &surface, &xdg, &window, scale);
                let shot = rig.shot(&laptop);
                let want = (f64::from(GAP) * scale).round() as i32;
                let middle = shot.h / 2;
                let across = (0..shot.w).take_while(|&x| bare(shot.at(x, middle))).count() as i32;
                let down = (0..shot.h).take_while(|&y| bare(shot.at(shot.w / 4, y))).count() as i32;
                assert_eq!((across, down), (want, want), "{how:?} at {scale}: the gap at the left and the top");
                rig.state.space.unmap_elem(&window);
            }
            rig.crash(d.who);
        }
    });
}

#[test]
fn a_half_screen_window_gets_its_line_and_size_back() {
    alone("rig::tests::flush::a_half_screen_window_gets_its_line_and_size_back", |dir| {
        crate::animate::disable();
        let mut rig = Rig::new(dir);
        let (laptop, _) = screens(&mut rig, 1.75, false);
        let mut d = Drawer::join(&mut rig);
        let (surface, xdg, window) = opened(&mut rig, &mut d, Kind::Framed, &laptop);
        let (border, frame) = (window.border(), rig.state.space.element_geometry(&window));
        assert!(border > 0, "no line to start with");
        filled(&mut rig, &window, Fill::Left);
        answers(&mut rig, &mut d, Kind::Framed, &surface, &xdg, &window, 1.75);
        assert_eq!(window.border(), 0, "a half-screen window kept its line, which lets the wallpaper through at the screen's edge");
        rig.state.unmaximize(&window);
        rig.pump();
        answers(&mut rig, &mut d, Kind::Framed, &surface, &xdg, &window, 1.75);
        assert!(!told(&window).1, "put back, it is still told it meets an edge");
        assert_eq!((window.border(), rig.state.space.element_geometry(&window)), (border, frame), "put back, not its old line and place");
    });
}

const XWAYLAND_CEILING: Duration = Duration::from_secs(20);

#[test]
fn an_older_window_meets_its_edges_at_every_scale() {
    alone("rig::tests::flush::an_older_window_meets_its_edges_at_every_scale", |dir| {
        crate::animate::disable();
        let mut rig = Rig::new(dir);
        let (laptop, _) = screens(&mut rig, 1.75, false);
        let mut d = Drawer::join(&mut rig);
        let display = crate::games::older::start(&mut rig, dir);
        let (conn, screen) = x11rb::connect(Some(&format!(":{display}"))).unwrap();
        let root = conn.setup().roots[screen].root;
        let id = conn.generate_id().unwrap();
        conn.create_window(
            x11rb::COPY_DEPTH_FROM_PARENT, id, root, 0, 0, 640, 480, 0, WindowClass::INPUT_OUTPUT, 0,
            &CreateWindowAux::new().background_pixel(0x0000_c800).event_mask(EventMask::STRUCTURE_NOTIFY),
        )
        .unwrap();
        conn.map_window(id).unwrap();
        conn.flush().unwrap();
        let older = |r: &Rig| r.state.space.elements().find(|w| w.0.x11_surface().is_some_and(|x| x.window_id() == id)).cloned();
        assert!(crate::games::until_drawn(&mut rig, Duration::from_secs(10), |r| older(r).is_some()), "it never opened");
        let window = older(&rig).unwrap();
        for scale in SCALES {
            let (mode, x) = (laptop.current_mode(), FIRST_AT + MONITOR.0);
            laptop.change_current_state(mode, None, Some(Scale::Fractional(scale)), None);
            rig.state.space.map_output(&laptop, (x, 0));
            layer_map_for_output(&laptop).arrange();
            rig.state.refresh_screens();
            d.panel(&mut rig, 1, &laptop, None, WALLPAPER);
            for how in [Fill::Maximised, Fill::FullScreen, Fill::Left, Fill::Right] {
                rig.state.space.map_element(window.clone(), (x + 60, 60), true);
                filled(&mut rig, &window, how);
                let area = to_cover(&rig, &laptop, how, false);
                let drawn = |r: &Rig| strips(&r.shot(&laptop), area) == [0; 4];
                let flush = crate::games::until_drawn(&mut rig, XWAYLAND_CEILING, |r| drawn(r));
                assert!(flush, "{how:?} at {scale}: wallpaper at left, top, right, bottom {:?}", strips(&rig.shot(&laptop), area));
                if how == Fill::FullScreen {
                    rig.state.toggle_fullscreen(&window);
                } else {
                    rig.state.unmaximize(&window);
                }
                let ordinary = |_: &mut Rig| conn.get_geometry(id).ok().and_then(|c| c.reply().ok()).is_some_and(|g| (g.width, g.height) == (640, 480));
                assert!(crate::games::until_drawn(&mut rig, XWAYLAND_CEILING, ordinary), "{how:?} at {scale}: never back at its own size");
            }
        }
    });
}
