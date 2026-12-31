//! Keyboard.

use super::{KEYS_PAUSE, Keyboard, PICK_WAIT, not_told, nothing_pressed};
use crate::common::remap::{self, Change as KeyChange, Table, To, SWAPS};
use crate::plugins::shortcuts::{self};
use crate::settings::ui::{dropdown, group, line, on, Kit, Msg, not_saved};
use crate::toolkit::t;
use crate::toolkit::widget::button;
use crate::toolkit::widget::{entry, switch, Length, Node};

impl Keyboard {
    pub(super) fn load_keys(&mut self) {
        match remap::load() {
            Ok(table) => {
                self.table = table;
                self.table_unread = None;
            }
            Err(e) => {
                self.table = Table::default();
                self.table_unread = Some(e.to_string());
            }
        }
        self.typed.clear();
        self.devices = remap::read_devices();
        self.allowed = crate::common::own_helpers::allowed_devices();
    }

    pub(super) fn keep_keys(&mut self, kit: &mut Kit, key: &str) {
        if self.table_unread.is_some() {
            kit.done(key, Some(t!("settings-keyboard-keys-not-saved-unread")), "");
            return;
        }
        if kit.settle(key, remap::save(&self.table), not_saved()).is_none() {
            self.load_keys();
        }
    }

    pub(super) fn swap(&mut self, kit: &mut Kit, mark: &str, on: bool) {
        self.table.set_swap(mark, on);
        self.typed.clear();
        self.keep_keys(kit, &swap_key(mark));
    }

    fn change_typed(&mut self, kit: &mut Kit, i: usize, text: String) {
        self.typed.insert(i, text);
        let (box_, mine) = (change_key(i), self.typing.next(&change_key(i)));
        kit.after::<Keyboard>(KEYS_PAUSE, move |me, k| {
            if !me.typing.latest(&box_, mine) {
                return;
            }
            let Some(text) = me.typed.get(&i).cloned() else { return };
            match To::parse(&text) {
                Err(why) => k.say(&change_key(i), why, false, true),
                Ok(to) => {
                    if let Some(change) = me.table.changes.get_mut(i) {
                        change.to = to;
                        me.typed.remove(&i);
                        me.keep_keys(k, &change_key(i));
                    }
                }
            }
        });
    }

    fn change_device(&mut self, kit: &mut Kit, i: usize, device: Option<String>) {
        if let Some(change) = self.table.changes.get_mut(i) {
            change.device = device;
            self.keep_keys(kit, &change_key(i));
        }
    }

    fn take_away(&mut self, kit: &mut Kit, i: usize) {
        if i < self.table.changes.len() {
            self.table.changes.remove(i);
            self.typed.clear();
            self.keep_keys(kit, KEYS_ADD);
        }
    }

    fn wait_for_press(&mut self, kit: &mut Kit) {
        self.picking = true;
        self.pick_round = self.pick_round.wrapping_add(1);
        let mine = self.pick_round;
        kit.say(KEYS_ADD, press_now(), true, true);
        kit.after::<Keyboard>(PICK_WAIT, move |me, k| {
            if me.picking && me.pick_round == mine {
                me.picking = false;
                k.say(KEYS_ADD, nothing_pressed(), true, true);
            }
        });
    }

    pub(super) fn picked(&mut self, kit: &mut Kit, code: Option<u32>) {
        self.picking = false;
        let Some(code) = code else {
            kit.say(KEYS_ADD, not_told(), true, true);
            return;
        };
        if let Some(i) = self.table.changes.iter().position(|c| c.swap.is_none() && c.from == code && c.device.is_none()) {
            kit.say(KEYS_ADD, &t!("settings-keyboard-already", key = remap::shown(code)), true, true);
            kit.say(&change_key(i), type_it(), true, true);
            return;
        }
        self.table.changes.push(KeyChange { swap: None, from: code, device: None, to: To::Held(vec![code]) });
        let i = self.table.changes.len() - 1;
        self.keep_keys(kit, KEYS_ADD);
        kit.say(&change_key(i), type_it(), true, true);
    }

    pub(crate) fn allow_made(&mut self, kit: &mut Kit, id: String, name: &str, on: bool) {
        if !crate::toolkit::window::persons_own(crate::common::person_only::INPUT_MADE) {
            kit.say(&made_key(&id), only_yours(), true, true);
            return;
        }
        if on {
            let (key, thing) = (made_key(&id), crate::common::password_ask::pairing(&id, name));
            return crate::settings::ui::guarded::<Keyboard>(kit, crate::common::password_ask::Guard::MadeInput, &thing, &key, move |me, k| me.made_set(k, &id, true));
        }
        self.made_set(kit, &id, false);
    }

    fn made_set(&mut self, kit: &mut Kit, id: &str, on: bool) {
        let own = true;
        if kit.settle(&made_key(id), crate::common::own_helpers_set::allow_device(id, on, own), not_saved()).is_some() {
            self.allowed = crate::common::own_helpers::allowed_devices();
        }
    }

    pub(super) fn keys_card(&self, kit: &Kit) -> Node<Msg> {
        let mut rows = Vec::new();
        for swap in SWAPS {
            let mark = swap.mark;
            let on_now = self.table.has_swap(mark);
            let over = on_now && swap.changes().iter().any(|c| self.table.own_over(c.from, c.device.as_deref()));
            let sub = if over { t!("settings-keyboard-swap-over") } else { "" };
            rows.push(line(swap.words()).sub(sub).key(swap_key(mark))
                .control(switch(on_now, swap.words(), move |b| on::<Keyboard>(move |me, k| me.swap(k, mark, b))))
                .node(kit));
        }
        let mut names: Vec<String> = vec![every_device().to_string()];
        names.extend(self.devices.iter().map(|d| d.name.clone()));
        for (i, change) in self.table.changes.iter().enumerate().filter(|(_, c)| c.swap.is_none()) {
            let mut devices = names.clone();
            if let Some(d) = &change.device {
                if !devices.contains(d) {
                    devices.push(d.clone());
                }
            }
            let at = Some(change.device.as_ref().and_then(|d| devices.iter().position(|n| n == d)).unwrap_or(0));
            let chosen = devices.clone();
            let title = remap::shown(change.from);
            let typed = self.typed.get(&i).cloned().unwrap_or_else(|| change.to.words());
            let device = dropdown(&format!("keys-device:{i}"), devices, at, &t!("settings-keyboard-which-device", key = &title), move |n| {
                let device = (n > 0).then(|| chosen[n].clone());
                on::<Keyboard>(move |me, k| me.change_device(k, i, device.clone()))
            });
            let becomes = entry(typed, t!("settings-keyboard-becomes", key = &title), move |text| {
                on::<Keyboard>(move |me, k| me.change_typed(k, i, text.clone()))
            }).width(Length::Fixed(220.0));
            let gone = button(crate::common::icons::REMOVE_ICON, t!("settings-keyboard-take-away")).on_press(on::<Keyboard>(move |me, k| me.take_away(k, i)));
            rows.push(line(title).key(change_key(i)).control(becomes).control(device).control(gone).node(kit));
        }
        for (n, text, why) in &self.table.unread {
            rows.push(line(text.clone()).sub(t!("settings-keyboard-line-unused", n = *n, why = *why)).node(kit));
        }
        if let Some(why) = &self.table_unread {
            rows.push(line(t!("settings-keyboard-keys-unread")).sub(t!("settings-keyboard-keys-unread-about", why = why)).key(KEYS_FILE).node(kit));
        }
        let list = dropdown("keys-list", key_names().to_vec(), None, t!("settings-keyboard-keys-list"), move |n| {
            let code = remap::named().nth(n).map(|(c, _)| c);
            on::<Keyboard>(move |me, k| me.picked(k, code))
        });
        let press = button(crate::common::icons::ADD_ICON, t!("settings-keyboard-keys-press")).on_press(on::<Keyboard>(|me, k| me.wait_for_press(k)));
        let sub = if self.picking { press_now() } else { "" };
        rows.push(line(t!("settings-keyboard-keys-add")).sub(sub).key(KEYS_ADD).control(press).control(list).node(kit));
        group(t!("settings-keyboard-keys-title")).icon("input-keyboard-symbolic")
            .about(t!("settings-keyboard-keys-about"))
            .rows(rows)
            .node(kit)
    }

    pub(super) fn made_card(&self, kit: &Kit) -> Node<Msg> {
        let mut rows: Vec<Node<Msg>> = self.devices.iter().filter(|d| d.made).filter_map(|d| Some((d.id.clone()?, d.name.clone()))).map(|(id, name)| {
            let allowed = self.allowed.contains(&id);
            let key = made_key(&id);
            line(name.clone()).key(key)
                .control(switch(allowed, t!("settings-keyboard-made-switch", name = &name), move |b| {
                    let (id, name) = (id.clone(), name.clone());
                    on::<Keyboard>(move |me, k| me.allow_made(k, id.clone(), &name, b))
                }))
                .node(kit)
        }).collect();
        if rows.is_empty() {
            rows.push(line(t!("settings-keyboard-made-none")).node(kit));
        }
        group(t!("settings-keyboard-made-title")).icon("input-mouse-symbolic")
            .about(t!("settings-keyboard-made-about"))
            .rows(rows)
            .grows()
            .node(kit)
    }

    pub(super) fn plugin_keys_card(&self, kit: &Kit) -> Node<Msg> {
        group(t!("settings-keyboard-plugin-title")).icon("input-keyboard-symbolic").rows(self.plugin_keys.iter().map(|b| {
            let key = format!("pluginkeys:{}:{}", b.plugin, b.id);
            let (plugin, id) = (b.plugin.clone(), b.id.clone());
            let sub = match &b.refused {
                Some(why) => t!("settings-keyboard-plugin-refused", plugin = &b.plugin_name, why = why),
                None => b.plugin_name.clone(),
            };
            line(b.label.clone()).sub(sub).key(key)
                .control(entry(b.shown(), t!("settings-keyboard-plugin-keys-name", label = &b.label), move |text| {
                    let (plugin, id) = (plugin.clone(), id.clone());
                    on::<Keyboard>(move |me, k| me.keys_typed(k, &plugin, &id, text.clone()))
                }).width(Length::Fixed(200.0)))
                .node(kit)
        }).collect()).node(kit)
    }

    fn keys_typed(&mut self, kit: &mut Kit, plugin: &str, id: &str, text: String) {
        if let Some(b) = self.plugin_keys.iter_mut().find(|b| b.plugin == plugin && b.id == id) {
            b.typed = Some(text);
        }
        let box_ = format!("pluginkeys:{plugin}:{id}");
        let (mine, plugin, id) = (self.typing.next(&box_), plugin.to_string(), id.to_string());
        kit.after::<Keyboard>(KEYS_PAUSE, move |me, k| {
            if !me.typing.latest(&box_, mine) {
                return;
            }
            let text = me.plugin_keys.iter().find(|b| b.plugin == plugin && b.id == id)
                .and_then(|b| b.typed.clone()).unwrap_or_default();
            let said = shortcuts::choose(&plugin, &id, &text).err();
            k.done(&format!("pluginkeys:{plugin}:{id}"), said.as_deref(), "");
        });
    }
}

const KEYS_ADD: &str = "keys-add";
const KEYS_FILE: &str = "keys-file";
fn swap_key(mark: &str) -> String {
    format!("keys-swap:{mark}")
}
fn change_key(i: usize) -> String {
    format!("keys:{i}")
}

pub(crate) fn made_key(id: &str) -> String {
    format!("keys-made:{id}")
}

fn only_yours() -> &'static str {
    t!("settings-keyboard-only-yours")
}
fn press_now() -> &'static str {
    t!("settings-keyboard-press-now")
}

fn type_it() -> &'static str {
    t!("settings-keyboard-type-it")
}

fn every_device() -> &'static str {
    t!("settings-keyboard-every-device")
}

pub(super) fn key_names() -> &'static [String] {
    static NAMES: std::sync::Mutex<(u64, &'static [String])> = std::sync::Mutex::new((u64::MAX, &[]));
    let now = crate::toolkit::lang::generation();
    let mut cached = NAMES.lock().unwrap_or_else(|e| e.into_inner());
    if cached.0 != now {
        *cached = (now, Box::leak(remap::named().map(|(c, _)| remap::shown(c)).collect::<Vec<_>>().into_boxed_slice()));
    }
    cached.1
}
