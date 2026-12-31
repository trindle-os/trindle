//! No tracked file names the people, assistants and sessions that helped build the project, or a private machine or folder.

use std::path::Path;

const LIST: &str = "tools/release/private-names.list";

const SAMPLE_HOMES: &[&str] = &[
    "john", "jsmith", "jane", "ann", "mary", "sam", "bob", "jo", "a", "x", "test", "user", "other", "admin", "staff", "svc",
    "share", "trindle", "own.txt", "notes.txt", "odd", "gone",
];

#[derive(Default)]
struct Rules {
    any: Vec<String>,
    word: Vec<String>,
    product: Vec<String>,
    allow: Vec<(String, String, String)>,
    catch: Vec<String>,
    clean: Vec<String>,
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn rules() -> Option<Rules> {
    let text = std::fs::read_to_string(root().join(LIST)).ok()?;
    let mut r = Rules::default();
    for line in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let (kind, value) = line.split_once(": ").unwrap_or_else(|| panic!("{LIST}: {line}"));
        match kind {
            "any" => r.any.push(value.to_lowercase()),
            "word" => r.word.push(value.to_lowercase()),
            "product" => r.product.push(value.to_lowercase()),
            "allow" => {
                let p: Vec<&str> = value.splitn(3, " | ").collect();
                assert!(p.len() == 3, "{LIST}: {line}");
                r.allow.push((p[0].into(), p[1].to_lowercase(), p[2].into()));
            }
            "catch" => r.catch.push(value.into()),
            "clean" => r.clean.push(value.into()),
            _ => panic!("{LIST}: {line}"),
        }
    }
    Some(r)
}

fn is_alnum(c: char) -> bool {
    c.is_alphanumeric()
}

fn has_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let after = &text[at + word.len()..];
        let after = after.strip_prefix("'s").or_else(|| after.strip_prefix('s').filter(|rest| !rest.starts_with(is_alnum))).unwrap_or(after);
        !text[..at].chars().next_back().is_some_and(is_alnum) && !after.chars().next().is_some_and(is_alnum)
    })
}

fn has_session_id(low: &str) -> bool {
    low.match_indices("local_").any(|(at, _)| {
        let id = &low[at + 6..];
        id.len() >= 8 && id.is_char_boundary(8) && id[..8].chars().all(|c| c.is_ascii_hexdigit())
    })
}

fn has_private_home(line: &str) -> bool {
    line.match_indices("/home/").any(|(at, _)| {
        let name: String = line[at + 6..].chars().take_while(|c| c.is_alphanumeric() || "_.-".contains(*c)).collect();
        name.chars().next().is_some_and(char::is_alphabetic) && !SAMPLE_HOMES.contains(&name.to_lowercase().as_str())
    })
}

fn broken(rules: &Rules, line: &str) -> Vec<String> {
    let low = line.to_lowercase();
    let squashed: String = low.chars().filter(|c| !" -_".contains(*c)).collect();
    let mut hit = Vec::new();
    for name in &rules.any {
        let joined: String = name.chars().filter(|c| !" -_".contains(*c)).collect();
        if low.contains(name.as_str()) || (name.contains(' ') && squashed.contains(&joined)) {
            hit.push(name.clone());
        }
    }
    let mut plain = low.clone();
    for product in &rules.product {
        plain = plain.replace(product.as_str(), " ");
    }
    hit.extend(rules.word.iter().filter(|w| has_word(&plain, w)).cloned());
    if has_session_id(&low) {
        hit.push("a session id".into());
    }
    if has_private_home(line) {
        hit.push("a home folder".into());
    }
    hit
}

fn continued(next: &str) -> &str {
    let t = next.trim_start();
    for mark in ["///", "//!", "//", "#", "*", "--"] {
        if let Some(rest) = t.strip_prefix(mark) {
            return rest.trim_start();
        }
    }
    t
}

fn broken_across(rules: &Rules, line: &str, next: &str) -> Vec<String> {
    let next = continued(next);
    let both = format!("{} {next}", line.trim_end());
    let (a, b) = (broken(rules, line), broken(rules, next));
    broken(rules, &both).into_iter().filter(|r| !a.contains(r) && !b.contains(r)).collect()
}

fn allowed(rules: &Rules, file: &str, rule: &str) -> bool {
    rules.allow.iter().any(|(prefix, allowed_rule, _)| file.starts_with(prefix.as_str()) && allowed_rule == rule)
}

fn tracked() -> Vec<(String, String)> {
    let listed = std::process::Command::new("git").arg("-C").arg(root()).args(["ls-files", "-z"]).output().expect("git ls-files");
    assert!(listed.status.success(), "git ls-files failed");
    String::from_utf8_lossy(&listed.stdout)
        .split('\0')
        .filter(|f| !f.is_empty() && !f.starts_with("spec/") && !f.starts_with("tools/test/chip-vm/logs/") && *f != LIST)
        .filter_map(|f| {
            let bytes = std::fs::read(root().join(f)).ok()?;
            let text = if bytes.contains(&0) { String::new() } else { String::from_utf8_lossy(&bytes).into_owned() };
            Some((f.to_string(), text))
        })
        .collect()
}

#[test]
fn no_tracked_file_names_people_sessions_or_private_machines() {
    let Some(rules) = rules() else { return };
    let mut wrong = Vec::new();
    for (file, text) in tracked() {
        let report = |n: usize, hits: Vec<String>, wrong: &mut Vec<String>| {
            let hits: Vec<_> = hits.into_iter().filter(|r| !allowed(&rules, &file, r)).collect();
            if !hits.is_empty() {
                wrong.push(format!("{file}:{n} {}", hits.join(", ")));
            }
        };
        report(0, broken(&rules, &file), &mut wrong);
        let lines: Vec<&str> = text.lines().collect();
        for (n, line) in lines.iter().enumerate() {
            report(n + 1, broken(&rules, line), &mut wrong);
            if let Some(next) = lines.get(n + 1) {
                report(n + 1, broken_across(&rules, line, next), &mut wrong);
            }
        }
    }
    assert!(wrong.is_empty(), "{} lines name a person, a session or a private machine; reword each:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_exception_is_used_and_has_a_reason() {
    let Some(rules) = rules() else { return };
    let files = tracked();
    for (prefix, rule, reason) in &rules.allow {
        assert!(reason.len() > 20, "{prefix} needs a reason");
        let used = files.iter().filter(|(f, _)| f.starts_with(prefix.as_str())).any(|(_, text)| text.lines().any(|l| broken(&rules, l).contains(rule)));
        assert!(used, "{prefix} no longer needs its exception for {rule}: remove it");
    }
}

#[test]
fn the_rules_catch_what_they_are_for() {
    let Some(rules) = rules() else { return };
    assert!(rules.catch.len() > 5 && !rules.clean.is_empty(), "{LIST} holds no examples");
    for line in &rules.catch {
        assert!(!broken(&rules, line).is_empty(), "{line}");
    }
    for line in &rules.clean {
        assert!(broken(&rules, line).is_empty(), "{line}: {:?}", broken(&rules, line));
    }
    let several = rules.any.iter().find(|n| n.contains(' ')).expect("a name of several words");
    let (first, rest) = several.split_once(' ').unwrap();
    assert!(!broken_across(&rules, &format!("// {first}"), &format!("// {rest}")).is_empty(), "a name over two lines");
    assert!(!broken(&rules, &several.replace(' ', "-")).is_empty() && !broken(&rules, &several.replace(' ', "")).is_empty());
    assert!(!broken(&rules, &format!("docs/a_{}_file.txt", rules.any[0])).is_empty(), "file names are read too");
}

#[test]
fn the_list_of_words_is_left_out_of_the_public_copy() {
    let attributes = std::fs::read_to_string(root().join(".gitattributes")).unwrap();
    assert!(attributes.lines().any(|l| l.trim() == format!("{LIST} export-ignore")), "{LIST} must be export-ignored");
}
