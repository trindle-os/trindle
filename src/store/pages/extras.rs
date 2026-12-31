//! The Optional extras card on the Plugins page.

use crate::toolkit::t;
use crate::common::ui::wait_while;
use crate::store::plugin_page::job_in;
use crate::toolkit::widget::{remove, Node};
use super::install::pressed_install;
use super::job_rows::{banded, pictured_row};
use crate::store::screen::list_card;
use crate::store::{debian, go, Msg, Store};

const ICON: &str = "application-x-addon-symbolic";

pub(super) fn extras() -> [(&'static str, &'static str, &'static str); 1] {
    [("trindle-mcp", t!("store-extras-mcp-name"), t!("store-extras-mcp-about"))]
}

pub(in crate::store) fn card(s: &Store) -> Node<Msg> {
    let rows = extras().into_iter().map(|(package, name, about)| row(s, package, name, about)).collect();
    list_card(ICON, t!("store-extras-title"), banded(rows))
}

fn row(s: &Store, package: &'static str, name: &'static str, about: &'static str) -> Node<Msg> {
    let key = debian::key_of(package);
    let held = crate::store::update_page::busy(s);
    let putting_in = !debian::is_installed(s, package);
    let button = if !putting_in && !s.dials.contains_key(&key) {
        remove(crate::common::icons::UNINSTALL_ICON, t!("store-extras-remove", name = name)).key(key.clone())
            .on_press(go(move |s| debian::extra(s, package, false))).off_because(wait_while(held))
    } else {
        let tip = if putting_in { t!("store-extras-install", name = name) } else { t!("store-extras-remove", name = name) };
        job_in(&s.dials, held, &key, if putting_in { crate::common::icons::INSTALL_ICON } else { crate::common::icons::UNINSTALL_ICON }, &tip,
               move |s| pressed_install(s, |s| debian::extra(s, package, putting_in)))
    };
    pictured_row(s, None, &key, name.to_string(), about.to_string(), vec![button])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_extra_is_one_the_helper_takes() {
        for (package, name, about) in extras() {
            assert!(crate::admin::EXTRAS.contains(&package), "{package}");
            assert!(!name.is_empty() && !about.is_empty());
        }
        assert_eq!(extras().len(), crate::admin::EXTRAS.len());
    }

    #[test]
    fn a_refused_remote_click_says_why_under_install() {
        use crate::toolkit::input::Input;
        use crate::toolkit::theme::Theme;
        use crate::toolkit::ui::{tip_stays, Ui};
        use crate::toolkit::widget::column;
        let events = crate::toolkit::event::Loop::new();
        let s = Store::new(&events, events.post(|_: crate::store::Do| {}), None);
        let mut ui = Ui::new(column(vec![card(&s)]).padding(12.0), Theme::new(true, "#fbc711"));
        ui.lay_at(900, 500);
        let (_, button, _) = ui.boxes().into_iter().find(|(id, ..)| id.ends_with("debian:trindle-mcp")).expect("Install is on the card");
        let now = crate::common::test_clock::origin();
        let (x, y) = (button.x + button.w / 2.0, button.y + button.h / 2.0);
        ui.input(&Input::PointerIn { x, y }, now);
        let paint = |ui: &mut Ui<Msg>| {
            let mut pix = tiny_skia::Pixmap::new(900, 500).unwrap();
            ui.paint(&mut pix.as_mut(), 1.0);
            pix.data().to_vec()
        };
        let before = paint(&mut ui);
        assert_eq!(paint(&mut ui), before, "the page changed with nothing said");
        assert!(!ui.saying_refused());
        assert!(ui.input(&Input::Refused, now).redraw);
        assert!(ui.saying_refused(), "a refused click said nothing");
        let after = paint(&mut ui);
        let changed: Vec<(usize, usize)> = (0..after.len() / 4).filter(|i| after[i * 4..i * 4 + 4] != before[i * 4..i * 4 + 4])
            .map(|i| (i % 900, i / 900)).collect();
        assert!(!changed.is_empty(), "the refusal drew no words");
        let (top, left) = (changed.iter().map(|p| p.1).min().unwrap() as f32, changed.iter().map(|p| p.0).min().unwrap() as f32);
        assert!(top >= button.y + button.h - 1.0, "the words are not under the button: they start at {top}, the button ends at {}", button.y + button.h);
        assert!(left + 600.0 > button.x && left < button.x + button.w + 600.0, "the words are far from the button");
        assert!(ui.tick(now + tip_stays()));
        assert!(!ui.saying_refused(), "the words stayed");
    }
}
