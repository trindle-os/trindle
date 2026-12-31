// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! What only the person may press: questions on a panel and the windows and menus kept for them.

use crate::{focus::PointerFocusTarget, state::Backend, Compose};

use smithay::{desktop::{layer_map_for_output, WindowSurfaceType}, wayland::seat::WaylandFocus};

impl<BackendData: Backend> Compose<BackendData> {
    pub(crate) fn only_the_person_answers(&self) -> bool {
        self.question_on_a_panel() || self.keys_kept_for_the_person()
    }

    pub(super) fn roots_question(&self) -> bool {
        self.root_is_asking(crate::trusted::counts)
    }

    pub(super) fn say_refused(&mut self, did: &crate::virtual_input::Did) {
        use crate::virtual_input::Did;
        let question = self.space.outputs().find_map(|o| {
            layer_map_for_output(o).layers().rev().find(|l| crate::trusted::asks(l)).map(|l| l.wl_surface().clone())
        });
        let to = question.or_else(|| match did {
            Did::Key(_) => self.seat.get_keyboard().and_then(|k| k.current_focus()).and_then(|f| f.wl_surface().map(|s| s.into_owned())),
            _ => match self.surface_under(self.pointer.current_location()).map(|under| under.0).or_else(|| self.pointer.current_focus()) {
                Some(PointerFocusTarget::WlSurface(surface)) => Some(surface),
                _ => None,
            },
        });
        if let Some(to) = to {
            self.own_press_state.refused(&to, std::time::Instant::now());
        }
    }

    pub(crate) fn key_kept_from_question(&self) -> bool {
        let focused = self.seat.get_keyboard().and_then(|k| k.current_focus())
            .is_some_and(|held| held.wl_surface().is_some_and(|s| crate::trusted::is_trusted(&s)));
        let first = || !self.is_locked() && self.whole_keyboard_panels().first().is_some_and(|l| crate::trusted::is_trusted(l.wl_surface()));
        !self.plugged.now && (focused || first())
    }

    pub(super) fn question_on_a_panel(&self) -> bool {
        self.root_is_asking(crate::trusted::asks)
    }

    fn only_the_password_asked(&self) -> bool {
        let password = |l: &smithay::desktop::LayerSurface| l.namespace() == crate::trusted::QUESTION && !crate::trusted::counts(l);
        let mut asked = self.space.outputs().flat_map(|o| layer_map_for_output(o).layers().filter(|l| crate::trusted::asks(l)).map(password).collect::<Vec<_>>());
        let first = asked.next();
        first == Some(true) && asked.all(|p| p) && !self.root_is_asking(|_| false)
    }

    fn root_is_asking(&self, is_question: impl Fn(&smithay::desktop::LayerSurface) -> bool) -> bool {
        let shown = self.space.outputs().any(|o| layer_map_for_output(o).layers().any(&is_question));
        let focused = self.seat.get_keyboard().and_then(|k| k.current_focus())
            .is_some_and(|held| held.wl_surface().is_some_and(|s| crate::trusted::is_trusted(&s)));
        shown || focused
    }

    fn keys_kept_for_the_person(&self) -> bool {
        let held = self.seat.get_keyboard().and_then(|k| k.current_focus())
            .is_some_and(|held| held.wl_surface().is_some_and(|s| self.kept_for_the_person(&s)));
        held || self.whole_keyboard_panels().iter().any(crate::trusted::panel_kept_for_the_person)
    }

    fn click_kept_for_the_person(&self) -> bool {
        let of = |target: Option<PointerFocusTarget>| match target {
            Some(PointerFocusTarget::WlSurface(surface)) => self.kept_for_the_person(&surface),
            _ => false,
        };
        of(self.surface_under(self.pointer.current_location()).map(|under| under.0)) || of(self.pointer.current_focus())
    }

    pub(crate) fn not_for_a_made_up_press(&self, did: &crate::virtual_input::Did) -> bool {
        use crate::virtual_input::Did;
        let password_only = || self.ring.carried_click && matches!(did, Did::Button(_)) && self.only_the_password_asked();
        did.is_press()
            && !self.typed_into_the_password_box(did)
            && ((self.question_on_a_panel() && !password_only())
                || match did {
                    Did::Key(_) => self.keys_kept_for_the_person(),
                    Did::Button(_) => self.click_kept_for_the_person(),
                    _ => false,
                })
    }

    fn typed_into_the_password_box(&self, did: &crate::virtual_input::Did) -> bool {
        use crate::virtual_input::Did;
        let password = |l: &smithay::desktop::LayerSurface| l.namespace() == crate::trusted::QUESTION && !crate::trusted::counts(l);
        if !self.keys_changed.unmarked_bluetooth || !self.only_the_password_asked() {
            return false;
        }
        match did {
            Did::Key(_) => self.whole_keyboard_panels().first().is_some_and(password),
            Did::Button(_) => match self.surface_under(self.pointer.current_location()).map(|under| under.0) {
                Some(PointerFocusTarget::WlSurface(surface)) => {
                    let mut root = surface;
                    while let Some(parent) = smithay::wayland::compositor::get_parent(&root) {
                        root = parent;
                    }
                    self.space.outputs().any(|o| layer_map_for_output(o).layer_for_surface(&root, WindowSurfaceType::TOPLEVEL).is_some_and(password))
                }
                _ => false,
            },
            _ => false,
        }
    }

    pub(crate) fn kept_for_the_person(&self, surface: &smithay::reexports::wayland_server::protocol::wl_surface::WlSurface) -> bool {
        let top = |of: &smithay::reexports::wayland_server::protocol::wl_surface::WlSurface| {
            let mut root = of.clone();
            while let Some(parent) = smithay::wayland::compositor::get_parent(&root) {
                root = parent;
            }
            root
        };
        let mut root = top(surface);
        if let Some(menu) = self.popups.find_popup(&root) {
            match smithay::desktop::find_popup_root_surface(&menu) {
                Ok(opened_from) => root = top(&opened_from),
                Err(_) => return crate::trusted::outside_every_box(&root),
            }
        }
        let panel = self.space.outputs().find_map(|o| layer_map_for_output(o).layer_for_surface(&root, WindowSurfaceType::TOPLEVEL).cloned());
        match panel {
            Some(panel) => crate::trusted::panel_kept_for_the_person(&panel),
            None => crate::trusted::window_kept_for_the_person(&root),
        }
    }

}
