//! The words under a row.

use crate::toolkit::widget::Tone;
use super::{help, pages, refusal, Msg, Store};

impl Store {
    pub(super) fn say(&mut self, key: &str, words: impl Into<String>, tone: Tone) {
        let (words, behind) = refusal::apart(&words.into());
        if tone == Tone::Problem && crate::common::refused::closed_box(&words) {
            self.words.said.remove(key);
            self.words.behind.remove(key);
            return;
        }
        self.words.said.insert(key.to_string(), (words, tone));
        self.words.on.remove(key);
        self.words.open.remove(key);
        if behind.is_empty() {
            self.words.behind.remove(key);
        } else {
            self.words.behind.insert(key.to_string(), behind);
        }
    }

    pub(super) fn hush(&mut self, key: &str) {
        self.words.said.remove(key);
        self.words.behind.remove(key);
        self.words.on.remove(key);
        self.words.open.remove(key);
    }

    pub(super) fn say_on(&mut self, key: &str, words: impl Into<String>, page: &'static str) {
        self.say(key, words, Tone::Problem);
        self.words.on.insert(key.to_string(), page);
    }

    pub(super) fn more(&self, key: &str) -> Msg {
        let mut said = self.words.said.get(key).map(|(w, _)| w.clone()).unwrap_or_default();
        for line in self.words.behind.get(key).into_iter().flatten() {
            said.push('\n');
            said.push_str(line);
        }
        pages::links::more_about_text(self.page_of(key), said)
    }

    pub(super) fn page_of(&self, key: &str) -> &'static str {
        self.words.on.get(key).copied().unwrap_or_else(|| help::of_key(key))
    }

    pub(super) fn toggle_behind(&mut self, key: &str) {
        if !self.words.open.remove(key) {
            self.words.open.insert(key.to_string());
        }
    }
}
