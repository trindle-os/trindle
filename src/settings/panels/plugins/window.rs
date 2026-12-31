//! A plugin's list in a window of its own (`Window=true`).

use crate::plugins::{Field, Kind, Plugin};
use crate::settings::ui::{on, Kit, Msg};
use crate::toolkit::t;
use crate::toolkit::widget::{button, card, column, entry, note, row, scroll, space, title, Length, Node};

use super::{field_key, Plugins};
use crate::common::icons::{CLOSE_ICON, OPEN_ICON};

pub(super) const SHOWN_MOST: usize = 100;
const WIDE: f32 = 640.0;
const TALL: f32 = 640.0;
const ROOM: f32 = 24.0;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Open {
    pub(super) id: String,
    pub(super) field: String,
    pub(super) search: String,
    pub(super) seen: f32,
    pub(super) going: bool,
}

pub(super) fn matching<'a>(rows: &'a [String], search: &str) -> Vec<(usize, &'a String)> {
    let want = search.trim().to_lowercase();
    rows.iter().enumerate().filter(|(_, r)| want.is_empty() || r.to_lowercase().contains(&want)).collect()
}

pub(super) fn opening(p: &Plugin, f: &Field) -> Msg {
    let (id, field) = (p.id.clone(), f.name.clone());
    on::<Plugins>(move |me, k| {
        me.asking = None;
        me.window = Some(Open { id: id.clone(), field: field.clone(), search: String::new(), seen: 0.0, going: false });
        let step = k.each::<Plugins, f32>(|me, _, t| {
            if let Some(w) = me.window.as_mut().filter(|w| !w.going) {
                w.seen = t;
            }
        });
        crate::toolkit::motion::fade(&k.events, step, || {});
    })
}

pub(super) fn closing() -> Msg {
    on::<Plugins>(|me, k| me.close_window(k))
}

impl Plugins {
    pub(super) fn close_window(&mut self, k: &mut Kit) {
        let Some(w) = self.window.as_mut().filter(|w| !w.going) else { return };
        w.going = true;
        let from = w.seen;
        let step = k.each::<Plugins, f32>(move |me, _, t| {
            if let Some(w) = me.window.as_mut().filter(|w| w.going) {
                w.seen = from * (1.0 - t);
            }
        });
        let done = k.then::<Plugins, ()>(|me, _, ()| {
            if me.window.as_ref().is_some_and(|w| w.going) {
                me.window = None;
                me.asking = None;
            }
        });
        crate::toolkit::motion::fade(&k.events, step, move || done(()));
    }

    pub(super) fn window_over(&self, kit: &Kit, room: (f32, f32)) -> Option<(Node<Msg>, Msg)> {
        let open = self.window.as_ref()?;
        let p = self.all.iter().find(|p| p.id == open.id)?;
        let f = p.fields.iter().find(|f| f.name == open.field)?;
        let Kind::List { window: Some(with), asking, .. } = &f.kind else { return None };
        let rows = self.lists.get(&(p.id.clone(), f.name.clone())).cloned().unwrap_or_default();
        let head = row(vec![title(f.label.clone()), space(), button(CLOSE_ICON, t!("settings-plugins-window-close")).on_press(closing())]).gap(8.0);
        let mut top = vec![head];
        for name in with {
            top.extend(p.fields.iter().filter(|o| o.name == *name).flat_map(|o| self.field_row(kit, p, o)));
        }
        let search = entry(open.search.clone(), t!("settings-plugins-window-search"), |text| {
            let text = text.clone();
            on::<Plugins>(move |me, _| {
                if let Some(w) = me.window.as_mut() {
                    w.search = text.chars().take(crate::plugins::ANSWER_MAX).collect();
                }
            })
        }).key(format!("{}:search", field_key(&p.id, &f.name))).width(Length::Fill);
        let mut tools = vec![search];
        tools.extend(self.add_button(p, f, asking));
        top.push(row(tools).gap(8.0).width(Length::Fill));
        top.extend(self.form_for(kit, p, f, None));
        let found = matching(&rows, &open.search);
        let mut list: Vec<Node<Msg>> = found.iter().take(SHOWN_MOST).flat_map(|(n, r)| self.list_row(kit, p, f, *n, r)).collect();
        if found.is_empty() {
            list.push(note(if rows.is_empty() { t!("settings-plugins-window-empty") } else { t!("settings-plugins-window-no-match") }));
        } else if found.len() > SHOWN_MOST {
            list.push(note(t!("settings-plugins-window-count", shown = SHOWN_MOST, all = found.len())));
        }
        top.push(scroll(format!("{}:rows", field_key(&p.id, &f.name)), column(list).gap(0.0).width(Length::Fill)).height(Length::Fill));
        let (w, h) = (WIDE.min(room.0 - 2.0 * ROOM).max(0.0), TALL.min(room.1 - 2.0 * ROOM).max(0.0));
        let panel = card(column(top).gap(8.0).width(Length::Fill).height(Length::Fill)).floats()
            .width(Length::Fixed(w)).height(Length::Fixed(h)).opacity(open.seen);
        Some((panel, closing()))
    }
}

pub(super) fn open_button(p: &Plugin, f: &Field) -> Node<Msg> {
    button(OPEN_ICON, t!("settings-plugins-window-open")).on_press(opening(p, f))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::Asking;
    use crate::settings::ui::{Do, Page as _};
    use crate::toolkit::event::Loop;
    use crate::toolkit::input::{Input, Keysym, Mods};

    const ID: &str = "org.example.Weather";

    fn talk(rows: &[&str]) -> Plugins {
        let mut me = Plugins::made_up();
        let field = |name: &str, label: &str, kind: Kind| Field {
            name: name.into(), label: label.into(), kind, default: String::new(), choices_from: None, show_when: None,
        };
        let with = Some(vec!["history".to_string(), "clearhistory".to_string()]);
        let remove = Some(vec!["bin/talk".to_string(), "forget-history".to_string()]);
        me.all[1].fields.extend([
            field("history_list", "History", Kind::List { from: "history-shown.txt".into(), remove, asking: Asking::default(), window: with }),
            field("history", "Keep history", Kind::Switch),
            field("clearhistory", "Delete history", Kind::Button { run: vec!["bin/talk".into(), "clear-history".into()], for_good: true }),
        ]);
        me.lists.insert((ID.into(), "history_list".into()), rows.iter().map(|r| r.to_string()).collect());
        me
    }

    fn kit() -> Kit {
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        Kit::new(events, asks, None, None)
    }

    fn opened(mut me: Plugins, search: &str) -> Plugins {
        me.window = Some(Open { id: ID.into(), field: "history_list".into(), search: search.into(), seen: 1.0, going: false });
        me
    }

    fn over(me: &Plugins) -> Node<Msg> {
        me.over(&kit(), (1180.0, 800.0)).expect("the window is open").0
    }

    #[test]
    fn the_page_shows_a_window_list_as_its_label_and_open_and_keeps_what_the_window_holds_off_it() {
        let me = talk(&["hello there", "second row"]);
        let page = me.view(&kit());
        let said = page.said();
        assert!(said.contains(&"History".to_string()) && said.contains(&"button: Open".to_string()), "{said:?}");
        for gone in ["hello there", "switch: Keep history", "button: Delete history"] {
            assert!(!said.iter().any(|s| s == gone), "{gone:?} is in the window only: {said:?}");
        }
        assert!(me.over(&kit(), (1180.0, 800.0)).is_none(), "nothing over the page until Open is pressed");
        assert!(talk(&[]).view(&kit()).said().contains(&"button: Open".to_string()), "an empty list still opens, for its switch and button");
    }

    #[test]
    fn the_window_holds_its_switch_its_red_delete_a_search_and_every_row() {
        let me = opened(talk(&["hello there", "second row"]), "");
        let win = over(&me);
        let said = win.said();
        for want in ["History", "switch: Keep history", "button: Delete history", "entry: Search", "hello there", "second row", "button: Close"] {
            assert!(said.iter().any(|s| s == want), "{want:?} not in {said:?}");
        }
        assert!(win.for_good().is_empty(), "Delete history is not red until pressed once");
        let mut armed = me;
        armed.sure = Some(field_key(ID, "clearhistory"));
        assert_eq!(over(&armed).for_good(), ["Delete history"], "pressed once, it is the red button that deletes for good");
        assert_eq!(win.buttons().iter().filter(|b| b.0 == "Remove").count(), 2);
    }

    #[test]
    fn the_search_keeps_the_rows_holding_it_anywhere_in_any_case() {
        let said = over(&opened(talk(&["Hello there", "second row", "THERE again"]), "tHeRe")).said();
        assert!(said.contains(&"Hello there".to_string()) && said.contains(&"THERE again".to_string()), "{said:?}");
        assert!(!said.contains(&"second row".to_string()));
        assert!(over(&opened(talk(&["a"]), "zzz")).said().contains(&"No matches".to_string()));
        assert!(over(&opened(talk(&[]), "")).said().contains(&"Nothing yet".to_string()));
    }

    #[test]
    fn a_long_list_draws_a_hundred_and_says_how_many_match() {
        let rows: Vec<String> = (0..250).map(|n| format!("row {n}")).collect();
        let me = opened(talk(&rows.iter().map(String::as_str).collect::<Vec<_>>()), "");
        let said = over(&me).said();
        assert_eq!(said.iter().filter(|s| s.starts_with("row ")).count(), SHOWN_MOST);
        assert!(said.contains(&"100 of 250".to_string()), "{said:?}");
        let narrowed = over(&opened(talk(&rows.iter().map(String::as_str).collect::<Vec<_>>()), "row 24")).said();
        assert_eq!(narrowed.iter().filter(|s| s.starts_with("row ")).count(), 11, "row 24 and row 240 to 249");
    }

    #[test]
    fn escape_and_close_fade_the_window_out_once() {
        let mut me = opened(talk(&["a"]), "");
        let escape = Input::Key { sym: Keysym::Escape, text: None, mods: Mods::default(), repeat: false };
        assert!(me.intercept(&escape).is_some(), "Escape closes the window");
        let mut k = kit();
        me.close_window(&mut k);
        assert!(me.window.as_ref().is_some_and(|w| w.going), "it fades out before it goes");
        assert!(me.over(&k, (1180.0, 800.0)).is_some(), "still drawn while it fades");
        assert!(me.intercept(&escape).is_none(), "a window going is not closed twice");
        assert!(talk(&["a"]).intercept(&escape).is_none(), "no window, Escape is left to the rest of Settings");
    }

    #[test]
    fn the_window_keeps_inside_a_small_settings_window() {
        let me = opened(talk(&["a"]), "");
        assert!(me.over(&kit(), (560.0, 480.0)).is_some());
        assert_eq!(matching(&["Ab".to_string(), "c".to_string()], " a "), [(0, &"Ab".to_string())], "spaces round a search are not looked for");
    }

    #[test]
    #[ignore]
    fn shoot_the_history_window() {
        let rows = ["send the report to John Smith on Monday", "book the room for ten o'clock", "remind me to call 07700 900123"];
        crate::settings::ui::stand::shoot_both(Box::new(opened(talk(&rows), "")), "talk-history-window", (1180.0, 800.0));
        crate::settings::ui::stand::shoot_both(Box::new(talk(&rows)), "talk-history-page", (1180.0, 800.0));
        let mut armed = opened(talk(&rows), "");
        armed.sure = Some(field_key(ID, "clearhistory"));
        crate::settings::ui::stand::shoot_both(Box::new(armed), "talk-history-delete-armed", (1180.0, 800.0));
        let mut me = talk(&[]);
        let ask = vec![("heard".to_string(), "Heard as".to_string()), ("say".to_string(), "Should be".to_string())];
        let asking = Asking { add: Some(vec!["bin/talk".into(), "add".into()]), edit: Some(vec!["bin/talk".into(), "edit".into()]), ask };
        me.all[1].fields.push(Field {
            name: "words".into(), label: "Corrections".into(), default: String::new(), choices_from: None, show_when: None,
            kind: Kind::List { from: "words-shown.txt".into(), remove: Some(vec!["bin/talk".into(), "forget".into()]), asking, window: Some(Vec::new()) },
        });
        me.lists.insert((ID.into(), "words".into()), ["teh \u{2192} the", "trindel \u{2192} Trindle", "wierd \u{2192} weird"].map(String::from).into());
        me.window = Some(Open { id: ID.into(), field: "words".into(), search: String::new(), seen: 1.0, going: false });
        crate::settings::ui::stand::shoot_both(Box::new(me), "talk-corrections-window", (1180.0, 800.0));
    }
}
