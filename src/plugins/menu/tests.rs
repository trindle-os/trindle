use super::*;
use crate::plugins::fixtures::*;
use crate::plugins::manifest::check;

#[test]
fn a_ring_menu_is_read_in_order_and_older_plugins_have_none() {
    let dir = folder_with("menu", MENU);
    check(&dir).unwrap();
    let items = menu_of(&dir);
    assert_eq!(items.iter().map(|i| i.id.as_str()).collect::<Vec<_>>(), ["connect", "disconnect"]);
    assert_eq!(items[0], MenuItem { id: "connect".into(), label: "Connect".into(), run: vec!["bin/go".into(), "connect".into()], ask: Vec::new() });
    let _ = std::fs::remove_dir_all(&dir);
    let old = folder_with("nomenu", GOOD);
    assert!(check(&old).is_ok() && menu_of(&old).is_empty());
    let _ = std::fs::remove_dir_all(&old);
}

#[test]
fn a_float_menu_is_read_in_its_own_order_and_is_not_the_ring_menu() {
    let ini = FLOATING.replace("[Float]", "[Ring]\nIcon=icon.svg\nLabel=Talk\nRun=bin/go\nMenu=pause\n\n[Float]").replace("teach;pause", "pause;teach");
    let dir = folder_with("fmenu", &ini);
    check(&dir).unwrap();
    let ids = |items: Vec<MenuItem>| items.into_iter().map(|i| i.id).collect::<Vec<_>>();
    assert_eq!(ids(float_menu_of(&dir)), ["pause", "teach"]);
    assert_eq!(ids(menu_of(&dir)), ["pause"]);
    assert_eq!(float_menu_of(&dir)[1].run, ["bin/go", "teach"]);
    let _ = std::fs::remove_dir_all(&dir);
    let plain = folder_with("nofmenu", MENU);
    assert!(float_menu_of(&plain).is_empty());
    let _ = std::fs::remove_dir_all(&plain);
}

fn asking(extra: &str) -> String {
    FLOATING.replace("[Menu teach]\nLabel=Teach a word\n", &format!("[Menu teach]\nLabel=Teach a word\n{extra}"))
}

#[test]
fn a_line_that_asks_is_read_with_its_names_and_labels_in_order() {
    let dir = folder_with("asks", &asking("Ask=heard;say\nAskLabels=Heard as;Should be\n"));
    check(&dir).unwrap();
    let items = float_menu_of(&dir);
    assert_eq!(items[0].ask, [("heard".to_string(), "Heard as".to_string()), ("say".to_string(), "Should be".to_string())]);
    assert!(items[1].ask.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn what_a_line_may_ask_is_checked_and_a_wrong_one_is_left_out() {
    let long = "x".repeat(MENU_LABEL_MAX + 1);
    let cases = [
        ("Ask=a;b\nAskLabels=One\n", "Ask has 2, AskLabels has 1"),
        ("Ask=a\nAskLabels=One;Two\n", "Ask has 1, AskLabels has 2"),
        ("AskLabels=One\n", "Ask has 0, AskLabels has 1"),
        ("Ask=a;b;c;d\nAskLabels=A;B;C;D\n", "At most 3"),
        ("Ask=a b\nAskLabels=One\n", "a b"),
        ("Ask=a;a\nAskLabels=One;Two\n", "a twice"),
        ("Ask=a\nAskLabels=\u{202e}One\n", "One"),
        (&format!("Ask=a\nAskLabels={long}\n"), "at most 32"),
    ];
    for (n, (extra, words)) in cases.iter().enumerate() {
        let ini = asking(extra);
        let said = says(&ini, &format!("askbad{n}"));
        assert!(said.contains(words), "{extra:?} was said as {said:?}");
        let dir = folder_with(&format!("askleft{n}"), &ini);
        assert!(float_menu_of(&dir).iter().all(|i| i.id != "teach"), "{extra:?}: a line that asks wrongly was kept");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn an_answer_is_one_plain_line_and_a_line_runs_only_with_what_it_asks() {
    assert_eq!(plain_answer("  two\twords\r\nhere  "), "two words here");
    assert_eq!(plain_answer("a\u{7}b\u{202e}c\u{200b}d\u{1b}[A"), "abcd[A");
    assert_eq!(plain_answer("\n\t \u{202e}"), "");
    assert_eq!(plain_answer(&"é".repeat(ANSWER_MAX + 50)).chars().count(), ANSWER_MAX);
    assert_eq!(plain_answer(&format!("{}  tail", "a".repeat(ANSWER_MAX - 1))), "a".repeat(ANSWER_MAX - 1), "a cut left a space at its end");
    let item = |ask: &[&str]| MenuItem { id: "teach".into(), label: "Teach".into(), run: vec!["bin/go".into(), "teach".into()],
        ask: ask.iter().map(|n| (n.to_string(), n.to_string())).collect() };
    let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(with_answers(&item(&["heard", "say"]), &words(&["hello\nworld", "; rm -rf ~"])), Some(words(&["bin/go", "teach", "hello world", "; rm -rf ~"])), "an answer was not one argument as it is");
    assert_eq!(with_answers(&item(&["heard", "say"]), &[]), None, "a line that asks ran with no answers");
    assert_eq!(with_answers(&item(&["heard", "say"]), &words(&["one"])), None);
    assert_eq!(with_answers(&item(&["heard"]), &words(&["one", "two"])), None);
    assert_eq!(with_answers(&item(&["heard"]), &words(&["\n\u{202e}"])), None, "an empty answer ran");
    assert_eq!(with_answers(&item(&[]), &words(&["extra"])), None, "a line that asks nothing took an argument");
    assert_eq!(with_answers(&item(&[]), &[]), Some(words(&["bin/go", "teach"])));
}
