//! What the Store reads and when.

use std::rc::Rc;

use super::catalogue::{self, Catalogue};
use super::{firmware, plugin_page, update_page, updates, Store, View};

impl Store {
    pub(super) fn second(&mut self) -> bool {
        let mut found = self.notice_updating();
        if self.view == View::Plugins {
            found |= plugin_page::second(self);
        }
        if let (View::Hosted(_), Some(h)) = (&self.view, self.hosted.as_mut()) {
            found |= h.second();
        }
        found
    }

    pub(super) fn net(&mut self) -> bool {
        let online = crate::common::online();
        let changed = online != self.online;
        let back = online && !self.online;
        self.online = online;
        if back {
            self.back_online();
        }
        changed
    }

    fn back_online(&mut self) {
        update_page::refresh_off(self);
        if self.failed.is_some() && !self.loading {
            self.load_catalogue();
        } else if !update_page::own_busy(self) {
            update_page::read::read_flatpaks(self, self.upd.off, |_| {});
        }
        (self.lists_fetched, self.firmware_fetched) = (false, false);
        super::debian::fill_empty_lists(self);
        self.check_system();
    }

    pub(super) fn read_what_is_known(&mut self) {
        update_page::read::read_flatpaks(self, true, |_| {});
        super::debian::fill_empty_lists(self);
        self.check_system();
    }

    pub(super) fn load_catalogue(&mut self) {
        self.loading = true;
        self.failed = None;
        let f = self.then(|s: &mut Store, (apps, err): (Option<Catalogue>, String)| {
            s.loading = false;
            s.loaded(apps, &err);
        });
        catalogue::load(move |a, e| f((a, e)));
    }

    pub(super) fn flatpak_changed(&mut self) {
        self.flatpak = crate::common::flatpak_on::installed();
        self.sources.asking = false;
        self.load_catalogue();
        self.refresh_installed(|_| {});
    }

    fn loaded(&mut self, apps: Option<Catalogue>, err: &str) {
        let Some(apps) = apps else {
            self.online = crate::common::online();
            self.failed = Some(err.to_string());
            return;
        };
        self.arrived(apps);
        update_page::refresh_off(self);
        if !update_page::own_busy(self) {
            update_page::read::read_flatpaks(self, self.upd.off, |_| {});
        }
    }

    pub(super) fn arrived(&mut self, apps: Catalogue) {
        self.failed = None;
        self.apps = Rc::new(apps);
        self.show_pending_app();
    }

    pub(super) fn refresh_installed(&mut self, then: impl FnOnce(&mut Store) + 'static) {
        catalogue::installed(self.then(move |s: &mut Store, result| {
            crate::common::run::on_thread(super::boxed::flathub::forget_gone, |()| {});
            let changed = s.installed != result;
            s.installed = result;
            then(s);
            if changed {
                s.apps_changed();
            }
        }));
    }

    pub(super) fn preload(&mut self) -> bool {
        if self.ahead.done || self.hidden {
            return false;
        }
        self.ahead.done = true;
        self.read_ahead(true);
        false
    }

    fn read_ahead(&mut self, first: bool) {
        self.ahead.stale = false;
        #[cfg(test)]
        {
            let _ = first;
            self.ahead.count += 1;
        }
        #[cfg(not(test))]
        {
            super::pages::installed::installed_opened(self);
            if first {
                plugin_page::opened_by_itself(self);
                super::pages::sources_page::sources_opened(self);
            }
            if let Some(h) = self.hosted.as_mut() {
                h.preload();
            }
        }
    }

    pub(super) fn apps_changed(&mut self) {
        if !self.ahead.done {
            return;
        }
        if self.hidden {
            self.ahead.stale = true;
            return;
        }
        self.read_ahead(false);
    }

    pub(super) fn back_in_sight(&mut self) -> bool {
        let was_hidden = self.hidden;
        self.hidden = false;
        super::debian::look_again(self);
        if self.view == View::Plugins {
            plugin_page::opened(self);
        }
        if self.ahead.stale {
            self.read_ahead(false);
        }
        was_hidden
    }

    pub(super) fn check_system(&mut self) {
        update_page::refresh_off(self);
        updates::trindle_waiting(self.then(|s: &mut Store, v| s.trindle_waiting = v));
        updates::debian_upgradable(self.then(|s: &mut Store, list| s.debian = list));
        if !self.lists_fetched && self.online && !self.upd.off {
            self.lists_fetched = true;
            let f = self.then(|s: &mut Store, res: Result<(), String>| {
                if update_page::check::lists_fetched(s, res, false) {
                    s.check_system();
                }
            });
            updates::refresh_lists_if_stale(f);
        }
        self.check_firmware();
        if !self.firmware_fetched && self.online && !self.upd.off {
            self.firmware_fetched = true;
            let f = self.then(|s: &mut Store, ()| s.check_firmware());
            firmware::refresh_if_stale(move || f(()));
        }
    }

    fn check_firmware(&mut self) {
        firmware::waiting(self.then(|s: &mut Store, list| s.firmware = list));
    }

    pub(super) fn waiting_updates(&self) -> usize {
        update_page::counts(self).0
    }

    pub(super) fn notice_updating(&mut self) -> bool {
        let other = crate::common::updating::other();
        if other == self.other {
            return false;
        }
        self.other = other;
        if other.is_none() && self.view == View::Updates {
            update_page::check::looked_again(self);
        }
        true
    }
}
