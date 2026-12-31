//! Root's question, as Pocketkey's "Allow this change?" is, takes the person's own hands alone (lock.rs, `press_on_question`).

use crate::rig::*;
use crate::state::ClientState;

const NONE: [u32; 0] = [];

fn pocketkeys_box(rig: &mut Rig) -> usize {
    let root = rig.join(ClientState { from_root: true, ..ClientState::default() });
    let (w, h) = rig.screen_size();
    rig.panel_sized(root, "trindle-pocketkey", On::Overlay, w, h, KeyboardInteractivity::Exclusive);
    assert_eq!(rig.keys_with().as_deref(), Some("trindle-pocketkey"), "the box did not have the keys");
    root
}

#[test]
fn only_the_persons_own_keyboard_and_mouse_press_pocketkeys_box() {
    alone("rig::tests::real_hands::only_the_persons_own_keyboard_and_mouse_press_pocketkeys_box", |dir| {
        use crate::own_helpers::{kept_at, Helper};
        use crate::own_helpers_set::switch;
        let mut rig = Rig::new(dir);
        let panel_program = rig.join(ClientState { ours: true, ..ClientState::default() });
        let helper = rig.join(ClientState::default());
        rig.flow_from_the_catalogue();
        let flow = rig.maker(Some(crate::sandbox::CONTROL), Some(crate::own_hands::FLOW));
        let plugin = rig.maker(Some(crate::sandbox::CONTROL), Some("org.example.plugin"));
        let root = pocketkeys_box(&mut rig);
        kept_at(&dir.join("home/.local/state/trindle/own-helpers"), || {
            crate::hands_kept::set_clicker(true);
            switch(Helper::Keyboard, true, true).unwrap();
            rig.move_by_hand(0.5, 0.5);
            rig.made_key(&plugin, KEY_A);
            rig.made_click(&plugin);
            rig.made_key(&flow, KEY_A);
            rig.made_click(&flow);
            rig.made_up_key(KEY_A);
            rig.made_up_click();
            rig.on_screen_key(helper, KEY_A);
            rig.key_by_a_program(KEY_A);
            rig.click_by_a_program();
            rig.key_by_an_allowed_program(KEY_A);
            rig.click_by_an_allowed_program(0.5, 0.5);
            for pressed in [true, false] {
                rig.state.pad_press(BTN_LEFT, pressed);
                rig.state.pad_press(KEY_A, pressed);
            }
            rig.click_through_no_door();
            assert!(!rig.asks_for_words(panel_program, "yes"), "a plugin's words were typed into the box");
            assert_eq!(rig.pressed(root), NONE, "a key no plugged-in keyboard pressed reached the box");
            assert_eq!(rig.clicked(root), NONE, "a click no plugged-in mouse made reached the box");
            for mover in [&plugin, &flow, &crate::virtual_input::Maker::default()] {
                rig.made_move(mover, 0.4, 0.4);
                rig.click_by_hand();
            }
            rig.click_by_an_allowed_program(0.45, 0.45);
            rig.click_by_hand();
            assert_eq!(rig.clicked(root), NONE, "a real click after a move no plugged-in mouse made reached the box");
            rig.move_by_hand(0.5, 0.5);
            rig.click_by_hand();
            rig.key_by_hand(KEY_A);
            assert_eq!(rig.clicked(root), [BTN_LEFT], "the person's own click did not reach the box");
            assert_eq!(rig.pressed(root), [KEY_A], "the person's own key did not reach the box");
            assert!(rig.state.plugged.kept.is_empty(), "a release was left waiting");
        });
    });
}

#[test]
fn a_strangers_panel_by_the_boxs_name_is_no_question() {
    alone("rig::tests::real_hands::a_strangers_panel_by_the_boxs_name_is_no_question", |dir| {
        let mut rig = Rig::new(dir);
        let stranger = rig.join(ClientState::default());
        let (w, h) = rig.screen_size();
        rig.panel_sized(stranger, "trindle-pocketkey", On::Overlay, w, h, KeyboardInteractivity::Exclusive);
        rig.click_by_an_allowed_program(0.5, 0.5);
        rig.key_by_an_allowed_program(KEY_A);
        assert_eq!(rig.clicked(stranger), [BTN_LEFT], "an allowed program's click was kept from an ordinary panel");
        assert_eq!(rig.pressed(stranger), [KEY_A], "an allowed program's key was kept from an ordinary panel");
    });
}
