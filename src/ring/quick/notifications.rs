//! The notifications panel.

use std::time::Duration;

use crate::common::no_tick::SHOWN_SECONDS;
use crate::ring::outside;
use crate::ring::crashes::hand_off;
use crate::ring::ctx::{Do, Msg};
use crate::ring::notes::icons::note_icon;
use crate::ring::notify::{self, Note};
use crate::settings::ui::icon;
use crate::toolkit::t;
use crate::toolkit::widget::{button, card, column, label, Length, main_action, Node, note, remove, row, scroll, title};

use super::{banded, Body, BOLD, line_of, m, NOTE_GAP, Quick, Well};
use super::clip_panel::{forget_one, pin_button};

const NOTE_ICON: f32 = 20.0;

const WHOLE_ICON: f32 = 24.0;

pub(super) fn newest_first(mut all: Vec<Note>) -> Vec<Note> {
    all.sort_by_key(|n| !n.pinned);
    all
}

fn mute_button() -> Node<Msg> {
    let on = notify::showing();
    let (icon_name, tip) = if on {
        (crate::common::icons::NOTIFICATIONS_ICON, t!("ring-quick-notes-on"))
    } else {
        ("notifications-disabled-symbolic", t!("ring-quick-notes-off"))
    };
    button(icon_name, tip).on_press(m(|_| {
        if let Err(e) = notify::set_showing(!notify::showing()) {
            eprintln!("trindle-ring: could not keep the notifications choice: {e}");
        }
    })).well()
}

impl Quick {
    pub(super) fn notes(&mut self) {
        let apps = self.ctx().apps();
        self.body = Body::Notes(newest_first(notify::list()).into_iter().map(|n| {
            let icon_name = note_icon(&apps, &n);
            (n, icon_name)
        }).collect());
    }

    pub(super) fn notes_view(&self, notes: &[(Note, String)]) -> Vec<Node<Msg>> {
        let mut out = Vec::new();
        if notes.is_empty() {
            out.push(label(t!("ring-quick-notes-empty")));
        } else {
            out.push(self.scrolling(&|| banded(notes.iter().map(|(n, icon_name)| {
                let top = if n.summary.is_empty() { n.app.clone() } else { n.summary.clone() };
                let under = if n.body.is_empty() { n.when() } else { format!("{}  {}", n.when(), n.body) };
                let id = n.id;
                row(vec![
                    icon(icon_name.clone(), NOTE_ICON),
                    card(column(vec![label(top.clone()).weight(BOLD), note(under.clone())]).gap(0.0)).flat()
                        .width(Length::Fill).on_press(m(move |q| q.whole(id))).hushed(),
                    pin_button(n.pinned, m(move |q| q.note_pin(id))),
                    remove(crate::common::icons::REMOVE_ICON, forget_one()).key(format!("forget-note-{id}")).on_press(m(move |q| q.note_forget(id))).well(),
                ]).gap(NOTE_GAP)
            }).collect())));
        }
        out
    }

    pub(super) fn notes_foot(&self, notes: &[(Note, String)]) -> Vec<Node<Msg>> {
        let mut foot = vec![mute_button()];
        if !notes.is_empty() {
            foot.push(self.forget_all_button(|q| {
                notify::clear();
                q.refresh_now();
            }));
        }
        foot
    }

    fn note_pin(&mut self, id: u32) {
        match &mut self.body {
            Body::Notes(notes) => {
                if let Some((n, _)) = notes.iter_mut().find(|(n, _)| n.id == id) {
                    n.pinned = !n.pinned;
                    notify::set_pinned(id, n.pinned);
                }
            }
            Body::Whole(n, _) if n.id == id => {
                n.pinned = !n.pinned;
                notify::set_pinned(id, n.pinned);
            }
            _ => {}
        }
    }

    fn note_forget(&mut self, id: u32) {
        notify::forget(id);
        if let Body::Notes(notes) = &mut self.body {
            notes.retain(|(n, _)| n.id != id);
        }
    }

    pub(super) fn whole(&mut self, id: u32) {
        let Some(n) = notify::list().into_iter().find(|n| n.id == id) else { return };
        let icon_name = note_icon(&self.ctx().apps(), &n);
        self.say("");
        self.ticked = false;
        self.body = Body::Whole(Box::new(n), icon_name);
    }

    pub(super) fn whole_view(&self, n: &Note, icon_name: &str) -> Vec<Node<Msg>> {
        let top = row(vec![icon(icon_name.to_string(), WHOLE_ICON), line_of(format!("{}  {}", n.app, n.when()), true, 400)])
            .gap(NOTE_GAP);
        let page = || -> Vec<Node<Msg>> {
            let summary = (!n.summary.is_empty()).then(|| title(n.summary.clone()));
            summary.into_iter().chain((!n.body.is_empty()).then(|| label(n.body.clone()))).collect()
        };
        let shown = page();
        let tall = self.list_tall(shown.len(), &page, NOTE_GAP);
        vec![top, scroll(format!("note:{}", n.id), column(shown).gap(NOTE_GAP)).height(Length::Fixed(tall))]
    }

    pub(super) fn whole_foot(&self, n: &Note) -> Vec<Node<Msg>> {
        let id = n.id;
        let mut foot = vec![button(crate::common::icons::BACK_ICON, t!("ring-quick-notes-back")).key("note-back").on_press(m(|q| q.refresh_now())).well()];
        if !n.drive.is_empty() {
            let drive = n.drive.clone();
            let open = m(move |q| q.ctx().tell(Do::OpenDrive(drive.clone())));
            foot.push(if self.fits { main_action(crate::common::icons::OPEN_FOLDER_ICON, t!("ring-open")).on_press(open) } else { button(crate::common::icons::OPEN_FOLDER_ICON, t!("ring-open")).on_press(open).well() });
        }
        if !n.allow.is_empty() {
            let plugin = n.allow.clone();
            let allow = m(move |_| {
                outside::allow_pressed(&plugin);
            });
            foot.push(if self.fits { main_action(crate::plugins::ALLOW_ICON, crate::plugins::allow_word()).on_press(allow) } else { button(crate::plugins::ALLOW_ICON, crate::plugins::allow_word()).on_press(allow).well() });
        }
        if !n.settings.is_empty() {
            let panel = n.settings.clone();
            let more = m(move |_| {
                notify::open_settings(&panel);
                notify::take_back(id);
            });
            let word = t!("ring-quick-more-settings");
            foot.push(if self.fits { main_action(crate::common::icons::SETTINGS_ICON, word).key("note-settings").on_press(more) } else { button(crate::common::icons::SETTINGS_ICON, word).key("note-settings").on_press(more).well() });
        }
        if n.clicker {
            let keep = m(move |_| {
                notify::keep_clicker();
                notify::take_back(id);
            });
            let word = t!("ring-act-keep");
            foot.push(if self.fits { main_action(crate::common::icons::CONFIRM_ICON, word).on_press(keep) } else { button(crate::common::icons::CONFIRM_ICON, word).on_press(keep).well() });
            let off = m(move |_| {
                notify::turn_off_clicker();
                notify::take_back(id);
            });
            let word = t!("ring-act-switch-off");
            foot.push(if self.fits { main_action(crate::common::icons::STOP_ICON, word).on_press(off) } else { button(crate::common::icons::STOP_ICON, word).on_press(off).well() });
        }
        if !n.handoff.is_empty() {
            let text = n.handoff.clone();
            let (icon_name, tip) = if self.ticked { (crate::common::icons::COPY_ICON, t!("ring-quick-copied")) } else { (crate::common::icons::COPY_ICON, t!("ring-quick-copy-assistant")) };
            foot.push(button(icon_name, tip).on(self.ticked).on_press(m(move |q| {
                hand_off(&text);
                q.tick();
            })).well());
        }
        foot.push(pin_button(n.pinned, m(move |q| q.note_pin(id))));
        foot.push(remove(crate::common::icons::REMOVE_ICON, forget_one()).key(format!("forget-whole-{id}")).on_press(m(move |q| {
            notify::forget(id);
            q.refresh_now();
        })).well());
        foot
    }

    fn tick(&mut self) {
        self.ticked = true;
        self.tick_gen = self.tick_gen.wrapping_add(1);
        let (b, at) = (self.back(), self.tick_gen);
        self.ctx().lp.after(Duration::from_secs(SHOWN_SECONDS.into()), move || b.then(move |q| {
            if q.tick_gen == at {
                q.ticked = false;
            }
        }));
    }
}
