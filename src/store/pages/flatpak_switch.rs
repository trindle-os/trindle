//! The Flatpak switch on the Software sources page.

use crate::common::person_only::{FLATPAK_OFF, FLATPAK_ON};
use crate::common::run;
use crate::store::{go, updates, Msg, Store};
use crate::toolkit::t;
use crate::toolkit::theme;
use crate::toolkit::widget::{button, note, remove, switch, Node, Tone};
use super::job_rows::{begin, pictured_row_with, settle, updating};
use super::pictures::icon;
use super::sources_page::sources_busy;

const KEY: &str = "src:flatpak";
const ON: &str = "flatpak-on";
const OFF: &str = "flatpak-off";

pub(super) fn flatpak_row(s: &Store) -> Node<Msg> {
    let picture = icon("trindle-flatpak".into(), theme::apps_list().row_icon);
    let warning = (s.flatpak && s.sources.asking).then(|| note(t!("store-flatpak-warning")).tone(Tone::Problem));
    pictured_row_with(s, Some(picture), KEY, t!("store-flatpak-name").to_string(), String::new(), warning.into_iter().collect(), vec![control(s)])
}

fn control(s: &Store) -> Node<Msg> {
    match s.dials.get(KEY) {
        Some(d) if d.running() => d.round(button(crate::settings::ui::INSTALL_ICON, t!("store-flatpak-name")).key(KEY)),
        _ if s.flatpak && s.sources.asking => remove(crate::common::icons::UNINSTALL_ICON, t!("store-flatpak-remove")).key("flatpak-remove").on_press(go(turn_off)),
        _ => switch(s.flatpak, t!("store-flatpak-name"), |on| go(move |s| if on { turn_on(s) } else { ask(s) })),
    }
}

fn turn_on(s: &mut Store) {
    let online = crate::common::online();
    turn_on_if(s, online);
}

fn turn_on_if(s: &mut Store, online: bool) {
    if !crate::toolkit::window::persons_own(FLATPAK_ON) || sources_busy(s) || updating(s) {
        return;
    }
    if !online {
        s.say(KEY, t!("store-flatpak-offline"), Tone::Problem);
        return;
    }
    start(s, ON);
}

fn apps_open() -> Vec<String> {
    // SAFETY: asks the kernel for this process's own real user id. It reads nothing and cannot fail.
    let me = unsafe { libc::getuid() };
    crate::activity::procs::flatpak_apps_running(std::path::Path::new("/proc"), Some(me))
}

fn ask(s: &mut Store) {
    ask_with(s, &apps_open());
}

fn ask_with(s: &mut Store, open: &[String]) {
    s.words.said.remove(KEY);
    s.sources.asking = open.is_empty();
    if !open.is_empty() {
        s.say(KEY, t!("store-flatpak-apps-open"), Tone::Problem);
    }
}

fn turn_off(s: &mut Store) {
    let open = apps_open();
    turn_off_with(s, &open);
}

fn turn_off_with(s: &mut Store, open: &[String]) {
    if !crate::toolkit::window::persons_own(FLATPAK_OFF) || sources_busy(s) || updating(s) {
        return;
    }
    if !open.is_empty() {
        return ask_with(s, open);
    }
    start(s, OFF);
}

fn start(s: &mut Store, step: &'static str) {
    s.words.said.remove(KEY);
    begin(s, KEY, |d| {
        d.by_steps();
        d.say(t!("store-src-starting"));
    });
    s.working += 1;
    let on_line = s.heard_if(|s, line| s.dials.get_mut(KEY).is_some_and(|d| d.hear(line)));
    updates::admin_watching(&[step], on_line, s.then(move |s: &mut Store, res: Result<(), String>| {
        s.job_over();
        match res {
            Ok(()) => {
                settle(s, KEY, true, "");
                s.flatpak_changed();
                run::on_thread(move || finish_for_person(step == ON), |()| {});
            }
            Err(e) => {
                settle(s, KEY, false, t!("store-done-not"));
                s.say(KEY, e, Tone::Problem);
                s.flatpak_changed();
            }
        }
    }));
}

fn finish_for_person(on: bool) {
    if on {
        if let Some(add) = super::super::catalogue::flathub_at_login() {
            run::captured(&add, None);
        }
    }
    crate::common::style::apply_system_theme();
}

#[cfg(test)]
mod tests;
