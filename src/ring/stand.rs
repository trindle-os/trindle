//! A stand-in desktop for tests of the ring and the bar.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use wayland_protocols::ext::foreign_toplevel_list::v1::server::{ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1, ext_foreign_toplevel_list_v1::ExtForeignToplevelListV1};
use wayland_protocols::ext::image_capture_source::v1::server::{
    ext_foreign_toplevel_image_capture_source_manager_v1::{self as window_sources, ExtForeignToplevelImageCaptureSourceManagerV1},
    ext_image_capture_source_v1::ExtImageCaptureSourceV1,
    ext_output_image_capture_source_manager_v1::ExtOutputImageCaptureSourceManagerV1,
};
use wayland_protocols::ext::image_copy_capture::v1::server::{
    ext_image_copy_capture_frame_v1::{self as frame, ExtImageCopyCaptureFrameV1, FailureReason},
    ext_image_copy_capture_manager_v1::{self as copies, ExtImageCopyCaptureManagerV1},
    ext_image_copy_capture_session_v1::{self as session, ExtImageCopyCaptureSessionV1},
};
use wayland_protocols::xdg::xdg_output::zv1::server::{zxdg_output_manager_v1::{self as places, ZxdgOutputManagerV1}, zxdg_output_v1::ZxdgOutputV1};
use wayland_protocols_wlr::layer_shell::v1::server::{zwlr_layer_shell_v1::{self as layers, ZwlrLayerShellV1}, zwlr_layer_surface_v1::ZwlrLayerSurfaceV1};
use wayland_server::backend::{ClientData, ClientId, DisconnectReason};
use wayland_server::protocol::{
    wl_buffer::WlBuffer, wl_callback::WlCallback, wl_compositor::{self, WlCompositor}, wl_output::{self, WlOutput}, wl_region::WlRegion,
    wl_shm::{self, WlShm}, wl_shm_pool::{self, WlShmPool}, wl_surface::{self, WlSurface},
};
use wayland_server::{Client, DataInit, Dispatch, Display, DisplayHandle, GlobalDispatch, ListeningSocket, New, Resource};

use crate::common::{scratch_home, test_clock};

#[allow(dead_code, non_camel_case_types, unused_unsafe, unused_variables, non_upper_case_globals, non_snake_case, unused_imports, missing_docs, clippy::all)]
mod listed {
    use wayland_server;
    use wayland_server::protocol::*;

    pub mod __interfaces {
        use wayland_server::backend as wayland_backend;
        use wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("src/compose/protocols/windows.xml");
    }
    use self::__interfaces::*;

    wayland_scanner::generate_server_code!("src/compose/protocols/windows.xml");
}
use listed::{trindle_window_v1::{self as window, TrindleWindowV1}, trindle_windows_manager_v1::TrindleWindowsManagerV1};

pub const SCREENS: [&str; 2] = ["LEFT", "RIGHT"];
pub const SCREEN: (i32, i32) = (1280, 800);

pub const LAUNCHER: (&str, &str) = ("example-words.desktop", "[Desktop Entry]\nType=Application\nName=Words\nExec=/bin/true\n");

const MINIMIZED: u32 = 2;

const COPY: (u32, u32) = (8, 6);

const LOOKS: usize = 4;

struct Open {
    title: String,
    app_id: String,
    listed: Option<TrindleWindowV1>,
}

#[derive(Default)]
pub struct Desk {
    open: Vec<Open>,
    pub raised: Vec<String>,
    pub chosen: Vec<(String, u32)>,
    pub opened: usize,
    pub sessions: Vec<ExtImageCopyCaptureSessionV1>,
    pub waiting: Vec<ExtImageCopyCaptureFrameV1>,
}

impl Desk {
    pub fn close(&mut self, title: &str) {
        let at = self.open.iter().position(|w| w.title == title).expect("an open window");
        if let Some(listed) = self.open.remove(at).listed {
            listed.gone();
        }
    }

    pub fn copies_come(&mut self) {
        self.waiting.drain(..).for_each(|f| f.ready());
    }

    pub fn copies_fail(&mut self) {
        self.waiting.drain(..).for_each(|f| f.failed(FailureReason::Unknown));
    }

    pub fn sizes_told_again(&self) {
        for s in &self.sessions {
            s.buffer_size(COPY.0 * 2, COPY.1 * 2);
            s.done();
        }
    }
}

type Job = Box<dyn FnOnce(&mut Desk) -> Box<dyn FnOnce()> + Send>;

pub struct Stand {
    jobs: Sender<Job>,
}

impl Stand {
    pub fn ask<R: Send + 'static>(&self, job: impl FnOnce(&mut Desk) -> R + Send + 'static) -> R {
        let (tell, told) = channel();
        self.jobs.send(Box::new(move |desk| {
            let said = job(desk);
            Box::new(move || { let _ = tell.send(said); })
        })).expect("the stand-in desktop");
        test_clock::heard(&told, test_clock::TURNS).expect("an answer from the stand-in desktop")
    }
}

pub fn alone(module: &str, name: &str, windows: &[(&str, &str)], test: impl FnOnce(Stand)) {
    let Some(home) = scratch_home::inside() else { return scratch_home::rerun(module, name) };
    let rest = home.join("rest");
    std::fs::create_dir_all(&rest).unwrap();
    let launchers = home.join(".local/share/applications");
    std::fs::create_dir_all(&launchers).unwrap();
    std::fs::write(launchers.join(LAUNCHER.0), LAUNCHER.1).unwrap();
    std::env::set_current_dir(&home).unwrap();
    let socket = std::path::PathBuf::from("/proc/self/cwd/desk");
    for (key, value) in [("XDG_RUNTIME_DIR", &rest), ("XDG_DATA_DIRS", &rest), ("PATH", &rest), ("WAYLAND_DISPLAY", &socket)] {
        std::env::set_var(key, value);
    }
    std::env::set_var("DBUS_SESSION_BUS_ADDRESS", format!("unix:path={}", rest.join("no-bus").display()));
    for key in ["WAYLAND_SOCKET", "DISPLAY"] {
        std::env::remove_var(key);
    }
    let open = windows.iter().map(|(title, app_id)| Open { title: title.to_string(), app_id: app_id.to_string(), listed: None }).collect();
    let listen = ListeningSocket::bind_absolute(socket).expect("the stand-in's socket");
    let (jobs, asked) = channel();
    std::thread::spawn(move || serve(&listen, Desk { open, ..Desk::default() }, &asked));
    test(Stand { jobs });
}

fn serve(listen: &ListeningSocket, mut desk: Desk, asked: &Receiver<Job>) {
    let mut display = Display::<Desk>::new().expect("a stand-in desktop");
    let dh = display.handle();
    dh.create_global::<Desk, WlCompositor, ()>(6, ());
    dh.create_global::<Desk, WlShm, ()>(1, ());
    for at in 0..SCREENS.len() {
        dh.create_global::<Desk, WlOutput, usize>(4, at);
    }
    dh.create_global::<Desk, ZxdgOutputManagerV1, ()>(3, ());
    dh.create_global::<Desk, ZwlrLayerShellV1, ()>(4, ());
    dh.create_global::<Desk, TrindleWindowsManagerV1, ()>(3, ());
    dh.create_global::<Desk, ExtForeignToplevelListV1, ()>(1, ());
    dh.create_global::<Desk, ExtForeignToplevelImageCaptureSourceManagerV1, ()>(1, ());
    dh.create_global::<Desk, ExtOutputImageCaptureSourceManagerV1, ()>(1, ());
    dh.create_global::<Desk, ExtImageCopyCaptureManagerV1, ()>(1, ());
    test_clock::until(u32::MAX, || {
        while let Ok(Some(joined)) = listen.accept() {
            let _ = display.handle().insert_client(joined, Arc::new(Joined));
        }
        let job = asked.try_recv();
        for _ in 0..LOOKS {
            let _ = display.dispatch_clients(&mut desk);
        }
        let done = job.ok().map(|job| job(&mut desk));
        let _ = display.flush_clients();
        if let Some(tell) = done {
            tell();
        }
        false
    });
}

struct Joined;

impl ClientData for Joined {
    fn initialized(&self, _: ClientId) {}
    fn disconnected(&self, _: ClientId, _: DisconnectReason) {}
}

macro_rules! silent {
    (globals $($global:ty),*; objects $($object:ty),*) => {
        $(impl GlobalDispatch<$global, ()> for Desk {
            fn bind(_: &mut Self, _: &DisplayHandle, _: &Client, new: New<$global>, _: &(), init: &mut DataInit<'_, Self>) {
                init.init(new, ());
            }
        })*
        $(impl Dispatch<$object, ()> for Desk {
            fn request(_: &mut Self, _: &Client, _: &$object, _: <$object as Resource>::Request, _: &(), _: &DisplayHandle, _: &mut DataInit<'_, Self>) {}
        })*
    };
}

silent!(globals WlCompositor, WlShm, ZxdgOutputManagerV1, ZwlrLayerShellV1, ExtForeignToplevelImageCaptureSourceManagerV1,
                ExtOutputImageCaptureSourceManagerV1, ExtImageCopyCaptureManagerV1;
        objects WlCallback, WlRegion, WlBuffer, ZxdgOutputV1, ZwlrLayerSurfaceV1, ExtForeignToplevelListV1, ExtForeignToplevelHandleV1,
                ExtOutputImageCaptureSourceManagerV1, ExtImageCaptureSourceV1, TrindleWindowsManagerV1);

macro_rules! makes {
    ($($maker:ty: $($request:pat => $new:ident),+;)*) => {
        $(impl Dispatch<$maker, ()> for Desk {
            fn request(_: &mut Self, _: &Client, _: &$maker, request: <$maker as Resource>::Request, _: &(), _: &DisplayHandle, init: &mut DataInit<'_, Self>) {
                match request {
                    $($request => { init.init($new, ()); })+
                    _ => {}
                }
            }
        })*
    };
}

makes! {
    WlCompositor: wl_compositor::Request::CreateSurface { id } => id, wl_compositor::Request::CreateRegion { id } => id;
    WlSurface: wl_surface::Request::Frame { callback } => callback;
    WlShm: wl_shm::Request::CreatePool { id, .. } => id;
    WlShmPool: wl_shm_pool::Request::CreateBuffer { id, .. } => id;
    ZwlrLayerShellV1: layers::Request::GetLayerSurface { id, .. } => id;
    ExtForeignToplevelImageCaptureSourceManagerV1: window_sources::Request::CreateSource { source, .. } => source;
}

impl GlobalDispatch<WlOutput, usize> for Desk {
    fn bind(_: &mut Self, _: &DisplayHandle, _: &Client, new: New<WlOutput>, at: &usize, init: &mut DataInit<'_, Self>) {
        let output = init.init(new, *at);
        output.mode(wl_output::Mode::Current, SCREEN.0, SCREEN.1, 60_000);
        output.name(SCREENS[*at].into());
        output.done();
    }
}

impl Dispatch<WlOutput, usize> for Desk {
    fn request(_: &mut Self, _: &Client, _: &WlOutput, _: wl_output::Request, _: &usize, _: &DisplayHandle, _: &mut DataInit<'_, Self>) {}
}

impl Dispatch<ZxdgOutputManagerV1, ()> for Desk {
    fn request(_: &mut Self, _: &Client, _: &ZxdgOutputManagerV1, request: places::Request, _: &(), _: &DisplayHandle, init: &mut DataInit<'_, Self>) {
        if let places::Request::GetXdgOutput { id, output } = request {
            let at = output.data::<usize>().copied().unwrap_or(0) as i32;
            let place = init.init(id, ());
            place.logical_position(at * SCREEN.0, 0);
            place.logical_size(SCREEN.0, SCREEN.1);
        }
    }
}

impl GlobalDispatch<TrindleWindowsManagerV1, ()> for Desk {
    fn bind(desk: &mut Self, dh: &DisplayHandle, client: &Client, new: New<TrindleWindowsManagerV1>, _: &(), init: &mut DataInit<'_, Self>) {
        let manager = init.init(new, ());
        for open in &mut desk.open {
            let listed = client.create_resource::<TrindleWindowV1, (), Desk>(dh, manager.version(), ()).expect("a window");
            manager.window(&listed);
            listed.title(open.title.clone());
            listed.app_id(open.app_id.clone());
            listed.done();
            open.listed = Some(listed);
        }
    }
}

impl Dispatch<TrindleWindowV1, ()> for Desk {
    fn request(desk: &mut Self, _: &Client, asked: &TrindleWindowV1, request: window::Request, _: &(), _: &DisplayHandle, _: &mut DataInit<'_, Self>) {
        let Some(open) = desk.open.iter().find(|o| o.listed.as_ref() == Some(asked)) else { return };
        match request {
            window::Request::Raise => desk.raised.push(open.title.clone()),
            window::Request::Choose { serial } => desk.chosen.push((open.title.clone(), serial)),
            window::Request::Change { turn_on, turn_off } if (turn_on ^ turn_off) & MINIMIZED != 0 => {
                asked.flags(turn_on & MINIMIZED);
                asked.done();
            }
            _ => {}
        }
    }
}

impl GlobalDispatch<ExtForeignToplevelListV1, ()> for Desk {
    fn bind(desk: &mut Self, dh: &DisplayHandle, client: &Client, new: New<ExtForeignToplevelListV1>, _: &(), init: &mut DataInit<'_, Self>) {
        let list = init.init(new, ());
        for (at, open) in desk.open.iter().enumerate() {
            let handle = client.create_resource::<ExtForeignToplevelHandleV1, (), Desk>(dh, list.version(), ()).expect("a window");
            list.toplevel(&handle);
            handle.identifier(format!("window-{at}"));
            handle.title(open.title.clone());
            handle.app_id(open.app_id.clone());
            handle.done();
        }
    }
}

impl Dispatch<ExtImageCopyCaptureManagerV1, ()> for Desk {
    fn request(desk: &mut Self, _: &Client, _: &ExtImageCopyCaptureManagerV1, request: copies::Request, _: &(), _: &DisplayHandle, init: &mut DataInit<'_, Self>) {
        if let copies::Request::CreateSession { session, .. } = request {
            let session = init.init(session, ());
            session.buffer_size(COPY.0, COPY.1);
            session.shm_format(wl_shm::Format::Xrgb8888);
            session.done();
            desk.opened += 1;
            desk.sessions.push(session);
        }
    }
}

impl Dispatch<ExtImageCopyCaptureSessionV1, ()> for Desk {
    fn request(_: &mut Self, _: &Client, _: &ExtImageCopyCaptureSessionV1, request: session::Request, _: &(), _: &DisplayHandle, init: &mut DataInit<'_, Self>) {
        if let session::Request::CreateFrame { frame } = request {
            init.init(frame, ());
        }
    }

    fn destroyed(desk: &mut Self, _: ClientId, gone: &ExtImageCopyCaptureSessionV1, _: &()) {
        desk.sessions.retain(|s| s != gone);
    }
}

impl Dispatch<ExtImageCopyCaptureFrameV1, ()> for Desk {
    fn request(desk: &mut Self, _: &Client, asked: &ExtImageCopyCaptureFrameV1, request: frame::Request, _: &(), _: &DisplayHandle, _: &mut DataInit<'_, Self>) {
        if let frame::Request::Capture = request {
            desk.waiting.push(asked.clone());
        }
    }

    fn destroyed(desk: &mut Self, _: ClientId, gone: &ExtImageCopyCaptureFrameV1, _: &()) {
        desk.waiting.retain(|f| f != gone);
    }
}
