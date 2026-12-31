//! Keyboard.

use super::{Keyboard, CAPS_KEY, CLICKER, said};
use super::layout::{caps, Change, Options};
use crate::common::files::set_setting;
use crate::common::pointer::{self};
use crate::settings::ui::{group, line, on, Kit, Msg, not_saved};
use crate::plugins::press_asks::{self, Steers};
use crate::toolkit::t;
use crate::toolkit::widget::{switch, Node};

impl Keyboard {
    pub(super) fn switch_line(kit: &Kit, key: &'static str, on_now: bool, title: &str) -> Node<Msg> {
        line(title).key(key)
            .control(switch(on_now, title, move |b| {
                on::<Keyboard>(move |me, k| {
                    me.flag(key, b);
                    if !apply(k, key, if b { "yes" } else { "no" }) {
                        me.flag(key, !b);
                    }
                })
            }))
            .node(kit)
    }

    fn flag(&mut self, key: &str, b: bool) {
        let p = &mut self.pointer;
        match key {
            pointer::MOUSE_NATURAL => p.mouse_natural = b,
            pointer::LEFT_HANDED => p.left_handed = b,
            pointer::TAP => p.tap = b,
            pointer::TAP_DRAG => p.tap_drag = b,
            pointer::TOUCHPAD_NATURAL => p.touchpad_natural = b,
            pointer::QUIET_TYPING => p.quiet_typing = b,
            _ => {}
        }
    }

    pub(super) fn usb_card(&self, kit: &Kit) -> Node<Msg> {
        let rows = self.usb.iter().map(|e| line(e.words()).node(kit)).collect();
        group(t!("settings-keyboard-usb-title")).icon("input-keyboard-symbolic")
            .rows(rows)
            .node(kit)
    }

    pub(crate) fn keyboard_button(&mut self, kit: &mut Kit, b: bool) {
        if !crate::toolkit::window::persons_own(crate::common::person_only::KEYBOARD) {
            return;
        }
        if b {
            return crate::settings::ui::guarded::<Keyboard>(kit, crate::common::password_ask::Guard::OnScreenKeyboard, "", BUTTON, |me, k| me.button_set(k, true));
        }
        self.button_set(kit, false);
    }

    fn button_set(&mut self, kit: &mut Kit, b: bool) {
        if kit.settle(BUTTON, set_keyboard_button(b, true), not_saved()).is_some() {
            self.button = b;
        }
    }

    pub(crate) fn clicking_helper(&mut self, kit: &mut Kit, b: bool) {
        if !crate::toolkit::window::persons_own(crate::common::person_only::CLICKER) {
            return;
        }
        if b {
            return self.clicker_on_asked(kit);
        }
        let Some(now) = kit.settle_quietly(CLICKER, switch_off_clicker(), not_saved()) else { return };
        self.clicker = now;
        let back = kit.then::<Keyboard, Result<(), String>>(|_, k, kept| {
            k.settle(CLICKER, kept, not_saved());
        });
        crate::settings::ui::admin_run(&press_asks::keep_words(press_asks::CLICKING_HELPER, None, false), back);
    }

    fn clicker_on_asked(&mut self, kit: &mut Kit) {
        let first = crate::toolkit::window::press_now().ok_or_else(not_switched).and_then(|serial| {
            if !press_asks::clicker_asks_first()? {
                return Ok((None, Steers::Waiting));
            }
            match press_asks::ask_clicker(serial, true)? {
                Steers::No => Err(not_switched()),
                now => Ok((Some(serial), now)),
            }
        });
        let Some((serial, now)) = kit.settle_quietly(CLICKER, first, not_saved()) else { return };
        if now == Steers::Yes {
            self.clicker = true;
            return;
        }
        let back = kit.then::<Keyboard, Result<(), String>>(move |me, k, kept| me.clicker_kept(k, serial, kept));
        crate::settings::ui::admin_run(&press_asks::keep_words(press_asks::CLICKING_HELPER, None, true), back);
    }

    fn clicker_kept(&mut self, kit: &mut Kit, serial: Option<u32>, kept: Result<(), String>) {
        if let Err(why) = kept {
            if serial.is_some() {
                let _ = press_asks::drop_clicker_wait();
            }
            return kit.say(CLICKER, &crate::common::password_ask::said(why), false, false);
        }
        self.clicker = serial.is_some_and(|s| matches!(press_asks::ask_clicker(s, true), Ok(Steers::Yes)));
        if !self.clicker {
            kit.say(CLICKER, t!("settings-games-sound-next-login"), true, true);
        }
    }

    pub(super) fn ring_card(&self, kit: &Kit) -> Node<Msg> {
        let c = &self.chosen;
        let caps = Options::of(caps().iter().map(|(v, l)| (v.to_string(), l.to_string())));
        group(t!("settings-keyboard-other-title")).icon("input-keyboard-symbolic")
            .rows(vec![
                line(t!("settings-keyboard-caps-acts-as")).key(CAPS_KEY)
                    .control(Self::pick(CAPS_KEY, &caps, &c.caps, t!("settings-keyboard-caps-acts-as"), Change::Caps)).node(kit),
                line(crate::common::t_ring_or_bar!(t!("settings-keyboard-ring-button"), t!("settings-keyboard-ring-button-bar"))).key(BUTTON)
                    .control(switch(self.button, crate::common::t_ring_or_bar!(t!("settings-keyboard-ring-button"), t!("settings-keyboard-ring-button-bar")), |b| on::<Keyboard>(move |me, k| me.keyboard_button(k, b))))
                    .node(kit),
            ])
            .node(kit)
    }
}

const BUTTON: &str = "keyboard-button";

fn set_keyboard_button(on: bool, own: bool) -> std::io::Result<()> {
    use crate::common::own_helpers::Helper;
    use crate::common::own_helpers_set;
    let mark = |on: bool| own_helpers_set::switch(Helper::Keyboard, on, own);
    mark(on)?;
    if let Err(e) = set_setting("keyboard_button", if on { "on" } else { "off" }) {
        return Err(match (on, mark(false)) {
            (true, Err(undo)) => std::io::Error::new(e.kind(), t!("settings-keyboard-button-and-mark", error = e.to_string(), undo = undo.to_string())),
            _ => e,
        });
    }
    Ok(())
}

fn not_switched() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::PermissionDenied, "not switched")
}

fn switch_off_clicker() -> std::io::Result<bool> {
    let serial = crate::toolkit::window::press_now().ok_or_else(not_switched)?;
    match press_asks::ask_clicker(serial, false)? {
        Steers::No => Ok(false),
        _ => Err(not_switched()),
    }
}

fn apply(kit: &mut Kit, key: &str, value: &str) -> bool {
    said(kit, key, set_setting(key, value))
}

#[cfg(test)]
mod password_tests {
    use super::*;
    use crate::common::own_helpers::{allowed_devices, kept_at, on as marked, Helper};
    use crate::common::password_ask::{self, Guard};
    use crate::settings::ui::stand::Stand;
    use crate::toolkit::window::{with_named, with_press};

    #[test]
    fn input_counts_as_the_persons_only_once_the_password_is_given() {
        let Some(home) = crate::common::scratch_home::inside() else {
            return crate::common::scratch_home::rerun(module_path!(), "input_counts_as_the_persons_only_once_the_password_is_given");
        };
        kept_at(&home.join("own-helpers"), || {
            let mut s = Stand::new(Box::new(Keyboard::made_up()));
            let own = |s: &mut Stand, f: &dyn Fn(&mut Keyboard, &mut Kit)| with_named(true, Some(7), || with_press(Some(7), || s.page::<Keyboard, _>(|me, k| f(me, k))));
            let ((), asked) = password_ask::refused(|| own(&mut s, &|me, k| me.keyboard_button(k, true)));
            s.turn();
            assert_eq!((asked, marked(Helper::Keyboard)), (vec![(Guard::OnScreenKeyboard, String::new())], false), "the keyboard counted with the password box closed");
            assert_eq!(s.red(BUTTON).as_deref(), Some("Password not given"));
            let ((), asked) = password_ask::given(|| own(&mut s, &|me, k| me.keyboard_button(k, true)));
            s.turn();
            assert_eq!((asked.len(), marked(Helper::Keyboard)), (1, true));
            let ((), asked) = password_ask::given(|| own(&mut s, &|me, k| me.keyboard_button(k, false)));
            s.turn();
            assert_eq!((asked.len(), marked(Helper::Keyboard)), (0, false), "off asked for the password");
            let (id, name) = ("0FAC:0ADE", "keyd virtual keyboard");
            let ((), asked) = password_ask::refused(|| own(&mut s, &|me, k| me.allow_made(k, id.into(), name, true)));
            s.turn();
            assert_eq!(asked, [(Guard::MadeInput, format!("{id} {name}"))]);
            assert!(allowed_devices().is_empty(), "a made-up device counted with the password box closed");
            let ((), asked) = password_ask::given(|| own(&mut s, &|me, k| me.allow_made(k, id.into(), name, true)));
            s.turn();
            assert_eq!((asked.len(), allowed_devices()), (1, vec![id.to_string()]));
        });
    }
}

#[cfg(test)]
mod clicker_tests {
    use super::*;
    use crate::common::own_helpers::{kept_at, record};
    use crate::common::password_ask;
    use crate::plugins::press_asks::stand::{self, Stood};
    use crate::settings::ui::stand::Stand;
    use crate::toolkit::window::{with_named, with_press};

    fn pressed(version: u32, given: bool) -> (Stood, bool, Option<String>) {
        let mut seen = None;
        let stood = stand::standing(version, || {
            let mut s = Stand::new(Box::new(Keyboard::made_up()));
            let press = || with_named(true, Some(7), || with_press(Some(7), || s.page::<Keyboard, _>(|me, k| me.clicking_helper(k, true))));
            drop(if given { password_ask::given(press) } else { password_ask::refused(press) });
            s.turn();
            seen = Some((s.page::<Keyboard, _>(|me, _| me.clicker), s.red(CLICKER), s.settings.kit.said(CLICKER).map(|(w, _)| w.to_string())));
        });
        let (switch, red, said) = seen.unwrap_or_default();
        (stood, switch, red.or(said))
    }

    #[test]
    fn the_clicking_aid_is_on_only_once_the_password_is_given() {
        let dir = crate::common::files::private_temp("clicker-ask").unwrap();
        let at = dir.join("record");
        kept_at(&at, || {
            let (stood, switch, said) = pressed(8, false);
            assert_eq!((stood.sent, stood.clicker, stood.on_while_asked), (vec!["on", "drop"], false, false), "refused");
            assert_eq!((switch, said.as_deref(), record().clicker), (false, Some("Password not given"), false));
            let (stood, switch, said) = pressed(7, false);
            assert_eq!((stood.sent, stood.clicker, switch), (Vec::new(), false, false), "an older compositor was asked");
            assert_eq!(said.as_deref(), Some("Password not given"));
            let (stood, switch, said) = pressed(7, true);
            assert_eq!((stood.sent, stood.clicker, switch, record().clicker), (Vec::new(), false, false, true), "an older compositor was asked");
            assert_eq!(said.as_deref(), Some("On from the next login"));
        });
        std::fs::remove_file(&at).unwrap();
        kept_at(&at, || {
            let (stood, switch, said) = pressed(8, true);
            assert_eq!((stood.sent, stood.clicker, stood.on_while_asked), (vec!["on", "on"], true, false), "given");
            assert_eq!((switch, said, record().clicker), (true, None, true));
        });
        std::fs::remove_dir_all(dir).unwrap();
    }
}
