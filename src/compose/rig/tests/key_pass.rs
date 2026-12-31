//! A command the person's own key starts is handed a token to bring a window forward with, so a window already open behind another comes to the front at the place asked for.

#[cfg(test)]
use crate::rig::*;

fn front_and_keys(rig: &mut Rig, who: usize, surface: &wayland_client::protocol::wl_surface::WlSurface) -> (bool, bool) {
    let server = rig.server_side(who, surface);
    let window = rig.state.window_for_surface(&server).expect("the window");
    let top = rig.state.space.elements().last().cloned().expect("a window");
    (top == window, window.is_active())
}

#[test]
fn the_persons_own_key_hands_its_command_a_token_that_brings_a_window_forward() {
    alone("rig::tests::key_pass::the_persons_own_key_hands_its_command_a_token_that_brings_a_window_forward", |dir| {
        let mut rig = Rig::new(dir);
        rig.bind_the_screen_reader();
        let apps = rig.join(ClientState::default());
        let other = rig.join(ClientState::default());
        let behind = rig.window(apps, false);
        let hidden = rig.window(apps, false);
        let front = rig.window(other, false);
        assert_eq!(front_and_keys(&mut rig, other, &front), (true, true));

        rig.made_up_key(KEY_F7);
        assert_eq!(rig.passes_given(), ["unsaid"], "a made-up key's command was handed a token");

        rig.key_by_hand(KEY_F7);
        let pass = rig.passes_given()[1].clone();
        assert_ne!(pass, "unsaid", "the person's own key handed its command no token to come forward with");
        rig.come_forward(apps, &behind, &pass);
        assert_eq!(front_and_keys(&mut rig, apps, &behind), (true, true), "the window behind stayed behind");

        rig.put_away(&hidden);
        rig.key_by_hand(KEY_F6);
        let pass = rig.passes_given()[2].clone();
        hidden.commit();
        rig.come_forward(apps, &hidden, &pass);
        rig.show(apps, &hidden, 300, 200);
        assert_eq!(front_and_keys(&mut rig, apps, &hidden), (true, true), "the hidden window came back behind");
    });
}
