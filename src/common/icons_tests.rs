//! One icon and one word for each action.

use super::ALL;

const LOOSE: [(&str, &str, &str); 2] = [
    ("common/apps.rs", "\"starred-symbolic\", \"preferences-system-symbolic\"", "generic pictures for a program that has none"),
    ("compose/stopped.rs", "const AGAIN", "the compositor's own Try again, a program built apart"),
];

#[test]
fn each_action_has_its_own_icon() {
    for (i, (name, icon)) in ALL.iter().enumerate() {
        if let Some((other, _)) = ALL[..i].iter().find(|(_, o)| o == icon) {
            panic!("{name} and {other} are both {icon}: an icon does one job");
        }
    }
}

#[test]
fn an_actions_icon_is_named_only_in_icons_rs() {
    let lines = super::super::save_is_a_word::all_lines();
    let mut loose = Vec::new();
    for (file, line) in lines.iter().filter(|(f, _)| !f.starts_with("toolkit/") && f != "common/icons.rs") {
        for (name, icon) in ALL {
            if line.contains(&format!("\"{icon}\"")) && !LOOSE.iter().any(|(f, words, _)| f == file && line.contains(words)) {
                loose.push(format!("{file}: {icon} (use common::icons::{name}): {line}"));
            }
        }
    }
    assert!(loose.is_empty(), "an action's icon is written out loose; take it from common/icons.rs, or give another act its own icon: {loose:#?}");
    for (file, words, why) in LOOSE {
        assert!(lines.iter().any(|(f, l)| f == file && l.contains(words)), "{file}: {words} ({why}) is listed and gone from the source");
    }
}

fn english() -> Vec<(String, String)> {
    let dir = crate::common::source::root().join("share/lang/en");
    let mut all = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).flatten() {
        let text = std::fs::read_to_string(entry.path()).unwrap_or_default();
        let mut key = String::new();
        for line in text.lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let words = match line.split_once(" = ") {
                Some((k, w)) if !line.starts_with(' ') => {
                    key = k.trim().to_string();
                    w
                }
                _ => line,
            };
            if !key.ends_with("-keywords") {
                all.push((key.clone(), words.to_string()));
            }
        }
    }
    all
}

fn retired(words: &str) -> bool {
    let lower = words.to_lowercase().replace("forgotten password", "");
    let wordy: Vec<&str> = lower.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).collect();
    let forget = wordy.iter().any(|w| w.starts_with("forget") || w.starts_with("forgot"));
    let clear = wordy.iter().enumerate().any(|(i, w)| {
        ["clear", "cleared", "clearing", "clears"].contains(w)
            && (i == 0 || *w != "clear" || matches!(wordy.get(i + 1), Some(&("all" | "list" | "the" | "it" | "them" | "everything"))))
    });
    forget || clear
}

#[test]
fn the_retired_words_are_told() {
    assert!(retired("Forget network"));
    assert!(retired("Couldn't forget the device."));
    assert!(retired("Clear all"));
    assert!(retired("Trindle couldn't clear the list"));
    assert!(retired("The list was cleared"));
    assert!(!retired("Trindle keeps the screen clear."));
    assert!(!retired("Remove all"));
    assert!(!retired("Forgotten password"), "the heading where a lost disk password is set again");
}

#[test]
fn forget_and_clear_are_retired_from_english() {
    let found: Vec<_> = english().into_iter().filter(|(_, w)| retired(w)).collect();
    assert!(found.is_empty(), "Forget and Clear are retired: Remove takes a thing off a list, Delete destroys it: {found:#?}");
}

fn words_of(lang: &str) -> std::collections::HashMap<String, String> {
    let dir = crate::common::source::root().join("share/lang").join(lang);
    let mut all = std::collections::HashMap::new();
    for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).flatten() {
        if entry.path().extension().is_none_or(|x| x != "ftl") {
            continue;
        }
        for line in std::fs::read_to_string(entry.path()).unwrap_or_default().lines() {
            if let Some((key, words)) = line.split_once(" = ").filter(|(k, _)| !k.starts_with(['#', ' '])) {
                all.insert(key.trim().to_string(), words.trim().to_string());
            }
        }
    }
    all
}

#[test]
fn remove_delete_and_uninstall_are_three_words_in_every_language() {
    let english = words_of("en");
    let keys = |word: &str| -> Vec<String> {
        english.iter().filter(|(k, w)| *w == word && *k != "settings-keyboard-key-delete").map(|(k, _)| k.clone()).collect()
    };
    let acts = [("Remove", keys("Remove")), ("Delete", keys("Delete")), ("Uninstall", keys("Uninstall"))];
    assert!(acts.iter().all(|(_, k)| !k.is_empty()), "each act has a button of its word alone: {acts:?}");
    let langs = std::fs::read_dir(crate::common::source::root().join("share/lang")).expect("share/lang").flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned()).filter(|l| !l.starts_with("en"));
    for lang in langs {
        let words = words_of(&lang);
        let mut seen: Vec<(&str, &String)> = Vec::new();
        for (act, keys) in &acts {
            let said: std::collections::BTreeSet<&String> = keys.iter().filter_map(|k| words.get(k)).collect();
            assert!(said.len() <= 1, "{lang}: {act} is said more than one way: {said:?}");
            if let Some(word) = said.into_iter().next() {
                if let Some((other, _)) = seen.iter().find(|(_, w)| *w == word) {
                    panic!("{lang}: {act} and {other} are both {word}");
                }
                seen.push((act, word));
            }
        }
    }
}
