//! No test of the desktop, the lock screen's programs, the shared code or the compositor reads a real clock or waits a wall-time amount.

use std::path::{Path, PathBuf};

use super::no_writing_in_place::code;

pub(super) fn test_code(text: &str) -> String {
    text.lines().zip(code(text)).map(|(line, rest)| if rest.is_empty() { format!("{line}\n") } else { "\n".into() }).collect()
}

pub(super) fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

pub(super) fn mounted_for_tests(text: &str, file: &Path) -> Vec<PathBuf> {
    let dir = file.parent().unwrap();
    let own = file.file_stem().unwrap().to_string_lossy().into_owned();
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if *line != "#[cfg(test)]" {
            continue;
        }
        let mut path_attr = None;
        for next in &lines[i + 1..] {
            if let Some(p) = next.strip_prefix("#[path = \"").and_then(|r| r.split('"').next()) {
                path_attr = Some(p.to_string());
            } else if let Some(rest) = next.strip_prefix("pub(crate) mod ").or_else(|| next.strip_prefix("pub mod ")).or_else(|| next.strip_prefix("mod ")) {
                let Some(name) = rest.strip_suffix(';') else { break };
                match &path_attr {
                    Some(p) => out.push(dir.join(p)),
                    None => {
                        let nested = if matches!(own.as_str(), "mod" | "main" | "lib" | "shared") { dir.to_path_buf() } else { dir.join(&own) };
                        out.extend([dir.join(format!("{name}.rs")), nested.join(format!("{name}.rs")), nested.join(name).join("mod.rs")]);
                    }
                }
                break;
            } else if !next.starts_with("#[") {
                break;
            }
        }
    }
    let mut real: Vec<PathBuf> = Vec::new();
    for p in out.into_iter().filter_map(|p| p.canonicalize().ok()) {
        if !real.contains(&p) {
            real.push(p);
        }
    }
    real
}

fn names_a_call(line: &str, read: &str) -> bool {
    line.match_indices(read).any(|(at, _)| {
        !read.starts_with(|c: char| c.is_ascii_alphabetic()) || !line[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
    })
}

pub(super) fn only_tests(name: &str) -> bool {
    let base = name.rsplit('/').next().unwrap_or(name);
    base == "tests.rs"
        || base.ends_with("_tests.rs")
        || base.ends_with("_test.rs")
        || base.starts_with("tests_")
        || base.starts_with("test_")
        || name.contains("/tests/")
        || name.starts_with("src/compose/rig/")
}

fn clock_reads(root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    rust_files(&root.join("src"), &mut files);
    let mounted: Vec<PathBuf> = files.iter().flat_map(|f| mounted_for_tests(&std::fs::read_to_string(f).unwrap(), f)).collect();
    let reads = [
        ["Instant", "::now"].concat(),
        ["SystemTime", "::now"].concat(),
        ["Local", "::now"].concat(),
        [".elaps", "ed()"].concat(),
        ["thread", "::sleep"].concat(),
        ["sleep", "("].concat(),
        ["thread", "_time"].concat(),
        ["recv", "_timeout"].concat(),
        ["wait", "_timeout"].concat(),
        ["park", "_timeout"].concat(),
    ];
    let mut found = Vec::new();
    for file in files {
        let name = file.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
        if name == "src/compose/rig/origin.rs" || name == "src/common/test_clock.rs" || name == "src/common/clock_guard_tests.rs" {
            continue;
        }
        let all_test = only_tests(&name) || mounted.contains(&file.canonicalize().unwrap());
        let text = std::fs::read_to_string(&file).unwrap();
        let code = if all_test { text } else { test_code(&text) };
        for (n, line) in code.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            for read in &reads {
                if names_a_call(line, read) {
                    found.push(format!("{name}:{}: {read}: {}", n + 1, line.trim().chars().take(70).collect::<String>()));
                }
            }
        }
    }
    found
}

#[test]
fn no_test_code_reads_a_real_clock() {
    let found = clock_reads(Path::new(env!("CARGO_MANIFEST_DIR")));
    assert!(found.is_empty(), "{} places in test code read a real clock or wait a wall-time amount:\n{}", found.len(), found.join("\n"));
}

#[test]
fn a_longer_name_is_no_clock_read() {
    assert!(!names_a_call("assert!(super::windows_asleep(image));", &["sleep", "("].concat()));
    assert!(names_a_call("std::thread::sleep(d);", &["sleep", "("].concat()));
    assert!(names_a_call("let t = Instant::now();", &["Instant", "::now"].concat()));
}

#[test]
fn test_code_is_told_from_the_rest() {
    let text = "fn live() { a(); }\n#[cfg(test)]\nuse x;\nfn live2() {}\n#[cfg(test)]\nmod t {\n    fn f() {\n        b();\n    }\n}\nfn live3() {}\n";
    let code = test_code(text);
    assert!(code.contains("use x;") && code.contains("b();"));
    assert!(!code.contains("live"), "{code}");
    let braces = "#[cfg(test)]\nmod t {\n    fn f() {\n        a(\"}}\");\n    }\n    fn g() {\n        b();\n    }\n}\nfn live() {}\n";
    let code = test_code(braces);
    assert!(code.contains("b();") && !code.contains("live"), "a brace in a string ends no test: {code}");
}

#[test]
fn a_file_mounted_for_tests_is_test_code() {
    let dir = std::env::temp_dir().join(format!("clock-guard-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("part")).unwrap();
    for f in ["part/mod.rs", "part/fixture.rs", "odd.rs"] {
        std::fs::write(dir.join(f), "").unwrap();
    }
    let text = "#[cfg(test)]\nmod fixture;\n#[cfg(test)]\n#[path = \"../odd.rs\"]\nmod other;\nmod live;\n";
    let got = mounted_for_tests(text, &dir.join("part/mod.rs"));
    let _ = std::fs::remove_dir_all(&dir);
    let names: Vec<_> = got.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names, ["fixture.rs", "odd.rs"], "{got:?}");
}
