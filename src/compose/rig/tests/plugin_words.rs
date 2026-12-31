//! A plugin's words (trindle_type_v1) are typed only for Trindle's own panel program, and only where an expansion could be.

use crate::rig::{alone, Rig};
use crate::state::ClientState;

#[test]
fn only_the_panel_program_has_words_typed_and_only_into_a_window_that_may_take_them() {
    alone("rig::tests::plugin_words::only_the_panel_program_has_words_typed_and_only_into_a_window_that_may_take_them", |dir| {
        let mut rig = Rig::new(dir);
        let app = rig.join(ClientState::default());
        let panel = rig.join(ClientState { ours: true, ..ClientState::default() });
        assert!(!rig.asks_for_words(panel, "early"), "words were typed with no window to take them");
        rig.window(app, false);
        rig.onto_the_window_in_front();

        assert!(rig.asks_for_words(panel, "Grüße, 東京"));
        assert_eq!(rig.typed(app), "Grüße, 東京", "the window did not read the words as they were given");

        let root = rig.join(ClientState { from_root: true, ..ClientState::default() });
        let boxed = rig.boxed();
        assert!(rig.sees_typing(panel), "the panel program was not offered the way");
        let later = rig.join(ClientState { panel_program: true, ..ClientState::default() });
        assert!(rig.sees_typing(later) && rig.asks_for_words(later, "!"), "the panel program's later connection was not offered the way");
        for stranger in [app, root, boxed] {
            assert!(!rig.sees_typing(stranger), "a program that is not the panel program was offered the way");
            assert!(!rig.asks_for_words(stranger, " stranger"), "a program that is not the panel program had words typed");
        }
        for bad in ["", "ls\n", "a\tb", "\u{1b}", "back\u{8}", "hidden\u{202e}"] {
            assert!(!rig.asks_for_words(panel, bad), "{bad:?} was typed");
        }

        rig.state.lock_for_rig();
        assert!(!rig.asks_for_words(panel, " locked"), "words were typed on the lock screen");
        rig.state.unlock_for_rig();
        rig.onto_the_window_in_front();

        rig.password_box(app);
        assert!(!rig.asks_for_words(panel, " secret"), "words were typed into a password box");
        assert_eq!(rig.typed(app), "Grüße, 東京!", "something refused reached the window");
    });
}

#[test]
fn a_panel_that_lets_go_of_the_keyboard_while_still_shown_gives_it_back_to_the_window() {
    use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_shell_v1::Layer as On;
    alone("rig::tests::plugin_words::a_panel_that_lets_go_of_the_keyboard_while_still_shown_gives_it_back_to_the_window", |dir| {
        let mut rig = Rig::new(dir);
        let app = rig.join(ClientState::default());
        rig.window(app, false);
        rig.onto_the_window_in_front();
        rig.key_by_hand(crate::rig::KEY_A);
        assert_eq!(rig.typed(app), "a");
        let other = rig.join(ClientState::default());
        rig.panel_that_lets_go(other, "org.example.button", On::Overlay, |rig| {
            rig.key_by_hand(crate::rig::KEY_A);
            assert_eq!(rig.typed(app), "a", "a panel holding the keyboard let a key through to the window");
        });
        rig.key_by_hand(crate::rig::KEY_A);
        assert_eq!(rig.typed(app), "aa", "the keyboard stayed with a panel that had let go of it");
        let panel = rig.join(ClientState { ours: true, ..ClientState::default() });
        assert!(rig.asks_for_words(panel, " said"), "a plugin's words were refused after the button let go");
        assert_eq!(rig.typed(app), "aa said");
    });
}
