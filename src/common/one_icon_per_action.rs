//! One action, one icon.

use super::save_is_a_word::all_lines;

fn buttons(line: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for maker in ["button(", "main_action(", "icon_button("] {
        for (at, _) in line.match_indices(maker) {
            if line[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
                continue;
            }
            let rest = &line[at + maker.len()..];
            let Some((icon, _)) = rest.split_once(',') else { continue };
            let icon = icon.trim().rsplit("::").next().unwrap_or("");
            let shouted = icon.len() > 2 && icon.chars().all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit());
            if !(shouted || (icon.starts_with('"') && icon.ends_with('"'))) {
                continue;
            }
            let Some((_, press)) = rest.split_once(".on_press(") else { continue };
            let mut depth = 1;
            let end = press.find(|c| {
                depth += i32::from(c == '(') - i32::from(c == ')');
                depth == 0
            });
            if let Some(end) = end {
                found.push((icon.to_string(), press[..end].trim().to_string()));
            }
        }
    }
    found
}

fn action_of(press: &str) -> String {
    let Some(open) = press.find('|') else { return press.to_string() };
    let Some(close) = press[open + 1..].find('|') else { return press.to_string() };
    let body = press[open + close + 2..].trim_start();
    let name: String = body.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == ':').collect();
    if name.is_empty() { press.to_string() } else { name }
}

fn starts_call(line: &str) -> bool {
    ["button(", "main_action(", "icon_button("].iter().any(|maker| {
        line.match_indices(maker).any(|(at, _)| !line[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
    })
}

fn joined(lines: &[(String, String)]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let (name, line) = &lines[i];
        i += 1;
        if buttons(line).is_empty() && starts_call(line) {
            let mut text = line.clone();
            let mut used = 0;
            for (next_name, next) in lines[i..].iter().take(8) {
                if next_name != name {
                    break;
                }
                text.push(' ');
                text.push_str(next.trim());
                used += 1;
                if !buttons(&text).is_empty() {
                    break;
                }
            }
            if !buttons(&text).is_empty() {
                i += used;
                out.push((name.clone(), text));
                continue;
            }
        }
        out.push((name.clone(), line.clone()));
    }
    out
}

fn clashes(lines: &[(String, String)]) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut run: Vec<(String, String)> = Vec::new();
    let mut file = "";
    let flush = |run: &mut Vec<(String, String)>, file: &str, wrong: &mut Vec<String>| {
        for (i, (icon, press)) in run.iter().enumerate() {
            if let Some((_, other)) = run[i + 1..].iter().find(|(i2, p2)| i2 == icon && action_of(p2) != action_of(press)) {
                wrong.push(format!("{file}: {icon} presses both {press} and {other}"));
            }
        }
        run.clear();
    };
    let lines = joined(lines);
    for (name, line) in &lines {
        let here = buttons(line);
        if here.is_empty() || name != file {
            flush(&mut run, file, &mut wrong);
        }
        file = name;
        run.extend(here);
    }
    flush(&mut run, file, &mut wrong);
    wrong
}

#[test]
fn the_finder_sees_two_actions_on_one_icon() {
    let lines = |texts: &[&str]| texts.iter().map(|l| ("text/view.rs".to_string(), l.to_string())).collect::<Vec<_>>();
    let pair = lines(&[
        "button(crate::common::icons::CLOSE_ICON, t!(\"text-close-no-save\")).on_press(Msg::Answer(Answer::Discard)),",
        "button(crate::common::icons::CLOSE_ICON, t!(\"text-keep-open\")).on_press(Msg::Answer(Answer::Keep)).grab(self.grab),",
    ]);
    assert_eq!(clashes(&pair).len(), 1);
    let split = lines(&[
        "button(",
        "    crate::common::icons::CLOSE_ICON,",
        "    t!(\"a\"),",
        ")",
        ".on_press(Msg::A),",
        "button(crate::common::icons::CLOSE_ICON, t!(\"b\"))",
        "    .on_press(Msg::B),",
    ]);
    assert_eq!(clashes(&split).len(), 1);
    let one_call = lines(&[
        "button(PLAY, t!(\"new\"))",
        "    .on_press(on::<S>(move |_, k| play(k, &a))),",
        "button(PLAY, t!(\"old\"))",
        "    .on_press(on::<S>(move |_, k| play(k, &b))),",
    ]);
    assert!(clashes(&one_call).is_empty());
    let two_calls = lines(&[
        "button(PLAY, t!(\"new\"))",
        "    .on_press(on::<S>(move |_, k| play(k, &a))),",
        "button(PLAY, t!(\"old\"))",
        "    .on_press(on::<S>(move |_, k| erase(k, &b))),",
    ]);
    assert_eq!(clashes(&two_calls).len(), 1);
    let apart = lines(&["button(A_ICON, \"a\").on_press(Msg::A),", "let x = 1;", "button(A_ICON, \"b\").on_press(Msg::B),"]);
    assert!(clashes(&apart).is_empty());
    let same = lines(&["button(A_ICON, \"a\").on_press(Msg::A),", "button(A_ICON, \"a\").on_press(Msg::A),"]);
    assert!(clashes(&same).is_empty());
}

#[test]
fn no_row_has_two_different_actions_on_one_icon() {
    let lines: Vec<_> = all_lines().into_iter().filter(|(file, _)| file != "common/one_icon_per_action.rs").collect();
    let wrong = clashes(&lines);
    assert!(wrong.is_empty(), "buttons side by side share an icon but do different things: give each action its own icon: {wrong:#?}");
}
