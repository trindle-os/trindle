//! The card that warns before any AppImage is installed, and the tick that stops it coming again.

use crate::store::{formats, go, Msg, Store};
use crate::toolkit::t;
use crate::toolkit::theme;
use crate::toolkit::widget::{card, column, drawing, form_label, main_action, main_word, note, placed, row, space, tick, word_button, Length, Node, Tone};
use super::install::pressed_install;
use crate::common::no_tick::{confirm_look, confirm_stays, Press, CONFIRM_PAUSE};
use crate::settings::ui::INSTALL_ICON;

pub(crate) struct Warn {
    install: Box<dyn FnOnce(&mut Store)>,
    ticked: bool,
    arrived: bool,
    waiting: usize,
}

pub(crate) fn before(s: &mut Store, install: impl FnOnce(&mut Store) + 'static) {
    ask(s, s.prefs.warning_off, false, install);
}

pub(crate) fn before_arriving(s: &mut Store, install: impl FnOnce(&mut Store) + 'static) {
    ask(s, false, true, install);
}

fn ask(s: &mut Store, skip: bool, arrived: bool, install: impl FnOnce(&mut Store) + 'static) {
    if skip {
        return install(s);
    }
    s.warn_ok.disarm();
    match s.warn.as_mut() {
        Some(w) => {
            let first = std::mem::replace(&mut w.install, Box::new(|_| {}));
            w.install = Box::new(move |s| {
                first(s);
                install(s);
            });
            w.waiting += 1;
            w.arrived |= arrived;
        }
        None => s.warn = Some(Warn { install: Box::new(install), ticked: false, arrived, waiting: 1 }),
    }
}

pub(crate) fn waiting(s: &Store) -> usize {
    s.warn.as_ref().map_or(0, |w| w.waiting)
}

pub(crate) fn showing(s: &Store) -> bool {
    s.warn.is_some()
}

fn ok(s: &mut Store) {
    pressed_install(s, |s| {
        if !confirmed(s, crate::toolkit::window::press_now()) {
            return;
        }
        let Some(w) = s.warn.take() else { return };
        if w.ticked {
            s.prefs.warning_off = true;
            if let Err(e) = formats::set_warning_off_in(&s.prefs.conf) {
                s.top = Some((e.to_string(), Tone::Problem));
            }
        }
        (w.install)(s);
    });
}

fn confirmed(s: &mut Store, press: Option<u32>) -> bool {
    if !s.warn.as_ref().is_some_and(|w| w.arrived) {
        return true;
    }
    let number = match s.warn_ok.press(press) {
        Press::Yes => return true,
        Press::TooSoon => return false,
        Press::Armed(number) => number,
    };
    let ripe = s.then(move |s: &mut Store, ()| s.warn_ok.ripen(number));
    let lapsed = s.then(move |s: &mut Store, ()| {
        s.warn_ok.lapse(number);
    });
    s.events.after(CONFIRM_PAUSE, move || ripe(()));
    s.events.after(confirm_stays(), move || lapsed(()));
    false
}

pub(crate) fn cancel(s: &mut Store) {
    s.warn = None;
    s.warn_ok.disarm();
}

pub(crate) fn ticked(s: &mut Store, on: bool) {
    if let Some(w) = s.warn.as_mut() {
        w.ticked = on;
    }
}

pub(crate) fn over(s: &Store) -> Vec<Node<Msg>> {
    let Some(w) = &s.warn else { return Vec::new() };
    let hold = drawing((0.0, 0.0), "", |_, _| {}).width(Length::Fill).height(Length::Fill).on_pointer(|_| go(|_| {}));
    let wide = (theme::apps_list().card_least * 1.5).min(s.size.across - 32.0).max(260.0);
    let panel = placed(warning_card(w, s.warn_ok.armed()).width(Length::Fixed(wide)), |(w, h), (aw, ah)| ((aw - w) / 2.0, ((ah - h) / 2.0).max(8.0)));
    vec![hold, panel]
}

fn warning_card(w: &Warn, armed: bool) -> Node<Msg> {
    let words_of_ok = t!("store-appimage-warn-ok");
    let yes = if w.arrived { confirm_look(main_action(INSTALL_ICON, words_of_ok), armed) } else { main_word(words_of_ok) };
    let gap = theme::sheet().gap;
    let words = column(vec![form_label(t!("store-appimage-warn-head")), note(t!("store-appimage-warn-box")).width(Length::Fill)]).gap(8.0);
    let answer = row(vec![
        tick(w.ticked, t!("store-appimage-warn-hide"), |on| go(move |s| ticked(s, on))).key("appimage-warn-tick"),
        note(t!("store-appimage-warn-hide")),
        space().width(Length::Fill),
        word_button(t!("store-appimage-warn-cancel")).on_press(go(cancel)).key("appimage-warn-cancel").first(),
        yes.on_press(go(ok)).key("appimage-warn-ok"),
    ]).gap(gap).centred().wraps();
    card(column(vec![words, answer]).gap(gap).width(Length::Fill)).floats().on_escape(go(cancel)).key("appimage-warn")
}
