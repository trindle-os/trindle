//! The Brightness keys card.

use super::Display;
use crate::common::files::{set_setting, setting};
use crate::session::ddc;
use crate::settings::ui::{group, line, not_saved, on, Kit, Msg};
use crate::toolkit::t;
use crate::toolkit::widget::{switch, Node};

impl Display {
    pub(super) fn external_card(&self, kit: &Kit) -> Option<Node<Msg>> {
        if !self.external {
            return None;
        }
        let toggle = switch(ddc::wanted(&setting(ddc::SETTING)), t!("settings-display-ddc"), |lit| {
            on::<Display>(move |_, k| {
                k.settle(ddc::SETTING, set_setting(ddc::SETTING, if lit { "yes" } else { "no" }), not_saved());
            })
        });
        Some(group(t!("settings-display-ddc-title")).icon("display-brightness-symbolic")
            .rows(vec![line(t!("settings-display-ddc")).control(toggle).key(ddc::SETTING).node(kit)])
            .node(kit))
    }

    pub(super) fn read_external(&mut self) {
        self.external = !ddc::externals().is_empty();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_is_there_only_with_an_external_screen_that_has_a_bus() {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let kit = Kit::new(events, asks, None, None);
        let mut d = Display::made_up();
        assert!(d.external_card(&kit).is_none());
        d.external = true;
        assert!(d.external_card(&kit).is_some());
    }
}
