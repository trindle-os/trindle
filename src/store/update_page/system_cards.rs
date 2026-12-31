//! The Debian, security and firmware cards.

use crate::toolkit::t;
use crate::store::look::{self, dot_line, Dot};
use crate::store::{go, updates, Msg, Store};
use crate::common::held::Thing;
use crate::common::run;
use crate::toolkit::widget::{button, note, row, space, Length, Node, Tone};
use crate::store::screen::{rows_tile, small, tile};
use super::install::{update_debian, update_device, update_trindle};
use super::rows::{Own, red_words, update_line};
use super::view::{checking};
use super::words::{held_words, size_words, status};
use super::{busy, AUTO_ROW, DEBIAN_ROW, SECURITY_ROW, FIRMWARE, FIRST_ROWS, MORE_ROWS, SYSTEM, SYSTEM_ROW, TRINDLE_ROW, debian_name, going_under, job_ring, ring_under};

pub(super) fn trindle_card(s: &Store) -> Node<Msg> {
    let waiting = s.trindle_waiting.is_some() as usize;
    let bytes = if waiting > 0 { s.upd.sizes.get("trindle").copied().unwrap_or(0) } else { 0 };
    let (d, words) = status(s, SYSTEM, going_under(s, &[SYSTEM_ROW, TRINDLE_ROW]), waiting, bytes, 0);
    let mut items = vec![look::status_line(s, d, words, crate::store::help::UPDATE)];
    let current = crate::common::version::own();
    if let Some(latest) = &s.trindle_waiting {
        items.push(update_line(s, None, t!("store-upd-trindle").into(), t!("store-upd-version-to", from = &current, to = updates::shown(latest)), String::new(),
                               size_words(s.upd.sizes.get("trindle").copied()), Own::button(s, TRINDLE_ROW.into(), ring_under(s, &[SYSTEM_ROW, TRINDLE_ROW]), update_trindle)));
    }
    items.push(note(t!("store-upd-has-trindle", version = &current)));
    items.extend(red_words(s, SYSTEM_ROW));
    tile("computer-symbolic", t!("store-upd-trindle"), checking(s, SYSTEM), items, small())
}

pub(super) fn debian_card(s: &Store) -> Node<Msg> {
    let bytes: u64 = s.debian.iter().filter_map(|n| s.upd.sizes.get(n)).sum();
    let (d, words) = status(s, SYSTEM, going_under(s, &[SYSTEM_ROW, DEBIAN_ROW]), s.debian.len(), bytes, 0);
    let mut items = vec![look::status_line(s, d, words, crate::store::help::UPDATE)];
    let shown = if s.upd.shown == 0 { FIRST_ROWS } else { s.upd.shown };
    for p in s.debian.iter().take(shown) {
        items.push(package_line(s, p));
    }
    if s.debian.len() > shown {
        items.push(row(vec![note(t!("store-upd-debian-showing", shown = shown, total = s.debian.len())).width(Length::Fill),
                            look::link(&t!("store-grid-show-more", next = MORE_ROWS.min(s.debian.len() - shown)),
                                       go(move |s| s.upd.shown = shown + MORE_ROWS))]).gap(12.0).centred());
    }
    items.extend(red_words(s, DEBIAN_ROW));
    let mut head = checking(s, SYSTEM);
    if let Some(button) = debian_button(s) {
        if head.is_empty() {
            head.push(space().width(Length::Fixed(crate::toolkit::theme::sheet().spinner)));
        }
        head.push(button);
    }
    tile(crate::common::icons::INSTALL_ICON, debian_name(), head, items, small())
}

fn debian_button(s: &Store) -> Option<Node<Msg>> {
    if s.debian.is_empty() {
        return None;
    }
    let b = button(crate::settings::ui::UPDATE_ICON, t!("store-installed-update", name = debian_name())).key(DEBIAN_ROW);
    Some(match ring_under(s, &[SYSTEM_ROW, DEBIAN_ROW]) {
        Some(share) => b.working_following(&share, Tone::Accent),
        None => b.on_press(go(update_debian)).off_because(crate::common::ui::wait_while(busy(s))),
    })
}

fn package_line(s: &Store, package: &str) -> Node<Msg> {
    let more: Vec<String> = [from_words(s, package), size_words(s.upd.sizes.get(package).copied())].into_iter().filter(|w| !w.is_empty()).collect();
    let mut line = vec![note(package).width(Length::Fill)];
    if !more.is_empty() {
        line.push(note(more.join(", ")));
    }
    row(line).gap(12.0).centred()
}

fn from_words(s: &Store, package: &str) -> String {
    s.upd.origins.get(package).map(|from| t!("store-upd-from", from = from)).unwrap_or_default()
}

pub(super) fn auto_card(s: &Store) -> Node<Msg> {
    let on = !s.upd.auto_off;
    let switch = crate::toolkit::widget::switch(on, crate::common::security_updates::tip(on), move |now| go(move |s| set_auto(s, now)));
    crate::store::screen::tile("preferences-system-time-symbolic", t!("store-upd-card-auto"), vec![switch], vec![
        if on { dot_line(s, Dot::UpToDate, t!("store-upd-security-on")) } else { dot_line(s, Dot::Quiet, t!("store-upd-auto-off")) },
    ].into_iter().chain(red_words(s, AUTO_ROW)).collect(), small())
}

pub(super) fn security_card(s: &Store) -> Node<Msg> {
    let on = !s.upd.security_off;
    let switch = crate::toolkit::widget::switch(on, crate::common::security_updates::tip(on), move |now| go(move |s| set_security(s, now)));
    crate::store::screen::tile("security-high-symbolic", t!("store-upd-card-security"), vec![switch], vec![
        if on { dot_line(s, Dot::UpToDate, t!("store-upd-security-on")) } else { note(t!("settings-about-security-off")) },
    ].into_iter().chain(red_words(s, SECURITY_ROW)).collect(), small())
}

pub(super) fn firmware_card(s: &Store) -> Node<Msg> {
    let have = run::have("fwupdmgr");
    let free = || s.firmware.iter().filter(|f| !s.held.firmware(&f.id));
    let bytes: u64 = free().map(|f| f.size).sum();
    let running = going_under(s, &["fw:"]);
    let (d, words) = if !have {
        (Dot::Quiet, t!("store-upd-fw-none").to_string())
    } else if s.upd.firmware_done && s.upd.restart && running.is_none() {
        (Dot::Ready, t!("store-upd-fw-restart").into())
    } else {
        status(s, FIRMWARE, running, free().count(), bytes, s.firmware.len() - free().count())
    };
    let mut items = vec![look::status_line(s, d, words, crate::store::help::FIRMWARE)];
    for f in &s.firmware {
        let key = format!("fw:{}", f.id);
        let going = job_ring(s, &key);
        let from = if f.current.is_empty() { t!("store-upd-fw-version", version = &f.newest) } else { t!("store-upd-version-to", from = &f.current, to = &f.newest) };
        let device = f.id.clone();
        let kept = held_words(Some(&f.current), Some(&f.newest));
        items.push(update_line(s, None, f.name.clone(), from, kept, size_words(Some(f.size)),
                               Own::button(s, key, going, move |s| update_device(s, &device)).holding(Thing::firmware(&f.id))));
    }
    if !have {
        items.push(note(t!("store-upd-fw-install")));
    }
    rows_tile("drive-harddisk-symbolic", t!("store-upd-card-firmware"), checking(s, FIRMWARE), items, small())
}

fn set_security(s: &mut Store, now: bool) {
    set_switch(s, SECURITY_ROW, crate::common::security_updates::set, "security-updates", now, |s, on| s.upd.security_off = !on);
}

fn set_auto(s: &mut Store, now: bool) {
    set_switch(s, AUTO_ROW, crate::common::auto_update::set, "auto-update", now, |s, on| s.upd.auto_off = !on);
}

fn set_switch(s: &mut Store, row: &'static str, set: fn(bool) -> std::io::Result<()>, step: &'static str, now: bool, show: fn(&mut Store, bool)) {
    use crate::toolkit::widget::Tone;
    s.hush(row);
    let helper = run::admin_helper();
    let back = s.then::<(bool, String)>(move |s, (ok, err)| {
        let done = if ok { kept_after(set, now, || step_to(step, !now)) } else { Err(run::admin_error(&err)) };
        match done {
            Ok(()) => show(s, now),
            Err(words) => s.say(row, words, Tone::Problem),
        }
    });
    run::capture(&[crate::common::system_programs::PKEXEC, &helper, step, if now { "on" } else { "off" }], None, move |ok, _, err| back((ok, err)));
}

fn step_to(step: &'static str, on: bool) {
    let helper = run::admin_helper();
    run::capture(&[crate::common::system_programs::PKEXEC, &helper, step, if on { "on" } else { "off" }], None, |_, _, _| {});
}

fn kept_after(set: impl Fn(bool) -> std::io::Result<()>, now: bool, undo: impl FnOnce()) -> Result<(), String> {
    if set(now).is_ok() {
        return Ok(());
    }
    undo();
    Err(crate::settings::ui::not_saved().to_string())
}

#[cfg(test)]
mod security_tests {
    #[test]
    fn the_setting_follows_the_administrators_side_and_never_leads_it() {
        let (put, undone) = (std::cell::RefCell::new(Vec::new()), std::cell::Cell::new(false));
        assert_eq!(super::kept_after(|v| { put.borrow_mut().push(v); Ok(()) }, true, || undone.set(true)), Ok(()));
        assert_eq!((put.take(), undone.get()), (vec![true], false));
        let failed = super::kept_after(|_| Err(std::io::Error::other("full")), true, || undone.set(true));
        assert_eq!((failed, undone.get()), (Err(crate::settings::ui::not_saved().to_string()), true));
        let code = crate::common::source::code(include_str!("system_cards.rs"));
        let body = code.split_once("fn set_switch(").unwrap().1.split_once("\n}\n").unwrap().0;
        let (before, after) = body.split_once("run::capture(").unwrap();
        assert!(!before.replace("kept_after(set", "").contains("set(") && !after.contains("set("), "the file is written before the password: {body}");
        assert!(before.contains("if ok { kept_after(set, now"), "{body}");
    }
}
