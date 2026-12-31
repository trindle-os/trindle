//! The Rotation card.

use super::Display;
use crate::common::files::{set_setting, setting};
use crate::common::rotation;
use crate::common::run::on_thread;
use crate::settings::ui::{group, line, not_saved, on, Kit, Msg};
use crate::toolkit::t;
use crate::toolkit::widget::{switch, Node};

impl Display {
    pub(super) fn rotate_card(&self, kit: &Kit) -> Option<Node<Msg>> {
        if !self.sensor {
            return None;
        }
        let lit = rotation::wanted(&setting(rotation::SETTING));
        let toggle = switch(lit, t!("settings-display-auto-turn"), |on_now| {
            on::<Display>(move |_, k| {
                k.settle(rotation::SETTING, set_setting(rotation::SETTING, if on_now { "yes" } else { "no" }), not_saved());
            })
        });
        Some(group(t!("settings-display-rotation")).icon("object-rotate-right-symbolic")
            .rows(vec![line(t!("settings-display-auto-turn")).control(toggle).key(rotation::SETTING).node(kit)])
            .node(kit))
    }

    pub(super) fn read_sensor(&mut self, kit: &mut Kit) {
        on_thread(
            || zbus::blocking::Connection::system().is_ok_and(|bus| rotation::has_sensor(&bus)),
            kit.then::<Display, _>(|me, _, has| me.sensor = has),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_is_there_only_with_an_accelerometer() {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let kit = Kit::new(events, asks, None, None);
        let mut d = Display::made_up();
        assert!(d.rotate_card(&kit).is_none());
        d.sensor = true;
        assert!(d.rotate_card(&kit).is_some());
    }
}
