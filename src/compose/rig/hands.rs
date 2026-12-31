// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! Keys, clicks and moves the rig makes, by hand or as a program would.

use smithay::backend::input::InputEvent;

use crate::virtual_input::{Absolute, Button, Did, Key, Maker, Scroll, Virtual};

use super::*;

impl Rig {
    pub fn clicker_carried(&mut self) -> (std::path::PathBuf, std::path::PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let (records, carried) = (self.dir.join("hands"), self.dir.join("hands-unconfirmed"));
        let mark = trindle_shared::hands_record::carry_mark(&carried, me());
        std::fs::create_dir_all(mark.parent().unwrap()).unwrap();
        std::fs::write(&mark, trindle_shared::hands_record::CARRY_TEXT).unwrap();
        std::fs::set_permissions(&mark, std::fs::Permissions::from_mode(0o644)).unwrap();
        crate::hands_kept::start_in(&records, &carried, me(), me());
        assert!(crate::hands_kept::carried() && !crate::hands_kept::clicker(), "root's mark was not taken up as a carry");
        (records, carried)
    }

    pub fn hands_record(&self, text: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let records = self.dir.join("hands");
        std::fs::create_dir_all(&records).unwrap();
        let record = trindle_shared::hands_record::path_in(&records, me());
        std::fs::write(&record, text).unwrap();
        std::fs::set_permissions(&record, std::fs::Permissions::from_mode(0o640)).unwrap();
        (records, record)
    }

    pub fn press(&mut self, key: Option<u32>) -> Did {
        let time = self.next_time();
        match key {
            Some(code) => Did::Key(Key { time, code, pressed: true }),
            None => Did::Button(Button { time, button: BTN_LEFT, pressed: true }),
        }
    }

    pub(super) fn next_time(&mut self) -> u32 {
        self.time += 20;
        self.time
    }

    pub fn key_by_hand(&mut self, code: u32) {
        for pressed in [true, false] {
            let event = Key { time: self.next_time(), code, pressed };
            self.state.process_input_event_windowed(InputEvent::<Virtual>::Keyboard { event }, SCREEN);
            self.pump();
        }
    }

    pub fn key_held_by_hand(&mut self, code: u32, held: u32) {
        let time = self.next_time();
        for (pressed, at) in [(true, time), (false, time + held)] {
            let event = Key { time: at, code, pressed };
            self.state.process_input_event_windowed(InputEvent::<Virtual>::Keyboard { event }, SCREEN);
            self.pump();
        }
        self.time = time + held;
    }

    pub fn key_by_hand_only(&mut self, code: u32, pressed: bool) {
        let event = Key { time: self.next_time(), code, pressed };
        self.state.process_input_event_windowed(InputEvent::<Virtual>::Keyboard { event }, SCREEN);
        self.pump();
    }

    pub fn button_by_hand_only(&mut self, button: u32, pressed: bool) {
        let event = Button { time: self.next_time(), button, pressed };
        self.state.process_input_event_windowed(InputEvent::<Virtual>::PointerButton { event }, SCREEN);
        self.pump();
    }

    pub fn button_by_hand(&mut self, button: u32) {
        for pressed in [true, false] {
            let event = Button { time: self.next_time(), button, pressed };
            self.state.process_input_event_windowed(InputEvent::<Virtual>::PointerButton { event }, SCREEN);
            self.pump();
        }
    }

    pub fn key_by_a_program(&mut self, code: u32) {
        for pressed in [true, false] {
            let event = Key { time: self.next_time(), code, pressed };
            self.state.by_a_program(|s| s.windowed_event(InputEvent::<Virtual>::Keyboard { event }, SCREEN));
            self.pump();
        }
    }

    pub fn key_by_unmarked_bluetooth(&mut self, code: u32) {
        for pressed in [true, false] {
            let event = Key { time: self.next_time(), code, pressed };
            self.state.unmarked_bluetooth_event(InputEvent::<Virtual>::Keyboard { event }, SCREEN);
            self.pump();
        }
    }

    pub fn click_by_unmarked_bluetooth(&mut self, x: f64, y: f64) {
        let event = Absolute { time: self.next_time(), x, y };
        self.state.unmarked_bluetooth_event(InputEvent::<Virtual>::PointerMotionAbsolute { event }, SCREEN);
        for pressed in [true, false] {
            let event = Button { time: self.next_time(), button: BTN_LEFT, pressed };
            self.state.unmarked_bluetooth_event(InputEvent::<Virtual>::PointerButton { event }, SCREEN);
            self.pump();
        }
    }

    pub fn click_by_a_program(&mut self) {
        for pressed in [true, false] {
            let event = Button { time: self.next_time(), button: BTN_LEFT, pressed };
            self.state.by_a_program(|s| s.windowed_event(InputEvent::<Virtual>::PointerButton { event }, SCREEN));
            self.pump();
        }
    }

    pub fn key_by_an_allowed_program(&mut self, code: u32) {
        for pressed in [true, false] {
            let event = Key { time: self.next_time(), code, pressed };
            self.state.allowed_made_event(InputEvent::<Virtual>::Keyboard { event }, SCREEN);
            self.pump();
        }
    }

    pub fn click_by_an_allowed_program(&mut self, x: f64, y: f64) {
        let event = Absolute { time: self.next_time(), x, y };
        self.state.allowed_made_event(InputEvent::<Virtual>::PointerMotionAbsolute { event }, SCREEN);
        for pressed in [true, false] {
            let event = Button { time: self.next_time(), button: BTN_LEFT, pressed };
            self.state.allowed_made_event(InputEvent::<Virtual>::PointerButton { event }, SCREEN);
            self.pump();
        }
    }

    pub fn change_keys(&mut self, lines: &str) {
        let file = self.dir.join("home/.config/trindle/remap.conf");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, lines).unwrap();
        self.state.keys_reread();
        self.pump();
    }

    pub fn made_up_key(&mut self, code: u32) {
        for pressed in [true, false] {
            let event = Key { time: self.next_time(), code, pressed };
            self.state.virtual_input(Maker { from_box: true, plugin: None }, Did::Key(event));
            self.pump();
        }
    }

    pub fn rest_by_hand(&mut self, x: f64, y: f64) {
        self.move_by_hand(x, y);
        self.time += crate::own_ring::SETTLE_MS;
        for _ in 0..crate::own_ring::SETTLE_INPUTS {
            self.move_by_hand(x, y);
        }
    }

    pub fn move_by_hand_at_once(&mut self, x: f64, y: f64) {
        self.time -= 19;
        self.move_by_hand(x, y);
    }

    pub fn move_by_hand(&mut self, x: f64, y: f64) {
        let event = Absolute { time: self.next_time(), x, y };
        self.state.process_input_event_windowed(InputEvent::<Virtual>::PointerMotionAbsolute { event }, SCREEN);
        self.pump();
    }

    pub fn made_up_move(&mut self, x: f64, y: f64) {
        let event = Absolute { time: self.next_time(), x, y };
        self.state.virtual_input(Maker::default(), Did::Absolute(event));
        self.pump();
    }

    pub fn click_by_hand(&mut self) {
        for pressed in [true, false] {
            let event = Button { time: self.next_time(), button: BTN_LEFT, pressed };
            self.state.process_input_event_windowed(InputEvent::<Virtual>::PointerButton { event }, SCREEN);
            self.pump();
        }
    }

    pub fn tap_by_hand(&mut self, x: f64, y: f64) {
        let event = Absolute { time: self.next_time(), x, y };
        self.state.process_input_event_windowed(InputEvent::<Virtual>::PointerMotionAbsolute { event }, SCREEN);
        let time = self.next_time();
        for pressed in [true, false] {
            let event = Button { time, button: BTN_LEFT, pressed };
            self.state.process_input_event_windowed(InputEvent::<Virtual>::PointerButton { event }, SCREEN);
        }
        self.pump();
    }

    pub fn scroll_by_hand(&mut self) {
        self.scroll_by_hand_toward(true);
    }

    pub fn scroll_by_hand_toward(&mut self, down: bool) {
        let way = if down { 1.0 } else { -1.0 };
        let event = Scroll { time: self.next_time(), source: smithay::backend::input::AxisSource::Wheel, amount: [0.0, 15.0 * way], v120: [None, Some(120.0 * way)], stopped: [false; 2] };
        self.state.process_input_event_windowed(InputEvent::<Virtual>::PointerAxis { event }, SCREEN);
        self.pump();
    }

    pub fn touchpad_scroll_by_hand(&mut self, across: f64, lifted: bool) {
        let amount = if lifted { [0.0, 0.0] } else { [across, 0.0] };
        let event = Scroll { time: self.next_time(), source: smithay::backend::input::AxisSource::Finger, amount, v120: [None; 2], stopped: [false, lifted] };
        self.state.process_input_event_windowed(InputEvent::<Virtual>::PointerAxis { event }, SCREEN);
        self.pump();
    }

    pub fn made_up_click(&mut self) {
        for pressed in [true, false] {
            let event = Button { time: self.next_time(), button: BTN_LEFT, pressed };
            self.state.virtual_input(Maker::default(), Did::Button(event));
            self.pump();
        }
    }

    pub fn move_by_hand_on(&mut self, screen: &str, x: f64, y: f64) {
        let event = Absolute { time: self.next_time(), x, y };
        self.state.process_input_event_windowed(InputEvent::<Virtual>::PointerMotionAbsolute { event }, screen);
        self.pump();
    }

    pub fn click_through_no_door(&mut self) {
        for pressed in [true, false] {
            let event = Button { time: self.next_time(), button: BTN_LEFT, pressed };
            self.state.windowed_event(InputEvent::<Virtual>::PointerButton { event }, SCREEN);
            self.pump();
        }
    }

    pub fn made_key(&mut self, maker: &Maker, code: u32) {
        for pressed in [true, false] {
            let event = Key { time: self.next_time(), code, pressed };
            self.state.virtual_input(maker.clone(), Did::Key(event));
            self.pump();
        }
    }

    pub fn made_key_up(&mut self, maker: &Maker, code: u32) {
        let event = Key { time: self.next_time(), code, pressed: false };
        self.state.virtual_input(maker.clone(), Did::Key(event));
        self.pump();
    }

    pub fn made_move(&mut self, maker: &Maker, x: f64, y: f64) {
        let event = Absolute { time: self.next_time(), x, y };
        self.state.virtual_input(maker.clone(), Did::Absolute(event));
        self.pump();
    }

    pub fn made_click(&mut self, maker: &Maker) {
        for pressed in [true, false] {
            let event = Button { time: self.next_time(), button: BTN_LEFT, pressed };
            self.state.virtual_input(maker.clone(), Did::Button(event));
            self.pump();
        }
    }
}

fn me() -> u32 {
    // SAFETY: getuid only reads this program's own user number.
    unsafe { libc::getuid() }
}
