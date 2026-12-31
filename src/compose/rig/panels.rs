// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! Windows and panels the rig's programs open, and what becomes of them.

use std::io::Write;
use std::os::fd::{AsFd, FromRawFd, OwnedFd};

use smithay::output::{Mode, Output, PhysicalProperties, Subpixel};
use wayland_client::protocol::{wl_buffer, wl_shm, wl_surface};
use wayland_protocols::xdg::shell::client::xdg_toplevel;
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_shell_v1::Layer as On;
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1::{self, KeyboardInteractivity};

use crate::state::{Compose, ClientState};
use crate::virtual_input::Maker;

use super::*;

impl Rig {
    pub(super) fn picture(&self, who: usize, w: i32, h: i32) -> wl_buffer::WlBuffer {
        self.painted(who, w, h, None)
    }

    pub(super) fn painted(&self, who: usize, w: i32, h: i32, pixels: Option<&[u8]>) -> wl_buffer::WlBuffer {
        let p = &self.programs[who];
        let qh = p.queue.handle();
        let size = w * h * 4;
        // SAFETY: memfd_create is handed a name that ends in NUL and gives
        // back a new file that belongs to nothing else, or -1.
        let fd = unsafe { libc::memfd_create(c"trindle-rig".as_ptr(), libc::MFD_CLOEXEC) };
        assert!(fd >= 0);
        // SAFETY: the number was just made by memfd_create and is owned here alone.
        let file = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(fd) });
        file.set_len(size as u64).unwrap();
        if let Some(pixels) = pixels {
            (&file).write_all(pixels).unwrap();
        }
        let pool = p.program.shm.as_ref().expect("shared memory").create_pool(file.as_fd(), size, &qh, ());
        pool.create_buffer(0, w, h, w * 4, wl_shm::Format::Argb8888, &qh, ())
    }

    pub fn panel(&mut self, who: usize, name: &str) -> wl_surface::WlSurface {
        let p = &self.programs[who];
        let qh = p.queue.handle();
        let surface = p.program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
        let made = p.program.shell.as_ref().expect("the panels' global").get_layer_surface(&surface, None, On::Overlay, name.into(), &qh, ());
        made.set_size(200, 40);
        made.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        surface.commit();
        self.pump();
        self.show(who, &surface, 200, 40);
        surface
    }

    pub fn panel_sized(&mut self, who: usize, name: &str, on: On, w: i32, h: i32, keys: KeyboardInteractivity) -> wl_surface::WlSurface {
        let surface = self.panel_undrawn(who, name, on, w, h, keys);
        self.show(who, &surface, w, h);
        surface
    }

    pub fn panel_undrawn(&mut self, who: usize, name: &str, on: On, w: i32, h: i32, keys: KeyboardInteractivity) -> wl_surface::WlSurface {
        let p = &self.programs[who];
        let qh = p.queue.handle();
        let surface = p.program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
        let made = p.program.shell.as_ref().expect("the panels' global").get_layer_surface(&surface, None, on, name.into(), &qh, ());
        made.set_size(w as u32, h as u32);
        made.set_keyboard_interactivity(keys);
        surface.commit();
        self.pump();
        surface
    }

    pub fn screen_size(&self) -> (i32, i32) {
        let size = self.state.space.output_geometry(&self.output).unwrap().size;
        (size.w, size.h)
    }

    pub fn panel_that_lets_go(&mut self, who: usize, name: &str, on: On, between: impl FnOnce(&mut Rig)) -> wl_surface::WlSurface {
        let (w, h) = (200, 40);
        let p = &self.programs[who];
        let qh = p.queue.handle();
        let surface = p.program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
        let made = p.program.shell.as_ref().expect("the panels' global").get_layer_surface(&surface, None, on, name.into(), &qh, ());
        made.set_size(w as u32, h as u32);
        made.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        surface.commit();
        self.pump();
        self.show(who, &surface, w, h);
        between(self);
        made.set_keyboard_interactivity(KeyboardInteractivity::None);
        surface.commit();
        self.pump();
        surface
    }

    pub fn keyboard_panel(&mut self, who: usize, tall: i32) -> wl_surface::WlSurface {
        self.keyboard_panel_on(who, tall, On::Top)
    }

    pub fn keyboard_panel_on(&mut self, who: usize, tall: i32, on: On) -> wl_surface::WlSurface {
        use zwlr_layer_surface_v1::Anchor;
        let p = &self.programs[who];
        let qh = p.queue.handle();
        let surface = p.program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
        let made = p.program.shell.as_ref().expect("the panels' global").get_layer_surface(&surface, None, on, "trindle-keyboard".into(), &qh, ());
        made.set_size(0, tall as u32);
        made.set_anchor(Anchor::Bottom | Anchor::Left | Anchor::Right);
        made.set_exclusive_zone(tall);
        surface.commit();
        self.pump();
        let wide = self.state.space.output_geometry(&self.output).unwrap().size.w;
        self.show(who, &surface, wide, tall);
        surface
    }

    pub fn closed(&self, who: usize) -> usize {
        self.programs[who].program.closed
    }

    pub fn clicked(&self, who: usize) -> &[u32] {
        &self.programs[who].program.clicked
    }

    pub fn scrolled(&self, who: usize) -> (&[wayland_client::protocol::wl_pointer::Axis], usize) {
        let p = &self.programs[who].program;
        (&p.scrolled, p.scroll_stops)
    }

    pub fn crash(&mut self, who: usize) {
        let client = self.programs[who].client.clone();
        self.state.display_handle.backend_handle().kill_client(client.id(), smithay::reexports::wayland_server::backend::DisconnectReason::ConnectionClosed);
        self.pump();
    }

    pub fn show(&mut self, who: usize, surface: &wl_surface::WlSurface, w: i32, h: i32) {
        let picture = self.picture(who, w, h);
        surface.attach(Some(&picture), 0, 0);
        surface.commit();
        self.pump();
    }

    pub fn ask_frame(&mut self, who: usize, surface: &wl_surface::WlSurface) {
        let qh = self.programs[who].queue.handle();
        surface.frame(&qh, ());
        surface.commit();
    }

    pub fn frames_done(&self, who: usize) -> usize {
        self.programs[who].program.frames_done
    }

    pub fn put_away(&mut self, surface: &wl_surface::WlSurface) {
        surface.attach(None, 0, 0);
        surface.commit();
        self.pump();
    }

    pub fn window_passed(&mut self, who: usize, id: &str, token: &str) -> wl_surface::WlSurface {
        let p = &self.programs[who];
        let qh = p.queue.handle();
        let surface = p.program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
        let xdg = p.program.wm.as_ref().expect("the windows' global").get_xdg_surface(&surface, &qh, ());
        xdg.get_toplevel(&qh, ()).set_app_id(id.into());
        surface.commit();
        p.program.activation.as_ref().expect("the activation global").activate(token.into(), &surface);
        self.pump();
        self.show(who, &surface, 300, 200);
        surface
    }

    pub fn window_called(&mut self, who: usize, id: &str) -> wl_surface::WlSurface {
        let p = &self.programs[who];
        let qh = p.queue.handle();
        let surface = p.program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
        let xdg = p.program.wm.as_ref().expect("the windows' global").get_xdg_surface(&surface, &qh, ());
        let top = xdg.get_toplevel(&qh, ());
        top.set_app_id(id.into());
        surface.commit();
        self.pump();
        self.show(who, &surface, 300, 200);
        surface
    }

    pub fn boxed(&mut self) -> usize {
        let outside = self.join(ClientState::default());
        let context = smithay::wayland::security_context::SecurityContext {
            sandbox_engine: Some(crate::sandbox::BOXED.into()),
            app_id: Some("org.example.boxed".into()),
            instance_id: None,
            creator_client_id: self.programs[outside].id.clone(),
        };
        self.join(ClientState { security_context: Some(context), ..ClientState::default() })
    }

    pub fn offered(&self, who: usize) -> bool {
        self.programs[who].program.named.is_some()
    }

    pub fn named_first(&mut self, who: usize) -> Vec<bool> {
        std::mem::take(&mut self.programs[who].program.named_first)
    }

    pub fn ask_clicking_helper(&mut self, who: usize, serial: u32, on: bool) -> Option<u32> {
        self.programs[who].program.clicking_helper = None;
        self.programs[who].program.named.as_ref().expect("the own press global").switch_clicking_helper(serial, u32::from(on));
        self.pump();
        self.programs[who].program.clicking_helper
    }

    pub fn drop_clicking_wait(&mut self, who: usize) {
        self.programs[who].program.named.as_ref().expect("the own press global").drop_clicking_wait();
        self.pump();
    }

    pub fn ask_steering(&mut self, who: usize, serial: u32, id: &str, control: u32, capture: u32) -> Option<(u32, u32)> {
        self.programs[who].program.steering = None;
        self.programs[who].program.named.as_ref().expect("the own press global").allow_steering(serial, id.into(), control, capture);
        self.pump();
        self.programs[who].program.steering
    }

    pub fn hear(&mut self, who: usize, part: &str) {
        self.programs[who].program.named.as_ref().expect("the own press global").hear(part.into());
        self.pump();
    }

    pub fn hand_on(&mut self, who: usize, part: &str, words: &[&str]) -> Option<bool> {
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        let carried = crate::desktop_word::handed_on(&words).expect("words to carry");
        self.programs[who].program.named.as_ref().expect("the own press global").hand_on(part.into(), carried);
        self.pump();
        self.programs[who].program.heard.pop()
    }

    pub fn press_tokens(&mut self, who: usize) -> Vec<String> {
        std::mem::take(&mut self.programs[who].program.press_tokens)
    }

    pub fn handed(&mut self, who: usize) -> Vec<(Vec<String>, bool)> {
        std::mem::take(&mut self.programs[who].program.handed)
    }

    pub fn on_screen_key(&mut self, who: usize, code: u32) {
        use smithay::input::keyboard::xkb;
        let map = xkb::Keymap::new_from_names(&xkb::Context::new(xkb::CONTEXT_NO_FLAGS), "", "", "", "", None, xkb::KEYMAP_COMPILE_NO_FLAGS)
            .expect("the usual keymap").get_as_string(xkb::KEYMAP_FORMAT_TEXT_V1);
        // SAFETY: the name is a valid C string, and the flag is memfd_create's own.
        let made = unsafe { libc::memfd_create(c"rig-keymap".as_ptr(), libc::MFD_CLOEXEC) };
        assert!(made >= 0);
        // SAFETY: a fresh memfd, owned by nothing else, taken over by the File.
        let mut file = unsafe { std::fs::File::from_raw_fd(made) };
        file.write_all(map.as_bytes()).unwrap();
        file.write_all(&[0]).unwrap();
        let times = [self.next_time(), self.next_time()];
        let p = &self.programs[who];
        let qh = p.queue.handle();
        let keyboard = p.program.typer.as_ref().expect("the made-up keyboards' global")
            .create_virtual_keyboard(p.program.seat.as_ref().expect("a seat"), &qh, ());
        keyboard.keymap(1, file.as_fd(), map.len() as u32 + 1);
        self.pump();
        for (time, pressed) in times.into_iter().zip([1, 0]) {
            keyboard.key(time, code, pressed);
            self.pump();
        }
    }

    pub fn choose(&mut self, who: usize, surface: &wl_surface::WlSurface) {
        let window = self.state.find_window(&self.server_side(who, surface)).expect("the program's window");
        crate::panel::chosen_now(&window);
        self.state.focus_window(&window);
        self.pump();
    }

    pub fn onto_the_window_in_front(&mut self) {
        let window = self.state.space.elements().last().cloned().expect("a window is open");
        let at = self.state.space.element_geometry(&window).expect("the window has a place");
        let size = self.state.space.output_geometry(&self.output).unwrap().size;
        let (x, y) = (f64::from(at.loc.x + at.size.w / 2) / f64::from(size.w), f64::from(at.loc.y + at.size.h / 2) / f64::from(size.h));
        self.move_by_hand(x, y);
        self.click_by_hand();
        self.middle = (x, y);
    }

    pub fn come_forward(&mut self, who: usize, surface: &wl_surface::WlSurface, token: &str) {
        self.programs[who].program.activation.as_ref().expect("the activation global").activate(token.into(), surface);
        self.pump();
    }

    pub fn ask_token(&mut self, who: usize, press: u32) -> String {
        let p = &self.programs[who];
        let token = p.program.activation.as_ref().expect("the activation global").get_activation_token(&p.queue.handle(), ());
        token.set_serial(press, p.program.seat.as_ref().expect("the seat"));
        token.commit();
        self.pump();
        self.programs[who].program.passes.pop().expect("an answer to the asking")
    }

    pub fn window(&mut self, who: usize, full: bool) -> wl_surface::WlSurface {
        self.window_first_drawn(who, full, (300, 200))
    }

    pub fn drag_from(&mut self, who: usize, surface: &wl_surface::WlSurface, kind: &str, words: &[u8]) {
        let p = &mut self.programs[who];
        let qh = p.queue.handle();
        p.program.drag_words = words.to_vec();
        let serial = *p.program.numbered.last().expect("a button the program was sent");
        let manager = p.program.data.as_ref().expect("the drag and drop global");
        let source = manager.create_data_source(&qh, ());
        source.offer(kind.into());
        source.set_actions(wayland_client::protocol::wl_data_device_manager::DndAction::Copy);
        let device = manager.get_data_device(p.program.seat.as_ref().expect("the seat"), &qh, ());
        device.start_drag(Some(&source), surface, None, serial);
        p.program.drag_source = Some(source);
        self.pump();
    }

    pub fn take_back(&mut self, who: usize) {
        self.programs[who].program.drag_source.take().expect("a drag begun").destroy();
        self.pump();
    }

    pub fn dragging(&self) -> bool {
        self.state.dragging.is_some()
    }

    pub fn take_drops(&mut self, who: usize, kind: &str) {
        let p = &mut self.programs[who];
        let qh = p.queue.handle();
        p.program.takes = Some(kind.into());
        let manager = p.program.data.as_ref().expect("the drag and drop global");
        manager.get_data_device(p.program.seat.as_ref().expect("the seat"), &qh, ());
        self.pump();
    }

    pub fn read_drop(&mut self, who: usize, got: &mut Vec<u8>) -> bool {
        use std::io::Read;
        let Some((_, pipe)) = self.programs[who].program.dropped.as_mut() else { return false };
        let mut buf = [0u8; 4096];
        loop {
            match pipe.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => got.extend_from_slice(&buf[..n]),
                Err(_) => return false,
            }
        }
        let (offer, _) = self.programs[who].program.dropped.take().expect("the drop");
        offer.finish();
        self.pump();
        true
    }

    pub fn dragged_said(&self, who: usize) -> Vec<&'static str> {
        self.programs[who].program.dragged.clone()
    }

    pub fn window_and_top(&mut self, who: usize, first: (i32, i32)) -> (wl_surface::WlSurface, xdg_toplevel::XdgToplevel) {
        let p = &self.programs[who];
        let qh = p.queue.handle();
        let surface = p.program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
        let xdg = p.program.wm.as_ref().expect("the windows' global").get_xdg_surface(&surface, &qh, ());
        let top = xdg.get_toplevel(&qh, ());
        self.programs[who].program.xdg_of.insert(wayland_client::Proxy::id(&surface), xdg);
        surface.commit();
        self.pump();
        self.show(who, &surface, first.0, first.1);
        (surface, top)
    }

    pub fn dialog_of(&mut self, who: usize, parent: &xdg_toplevel::XdgToplevel, first: (i32, i32)) -> wl_surface::WlSurface {
        let p = &self.programs[who];
        let qh = p.queue.handle();
        let surface = p.program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
        let xdg = p.program.wm.as_ref().expect("the windows' global").get_xdg_surface(&surface, &qh, ());
        xdg.get_toplevel(&qh, ()).set_parent(Some(parent));
        surface.commit();
        self.pump();
        self.show(who, &surface, first.0, first.1);
        surface
    }

    pub fn toplevel_called(&mut self, who: usize, id: &str, parent: Option<&xdg_toplevel::XdgToplevel>) -> (wl_surface::WlSurface, xdg_toplevel::XdgToplevel) {
        let p = &self.programs[who];
        let qh = p.queue.handle();
        let surface = p.program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
        let top = p.program.wm.as_ref().expect("the windows' global").get_xdg_surface(&surface, &qh, ()).get_toplevel(&qh, ());
        top.set_app_id(id.into());
        top.set_parent(parent);
        surface.commit();
        self.pump();
        self.show(who, &surface, 300, 200);
        (surface, top)
    }

    pub fn window_first_drawn(&mut self, who: usize, full: bool, first: (i32, i32)) -> wl_surface::WlSurface {
        let (surface, top) = self.window_and_top(who, first);
        if full {
            top.set_fullscreen(None);
            self.pump();
            self.show(who, &surface, 1280, 800);
        }
        surface
    }

    pub fn menu_with_grab(&mut self, who: usize, window: &wl_surface::WlSurface) -> wayland_protocols::xdg::shell::client::xdg_popup::XdgPopup {
        let p = &self.programs[who];
        let qh = p.queue.handle();
        let wm = p.program.wm.as_ref().expect("the windows' global");
        let parent = p.program.xdg_of.get(&wayland_client::Proxy::id(window)).cloned().expect("a window made by window_and_top");
        let surface = p.program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
        let xdg = wm.get_xdg_surface(&surface, &qh, ());
        let place = wm.create_positioner(&qh, ());
        place.set_size(60, 40);
        place.set_anchor_rect(0, 0, 1, 1);
        let menu = xdg.get_popup(Some(&parent), &place, &qh, ());
        let serial = *p.program.numbered.last().expect("a click the program was sent");
        menu.grab(p.program.seat.as_ref().expect("the seat"), serial);
        surface.commit();
        self.pump();
        self.show(who, &surface, 60, 40);
        menu
    }

    pub fn menu_without_opener(&mut self, who: usize) -> wl_surface::WlSurface {
        let p = &self.programs[who];
        let qh = p.queue.handle();
        let surface = p.program.compositor.as_ref().expect("the compositor's global").create_surface(&qh, ());
        let xdg = p.program.wm.as_ref().expect("the windows' global").get_xdg_surface(&surface, &qh, ());
        let place = p.program.wm.as_ref().expect("the windows' global").create_positioner(&qh, ());
        place.set_size(60, 40);
        place.set_anchor_rect(0, 0, 1, 1);
        let _menu = xdg.get_popup(None, &place, &qh, ());
        self.pump();
        surface
    }

    pub fn server_side(&self, who: usize, surface: &wl_surface::WlSurface) -> smithay::reexports::wayland_server::protocol::wl_surface::WlSurface {
        use wayland_client::Proxy;
        self.programs[who].client.object_from_protocol_id(&self.state.display_handle, surface.id().protocol_id()).expect("the surface on the compositor's side")
    }

    pub fn window_of_any_size(&mut self, who: usize, big: i32, filling: bool, own_frame: bool) -> crate::shell::WindowElement {
        let (surface, top) = self.window_and_top(who, (300, 200));
        let window = self.state.window_for_surface(&self.server_side(who, &surface)).expect("the window");
        window.set_ssd(!own_frame);
        if filling {
            top.set_maximized();
            self.pump();
        }
        let p = &self.programs[who];
        let view = p.program.viewporter.as_ref().expect("pictures can be given a size").get_viewport(&surface, &p.queue.handle(), ());
        view.set_destination(big, big);
        self.show(who, &surface, 300, 200);
        window
    }

    pub fn maker(&mut self, engine: Option<&str>, id: Option<&str>) -> Maker {
        let who = self.boxed_as(engine, id);
        crate::virtual_input::maker(&self.programs[who].client)
    }

    pub fn boxed_as(&mut self, engine: Option<&str>, id: Option<&str>) -> usize {
        let outside = self.join(ClientState::default());
        if let (Some(engine), Some(id)) = (engine, id) {
            let (control, capture) = crate::sandbox::abilities(engine);
            crate::hands_kept::set_steering(id, control.then_some(true), capture.then_some(true));
        }
        let context = engine.map(|engine| smithay::wayland::security_context::SecurityContext {
            sandbox_engine: Some(engine.into()),
            app_id: id.map(String::from),
            instance_id: None,
            creator_client_id: self.programs[outside].id.clone(),
        });
        self.join(ClientState { security_context: context, ..ClientState::default() })
    }

    pub fn second_screen(&mut self, name: &str) -> Output {
        self.screen_made(name, "test", "", 1280)
    }

    pub fn screen_made(&mut self, name: &str, model: &str, serial: &str, x: i32) -> Output {
        let output = Output::new(
            name.into(),
            PhysicalProperties { size: (300, 200).into(), subpixel: Subpixel::Unknown, make: "test".into(), model: model.into() },
        );
        output.user_data().insert_if_missing(|| crate::shell::Serial(serial.into()));
        let mode = Mode { size: (1280, 800).into(), refresh: 60_000 };
        output.change_current_state(Some(mode), None, None, Some((x, 0).into()));
        output.set_preferred(mode);
        output.create_global::<Compose<RigData>>(&self.state.display_handle);
        self.state.space.map_output(&output, (x, 0));
        self.state.refresh_screens();
        self.pump();
        output
    }

    pub fn panel_with_area(&mut self, who: usize, name: &str, screen: usize, size: (i32, i32), area: [i32; 4]) -> wl_surface::WlSurface {
        let p = &self.programs[who];
        let qh = p.queue.handle();
        let compositor = p.program.compositor.as_ref().expect("the compositor's global");
        let surface = compositor.create_surface(&qh, ());
        let region = compositor.create_region(&qh, ());
        region.add(area[0], area[1], area[2], area[3]);
        surface.set_input_region(Some(&region));
        let on = p.program.outputs.get(screen);
        assert!(on.is_some(), "no screen {screen}");
        let made = p.program.shell.as_ref().expect("the panels' global").get_layer_surface(&surface, on, On::Overlay, name.into(), &qh, ());
        made.set_size(size.0 as u32, size.1 as u32);
        made.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        surface.commit();
        self.pump();
        self.show(who, &surface, size.0, size.1);
        surface
    }
}
