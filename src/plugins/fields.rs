//! A plugin's settings fields.

use std::collections::BTreeMap;
use std::path::Path;

use crate::common::keyfile::KeyFile;
use crate::toolkit::t;

use super::manifest::{command, good_name, home_of, text, Plugin};
use super::menu::asked;
use super::notes::{plain_words, read_head, read_plain};

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Switch,
    Text,
    Choice(Vec<String>),
    Note(String),
    Button { run: Vec<String>, for_good: bool },
    List { from: String, remove: Option<Vec<String>>, asking: Asking, window: Option<Vec<String>> },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Asking {
    pub add: Option<Vec<String>>,
    pub edit: Option<Vec<String>>,
    pub ask: Vec<(String, String)>,
}

#[derive(Clone, Debug)]
pub struct Field {
    pub name: String,
    pub label: String,
    pub kind: Kind,
    pub default: String,
    pub choices_from: Option<String>,
    pub show_when: Option<(String, String)>,
}

pub const SHOW_WHEN_MAX: usize = 128;
pub const CHOICES_LEAST: usize = 2;

pub(super) fn show_when(group: &str, name: &str, at: usize, names: &[String], earlier: &[Field], said: &str,
             problems: &mut Vec<String>) -> Option<(String, String)> {
    if said.is_empty() {
        return None;
    }
    let mut refuse = |words: String| {
        problems.push(words);
        None
    };
    if said.chars().count() > SHOW_WHEN_MAX {
        return refuse(t!("plugins-showwhen-long", group = group, max = SHOW_WHEN_MAX));
    }
    let Some((other, want)) = said.split_once('=') else {
        return refuse(t!("plugins-showwhen-form", group = group));
    };
    let (other, want) = (other.trim(), want.trim());
    if !good_name(other) {
        return refuse(t!("plugins-showwhen-field-name", group = group));
    }
    if want.is_empty() || !is_plain(want, CHOICE_TEXT_MAX) {
        return refuse(t!("plugins-showwhen-value", group = group, max = CHOICE_TEXT_MAX));
    }
    if other == name {
        return refuse(t!("plugins-showwhen-own", group = group));
    }
    match names.iter().position(|n| n == other) {
        None => return refuse(t!("plugins-showwhen-unknown", group = group, other = other)),
        Some(i) if i > at => {
            return refuse(t!("plugins-showwhen-later", group = group, other = other));
        }
        Some(_) => {}
    }
    let o = earlier.iter().find(|f| f.name == other)?;
    if o.show_when.is_some() {
        return refuse(t!("plugins-showwhen-chained", group = group, other = other));
    }
    match &o.kind {
        Kind::Switch if !matches!(want, "true" | "false") => {
            return refuse(t!("plugins-showwhen-switch", group = group, other = other));
        }
        Kind::Choice(c) if o.choices_from.is_none() && !c.iter().any(|c| c == want) => {
            return refuse(t!("plugins-showwhen-not-choice", group = group, value = format!("{want:?}"), other = other));
        }
        Kind::Note(_) => return refuse(t!("plugins-showwhen-note", group = group, other = other)),
        Kind::Button { .. } => return refuse(t!("plugins-showwhen-button", group = group, other = other)),
        Kind::List { .. } => return refuse(t!("plugins-showwhen-list", group = group, other = other)),
        _ => {}
    }
    Some((other.to_string(), want.to_string()))
}

pub fn field_shown(p: &Plugin, f: &Field, values: &BTreeMap<String, String>, offered: &[(String, String)]) -> bool {
    if let Some((other, want)) = &f.show_when {
        let Some(o) = p.fields.iter().find(|o| o.name == *other) else { return false };
        let now = values.get(other).map(String::as_str).unwrap_or(&o.default);
        let met = match o.kind {
            Kind::Switch => (now == "true") == (want == "true"),
            _ => now == want,
        };
        if !met {
            return false;
        }
    }
    !(matches!(f.kind, Kind::Choice(_)) && f.choices_from.is_some() && offered.len() < CHOICES_LEAST)
}

pub const CHOICES_MAX: usize = 32;
pub const CHOICE_TEXT_MAX: usize = 48;
const CHOICES_FILE_MAX: u64 = 8192;

pub fn is_plain(text: &str, max: usize) -> bool {
    text.chars().count() <= max && plain_words(text, usize::MAX) == text
}

pub fn good_choices_file(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && !name.starts_with('.')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

fn plain_value(text: &str, max: usize) -> String {
    let whole = plain_words(text, usize::MAX);
    whole.chars().take(max).collect::<String>().trim_end().to_string()
}

pub fn choices_in(home: &Path, file: &str) -> Vec<(String, String)> {
    if !good_choices_file(file) {
        return Vec::new();
    }
    let Some(bytes) = read_plain(&home.join(file), CHOICES_FILE_MAX) else { return Vec::new() };
    let mut out: Vec<(String, String)> = Vec::new();
    for line in String::from_utf8_lossy(&bytes).lines() {
        let (value, label) = line.split_once('|').unwrap_or((line, line));
        let value = plain_value(value, CHOICE_TEXT_MAX);
        let label = plain_words(label, CHOICE_TEXT_MAX);
        if (value.is_empty() && label.is_empty()) || out.iter().any(|(v, _)| *v == value) {
            continue;
        }
        let label = if label.is_empty() { value.clone() } else { label };
        out.push((value, label));
        if out.len() == CHOICES_MAX {
            break;
        }
    }
    out
}

pub const LIST_ROWS: usize = 50;
pub const LIST_ROW_CHARS: usize = 200;
pub const LIST_ROW_MAX: usize = 2000;
const LIST_HEAD: u64 = 64 * 1024;
pub const WINDOW_ROWS: usize = 1000;
const WINDOW_HEAD: u64 = 256 * 1024;
pub const WITH_MAX: usize = 4;

pub fn rows_in(home: &Path, file: &str, window: bool) -> Vec<String> {
    if !good_choices_file(file) {
        return Vec::new();
    }
    let (most, head_max) = if window { (WINDOW_ROWS, WINDOW_HEAD) } else { (LIST_ROWS, LIST_HEAD) };
    let Some(head) = read_head(&home.join(file), head_max) else { return Vec::new() };
    let cut_off = head.len() as u64 == head_max && head.last() != Some(&b'\n');
    let text = String::from_utf8_lossy(&head);
    let mut lines: Vec<&str> = text.lines().collect();
    if cut_off {
        lines.pop();
    }
    lines.into_iter().map(|l| plain_value(l, LIST_ROW_MAX)).filter(|r| !r.is_empty()).take(most).collect()
}

pub fn shown_row(row: &str) -> String {
    plain_words(row, LIST_ROW_CHARS)
}

pub fn rows_of(id: &str, f: &Field) -> Vec<String> {
    match &f.kind {
        Kind::List { from, window, .. } => rows_in(&home_of(id), from, window.is_some()),
        _ => Vec::new(),
    }
}

pub fn with_of<'a>(p: &'a Plugin, name: &str) -> Option<&'a Field> {
    p.fields.iter().find(|f| matches!(&f.kind, Kind::List { window: Some(with), .. } if with.iter().any(|w| w == name)))
}

pub(super) fn check_with(fields: &[Field], problems: &mut Vec<String>) {
    let mut taken: Vec<&str> = Vec::new();
    for f in fields {
        let Kind::List { window: Some(with), .. } = &f.kind else { continue };
        let group = super::manifest::field_group(&f.name);
        for name in with {
            let fits = fields.iter().any(|o| o.name == *name && matches!(o.kind, Kind::Switch | Kind::Button { .. }));
            if !fits || taken.contains(&name.as_str()) {
                problems.push(t!("plugins-list-with-field", group = &group, name = name));
            }
            taken.push(name);
        }
    }
}

pub fn button_run(at: &Path, name: &str) -> Option<Vec<String>> {
    match super::manifest::check(at).ok()?.fields.into_iter().find(|f| f.name == name)?.kind {
        Kind::Button { run, .. } => Some(run),
        _ => None,
    }
}

pub fn remove_run(at: &Path, home: &Path, name: &str, row: &str) -> Option<Vec<String>> {
    let Kind::List { from, remove: Some(mut run), window, .. } = super::manifest::check(at).ok()?.fields.into_iter().find(|f| f.name == name)?.kind else { return None };
    rows_in(home, &from, window.is_some()).iter().any(|r| r == row).then(|| {
        run.push(row.to_string());
        run
    })
}

pub(super) fn list_asking(at: &Path, kf: &KeyFile, group: &str, problems: &mut Vec<String>) -> Option<Asking> {
    let mut run = |key: &str| match text(kf, group, key) {
        said if said.is_empty() => Some(None),
        said => command(at, group, &said, problems).map(Some),
    };
    let (add, edit) = (run("Add")?, run("Edit")?);
    let ask = asked(kf, group, problems)?;
    if (add.is_some() || edit.is_some()) == ask.is_empty() {
        problems.push(t!("plugins-list-ask-pairing", group = group));
        return None;
    }
    Some(Asking { add, edit, ask })
}

pub fn add_run(at: &Path, name: &str, answers: &[String]) -> Option<Vec<String>> {
    let Kind::List { asking: Asking { add: Some(run), ask, .. }, .. } = super::manifest::check(at).ok()?.fields.into_iter().find(|f| f.name == name)?.kind else { return None };
    super::menu::with_plain_answers(&run, ask.len(), answers)
}

pub fn edit_run(at: &Path, home: &Path, name: &str, row: &str, answers: &[String]) -> Option<Vec<String>> {
    let Kind::List { from, asking: Asking { edit: Some(mut run), ask, .. }, window, .. } = super::manifest::check(at).ok()?.fields.into_iter().find(|f| f.name == name)?.kind else { return None };
    if !rows_in(home, &from, window.is_some()).iter().any(|r| r == row) {
        return None;
    }
    run.push(row.to_string());
    super::menu::with_plain_answers(&run, ask.len(), answers)
}

pub fn row_values(row: &str, n: usize) -> Vec<String> {
    let parts: Vec<String> = row.splitn(n.max(1), " \u{2192} ").map(String::from).collect();
    if parts.len() == n { parts } else { vec![String::new(); n] }
}

pub const NOTE_MAX: usize = 1000;

pub fn note_of(id: &str, f: &Field) -> String {
    note_in(&home_of(id), f)
}

pub fn note_in(home: &Path, f: &Field) -> String {
    let Kind::Note(file) = &f.kind else { return String::new() };
    if !good_choices_file(file) {
        return String::new();
    }
    let Some(bytes) = read_plain(&home.join(file), CHOICES_FILE_MAX) else { return String::new() };
    String::from_utf8_lossy(&bytes).lines().map(|l| plain_words(l, NOTE_MAX)).find(|l| !l.is_empty()).unwrap_or_default()
}

pub fn choices_of(id: &str, f: &Field) -> Vec<(String, String)> {
    choices_of_in(&home_of(id), f)
}

pub fn choices_of_in(home: &Path, f: &Field) -> Vec<(String, String)> {
    let own = || match &f.kind {
        Kind::Choice(c) => c.iter().map(|c| (c.clone(), c.clone())).collect(),
        _ => Vec::new(),
    };
    match &f.choices_from {
        Some(file) => {
            let got = choices_in(home, file);
            if got.is_empty() { own() } else { got }
        }
        None => own(),
    }
}

#[cfg(test)]
mod tests;
