//! The Touch and pen card.

use std::path::Path;

use super::Display;
use crate::common::files::{setting, trindle_conf, update_env};
use crate::common::outputs::Head;
use crate::common::touch_screens::screen_name;
use crate::settings::ui::{dropdown, group, line, not_saved, on, Kit, Msg};
use crate::toolkit::t;
use crate::toolkit::widget::Node;

fn options(heads: &[Head]) -> Vec<String> {
    std::iter::once(t!("settings-display-touch-auto").to_string()).chain(heads.iter().map(|h| h.name.clone())).collect()
}

fn chosen(saved: &str, heads: &[Head]) -> usize {
    screen_name(saved).and_then(|s| heads.iter().position(|h| h.name == s)).map_or(0, |i| i + 1)
}

fn choice(at: usize, heads: &[Head]) -> Option<String> {
    at.checked_sub(1).and_then(|i| heads.get(i)).map(|h| h.name.clone())
}

fn write(conf: &Path, key: &str, value: Option<&str>) -> std::io::Result<()> {
    update_env(conf, &[(key, value)])
}

impl Display {
    pub(super) fn touch_card(&self, kit: &Kit) -> Option<Node<Msg>> {
        if self.touch.is_empty() {
            return None;
        }
        let names = options(&self.outputs);
        let rows = self.touch.iter().map(|d| {
            let key = d.key();
            let at = chosen(&setting(&key), &self.outputs);
            let heads = self.outputs.clone();
            let pick = dropdown(&key, names.clone(), Some(at), &d.name, {
                let key = key.clone();
                move |i| {
                    let (key, value) = (key.clone(), choice(i, &heads));
                    on::<Display>(move |me, k| me.pick_touch(k, &key, value.as_deref()))
                }
            });
            line(&d.name).control(pick).key(&key).node(kit)
        });
        Some(group(t!("settings-display-touch-title")).icon("input-tablet-symbolic").rows(rows.collect()).node(kit))
    }

    fn pick_touch(&mut self, kit: &mut Kit, key: &str, value: Option<&str>) {
        kit.settle(key, write(&trindle_conf(), key, value), not_saved());
    }

    pub(super) fn read_touch(&mut self) {
        self.touch = crate::common::touch_screens::present();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::files::read_env;
    use crate::common::touch_screens::Device;

    fn heads(names: &[&str]) -> Vec<Head> {
        names.iter().map(|n| Head { name: (*n).into(), ..Display::made_up().outputs[0].clone() }).collect()
    }

    #[test]
    fn automatic_comes_first_then_every_screen() {
        let o = options(&heads(&["eDP-1", "HDMI-A-1"]));
        assert_eq!(o, [t!("settings-display-touch-auto"), "eDP-1", "HDMI-A-1"]);
    }

    #[test]
    fn a_gone_or_bad_screen_shows_as_automatic() {
        let h = heads(&["eDP-1", "HDMI-A-1"]);
        assert_eq!((chosen("HDMI-A-1", &h), chosen("eDP-1", &h)), (2, 1));
        for saved in ["", "DP-9", "../x", "HDMI-A-1\nx", &"E".repeat(500)] {
            assert_eq!(chosen(saved, &h), 0, "{saved:?}");
        }
    }

    #[test]
    fn a_pick_keeps_a_screen_and_automatic_keeps_nothing() {
        let h = heads(&["eDP-1", "HDMI-A-1"]);
        assert_eq!(choice(0, &h), None);
        assert_eq!(choice(2, &h).as_deref(), Some("HDMI-A-1"));
        assert_eq!(choice(3, &h), None, "a number past the list is Automatic");
    }

    #[test]
    fn a_choice_is_written_for_its_device_alone_and_automatic_removes_it() {
        let dir = std::env::temp_dir().join(format!("trindle-touch-card-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let conf = dir.join("trindle.conf");
        std::fs::write(&conf, "desktops=3\n").unwrap();
        let (a, b) = (Device { name: "Pen A".into(), vendor: 1, product: 2 }.key(), Device { name: "Pen B".into(), vendor: 1, product: 3 }.key());
        write(&conf, &a, Some("HDMI-A-1")).unwrap();
        write(&conf, &b, Some("DP-1")).unwrap();
        let kept = read_env(&conf);
        assert_eq!((kept.get(&a).map(String::as_str), kept.get("desktops").map(String::as_str)), (Some("HDMI-A-1"), Some("3")));
        write(&conf, &a, None).unwrap();
        let kept = read_env(&conf);
        assert!(!kept.contains_key(&a) && kept.get(&b).map(String::as_str) == Some("DP-1"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_card_shows_only_when_such_a_device_is_plugged_in() {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let kit = Kit::new(events, asks, None, None);
        let mut d = Display::made_up();
        assert!(d.touch_card(&kit).is_none());
        d.touch = vec![Device { name: "Pen A".into(), vendor: 1, product: 2 }];
        assert!(d.touch_card(&kit).is_some());
    }
}
