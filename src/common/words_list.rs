//! Names and sentences put side by side the way the language writes them.

use unicode_segmentation::UnicodeSegmentation;

use crate::toolkit::t;

const MOST_IN_A_LETTER: usize = 12;

pub fn names<S: AsRef<str>>(names: &[S]) -> String {
    let comma = t!("common-list-comma");
    names.iter().map(AsRef::as_ref).collect::<Vec<_>>().join(comma)
}

pub fn plain_line(text: &str, letters: usize, chars: usize) -> String {
    let mut spaced = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\u{2028}' | '\u{2029}' => spaced.push(' '),
            c if c.is_control() => spaced.push(' '),
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{206f}' => {}
            '\u{ad}' | '\u{200b}' | '\u{2060}'..='\u{2065}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}' => {}
            c => spaced.push(c),
        }
    }
    let (mut out, mut used) = (String::new(), 0);
    let mut dots_at = 0;
    for (n, letter) in spaced.trim().graphemes(true).enumerate() {
        let held = letter.chars().count().min(MOST_IN_A_LETTER);
        if n >= letters || used + held > chars {
            out.truncate(dots_at);
            return format!("{}…", out.trim_end());
        }
        out.extend(letter.chars().take(held));
        used += held;
        if n + 1 < letters && used < chars {
            dots_at = out.len();
        }
    }
    out
}

pub fn percent(n: impl Into<i64>) -> String {
    t!("common-percent", n = n.into())
}

pub fn sentences<S: AsRef<str>>(parts: &[S]) -> String {
    let mut out = String::new();
    for part in parts.iter().map(AsRef::as_ref).filter(|p| !p.is_empty()) {
        out = if out.is_empty() { part.to_string() } else { t!("common-sentences-next", before = out, next = part) };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_name_ends_with_dots() {
        assert_eq!(plain_line("Firefox", 7, 7), "Firefox");
        assert_eq!(plain_line("Firefox", 6, 99), "Firef…");
        assert_eq!(plain_line("Firefox", 99, 6), "Firef…");
        assert_eq!(plain_line("Web browser", 5, 99), "Web…");
        let piled = format!("e{}", "\u{301}".repeat(300)).repeat(100);
        let held = plain_line(&piled, 40, 80);
        assert!(held.ends_with('…') && held.starts_with('e') && held.chars().count() <= 80, "{held}");
        let family = "👨\u{200d}👩\u{200d}👧";
        assert_eq!(plain_line(&family.repeat(9), 3, 99), format!("{}…", family.repeat(2)));
    }

    #[test]
    fn the_separators_come_from_the_word_files() {
        assert_eq!(names(&["a", "b", "c"]), format!("a{0}b{0}c", t!("common-list-comma")));
        assert_eq!(names::<&str>(&[]), "");
        assert_eq!(sentences(&["One.", "", "Two."]), t!("common-sentences-next", before = "One.", next = "Two."));
        assert_eq!(percent(50), t!("common-percent", n = 50));
        assert_eq!(sentences(&["", "Only."]), "Only.");
    }
}
