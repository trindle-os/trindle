//! One ranking for every search that lists things by name.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    Exact,
    Start,
    Word,
    Named,
    Keyword,
    Loose,
}

impl Grade {
    pub fn strong(self) -> bool {
        self <= Grade::Named
    }
}

pub fn words_in(text: &str) -> Vec<String> {
    text.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect()
}

pub fn stem(word: &str) -> String {
    let mut w = word.to_lowercase();
    let n = w.chars().count();
    if n > 4 && ["sses", "xes", "zzes", "ches", "shes"].iter().any(|e| w.ends_with(e)) {
        w.truncate(w.len() - 2);
    } else if n > 3 && w.ends_with('s') && !["ss", "us", "is"].iter().any(|e| w.ends_with(e)) {
        w.pop();
    }
    if w.chars().count() > 3 && w.ends_with('e') {
        w.pop();
    }
    w
}

pub fn grade(typed: &str, name: &str, keywords: &[&str], loose: &str) -> Option<Grade> {
    let want = typed.trim().to_lowercase();
    let tokens = words_in(&want);
    if tokens.is_empty() {
        return None;
    }
    let lower = name.to_lowercase();
    let in_name = words_in(&lower);
    let in_keywords: Vec<String> = keywords.iter().flat_map(|k| words_in(k)).collect();
    let starts = |words: &[&String]| tokens.iter().all(|t| words.iter().any(|w| w.starts_with(t.as_str())));
    let stems = |words: &[String]| words.iter().map(|w| stem(w)).collect::<Vec<_>>();
    let both: Vec<&String> = in_name.iter().chain(&in_keywords).collect();
    if stems(&in_name) == stems(&tokens) {
        Some(Grade::Exact)
    } else if lower.starts_with(&want) {
        Some(Grade::Start)
    } else if starts(&in_name.iter().collect::<Vec<_>>()) {
        Some(Grade::Word)
    } else if tokens.iter().all(|t| both.iter().any(|w| stem(w) == stem(t))) {
        Some(Grade::Named)
    } else if starts(&both) {
        Some(Grade::Keyword)
    } else {
        let loose = loose.to_lowercase();
        tokens.iter().all(|t| loose.contains(t.as_str())).then_some(Grade::Loose)
    }
}

pub fn rank<T, K: Ord>(mut hits: Vec<(Grade, K, T)>) -> Vec<T> {
    hits.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    let best = hits.first().map(|h| h.0);
    hits.into_iter().take_while(|h| match best {
        Some(Grade::Exact) => h.0 == Grade::Exact,
        Some(b) if b.strong() => h.0.strong(),
        _ => true,
    }).map(|h| h.2).collect()
}

pub fn keep<T>(hits: Vec<(Grade, T)>) -> Vec<T> {
    rank(hits.into_iter().enumerate().map(|(i, (g, t))| (g, i, t)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found<'a>(typed: &str, things: &[(&'a str, &[&str], &str)]) -> Vec<&'a str> {
        let hits = things.iter().filter_map(|&(n, k, l)| grade(typed, n, k, l).map(|g| (g, n))).collect();
        keep(hits)
    }

    const THINGS: &[(&str, &[&str], &str)] = &[
        ("Power", &["battery", "sleep"], "Add a fingerprint to unlock the screen"),
        ("Fingerprints", &[], ""),
        ("Fingerprint Tool", &[], ""),
        ("Users", &["accounts"], "People and their fingerprints"),
        ("Keyboard", &["typing"], "Also finds a fingerprint reader"),
    ];

    #[test]
    fn a_name_typed_singular_or_plural_comes_first_and_alone() {
        assert_eq!(found("fingerprint", THINGS), ["Fingerprints"]);
        assert_eq!(found("Fingerprints ", THINGS), ["Fingerprints"]);
        assert_eq!(found("FINGERPRINT", THINGS), ["Fingerprints"]);
    }

    #[test]
    fn without_an_exact_name_strong_matches_come_without_the_weak_ones() {
        let things = &THINGS[2..];
        assert_eq!(found("fingerprint", things), ["Fingerprint Tool"]);
        assert_eq!(found("account", things), ["Users"], "a keyword, plural or not");
    }

    #[test]
    fn with_no_strong_match_the_weak_ones_are_all_shown() {
        let things = &[THINGS[0], THINGS[3], THINGS[4]];
        assert_eq!(found("fingerprint", things), ["Power", "Users", "Keyboard"]);
        assert_eq!(found("fingerp", &[THINGS[3], THINGS[0]]), ["Users", "Power"]);
    }

    #[test]
    fn plurals_are_one_word_but_other_words_are_not() {
        assert_eq!(stem("Fingerprints"), stem("fingerprint"));
        assert_eq!((stem("boxes"), stem("bus"), stem("class"), stem("buses")), ("box".into(), "bus".into(), "class".into(), "bus".into()));
        for (many, one) in [("databases", "Database"), ("licenses", "license"), ("sizes", "size"), ("browses", "browse"), ("classes", "class"), ("watches", "watch")] {
            assert_eq!(stem(many), stem(one), "{many} and {one}");
        }
        assert_eq!(grade("databases", "Database", &[], ""), grade("database", "Database", &[], ""));
        assert_eq!(grade("web", "Webcam", &[], ""), Some(Grade::Start));
        assert_eq!(grade("cam", "Webcam", &[], ""), None, "the middle of a word is no match without a description");
        assert_eq!(grade("   ", "Webcam", &[], ""), None);
    }
}
