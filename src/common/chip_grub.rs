//! What GRUB measures into PCR 8 when it runs the boot menu as written and starts its first entry.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use crate::boot_measure::{COMMAND, KERNEL_LINE};

const MOST_STEPS: usize = 200_000;
const MOST_DEPTH: usize = 32;
pub const MOST_MENU: usize = 1 << 20;

#[derive(Clone, Debug, PartialEq)]
enum Part {
    Text(String),
    Var(String),
}

#[derive(Clone, Debug, PartialEq)]
struct Word {
    parts: Vec<Part>,
    quoted: bool,
}

impl Word {
    fn plain(&self) -> Option<String> {
        self.parts.iter().map(|p| match p {
            Part::Text(t) => Some(t.as_str()),
            Part::Var(_) => None,
        }).collect()
    }
}

#[derive(Clone, Debug)]
enum Stmt {
    Run(Vec<Word>),
    Entry(Vec<Word>, String),
    Function(String, Rc<Vec<Stmt>>),
    If(Vec<(Vec<Stmt>, Vec<Stmt>)>, Vec<Stmt>),
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Word(Word),
    End,
    Block(String),
}

fn name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn tokens(text: &str) -> Option<Vec<Tok>> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            ' ' | '\t' | '\r' => i += 1,
            '\n' | ';' => {
                out.push(Tok::End);
                i += 1;
            }
            '#' => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            '\\' if chars.get(i + 1) == Some(&'\n') => i += 2,
            '{' if chars.get(i + 1).is_none_or(|c| c.is_whitespace()) => {
                let (raw, next) = block(&chars, i + 1)?;
                out.push(Tok::Block(raw));
                i = next;
            }
            _ => {
                let (word, next) = word(&chars, i)?;
                out.push(Tok::Word(word));
                i = next;
            }
        }
    }
    Some(out)
}

fn block(chars: &[char], from: usize) -> Option<(String, usize)> {
    let (mut depth, mut i, mut quote) = (1, from, None);
    while i < chars.len() {
        let c = chars[i];
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some('"'), '\\') => i += 1,
            (Some(_), _) => {}
            (None, '\'' | '"') => quote = Some(c),
            (None, '\\') => i += 1,
            (None, '{') => depth += 1,
            (None, '}') => {
                depth -= 1;
                if depth == 0 {
                    return Some((chars[from..i].iter().collect(), i + 1));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn word(chars: &[char], mut i: usize) -> Option<(Word, usize)> {
    let mut w = Word { parts: Vec::new(), quoted: false };
    let mut text = String::new();
    let flush = |text: &mut String, w: &mut Word| {
        if !text.is_empty() {
            w.parts.push(Part::Text(std::mem::take(text)));
        }
    };
    while i < chars.len() {
        match chars[i] {
            ' ' | '\t' | '\r' | '\n' | ';' => break,
            '\'' => {
                let end = i + 1 + chars[i + 1..].iter().position(|c| *c == '\'')?;
                text.extend(&chars[i + 1..end]);
                w.quoted = true;
                i = end + 1;
            }
            '"' => {
                w.quoted = true;
                i += 1;
                loop {
                    match *chars.get(i)? {
                        '"' => break,
                        '\\' if matches!(chars.get(i + 1), Some('$' | '"' | '\\')) => {
                            text.push(chars[i + 1]);
                            i += 2;
                        }
                        '\\' if chars.get(i + 1) == Some(&'\n') => i += 2,
                        '$' => {
                            let (var, next) = variable(chars, i)?;
                            match var {
                                Some(v) => {
                                    flush(&mut text, &mut w);
                                    w.parts.push(Part::Var(v));
                                }
                                None => text.push('$'),
                            }
                            i = next;
                        }
                        c => {
                            text.push(c);
                            i += 1;
                        }
                    }
                }
                i += 1;
            }
            '\\' => {
                text.push(*chars.get(i + 1)?);
                i += 2;
            }
            '$' => {
                let (var, next) = variable(chars, i)?;
                match var {
                    Some(v) => {
                        flush(&mut text, &mut w);
                        w.parts.push(Part::Var(v));
                    }
                    None => text.push('$'),
                }
                i = next;
            }
            c => {
                text.push(c);
                i += 1;
            }
        }
    }
    flush(&mut text, &mut w);
    Some((w, i))
}

fn variable(chars: &[char], at: usize) -> Option<(Option<String>, usize)> {
    match chars.get(at + 1) {
        Some('{') => {
            let end = at + 2 + chars[at + 2..].iter().position(|c| *c == '}')?;
            let name: String = chars[at + 2..end].iter().collect();
            (!name.is_empty() && name.chars().all(|c| name_char(c) || "?#@*".contains(c))).then_some((Some(name), end + 1))
        }
        Some(c) if "?#@*".contains(*c) => Some((Some(c.to_string()), at + 2)),
        Some(c) if name_char(*c) => {
            let len = chars[at + 1..].iter().take_while(|c| name_char(**c)).count();
            Some((Some(chars[at + 1..at + 1 + len].iter().collect()), at + 1 + len))
        }
        _ => Some((None, at + 1)),
    }
}

const RESERVED: [&str; 12] = ["then", "elif", "else", "fi", "do", "done", "while", "until", "for", "in", "case", "esac"];

struct Parser {
    toks: Vec<Tok>,
    at: usize,
}

impl Parser {
    fn keyword(&self) -> Option<String> {
        match self.toks.get(self.at)? {
            Tok::Word(w) if !w.quoted => w.plain(),
            _ => None,
        }
    }

    fn list(&mut self, ends: &[&str]) -> Option<(Vec<Stmt>, Option<String>)> {
        let mut out = Vec::new();
        loop {
            match self.toks.get(self.at) {
                None => return ends.is_empty().then_some((out, None)),
                Some(Tok::End) => self.at += 1,
                Some(Tok::Block(_)) => return None,
                Some(Tok::Word(_)) => {
                    let key = self.keyword().unwrap_or_default();
                    if ends.contains(&key.as_str()) {
                        self.at += 1;
                        return Some((out, Some(key)));
                    }
                    if RESERVED.contains(&key.as_str()) {
                        return None;
                    }
                    out.push(if key == "if" { self.branch()? } else { self.command()? });
                }
            }
        }
    }

    fn branch(&mut self) -> Option<Stmt> {
        self.at += 1;
        let mut arms = Vec::new();
        loop {
            let (cond, _) = self.list(&["then"])?;
            let (body, end) = self.list(&["elif", "else", "fi"])?;
            arms.push((cond, body));
            match end.as_deref()? {
                "elif" => continue,
                "else" => return Some(Stmt::If(arms, self.list(&["fi"])?.0)),
                _ => return Some(Stmt::If(arms, Vec::new())),
            }
        }
    }

    fn command(&mut self) -> Option<Stmt> {
        let mut words = Vec::new();
        while let Some(Tok::Word(w)) = self.toks.get(self.at) {
            words.push(w.clone());
            self.at += 1;
        }
        let Some(Tok::Block(raw)) = self.toks.get(self.at).cloned() else { return Some(Stmt::Run(words)) };
        self.at += 1;
        let first = words.first()?.plain()?;
        match first.as_str() {
            "menuentry" | "submenu" => Some(Stmt::Entry(words, raw)),
            "function" if words.len() == 2 => Some(Stmt::Function(words[1].plain()?, Rc::new(parse(&raw)?))),
            _ => None,
        }
    }
}

fn parse(text: &str) -> Option<Vec<Stmt>> {
    let mut p = Parser { toks: tokens(text)?, at: 0 };
    p.list(&[]).map(|(list, _)| list)
}

type Env = BTreeMap<String, String>;

#[derive(Clone, Debug, PartialEq)]
pub struct Boot {
    pub kernel: String,
    pub line: Vec<String>,
    pub images: Vec<String>,
    pub loaded: Vec<(usize, String)>,
}

#[derive(Clone)]
struct State {
    at: usize,
    env: Env,
    functions: BTreeMap<String, Rc<Vec<Stmt>>>,
    entries: Vec<(Option<String>, String)>,
    boot: Option<Boot>,
    loading: Option<Boot>,
    wild: BTreeSet<String>,
    loaded: Vec<(usize, String)>,
}

impl State {
    fn key(&self) -> String {
        format!("{}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}", self.at, self.env, self.functions.keys().collect::<Vec<_>>(), self.entries, self.boot, self.loading, self.wild, self.loaded)
    }
}

fn grub_sets(name: &str) -> bool {
    name.starts_with("feature_") || matches!(name, "root" | "prefix" | "cmdpath" | "grub_platform" | "grub_cpu" | "chosen" | "default" | "timeout"
        | "lang" | "locale_dir" | "secondary_locale_dir" | "pager" | "color_normal" | "color_highlight" | "gfxmode" | "gfxpayload" | "shim_lock" | "lockdown"
        | "check_signatures")
}

fn fresh(name: &str) -> bool {
    name.chars().all(|c| c.is_ascii_digit()) || matches!(name, "?" | "#" | "@" | "*")
}

struct Matcher<'a> {
    said: &'a [String],
    grubenv: Env,
    cfg: Rc<Vec<Stmt>>,
    cfg_path: String,
    steps: usize,
}

pub fn first_entry(said: &[String], stub: &str, cfg: &str, cfg_path: &str, grubenv: &str) -> Option<Boot> {
    let mut m = Matcher { said, grubenv: settings(grubenv)?, cfg: Rc::new(parse(cfg)?), cfg_path: cfg_path.to_string(), steps: 0 };
    let start = State { at: 0, env: Env::new(), functions: BTreeMap::new(), entries: Vec::new(), boot: None, loading: None, wild: BTreeSet::new(), loaded: Vec::new() };
    let ends = m.list(&parse(stub)?, vec![start], 0)?;
    ends.into_iter().find(|s| s.at == said.len()).and_then(|s| s.boot)
}

fn settings(text: &str) -> Option<Env> {
    let mut env = Env::new();
    for line in text.lines().skip(1).filter(|l| !l.starts_with('#') && !l.is_empty()) {
        let (name, value) = line.split_once('=')?;
        let mut out = String::new();
        let mut chars = value.chars();
        while let Some(c) = chars.next() {
            out.push(match c {
                '\\' => match chars.next()? {
                    'n' => '\n',
                    o => o,
                },
                c => c,
            });
        }
        env.insert(name.to_string(), out);
    }
    Some(env)
}

impl Matcher<'_> {
    fn list(&mut self, stmts: &[Stmt], mut states: Vec<State>, depth: usize) -> Option<Vec<State>> {
        for stmt in stmts {
            let mut next = Vec::new();
            let mut seen = std::collections::BTreeSet::new();
            for s in states {
                if s.boot.is_some() {
                    next.push(s);
                    continue;
                }
                for n in self.stmt(stmt, s, depth)? {
                    if seen.insert(n.key()) {
                        next.push(n);
                    }
                }
            }
            states = next;
            if states.is_empty() {
                break;
            }
        }
        Some(states)
    }

    fn stmt(&mut self, stmt: &Stmt, s: State, depth: usize) -> Option<Vec<State>> {
        self.steps += 1;
        if self.steps > MOST_STEPS || depth > MOST_DEPTH {
            return None;
        }
        match stmt {
            Stmt::Function(name, body) => {
                let mut s = s;
                s.functions.insert(name.clone(), body.clone());
                Some(vec![s])
            }
            Stmt::If(arms, otherwise) => {
                let (mut out, mut pending) = (Vec::new(), vec![s]);
                for (cond, body) in arms {
                    let after = self.list(cond, pending, depth)?;
                    out.extend(self.list(body, after.clone(), depth)?);
                    pending = after;
                }
                out.extend(self.list(otherwise, pending, depth)?);
                Some(out)
            }
            Stmt::Entry(words, raw) => {
                let block = Word { parts: vec![Part::Text(format!("{{{raw}}}"))], quoted: true };
                let all: Vec<Word> = words.iter().cloned().chain([block]).collect();
                Some(self.said(&all, &s).into_iter().map(|(mut n, argv)| {
                    let title = (argv[0] == "menuentry").then(|| title(&argv[1..argv.len() - 1])).flatten();
                    n.entries.push((title, raw.clone()));
                    n
                }).collect())
            }
            Stmt::Run(words) => self.run(words, s, depth),
        }
    }

    fn said(&self, words: &[Word], s: &State) -> Vec<(State, Vec<String>)> {
        let Some(said) = self.said.get(s.at).and_then(|t| t.strip_prefix(COMMAND)) else { return Vec::new() };
        let mut out = Vec::new();
        Expand { words, text: said, wild: &s.wild, out: &mut out }.word(0, 0, true, s.env.clone(), Vec::new());
        out.into_iter().map(|(env, argv)| (State { at: s.at + 1, env, ..s.clone() }, argv)).collect()
    }

    fn run(&mut self, words: &[Word], s: State, depth: usize) -> Option<Vec<State>> {
        let mut out = Vec::new();
        for (mut n, argv) in self.said(words, &s) {
            let Some(name) = argv.first().cloned() else { continue };
            if !effects(&mut n, &argv, &self.grubenv) {
                continue;
            }
            match name.as_str() {
                "configfile" if depth == 0 && n.entries.is_empty() && under_boot(argv.get(1)) == Some(self.cfg_path.clone()) && argv.len() == 2 => {
                    let cfg = self.cfg.clone();
                    let before = MENU_FILE.map(|name| n.env.get(name).cloned());
                    let Some(named) = menu_file(&argv[1], n.env.get("root")) else { continue };
                    for (name, value) in MENU_FILE.into_iter().zip(named) {
                        n.env.insert(name.into(), value);
                    }
                    for mut end in self.list(&cfg, vec![n], 1)? {
                        for (name, value) in MENU_FILE.into_iter().zip(before.clone()) {
                            match value {
                                Some(v) => end.env.insert(name.into(), v),
                                None => end.env.remove(name),
                            };
                        }
                        out.extend(self.menu(end, depth)?);
                    }
                }
                "linux" | "linuxefi" | "linux16" => {
                    let line = format!("{KERNEL_LINE}{}", argv[1..].join(" "));
                    if argv.len() > 1 && self.said.get(n.at) == Some(&line) {
                        n.at += 1;
                        if let Some(l) = n.loading.as_mut() {
                            (l.kernel, l.line) = (argv[1].clone(), argv[2..].to_vec());
                        }
                        out.push(n);
                    }
                }
                "insmod" if argv.len() == 2 && module_name(&argv[1]) => {
                    n.loaded.push((s.at, argv[1].clone()));
                    out.push(n);
                }
                "initrd" | "initrdefi" | "initrd16" => {
                    if let Some(l) = n.loading.as_mut() {
                        l.images = argv[1..].to_vec();
                    }
                    out.push(n);
                }
                _ => match n.functions.get(&name).cloned() {
                    Some(body) => out.extend(self.list(&body, vec![n], depth + 1)?),
                    None if REFUSED.contains(&name.as_str()) => {}
                    None => out.push(n),
                },
            }
        }
        Some(out)
    }

    fn menu(&mut self, s: State, depth: usize) -> Option<Vec<State>> {
        let Some((Some(title), raw)) = s.entries.first().cloned() else { return Some(Vec::new()) };
        if self.said.get(s.at) != Some(&format!("{COMMAND}setparams {title}")) {
            return Some(Vec::new());
        }
        let body = parse(&raw)?;
        let mut s = s;
        s.at += 1;
        s.loading = Some(Boot { kernel: String::new(), line: Vec::new(), images: Vec::new(), loaded: Vec::new() });
        let ends = self.list(&body, vec![s], depth + 1)?;
        Some(ends.into_iter().filter_map(|mut e| {
            let mut boot = e.loading.take().filter(|b| !b.kernel.is_empty() && !b.images.is_empty())?;
            boot.loaded = std::mem::take(&mut e.loaded);
            e.boot = Some(boot);
            Some(e)
        }).collect())
    }
}

const REFUSED: [&str; 9] = ["source", ".", "configfile", "eval", "extract_entries_source", "extract_entries_configfile", "normal", "chainloader", "read"];

pub fn module_name(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

const MENU_FILE: [&str; 2] = ["config_file", "config_directory"];

fn menu_file(path: &str, root: Option<&String>) -> Option<[String; 2]> {
    let file = if path.starts_with('(') { path.to_string() } else { format!("({}){path}", root?) };
    let folder = file.rsplit_once('/').map_or(file.as_str(), |(d, _)| d).to_string();
    Some([file, folder])
}

fn under_boot(path: Option<&String>) -> Option<String> {
    let path = path?;
    let path = match path.strip_prefix('(') {
        Some(rest) => &rest[rest.find(')')? + 1..],
        None => path,
    };
    path.starts_with('/').then(|| path.to_string())
}

fn title(words: &[String]) -> Option<String> {
    let mut words = words.iter();
    while let Some(w) = words.next() {
        match w.as_str() {
            "--class" | "--users" | "--hotkey" | "--id" | "--source" => {
                words.next()?;
            }
            "--unrestricted" => {}
            w => return Some(w.to_string()),
        }
    }
    None
}

fn effects(s: &mut State, argv: &[String], grubenv: &Env) -> bool {
    let assign = |s: &mut State, word: &str| match word.split_once('=') {
        Some((name, value)) if !name.is_empty() && name.chars().all(name_char) => {
            s.env.insert(name.to_string(), value.to_string());
        }
        _ => {}
    };
    match argv[0].as_str() {
        "set" if argv.len() == 2 => assign(s, &argv[1]),
        "set" => return false,
        "unset" => argv[1..].iter().for_each(|n| {
            s.env.insert(n.clone(), String::new());
        }),
        "load_env" => {
            if argv[1..].iter().any(|a| a.starts_with('-')) {
                return false;
            }
            for (name, value) in grubenv.iter().filter(|(n, _)| argv.len() == 1 || argv[1..].contains(n)) {
                s.env.insert(name.clone(), value.clone());
            }
        }
        w if w.contains('=') && argv.len() == 1 => assign(s, w),
        w => {
            let mut words = argv[1..].iter().peekable();
            while let Some(a) = words.next() {
                if let Some(set) = a.strip_prefix("--set=") {
                    let name = set.split_once(':').map_or(set, |(_, n)| n).to_string();
                    s.env.remove(&name);
                    s.wild.insert(name);
                } else if a == "--set" || a == "-s" {
                    let name = words.peek().map_or("root", |n| n.as_str()).to_string();
                    s.env.remove(&name);
                    s.wild.insert(name);
                }
            }
            if let Some(found) = w.strip_prefix("search.") {
                if matches!(found, "fs_uuid" | "fs_label" | "file") && argv.len() >= 2 {
                    let name = argv.get(2).map_or("root", |n| n.as_str()).to_string();
                    s.env.remove(&name);
                    s.wild.insert(name);
                }
            }
        }
    }
    true
}

struct Expand<'a, 'o> {
    words: &'a [Word],
    text: &'a str,
    wild: &'a BTreeSet<String>,
    out: &'o mut Vec<(Env, Vec<String>)>,
}

impl Expand<'_, '_> {
    fn word(&mut self, wi: usize, at: usize, first: bool, env: Env, argv: Vec<String>) {
        if self.out.len() >= 4 {
            return;
        }
        let Some(w) = self.words.get(wi) else {
            if at == self.text.len() {
                self.out.push((env, argv));
            }
            return;
        };
        if !w.quoted && w.parts.iter().all(|p| matches!(p, Part::Var(_))) {
            let mut empty = env.clone();
            let all = w.parts.iter().all(|p| match p {
                Part::Var(n) if fresh(n) => true,
                Part::Var(n) if grub_sets(n) || self.wild.contains(n) => empty.entry(n.clone()).or_default().is_empty(),
                Part::Var(n) => empty.get(n).is_none_or(String::is_empty),
                Part::Text(_) => false,
            });
            if all {
                self.word(wi + 1, at, first, empty, argv.clone());
            }
        }
        let at = if first { at } else if self.text[at..].starts_with(' ') { at + 1 } else { return };
        self.part(wi, 0, at, env, String::new(), argv);
    }

    fn part(&mut self, wi: usize, pi: usize, at: usize, env: Env, value: String, argv: Vec<String>) {
        let w = &self.words[wi];
        let Some(part) = w.parts.get(pi) else {
            if w.quoted || !value.is_empty() {
                let mut argv = argv;
                argv.push(value);
                self.word(wi + 1, at, false, env, argv);
            }
            return;
        };
        let known = match part {
            Part::Text(t) => Some(t.clone()),
            Part::Var(n) if fresh(n) => None,
            Part::Var(n) => env.get(n).cloned().or_else(|| (!grub_sets(n) && !self.wild.contains(n)).then(String::new)),
        };
        if let Some(t) = known {
            if self.text[at..].starts_with(&t) {
                self.part(wi, pi + 1, at + t.len(), env, value + &t, argv);
            }
            return;
        }
        let Part::Var(name) = part else { return };
        let room = self.text[at..].find(char::is_whitespace).unwrap_or(self.text.len() - at);
        for len in (0..=room).filter(|l| self.text.is_char_boundary(at + l)) {
            let got = &self.text[at..at + len];
            let mut env = env.clone();
            if !fresh(name) {
                env.insert(name.clone(), got.to_string());
            }
            self.part(wi, pi + 1, at + len, env, value.clone() + got, argv.clone());
        }
    }
}

#[cfg(test)]
#[path = "chip_grub_tests.rs"]
pub mod tests;
