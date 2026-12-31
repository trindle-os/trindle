//! The code the three programs share, so a setting or a message means the same in each.

#[macro_use]
#[path = "said.rs"]
pub mod said;

pub(crate) use trindle_toolkit as toolkit;
pub(crate) use trindle_toolkit::common::sheet;

pub struct Words;

impl trindle_toolkit::host::Host for Words {
    fn words(&self) -> &'static [(&'static str, &'static str)] {
        include!(concat!(env!("OUT_DIR"), "/english.rs"))
    }

    fn language(&self) -> Option<String> {
        Some(files::setting("language")).filter(|s| !s.trim().is_empty())
    }
}

#[cfg(test)]
extern "C" fn set_words() {
    trindle_toolkit::host::set(&Words);
}

#[cfg(test)]
#[used]
#[link_section = ".init_array"]
static TOOLKIT_HOST: extern "C" fn() = set_words;

#[cfg(test)]
#[path = "common/test_tmp.rs"]
mod test_tmp;

#[cfg(test)]
#[path = "common/test_clock.rs"]
mod test_clock;

#[cfg(test)]
#[allow(dead_code)]
#[path = "common/test_script.rs"]
mod test_script;

mod common {
    #[cfg(test)]
    pub(crate) use super::{test_clock, test_script, test_tmp};
    pub(crate) use super::{files, kit, words_list};
}

#[path = "common/boot.rs"]
pub mod boot;
#[path = "hands_record.rs"]
pub mod hands_record;
#[path = "common/clock.rs"]
pub mod clock;
#[path = "common/combos.rs"]
pub mod combos;
#[path = "common/controller_wire.rs"]
pub mod controller_wire;
#[path = "common/crash.rs"]
pub mod crash;
#[path = "common/files.rs"]
pub mod files;
#[path = "common/ring_or_bar.rs"]
pub mod ring_or_bar;
#[path = "common/in_use.rs"]
pub mod in_use;
#[path = "common/kit.rs"]
pub mod kit;
#[path = "common/levels.rs"]
pub mod levels;
#[path = "common/chip_pin.rs"]
pub mod chip_pin;
#[path = "common/luks_chip.rs"]
pub mod luks_chip;
#[path = "common/boot_record.rs"]
pub mod boot_record;
#[path = "common/boot_menu.rs"]
pub mod boot_menu;
#[path = "common/boot_measure.rs"]
pub mod boot_measure;
#[path = "common/phone_code.rs"]
pub mod phone_code;
#[path = "common/locked.rs"]
pub mod locked;
#[path = "common/lock_tries.rs"]
pub mod lock_tries;
#[path = "common/main_screen.rs"]
pub mod main_screen;
#[path = "common/pads.rs"]
pub mod pads;
#[path = "common/own_look.rs"]
pub mod own_look;
#[path = "common/person_only.rs"]
pub mod person_only;
#[path = "common/pin.rs"]
pub mod pin;
#[path = "common/pointer.rs"]
pub mod pointer;
#[path = "common/rotation.rs"]
pub mod rotation;
#[path = "common/remap.rs"]
pub mod remap;
#[path = "common/words_list.rs"]
pub mod words_list;
#[path = "common/restart.rs"]
pub mod restart;
#[path = "common/lid_state.rs"]
pub mod lid_state;
#[path = "common/ring_pulse.rs"]
pub mod ring_pulse;
#[path = "common/desktop_word.rs"]
pub mod desktop_word;
#[path = "common/box_name.rs"]
pub mod box_name;
#[path = "common/ring_said.rs"]
pub mod ring_said;
#[path = "common/sandbox.rs"]
pub mod sandbox;
#[path = "common/screen_scale.rs"]
pub mod screen_scale;
#[path = "common/summon.rs"]
pub mod summon;
#[path = "common/own_hands.rs"]
pub mod own_hands;
#[path = "common/x11_rooms.rs"]
pub mod x11_rooms;
#[path = "common/desktops.rs"]
pub mod desktops;
#[path = "common/touch_screens.rs"]
pub mod touch_screens;
#[path = "common/clipboard_from.rs"]
pub mod clipboard_from;
