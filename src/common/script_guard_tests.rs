//! No test hands a script Trindle ships to a shell but through `test_script`, whose box keeps it off this computer.

use std::collections::BTreeSet;
use std::path::Path;

use super::clock_guard_tests::{mounted_for_tests, only_tests, rust_files, test_code};

const LET_BY: [&str; 2] = ["src/common/test_script.rs", "src/common/script_guard_tests.rs"];
const SHELLS: [&str; 6] = ["sh", "bash", "dash", "ash", "zsh", "busybox"];
const RUNNERS: [&str; 9] = ["env", "timeout", "setsid", "nohup", "nice", "xargs", "unshare", "chroot", "bwrap"];
const START: &str = "Command::new(";

struct Item {
    name: String,
    function: bool,
    line: usize,
    text: String,
}

fn defines(line: &str) -> Option<(String, bool)> {
    let mut rest = line.trim_start();
    if let Some(open) = rest.strip_prefix("pub(") {
        rest = open.split_once(") ")?.1;
    }
    for before in ["pub ", "async ", "unsafe ", "extern \"C\" "] {
        rest = rest.strip_prefix(before).unwrap_or(rest);
    }
    let (rest, function) = match rest.strip_prefix("fn ") {
        Some(rest) => (rest, true),
        None => (rest.strip_prefix("const ").or_else(|| rest.strip_prefix("static "))?, false),
    };
    let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
    (!name.is_empty() && name != "fn").then_some((name, function))
}

fn items(text: &str) -> Vec<Item> {
    let lines: Vec<&str> = text.lines().map(|l| if l.trim_start().starts_with("//") { "" } else { l }).collect();
    let mut found = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        let Some((name, function)) = defines(line) else { continue };
        let closing = format!("{}}}", &line[..line.len() - line.trim_start().len()]);
        let ends = |l: &&str| if function { l.trim_end() == closing } else { l.trim_end().ends_with(';') };
        let whole = if function { line.trim_end().ends_with('}') } else { ends(line) };
        let end = if whole { at } else { lines[at + 1..].iter().position(ends).map_or(lines.len() - 1, |n| at + 1 + n) };
        found.push(Item { name, function, line: at + 1, text: lines[at..=end].join("\n") });
    }
    found
}

fn literals(text: &str) -> Vec<&str> {
    text.lines().flat_map(|l| l.split('"').skip(1).step_by(2)).collect()
}

fn is_script(at: &Path) -> bool {
    let kind = at.extension().and_then(|e| e.to_str()).unwrap_or_default();
    matches!(kind, "sh" | "py" | "cfg") && at.is_file() || std::fs::read(at).is_ok_and(|b| b.starts_with(b"#!"))
}

fn names_a_script(root: &Path, text: &str) -> bool {
    literals(text).into_iter().any(|said| {
        let path = said.trim_start_matches("../").trim_start_matches('/');
        let whole = matches!(path, "tools" | "system") && text.contains(&format!("join(\"{said}\")"));
        if !whole && !path.starts_with("tools/") && !path.starts_with("system/") {
            return false;
        }
        let known = path.split('{').next().unwrap_or(path);
        let at = root.join(known);
        let holds_one = || std::fs::read_dir(&at).is_ok_and(|mut all| all.any(|e| e.is_ok_and(|e| e.path().is_dir() || is_script(&e.path()))));
        is_script(&at) || holds_one() || (path.starts_with("system/systemd/") && at.is_file()) || (known != path && at.parent().is_some_and(Path::is_dir))
    })
}

fn says(text: &str, name: &str) -> bool {
    let part = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(name).any(|(at, _)| !text[..at].ends_with(part) && !text[at + name.len()..].starts_with(part))
}

fn starts(line: &str, made: &BTreeSet<String>) -> bool {
    let own_name = |l: &str| l.rsplit('/').next().unwrap_or(l).to_string();
    if literals(line).iter().any(|l| SHELLS.contains(&own_name(l).as_str()) && (!l.contains('/') || l.starts_with('/'))) {
        return true;
    }
    !line.contains("std::env::current_exe()") && line.match_indices(START).any(|(at, _)| {
        let given = &line[at + START.len()..];
        let given = given.strip_prefix("crate::common::").unwrap_or(given);
        let given = given.strip_prefix("needs::program(").unwrap_or(given);
        let constant = given.split(')').next().and_then(|g| g.rsplit("::").next()).filter(|g| g.chars().all(|c| c.is_ascii_uppercase() || c == '_'));
        match (given.strip_prefix('"').and_then(|g| g.split('"').next()), constant) {
            (Some(name), _) => RUNNERS.contains(&own_name(name).as_str()),
            (_, Some(name)) => made.contains(name) || RUNNERS.contains(&name.to_lowercase().as_str()),
            _ => true,
        }
    })
}

fn unboxed(root: &Path, whole: &str, tests: &str, known: &BTreeSet<String>) -> Vec<usize> {
    let all = items(whole);
    let mut made: BTreeSet<String> = known.clone();
    loop {
        let more: Vec<String> = all.iter().filter(|i| !made.contains(&i.name))
            .filter(|i| names_a_script(root, &i.text) || made.iter().any(|n| says(&i.text, n))).map(|i| i.name.clone()).collect();
        if more.is_empty() {
            break;
        }
        made.extend(more);
    }
    let functions: Vec<Item> = items(tests).into_iter().filter(|i| i.function).collect();
    let starting: Vec<&Item> = functions.iter().filter(|i| !made.contains(&i.name) && i.text.lines().any(|l| starts(l, &made))).collect();
    let mut found = BTreeSet::new();
    for f in functions.iter().filter(|f| made.contains(&f.name)) {
        for (n, line) in f.text.lines().enumerate() {
            let calls = |s: &&Item| says(line, &s.name) && line.contains(&format!("{}(", s.name));
            if starts(line, &made) || starting.iter().any(calls) {
                found.insert(f.line + n);
            }
        }
    }
    found.into_iter().collect()
}

#[test]
fn no_test_runs_a_shipped_script_outside_the_box() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rust_files(&root.join("src"), &mut files);
    let texts: Vec<_> = files.into_iter().map(|f| (std::fs::read_to_string(&f).unwrap(), f)).collect();
    let mounted: Vec<_> = texts.iter().flat_map(|(text, f)| mounted_for_tests(text, f)).collect();
    let shared: BTreeSet<String> = texts.iter().flat_map(|(text, _)| items(text))
        .filter(|i| !i.function && i.text.trim_start().starts_with("pub") && names_a_script(root, &i.text)).map(|i| i.name).collect();
    let mut found = Vec::new();
    for (text, file) in &texts {
        let name = file.strip_prefix(root).unwrap().to_string_lossy().into_owned();
        if LET_BY.contains(&name.as_str()) {
            continue;
        }
        let all_test = only_tests(&name) || mounted.contains(&file.canonicalize().unwrap());
        let tests = if all_test { text.clone() } else { test_code(text) };
        let lines: Vec<&str> = text.lines().collect();
        found.extend(unboxed(root, text, &tests, &shared).into_iter().map(|n| format!("{name}:{n}: {}", lines[n - 1].trim())));
    }
    assert!(found.is_empty(), "these run a script Trindle ships on this very computer; run it with common::test_script:\n{}", found.join("\n"));
}

#[test]
fn each_way_round_the_box_is_seen() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let seen = |text: &str| unboxed(root, text, text, &BTreeSet::new());
    let cut = "fn one() {\n    let script = between(&read(\"tools/deb/postinst\"), \"a\", \"b\");\n    Command::new(\"sh\").arg(\"-c\").arg(script).status();\n}\n";
    assert_eq!(seen(cut), [3]);
    for (way, line) in [
        ("fn one() {\n    let s = include_str!(\"../../tools/deb/prerm\");\n    std::process::Command::new(\"/bin/sh\").arg(\"-ec\").arg(s);\n}\n", 3),
        ("fn one() {\n    Command::new(\"bash\").arg(root().join(\"tools/lock.sh\"));\n}\n", 2),
        ("fn one() {\n    Command::new(root().join(\"tools/lock.sh\")).status();\n}\n", 2),
        ("fn one() {\n    Command::new(\"env\").arg(root().join(\"tools/lock.sh\")).status();\n}\n", 2),
        ("const HOOK: &str = concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/system/kernel/dkms-hook\");\nfn one() {\n    Command::new(\"sh\").arg(HOOK);\n}\n", 3),
        ("const HOOK: &str = \"system/kernel/dkms-hook\";\nfn one() {\n    Command::new(HOOK).status();\n}\n", 3),
        ("fn one() {\n    let at = top.join(\"tools/apt\").join(name);\n    let mut run = Command::new(needs::program(\"sh\"));\n}\n", 3),
        ("fn one() {\n    let s = read(&format!(\"tools/deb/{script}\"));\n    run(&[\"sh\", \"-c\", &s]);\n}\n", 3),
        ("fn go(s: &str) {\n    Command::new(\"sh\").arg(\"-c\").arg(s);\n}\nfn one() {\n    go(&read(\"tools/deb/postrm\"));\n}\n", 5),
        ("fn piece() -> String {\n    read(\"tools/deb/postrm\")\n}\nfn one() {\n    let words = [piece()];\n    Command::new(&words[0]).status();\n}\n", 6),
    ] {
        assert_eq!(seen(way), [line], "{way}");
    }
    let shared = BTreeSet::from(["SHIPPED".to_string()]);
    let named = "fn one() {\n    Command::new(\"sh\").arg(crate::a::SHIPPED);\n}\n";
    assert_eq!(unboxed(root, named, named, &shared), [2], "a script another file reads");
}

#[test]
fn what_runs_no_shipped_script_on_the_computer_is_let_by() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for fine in [
        "fn one() {\n    test_script::text(&dir, &read(\"tools/deb/prerm\")).arg(\"remove\").output();\n}\n",
        "fn one() {\n    Command::new(\"sh\").arg(\"-c\").arg(\"exit 7\").status();\n}\n",
        "fn one() {\n    assert!(read(\"tools/deb/prerm\").contains(\"x\"));\n}\nfn two() {\n    Command::new(\"sh\").arg(\"-c\").arg(\"exit 7\");\n}\n",
        "fn one() {\n    // Command::new(\"sh\")\n    let s = read(\"tools/deb/prerm\");\n    Command::new(\"dpkg-deb\").arg(\"-c\");\n}\n",
        "fn one() {\n    let s = read(\"system/systemd/trindle-firewall.service\");\n    Command::new(NFT).arg(\"-f\");\n}\n",
        "fn one() {\n    let s = read(\"system/polkit/60-trindle.rules\");\n    Command::new(\"sh\").arg(\"-c\").arg(\"exit 7\");\n}\n",
    ] {
        assert_eq!(unboxed(root, fine, fine, &BTreeSet::new()), [0usize; 0], "{fine}");
    }
}
