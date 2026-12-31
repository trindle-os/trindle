//! A menu panel closes when anything else is pressed.

#[cfg(test)]
use crate::rig::*;

#[test]
fn a_menu_panel_has_the_keys_and_loses_them_to_a_press_on_the_desktop_or_a_window_but_not_on_itself() {
    alone("rig::tests::menu_panels::a_menu_panel_has_the_keys_and_loses_them_to_a_press_on_the_desktop_or_a_window_but_not_on_itself", |dir| {
        let menu = crate::trusted::MENUS[0];
        let mut rig = Rig::new(dir);
        let owner = rig.join(ClientState::default());
        rig.panel_sized(owner, menu, On::Overlay, 200, 40, KeyboardInteractivity::Exclusive);
        assert_eq!(rig.keys_with().as_deref(), Some(menu), "the menu did not take the keys when it opened");
        rig.move_by_hand(0.5, 0.5);
        rig.click_by_hand();
        assert_eq!(rig.keys_with().as_deref(), Some(menu), "a press on the menu itself took its keys away");
        rig.move_by_hand(0.02, 0.02);
        rig.click_by_hand();
        assert_ne!(rig.keys_with().as_deref(), Some(menu), "a press on the empty desktop left the menu holding the keys");
    });
}

#[test]
fn a_press_on_a_window_takes_the_keys_from_a_menu_panel() {
    alone("rig::tests::menu_panels::a_press_on_a_window_takes_the_keys_from_a_menu_panel", |dir| {
        let menu = crate::trusted::MENUS[0];
        let mut rig = Rig::new(dir);
        let who = rig.join(ClientState::default());
        let owner = rig.join(ClientState::default());
        rig.window(who, false);
        rig.panel_sized(owner, menu, On::Overlay, 200, 40, KeyboardInteractivity::Exclusive);
        assert_eq!(rig.keys_with().as_deref(), Some(menu));
        rig.move_by_hand(0.5, 0.4);
        rig.click_by_hand();
        assert!(rig.has_keyboard(who), "the clicked window did not get the keyboard from the menu");
    });
}

#[test]
fn only_the_floating_menu_is_named_a_menu_panel_and_its_program_gives_it_that_name() {
    let text = include_str!("../../../ring/float/menu.rs");
    for name in crate::trusted::MENUS {
        assert!(text.contains(&format!("NAME: &str = \"{name}\"")), "{name} is not the name the floating menu gives its panel");
    }
}
