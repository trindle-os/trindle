// The parts the Trindle Toolkit stands on, which are its own now and are used from here under their old names (trindle-toolkit, src/common).

pub use crate::toolkit::common::{eye, own_press, selection, sheet, shm, ui};
#[cfg(test)]
pub use crate::toolkit::common::source;
pub use trindle_shared::screen_scale::ORDINARY_UIDS;
pub const SESSION_CMD: &str = "/usr/bin/trindle-session";
pub mod input_counts;
pub mod installing;
pub mod handed;
pub mod hand_on;
pub mod host;
pub mod widest;
pub mod over_screen;
pub mod screen;
#[cfg(test)]
mod from_the_toolkit;
#[cfg(test)]
pub(crate) mod test_tmp;
#[cfg(test)]
pub(crate) mod test_clock;
#[cfg(test)]
pub(crate) mod cut_window;
#[cfg(test)]
mod test_program_tests;
#[cfg(test)]
pub mod scratch_home;
#[cfg(test)]
pub mod help_pages;
#[cfg(test)]
pub mod shipped_languages;
#[cfg(test)]
pub mod shipped_policy;
#[cfg(test)]
pub mod info_popup_tests;
#[cfg(test)]
mod xdnd_test;
#[cfg(test)]
mod xwm_test;
#[cfg(test)]
mod painted_in_every_theme;
pub mod no_tick;
pub mod icons;
mod one_motion;
pub mod unseen;
pub mod access;
pub mod afresh;
pub mod language_names;
pub mod live_language;
pub mod seccomp;
pub mod app_theme;
pub mod app_choice;
pub mod search_rank;
pub mod apps;
pub mod blank_icon;
pub mod mnemonic;
#[cfg(test)]
mod own_tests;
#[cfg(test)]
mod clock_guard_tests;
#[cfg(test)]
mod script_guard_tests;
#[cfg(test)]
pub(crate) mod test_script;
#[cfg(test)]
mod words_tests;
pub mod version;
#[cfg(test)]
pub(crate) mod version_tests;
pub use trindle_shared::ring_or_bar;
pub use trindle_shared::t_ring_or_bar;
#[cfg(test)]
mod ring_or_bar_tests;
#[cfg(test)]
mod american_tests;
pub mod audio;
pub mod autostart;
pub mod capture;
pub use trindle_shared::boot;
pub mod admin_words;
pub use trindle_shared::boot_menu;
pub mod charge;
pub mod games;
pub mod steam_files;
pub mod drive_leave;
pub mod driver;
pub mod firewall;
pub mod clipboard;
pub mod damaged;
pub use trindle_shared::clock;
pub use trindle_shared::combos;
pub mod key_list;
pub use trindle_shared::words_list;
pub mod copied;
pub mod compositor;
pub use trindle_shared::crash;
pub mod dconf;
pub mod flatpak_on;
pub mod gtk_look;
pub mod dns;
#[cfg(test)]
mod every_secret_has_an_eye;
pub mod faces;
pub mod favourites;
pub mod file_ask;
pub mod copies;
pub mod cups;
pub mod boxed_self;
pub mod kinds;
pub mod looks;
pub use trindle_shared::files;
pub mod filling;
pub use crate::toolkit::common::file_work::gentle;
#[cfg(test)]
mod gentle_guard;
pub mod hidden_drives;
pub mod keyfile;
pub mod graphics;
pub mod more;
pub mod no_driver;
pub use trindle_shared::summon;
pub mod expand;
pub mod float;
pub mod primary;
pub mod float_socket;
pub mod held;
pub use trindle_shared::in_use;
pub mod kept_order;
pub mod keyring_said;
#[cfg(test)]
mod never_asks_twice;
pub use trindle_shared::kit;
pub use trindle_shared::levels;
pub use trindle_shared::rotation;
pub use trindle_shared::locked;
pub use trindle_shared::main_screen;
pub mod look;
pub mod memory;
pub mod other_gpu;
pub mod missing_icons;
#[cfg(test)]
mod folder_colour;
#[cfg(test)]
mod apt_store;
#[cfg(test)]
mod no_old_name;
#[cfg(test)]
mod no_plugin_named;
#[cfg(test)]
mod only_the_catalogue;
#[cfg(test)]
pub mod needs;
#[cfg(test)]
mod never_written_over;
#[cfg(test)]
mod unreadable_kept;
#[cfg(test)]
mod no_waiting_on_a_name;
#[cfg(test)]
mod one_window;
#[cfg(test)]
mod keys_panels;
#[cfg(test)]
mod no_waiting_on_a_share;
#[cfg(test)]
mod no_obvious_tips;
#[cfg(test)]
mod no_private_names;
#[cfg(test)]
mod nothing_named_is_followed;
#[cfg(test)]
mod lists_are_named;
#[cfg(test)]
pub(crate) mod no_writing_in_place;
#[cfg(test)]
mod one_decoder;
#[cfg(test)]
mod redirects_stay_https;
#[cfg(test)]
mod save_is_a_word;
#[cfg(test)]
mod jobs_say_why;
#[cfg(test)]
mod red_for_good;
#[cfg(test)]
mod one_icon_per_action;
pub mod otheros;
pub mod outputs;
pub mod outside;
pub mod wire;
pub mod packs;
pub use trindle_shared::pin;
pub mod removal;
pub mod pocketkey;
pub use trindle_shared::own_hands;
pub mod own_helpers;
pub mod own_helpers_set;
pub use trindle_shared::person_only;
pub use trindle_shared::own_look;
pub use trindle_shared::pointer;
pub use trindle_shared::touch_screens;
pub mod password_ask;
pub mod refused;
pub mod renewed;
pub use trindle_shared::restart;
pub use trindle_shared::ring_pulse;
pub use trindle_shared::desktop_word;
pub use trindle_shared::ring_said;
pub use trindle_shared::remap;
pub use trindle_shared::pads;
pub use trindle_shared::controller_wire;
pub mod places;
pub mod plain;
pub mod bt_audio;
pub mod caller;
pub mod typed;
pub mod rfkill;
pub mod run;
pub use trindle_shared::sandbox;
pub mod sharing;
pub mod smb;
pub mod system_programs;
pub mod within;
pub mod snapshots;
pub mod snapshot_title;
pub mod home_snapshots;
pub mod on_demand;
pub mod screen_reader;
pub use trindle_shared::screen_scale;
pub use trindle_shared::lid_state;
pub mod key_enrolment;
pub mod auto_update;
pub mod security_updates;
pub mod tailscale;
pub mod update_checks;
pub mod zram;
pub mod remind;
pub mod restart_box;
pub mod stopping;
pub mod updating;
pub mod apt_choice;
pub mod apt_source;
pub mod mic_range;
pub mod sounds;
pub mod tip;
pub mod sources;
pub mod style;
pub mod themes;
pub mod volumes;
pub use trindle_shared::x11_rooms;
pub use trindle_shared::desktops;

pub fn thousands(n: u64) -> String {
    trindle_toolkit::lang::format::number(n as f64, 0)
}

pub fn online() -> bool {
    let read = |file: &str| std::fs::read_to_string(file).unwrap_or_default();
    way_out(&read("/proc/net/route"), &read("/proc/net/ipv6_route"))
}

fn way_out(v4: &str, v6: &str) -> bool {
    let old = v4.lines().skip(1).any(|l| l.split_whitespace().nth(1) == Some("00000000"));
    old || v6.lines().any(|l| {
        let cols: Vec<&str> = l.split_whitespace().collect();
        cols.len() >= 10 && cols[0].bytes().all(|b| b == b'0') && cols[1] == "00" && cols[9] != "lo"
    })
}

#[cfg(test)]
mod online_tests {
    use super::way_out;

    const HEAD: &str = "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n";
    const LO6: &str = "00000000000000000000000000000000 00 00000000000000000000000000000000 00 00000000000000000000000000000000 ffffffff 00000001 00000000 00200200       lo\n";

    #[test]
    fn a_route_to_everywhere_of_either_kind_is_a_way_out() {
        let v4 = format!("{HEAD}wlan0\t00000000\t0101A8C0\t0003\t0\t0\t600\t00000000\t0\t0\t0\nwlan0\t0001A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\t0\t0\t0\n");
        assert!(way_out(&v4, LO6));
        let local = format!("{HEAD}wlan0\t0001A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\t0\t0\t0\n");
        assert!(!way_out(&local, LO6), "a network with no way beyond itself");
        assert!(!way_out(HEAD, LO6), "the kernel's own route on lo leads nowhere");
        assert!(!way_out("", ""));
        let v6 = format!("{LO6}00000000000000000000000000000000 00 00000000000000000000000000000000 00 fe800000000000000000000000000001 00000064 00000002 00000000 00450003    wlan0\n");
        assert!(way_out(HEAD, &v6), "a network that gives only the new kind of address");
    }
}
