//! Ring, or Bar where the bar is chosen.

use crate::common::{clipboard, desktops};
use crate::common::files::set_setting;
use crate::common::run::{self, spawn};
use crate::ring::notify;
use crate::settings::pictures;
use crate::settings::ui::{confirm, dropdown, group, line, on, page, why, Kit, Msg, Page, INSTALL_ICON, not_saved};
use crate::store::updates::admin_watching;
use crate::toolkit::widget::{button, card, note, row, switch, Length, Node};
use crate::toolkit::t;

const VOICE: &str = "voice";
const INSTALL: &str = "voice-install";
const REMOVE: &str = "voice-remove";
const TOOLS: &str = "voice-tools-remove";

#[derive(Default)]
pub struct Ring {
    window_names: bool,
    showing: bool,
    long: String,
    corner: String,
    forget: String,
    voice_installed: bool,
    voice_on: bool,
    tools_left: bool,
    working: Option<&'static str>,
    favourites: usize,
    copied: (usize, usize),
    desktops: usize,
    style: crate::ring::bar::Style,
    bar_names: bool,
    bar_where: crate::ring::bar::Where,
    screens: Vec<(String, String)>,
    seconds: u32,
}

const SCREENS_EVERY: u32 = 5;

const RING_ICON: &str = "view-app-grid-symbolic";

impl Ring {
    fn read(&mut self, kit: &Kit) {
        self.window_names = crate::common::files::setting("ring_window_names") != "no";
        self.style = crate::ring::bar::Style::chosen();
        self.bar_names = crate::ring::bar::titles_on();
        self.bar_where = crate::ring::bar::Where::chosen();
        self.read_screens(kit);
        self.showing = notify::showing();
        self.long = notify::how_long_setting();
        self.corner = notify::corner_setting();
        self.forget = clipboard::forget_setting();
        self.voice_installed = crate::voice::installed();
        self.voice_on = crate::voice::enabled();
        self.tools_left = self.voice_installed && !crate::voice::setup::tools_left().is_empty();
        let kept = crate::ring::store::favourites();
        self.favourites = if self.style == crate::ring::bar::Style::Bar { kept.len() } else { crate::common::favourites::on_ring(&kept) };
        self.desktops = desktops::count(&crate::common::files::setting(desktops::SETTING));
        let counted = kit.then_if::<Ring, (usize, usize)>(|me, _, copied| std::mem::replace(&mut me.copied, copied) != copied);
        run::on_thread(|| {
            let kept = clipboard::list();
            (kept.len(), kept.iter().filter(|i| i.pinned).count())
        }, counted);
    }

    fn read_screens(&self, kit: &Kit) {
        let got = kit.then_if::<Ring, Vec<(String, String)>>(|me, _, screens| std::mem::replace(&mut me.screens, screens) != me.screens);
        run::on_thread(|| crate::common::outputs::heads().map(|h| screen_words(&h)).unwrap_or_default(), got);
    }

    fn bar_screens(&self, kit: &Kit) -> Option<Node<Msg>> {
        use crate::ring::bar::{Where, SCREENS};
        let (options, chosen) = where_choices(&self.screens, &self.bar_where);
        if self.screens.len() < 2 && options.len() < 3 {
            return None;
        }
        let values: Vec<Where> = [Where::Every, Where::Main].into_iter().chain(options[2..].iter().map(|(n, _)| Where::Named(n.clone()))).collect();
        let words = options.into_iter().map(|(_, w)| w).collect();
        let pick = dropdown(SCREENS, words, Some(chosen), t!("settings-ring-bar-screens"), move |i| {
            let choice = values.get(i).cloned().unwrap_or(Where::Every);
            on::<Ring>(move |me, k| {
                if save_and_restyle(k, SCREENS, choice.value()) {
                    me.bar_where = choice.clone();
                }
            })
        });
        Some(line(t!("settings-ring-bar-screens")).key(SCREENS).control(pick).node(kit))
    }

    fn where_things_open(&self, kit: &Kit) -> Node<Msg> {
        use crate::common::ring_or_bar::STYLE;
        use crate::ring::bar::{Style, NAMES};
        let pick = dropdown(STYLE, vec![t!("settings-ring-where-ring").to_string(), t!("settings-ring-where-bar").to_string()],
                            Some(self.style as usize), t!("settings-ring-where"), |i| {
            let style = if i == 1 { Style::Bar } else { Style::Ring };
            let value = style.value();
            on::<Ring>(move |me, k| {
                if save_and_restyle(k, STYLE, value) {
                    me.style = style;
                }
            })
        });
        let choice = line(t!("settings-ring-where")).key(STYLE).control(pick).node(kit);
        let names = line(t!("settings-ring-bar-names"))
            .key(NAMES)
            .control(switch(self.bar_names, t!("settings-ring-bar-names"), |now| on::<Ring>(move |me, k| {
                if save_and_restyle(k, NAMES, if now { "yes" } else { "no" }) {
                    me.bar_names = now;
                }
            })))
            .node(kit);
        let rows = if self.style.shows_bar() {
            [Some(choice), Some(names), self.bar_screens(kit), Some(self.favourites(kit))].into_iter().flatten().collect()
        } else {
            vec![choice]
        };
        group(t!("settings-ring-where-title")).icon(RING_ICON)
            .rows(rows)
            .node(kit)
    }

    fn opening(&self, kit: &Kit) -> Node<Msg> {
        let names = line(t!("settings-ring-names"))
            .key("ring_window_names")
            .control(switch(self.window_names, t!("settings-ring-names"), |now| on::<Ring>(move |me, k| {
                if k.settle("ring_window_names", set_setting("ring_window_names", if now { "yes" } else { "no" }), not_saved()).is_some() {
                    me.window_names = now;
                }
            })))
            .node(kit);
        group(t!("settings-ring-opening")).icon(RING_ICON)
            .rows(vec![names, self.favourites(kit)])
            .node(kit)
    }

    fn favourites(&self, kit: &Kit) -> Node<Msg> {
        line(t!("settings-ring-favourites", n = self.favourites)).node(kit)
    }

    fn notifications(&self, kit: &Kit) -> Node<Msg> {
        let show = line(t!("settings-ring-notify-show"))
            .key("notifications")
            .control(switch(self.showing, t!("settings-ring-notify-show"), |now| on::<Ring>(move |me, k| {
                if k.settle("notifications", notify::set_showing(now), not_saved()).is_some() {
                    me.showing = now;
                }
            })))
            .node(kit);
        let chosen = notify::how_long_choices().iter().position(|(v, _)| *v == self.long);
        let pick = dropdown("notification_seconds", notify::how_long_choices().iter().map(|(_, w)| w.to_string()).collect(),
                            chosen, t!("settings-ring-notify-long"), |i| {
            let value = notify::how_long_choices()[i].0;
            on::<Ring>(move |me, k| {
                if k.settle("notification_seconds", notify::set_how_long(value), not_saved()).is_some() {
                    me.long = value.to_string();
                }
            })
        });
        let long = line(t!("settings-ring-notify-long"))
            .key("notification_seconds")
            .control(pick)
            .node(kit);
        let corner = notify::corner_choices().iter().position(|(v, _)| *v == self.corner);
        let where_ = dropdown("notification_corner", notify::corner_choices().iter().map(|(_, w)| w.to_string()).collect(),
                              corner, t!("settings-ring-notify-where"), |i| {
            let value = notify::corner_choices()[i].0;
            on::<Ring>(move |me, k| {
                if k.settle("notification_corner", notify::set_corner(value), not_saved()).is_some() {
                    me.corner = value.to_string();
                }
            })
        });
        let place = line(t!("settings-ring-notify-where"))
            .key("notification_corner")
            .control(where_)
            .node(kit);
        group(t!("settings-ring-notify-title")).icon(crate::common::icons::NOTIFICATIONS_ICON)
            .rows(vec![show, long, place])
            .node(kit)
    }

    fn desktops(&self, kit: &Kit) -> Node<Msg> {
        let pick = dropdown(desktops::SETTING, (1..=desktops::MOST).map(|n| n.to_string()).collect(),
                            Some(self.desktops.clamp(1, desktops::MOST) - 1), t!("settings-ring-desktops-count"), |i| {
            let n = i + 1;
            on::<Ring>(move |me, k| {
                if k.settle(desktops::SETTING, set_setting(desktops::SETTING, &n.to_string()), not_saved()).is_some() {
                    me.desktops = n;
                }
            })
        });
        let count = line(t!("settings-ring-desktops-count")).key(desktops::SETTING).control(pick).node(kit);
        group(t!("settings-ring-desktops-title")).icon(desktops::ICON)
            .rows(vec![count])
            .node(kit)
    }

    fn clipboard(&self, kit: &Kit) -> Node<Msg> {
        let chosen = clipboard::forget_choices().iter().position(|(v, _)| *v == self.forget);
        let pick = dropdown("clipboard_forget", clipboard::forget_choices().iter().map(|(_, w)| w.to_string()).collect(),
                            chosen, t!("settings-ring-clip-forget"), |i| {
            let value = clipboard::forget_choices()[i].0;
            on::<Ring>(move |me, k| {
                if k.settle("clipboard_forget", set_setting("clipboard_forget", value), not_saved()).is_some() {
                    me.forget = value.to_string();
                }
            })
        });
        let forget = line(t!("settings-ring-clip-forget"))
            .key("clipboard_forget")
            .control(pick)
            .node(kit);
        let (n, pinned) = self.copied;
        let kept = line(t!("settings-ring-clip-now")).sub(t!("settings-ring-clip-count", n = n, pinned = pinned)).node(kit);
        group(t!("settings-ring-clip-title")).icon(crate::common::icons::CLIPBOARD_ICON)
            .rows(vec![forget, kept])
            .node(kit)
    }

    fn voice(&self, kit: &Kit) -> Node<Msg> {
        if let Some(d) = kit.dials.get(VOICE) {
            let adding = self.working == Some(INSTALL);
            let sub = if adding { t!("settings-ring-voice-adding") } else if self.working == Some(TOOLS) { t!("settings-ring-voice-removing-tools") } else { t!("settings-ring-voice-removing") };
            let ring = row(vec![d.node(), note(d.words()).tone(d.tone())]).gap(8.0).width(Length::Shrink);
            return self.voice_card(kit, vec![line(t!("settings-ring-voice-control")).sub(sub).key(VOICE).control(ring).node(kit)]);
        }
        let rows = if self.voice_installed {
            let toggle = switch(self.voice_on, t!("settings-ring-voice-control"), |now| on::<Ring>(move |me, k| {
                if save_and_restart(k, "voice-switch", "voice", if now { "on" } else { "off" }) {
                    me.voice_on = now;
                }
            }));
            let control = line(t!("settings-ring-voice-control"))
                .key("voice-switch")
                .control(toggle)
                .node(kit);
            let remove = line(t!("settings-ring-voice-remove"))
                .key(VOICE)
                .control(confirm::<Ring>(VOICE, crate::common::icons::REMOVE_ICON, t!("settings-ring-voice-remove"), |me, k| me.voice_change(k, REMOVE)))
                .node(kit);
            let mut rows = vec![control, remove];
            if self.tools_left {
                rows.push(line(t!("settings-ring-voice-tools-left"))
                    .key(TOOLS)
                    .control(confirm::<Ring>(TOOLS, crate::common::icons::REMOVE_ICON, t!("settings-ring-voice-tools-remove"), |me, k| me.voice_change(k, TOOLS)))
                    .node(kit));
            }
            rows
        } else {
            let add = button(INSTALL_ICON, t!("settings-ring-voice-add"))
                .on_press(on::<Ring>(|me, k| me.voice_change(k, INSTALL)));
            vec![line(t!("settings-ring-voice-control"))
                .key(VOICE)
                .control(add)
                .node(kit)]
        };
        self.voice_card(kit, rows)
    }

    fn voice_card(&self, kit: &Kit, rows: Vec<Node<Msg>>) -> Node<Msg> {
        group(t!("settings-ring-voice-title")).icon("audio-input-microphone-symbolic")
            .rows(rows)
            .node(kit)
    }

    fn voice_change(&mut self, kit: &mut Kit, verb: &'static str) {
        if kit.working(VOICE) {
            return;
        }
        self.working = Some(verb);
        kit.hush(VOICE);
        let dial = kit.start(VOICE, if verb == INSTALL { t!("settings-ring-voice-working-add") } else if verb == TOOLS { t!("settings-ring-voice-working-tools") } else { t!("settings-ring-voice-working-remove") });
        if verb == INSTALL {
            dial.by_steps();
        } else {
            dial.expect(3.0);
        }
        let heard = kit.heard_if::<Ring>(|_, k, l| k.dial(VOICE).is_some_and(|d| d.hear(l)));
        let done = kit.then::<Ring, Result<(), String>>(move |me, k, res| {
            me.working = None;
            match res {
                Ok(()) => {
                    k.finish(VOICE, true, "");
                    spawn(&["trindle-ring", "--corners"]);
                }
                Err(err) => {
                    k.finish(VOICE, false, "");
                    k.say(VOICE, &voice_failed(verb, &err), false, true);
                }
            }
            me.read(k);
        });
        admin_watching(&[verb], heard, done);
    }
}

fn voice_failed(verb: &str, err: &str) -> String {
    let could_not = match verb {
        INSTALL => t!("settings-ring-voice-not-added"),
        TOOLS => t!("settings-ring-voice-tools-not-removed"),
        _ => t!("settings-ring-voice-not-removed"),
    };
    why(err, could_not)
}

fn screen_words(heads: &[crate::common::outputs::Head]) -> Vec<(String, String)> {
    let on: Vec<_> = heads.iter().filter(|h| h.enabled).collect();
    let named = |h: &crate::common::outputs::Head| format!("{} {}", h.make.trim(), h.model.trim()).trim().to_string();
    on.iter().map(|h| {
        let words = named(h);
        let alike = on.iter().filter(|o| named(o) == words).count() > 1;
        (h.name.clone(), if words.is_empty() || alike { h.name.clone() } else { words })
    }).collect()
}

fn where_choices(screens: &[(String, String)], chosen: &crate::ring::bar::Where) -> (Vec<(String, String)>, usize) {
    use crate::ring::bar::Where;
    let mut options = vec![(String::new(), t!("settings-ring-bar-screens-every").to_string()), (String::new(), t!("settings-ring-bar-screens-main").to_string())];
    options.extend(screens.iter().skip(1).cloned());
    let at = match chosen {
        Where::Every => 0,
        Where::Main => 1,
        Where::Named(n) => match options.iter().skip(2).position(|(name, _)| name == n) {
            Some(i) => i + 2,
            None => {
                options.push((n.clone(), n.clone()));
                options.len() - 1
            }
        },
    };
    (options, at)
}

fn title_for(style: crate::ring::bar::Style) -> &'static str {
    if style.shows_bar() { t!("settings-ring-where-bar") } else { t!("settings-ring-title") }
}

fn picture(style: crate::ring::bar::Style) -> Node<Msg> {
    let b = crate::toolkit::theme::bento();
    let art = if style.shows_bar() { pictures::bar() } else { pictures::ring() };
    card(art.height(Length::Fill)).height(Length::Fill).beside().span_grows(b.picture.0, b.picture.1, b.words)
}

#[cfg(test)]
impl Ring {
    pub(crate) fn made_up() -> Ring {
        Ring { window_names: true, showing: true, long: notify::how_long_choices()[1].0.to_string(), corner: notify::corner_choices()[0].0.to_string(), forget: clipboard::forget_choices()[1].0.to_string(),
               voice_installed: true, voice_on: true, tools_left: false, working: None, favourites: 6, copied: (12, 2), desktops: 4,
               style: crate::ring::bar::Style::Ring, bar_names: true, bar_where: crate::ring::bar::Where::Every,
               screens: vec![("eDP-1".into(), "Built-in".into()), ("HDMI-A-1".into(), "Dell U2419H".into())], seconds: 0 }
    }
}

fn save_and_restyle(kit: &mut Kit, key: &str, value: &str) -> bool {
    if kit.settle(key, set_setting(key, value), not_saved()).is_none() {
        return false;
    }
    spawn(&["trindle-ring", "--restyle"]);
    true
}

fn save_and_restart(kit: &mut Kit, key: &str, name: &str, value: &str) -> bool {
    if kit.settle(key, set_setting(name, value), not_saved()).is_none() {
        return false;
    }
    spawn(&["trindle-ring", "--corners"]);
    kit.lit(key);
    true
}

impl Page for Ring {
    fn id(&self) -> &'static str {
        "ring"
    }
    fn title(&self) -> &'static str {
        title_for(crate::ring::bar::Style::chosen())
    }
    fn icon(&self) -> &'static str {
        "view-app-grid-symbolic"
    }
    fn keywords(&self) -> &'static str {
        t!("settings-ring-keywords")
    }
    fn shown(&mut self, kit: &mut Kit) {
        self.read(kit);
    }
    fn conf_changed(&mut self, kit: &mut Kit) {
        self.read(kit);
    }
    fn screens_changed(&mut self, kit: &mut Kit) {
        self.read(kit);
    }
    fn second(&mut self, kit: &mut Kit) -> bool {
        self.seconds = self.seconds.wrapping_add(1);
        if self.seconds % SCREENS_EVERY == 0 {
            self.read_screens(kit);
        }
        false
    }
    fn view(&self, kit: &Kit) -> Node<Msg> {
        let mut cards = vec![self.where_things_open(kit)];
        if self.style.opens_ring() {
            cards.push(self.opening(kit));
        }
        cards.extend([self.notifications(kit), self.voice(kit), self.desktops(kit), self.clipboard(kit), picture(self.style)]);
        page(kit, self.title(), self.help(), cards)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(name: &str, make: &str, model: &str, enabled: bool) -> crate::common::outputs::Head {
        crate::common::outputs::Head { name: name.into(), description: String::new(), make: make.into(), model: model.into(), serial: String::new(),
            physical_size: (0, 0), modes: Vec::new(), current: None, enabled, position: (0, 0), turn: crate::common::outputs::Turn::Normal, scale: 1.0, varies_rate: false }
    }

    #[test]
    fn screens_are_named_by_maker_and_model_or_by_their_connector() {
        let heads = [screen("eDP-1", "", "", true), screen("HDMI-A-1", "Dell Inc.", "U2419H", true), screen("DP-1", "LG", "27UL", true),
                     screen("DP-2", "LG", "27UL", true), screen("DP-3", "Off", "One", false)];
        let words: Vec<String> = screen_words(&heads).into_iter().map(|(_, w)| w).collect();
        assert_eq!(words, ["eDP-1", "Dell Inc. U2419H", "DP-1", "DP-2"], "none given, or two alike: the connector; a screen that is off is not listed");
    }

    #[test]
    fn the_bar_can_go_on_every_screen_the_main_one_or_each_other_one_plugged_in() {
        use crate::ring::bar::Where;
        let screens = vec![("eDP-1".to_string(), "Built-in".to_string()), ("HDMI-A-1".to_string(), "Dell".to_string())];
        let (options, at) = where_choices(&screens, &Where::Every);
        let words: Vec<&str> = options.iter().map(|(_, w)| w.as_str()).collect();
        assert_eq!(words, [t!("settings-ring-bar-screens-every"), t!("settings-ring-bar-screens-main"), "Dell"], "the main screen is not offered twice");
        assert_eq!(at, 0);
        assert_eq!(where_choices(&screens, &Where::Main).1, 1);
        assert_eq!(where_choices(&screens, &Where::Named("HDMI-A-1".into())).1, 2);
        let (gone, at) = where_choices(&screens, &Where::Named("DP-2".into()));
        assert_eq!((gone[at].1.as_str(), at), ("DP-2", 3), "a chosen screen unplugged is still the choice, by its name");
    }

    #[test]
    fn the_page_names_only_the_ring_or_the_bar_whichever_is_chosen() {
        use crate::ring::bar::Style;
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let kit = Kit::new(events, asks, None, None);
        let choice = [t!("settings-ring-where-title"), t!("settings-ring-where"), t!("settings-ring-where-ring"), t!("settings-ring-where-bar")];
        for (style, banned, title) in [(Style::Bar, "ring", t!("settings-ring-where-bar")), (Style::Ring, "bar", t!("settings-ring-title"))] {
            let me = Ring { style, ..Ring::made_up() };
            let said = crate::common::ring_or_bar::with_bar(style.shows_bar(), || me.view(&kit).said());
            assert_eq!(said.first().map(String::as_str), Some(title), "{style:?}: the page's name");
            let named: Vec<&String> = said.iter().skip(1).filter(|w| !choice.contains(&w.as_str()))
                .filter(|w| w.to_lowercase().split(|c: char| !c.is_alphabetic()).any(|p| p == banned)).collect();
            assert!(named.is_empty(), "{style:?}: {named:?}");
            let has = |words: &str| said.iter().any(|w| w == words);
            assert_eq!(has(t!("settings-ring-bar-names")), style.shows_bar(), "{style:?}: the bar's own lines");
            assert_eq!(has(t!("settings-ring-names")), style.opens_ring(), "{style:?}: the ring's own lines");
            assert!(has(t!("settings-ring-where")), "{style:?}: the choice is always there");
        }
    }

    #[test]
    fn a_voice_change_that_failed_is_said_in_the_pages_own_words() {
        assert_eq!(voice_failed(INSTALL, "trindle-voice: whisper.cpp build exited 2"), t!("settings-ring-voice-not-added"));
        assert_eq!(voice_failed(TOOLS, "trindle-admin: apt-get busy"), t!("settings-ring-voice-tools-not-removed"));
        assert_eq!(voice_failed("voice-remove", "x"), t!("settings-ring-voice-not-removed"));
    }
}
