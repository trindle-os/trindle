//! The items a plugin adds to its ring icon's menu, read from its manifest.

use std::path::Path;

use crate::common::keyfile::KeyFile;
use crate::toolkit::t;

use super::fields::is_plain;
use super::manifest::{command, good_name, list, MANIFEST, text};

#[derive(Clone, Debug, PartialEq)]
pub struct MenuItem {
    pub id: String,
    pub label: String,
    pub run: Vec<String>,
    pub ask: Vec<(String, String)>,
}

pub const MENU_MAX: usize = 8;
pub const MENU_LABEL_MAX: usize = 32;
pub const ASK_MAX: usize = 3;
pub const ANSWER_MAX: usize = 200;

const NAMING_PARTS: [&str; 2] = ["Ring", "Float"];

pub(super) fn menu_items(at: &Path, kf: &KeyFile, problems: &mut Vec<String>) -> Vec<MenuItem> {
    let mut items: Vec<MenuItem> = Vec::new();
    let mut checked: Vec<String> = Vec::new();
    for part in NAMING_PARTS {
        let ids = list(kf, part, "Menu");
        if ids.len() > MENU_MAX {
            problems.push(t!("plugins-menu-too-many", part = part, n = ids.len(), max = MENU_MAX));
        }
        let mut named: Vec<String> = Vec::new();
        for id in ids.into_iter().take(MENU_MAX) {
            if named.contains(&id) {
                problems.push(t!("plugins-menu-twice", part = part, id = &id));
                continue;
            }
            named.push(id.clone());
            if checked.contains(&id) {
                continue;
            }
            checked.push(id.clone());
            items.extend(menu_item(at, kf, part, id, problems));
        }
    }
    items
}

fn menu_item(at: &Path, kf: &KeyFile, part: &str, id: String, problems: &mut Vec<String>) -> Option<MenuItem> {
    let group = format!("Menu {id}");
    if !good_name(&id) {
        problems.push(t!("plugins-menu-bad-id", id = &id));
        return None;
    }
    if !kf.has_group(&group) {
        problems.push(t!("plugins-menu-no-part", part = part, id = &id, group = &group));
        return None;
    }
    let label = text(kf, &group, "Label");
    if label.is_empty() {
        problems.push(t!("plugins-needs-label", group = &group));
    } else if !is_plain(&label, MENU_LABEL_MAX) {
        problems.push(t!("plugins-label-short-line", group = &group, max = MENU_LABEL_MAX));
    }
    let ask = asked(kf, &group, problems)?;
    let run = text(kf, &group, "Run");
    command(at, &group, &run, problems).filter(|_| !label.is_empty()).map(|argv| MenuItem { id, label, run: argv, ask })
}

pub(super) fn asked(kf: &KeyFile, group: &str, problems: &mut Vec<String>) -> Option<Vec<(String, String)>> {
    let (names, labels) = (list(kf, group, "Ask"), list(kf, group, "AskLabels"));
    if names.is_empty() && labels.is_empty() {
        return Some(Vec::new());
    }
    let before = problems.len();
    if names.len() != labels.len() {
        problems.push(t!("plugins-menu-ask-counts", group = group, names = names.len(), labels = labels.len()));
    } else if names.len() > ASK_MAX {
        problems.push(t!("plugins-menu-ask-too-many", group = group, n = names.len(), max = ASK_MAX));
    }
    for (n, name) in names.iter().enumerate() {
        if !good_name(name) {
            problems.push(t!("plugins-menu-ask-bad-name", group = group, name = name));
        } else if names[..n].contains(name) {
            problems.push(t!("plugins-menu-ask-twice", group = group, name = name));
        }
    }
    if let Some(label) = labels.iter().find(|l| !is_plain(l, MENU_LABEL_MAX)) {
        problems.push(t!("plugins-menu-ask-bad-label", group = group, label = label, max = MENU_LABEL_MAX));
    }
    (problems.len() == before).then(|| names.into_iter().zip(labels).collect())
}

pub fn plain_answer(typed: &str) -> String {
    super::notes::plain_words(typed, usize::MAX).chars().take(ANSWER_MAX).collect::<String>().trim_end().to_string()
}

pub fn with_answers(item: &MenuItem, answers: &[String]) -> Option<Vec<String>> {
    with_plain_answers(&item.run, item.ask.len(), answers)
}

pub fn with_plain_answers(run: &[String], asks: usize, answers: &[String]) -> Option<Vec<String>> {
    if answers.len() != asks {
        return None;
    }
    let plain: Vec<String> = answers.iter().map(|a| plain_answer(a)).collect();
    if plain.iter().any(String::is_empty) {
        return None;
    }
    Some(run.iter().cloned().chain(plain).collect())
}

fn menu_named(at: &Path, part: &str) -> Vec<MenuItem> {
    let Ok(kf) = KeyFile::load(&at.join(MANIFEST)) else { return Vec::new() };
    if !kf.has_group(part) {
        return Vec::new();
    }
    let ids = list(&kf, part, "Menu");
    let mut items = menu_items(at, &kf, &mut Vec::new());
    items.retain(|i| ids.contains(&i.id));
    items.sort_by_key(|i| ids.iter().position(|id| *id == i.id));
    items
}

pub fn menu_of(at: &Path) -> Vec<MenuItem> {
    menu_named(at, "Ring")
}

pub fn float_menu_of(at: &Path) -> Vec<MenuItem> {
    menu_named(at, "Float")
}

#[cfg(test)]
mod tests;
