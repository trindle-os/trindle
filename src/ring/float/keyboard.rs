//! When a floating button holds the keyboard.

use super::keys::next_holder;
use super::Io;
use crate::toolkit::window::Keys;

impl Io {
    pub(super) fn take_keyboard(&mut self) {
        let mut ids: Vec<String> = self.buttons.keys().cloned().collect();
        ids.sort();
        match next_holder(&ids, self.held.as_deref()) {
            Some(id) => self.focus_on(&id),
            None => self.leave(),
        }
    }

    pub(super) fn focus_on(&mut self, id: &str) {
        self.put_menu_away();
        if let Some(old) = self.held.replace(id.to_string()).filter(|old| old != id) {
            self.release(&old);
        }
        let Some(win) = self.buttons.get(id) else { return };
        win.window.set_keys(Keys::Always);
        win.change(|b| b.set_held(true));
    }

    pub(super) fn leave(&mut self) {
        if let Some(id) = self.held.take() {
            self.release(&id);
        }
    }

    pub(super) fn leave_from(&mut self, id: &str) {
        if self.held.as_deref() == Some(id) {
            self.leave();
        }
    }

    fn release(&mut self, id: &str) {
        let Some(win) = self.buttons.get(id) else { return };
        win.window.set_keys(Keys::Never);
        let mut moved = None;
        win.change(|b| {
            b.set_held(false);
            moved = b.take_moved();
        });
        if let Some(place) = moved {
            self.placed(id, place);
        }
    }
}
