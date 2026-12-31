//! Keyboard layout, alternate layout and Caps Lock behavior, keys and buttons changed, the keyboards and mice programs made, and the mouse and touchpad.

mod changed_keys;
mod devices;
mod layout;
mod mouse;
mod restart_keys;
#[cfg(test)]
pub(crate) use changed_keys::made_key;

use std::collections::HashMap;
use std::time::Duration;

use layout::{Chosen, Variants};

use crate::ring::tray::keyboard_button_on;
use crate::common::pointer::Pointer;
use crate::common::remap::Table;
use crate::plugins::shortcuts::Binding;
use crate::settings::ui::{group, headline, line, on, page, Kit, Msg, Page, Rounds, not_saved};
use crate::toolkit::t;
use crate::toolkit::widget::Node;

const KEYS_PAUSE: Duration = Duration::from_millis(900);

const CAPS_KEY: &str = "keyboard-caps";
const CLICKER: &str = "keyboard-clicker";
const PICK_WAIT: Duration = Duration::from_secs(10);
fn nothing_pressed() -> &'static str {
    t!("settings-keyboard-nothing-pressed")
}
fn not_told() -> &'static str {
    t!("settings-keyboard-not-told")
}

fn clicker_on() -> bool {
    crate::plugins::press_asks::clicker_on().unwrap_or(false)
}

fn said(kit: &mut Kit, key: &str, saved: std::io::Result<()>) -> bool {
    kit.settle(key, saved, not_saved()).is_some()
}

pub struct Keyboard {
    chosen: Chosen,
    variants: Variants,
    names: HashMap<String, String>,
    layouts: layout::Options,
    seconds: layout::Options,
    read: bool,
    pointer: Pointer,
    touchpad: bool,
    button: bool,
    clicker: bool,
    rounds: [u32; 3],
    plugin_keys: Vec<Binding>,
    restart_typed: Vec<(&'static str, String)>,
    typing: Rounds,
    table: Table,
    table_unread: Option<String>,
    typed: HashMap<usize, String>,
    picking: bool,
    pick_round: u32,
    devices: Vec<crate::common::remap::Listed>,
    allowed: Vec<String>,
    usb: Vec<crate::usbretry::Entry>,
}

impl Default for Keyboard {
    fn default() -> Self {
        Keyboard {
            chosen: Chosen::default(),
            variants: Variants::new(),
            names: HashMap::new(),
            layouts: layout::Options::default(),
            seconds: layout::Options::default(),
            read: false,
            pointer: Pointer::load(),
            touchpad: false,
            button: false,
            clicker: false,
            rounds: [0; 3],
            plugin_keys: Vec::new(),
            restart_typed: Vec::new(),
            typing: Rounds::default(),
            table: Table::default(),
            table_unread: None,
            typed: HashMap::new(),
            picking: false,
            pick_round: 0,
            devices: Vec::new(),
            allowed: Vec::new(),
            usb: Vec::new(),
        }
    }
}

impl Page for Keyboard {
    fn id(&self) -> &'static str {
        "keyboard"
    }
    fn title(&self) -> &'static str {
        t!("settings-keyboard-title")
    }
    fn icon(&self) -> &'static str {
        "input-keyboard-symbolic"
    }
    fn keywords(&self) -> &'static str {
        t!("settings-keyboard-keywords")
    }

    fn shown(&mut self, _kit: &mut Kit) {
        self.load();
    }

    fn conf_changed(&mut self, _kit: &mut Kit) {
        self.button = keyboard_button_on();
        self.clicker = clicker_on();
        self.pointer = Pointer::load();
    }

    fn intercept(&self, input: &crate::toolkit::input::Input) -> Option<Msg> {
        use crate::toolkit::input::Input;
        if !self.picking {
            return None;
        }
        match input {
            Input::Key { repeat: false, .. } | Input::Press { .. } => {
                let code = crate::toolkit::window::code_now();
                Some(on::<Keyboard>(move |me, k| me.picked(k, code)))
            }
            _ => None,
        }
    }

    fn view(&self, kit: &Kit) -> Node<Msg> {
        let mut items = Vec::new();
        if self.names.is_empty() {
            items.push(headline(t!("settings-keyboard-no-list")));
            items.push(group(t!("settings-keyboard-no-list-title")).icon("input-keyboard-symbolic")
                .rows(vec![line(t!("settings-keyboard-no-list-heading"))
                    .sub(t!("settings-keyboard-no-list-about")).node(kit)])
                .node(kit));
        } else {
            items.push(headline(self.tell()));
            items.extend(self.keyboard_cards(kit));
        }
        items.push(self.ring_card(kit));
        items.push(self.keys_card(kit));
        items.push(self.made_card(kit));
        items.extend(self.mouse_cards(kit));
        if !self.usb.is_empty() {
            items.push(self.usb_card(kit));
        }
        items.push(self.shortcuts_card(kit));
        items.push(self.restart_card(kit));
        if !self.plugin_keys.is_empty() {
            items.push(self.plugin_keys_card(kit));
        }
        page(kit, self.title(), self.help(), items)
    }
}

#[cfg(test)]
impl Keyboard {
    pub(crate) fn made_up() -> Keyboard {
        let all: Vec<(String, String)> = [("gb", "English (UK)"), ("fr", "French"), ("de", "German")]
            .iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        let mut table = Table::read("Caps Lock = Escape tapped, Ctrl held\nBack Button on \"Logitech MX Master 3\" = Ctrl+C\nF1 = H, E, L, P\n");
        table.set_swap("alt-super", true);
        let device = |made: bool, id: Option<&str>, name: &str| crate::common::remap::Listed { made, id: id.map(str::to_string), name: name.into() };
        let devices = vec![device(false, None, "AT Translated Set 2 keyboard"), device(false, None, "Logitech MX Master 3"),
                           device(true, Some("0FAC:0ADE"), "keyd virtual keyboard"), device(true, Some("2333:6666"), "ydotoold virtual device")];
        Keyboard { chosen: Chosen { first: "gb".into(), second: "fr".into(), ..Chosen::default() },
                   names: all.iter().cloned().collect(), layouts: layout::Options::of(all.clone()),
                   seconds: layout::Options::seconds(&all), read: true, touchpad: true, table, devices,
                   allowed: vec!["0FAC:0ADE".into()], ..Keyboard::default() }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn the_layout_lists_are_shared_by_each_drawing_not_copied() {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let kit = Kit::new(events, asks, None, None);
        let me = Keyboard::made_up();
        let cards = me.keyboard_cards(&kit);
        assert_eq!(me.layouts.strong(), 2, "the first layout's list is the kept one");
        assert_eq!(me.seconds.strong(), 2, "the second layout's list is the kept one");
        drop(cards);
        assert_eq!(me.layouts.strong(), 1);
    }

    #[test]
    fn the_key_names_are_made_once_in_the_order_of_their_codes() {
        let names = changed_keys::key_names();
        assert!(std::ptr::eq(names, changed_keys::key_names()));
        assert!(names.iter().zip(crate::common::remap::named()).all(|(w, (c, _))| *w == crate::common::remap::shown(c)));
    }

    #[test]
    fn the_clicking_aid_says_why_it_cannot_change_outside_the_desktop() {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let kit = Kit::new(events, asks, None, None);
        let line = Keyboard::made_up().clicker_line(&kit);
        let why = t!("settings-common-desktop-only");
        assert!(line.said().iter().any(|w| w == why), "{:?}", line.said());
        fn switch_off(n: &Node<Msg>) -> Option<bool> {
            if let crate::toolkit::widget::What::Switch { .. } = &n.what {
                return Some(n.off);
            }
            n.items().iter().find_map(switch_off)
        }
        assert_eq!(switch_off(&line), Some(true), "the clicking aid's switch could be pressed");
    }

    #[test]
    fn no_line_under_a_keyboard_or_mouse_control_explains_it() {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let kit = Kit::new(events, asks, None, None);
        let said = Keyboard::made_up().view(&kit).said().join("|");
        for old in [
            "On every keyboard and mouse.",
            "Press it, or choose it from the list.",
            "Trusted like a keyboard or mouse you plug in.",
            "It can type and play, but it can\'t press protected buttons.",
            "Press Alt and Shift together to switch between the two.",
            "Such as Ctrl or Escape.",
            "Opens a keyboard on the screen.",
            "How far a page moves for each turn of the wheel.",
            "The page moves with the wheel, as on a phone.",
            "Swaps the left and right buttons.",
            "Clicks from a dwell or switch clicker count as your own.",
            "Type the keys, or leave it empty.",
            "Type the keys, such as Ctrl+Alt+Escape, or leave it empty.",
        ] {
            assert!(!said.contains(old), "{old} is still on the page");
        }
    }
    use super::mouse::times;
    use crate::common::pointer;
    use super::*;

    #[test]
    fn a_speed_is_written_with_the_languages_decimal_mark() {
        use crate::toolkit::lang::{english, with_catalogue, Bundle, Catalogue};
        let paces = [0.5, 1.0, 2.0];
        assert_eq!((times(1.5, &paces), times(1.0, &paces), times(0.75, &paces)), ("1.5\u{d7}".to_string(), "1\u{d7}".to_string(), "0.75\u{d7}".to_string()));
        with_catalogue(Catalogue::new(Bundle::from_text("xx", "kit-number-decimal = ,\n"), english()), || {
            assert_eq!((times(1.5, &paces), times(1.0, &paces), times(0.75, &paces)), ("1,5\u{d7}".to_string(), "1\u{d7}".to_string(), "0,75\u{d7}".to_string()));
        });
    }

    #[test]
    fn a_choice_that_could_not_be_kept_says_why() {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let mut kit = Kit::new(events.clone(), asks, None, None);
        assert!(!said(&mut kit, pointer::TAP, Err(std::io::Error::from_raw_os_error(28))));
        assert_eq!(kit.said(pointer::TAP), Some(("Couldn't save it. The disk is full.", true)));
        assert!(said(&mut kit, pointer::TAP, Ok(())));
        assert_eq!(kit.said(pointer::TAP), None);
    }

    #[test]
    fn the_top_sentences_are_joined_by_the_languages_own_word() {
        use crate::toolkit::lang::{english, with_catalogue, Bundle, Catalogue};
        let me = Keyboard::made_up();
        assert_eq!(me.tell(), "Typing in English (UK). Alt and Shift switch to French. 7 keys and buttons are changed.");
        let made_up = "common-sentences-next = { $before }|{ $next }\n";
        with_catalogue(Catalogue::new(Bundle::from_text("xx", made_up), english()), || {
            assert_eq!(me.tell(), "Typing in English (UK).|Alt and Shift switch to French.|7 keys and buttons are changed.");
        });
    }
}
