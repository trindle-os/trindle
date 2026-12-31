//! A plugin's list field.

use crate::common::run;
use crate::plugins::{self, plain_answer, Asking, Field, Kind, Plugin, ANSWER_MAX};
use crate::settings::ui::{line, on, Msg};
use crate::toolkit::t;
use crate::toolkit::widget::{button, entry, row, space, word_button, Length, Node};

use super::{field_key, text_hint, Plugins, TEXT_WIDTH};
use crate::common::icons::{ADD_ICON, COPY_ICON, EDIT_ICON, REMOVE_ICON};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Form {
    id: String,
    field: String,
    row: Option<String>,
    answers: Vec<String>,
    saving: bool,
}

impl Form {
    fn ready(&self) -> bool {
        self.answers.iter().all(|a| !plain_answer(a).is_empty())
    }

    pub(super) fn command(&self) -> Option<Vec<String>> {
        let verb = if self.row.is_some() { "edit" } else { "add" };
        let mut argv: Vec<String> = ["trindle-plugin", "run", &self.id, verb, &self.field].map(String::from).into();
        argv.extend(self.row.clone());
        argv.extend(self.answers.iter().map(|a| plain_answer(a)));
        self.ready().then_some(argv)
    }
}

impl Plugins {
    pub(super) fn list_rows(&self, kit: &crate::settings::ui::Kit, p: &Plugin, f: &Field) -> Vec<Node<Msg>> {
        let Kind::List { asking, window, .. } = &f.kind else { return Vec::new() };
        let mut head = line(f.label.clone()).key(field_key(&p.id, &f.name));
        if window.is_some() {
            return vec![head.control(super::window::open_button(p, f)).node(kit)];
        }
        if let Some(add) = self.add_button(p, f, asking) {
            head = head.control(add);
        }
        let mut out = vec![head.node(kit)];
        out.extend(self.form_for(kit, p, f, None));
        let rows = self.lists.get(&(p.id.clone(), f.name.clone())).cloned().unwrap_or_default();
        for (n, row) in rows.iter().enumerate() {
            out.extend(self.list_row(kit, p, f, n, row));
        }
        out
    }

    pub(super) fn add_button(&self, p: &Plugin, f: &Field, asking: &Asking) -> Option<Node<Msg>> {
        asking.add.is_some().then(|| button(ADD_ICON, t!("settings-plugins-list-add")).on_press(opening(p, f, None, asking)))
    }

    pub(super) fn form_for(&self, kit: &crate::settings::ui::Kit, p: &Plugin, f: &Field, row: Option<&str>) -> Vec<Node<Msg>> {
        let Kind::List { asking, .. } = &f.kind else { return Vec::new() };
        self.asking.as_ref().filter(|a| a.id == p.id && a.field == f.name && a.row.as_deref() == row)
            .map(|form| form_rows(kit, form, asking)).unwrap_or_default()
    }

    pub(super) fn list_row(&self, kit: &crate::settings::ui::Kit, p: &Plugin, f: &Field, n: usize, row: &str) -> Vec<Node<Msg>> {
        let Kind::List { remove, asking, .. } = &f.kind else { return Vec::new() };
        let key = format!("{}:{n}", field_key(&p.id, &f.name));
        let (text, id, name, said) = (row.to_string(), p.id.clone(), f.name.clone(), key.clone());
        let mut item = line(plugins::shown_row(row)).key(key).control(button(COPY_ICON, t!("settings-plugins-list-copy")).on_press(on::<Plugins>(move |_, _| {
            crate::common::clipboard::copy_text(&text);
        })));
        if asking.edit.is_some() {
            item = item.control(button(EDIT_ICON, t!("settings-plugins-list-edit")).on_press(opening(p, f, Some(row), asking)));
        }
        if remove.is_some() {
            let row = row.to_string();
            item = item.control(button(REMOVE_ICON, t!("settings-plugins-list-remove")).on_press(on::<Plugins>(move |_, k| {
                let started = run::spawn(&["trindle-plugin", "run", &id, "remove", &name, &row]);
                k.started(&said, started, t!("settings-plugins-field-failed"));
            })));
        }
        let mut out = vec![item.node(kit)];
        out.extend(self.form_for(kit, p, f, Some(row)));
        out
    }
}

fn opening(p: &Plugin, f: &Field, row: Option<&str>, asking: &Asking) -> Msg {
    let answers = row.map_or_else(|| vec![String::new(); asking.ask.len()], |r| plugins::row_values(r, asking.ask.len()));
    let form = Form { id: p.id.clone(), field: f.name.clone(), row: row.map(String::from), answers, saving: false };
    on::<Plugins>(move |me, _| me.asking = Some(form.clone()))
}

fn saved(me: &mut Plugins, k: &mut crate::settings::ui::Kit, key: &str, sent: &Form, ok: bool) {
    let same = |f: &Form| (&f.id, &f.field, &f.row) == (&sent.id, &sent.field, &sent.row);
    if !me.asking.as_ref().is_some_and(same) {
        return;
    }
    if ok {
        me.asking = None;
    } else {
        if let Some(f) = me.asking.as_mut() {
            f.saving = false;
        }
        k.say(key, t!("settings-plugins-list-not-taken"), false, false);
    }
}

fn form_rows(kit: &crate::settings::ui::Kit, form: &Form, asking: &Asking) -> Vec<Node<Msg>> {
    let key = field_key(&form.id, &form.field);
    let save = || {
        let key = key.clone();
        on::<Plugins>(move |me, k| {
            let Some(form) = me.asking.as_mut().filter(|f| !f.saving) else { return };
            let Some(argv) = form.command() else { return };
            form.saving = true;
            let sent = form.clone();
            let key = key.clone();
            let back = k.then(move |me: &mut Plugins, k, ok: bool| saved(me, k, &key, &sent, ok));
            run::capture(&argv.iter().map(String::as_str).collect::<Vec<_>>(), None, move |ok, _, _| back(ok));
        })
    };
    let last = asking.ask.len().saturating_sub(1);
    let mut out: Vec<Node<Msg>> = asking.ask.iter().enumerate().map(|(n, (_, words))| {
        let mut typing = entry(form.answers[n].clone(), text_hint(words), move |text| {
            let text = text.clone();
            on::<Plugins>(move |me, _| {
                if let Some(a) = me.asking.as_mut().and_then(|f| f.answers.get_mut(n)) {
                    *a = text.chars().take(ANSWER_MAX).collect();
                }
            })
        }).spoken(words.clone()).width(Length::Fixed(TEXT_WIDTH)).key(format!("{key}:ask{n}"));
        if n == last {
            typing = typing.on_submit(save());
        }
        line(words.clone()).key(format!("{key}:ask-line{n}")).control(typing).node(kit)
    }).collect();
    let saving = if form.ready() { word_button(t!("settings-plugins-list-save")).on_press(save()) } else { space() };
    let cancel = word_button(t!("settings-plugins-list-cancel")).on_press(on::<Plugins>(|me, _| me.asking = None));
    out.push(row(vec![space(), cancel, saving]).gap(8.0).width(Length::Fill));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::ui::{Do, Kit, Page as _};
    use crate::toolkit::event::Loop;

    fn asking(add: bool, edit: bool) -> Asking {
        let run = |verb: &str| Some(vec!["bin/talk".to_string(), verb.to_string()]);
        let ask = if add || edit { vec![("heard".to_string(), "Heard as".to_string()), ("say".to_string(), "Should be".to_string())] } else { Vec::new() };
        Asking { add: if add { run("add") } else { None }, edit: if edit { run("edit") } else { None }, ask }
    }

    fn page(asking: Asking, rows: &[&str]) -> Plugins {
        let mut me = Plugins::made_up();
        let list = Field {
            name: "words".into(), label: "Corrections".into(), default: String::new(), choices_from: None, show_when: None,
            kind: Kind::List { from: "words.txt".into(), remove: None, asking, window: None },
        };
        me.all[1].fields.push(list);
        me.lists.insert(("org.example.Weather".into(), "words".into()), rows.iter().map(|r| r.to_string()).collect());
        me
    }

    fn buttons_of(me: &Plugins) -> Vec<String> {
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        me.view(&Kit::new(events, asks, None, None)).buttons().into_iter().map(|b| b.0).collect()
    }

    fn count(all: &[String], word: &str) -> usize {
        all.iter().filter(|b| *b == word).count()
    }

    #[test]
    fn add_and_edit_buttons_appear_only_when_the_plugin_gives_the_keys() {
        let rows = ["teh \u{2192} the", "wierd \u{2192} weird"];
        let none = buttons_of(&page(asking(false, false), &rows));
        assert_eq!((count(&none, "Add"), count(&none, "Edit")), (0, 0));
        let add = buttons_of(&page(asking(true, false), &rows));
        assert_eq!((count(&add, "Add"), count(&add, "Edit")), (1, 0));
        let edit = buttons_of(&page(asking(false, true), &rows));
        assert_eq!((count(&edit, "Add"), count(&edit, "Edit")), (0, 2), "an Edit on each row");
        let both = buttons_of(&page(asking(true, true), &[]));
        assert_eq!((count(&both, "Add"), count(&both, "Edit")), (1, 0), "a list with Add shows with no rows, to add the first");
        assert_eq!(count(&buttons_of(&page(asking(false, false), &[])), "Copy"), 0, "a list with no rows and no Add is not shown");
    }

    #[test]
    fn the_boxes_open_under_the_row_they_change_and_save_waits_for_every_box() {
        let mut me = page(asking(true, true), &["teh \u{2192} the"]);
        let form = |row: Option<&str>, answers: [&str; 2]| Form {
            id: "org.example.Weather".into(), field: "words".into(), row: row.map(String::from), answers: answers.map(String::from).into(), saving: false,
        };
        me.asking = Some(form(None, ["", ""]));
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let said = me.view(&Kit::new(events, asks, None, None)).said();
        assert!(said.contains(&"Heard as".to_string()) && said.contains(&"Should be".to_string()), "{said:?}");
        assert!(!buttons_of(&me).contains(&"Save".to_string()), "no Save while a box is empty");
        me.asking = Some(form(Some("teh \u{2192} the"), ["teh", "the"]));
        assert!(buttons_of(&me).contains(&"Save".to_string()));
        me.asking = Some(Form { id: "org.example.Pair".into(), ..form(None, ["a", "b"]) });
        assert!(!buttons_of(&me).contains(&"Save".to_string()), "boxes for another plugin's list are not drawn here");
    }

    #[test]
    fn a_refused_save_keeps_the_boxes_and_the_typing_and_a_taken_one_closes_them() {
        let mut me = page(asking(true, true), &[]);
        let typed = Form { id: "org.example.Weather".into(), field: "words".into(), row: None, answers: vec!["teh".into(), "the".into()], saving: true };
        me.asking = Some(typed.clone());
        let events = Loop::new();
        let mut kit = Kit::new(events.clone(), events.post(|_: Do| {}), None, None);
        let key = field_key("org.example.Weather", "words");
        saved(&mut me, &mut kit, &key, &typed, false);
        assert_eq!(me.asking.as_ref().map(|f| (f.answers.clone(), f.saving)), Some((typed.answers.clone(), false)), "the typing stays, and Save works again");
        assert!(me.view(&kit).said().iter().any(|w| w == t!("settings-plugins-list-not-taken")), "{:?}", me.view(&kit).said());
        let other = Form { row: Some("teh \u{2192} the".into()), saving: false, ..typed.clone() };
        me.asking = Some(other.clone());
        saved(&mut me, &mut kit, &key, &typed, true);
        assert_eq!(me.asking, Some(other), "another row's boxes stay");
        me.asking = Some(typed.clone());
        saved(&mut me, &mut kit, &key, &typed, true);
        assert!(me.asking.is_none(), "taken, the boxes close");
    }

    #[test]
    fn save_runs_the_add_or_edit_with_one_plain_argument_for_each_box() {
        let form = |row: Option<&str>, answers: &[&str]| Form {
            id: "org.example.Talk".into(), field: "words".into(), row: row.map(String::from), answers: answers.iter().map(|a| a.to_string()).collect(), saving: false,
        };
        let words = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(form(None, &["teh", " the\u{7} end "]).command(), Some(words(&["trindle-plugin", "run", "org.example.Talk", "add", "words", "teh", "the end"])));
        assert_eq!(form(Some("row"), &["a", "b"]).command(), Some(words(&["trindle-plugin", "run", "org.example.Talk", "edit", "words", "row", "a", "b"])));
        assert_eq!(form(None, &["teh", "  "]).command(), None, "an empty box runs nothing");
        let long = "x".repeat(900);
        assert_eq!(form(None, &[&long]).command().unwrap()[5].chars().count(), 200);
    }
}
