//! The keyboard's layouts told to a program that asked.

#[cfg(test)]
use crate::rig::*;

fn told(rig: &Rig, who: usize) -> (usize, Vec<String>, u32) {
    let all = rig.layouts_told(who);
    let (names, typing) = all.last().cloned().expect("it was told the layouts");
    (all.len(), names, typing)
}

#[test]
fn a_program_binding_is_told_the_layouts_and_again_only_when_they_change() {
    alone("rig::tests::layouts::a_program_binding_is_told_the_layouts_and_again_only_when_they_change", |dir| {
        let mut rig = Rig::new(dir);
        rig.keyboard_layouts("us,gb");
        rig.state.refresh_panel();
        let who = rig.join(ClientState::default());
        let (count, names, typing) = told(&rig, who);
        assert_eq!((count, names.len(), typing), (1, 2, 0), "a program binding was not told the two layouts at once");
        rig.state.refresh_panel();
        rig.state.refresh_panel();
        assert_eq!(told(&rig, who).0, 1, "the same layouts were told again");
        rig.keyboard_layouts("us,gb,de");
        rig.state.refresh_panel();
        rig.pump();
        let (count, names, _) = told(&rig, who);
        assert_eq!((count, names.len()), (2, 3), "a change of layouts was not told, whole");
    });
}

#[test]
fn the_next_layout_is_asked_for_and_the_first_comes_after_the_last() {
    alone("rig::tests::layouts::the_next_layout_is_asked_for_and_the_first_comes_after_the_last", |dir| {
        let mut rig = Rig::new(dir);
        rig.keyboard_layouts("us,gb,de");
        rig.state.refresh_panel();
        let who = rig.join(ClientState::default());
        let mut typing = Vec::new();
        for _ in 0..4 {
            rig.ask_next_layout(who);
            rig.state.refresh_panel();
            rig.pump();
            typing.push(told(&rig, who).2);
        }
        assert_eq!(typing, [1, 2, 0, 1], "the layouts did not go round");
    });
}

#[test]
fn a_program_that_stopped_asking_is_told_nothing_more() {
    alone("rig::tests::layouts::a_program_that_stopped_asking_is_told_nothing_more", |dir| {
        let mut rig = Rig::new(dir);
        rig.keyboard_layouts("us,gb");
        rig.state.refresh_panel();
        let (stays, goes) = (rig.join(ClientState::default()), rig.join(ClientState::default()));
        rig.stop_layouts(goes);
        let before = rig.layouts_told(goes).len();
        rig.keyboard_layouts("us,gb,de");
        rig.state.refresh_panel();
        rig.pump();
        assert_eq!(rig.layouts_told(goes).len(), before, "a program that destroyed the layouts was still told");
        assert_eq!(told(&rig, stays).1.len(), 3, "the other program was not told");
        assert!(!rig.cut_off(goes) && !rig.cut_off(stays), "a program was cut off");
    });
}
