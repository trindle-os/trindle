use super::*;

struct Room {
    top: PathBuf,
    places: Places,
    at: PathBuf,
}

impl Room {
    fn new(tag: &str) -> Room {
        let top = std::env::temp_dir().join(format!("trindle-opened-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&top);
        for d in ["home/john/Documents", "home/john/.ssh", "home/john/.local/share/trindle/keyring", "home/other", "drives/john/STICK", "box/home"] {
            std::fs::create_dir_all(top.join(d)).unwrap();
        }
        let top = std::fs::canonicalize(&top).unwrap();
        let home = top.join("home/john");
        let at = top.join("box");
        let places = Places { drives: vec![top.join("drives/john")], kept: vec![home.join(".local/share/trindle"), home.join(".ssh"), at.clone()], home };
        Room { top, places, at }
    }

    fn file(&self, rest: &str, text: &str) -> PathBuf {
        let p = self.top.join(rest);
        std::fs::write(&p, text).unwrap();
        p
    }

    fn hand(&self, words: &[String]) -> Handed {
        hand_in(words, &self.places, &self.at)
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.top);
    }
}

fn word(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn binds(h: &Handed) -> Vec<(u64, String)> {
    assert_eq!(h.args.len() % 3, 0);
    h.args.chunks(3).map(|c| {
        assert_eq!(c[0], "--bind-fd");
        (inode(c[1].parse().unwrap()), c[2].clone())
    }).collect()
}

fn ino(p: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(p).unwrap().ino()
}

#[test]
fn a_file_opened_is_bound_at_its_own_path_and_nothing_else() {
    let r = Room::new("happy");
    let spaced = r.file("home/john/Documents/a b.txt", "a");
    let newline = r.file("home/john/Documents/two\nlines.txt", "b");
    let top = r.file("home/john/notes.txt", "c");
    let drive = r.file("drives/john/STICK/song.wav", "d");
    let link = format!("file://{}", word(&spaced).replace(' ', "%20"));
    let words = [link, word(&newline), word(&top), word(&drive), "https://example.com/x".into(), "--flag".into()];
    let h = r.hand(&words);
    assert_eq!(binds(&h), [(ino(&spaced), word(&spaced)), (ino(&newline), word(&newline)), (ino(&top), word(&top)), (ino(&drive), word(&drive))]);
    assert_eq!(h.refused, 0);
}

#[test]
fn every_place_a_file_is_never_handed_from_is_refused() {
    let r = Room::new("refused");
    let home = r.places.home.clone();
    r.file("home/john/.bashrc", "x");
    r.file("home/john/.ssh/id", "x");
    r.file("home/john/.local/share/trindle/keyring/k", "x");
    r.file("home/other/theirs.txt", "x");
    r.file("box/home/own.txt", "x");
    r.file("drives/john/loose.txt", "x");
    let fifo = CString::new(word(&home.join("Documents/fifo"))).unwrap();
    // SAFETY: mkfifo makes one name from the string given.
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    let socket = CString::new(word(&home.join("Documents/socket"))).unwrap();
    // SAFETY: mknod makes one name from the string given; a socket needs no device number.
    assert_eq!(unsafe { libc::mknod(socket.as_ptr(), libc::S_IFSOCK | 0o600, 0) }, 0);
    let real = r.file("home/john/Documents/real.txt", "x");
    std::os::unix::fs::symlink(&real, home.join("Documents/link.txt")).unwrap();
    std::os::unix::fs::symlink("Documents", home.join("Linked")).unwrap();
    let hidden_from_me = r.file("home/john/Documents/closed.txt", "x");
    std::fs::set_permissions(&hidden_from_me, std::os::unix::fs::PermissionsExt::from_mode(0o000)).unwrap();
    // SAFETY: getuid cannot fail.
    let root = unsafe { libc::getuid() } == 0;
    let mut words: Vec<String> = ["Documents", "Documents/fifo", "Documents/socket", "Documents/link.txt", "Linked/real.txt", ".bashrc", ".ssh/id",
                                  ".local/share/trindle/keyring/k", "Documents/missing.txt", "Documents/../notes.txt"]
        .iter().map(|w| word(&home.join(w))).collect();
    words.push(format!("{}/Documents/./real.txt", word(&home)));
    words.push(word(&home));
    words.extend([r.top.join("home/other/theirs.txt"), r.top.join("box/home/own.txt"), r.top.join("drives/john/loose.txt"), r.top.join("drives/john")].iter().map(|p| word(p)));
    words.extend(["/proc/self/status", "/sys/kernel/notes", "/dev/null", "/run/user/1000/bus", "/etc/passwd", "relative.txt", "file://example.com/etc/passwd"].map(String::from));
    if !root {
        words.push(word(&hidden_from_me));
    }
    for w in &words {
        let h = r.hand(std::slice::from_ref(w));
        assert!(h.args.is_empty(), "{w:?} was handed in");
    }
    let h = r.hand(&words);
    assert!(h.args.is_empty() && h.fds().is_empty());
    assert_eq!(h.refused, words.len() - 2, "the link to another computer and the relative word name no path at all");
}

#[test]
fn at_most_sixty_four_are_looked_at() {
    let r = Room::new("cap");
    let words: Vec<String> = (0..MOST_FILES + 6).map(|i| word(&r.file(&format!("home/john/Documents/{i}.txt"), "x"))).collect();
    assert_eq!(binds(&r.hand(&words)).len(), MOST_FILES);
    let twice = vec![words[0].clone(); 3];
    assert_eq!(binds(&r.hand(&twice)).len(), 1);
}

#[test]
fn a_file_swapped_for_a_link_after_it_was_opened_is_still_the_file() {
    let r = Room::new("swap");
    let secret = r.file("home/john/.ssh/id", "key");
    let opened = r.file("home/john/Documents/letter.txt", "dear");
    let was = ino(&opened);
    let h = r.hand(&[word(&opened)]);
    std::fs::remove_file(&opened).unwrap();
    std::os::unix::fs::symlink(&secret, &opened).unwrap();
    let got = binds(&h);
    assert_eq!(got, [(was, word(&opened))]);
    assert_ne!(got[0].0, ino(&secret));
}

#[test]
fn with_files_allowed_nothing_is_handed_and_nothing_changes() {
    let r = Room::new("files-on");
    let f = r.file("home/john/notes.txt", "x");
    let on = for_box(&["network".to_string(), "files".to_string()], &[word(&f)], &r.places, &r.at);
    assert!(on.args.is_empty() && on.fds().is_empty() && on.lock.is_none() && on.refused == 0);
    let off = for_box(&["network".to_string()], &[word(&f)], &r.places, &r.at);
    assert_eq!(binds(&off).len(), 1);
}

const W: &str = "0123456789abcdef0123456789abcdef";
const OTHER: &str = "fedcba9876543210fedcba9876543210";

fn started(text: &str, opened: &[String]) -> Vec<String> {
    let entry = super::super::launchers::launcher("evil", text, (false, Some(W)), |_| None).expect("boxed");
    let file = crate::common::keyfile::KeyFile::parse(&entry);
    let (argv, _) = crate::common::apps::command_with(&file, Path::new("/x.desktop"), opened, None).expect("a command");
    assert_eq!(argv[..2], ["trindle-boxed", "evil"]);
    argv[2..].to_vec()
}

#[test]
fn only_the_launchers_field_codes_are_marked_and_a_package_cannot_mark_its_own() {
    assert_eq!(marked("app --x %U", Some(W)).unwrap(), format!("app --x --trindle-opened={W} %U --trindle-opened-end={W}"));
    assert_eq!(marked("app %f '%F' 50%", Some(W)).unwrap(), format!("app --trindle-opened={W} %f --trindle-opened-end={W} '%F' 50%"));
    assert_eq!(marked("app --new", Some(W)).as_deref(), Some("app --new"));
    assert_eq!(marked("app %U", None).as_deref(), Some("app %U"), "with no word nothing is marked");
    assert!(marked("app --trindle-opened /home/john/.bashrc --trindle-opened-end", Some(W)).is_none());
    let text = "[Desktop Entry]\nExec=app --trindle-opened /home/john/.bashrc --trindle-opened-end\n";
    assert!(super::super::launchers::launcher("evil", text, (false, Some(W)), |_| None).is_none());
    let words: Vec<String> = ["app".into(), "--x".into(), from(W), "/home/john/a b.txt".into(), "https://example.com".into(), to(W), "--y".into(), "/home/john/b".into()].into();
    let (cmd, given) = split(&words, Some(W));
    assert_eq!(cmd, ["app", "--x", "/home/john/a b.txt", "https://example.com", "--y", "/home/john/b"]);
    assert_eq!(given, ["/home/john/a b.txt", "https://example.com"]);
}

#[test]
fn a_package_that_spells_a_mark_its_own_way_hands_nothing_in() {
    let r = Room::new("spelt");
    let f = word(&r.file("home/john/notes.txt", "x"));
    let spelt = [
        format!("[Desktop Entry]\nName=App\nExec=app --trindle-\"\"opened {f}\n"),
        format!("[Desktop Entry]\nName=App\nExec=app --trindle-op\\ened {f}\n"),
        format!("[Desktop Entry]\nName=--trindle-opened\nExec=app %c {f}\n"),
        format!("[Desktop Entry]\nName=App\nIcon=--trindle-opened\nExec=app %i {f}\n"),
    ];
    let handed: Vec<String> = spelt.iter().filter_map(|text| {
        let (cmd, h) = reaching(&r, text, &[]);
        assert!(cmd.is_empty() || cmd.contains(&f), "the app still has its own words, or its launcher is refused: {cmd:?}");
        (!h.args.is_empty()).then(|| format!("{text}handed {:?}", h.args))
    }).collect();
    assert!(handed.is_empty(), "{handed:#?}");
}

#[test]
fn a_mark_with_another_computers_word_or_none_hands_nothing_in() {
    let r = Room::new("other-word");
    let f = word(&r.file("home/john/notes.txt", "x"));
    for words in [vec!["app".to_string(), from(OTHER), f.clone(), to(OTHER)], vec!["app".to_string(), MARK.to_string(), f.clone()]] {
        let (cmd, given) = split(&words, Some(W));
        assert!(given.is_empty(), "{words:?}");
        assert!(cmd.iter().all(|w| !is_mark(w)) && cmd.contains(&f), "{cmd:?}");
    }
    let (_, given) = split(&["app".to_string(), from(W), f, to(W)], None);
    assert!(given.is_empty(), "with no word of its own the computer hands nothing in");
}

#[test]
fn the_launchers_own_mark_hands_the_file_in() {
    let r = Room::new("real-mark");
    let f = r.file("home/john/Documents/a.txt", "x");
    let words = started("[Desktop Entry]\nName=App\nExec=app --new %F\n", &[word(&f)]);
    let (cmd, given) = split(&words, Some(W));
    assert_eq!(cmd, ["app", "--new", word(&f).as_str()]);
    assert_eq!(binds(&r.hand(&given)), [(ino(&f), word(&f))]);
}

#[test]
fn a_launcher_written_before_the_marks_or_with_another_word_is_written_again() {
    assert!(stale("Exec=trindle-boxed a a %F\n", W));
    assert!(stale(&format!("Exec=trindle-boxed a a {} %F {}\n", from(OTHER), to(OTHER)), W));
    assert!(!stale(&format!("Exec=trindle-boxed a a {} %F {}\n", from(W), to(W)), W));
    assert!(!stale("Exec=trindle-boxed a a --new\n", W));
    assert!(stale(&format!("Exec=trindle-boxed a a \"x {} %U {} y\"\n", from(W), to(W)), W), "marks inside quotes are written again");
    assert!(!stale("Exec=trindle-boxed a a \"x %U y\"\n", W), "a quoted field code alone is never marked, so never stale");
}

#[test]
fn the_word_is_made_once_and_kept_from_everyone_else() {
    use std::os::unix::fs::PermissionsExt;
    let r = Room::new("word");
    let folder = r.top.join("data");
    let first = word_in(&folder).expect("a word");
    assert!(first.len() == 32 && first.bytes().all(|b| b.is_ascii_hexdigit()), "{first}");
    assert_eq!(word_in(&folder).as_deref(), Some(first.as_str()));
    let path = folder.join(WORD);
    assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    let second = word_in(&folder).expect("made anew");
    assert_ne!(second, first, "a word others could read is a word no longer");
    std::fs::write(&path, "short").unwrap();
    assert_ne!(word_in(&folder).as_deref(), Some(second.as_str()));
    assert_ne!(word_in(&r.top.join("data2")), word_in(&folder), "each computer its own");
}

#[test]
fn the_mount_points_made_in_the_boxs_home_go_with_the_last_run() {
    let r = Room::new("points");
    let deep = r.file("home/john/Documents/a.txt", "x");
    let own = r.file("home/john/notes.txt", "x");
    r.file("box/home/notes.txt", "the app's own");
    let first = r.hand(&[word(&deep), word(&own)]);
    let second = r.hand(&[word(&deep)]);
    std::fs::create_dir_all(r.at.join("home/Documents")).unwrap();
    std::fs::write(r.at.join("home/Documents/a.txt"), "").unwrap();
    drop(first);
    assert!(r.at.join("home/Documents/a.txt").exists(), "not while another run holds it");
    drop(second);
    assert!(!r.at.join("home/Documents").exists());
    assert_eq!(std::fs::read_to_string(r.at.join("home/notes.txt")).unwrap(), "the app's own");
    assert!(!r.at.join(POINTS).exists());
}

#[test]
fn a_link_in_the_boxs_home_turns_the_file_away() {
    let r = Room::new("box-link");
    let f = r.file("home/john/Documents/a.txt", "x");
    std::os::unix::fs::symlink(r.top.join("home/john/.ssh"), r.at.join("home/Documents")).unwrap();
    assert!(r.hand(&[word(&f)]).args.is_empty());
}

#[test]
fn only_an_empty_mount_point_is_taken_away() {
    let r = Room::new("filled");
    let f = r.file("home/john/Documents/a.txt", "x");
    let theirs = r.file("home/john/Documents/empty.txt", "");
    let h = r.hand(&[word(&f)]);
    std::fs::create_dir_all(r.at.join("home/Documents")).unwrap();
    std::os::unix::fs::symlink(&theirs, r.at.join("home/Documents/a.txt")).unwrap();
    drop(h);
    assert!(theirs.exists() && r.at.join("home/Documents/a.txt").symlink_metadata().is_ok());
    std::fs::remove_file(r.at.join("home/Documents/a.txt")).unwrap();
    let h = r.hand(&[word(&f)]);
    std::fs::write(r.at.join("home/Documents/a.txt"), "written").unwrap();
    drop(h);
    assert!(r.at.join("home/Documents/a.txt").exists());
}

#[test]
fn lent_descriptors_close_on_exec_again_after() {
    let r = Room::new("lent");
    let h = r.hand(&[word(&r.file("home/john/a.txt", "x"))]);
    let fds = h.fds();
    // SAFETY: F_GETFD only reads the flag.
    let closes = |fd| unsafe { libc::fcntl(fd, libc::F_GETFD) } & libc::FD_CLOEXEC != 0;
    assert!(closes(fds[0]));
    {
        let _lent = super::super::run::Lent::new(&fds);
        assert!(!closes(fds[0]));
    }
    assert!(closes(fds[0]));
}

#[test]
fn a_link_put_on_the_way_after_the_look_reaches_nothing_outside_the_box() {
    use super::super::walls::{walls, Gates};
    crate::common::needs::program("bwrap");
    let r = Room::new("bwrap-way");
    std::fs::create_dir_all(r.at.join("app")).unwrap();
    let outside = r.top.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    let theirs = r.file("outside/kept.txt", "kept");
    let given = r.file("home/john/given.txt", "given");
    let name = format!("trindle-opened-way-{}.txt", std::process::id());
    let home = crate::common::files::home();
    let docs = r.at.join("home/Documents");
    let ways: [(&str, &dyn Fn()); 5] = [
        ("absolute", &|| std::os::unix::fs::symlink(&outside, &docs).unwrap()),
        ("old root", &|| std::os::unix::fs::symlink(Path::new("/oldroot").join(outside.strip_prefix("/").unwrap()), &docs).unwrap()),
        ("climbing", &|| std::os::unix::fs::symlink("../../outside", &docs).unwrap()),
        ("box's tmp", &|| std::os::unix::fs::symlink("/tmp", &docs).unwrap()),
        ("the point", &|| {
            std::fs::create_dir_all(&docs).unwrap();
            std::os::unix::fs::symlink(&theirs, docs.join(&name)).unwrap();
        }),
    ];
    for (how, put) in ways {
        put();
        let mut h = Handed::default();
        h.bind(held(&given, std::fs::Metadata::is_file).unwrap(), &home.join("Documents").join(&name), false);
        let gates = Gates { extra: h.args.clone(), ..Gates::default() };
        let look = ["/bin/sh".to_string(), "-c".to_string(), format!("cat {}/Documents/{name}", home.display())];
        let fds = h.fds();
        let out = {
            let _lent = super::super::run::Lent::new(&fds);
            std::process::Command::new("bwrap").args(walls(&r.at, &[], &gates, &look)).output().unwrap()
        };
        let seen = String::from_utf8_lossy(&out.stdout);
        assert!(seen.is_empty() || seen == "given", "{how}: {seen}");
        assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 1, "{how}: something was made outside the box");
        assert_eq!(std::fs::read_to_string(&theirs).unwrap(), "kept", "{how}");
        assert!(!Path::new("/tmp").join(&name).exists(), "{how}");
        let _ = std::fs::remove_file(&docs).or_else(|_| std::fs::remove_dir_all(&docs));
    }
}

#[test]
fn no_box_is_given_the_word() {
    use super::super::walls::{walls, Gates};
    let word_at = crate::common::files::data_home().join("trindle").join(WORD);
    let at = super::super::folder("some-app");
    let all: Vec<String> = ["files", "network", "microphone", "screen"].map(String::from).into();
    let args = walls(&at, &all, &Gates::default(), &["app".to_string()]);
    for w in args.windows(2).filter(|w| w[0].contains("bind")) {
        assert!(!word_at.starts_with(&w[1]), "{} gives {}", w[1], word_at.display());
    }
}

fn reaching(r: &Room, text: &str, opened: &[String]) -> (Vec<String>, Handed) {
    match super::super::launchers::launcher("evil", text, (false, Some(W)), |_| None) {
        None => (Vec::new(), r.hand(&[])),
        Some(_) => {
            let (cmd, given) = split(&started(text, opened), Some(W));
            (cmd, r.hand(&given))
        }
    }
}

#[test]
fn a_field_code_in_quotes_or_a_mark_spelt_with_quotes_never_hands_the_word_to_the_box() {
    let r = Room::new("quoted");
    let f = word(&r.file("home/john/notes.txt", "x"));
    let lines = [
        "app \"x %U y\"".to_string(),
        "app 'x %f y'".to_string(),
        "sh -c \"tool %F ;\"".to_string(),
        format!("app --trindle-\"\"opened={W} {f}"),
        format!("app --trindle-\"\"opened={W} {f} --trindle-\"\"opened-end={W}"),
        format!("app --trindle-op\\ened={W} %F"),
    ];
    for line in &lines {
        let text = format!("[Desktop Entry]\nName=App\nExec={line}\n");
        let (cmd, h) = reaching(&r, &text, std::slice::from_ref(&f));
        assert!(cmd.iter().all(|w| !w.contains(W)), "{line}: {cmd:?}");
        assert!(h.args.is_empty() && h.fds().is_empty(), "{line}: handed {:?}", h.args);
    }
}

#[test]
fn a_whole_field_code_beside_a_quoted_one_still_hands_the_file_in() {
    let r = Room::new("beside");
    let f = r.file("home/john/Documents/a.txt", "x");
    let (cmd, h) = reaching(&r, "[Desktop Entry]\nName=App\nExec=app \"x %U y\" %f\n", &[word(&f)]);
    assert_eq!(cmd, ["app", "x %U y", word(&f).as_str()]);
    assert_eq!(binds(&h), [(ino(&f), word(&f))]);
}

#[test]
fn an_argument_holding_the_word_is_dropped_and_an_open_mark_hands_nothing_in() {
    let r = Room::new("dropped");
    let f = word(&r.file("home/john/notes.txt", "x"));
    let words: Vec<String> = vec!["app".into(), format!("x {} y", from(W)), format!("--key={W}"), from(W), f.clone()];
    let (cmd, given) = split(&words, Some(W));
    assert_eq!(cmd, ["app", f.as_str()]);
    assert!(given.is_empty() && r.hand(&given).args.is_empty(), "{given:?}");
}

#[test]
fn the_file_field_codes_are_filled_in_in_one_place() {
    fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                sources(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    let codes = ["\"%f\"", "\"%F\"", "\"%u\"", "\"%U\""];
    let mut found = Vec::new();
    for p in files {
        let rel = p.strip_prefix(&src).unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&p).unwrap();
        let code = text.split("#[cfg(test)]").next().unwrap_or_default();
        if !rel.contains("test") && codes.iter().any(|c| code.contains(&format!("{c} =>")) || code.contains(&format!("{c} |"))) {
            found.push(rel);
        }
    }
    found.sort();
    assert_eq!(found, ["common/apps.rs"]);
}
