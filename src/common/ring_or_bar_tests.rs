//! A desktop with the bar never reads "ring", and one with the ring never reads of the bar.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const OTHER_SENSE: &[&str] = &["activity-help-4", "settings-help-topics-disks-p1", "settings-help-topics-activity-p4",
                               "settings-users-finger-right-ring", "settings-users-finger-left-ring"];

const RING_ONLY: &[&str] = &["installer-live-caption", "installer-live-open", "installer-live-tab", "ring-quick-brightness-fixed",
                             "settings-ring-title", "settings-ring-opening",
                             "settings-common-ring-name", "installer-tour-ring", "installer-tour-ring-corner",
                             "settings-help-topics-welcome-pic2", "settings-help-topics-sound-tip5"];

const MANIFEST_SECTION: &[&str] = &["plugins-hooks-nothing"];

const NAMES_BOTH: &[&str] = &["settings-ring-where-title", "installer-missing-ring-or-bar", "settings-ring-where-ring", "settings-ring-keywords",
                              "settings-keyboard-keywords", "settings-help-topics-switcher-keywords",
                              "settings-help-topics-sound-keywords"];

fn files(dir: &Path, ending: &str, into: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, ending, into);
        } else if path.to_string_lossy().ends_with(ending) {
            into.push(path);
        }
    }
}

fn english() -> BTreeMap<String, String> {
    let mut all = Vec::new();
    files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("share/lang/en"), ".ftl", &mut all);
    let mut out = BTreeMap::new();
    for file in all {
        let mut last: Option<String> = None;
        for line in std::fs::read_to_string(&file).unwrap_or_default().lines() {
            let key = line.split_once(" =").map(|(k, _)| k).filter(|k| k.starts_with(|c: char| c.is_ascii_lowercase()) && !k.contains(' '));
            match (key, &last) {
                (Some(k), _) => {
                    out.insert(k.to_string(), line[k.len() + 2..].to_string());
                    last = Some(k.to_string());
                }
                (None, Some(k)) if line.starts_with(' ') => out.entry(k.clone()).or_default().push_str(line),
                _ => last = None,
            }
        }
    }
    out
}

fn names_bar(value: &str) -> bool {
    let low = value.trim().to_lowercase();
    low == "bar" || low.starts_with("bar ") || low.contains("the bar") || low.contains("bar's")
}

const ASKED: &str = "t_ring_or_bar!(";
const LEAST_PAIRS: usize = 80;

fn says(value: &str, word: &str) -> bool {
    value.to_lowercase().split(|c: char| !c.is_alphabetic()).any(|w| w == word || w.strip_suffix('s') == Some(word))
}

fn pairs_and_plain() -> (Vec<(String, String)>, BTreeSet<String>) {
    let mut sources = Vec::new();
    files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), ".rs", &mut sources);
    let (mut pairs, mut plain) = (Vec::new(), BTreeSet::new());
    for file in sources.iter().filter(|f| !f.ends_with("ring_or_bar_tests.rs")) {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        let mut rest = text.as_str();
        while let Some(at) = rest.find(ASKED) {
            let inside = &rest[at + ASKED.len()..];
            let quoted: Vec<&str> = inside.split('"').skip(1).step_by(2).take(2).collect();
            if let [ring, bar] = quoted[..] {
                pairs.push((ring.to_string(), bar.to_string()));
            }
            rest = inside;
        }
        for line in text.lines().filter(|l| !l.contains(ASKED)) {
            plain.extend(line.split('"').skip(1).step_by(2).map(str::to_string));
        }
    }
    (pairs, plain)
}

#[test]
fn every_message_that_names_the_ring_has_a_bar_twin_or_is_the_rings_alone() {
    let english = english();
    assert!(english.len() > 3000, "{}", english.len());
    let (pairs, plain) = pairs_and_plain();
    assert!(pairs.len() >= LEAST_PAIRS, "only {} pairs found", pairs.len());
    let ring_halves: BTreeSet<&str> = pairs.iter().map(|(r, _)| r.as_str()).collect();
    let bar_halves: BTreeSet<&str> = pairs.iter().map(|(_, b)| b.as_str()).collect();
    let mut faults = Vec::new();
    for (key, value) in english.iter().filter(|(k, v)| says(v, "ring") && !OTHER_SENSE.contains(&k.as_str())) {
        let known = [RING_ONLY, NAMES_BOTH, MANIFEST_SECTION].iter().any(|list| list.contains(&key.as_str()));
        if bar_halves.contains(key.as_str()) || (key.ends_with("-bar") && !known) {
            faults.push(format!("{key}: the bar's half says ring: {value}"));
        } else if !known && !ring_halves.contains(key.as_str()) {
            faults.push(format!("{key}: names the ring with no bar twin: {value}"));
        } else if !known && plain.contains(key) {
            faults.push(format!("{key}: also asked for outside ring_or_bar!"));
        }
    }
    for (ring, bar) in &pairs {
        for key in [ring, bar] {
            if !english.contains_key(key) {
                faults.push(format!("{key}: in a pair but not in English"));
            }
        }
        if english.get(ring).is_some_and(|v| names_bar(v)) {
            faults.push(format!("{ring}: the ring's half names the bar"));
        }
    }
    for key in OTHER_SENSE.iter().chain(RING_ONLY).chain(NAMES_BOTH).chain(MANIFEST_SECTION) {
        if !english.get(*key).is_some_and(|v| says(v, "ring")) {
            faults.push(format!("{key}: listed here but does not say ring any more"));
        }
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

#[test]
fn nothing_calls_the_bar_the_bottom_bar() {
    let named: Vec<String> = english().into_iter().filter(|(_, v)| v.to_lowercase().contains("bottom bar")).map(|(k, _)| k).collect();
    assert!(named.is_empty(), "{named:?}");
    assert!(names_bar("Bar") && names_bar("Bar and apps") && names_bar("Click the cup on the bar.") && names_bar("the bar's menu"));
    assert!(!names_bar("the title bars change") && !names_bar("Press the space bar") && !names_bar("drawn as a bar split into parts"));
}

#[test]
fn the_reader_finds_the_word_and_not_its_lookalikes() {
    assert!(says("Open the ring.", "ring") && says("The ring's middle", "ring") && says("two rings", "ring"));
    assert!(!says("the keyring, a string, bring it", "ring") && !says("barely", "bar"));
}

fn help_words() -> Vec<String> {
    use crate::settings::help_topics::{topics, Block};
    let mut all = Vec::new();
    for topic in topics() {
        all.push(topic.title.to_string());
        all.push(topic.keywords.to_string());
        for block in topic.blocks {
            match block {
                Block::P(w) | Block::Tip(w) | Block::Img(_, w) => all.push(w.to_string()),
                Block::Steps(steps) => all.extend(steps.iter().map(|s| s.to_string())),
            }
        }
    }
    all
}

#[test]
fn the_help_never_names_the_panel_the_desktop_does_not_have() {
    let english = english();
    let both: Vec<&str> = OTHER_SENSE.iter().chain(NAMES_BOTH).filter_map(|k| english.get(*k)).map(|v| v.trim()).collect();
    let with_bar = crate::common::ring_or_bar::with_bar(true, help_words);
    assert!(with_bar.len() > 300, "{}", with_bar.len());
    let rings: Vec<&String> = with_bar.iter().filter(|w| says(w, "ring") && !both.contains(&w.as_str())).collect();
    assert!(rings.is_empty(), "the bar's Help says ring: {rings:?}");
    let with_ring = crate::common::ring_or_bar::with_bar(false, help_words);
    let bars: Vec<&String> = with_ring.iter().filter(|w| names_bar(w)).collect();
    assert!(bars.is_empty(), "the ring's Help says bar: {bars:?}");
}

#[test]
fn the_help_topic_about_the_panel_follows_the_choice_without_a_restart() {
    use crate::settings::help_topics::{topics, Block};
    let picture = |bar: bool| crate::common::ring_or_bar::with_bar(bar, || {
        let topic = topics().iter().find(|t| t.id == "ring").expect("the topic is there by its id");
        (topic.title, topic.blocks.iter().any(|b| matches!(b, Block::Img(file, _) if file.starts_with("ring-"))))
    });
    assert_eq!(picture(true), ("Bar and apps", false));
    assert_eq!(picture(false), ("Ring and apps", true));
    assert_eq!(picture(true).0, "Bar and apps", "the other choice does not leave the first one's words behind");
}

#[test]
fn what_is_kept_for_a_language_is_kept_for_each_panel() {
    use crate::common::live_language::words_in_use;
    let (ring, bar) = (crate::common::ring_or_bar::with_bar(false, words_in_use), crate::common::ring_or_bar::with_bar(true, words_in_use));
    assert_ne!(ring, bar);
    assert_eq!(ring.1, bar.1, "only the panel differs");
    assert_eq!(ring, crate::common::ring_or_bar::with_bar(false, words_in_use));
}
