//! The Main screen card.

use super::Display;
use crate::common::files::{setting, trindle_conf, update_env};
use crate::common::main_screen::{self, choice, identity, Choice, SETTING};
use crate::common::outputs::Head;
use crate::settings::ui::{dropdown, group, line, not_saved, on, Kit, Msg};
use crate::toolkit::t;
use crate::toolkit::widget::Node;

fn id_of(h: &Head) -> String {
    identity(&h.make, &h.model, &h.serial)
}

fn options(heads: &[Head]) -> Vec<String> {
    heads.iter().map(|h| h.name.clone()).chain(std::iter::once(t!("settings-display-main-pointer").to_string())).collect()
}

fn chosen(kept: &Choice, heads: &[Head], now: Option<&str>) -> usize {
    let by_now = || now.and_then(|n| heads.iter().position(|h| h.name == n)).unwrap_or(0);
    match kept {
        Choice::Pointer => heads.len(),
        Choice::Screen(id) => heads.iter().position(|h| id_of(h) == *id).unwrap_or_else(by_now),
    }
}

fn pick(at: usize, heads: &[Head]) -> Choice {
    heads.get(at).map_or(Choice::Pointer, |h| Choice::Screen(id_of(h)))
}

impl Display {
    pub(super) fn main_card(&self, kit: &Kit) -> Option<Node<Msg>> {
        if self.outputs.len() < 2 {
            return None;
        }
        let at = chosen(&choice(&setting(SETTING)), &self.outputs, main_screen::now().as_deref());
        let heads = self.outputs.clone();
        let title = t!("settings-display-main");
        let pick = dropdown(SETTING, options(&self.outputs), Some(at), title, move |i| {
            let value = main_screen::value(&pick(i, &heads)).map(str::to_string);
            on::<Display>(move |_, k| {
                k.settle(SETTING, update_env(&trindle_conf(), &[(SETTING, value.as_deref())]), not_saved());
            })
        });
        Some(group(t!("settings-display-main-title")).icon("video-display-symbolic")
            .rows(vec![line(title).control(pick).key(SETTING).node(kit)])
            .node(kit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heads() -> Vec<Head> {
        let base = Display::made_up().outputs;
        vec![Head { make: "BOE".into(), model: "NE135".into(), ..base[0].clone() },
             Head { make: "Dell".into(), model: "U2419H".into(), serial: "S1".into(), ..base[1].clone() }]
    }

    #[test]
    fn every_screen_by_name_then_the_pointer() {
        assert_eq!(options(&heads()), ["eDP-1", "HDMI-A-1", t!("settings-display-main-pointer")]);
    }

    #[test]
    fn a_choice_is_kept_by_the_screens_identity_and_shown_again() {
        let h = heads();
        let kept = pick(1, &h);
        assert_eq!(kept, Choice::Screen("Dell|U2419H|S1".into()));
        assert_eq!(chosen(&kept, &h, None), 1);
        assert_eq!(pick(2, &h), Choice::Pointer);
        assert_eq!(chosen(&Choice::Pointer, &h, None), 2);
    }

    #[test]
    fn nothing_kept_shows_the_pointers_choice() {
        assert_eq!(chosen(&choice(""), &heads(), Some("HDMI-A-1")), 2);
    }

    #[test]
    fn a_kept_screen_unplugged_shows_the_screen_that_is_main_now() {
        let h = heads();
        let gone = Choice::Screen("Gone|X|1".into());
        assert_eq!(chosen(&gone, &h, Some("HDMI-A-1")), 1);
        assert_eq!(chosen(&gone, &h, None), 0);
        assert_eq!(chosen(&gone, &h, Some("../x")), 0);
    }

    #[test]
    fn the_card_shows_only_with_more_than_one_screen() {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let kit = Kit::new(events, asks, None, None);
        let mut d = Display::made_up();
        assert!(d.main_card(&kit).is_some());
        d.outputs.truncate(1);
        assert!(d.main_card(&kit).is_none());
    }
}
