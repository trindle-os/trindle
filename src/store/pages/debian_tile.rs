//! One of Debian's own apps as a tile on Discover, a kind and results.

use crate::settings::ui::INSTALL_ICON;
use crate::store::debian::{self, key_of, Has};
use crate::store::debian_apps::DebianApp;
use crate::store::{go, listing, look, Msg, Store};
use crate::toolkit::t;
use crate::toolkit::theme;
use crate::toolkit::widget::{button, card, Node};
use super::install::pressed_install;
use super::pictures::icon_or;

pub(crate) fn debian_tile(s: &Store, d: &DebianApp) -> Node<Msg> {
    let key = key_of(&d.package);
    let words = if d.summary.trim().is_empty() { t!("store-show-debian").to_string() } else { t!("store-debian-line", summary = &d.summary) };
    let size = theme::apps_list().tile_icon;
    let picture = icon_or(d.icon.clone(), crate::common::apps::generic_icon_for(&d.package, &d.name), size);
    let mut end = actions(s, d);
    if let Some(main) = end.pop() {
        end.push(main.key(format!("{}:{key}", listing::TILE_ACTION)));
    }
    card(listing::listing(Some(picture), d.name.clone(), listing::line(words), Vec::new(), end)).key(format!("{}:{key}", listing::TILE))
}

fn actions(s: &Store, d: &DebianApp) -> Vec<Node<Msg>> {
    let name = &d.name;
    let key = key_of(&d.package);
    if let Some(dial) = s.dials.get(&key).filter(|dial| dial.running()) {
        let going = match s.busy.get(&key) {
            Some(&"uninstall") => button(crate::common::icons::UNINSTALL_ICON, t!("store-list-removing", name = name)),
            _ => button(INSTALL_ICON, t!("store-list-installing", name = name)),
        };
        return vec![dial.round(going)];
    }
    let held = crate::common::ui::wait_while(super::super::update_page::busy(s));
    let app = d.clone();
    let remove = match debian::has(s, &d.package) {
        Has::No => {
            return vec![button(INSTALL_ICON, t!("store-debian-install", name = name)).off_because(held)
                .on_press(go(move |s| pressed_install(s, |s| debian::install(s, &app))))];
        }
        Has::Box => look::remove(s, &format!("remove:{key}"), &t!("store-debian-remove", name = name), move |s| debian::remove_boxed(s, &app)),
        Has::Everyone => look::remove(s, &format!("remove:{key}"), &t!("store-debian-remove-all", name = name), move |s| debian::remove(s, &app)),
    };
    let mut all = vec![remove.off_because(held)];
    if !d.desktop.is_empty() {
        let desktop = d.desktop.clone();
        all.push(look::open_button(&t!("store-list-open", name = name)).on_press(go(move |s| debian::open(s, &desktop))));
    }
    all
}
