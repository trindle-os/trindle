// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! The lock screen as the rig's programs ask for it, and its unlocking.

use smithay::output::Output;

use super::*;

impl Rig {
    pub fn lock_screen(&mut self) -> usize {
        self.join(ClientState { lock_screen: true, ..ClientState::default() })
    }

    pub fn ask_lock(&mut self, who: usize) {
        let manager = self.programs[who].program.lock_manager.clone().expect("no lock manager");
        let qh = self.programs[who].queue.handle();
        self.programs[who].program.lock_object = Some(manager.lock(&qh, ()));
        self.pump();
    }

    pub fn screens_show_the_lock(&mut self) {
        let screens: Vec<Output> = self.state.space.outputs().cloned().collect();
        for output in &screens {
            self.state.lock_frame_shown(output);
        }
        self.pump();
    }

    pub fn lock_told(&self, who: usize) -> (bool, bool) {
        let p = &self.programs[who].program;
        (p.held, p.finished)
    }

    pub fn lock_by(&mut self, who: usize) {
        self.ask_lock(who);
        self.screens_show_the_lock();
        assert!(self.programs[who].program.held, "the lock did not hold");
    }

    pub fn lock_surfaces(&mut self, who: usize) {
        let p = &self.programs[who];
        let qh = p.queue.handle();
        let lock = p.program.lock_object.clone().expect("no lock");
        let compositor = p.program.compositor.as_ref().expect("the compositor's global");
        for output in &p.program.outputs {
            let surface = compositor.create_surface(&qh, ());
            let _ = lock.get_lock_surface(&surface, output, &qh, ());
        }
        self.pump();
    }

    pub fn count_says(&mut self, end: &mut UnixStream, words: &str) -> String {
        use std::io::{Read, Write};
        end.set_nonblocking(true).unwrap();
        end.write_all(format!("{words}\n").as_bytes()).unwrap();
        let mut said = Vec::new();
        self.until(Duration::from_millis(200), |_| {
            let mut buf = [0u8; 64];
            match end.read(&mut buf) {
                Ok(0) => true,
                Ok(n) => {
                    said.extend_from_slice(&buf[..n]);
                    said.ends_with(b"\n")
                }
                Err(_) => false,
            }
        });
        String::from_utf8(said).unwrap()
    }

    pub fn unlock_by(&mut self, who: usize) {
        self.programs[who].program.lock_object.take().expect("no lock").unlock_and_destroy();
        self.pump();
    }

    pub fn sees_unlock(&self, who: usize) -> bool {
        self.programs[who].program.unlock.is_some()
    }

    pub fn asks_to_unlock(&mut self, who: usize, pin: &str) -> Option<Result<(), String>> {
        let way = self.programs[who].program.unlock.clone()?;
        way.with_pin(pin.into());
        self.pump();
        self.programs[who].program.said.pop()
    }

    pub fn unlock_straight(&mut self, who: usize, pin: &str) -> Result<(), String> {
        use crate::protocols::unlock::UnlockHandler;
        let client = self.programs[who].client.clone();
        self.state.unlock_with_pin(&client, pin)
    }

    pub fn asks_for_words(&mut self, who: usize, words: &str) -> bool {
        let Some(way) = self.programs[who].program.typing.clone() else {
            use crate::protocols::typing::TypingHandler;
            let client = self.programs[who].client.clone();
            return self.state.type_words(&client, words);
        };
        way.words(words.into());
        self.pump();
        self.programs[who].program.words_typed.pop().expect("an answer to every words request")
    }

    pub fn keep_shortcuts(&mut self, who: usize, surface: &wl_surface::WlSurface) {
        let p = &self.programs[who];
        let qh = p.queue.handle();
        p.program.keep_keys.as_ref().expect("keeping shortcuts is offered").inhibit_shortcuts(surface, p.program.seat.as_ref().expect("the seat"), &qh, ());
        self.pump();
    }

    pub fn ask_next_layout(&mut self, who: usize) {
        self.programs[who].program.layouts.as_ref().expect("the layouts are offered").next();
        self.pump();
    }

    pub fn stop_layouts(&mut self, who: usize) {
        self.programs[who].program.layouts.take().expect("the layouts are offered").destroy();
        self.pump();
    }

    pub fn layouts_told(&self, who: usize) -> &[(Vec<String>, u32)] {
        &self.programs[who].program.layouts_told
    }

    pub fn keyboard_layouts(&mut self, names: &str) {
        use smithay::input::keyboard::XkbConfig;
        let keyboard = self.state.seat.get_keyboard().expect("the keyboard");
        keyboard.set_xkb_config(&mut self.state, XkbConfig { layout: names, ..XkbConfig::default() }).expect("the layouts are known");
    }

    pub fn sees_typing(&self, who: usize) -> bool {
        self.programs[who].program.typing.is_some()
    }

    pub fn lock_ended(&self, who: usize) -> bool {
        !self.state.is_locked() && self.programs[who].program.finished
    }
}
