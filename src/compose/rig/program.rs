// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! A program's side of the rig: the panels and windows it holds and the answers it was given.

use wayland_client::protocol::{wl_callback, wl_buffer, wl_compositor, wl_keyboard, wl_output, wl_pointer, wl_region, wl_registry, wl_seat, wl_shm, wl_shm_pool, wl_surface, wl_touch};
use wayland_client::protocol::{wl_data_device, wl_data_device_manager, wl_data_offer, wl_data_source};
use wayland_client::{delegate_noop, event_created_child, Connection, Dispatch, QueueHandle, WEnum};
use wayland_protocols::xdg::shell::client::{xdg_popup, xdg_positioner, xdg_surface, xdg_toplevel, xdg_wm_base};
use wayland_protocols::xdg::activation::v1::client::{xdg_activation_token_v1::{self, XdgActivationTokenV1}, xdg_activation_v1::XdgActivationV1};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1, ext_foreign_toplevel_list_v1::{self, ExtForeignToplevelListV1}};
use wayland_protocols::wp::primary_selection::zv1::client::{
    zwp_primary_selection_device_manager_v1::ZwpPrimarySelectionDeviceManagerV1, zwp_primary_selection_device_v1::{self, ZwpPrimarySelectionDeviceV1},
    zwp_primary_selection_offer_v1::ZwpPrimarySelectionOfferV1, zwp_primary_selection_source_v1::{self, ZwpPrimarySelectionSourceV1},
};
use wayland_protocols::wp::viewporter::client::{wp_viewport::WpViewport, wp_viewporter::WpViewporter};
use wayland_protocols::xdg::decoration::zv1::client::{zxdg_decoration_manager_v1::ZxdgDecorationManagerV1, zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1};
use wayland_protocols::ext::image_capture_source::v1::client::{
    ext_foreign_toplevel_image_capture_source_manager_v1::ExtForeignToplevelImageCaptureSourceManagerV1,
    ext_image_capture_source_v1::ExtImageCaptureSourceV1, ext_output_image_capture_source_manager_v1::ExtOutputImageCaptureSourceManagerV1,
};
use wayland_protocols::ext::image_copy_capture::v1::client::{
    ext_image_copy_capture_frame_v1::ExtImageCopyCaptureFrameV1, ext_image_copy_capture_manager_v1::ExtImageCopyCaptureManagerV1,
    ext_image_copy_capture_session_v1::ExtImageCopyCaptureSessionV1,
};
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_shell_v1::ZwlrLayerShellV1;
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1::{self, ZwlrLayerSurfaceV1};
use wayland_protocols_wlr::data_control::v1::client::{
    zwlr_data_control_device_v1, zwlr_data_control_manager_v1::ZwlrDataControlManagerV1,
    zwlr_data_control_offer_v1::ZwlrDataControlOfferV1, zwlr_data_control_source_v1,
};

#[derive(Default)]
pub struct Program {
    pub(super) globals: Vec<String>,
    pub(super) compositor: Option<wl_compositor::WlCompositor>,
    pub(super) shm: Option<wl_shm::WlShm>,
    pub(super) shell: Option<ZwlrLayerShellV1>,
    pub(super) wm: Option<xdg_wm_base::XdgWmBase>,
    pub(super) keyboard: Option<wl_keyboard::WlKeyboard>,
    pub(super) pointer: Option<wl_pointer::WlPointer>,
    pub(super) touch: Option<wl_touch::WlTouch>,
    pub(super) touched: Vec<u32>,
    pub cancelled: usize,
    pub pointed: (f64, f64),
    pub(super) decorations: Option<ZxdgDecorationManagerV1>,
    pub(super) viewporter: Option<WpViewporter>,
    pub(super) activation: Option<XdgActivationV1>,
    pub(super) passes: Vec<String>,
    pub pressed: Vec<u32>,
    pub numbered: Vec<u32>,
    pub(super) seat: Option<wl_seat::WlSeat>,
    pub(super) typer: Option<ZwpVirtualKeyboardManagerV1>,
    pub(super) named: Option<TrindleOwnPressV1>,
    pub(super) own: Vec<u32>,
    pub(super) was: Vec<(u32, u32)>,
    pub(super) clicking_helper: Option<u32>,
    pub(super) steering: Option<(u32, u32)>,
    pub(super) heard: Vec<bool>,
    pub(super) handed: Vec<(Vec<String>, bool)>,
    pub(super) press_tokens: Vec<String>,
    pub pressed_was: Vec<Option<u32>>,
    pub clicked: Vec<u32>,
    pub clicked_was: Vec<Option<u32>>,
    pub scrolled: Vec<wl_pointer::Axis>,
    pub scroll_stops: usize,
    pub named_first: Vec<bool>,
    pub frames_done: usize,
    pub refused: usize,
    pub(super) closed: usize,
    pub(super) unlock: Option<TrindleUnlockV1>,
    pub(super) said: Vec<Result<(), String>>,
    pub(super) typing: Option<TrindleTypeV1>,
    pub(super) keep_keys: Option<ZwpKeyboardShortcutsInhibitManagerV1>,
    pub(super) layouts: Option<TrindleLayoutsManagerV1>,
    pub layouts_told: Vec<(Vec<String>, u32)>,
    pub(super) words_typed: Vec<bool>,
    pub(super) lock_manager: Option<ExtSessionLockManagerV1>,
    pub(super) lock_object: Option<ExtSessionLockV1>,
    pub(super) held: bool,
    pub(super) finished: bool,
    pub(super) keys_state: Option<smithay::input::keyboard::xkb::State>,
    pub typed: String,
    pub(super) texts: Option<ZwpTextInputManagerV3>,
    pub(super) outputs: Vec<wl_output::WlOutput>,
    pub copier: Option<ExtImageCopyCaptureManagerV1>,
    pub screen_sources: Option<ExtOutputImageCaptureSourceManagerV1>,
    pub window_sources: Option<ExtForeignToplevelImageCaptureSourceManagerV1>,
    pub(super) window_list: Option<ExtForeignToplevelListV1>,
    pub windows: Vec<ExtForeignToplevelHandleV1>,
    pub(super) data: Option<wl_data_device_manager::WlDataDeviceManager>,
    pub(super) drag_words: Vec<u8>,
    pub(super) drag_source: Option<wl_data_source::WlDataSource>,
    pub(super) dragged: Vec<&'static str>,
    pub(super) takes: Option<String>,
    pub(super) offer: Option<wl_data_offer::WlDataOffer>,
    pub(super) dropped: Option<(wl_data_offer::WlDataOffer, std::fs::File)>,
    pub(super) control: Option<ZwlrDataControlManagerV1>,
    pub(super) control_device: Option<zwlr_data_control_device_v1::ZwlrDataControlDeviceV1>,
    pub(super) control_offer: Option<ZwlrDataControlOfferV1>,
    pub(super) copied: Vec<u8>,
    pub(super) copy_source: Option<wl_data_source::WlDataSource>,
    pub(super) control_source: Option<zwlr_data_control_source_v1::ZwlrDataControlSourceV1>,
    pub(super) primary_copied: Vec<u8>,
    pub(super) primary_source: Option<zwlr_data_control_source_v1::ZwlrDataControlSourceV1>,
    pub(super) selected: Option<wl_data_offer::WlDataOffer>,
    pub(super) lender: Option<LendManager>,
    pub(super) lent: Option<Lend>,
    pub(super) lending: bool,
    pub(super) xdg_of: std::collections::HashMap<wayland_client::backend::ObjectId, xdg_surface::XdgSurface>,
    pub(super) clip_device: Option<wl_data_device::WlDataDevice>,
    pub(super) primary: Option<ZwpPrimarySelectionDeviceManagerV1>,
    pub(super) primary_device: Option<ZwpPrimarySelectionDeviceV1>,
    pub(super) primary_cancelled: usize,
}

#[allow(dead_code, non_camel_case_types, unused_unsafe, unused_variables, non_upper_case_globals, non_snake_case,
        unused_imports, missing_docs, clippy::all)]
mod unlocking {
    use wayland_client;
    use wayland_client::protocol::*;

    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("src/compose/protocols/unlock.xml");
    }
    use self::__interfaces::*;

    wayland_scanner::generate_client_code!("src/compose/protocols/unlock.xml");
}
use unlocking::trindle_unlock_v1::{self, TrindleUnlockV1};

#[allow(dead_code, non_camel_case_types, unused_unsafe, unused_variables, non_upper_case_globals, non_snake_case,
        unused_imports, missing_docs, clippy::all)]
pub(super) mod layouts_client {
    use wayland_client;
    use wayland_client::protocol::*;

    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("src/compose/protocols/layouts.xml");
    }
    use self::__interfaces::*;

    wayland_scanner::generate_client_code!("src/compose/protocols/layouts.xml");
}
use layouts_client::trindle_layouts_manager_v1::{self, TrindleLayoutsManagerV1};

impl Dispatch<TrindleLayoutsManagerV1, ()> for Program {
    fn event(p: &mut Self, _: &TrindleLayoutsManagerV1, event: trindle_layouts_manager_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        let trindle_layouts_manager_v1::Event::Layouts { names, typing } = event;
        p.layouts_told.push((names.lines().map(String::from).collect(), typing));
    }
}

#[allow(dead_code, non_camel_case_types, unused_unsafe, unused_variables, non_upper_case_globals, non_snake_case,
        unused_imports, missing_docs, clippy::all)]
mod typing {
    use wayland_client;
    use wayland_client::protocol::*;

    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("src/compose/protocols/typing.xml");
    }
    use self::__interfaces::*;

    wayland_scanner::generate_client_code!("src/compose/protocols/typing.xml");
}
use typing::trindle_type_v1::{self, TrindleTypeV1};

impl Dispatch<TrindleTypeV1, ()> for Program {
    fn event(p: &mut Self, _: &TrindleTypeV1, event: trindle_type_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        p.words_typed.push(matches!(event, trindle_type_v1::Event::Typed));
    }
}
use wayland_protocols::ext::session_lock::v1::client::{
    ext_session_lock_manager_v1::ExtSessionLockManagerV1,
    ext_session_lock_surface_v1::ExtSessionLockSurfaceV1,
    ext_session_lock_v1::{self, ExtSessionLockV1},
};

impl Dispatch<TrindleUnlockV1, ()> for Program {
    fn event(p: &mut Self, _: &TrindleUnlockV1, event: trindle_unlock_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            trindle_unlock_v1::Event::Done => p.said.push(Ok(())),
            trindle_unlock_v1::Event::Refused { reason } => p.said.push(Err(reason)),
        }
    }
}

impl Dispatch<ExtSessionLockV1, ()> for Program {
    fn event(p: &mut Self, _: &ExtSessionLockV1, event: ext_session_lock_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            ext_session_lock_v1::Event::Locked => p.held = true,
            ext_session_lock_v1::Event::Finished => p.finished = true,
            _ => {}
        }
    }
}
delegate_noop!(Program: ignore ExtSessionLockManagerV1);
delegate_noop!(Program: ignore ZwpKeyboardShortcutsInhibitManagerV1);
delegate_noop!(Program: ignore ZwpKeyboardShortcutsInhibitorV1);
use wayland_protocols::wp::keyboard_shortcuts_inhibit::zv1::client::{
    zwp_keyboard_shortcuts_inhibit_manager_v1::ZwpKeyboardShortcutsInhibitManagerV1,
    zwp_keyboard_shortcuts_inhibitor_v1::ZwpKeyboardShortcutsInhibitorV1,
};
delegate_noop!(Program: ignore ExtSessionLockSurfaceV1);
delegate_noop!(Program: ignore wl_output::WlOutput);
delegate_noop!(Program: ignore wl_region::WlRegion);

#[allow(dead_code, non_camel_case_types, unused_unsafe, unused_variables, non_upper_case_globals, non_snake_case,
        unused_imports, missing_docs, clippy::all)]
pub(crate) mod named {
    use wayland_client;
    use wayland_client::protocol::*;

    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("src/compose/protocols/own_press.xml");
    }
    use self::__interfaces::*;

    wayland_scanner::generate_client_code!("src/compose/protocols/own_press.xml");
}
use named::trindle_own_press_v1::{self, TrindleOwnPressV1};

#[allow(dead_code, non_camel_case_types, unused_unsafe, unused_variables, non_upper_case_globals, non_snake_case,
        unused_imports, missing_docs, clippy::all)]
mod lending {
    use wayland_client;
    use wayland_client::protocol::*;

    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("src/compose/protocols/input_capture.xml");
    }
    use self::__interfaces::*;

    wayland_scanner::generate_client_code!("src/compose/protocols/input_capture.xml");
}
pub(super) use lending::trindle_input_capture_manager_v1::{Side as LendSide, TrindleInputCaptureManagerV1 as LendManager};
pub(super) use lending::trindle_input_capture_v1::{self as lend, TrindleInputCaptureV1 as Lend};
delegate_noop!(Program: ignore LendManager);

impl Dispatch<Lend, ()> for Program {
    fn event(p: &mut Self, _: &Lend, event: lend::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            lend::Event::Activated { .. } => p.lending = true,
            lend::Event::Deactivated { .. } => p.lending = false,
            _ => {}
        }
    }
}
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1, zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
};

impl Dispatch<TrindleOwnPressV1, ()> for Program {
    fn event(p: &mut Self, _: &TrindleOwnPressV1, event: trindle_own_press_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            trindle_own_press_v1::Event::Own { serial } => p.own.push(serial),
            trindle_own_press_v1::Event::Refused { .. } => p.refused += 1,
            trindle_own_press_v1::Event::Was { serial, code } => p.was.push((serial, code)),
            trindle_own_press_v1::Event::ClickingHelper { on } => p.clicking_helper = Some(on),
            trindle_own_press_v1::Event::Steering { control, capture, .. } => p.steering = Some((control, capture)),
            trindle_own_press_v1::Event::Heard { taken } => p.heard.push(taken != 0),
            trindle_own_press_v1::Event::Handed { words, unasked } => {
                p.handed.push((crate::desktop_word::words_handed_on(&words).expect("words carried whole"), unasked != 0));
            }
            trindle_own_press_v1::Event::Press { token } => p.press_tokens.push(token),
        }
    }
}
delegate_noop!(Program: ignore ZwpVirtualKeyboardManagerV1);
delegate_noop!(Program: ignore ZwpVirtualKeyboardV1);
delegate_noop!(Program: ignore ZwpTextInputManagerV3);
delegate_noop!(Program: ignore ZwpTextInputV3);
use wayland_protocols::wp::text_input::zv3::client::{zwp_text_input_manager_v3::ZwpTextInputManagerV3, zwp_text_input_v3::ZwpTextInputV3};

impl Dispatch<wl_registry::WlRegistry, ()> for Program {
    fn event(p: &mut Self, registry: &wl_registry::WlRegistry, event: wl_registry::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
        if let wl_registry::Event::Global { name, interface, version } = event {
            p.globals.push(interface.clone());
            match interface.as_str() {
                "wl_compositor" => p.compositor = Some(registry.bind(name, version.min(4), qh, ())),
                "wl_shm" => p.shm = Some(registry.bind(name, 1, qh, ())),
                "zwlr_layer_shell_v1" => p.shell = Some(registry.bind(name, version.min(4), qh, ())),
                "xdg_wm_base" => p.wm = Some(registry.bind(name, version.min(2), qh, ())),
                "wl_seat" => {
                    let seat: wl_seat::WlSeat = registry.bind(name, version.min(5), qh, ());
                    p.keyboard = Some(seat.get_keyboard(qh, ()));
                    p.pointer = Some(seat.get_pointer(qh, ()));
                    p.touch = Some(seat.get_touch(qh, ()));
                    p.seat = Some(seat);
                }
                "trindle_unlock_v1" => p.unlock = Some(registry.bind(name, 1, qh, ())),
                "zwp_keyboard_shortcuts_inhibit_manager_v1" => p.keep_keys = Some(registry.bind(name, 1, qh, ())),
                "trindle_layouts_manager_v1" => p.layouts = Some(registry.bind(name, 1, qh, ())),
                "trindle_type_v1" => p.typing = Some(registry.bind(name, 1, qh, ())),
                "ext_session_lock_manager_v1" => p.lock_manager = Some(registry.bind(name, 1, qh, ())),
                "trindle_own_press_v1" => p.named = Some(registry.bind(name, version.min(9), qh, ())),
                "zwp_virtual_keyboard_manager_v1" => p.typer = Some(registry.bind(name, 1, qh, ())),
                "zwp_text_input_manager_v3" => p.texts = Some(registry.bind(name, 1, qh, ())),
                "wl_output" => p.outputs.push(registry.bind(name, version.min(4), qh, ())),
                "ext_image_copy_capture_manager_v1" => p.copier = Some(registry.bind(name, 1, qh, ())),
                "ext_output_image_capture_source_manager_v1" => p.screen_sources = Some(registry.bind(name, 1, qh, ())),
                "ext_foreign_toplevel_image_capture_source_manager_v1" => p.window_sources = Some(registry.bind(name, 1, qh, ())),
                "ext_foreign_toplevel_list_v1" => p.window_list = Some(registry.bind(name, 1, qh, ())),
                "zwlr_data_control_manager_v1" => p.control = Some(registry.bind(name, version.min(2), qh, ())),
                "wl_data_device_manager" => p.data = Some(registry.bind(name, version.min(3), qh, ())),
                "zwp_primary_selection_device_manager_v1" => p.primary = Some(registry.bind(name, 1, qh, ())),
                "zxdg_decoration_manager_v1" => p.decorations = Some(registry.bind(name, 1, qh, ())),
                "wp_viewporter" => p.viewporter = Some(registry.bind(name, 1, qh, ())),
                "xdg_activation_v1" => p.activation = Some(registry.bind(name, 1, qh, ())),
                "trindle_input_capture_manager_v1" => p.lender = Some(registry.bind(name, version.min(2), qh, ())),
                _ => {}
            }
        }
    }
}

impl Dispatch<wl_keyboard::WlKeyboard, ()> for Program {
    fn event(p: &mut Self, _: &wl_keyboard::WlKeyboard, event: wl_keyboard::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use smithay::input::keyboard::xkb;
        match &event {
            wl_keyboard::Event::Keymap { fd, size, .. } => {
                let mut text = vec![0; *size as usize];
                let file = std::fs::File::from(fd.try_clone().unwrap());
                std::os::unix::fs::FileExt::read_exact_at(&file, &mut text, 0).unwrap();
                let text = String::from_utf8_lossy(&text).trim_end_matches('\0').to_string();
                let map = xkb::Keymap::new_from_string(&xkb::Context::new(xkb::CONTEXT_NO_FLAGS), text, xkb::KEYMAP_FORMAT_TEXT_V1, xkb::KEYMAP_COMPILE_NO_FLAGS);
                p.keys_state = map.map(|m| xkb::State::new(&m));
            }
            wl_keyboard::Event::Modifiers { mods_depressed, mods_latched, mods_locked, group, .. } => {
                if let Some(st) = p.keys_state.as_mut() {
                    st.update_mask(*mods_depressed, *mods_latched, *mods_locked, 0, 0, *group);
                }
            }
            wl_keyboard::Event::Key { key, state: WEnum::Value(wl_keyboard::KeyState::Pressed), .. } => {
                if let Some(st) = p.keys_state.as_ref() {
                    let sym = st.key_get_one_sym((key + 8).into());
                    if sym == xkb::Keysym::BackSpace {
                        p.typed.pop();
                    } else if let Some(c) = sym.key_char() {
                        p.typed.push(c);
                    }
                }
            }
            _ => {}
        }
        if let wl_keyboard::Event::Key { serial, key, state, .. } = event {
            p.named_first.push(p.own.contains(&serial));
            p.numbered.push(serial);
            if state == WEnum::Value(wl_keyboard::KeyState::Pressed) {
                p.pressed.push(key);
                p.pressed_was.push(p.was.iter().find(|w| w.0 == serial).map(|w| w.1));
            }
        }
    }
}

impl Dispatch<wl_pointer::WlPointer, ()> for Program {
    fn event(p: &mut Self, _: &wl_pointer::WlPointer, event: wl_pointer::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match &event {
            wl_pointer::Event::Enter { surface_x, surface_y, .. } | wl_pointer::Event::Motion { surface_x, surface_y, .. } => p.pointed = (*surface_x, *surface_y),
            wl_pointer::Event::Axis { axis: WEnum::Value(axis), .. } => p.scrolled.push(*axis),
            wl_pointer::Event::AxisStop { .. } => p.scroll_stops += 1,
            _ => {}
        }
        if let wl_pointer::Event::Button { serial, button, state, .. } = event {
            p.named_first.push(p.own.contains(&serial));
            p.numbered.push(serial);
            if state == WEnum::Value(wl_pointer::ButtonState::Pressed) {
                p.clicked.push(button);
                p.clicked_was.push(p.was.iter().find(|w| w.0 == serial).map(|w| w.1));
            }
        }
    }
}

impl Dispatch<wl_touch::WlTouch, ()> for Program {
    fn event(p: &mut Self, _: &wl_touch::WlTouch, event: wl_touch::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            wl_touch::Event::Down { serial, .. } => p.touched.push(serial),
            wl_touch::Event::Cancel => p.cancelled += 1,
            _ => {}
        }
    }
}

impl Dispatch<ZwlrLayerSurfaceV1, ()> for Program {
    fn event(p: &mut Self, panel: &ZwlrLayerSurfaceV1, event: zwlr_layer_surface_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            zwlr_layer_surface_v1::Event::Configure { serial, .. } => panel.ack_configure(serial),
            zwlr_layer_surface_v1::Event::Closed => p.closed += 1,
            _ => {}
        }
    }
}

impl Dispatch<xdg_surface::XdgSurface, ()> for Program {
    fn event(_: &mut Self, surface: &xdg_surface::XdgSurface, event: xdg_surface::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_surface::Event::Configure { serial } = event {
            surface.ack_configure(serial);
        }
    }
}

impl Dispatch<xdg_wm_base::XdgWmBase, ()> for Program {
    fn event(_: &mut Self, wm: &xdg_wm_base::XdgWmBase, event: xdg_wm_base::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_wm_base::Event::Ping { serial } = event {
            wm.pong(serial);
        }
    }
}

delegate_noop!(Program: ignore wl_compositor::WlCompositor);
delegate_noop!(Program: ignore wl_data_device_manager::WlDataDeviceManager);
delegate_noop!(Program: ignore wl_data_offer::WlDataOffer);
delegate_noop!(Program: ignore ZwpPrimarySelectionDeviceManagerV1);
delegate_noop!(Program: ignore ZwpPrimarySelectionOfferV1);

impl Dispatch<ZwpPrimarySelectionDeviceV1, ()> for Program {
    fn event(_: &mut Self, _: &ZwpPrimarySelectionDeviceV1, _: zwp_primary_selection_device_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}

    event_created_child!(Program, ZwpPrimarySelectionDeviceV1, [
        zwp_primary_selection_device_v1::EVT_DATA_OFFER_OPCODE => (ZwpPrimarySelectionOfferV1, ()),
    ]);
}

impl Dispatch<ZwpPrimarySelectionSourceV1, ()> for Program {
    fn event(p: &mut Self, _: &ZwpPrimarySelectionSourceV1, event: zwp_primary_selection_source_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let zwp_primary_selection_source_v1::Event::Cancelled = event {
            p.primary_cancelled += 1;
        }
    }
}
delegate_noop!(Program: ignore ZwlrDataControlManagerV1);

impl Dispatch<ZwlrDataControlOfferV1, ()> for Program {
    fn event(_: &mut Self, _: &ZwlrDataControlOfferV1, _: wayland_protocols_wlr::data_control::v1::client::zwlr_data_control_offer_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<zwlr_data_control_device_v1::ZwlrDataControlDeviceV1, ()> for Program {
    fn event(p: &mut Self, _: &zwlr_data_control_device_v1::ZwlrDataControlDeviceV1, event: zwlr_data_control_device_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let zwlr_data_control_device_v1::Event::Selection { id } = event {
            p.control_offer = id;
        }
    }

    event_created_child!(Program, zwlr_data_control_device_v1::ZwlrDataControlDeviceV1, [
        zwlr_data_control_device_v1::EVT_DATA_OFFER_OPCODE => (ZwlrDataControlOfferV1, ()),
    ]);
}

impl Dispatch<zwlr_data_control_source_v1::ZwlrDataControlSourceV1, ()> for Program {
    fn event(p: &mut Self, source: &zwlr_data_control_source_v1::ZwlrDataControlSourceV1, event: zwlr_data_control_source_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let zwlr_data_control_source_v1::Event::Send { fd, .. } = event {
            use std::io::Write;
            let words = if p.primary_source.as_ref() == Some(source) { &p.primary_copied } else { &p.copied };
            // A reader that has gone is the reader's business.
            let _ = std::fs::File::from(fd).write_all(words);
        }
    }
}

impl Dispatch<wl_data_device::WlDataDevice, ()> for Program {
    fn event(p: &mut Self, _: &wl_data_device::WlDataDevice, event: wl_data_device::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wl_data_device::Event::Selection { id } = &event {
            p.selected = id.clone();
        }
        let Some(kind) = p.takes.clone() else { return };
        match event {
            wl_data_device::Event::Enter { serial, id: Some(offer), .. } => {
                offer.accept(serial, Some(kind));
                let copy = wl_data_device_manager::DndAction::Copy;
                offer.set_actions(copy, copy);
                p.offer = Some(offer);
            }
            wl_data_device::Event::Drop => {
                use std::os::fd::{AsFd, FromRawFd, OwnedFd};
                let Some(offer) = p.offer.take() else { return };
                let mut ends = [0; 2];
                // SAFETY: ends is two ints pipe2 fills, checked before they are owned.
                assert_eq!(unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC | libc::O_NONBLOCK) }, 0);
                // SAFETY: both ends are fresh and owned here alone.
                let (read, write) = unsafe { (OwnedFd::from_raw_fd(ends[0]), OwnedFd::from_raw_fd(ends[1])) };
                offer.receive(kind, write.as_fd());
                p.dropped = Some((offer, std::fs::File::from(read)));
            }
            _ => {}
        }
    }

    event_created_child!(Program, wl_data_device::WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (wl_data_offer::WlDataOffer, ()),
    ]);
}

impl Dispatch<wl_data_source::WlDataSource, ()> for Program {
    fn event(p: &mut Self, _: &wl_data_source::WlDataSource, event: wl_data_source::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            wl_data_source::Event::Send { fd, .. } => {
                use std::io::Write;
                p.dragged.push("send");
                // A reader that has gone is the reader's business.
                let _ = std::fs::File::from(fd).write_all(&p.drag_words);
            }
            wl_data_source::Event::DndDropPerformed => p.dragged.push("dropped"),
            wl_data_source::Event::DndFinished => p.dragged.push("finished"),
            wl_data_source::Event::Cancelled => p.dragged.push("cancelled"),
            _ => {}
        }
    }
}
delegate_noop!(Program: ignore wl_surface::WlSurface);

impl Dispatch<wl_callback::WlCallback, ()> for Program {
    fn event(p: &mut Self, _: &wl_callback::WlCallback, _: wl_callback::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        p.frames_done += 1;
    }
}
delegate_noop!(Program: ignore wl_shm::WlShm);
delegate_noop!(Program: ignore wl_shm_pool::WlShmPool);
delegate_noop!(Program: ignore wl_buffer::WlBuffer);
delegate_noop!(Program: ignore wl_seat::WlSeat);
delegate_noop!(Program: ignore ZwlrLayerShellV1);
delegate_noop!(Program: ignore xdg_toplevel::XdgToplevel);
delegate_noop!(Program: ignore ZxdgDecorationManagerV1);
delegate_noop!(Program: ignore XdgActivationV1);
delegate_noop!(Program: ignore ExtForeignToplevelHandleV1);
delegate_noop!(Program: ignore ExtForeignToplevelImageCaptureSourceManagerV1);

impl Dispatch<XdgActivationTokenV1, ()> for Program {
    fn event(p: &mut Self, _: &XdgActivationTokenV1, event: xdg_activation_token_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_activation_token_v1::Event::Done { token } = event {
            p.passes.push(token);
        }
    }
}

impl Dispatch<ExtForeignToplevelListV1, ()> for Program {
    fn event(p: &mut Self, _: &ExtForeignToplevelListV1, event: ext_foreign_toplevel_list_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let ext_foreign_toplevel_list_v1::Event::Toplevel { toplevel } = event {
            p.windows.push(toplevel);
        }
    }

    event_created_child!(Program, ExtForeignToplevelListV1, [
        ext_foreign_toplevel_list_v1::EVT_TOPLEVEL_OPCODE => (ExtForeignToplevelHandleV1, ()),
    ]);
}
delegate_noop!(Program: ignore WpViewporter);
delegate_noop!(Program: ignore WpViewport);
delegate_noop!(Program: ignore ZxdgToplevelDecorationV1);
delegate_noop!(Program: ignore xdg_popup::XdgPopup);
delegate_noop!(Program: ignore xdg_positioner::XdgPositioner);
delegate_noop!(Program: ignore ExtImageCopyCaptureManagerV1);
delegate_noop!(Program: ignore ExtOutputImageCaptureSourceManagerV1);
delegate_noop!(Program: ignore ExtImageCaptureSourceV1);
delegate_noop!(Program: ignore ExtImageCopyCaptureSessionV1);
delegate_noop!(Program: ignore ExtImageCopyCaptureFrameV1);
