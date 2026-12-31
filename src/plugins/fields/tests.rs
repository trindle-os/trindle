use std::fmt::Write as _;
use super::*;
use crate::plugins::fixtures::*;
use crate::plugins::manifest::check;

#[test]
fn choices_come_one_a_line_with_an_optional_label() {
    let (dir, got) = home_choices("lines", b"abc123|Desktop one\n\nxyz\r\n  spaced  |  Padded  label \nabc123|Again\n");
    assert_eq!(got, [("abc123".into(), "Desktop one".into()), ("xyz".into(), "xyz".into()), ("spaced".into(), "Padded label".into())]);
    let _ = std::fs::remove_dir_all(&dir);
    let (dir, got) = home_choices("bar", b"a|b|c\nd|\n");
    assert_eq!(got, [("a".into(), "b|c".into()), ("d".into(), "d".into())]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_label_with_no_value_is_the_choice_of_nothing() {
    let (dir, got) = home_choices("nothing", b"|Nobody\nabc123|Desktop one\n |Again\n|\n");
    assert_eq!(got, [(String::new(), "Nobody".into()), ("abc123".into(), "Desktop one".into())]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn hostile_choices_are_cut_cleaned_and_counted() {
    // At most 32, each part cut to 48 characters.
    let many: String = (0..500).fold(String::new(), |mut s, n| { let _ = writeln!(s, "v{n}|Label {n}"); s });
    let (dir, got) = home_choices("many", many.as_bytes());
    assert_eq!(got.len(), CHOICES_MAX);
    assert_eq!(got[31].0, "v31");
    let _ = std::fs::remove_dir_all(&dir);
    let long = format!("{}|{}\n", "v".repeat(200), "L".repeat(200));
    let (dir, got) = home_choices("long", long.as_bytes());
    assert_eq!(got[0].0.chars().count(), CHOICE_TEXT_MAX);
    assert_eq!(got[0].1.chars().count(), CHOICE_TEXT_MAX);
    let _ = std::fs::remove_dir_all(&dir);
    let (dir, got) = home_choices("odd", "a\u{1b}[31mb|<b>x</b>\u{202e}y\tz\u{7}\n\u{0}\n\u{200b}\n".as_bytes());
    assert_eq!(got, [("a[31mb".into(), "<b>x</b>y z".into())]);
    assert!(!got[0].0.chars().any(char::is_control));
    let _ = std::fs::remove_dir_all(&dir);
    let (dir, got) = home_choices("binary", &[0xff, 0xfe, 0, 1, 2, b'\n', 0x80, b'\n']);
    assert!(got.iter().all(|(v, l)| !v.chars().any(char::is_control) && !l.chars().any(char::is_control)));
    let _ = std::fs::remove_dir_all(&dir);
    let (dir, got) = home_choices("big", "x\n".repeat(5000).as_bytes());
    assert!(got.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_choices_file_that_is_a_link_a_folder_or_missing_gives_none() {
    let dir = home_with("links", None);
    assert!(choices_in(&dir, "found.txt").is_empty());
    std::os::unix::fs::symlink("/etc/hostname", dir.join("found.txt")).unwrap();
    assert!(choices_in(&dir, "found.txt").is_empty(), "a link is not followed");
    std::fs::create_dir(dir.join("dir.txt")).unwrap();
    assert!(choices_in(&dir, "dir.txt").is_empty());
    std::fs::create_dir(dir.join("sub")).unwrap();
    std::fs::write(dir.join("sub/found.txt"), "a\n").unwrap();
    assert!(choices_in(&dir, "sub/found.txt").is_empty() && choices_in(&dir, "../found.txt").is_empty());
    std::fs::write(dir.join("ok.txt"), "a|A\n").unwrap();
    assert_eq!(choices_in(&dir, "ok.txt"), [("a".to_string(), "A".to_string())]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_note_shows_one_plain_line_from_the_plugins_file_and_holds_no_setting() {
    let noted = ROLES.replace("Fields=role;on;town;side;speed;desk", "Fields=role;on;town;side;speed;desk;state")
        + "\n[Field state]\nKind=note\nTextFrom=status.txt\nShowWhen=role=controls\n";
    let dir = folder_with("noted", &noted);
    let p = check(&dir).unwrap();
    let f = p.fields.last().unwrap();
    assert_eq!((f.kind.clone(), f.label.as_str()), (Kind::Note("status.txt".into()), ""));
    let home = dir.join("home");
    std::fs::create_dir_all(&home).unwrap();
    assert_eq!(note_in(&home, f), "");
    std::fs::write(home.join("status.txt"), "\n  \n").unwrap();
    assert_eq!(note_in(&home, f), "");
    let long = "x".repeat(NOTE_MAX + 100);
    std::fs::write(home.join("status.txt"), format!("\n Found\u{202E} the\tdesk. \nsecond line\n{long}")).unwrap();
    assert_eq!(note_in(&home, f), "Found the desk.");
    std::fs::write(home.join("status.txt"), &long).unwrap();
    assert_eq!(note_in(&home, f).chars().count(), NOTE_MAX);
    std::fs::remove_file(home.join("status.txt")).unwrap();
    std::fs::write(dir.join("elsewhere"), "secret").unwrap();
    std::os::unix::fs::symlink(dir.join("elsewhere"), home.join("status.txt")).unwrap();
    assert_eq!(note_in(&home, f), "");
    let _ = std::fs::remove_dir_all(&dir);
    for (bad, why) in [
        (noted.replace("TextFrom=status.txt", ""), "[Field state] is a note, so it needs TextFrom"),
        (noted.replace("TextFrom=status.txt", "TextFrom=../status.txt"), "[Field state] is a note, so it needs TextFrom"),
        (noted.replace("TextFrom=status.txt", "TextFrom=status.txt\nDefault=hello"), "cannot have a Default"),
        (noted.replace("Fields=role;on;town;side;speed;desk;state", "Fields=state;role;on;town;side;speed;desk")
            .replace("TextFrom=status.txt\nShowWhen=role=controls", "TextFrom=status.txt")
            .replace("Label=Faster\nShowWhen=on=true", "Label=Faster\nShowWhen=state=x"), "refers to the note state"),
    ] {
        let dir = folder_with("noted-bad", &bad);
        let said = check(&dir).unwrap_err().join("\n");
        assert!(said.contains(why), "{why}: {said}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn a_note_line_is_never_markup_or_hidden_characters() {
    let noted = ROLES.replace("Fields=role;on;town;side;speed;desk", "Fields=role;on;town;side;speed;desk;state")
        + "\n[Field state]\nKind=note\nTextFrom=status.txt\n";
    let dir = folder_with("noted-plain", &noted);
    let p = check(&dir).unwrap();
    let f = p.fields.last().unwrap();
    let home = dir.join("home");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join("status.txt"), "<b>Found</b> &amp; <span>ok</span>\n").unwrap();
    assert_eq!(note_in(&home, f), "<b>Found</b> &amp; <span>ok</span>", "markup was changed or taken away instead of being left as plain words");
    for c in (0..=0x10FFFF).filter_map(char::from_u32) {
        let said = plain_words(&format!("a{c}b"), NOTE_MAX);
        assert!(said.chars().all(|k| !crate::common::unseen::unseen(k) && !k.is_control()), "U+{:04X} was kept in a note", c as u32);
    }
    let hidden = "\u{200B}Fo\u{202E}und\u{2066} t\u{FEFF}he\u{0007} desk\u{E0041}";
    std::fs::write(home.join("status.txt"), hidden).unwrap();
    assert_eq!(note_in(&home, f), "Found the desk");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn show_when_is_read_as_one_other_field_and_its_value() {
    let dir = folder_with("roles", ROLES);
    let p = check(&dir).unwrap();
    let when: Vec<Option<(&str, &str)>> = p.fields.iter()
        .map(|f| f.show_when.as_ref().map(|(o, v)| (o.as_str(), v.as_str()))).collect();
    assert_eq!(when, [None, None, None, Some(("role", "controls")), Some(("on", "true")), Some(("role", "controls"))]);
    let _ = std::fs::remove_dir_all(&dir);
    let odd = ROLES.replace("Choices=left;right\nShowWhen=role=controls", "Choices=left;right\nShowWhen= town = a=b c ");
    let dir = folder_with("roles-odd", &odd);
    let p = check(&dir).unwrap();
    assert_eq!(p.fields[3].show_when, Some(("town".to_string(), "a=b c".to_string())));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_field_shows_only_while_the_other_holds_that_value() {
    let dir = folder_with("roles-shown", ROLES);
    let p = check(&dir).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let shown = |v: &BTreeMap<String, String>, offered: &[(String, String)]| -> Vec<String> {
        p.fields.iter().filter(|f| field_shown(&p, f, v, offered)).map(|f| f.name.clone()).collect()
    };
    assert_eq!(shown(&vals(&[]), &two()), ["role", "on", "town", "side", "desk"]);
    let v = vals(&[("role", "controlled"), ("on", "true"), ("side", "right")]);
    assert_eq!(shown(&v, &two()), ["role", "on", "town", "speed"]);
    assert_eq!(v.get("side").map(String::as_str), Some("right"));
    for near in ["Controls", "control", "controls ", " controls", "controls;controlled", "*", ""] {
        assert!(!shown(&vals(&[("role", near)]), &two()).contains(&"side".to_string()), "{near:?}");
    }
    for (kept, on) in [("true", true), ("false", false), ("", false), ("TRUE", false), ("1", false), ("yes", false)] {
        assert_eq!(shown(&vals(&[("on", kept)]), &two()).contains(&"speed".to_string()), on, "{kept:?}");
    }
    let mut lost = p.clone();
    lost.fields.retain(|f| f.name != "role");
    assert!(!field_shown(&lost, &lost.fields[2], &vals(&[("role", "controls")]), &two()));
}

const BUTTONS: &str = "[Plugin]\nInterface=1\nId=org.example.Talk\nName=Talk\nVersion=1.0\n\n\
    [Settings]\nFields=testmic;history;note\n\n\
    [Field testmic]\nKind=button\nLabel=Test microphone\nRun=bin/go test-mic\n\n\
    [Field history]\nKind=list\nLabel=History\nRowsFrom=history.txt\nRemove=bin/go forget-history\n\n\
    [Field note]\nKind=note\nTextFrom=status.txt\nShowWhen=testmic=true\n";

fn says_of(ini: &str, name: &str) -> String {
    let dir = folder_with(name, ini);
    let said = check(&dir).err().map(|p| p.join("\n")).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    said
}

#[test]
fn a_button_and_a_list_field_are_read_and_the_validator_checks_them() {
    let ok = BUTTONS.replace("ShowWhen=testmic=true\n", "");
    let dir = folder_with("buttons", &ok);
    let p = check(&dir).unwrap();
    assert_eq!(p.fields[0].kind, Kind::Button { run: vec!["bin/go".into(), "test-mic".into()], for_good: false });
    assert_eq!(p.fields[1].kind, Kind::List { from: "history.txt".into(), remove: Some(vec!["bin/go".into(), "forget-history".into()]), asking: Asking::default(), window: None });
    let _ = std::fs::remove_dir_all(&dir);
    let read_only = ok.replace("Remove=bin/go forget-history\n", "");
    let dir = folder_with("list-ro", &read_only);
    assert_eq!(check(&dir).unwrap().fields[1].kind, Kind::List { from: "history.txt".into(), remove: None, asking: Asking::default(), window: None });
    let _ = std::fs::remove_dir_all(&dir);
    for (bad, want) in [
        (ok.replace("Run=bin/go test-mic", "Run=/bin/sh -c x"), "[Field testmic] Run"),
        (ok.replace("Run=bin/go test-mic", "Run=../x"), "[Field testmic] Run"),
        (ok.replace("Run=bin/go test-mic", "Run=bin/missing"), "[Field testmic] Run"),
        (ok.replace("Run=bin/go test-mic", ""), "[Field testmic] needs Run"),
        (ok.replace("Kind=button\n", "Kind=button\nDefault=true\n"), "A button has no Default"),
        (ok.replace("Kind=button\nLabel=Test microphone", "Kind=button\nLabel="), "[Field testmic] needs a Label"),
        (ok.replace("RowsFrom=history.txt", "RowsFrom=../history.txt"), "A list needs RowsFrom"),
        (ok.replace("RowsFrom=history.txt\n", ""), "A list needs RowsFrom"),
        (ok.replace("RowsFrom=history.txt", "RowsFrom=.history"), "A list needs RowsFrom"),
        (ok.replace("Kind=list\n", "Kind=list\nDefault=x\n"), "A list has no Default"),
        (ok.replace("Remove=bin/go forget-history", "Remove=/usr/bin/rm"), "[Field history] Run"),
        (ok.replace("Remove=bin/go forget-history", "Remove=bin/missing x"), "[Field history] Run"),
        (BUTTONS.to_string(), "refers to the button testmic"),
        (ok.replace("Kind=note\nTextFrom=status.txt\n", "Kind=note\nTextFrom=status.txt\nShowWhen=history=a\n"), "refers to the list history"),
    ] {
        let said = says_of(&bad, "bad-field");
        assert!(said.contains(want), "{want:?} not in {said:?}");
    }
}

#[test]
fn a_list_gives_the_first_fifty_plain_rows_cut_to_two_thousand_characters() {
    let dir = home_with("rows", None);
    let lines = (0..80).fold(String::new(), |mut s, n| { let _ = writeln!(s, "row {n}"); s });
    std::fs::write(dir.join("history.txt"), format!("\n{lines}")).unwrap();
    let got = rows_in(&dir, "history.txt", false);
    assert_eq!((got.len(), got[0].as_str(), got[49].as_str()), (LIST_ROWS, "row 0", "row 49"), "newest first as written, empty lines left out");
    std::fs::write(dir.join("odd.txt"), format!("{}\n<b>a</b>\u{202e}b\u{7}\tc  d\n\u{1b}\n", "x".repeat(500))).unwrap();
    let got = rows_in(&dir, "odd.txt", false);
    assert_eq!(got[0].chars().count(), 500, "a long row is kept whole, so Copy gives all of it");
    std::fs::write(dir.join("huge.txt"), format!("{}\n", "x".repeat(5000))).unwrap();
    assert_eq!(rows_in(&dir, "huge.txt", false)[0].chars().count(), LIST_ROW_MAX);
    assert_eq!(got[1], "<b>a</b>b c d", "markup stays letters; control and direction characters are dropped");
    assert_eq!(got.len(), 2);
    std::fs::write(dir.join("big.txt"), "first\n".to_string() + &"y\n".repeat(200_000)).unwrap();
    let got = rows_in(&dir, "big.txt", false);
    assert_eq!((got.len(), got[0].as_str()), (LIST_ROWS, "first"));
    std::fs::write(dir.join("cut.txt"), "a".repeat(100_000)).unwrap();
    assert!(rows_in(&dir, "cut.txt", false).is_empty(), "one line with no end is a cut line, not a row");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_list_file_that_is_a_link_a_folder_missing_or_badly_named_gives_no_rows() {
    let dir = home_with("rows-links", None);
    assert!(rows_in(&dir, "history.txt", false).is_empty());
    std::os::unix::fs::symlink("/etc/hostname", dir.join("history.txt")).unwrap();
    assert!(rows_in(&dir, "history.txt", false).is_empty(), "a link is not followed");
    std::fs::create_dir(dir.join("dir.txt")).unwrap();
    assert!(rows_in(&dir, "dir.txt", false).is_empty());
    std::fs::write(dir.join("ok.txt"), "a\n").unwrap();
    for bad in ["../ok.txt", "sub/ok.txt", ".ok.txt", "", "/etc/hostname"] {
        assert!(rows_in(&dir, bad, false).is_empty(), "{bad:?}");
    }
    assert_eq!(rows_in(&dir, "ok.txt", false), ["a"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_button_or_remove_runs_only_what_the_manifest_says_and_only_for_a_row_that_is_shown() {
    let ok = BUTTONS.replace("ShowWhen=testmic=true\n", "");
    let at = folder_with("runs", &ok);
    let home = home_with("runs-home", None);
    assert_eq!(button_run(&at, "testmic"), Some(vec!["bin/go".into(), "test-mic".into()]));
    assert_eq!(button_run(&at, "history"), None, "a list is not a button");
    assert_eq!(button_run(&at, "nothing"), None);
    std::fs::write(home.join("history.txt"), "one\ntwo words\n").unwrap();
    assert_eq!(remove_run(&at, &home, "history", "two words"), Some(vec!["bin/go".into(), "forget-history".into(), "two words".into()]));
    assert_eq!(remove_run(&at, &home, "history", "three"), None, "a row that is not shown is not passed on");
    assert_eq!(remove_run(&at, &home, "testmic", "one"), None);
    let none = folder_with("runs-ro", &ok.replace("Remove=bin/go forget-history\n", ""));
    assert_eq!(remove_run(&none, &home, "history", "one"), None, "no Remove, no run");
    for d in [at, home, none] {
        let _ = std::fs::remove_dir_all(d);
    }
}

const ASKING: &str = "[Plugin]\nInterface=1\nId=org.example.Talk\nName=Talk\nVersion=1.0\n\n\
    [Settings]\nFields=words\n\n\
    [Field words]\nKind=list\nLabel=Corrections\nRowsFrom=words.txt\nAdd=bin/go add\nEdit=bin/go edit\nAsk=heard;say\nAskLabels=Heard as;Should be\n";

fn asking_of(ini: &str) -> Asking {
    let dir = folder_with("asking", ini);
    let Kind::List { asking, .. } = check(&dir).unwrap().fields.remove(0).kind else { panic!("not a list") };
    let _ = std::fs::remove_dir_all(&dir);
    asking
}

#[test]
fn a_list_may_say_how_a_row_is_added_and_changed_and_what_that_asks() {
    let all = asking_of(ASKING);
    assert_eq!(all.add, Some(vec!["bin/go".into(), "add".into()]));
    assert_eq!(all.edit, Some(vec!["bin/go".into(), "edit".into()]));
    assert_eq!(all.ask, [("heard".to_string(), "Heard as".to_string()), ("say".to_string(), "Should be".to_string())]);
    let add_only = asking_of(&ASKING.replace("Edit=bin/go edit\n", ""));
    assert_eq!((add_only.add.is_some(), add_only.edit), (true, None));
    assert_eq!(asking_of(&ASKING.replace("Add=bin/go add\nEdit=bin/go edit\nAsk=heard;say\nAskLabels=Heard as;Should be\n", "")), Asking::default(), "no keys, no buttons");
}

#[test]
fn hostile_add_and_edit_lines_are_refused() {
    let long = "L".repeat(33);
    for (bad, want) in [
        (ASKING.replace("Add=bin/go add", "Add=/usr/bin/rm"), "[Field words] Run"),
        (ASKING.replace("Edit=bin/go edit", "Edit=../go"), "[Field words] Run"),
        (ASKING.replace("Add=bin/go add", "Add=bin/missing"), "[Field words] Run"),
        (ASKING.replace("Ask=heard;say\nAskLabels=Heard as;Should be\n", ""), "need Ask and AskLabels"),
        (ASKING.replace("Add=bin/go add\nEdit=bin/go edit\n", ""), "need Add or Edit"),
        (ASKING.replace("Ask=heard;say", "Ask=heard"), "same number"),
        (ASKING.replace("Ask=heard;say", "Ask=a;b;c;d").replace("Heard as;Should be", "1;2;3;4"), "At most 3"),
        (ASKING.replace("Ask=heard;say", "Ask=../x;say"), "can only contain"),
        (ASKING.replace("Ask=heard;say", "Ask=a;a"), "twice"),
        (ASKING.replace("Heard as", &long), "AskLabels label"),
        (ASKING.replace("Heard as", "<b>x\u{202e}"), "AskLabels label"),
    ] {
        let said = says_of(&bad, "bad-asking");
        assert!(said.contains(want), "{want:?} not in {said:?}");
    }
    let dir = folder_with("asking-link", &ASKING.replace("Add=bin/go add", "Add=bin/out"));
    std::os::unix::fs::symlink("/bin/sh", dir.join("bin/out")).unwrap();
    let said = check(&dir).err().map(|p| p.join("\n")).unwrap_or_default();
    assert!(said.contains("[Field words] Run"), "{said:?}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn add_and_edit_run_only_what_the_manifest_says_with_the_answers_made_plain_and_only_for_a_row_shown() {
    let at = folder_with("asks", ASKING);
    let home = home_with("asks-home", None);
    std::fs::write(home.join("words.txt"), "teh \u{2192} the\nother\n").unwrap();
    let said = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let words = said;
    assert_eq!(add_run(&at, "words", &said(&["teh", " the\u{7}  end "])), Some(words(&["bin/go", "add", "teh", "the end"])));
    assert_eq!(add_run(&at, "words", &said(&["teh"])), None, "too few answers");
    assert_eq!(add_run(&at, "words", &said(&["a", "b", "c"])), None, "too many answers");
    assert_eq!(add_run(&at, "words", &said(&["a", " \u{7} "])), None, "an answer that is empty once plain");
    assert_eq!(add_run(&at, "nothing", &said(&["a", "b"])), None);
    let long = "x".repeat(900);
    assert_eq!(add_run(&at, "words", &said(&["a", &long])).unwrap()[3].chars().count(), 200, "an answer is cut to 200 characters");
    assert_eq!(edit_run(&at, &home, "words", "other", &said(&["o", "p"])), Some(words(&["bin/go", "edit", "other", "o", "p"])));
    assert_eq!(edit_run(&at, &home, "words", "gone", &said(&["o", "p"])), None, "a row that is not shown is not passed on");
    assert_eq!(edit_run(&at, &home, "words", "other", &said(&["o"])), None);
    let add_only = folder_with("asks-add", &ASKING.replace("Edit=bin/go edit\n", ""));
    assert_eq!(edit_run(&add_only, &home, "words", "other", &said(&["o", "p"])), None, "no Edit, no run");
    let edit_only = folder_with("asks-edit", &ASKING.replace("Add=bin/go add\n", ""));
    assert_eq!(add_run(&edit_only, "words", &said(&["o", "p"])), None, "no Add, no run");
    for d in [at, home, add_only, edit_only] {
        let _ = std::fs::remove_dir_all(d);
    }
}

#[test]
fn a_row_fills_the_boxes_by_its_parts() {
    assert_eq!(row_values("teh \u{2192} the", 2), ["teh", "the"]);
    assert_eq!(row_values("a \u{2192} b \u{2192} c", 3), ["a", "b", "c"]);
    assert_eq!(row_values("a \u{2192} b \u{2192} c", 2), ["a", "b \u{2192} c"]);
    assert_eq!(row_values("whole row", 1), ["whole row"]);
    assert_eq!(row_values("no arrow", 2), ["", ""]);
}

#[test]
fn hiding_every_field_never_hides_what_a_plugin_asks_for() {
    let ini = "[Plugin]\nInterface=1\nId=org.example.Hidden\nName=Hidden\nVersion=1.0\nPermissions=network;notifications\n\n\
               [Ring]\nIcon=icon.svg\nLabel=Hidden\nRun=bin/go --show\n\n[Settings]\nFields=one;two\n\n\
               [Field one]\nKind=choice\nLabel=One\nChoicesFrom=found.txt\n\n[Field two]\nKind=choice\nLabel=Two\nChoicesFrom=found.txt\n";
    let dir = folder_with("hidden-all", ini);
    let p = check(&dir).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(p.fields.iter().all(|f| !field_shown(&p, f, &vals(&[]), &[])), "no field is shown");
    assert_eq!(crate::plugins::standing(&p).0, 2, "the card still says what it asks for");
    let named = ini.replace("Fields=one;two", "Fields=one;network").replace("[Field two]", "[Field network]");
    let dir = folder_with("field-named-permission", &named);
    let p = check(&dir).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(p.fields.iter().all(|f| !matches!(f.kind, Kind::Switch)), "a field is not a switch for a permission");
    assert_eq!(crate::plugins::standing(&p).0, 2);
    let asks_by_field = ini.replace("Kind=choice\nLabel=One", "Kind=permission\nLabel=One");
    assert!(says(&asks_by_field, "permission-kind").contains("Kind is \"permission\""), "a field cannot be a permission");
}

const WINDOWED: &str = "[Plugin]\nInterface=1\nId=org.example.Talk\nName=Talk\nVersion=1.0\n\n\
    [Settings]\nFields=history_list;history;clearhistory\n\n\
    [Field history_list]\nKind=list\nLabel=History\nRowsFrom=history-shown.txt\nRemove=bin/go forget-history\nWindow=true\nWith=history;clearhistory\n\n\
    [Field history]\nKind=switch\nLabel=Keep history\nDefault=true\n\n\
    [Field clearhistory]\nKind=button\nLabel=Delete history\nRun=bin/go clear-history\nForGood=true\n";

#[test]
fn a_list_may_open_in_a_window_holding_the_switches_and_buttons_it_names() {
    let dir = folder_with("windowed", WINDOWED);
    let p = check(&dir).unwrap();
    let Kind::List { window, .. } = &p.fields[0].kind else { panic!("not a list") };
    assert_eq!(window.as_deref(), Some(&["history".to_string(), "clearhistory".to_string()][..]));
    assert_eq!(p.fields[2].kind, Kind::Button { run: vec!["bin/go".into(), "clear-history".into()], for_good: true });
    assert_eq!(with_of(&p, "history").map(|f| f.name.as_str()), Some("history_list"), "the switch is drawn in the list's window");
    assert!(with_of(&p, "history_list").is_none());
    let _ = std::fs::remove_dir_all(&dir);
    let plain = folder_with("windowed-none", &WINDOWED.replace("Window=true\nWith=history;clearhistory\n", "").replace("ForGood=true\n", ""));
    let p = check(&plain).unwrap();
    assert!(matches!(&p.fields[0].kind, Kind::List { window: None, .. }), "no Window, rows on the page as before");
    assert!(matches!(&p.fields[2].kind, Kind::Button { for_good: false, .. }));
    assert!(with_of(&p, "history").is_none());
    let _ = std::fs::remove_dir_all(&plain);
    let alone = folder_with("windowed-alone", &WINDOWED.replace("With=history;clearhistory\n", ""));
    assert!(matches!(&check(&alone).unwrap().fields[0].kind, Kind::List { window: Some(w), .. } if w.is_empty()));
    let _ = std::fs::remove_dir_all(&alone);
}

#[test]
fn hostile_window_with_and_for_good_lines_are_refused() {
    for (bad, want) in [
        (WINDOWED.replace("Window=true", "Window=yes"), "Window is true or false"),
        (WINDOWED.replace("Window=true\n", ""), "With needs Window=true"),
        (WINDOWED.replace("With=history;clearhistory", "With=history;missing"), "missing is not"),
        (WINDOWED.replace("With=history;clearhistory", "With=history;history_list"), "history_list is not"),
        (WINDOWED.replace("With=history;clearhistory", "With=history;history"), "history is not"),
        (WINDOWED.replace("With=history;clearhistory", "With=../x"), "../x is not"),
        (WINDOWED.replace("With=history;clearhistory", "With=a;b;c;d;e"), "At most 4"),
        (WINDOWED.replace("ForGood=true", "ForGood=1"), "ForGood is true or false"),
        (WINDOWED.replace("Kind=switch\n", "Kind=text\n").replace("Default=true\n", ""), "history is not"),
    ] {
        let said = says_of(&bad, "bad-window");
        assert!(said.contains(want), "{want:?} not in {said:?}");
    }
}

#[test]
fn a_window_list_reads_a_thousand_rows_from_its_first_quarter_megabyte_and_removes_any_of_them() {
    let at = folder_with("window-rows", WINDOWED);
    let home = home_with("window-rows-home", None);
    let lines = (0..1500).fold(String::new(), |mut s, n| { let _ = writeln!(s, "row {n}"); s });
    std::fs::write(home.join("history-shown.txt"), &lines).unwrap();
    let got = rows_in(&home, "history-shown.txt", true);
    assert_eq!((got.len(), got[999].as_str()), (WINDOW_ROWS, "row 999"));
    assert_eq!(rows_in(&home, "history-shown.txt", false).len(), LIST_ROWS, "a list on the page keeps to fifty");
    assert_eq!(remove_run(&at, &home, "history_list", "row 700"), Some(vec!["bin/go".into(), "forget-history".into(), "row 700".into()]), "a row only the window shows can be removed");
    assert_eq!(remove_run(&at, &home, "history_list", "row 1200"), None, "a row past the thousand is not shown, so not passed on");
    std::fs::write(home.join("history-shown.txt"), format!("first\n{}", format!("{}\n", "\u{e9}".repeat(199)).repeat(5000))).unwrap();
    let got = rows_in(&home, "history-shown.txt", true);
    assert_eq!(got[0], "first");
    assert!(got.len() < WINDOW_ROWS && got.len() * 399 <= 256 * 1024, "{}", got.len());
    for d in [at, home] {
        let _ = std::fs::remove_dir_all(d);
    }
}

#[test]
fn a_window_list_over_its_cap_gives_the_first_rows_that_fit_and_the_shown_text_is_cut() {
    let dir = home_with("rows-cap", None);
    let line = "y".repeat(LIST_ROW_MAX);
    std::fs::write(dir.join("long.txt"), format!("newest\n{}", format!("{line}\n").repeat(400))).unwrap();
    let got = rows_in(&dir, "long.txt", true);
    assert_eq!(got[0], "newest");
    assert!(got.len() > 100 && got.len() < 401, "the rows that fit within 256 KB, not none: {}", got.len());
    assert!(got.iter().all(|r| r.chars().count() <= LIST_ROW_MAX));
    let shown = shown_row(&line);
    assert_eq!(shown.chars().count(), LIST_ROW_CHARS);
    assert_eq!(shown_row("short"), "short");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_long_note_is_shown_whole() {
    let dir = folder_with("noted-long", &(ROLES.replace("Fields=role;on;town;side;speed;desk", "Fields=role;on;town;side;speed;desk;state") + "\n[Field state]\nKind=note\nTextFrom=status.txt\n"));
    let p = check(&dir).unwrap();
    let home = dir.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let said = "Looking for a computer to control this one. On the other computer, set it to control. To let the other computer use this one's keyboard and mouse, press Allow above and tick both, then wait until its name comes up here.";
    std::fs::write(home.join("status.txt"), said).unwrap();
    assert_eq!(note_in(&home, p.fields.last().unwrap()), said);
    let _ = std::fs::remove_dir_all(&dir);
}
