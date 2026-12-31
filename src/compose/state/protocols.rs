// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! Handlers for the smaller Wayland protocols: activation, decoration, scale, security, screens and the like.

use super::{Compose, Backend, ClientState};

use std::sync::Arc;

use smithay::utils::SERIAL_COUNTER;
use tracing::warn;

use smithay::{
    delegate_fractional_scale, delegate_layer_shell, delegate_output, delegate_presentation,
    delegate_security_context, delegate_xdg_activation, delegate_xdg_decoration,
    delegate_xdg_shell, desktop::utils::surface_primary_scanout_output, input::Seat,
    output::Output,
    reexports::{
        wayland_protocols::xdg::decoration::{
            self as xdg_decoration,
            zv1::server::zxdg_toplevel_decoration_v1::Mode as DecorationMode,
        },
        wayland_server::{protocol::wl_surface::WlSurface, Client, Resource},
    },
    wayland::{
        compositor::{get_parent, with_states},
        fractional_scale::{with_fractional_scale, FractionalScaleHandler},
        output::OutputHandler,
        security_context::{
            SecurityContext, SecurityContextHandler, SecurityContextListenerSource,
        },
        shell::xdg::{decoration::XdgDecorationHandler, ToplevelSurface},
        xdg_activation::{
            XdgActivationHandler, XdgActivationState, XdgActivationToken,
            XdgActivationTokenData,
        },
        xdg_foreign::{XdgForeignHandler, XdgForeignState},
    },
};

use crate::{
    focus::KeyboardFocusTarget,
    protocols::image_capture::{delegate_image_capture, ImageCaptureHandler, ImageCaptureState},
};
use crate::protocols::{
    virtual_pointer::{PointerAction, VirtualPointerHandler},
    night::{NightHandler, NightState},
    screens::{ScreenFacts, ScreenPlan, ScreensHandler, ScreensState},
    output_power::{OutputPowerHandler, OutputPowerState},
};
use smithay::{
    delegate_xwayland_keyboard_grab, delegate_xwayland_shell, utils::Size,
    wayland::xwayland_keyboard_grab::XWaylandKeyboardGrabHandler,
};

impl<BackendData: Backend> OutputHandler for Compose<BackendData> {}
delegate_output!(@<BackendData: Backend + 'static> Compose<BackendData>);

impl<BackendData: Backend> XdgActivationHandler for Compose<BackendData> {
    fn activation_state(&mut self) -> &mut XdgActivationState {
        &mut self.xdg_activation_state
    }

    fn token_created(&mut self, _token: XdgActivationToken, data: XdgActivationTokenData) -> bool {
        let last_enter = self.seat.get_keyboard().and_then(|k| k.last_enter());
        let Some((serial, seat)) = data.serial else { return false };
        let given = Seat::from_resource(&seat) == Some(self.seat.clone())
            && activation_allowed(true, Some(serial), last_enter, SERIAL_COUNTER.next_serial())
            && seat.client().is_some_and(|c| self.person_is_at(&c));
        if let Some(client) = seat.client().filter(|_| given) {
            if crate::trusted::is_own_program(&client) && self.own_press_state.on_bar(serial.into()) {
                data.user_data.insert_if_missing_threadsafe(|| ChosenPress(std::sync::atomic::AtomicBool::new(true)));
            }
            self.token_given(&client, serial.into());
        }
        given
    }

    fn request_activation(
        &mut self,
        _token: XdgActivationToken,
        token_data: XdgActivationTokenData,
        surface: WlSurface,
    ) {
        let own = token_data.client_id.is_some() && token_data.client_id == self.display_handle.get_client(surface.id()).ok().map(|c| c.id());
        let last_enter = self.seat.get_keyboard().and_then(|k| k.last_enter());
        let current = activation_allowed(own, token_data.serial.as_ref().map(|(serial, _)| *serial), last_enter, SERIAL_COUNTER.next_serial());
        let behind = self.find_window(&surface).is_some_and(|w| self.question_window_has_keys(&w));
        let by_desktop = token_data.client_id.clone().is_none_or(|id| {
            self.display_handle.backend_handle().get_client_data(id).is_ok_and(|d| d.downcast_ref::<ClientState>().is_some_and(crate::trusted::desktops))
        });
        let part = self.display_handle.get_client(surface.id()).is_ok_and(|c| crate::trusted::desktops_own(&c));
        let showing = self.window_for_surface(&surface);
        if current && !behind && part && !own && !by_desktop && token_data.timestamp.elapsed() < crate::wm::TOKEN_LIFE {
            match showing {
                Some(window) => self.forward_without_keys(&window),
                None => self.ask_attention(&surface),
            }
        } else if current && !behind && token_data.timestamp.elapsed() < crate::wm::TOKEN_LIFE {
            self.bring_forward(&surface, spend_chosen(&token_data));
        } else {
            self.ask_attention(&surface);
        }
    }
}

struct ChosenPress(std::sync::atomic::AtomicBool);

pub(crate) fn spend_chosen(token: &XdgActivationTokenData) -> bool {
    token.user_data.get::<ChosenPress>().is_some_and(|c| c.0.swap(false, std::sync::atomic::Ordering::Relaxed))
}

fn activation_allowed(own: bool, serial: Option<smithay::utils::Serial>, last_enter: Option<smithay::utils::Serial>, newest: smithay::utils::Serial) -> bool {
    !own || serial.zip(last_enter).is_some_and(|(serial, enter)| serial.is_no_older_than(&enter) && newest.is_no_older_than(&serial))
}

impl<BackendData: Backend> Compose<BackendData> {
    fn person_is_at(&self, client: &Client) -> bool {
        use smithay::wayland::seat::WaylandFocus;
        let keys = self.seat.get_keyboard().and_then(|k| k.current_focus()).and_then(|f| f.wl_surface().and_then(|s| s.client()));
        let on_panel = match self.pointer.current_focus() {
            Some(crate::focus::PointerFocusTarget::WlSurface(s)) => s.client().as_ref() == Some(client)
                && self.own_press_state.last_by_hand.as_ref() == Some(&client.id()) && self.space.outputs().any(|o| {
                smithay::desktop::layer_map_for_output(o).layer_for_surface(&s, smithay::desktop::WindowSurfaceType::ALL).is_some()
            }),
            _ => false,
        };
        keys.as_ref() == Some(client) || crate::trusted::is_own_program(client) || on_panel
    }
}

#[cfg(test)]
mod activation_tests {
    use super::activation_allowed;
    use smithay::utils::Serial;

    #[test]
    fn a_program_cannot_bring_itself_back_with_a_token_made_before_the_keyboard_moved() {
        let (old, new) = (Serial::from(5), Serial::from(9));
        assert!(!activation_allowed(true, Some(old), Some(new), new), "a stale own token raised a window");
        assert!(!activation_allowed(true, None, Some(new), new));
        assert!(activation_allowed(true, Some(new), Some(new), new));
        assert!(activation_allowed(false, Some(old), Some(new), new), "a token from the ring or another program was refused");
    }

    #[test]
    fn a_programs_own_token_names_a_press_that_has_been_given_out() {
        let s = Serial::from;
        assert!(!activation_allowed(true, Some(s(21)), Some(s(9)), s(20)), "a number not given out yet counted");
        assert!(activation_allowed(true, Some(s(20)), Some(s(9)), s(20)));
        assert!(activation_allowed(true, Some(s(3)), Some(s(u32::MAX - 4)), s(5)));
        assert!(activation_allowed(true, Some(s(u32::MAX)), Some(s(u32::MAX - 4)), s(5)));
        assert!(!activation_allowed(true, Some(s(6)), Some(s(u32::MAX - 4)), s(5)));
        assert!(!activation_allowed(true, Some(s(u32::MAX - 5)), Some(s(u32::MAX - 4)), s(5)));
    }
}

delegate_xdg_activation!(@<BackendData: Backend + 'static> Compose<BackendData>);

impl<BackendData: Backend> XdgDecorationHandler for Compose<BackendData> {
    fn new_decoration(&mut self, toplevel: ToplevelSurface) {
        use xdg_decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode;
        toplevel.with_pending_state(|state| {
            state.decoration_mode = Some(Mode::ServerSide);
        });
    }
    fn request_mode(&mut self, toplevel: ToplevelSurface, mode: DecorationMode) {
        use xdg_decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode;

        toplevel.with_pending_state(|state| {
            state.decoration_mode = Some(match mode {
                DecorationMode::ServerSide => Mode::ServerSide,
                _ => Mode::ClientSide,
            });
        });

        if toplevel.is_initial_configure_sent() {
            toplevel.send_pending_configure();
        }
    }
    fn unset_mode(&mut self, toplevel: ToplevelSurface) {
        use xdg_decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode;
        toplevel.with_pending_state(|state| {
            state.decoration_mode = Some(Mode::ServerSide);
        });

        if toplevel.is_initial_configure_sent() {
            toplevel.send_pending_configure();
        }
    }
}
delegate_xdg_decoration!(@<BackendData: Backend + 'static> Compose<BackendData>);

delegate_xdg_shell!(@<BackendData: Backend + 'static> Compose<BackendData>);
delegate_layer_shell!(@<BackendData: Backend + 'static> Compose<BackendData>);
delegate_presentation!(@<BackendData: Backend + 'static> Compose<BackendData>);

impl<BackendData: Backend> FractionalScaleHandler for Compose<BackendData> {
    fn new_fractional_scale(
        &mut self,
        surface: smithay::reexports::wayland_server::protocol::wl_surface::WlSurface,
    ) {
        #[allow(clippy::redundant_clone)]
        let mut root = surface.clone();
        while let Some(parent) = get_parent(&root) {
            root = parent;
        }

        with_states(&surface, |states| {
            let primary_scanout_output = surface_primary_scanout_output(&surface, states)
                .or_else(|| {
                    if root != surface {
                        with_states(&root, |states| {
                            surface_primary_scanout_output(&root, states).or_else(|| {
                                self.window_for_surface(&root).and_then(|window| {
                                    self.space.outputs_for_element(&window).first().cloned()
                                })
                            })
                        })
                    } else {
                        self.window_for_surface(&root)
                            .and_then(|window| self.space.outputs_for_element(&window).first().cloned())
                    }
                })
                .or_else(|| self.space.outputs().next().cloned());
            if let Some(output) = primary_scanout_output {
                with_fractional_scale(states, |fractional_scale| {
                    fractional_scale.set_preferred_scale(output.current_scale().fractional_scale());
                });
            }
        });
    }
}
delegate_fractional_scale!(@<BackendData: Backend + 'static> Compose<BackendData>);

impl<BackendData: Backend + 'static> Compose<BackendData> {
    pub(crate) fn named_by_its_maker(&self, mut context: SecurityContext) -> SecurityContext {
        let trindles = |name: &Option<String>| name.as_deref().is_some_and(|n| n == TRINDLE || n.starts_with(&format!("{TRINDLE}.")));
        // Only a box made on a connection of the desktop's own is named as Trindle's: never by a look at the process.
        let maker = self.display_handle.backend_handle().get_client_data(context.creator_client_id.clone()).ok();
        let maker = maker.as_ref().and_then(|data| data.downcast_ref::<ClientState>());
        let desktops = maker.is_some_and(crate::trusted::desktops);
        let steers = context.sandbox_engine.as_deref().is_some_and(|e| crate::sandbox::abilities(e) != (false, false) && !crate::sandbox::kept(e));
        if desktops && steers && maker.is_some_and(|m| m.unasked || m.forward) {
            warn!(plugin = ?context.app_id, "a plugin started at another program's asking has no control or capture");
            context.sandbox_engine = Some(crate::sandbox::BOXED.into());
        }
        if (trindles(&context.sandbox_engine) || trindles(&context.app_id)) && !desktops {
            if trindles(&context.app_id) || context.sandbox_engine.as_deref() != Some(crate::sandbox::BOXED) {
                warn!(plugin = ?context.app_id, engine = ?context.sandbox_engine, "a box named as Trindle's by another program is a plain box");
            }
            for name in [&mut context.sandbox_engine, &mut context.app_id] {
                if trindles(name) {
                    *name = None;
                }
            }
        }
        say_withheld(&context);
        context
    }

    pub(crate) fn grant_if_pressed(&mut self, context: &SecurityContext) {
        let capture = context.sandbox_engine.as_deref().is_some_and(|e| crate::sandbox::abilities(e).1);
        let Some(id) = context.app_id.as_deref().filter(|_| capture) else { return };
        let now = crate::instant::now();
        let Ok(data) = self.display_handle.backend_handle().get_client_data(context.creator_client_id.clone()) else { return };
        let Some(press) = data.downcast_ref::<ClientState>().filter(|s| crate::trusted::desktops(s)).and_then(|s| s.pressed.as_ref()) else { return };
        let fresh = now.checked_duration_since(press.at).is_some_and(|age| age <= crate::capture::GRANT_LIFE);
        let new_press = self.own_press_state.leave_given_for.is_none_or(|given| press.at > given);
        if fresh && new_press && press.spend() {
            self.own_press_state.leave_given_for = Some(press.at);
            self.capture.grant(id, now);
        }
    }

    pub(crate) fn take_handed(&mut self, stream: std::os::unix::net::UnixStream, asker: crate::state::Asker, pressed: Option<std::time::Instant>) -> Option<Client> {
        use crate::state::Asker;
        let (unasked, forward) = (asker == Asker::Program, asker == Asker::ProgramAtPress);
        let pressed = pressed.filter(|_| asker == Asker::Person).map(crate::state::Pressed::at);
        let state = ClientState { handed: true, unasked, forward, pressed, ..ClientState::default() };
        self.display_handle.insert_client(stream, Arc::new(state)).map_err(|err| warn!("a connection made for Trindle's own part could not be taken: {err}")).ok()
    }
}

fn say_withheld(context: &SecurityContext) {
    let (Some(engine), Some(id)) = (context.sandbox_engine.as_deref(), context.app_id.as_deref()) else { return };
    let (control, capture) = crate::sandbox::abilities(engine);
    let held = crate::hands_kept::steers(id);
    let (control, capture) = (control && !held.0, capture && !held.1);
    if control || capture {
        warn!(plugin = ?id, control, capture, "a plugin goes without what root's record does not hold, until it is allowed again in Settings, Permissions");
    }
}

const TRINDLE: &str = "org.trindle";

impl<BackendData: Backend + 'static> SecurityContextHandler for Compose<BackendData> {
    fn context_created(&mut self, source: SecurityContextListenerSource, security_context: SecurityContext) {
        let security_context = self.named_by_its_maker(security_context);
        self.grant_if_pressed(&security_context);
        self.handle
            .insert_source(source, move |client_stream, _, data| {
                let client_state = ClientState {
                    security_context: Some(security_context.clone()),
                    ..ClientState::default()
                };
                if let Err(err) = data
                    .display_handle
                    .insert_client(client_stream, Arc::new(client_state))
                {
                    warn!("Error adding wayland client: {}", err);
                };
            })
            .expect("Failed to init wayland socket source");
    }
}
delegate_security_context!(@<BackendData: Backend + 'static> Compose<BackendData>);

impl<BackendData: Backend + 'static> XWaylandKeyboardGrabHandler for Compose<BackendData> {
    fn keyboard_focus_for_xsurface(&self, surface: &WlSurface) -> Option<KeyboardFocusTarget> {
        let elem = self
            .space
            .elements()
            .find(|elem| elem.wl_surface().as_deref() == Some(surface))?;
        Some(KeyboardFocusTarget::Window(elem.0.clone()))
    }
}
delegate_xwayland_keyboard_grab!(@<BackendData: Backend + 'static> Compose<BackendData>);

delegate_xwayland_shell!(@<BackendData: Backend + 'static> Compose<BackendData>);

impl<BackendData: Backend> XdgForeignHandler for Compose<BackendData> {
    fn xdg_foreign_state(&mut self) -> &mut XdgForeignState {
        &mut self.xdg_foreign_state
    }
}
smithay::delegate_xdg_foreign!(@<BackendData: Backend + 'static> Compose<BackendData>);

smithay::delegate_single_pixel_buffer!(@<BackendData: Backend + 'static> Compose<BackendData>);

smithay::delegate_fifo!(@<BackendData: Backend + 'static> Compose<BackendData>);

smithay::delegate_commit_timing!(@<BackendData: Backend + 'static> Compose<BackendData>);

impl<BackendData: Backend> ImageCaptureHandler for Compose<BackendData> {
    fn image_capture_state(&mut self) -> &mut ImageCaptureState {
        &mut self.image_capture_state
    }
    fn toplevel_capture_size(
        &self,
        handle: &smithay::wayland::foreign_toplevel_list::ForeignToplevelHandle,
    ) -> Option<Size<i32, smithay::utils::Physical>> {
        let window = self.window_of(handle)?;
        Some(crate::panel::capture_size(&window, self.window_scale(&window)))
    }
}
delegate_image_capture!(@<BackendData: Backend + 'static> Compose<BackendData>);

impl<BackendData: Backend> smithay::wayland::foreign_toplevel_list::ForeignToplevelListHandler for Compose<BackendData> {
    fn foreign_toplevel_list_state(&mut self) -> &mut smithay::wayland::foreign_toplevel_list::ForeignToplevelListState {
        &mut self.toplevel_list_state
    }
}
smithay::delegate_foreign_toplevel_list!(@<BackendData: Backend + 'static> Compose<BackendData>);
impl<BackendData: Backend + 'static> ScreensHandler for Compose<BackendData> {
    fn screens_state(&mut self) -> &mut ScreensState {
        &mut self.screens_state
    }
    fn screens_now(&mut self) -> Vec<ScreenFacts> {
        BackendData::output_heads(self)
    }
    fn arrange(&mut self, plan: &[ScreenPlan], test_only: bool) -> Result<(), String> {
        BackendData::apply_output_config(self, plan, test_only)?;
        if !test_only {
            self.fit_windows_to_room();
        }
        Ok(())
    }
}
crate::delegate_screens!(@<BackendData: Backend + 'static> Compose<BackendData>);

impl<BackendData: Backend + 'static> OutputPowerHandler for Compose<BackendData> {
    fn output_power_state(&mut self) -> &mut OutputPowerState {
        &mut self.output_power_state
    }
    fn output_power(&mut self, output: &Output) -> Option<bool> {
        self.backend_data.output_power(output)
    }
    fn set_output_power(&mut self, output: &Output, on: bool) -> bool {
        BackendData::set_output_power(self, output, on)
    }
}
crate::delegate_output_power!(@<BackendData: Backend + 'static> Compose<BackendData>);

impl<BackendData: Backend + 'static> NightHandler for Compose<BackendData> {
    fn night_state(&mut self) -> &mut NightState {
        &mut self.night_state
    }
    fn colour_table_size(&mut self, output: &Output) -> Option<u32> {
        self.backend_data.gamma_size(output)
    }
    fn set_colour_table(&mut self, output: &Output, table: Option<Vec<u16>>) -> bool {
        self.backend_data.set_gamma(output, table)
    }
}
crate::delegate_night!(@<BackendData: Backend + 'static> Compose<BackendData>);

impl<BackendData: Backend + 'static> VirtualPointerHandler for Compose<BackendData> {
    fn virtual_pointer(&mut self, client: &Client, action: PointerAction) {
        self.virtual_input(crate::virtual_input::maker(client), action.into());
    }
}
crate::delegate_virtual_pointer!(@<BackendData: Backend + 'static> Compose<BackendData>);
