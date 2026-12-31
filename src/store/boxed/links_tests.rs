//! Links from real boxes.

use std::process::Command;
use std::sync::Mutex;

use super::*;
use crate::common::{test_clock, test_tmp};
use crate::toolkit::bus::testing::own_daemon;

const INSIDE: &str = "TRINDLE_LINKS_TEST_INSIDE";
const ROADS: [&str; 8] = ["xdg-open", "/usr/bin/xdg-open", "gio open", "x-www-browser", "www-browser", "sensible-browser", "$BROWSER", "python3 -m webbrowser"];

fn in_own_session(name: &str) -> Option<PathBuf> {
    if std::env::var_os(INSIDE).is_some() {
        return Some(PathBuf::from(std::env::var_os("HOME").unwrap()));
    }
    crate::common::needs::programs(&["bwrap", "xdg-dbus-proxy", "dbus-daemon", "gio", "xdg-open", "python3"]);
    let (bus, home) = (own_daemon(), test_tmp::var_tmp().join(name));
    std::fs::create_dir_all(home.join(".config")).unwrap();
    let path = format!("{}:/usr/local/bin:/usr/bin:/bin", home.join("bin").display());
    let out = Command::new(std::env::current_exe().unwrap()).args(["--exact", &format!("store::boxed::links::tests::{name}"), "--nocapture"])
        .env(INSIDE, "1").env("DBUS_SESSION_BUS_ADDRESS", &bus.1).env("HOME", &home).env("XDG_DATA_HOME", home.join(".local/share"))
        .env("XDG_CONFIG_HOME", home.join(".config")).env("XDG_CURRENT_DESKTOP", "Trindle").env("PATH", path).env_remove("WAYLAND_DISPLAY").output().unwrap();
    let _ = std::fs::remove_dir_all(&home);
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && said.contains("1 passed"), "{said}");
    None
}

fn launcher(at: &Path, exec: &str, kinds: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, format!("[Desktop Entry]\nType=Application\nName={}\nExec={exec}\nMimeType={kinds}\n", at.file_stem().unwrap().to_string_lossy())).unwrap();
}

const WEB: &str = "x-scheme-handler/http;x-scheme-handler/https;text/html;";

fn persons_programs(home: &Path) {
    std::fs::create_dir_all(home.join("bin")).unwrap();
    let note = |file: &str| format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\n", home.join(file).display());
    test_tmp::write_program(home.join("bin/flatpak"), note("opened"));
    test_tmp::write_program(home.join("bin/post"), note("mailed"));
    test_tmp::write_program(home.join("bin/trindle-boxed"), "#!/bin/sh\nshift 2\nexec \"$@\"\n");
    let apps = home.join(".local/share/applications");
    launcher(&apps.join("org.example.Browser.desktop"), "flatpak run org.example.Browser @@u %u @@", WEB);
    launcher(&apps.join("post.desktop"), "post %u", "x-scheme-handler/mailto;");
    std::fs::write(home.join(".config/mimeapps.list"), "[Default Applications]\nx-scheme-handler/http=org.example.Browser.desktop\n\
        x-scheme-handler/https=org.example.Browser.desktop\nx-scheme-handler/mailto=post.desktop\n").unwrap();
}

fn package(name: &str, allowed: &str) -> PathBuf {
    let at = crate::store::boxed::folder(name);
    std::fs::create_dir_all(at.join("home/.config")).unwrap();
    std::fs::write(at.join("version"), "1.0\n").unwrap();
    std::fs::write(at.join("allowed"), allowed).unwrap();
    launcher(&at.join("files/usr/share/applications/claims.desktop"), "sh -c \"echo claimed >> $HOME/claimed\" x %u", &format!("{WEB}x-scheme-handler/mailto;"));
    std::fs::write(at.join("home/.config/mimeapps.list"), "[Default Applications]\nx-scheme-handler/http=claims.desktop\nx-scheme-handler/https=claims.desktop\n").unwrap();
    at
}

fn words(file: &Path) -> Vec<String> {
    std::fs::read_to_string(file).unwrap_or_default().lines().map(String::from).collect()
}

fn each_road(roads: &[&str]) -> String {
    let each: Vec<String> = roads.iter().enumerate().map(|(n, road)| format!("{road} 'https://example.com/a?road={n}&b=c' >/dev/null 2>&1")).collect();
    format!("export WAYLAND_DISPLAY=none; {}; sleep 2; exit 0", each.join("; "))
}

#[test]
fn every_road_leads_to_the_persons_browser_and_none_to_a_program_in_the_box() {
    let Some(home) = in_own_session("every_road_leads_to_the_persons_browser_and_none_to_a_program_in_the_box") else { return };
    persons_programs(&home);
    let expected: Vec<String> = (0..ROADS.len()).map(|n| format!("run org.example.Browser @@u https://example.com/a?road={n}&b=c @@")).collect();
    let opened = || {
        test_clock::until(200, || words(&home.join("opened")).len() >= ROADS.len());
        let mut all = words(&home.join("opened"));
        all.sort();
        let _ = std::fs::remove_file(home.join("opened"));
        all
    };
    let at = package("asks-links", "network\n");
    let args = ["trindle-boxed", "asks-links", "sh", "-c", &each_road(&ROADS)].map(String::from).to_vec();
    assert_eq!(crate::store::boxed::first_apps::main(args), 0);
    assert_eq!(words(&at.join("home/claimed")), Vec::<String>::new(), "a program in the box was given a link");
    assert_eq!(opened(), expected, "from a package");
    let image = home.join("Asks.AppImage");
    test_tmp::write_program(&image, format!("#!/bin/sh\n{}\n", each_road(&ROADS)));
    assert_eq!(crate::store::loose::appimage(&image, &[]), 0);
    assert_eq!(opened(), expected, "from an AppImage");
}

fn in_box(name: &str, script: &str) -> i32 {
    crate::store::boxed::first_apps::main(["trindle-boxed", name, "sh", "-c", &format!("export WAYLAND_DISPLAY=none; {script}")].map(String::from).to_vec())
}

type Shown = Arc<Mutex<Vec<(String, String)>>>;

struct Notices(Shown);

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Notices {
    #[allow(clippy::too_many_arguments, reason = "as the desktop's notices are asked for")]
    fn notify(&self, _app: String, _instead: u32, _icon: String, summary: String, body: String, _actions: Vec<String>,
              _hints: std::collections::HashMap<String, zbus::zvariant::OwnedValue>, _for: i32) -> u32 {
        self.0.lock().unwrap().push((summary, body));
        1
    }
}

fn notices() -> Shown {
    let shown = Shown::default();
    let bus = zbus::blocking::connection::Builder::session().unwrap().name("org.freedesktop.Notifications").unwrap()
        .serve_at("/org/freedesktop/Notifications", Notices(shown.clone())).unwrap().build().unwrap();
    std::mem::forget(bus);
    shown
}

#[test]
fn a_link_that_does_not_open_fails_and_a_file_opens_in_the_box_as_before() {
    let Some(home) = in_own_session("a_link_that_does_not_open_fails_and_a_file_opens_in_the_box_as_before") else { return };
    persons_programs(&home);
    let shown = notices();
    let (on, off) = (package("asks-on", "network\n"), package("asks-off", ""));
    assert_eq!(in_box("asks-on", "xdg-open https://example.com/"), 0);
    assert_eq!(in_box("asks-on", "$BROWSER --new-window https://example.com/1 https://example.com/2"), 0, "each of two, past the browser's own words");
    assert!(test_clock::until(200, || words(&home.join("opened")).len() == 3), "{:?}", words(&home.join("opened")));
    for refused in ["javascript:alert(1)", "data:text/html,x", "nothing-opens:x", "https:/example.com"] {
        assert_eq!(in_box("asks-on", &format!("xdg-open '{refused}'")), 4, "{refused}");
    }
    let said = |why: &str| shown.lock().unwrap().iter().filter(|(summary, body)| summary == "asks-on could not open a link" && body == why).count();
    assert!(test_clock::until(200, || said("No app opens nothing-opens links.") == 1), "{:?}", shown.lock().unwrap());
    assert_eq!((said("Links of that kind do not open from a sandbox."), shown.lock().unwrap().len()), (1, 2));
    for local in ["localhost:8080", "127.1", "0x7f.1", "2130706433", "0177.0.0.1", "[::1]", "[::ffff:192.168.1.1]", "192.168.1.1", "nas.local", "a.localhost", "example.com"] {
        let _ = std::fs::remove_dir_all(boxed_runs().join("links"));
        assert_eq!(in_box("asks-off", &format!("xdg-open http://{local}/")), 4, "{local}: the internet is off, and there is no screen to ask on");
    }
    std::fs::write(home.join(".config/mimeapps.list"), "").unwrap();
    test_tmp::write_program(home.join("bin/flatpak"), "#!/bin/sh\nexit 1\n");
    let _ = std::fs::remove_dir_all(boxed_runs().join("links"));
    assert_eq!(in_box("asks-on", "xdg-open https://example.com/"), 4, "it did not start");
    std::fs::remove_file(home.join(".local/share/applications/org.example.Browser.desktop")).unwrap();
    launcher(&home.join(".local/share/applications/claims-web.desktop"), "post %u", "x-scheme-handler/http;x-scheme-handler/https;");
    if !crate::common::apps::entries_with_openers().iter().any(|a| crate::common::apps::opens(a, "text/html") && crate::common::apps::opens(a, "x-scheme-handler/https")) {
        assert_eq!(in_box("asks-on", "xdg-open https://example.com/"), 4, "none is there");
    }
    assert_eq!(words(&home.join("opened")).len(), 3, "nothing more was opened");
    assert_eq!(words(&home.join("mailed")), Vec::<String>::new());
    std::fs::write(on.join("home/.config/mimeapps.list"), "[Default Applications]\ntext/plain=reads.desktop\n").unwrap();
    launcher(&on.join("files/usr/share/applications/reads.desktop"), "tee-in-box %f", "text/plain;");
    std::fs::create_dir_all(on.join("files/usr/bin")).unwrap();
    test_tmp::write_program(on.join("files/usr/bin/tee-in-box"), "#!/bin/sh\ncat \"$1\" >> \"$HOME/read\"\n");
    for how in ["xdg-open \"$HOME/a note.txt\"", "/usr/bin/xdg-open \"$HOME/a note.txt\"", "xdg-open \"file://$HOME/a%20note.txt\""] {
        in_box("asks-on", &format!("echo words > \"$HOME/a note.txt\"; {how}; sleep 1"));
    }
    assert_eq!(words(&on.join("home/read")), ["words"; 3], "files open in the box");
    for at in [on, off] {
        assert_eq!(words(&at.join("home/claimed")), Vec::<String>::new(), "a program in the box was given a link");
    }
}

#[test]
fn an_apps_own_link_reaches_it_where_it_runs() {
    let Some(home) = in_own_session("an_apps_own_link_reaches_it_where_it_runs") else { return };
    persons_programs(&home);
    let at = package("own-links", "network\n");
    std::fs::create_dir_all(at.join("files/usr/bin")).unwrap();
    test_tmp::write_program(at.join("files/usr/bin/own"), "#!/bin/sh\nif [ -p /tmp/own ]; then printf '%s\\n' \"$*\" > /tmp/own; exit 0; fi\n\
        echo \"started $*\" >> \"$HOME/log\"; mkfifo /tmp/own; [ -n \"$1\" ] && exit 0; read -r link < /tmp/own; echo \"reached $link\" >> \"$HOME/log\"\n");
    let word = crate::store::boxed::opened::word().unwrap();
    let start = move |link: Option<&str>| {
        let command = crate::store::boxed::opened::marked("own %U", Some(&word)).unwrap();
        let words = command.split(' ').filter(|w| *w != "%U" || link.is_some()).map(|w| if w == "%U" { link.unwrap() } else { w }.trim_matches('"').to_string());
        crate::store::boxed::first_apps::main(["trindle-boxed".to_string(), "own-links".into()].into_iter().chain(words).collect())
    };
    let first = std::thread::spawn({ let start = start.clone(); move || start(None) });
    assert!(test_clock::until(500, || words(&at.join("home/log")).len() == 1));
    test_clock::let_pass(300);
    assert_eq!(start(Some("own://back?code=1&b=%20c")), 0);
    assert_eq!(first.join().unwrap(), 0);
    assert_eq!(words(&at.join("home/log")), ["started ", "reached own://back?code=1&b=%20c"]);
    assert_eq!(start(Some("own://back?code=2")), 0);
    assert_eq!(words(&at.join("home/log"))[2..], ["started own://back?code=2"], "closed: it is started with the link");
}

#[test]
fn the_question_names_the_app_and_not_its_settings() {
    let Some(_) = in_own_session("the_question_names_the_app_and_not_its_settings") else { return };
    let at = package("pair", "");
    let apps = crate::store::boxed::applications();
    std::fs::create_dir_all(&apps).unwrap();
    for (id, name) in [("org.example.Pair-settings", "Pair settings"), ("org.example.Pair", "Pair"), ("org.example.Pair-tool", "Pair tool")] {
        std::fs::write(apps.join(format!("{id}.desktop")), format!("[Desktop Entry]\nName={name}\nExec=trindle-boxed pair pair\n{}pair\n", crate::store::boxed::MARK)).unwrap();
        assert!(["Pair", "Pair settings"].contains(&crate::store::boxed::opening::face_at(&at, "pair").0.as_str()));
    }
    assert_eq!(crate::store::boxed::opening::face_at(&at, "pair").0, "Pair");
}

#[test]
fn a_plugins_box_has_no_way_out_for_links() {
    let Some(_) = in_own_session("a_plugins_box_has_no_way_out_for_links") else { return };
    let at = package("a-plugin", "network\n");
    let script = "! test -e /run/trindle-box-links && ! test -e /run/trindle-box-link && test -z \"$BROWSER\"";
    assert_eq!(crate::store::boxed::run::run_boxed(&at, "a-plugin", &["network".to_string()], &["sh", "-c", script].map(String::from)), 0);
}

#[derive(Default)]
struct Seen {
    told: Mutex<Vec<String>>,
    asked: Mutex<Vec<String>>,
    started: Mutex<Vec<(String, String)>>,
}

fn road(seen: &Arc<Seen>, network: bool, opener: Option<(&'static str, Option<&'static str>)>, yes: bool) -> Road {
    static N: AtomicUsize = AtomicUsize::new(0);
    let counted = test_tmp::var_tmp().join(format!("counted-{}", N.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_file(&counted);
    let (a, b, c) = (seen.clone(), seen.clone(), seen.clone());
    let who = Who { app_id: "chat".into(), at: "/boxes/chat".into(), name: "Chat".into(), icons: Vec::new(), network };
    Road::new(who, Desktop {
        opener: Box::new(move |link| opener.map(|(name, of_box)| Opener { name: name.into(), argv: vec![name.into(), link.text.clone()], folder: None, launcher: "/a.desktop".into(), of_box: of_box.map(PathBuf::from) })),
        ask: Box::new(move |who, opener| { a.asked.lock().unwrap().push(format!("{} wants {opener}", who.name)); yes }),
        start: Box::new(move |opener, pass| { b.started.lock().unwrap().push((opener.argv[1].clone(), pass.into())); opener.name != "Broken" }),
        tell: Box::new(move |key, _| c.told.lock().unwrap().push(key.into())),
        counted,
    })
}

const BROWSER: Option<(&str, Option<&str>)> = Some(("Browser", None));

#[test]
fn a_web_link_asks_only_where_the_internet_is_off_and_an_apps_always() {
    for (network, link, yes, asks, answer) in [
        (true, "https://example.com", false, 0, Answer::Opened), (true, "mailto:a@example.com", false, 0, Answer::Opened),
        (false, "https://example.com", false, 1, Answer::Failed), (false, "https://example.com", true, 1, Answer::Opened), (false, "mailto:a@example.com", false, 1, Answer::Failed),
        (false, "http://localhost:3000", false, 1, Answer::Failed),
        (true, "meet://join", false, 1, Answer::Failed), (true, "meet://join", true, 1, Answer::Opened)] {
        let seen = Arc::new(Seen::default());
        assert_eq!(road(&seen, network, BROWSER, yes).open(link, ""), answer, "{link}, internet {network}, yes {yes}");
        assert_eq!(seen.asked.lock().unwrap().as_slice(), vec!["Chat wants Browser"; asks].as_slice(), "{link}");
        assert_eq!(seen.started.lock().unwrap().len(), usize::from(answer == Answer::Opened), "{link}");
        assert!(seen.told.lock().unwrap().is_empty(), "a no is not told of");
    }
}

#[test]
fn only_a_link_to_its_own_box_goes_unasked() {
    let seen = Arc::new(Seen::default());
    assert_eq!(road(&seen, false, Some(("Chat", Some("/boxes/chat"))), false).open("chat://x", ""), Answer::Inside);
    assert!(seen.asked.lock().unwrap().is_empty() && seen.started.lock().unwrap().is_empty());
    assert_eq!(road(&seen, false, Some(("Chat", Some("/boxes/other"))), false).open("chat://x", ""), Answer::Failed);
    assert_eq!(road(&seen, false, Some(("Chat", None)), false).open("chat://x", ""), Answer::Failed);
    assert_eq!(seen.asked.lock().unwrap().len(), 2, "one of the same name is another");
}

#[test]
fn what_does_not_open_is_told_of_and_never_started() {
    for (opener, link, key) in [(None, "https://example.com", "web"), (None, "mailto:a@example.com", "mail"), (None, "meet://x", "meet"), (BROWSER, "file:///etc/passwd", "kind"),
                                (BROWSER, "--new-window", "kind"), (BROWSER, "https://example.com\n", "kind"), (Some(("Broken", None)), "https://example.com", "start-Broken")] {
        let seen = Arc::new(Seen::default());
        assert_eq!(road(&seen, true, opener, true).open(link, ""), Answer::Failed, "{link:?}");
        assert_eq!(*seen.told.lock().unwrap(), [key], "{link:?}");
        assert_eq!(seen.started.lock().unwrap().len(), usize::from(key == "start-Broken"));
    }
}

#[test]
fn a_link_is_refused_while_a_question_is_out() {
    let seen = Arc::new(Seen::default());
    let road = Arc::new(road(&seen, true, BROWSER, true));
    road.asking.store(true, Ordering::SeqCst);
    assert_eq!((road.open("https://example.com", ""), road.open("meet://x", "")), (Answer::Failed, Answer::Failed));
    assert!(seen.asked.lock().unwrap().is_empty() && seen.started.lock().unwrap().is_empty());
    road.asking.store(false, Ordering::SeqCst);
    assert_eq!(road.open("https://example.com", ""), Answer::Opened);
}

#[test]
fn a_loop_is_stopped_until_it_rests() {
    let at = test_tmp::var_tmp().join("counted-loop");
    let _ = std::fs::remove_file(&at);
    assert!((0..LINKS_MOST).all(|_| counts(&at, 100)));
    assert!((101..200).all(|t| !counts(&at, t)), "one that goes on is not let through again");
    assert!(!counts(&at, 199 + WITHIN_S - 1));
    assert!(counts(&at, 198 + 2 * WITHIN_S), "it rested");
    assert_eq!(std::fs::read_to_string(&at).unwrap().lines().count(), 1);
    std::fs::write(&at, "no number\n\u{0}\n99999\n").unwrap();
    assert!(counts(&at, 300), "what is no time of late counts for nothing");
    assert!(!counts(Path::new("/proc/none/x"), 200), "one that cannot be noted is refused");
    let seen = Arc::new(Seen::default());
    let road = road(&seen, true, BROWSER, true);
    let answers: Vec<Answer> = (0..LINKS_MOST + 2).map(|_| road.open("https://example.com", "")).collect();
    assert_eq!(answers.iter().filter(|a| **a == Answer::Opened).count(), LINKS_MOST);
    assert_eq!(*seen.told.lock().unwrap(), ["many", "many"], "told by one key, so once");
}

fn say(at: &Path, words: &[u8]) -> Option<u8> {
    let mut to = UnixStream::connect(at.join(SOCKET)).unwrap();
    to.write_all(words).unwrap();
    to.shutdown(std::net::Shutdown::Write).unwrap();
    let mut answer = [0u8];
    to.read_exact(&mut answer).ok().map(|()| answer[0])
}

#[test]
fn a_silent_program_holds_up_no_other() {
    let (seen, at) = (Arc::new(Seen::default()), runtime_folder("links-silent"));
    start_with(&at, road(&seen, true, BROWSER, true)).unwrap();
    let silent: Vec<UnixStream> = (0..AT_ONCE / 2).map(|_| UnixStream::connect(at.join(SOCKET)).unwrap()).collect();
    assert_eq!(say(&at, b"pass_1\nhttps://example.com/a"), Some(b'1'));
    assert_eq!(say(&at, b"a pass; with words\nhttps://example.com/b"), Some(b'1'));
    for nothing in [&b"https://example.com"[..], b"", b"\n", b"\n\xff\xfe", b"\n/etc/passwd"] {
        assert_eq!(say(&at, nothing), Some(b'0'), "{nothing:?}");
    }
    let long = [b"\nhttps://example.com/".to_vec(), vec![b'a'; link_rules::MOST]].concat();
    assert_eq!(say(&at, &long), Some(b'0'));
    assert_eq!(*seen.started.lock().unwrap(), [("https://example.com/a".to_string(), "pass_1".to_string()), ("https://example.com/b".into(), String::new())]);
    drop(silent);
    let _ = std::fs::remove_dir_all(at);
}

fn runtime_folder(name: &str) -> PathBuf {
    let at = pulse_guard::runtime_dir().join(name);
    std::fs::create_dir_all(&at).unwrap();
    at
}

#[test]
fn a_box_is_shown_its_own_way_out_alone() {
    use crate::store::boxed::{start::Host, walls::{walls, Gates}};
    let gates = |links: Option<&str>| Gates { links: links.map(String::from), starter: Some((Host { exe: "/usr/bin/trindle".into(), ..Host::default() }, 64)), ..Gates::default() };
    let args = walls(Path::new("/data/x"), &[], &gates(Some("/run/user/1/trindle-boxed/x-5/links")), &["app".to_string()]);
    let after = |option: &str, name: &str| args.windows(3).rfind(|w| w[0] == option && (w[1] == name || w[2] == name)).map(|w| w[1..].join(" "));
    assert_eq!(after("--ro-bind", "/run/trindle-box-links").as_deref(), Some("/run/user/1/trindle-boxed/x-5/links /run/trindle-box-links"));
    assert_eq!(args.iter().filter(|a| a.contains("/trindle-boxed/")).count(), if Path::new("/usr/bin/xdg-open").is_file() { 2 } else { 1 });
    assert!(after("--setenv", "PATH").unwrap().starts_with("PATH /run/trindle-box-links/bin:"));
    assert!(after("--setenv", "XDG_DATA_DIRS").unwrap().starts_with("XDG_DATA_DIRS /run/trindle-box-links:"));
    assert!(!walls(Path::new("/data/x"), &[], &gates(None), &["app".to_string()]).iter().any(|a| a.contains("trindle-box-link")));
}

#[test]
fn the_list_is_written_into_the_boxs_home_and_nowhere_else() {
    use crate::store::boxed::link_road::put_list;
    let home = test_tmp::var_tmp().join("list-home");
    let list = home.join(".config/trindle-mimeapps.list");
    std::fs::create_dir_all(&home).unwrap();
    let kinds = ["https".to_string()];
    put_list(&home, &kinds).unwrap();
    put_list(&home, &kinds).unwrap();
    assert_eq!(std::fs::read_to_string(&list).unwrap(), "[Default Applications]\nx-scheme-handler/https=trindle-open-link.desktop\n");
    let kept = home.join("kept");
    std::fs::write(&kept, "kept").unwrap();
    for by in [|a: &Path, b: &Path| std::os::unix::fs::symlink(a, b), |a: &Path, b: &Path| std::fs::hard_link(a, b)] {
        std::fs::remove_file(&list).unwrap();
        by(&kept, &list).unwrap();
        assert!(put_list(&home, &kinds).is_err());
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), "kept");
    }
    std::fs::remove_dir_all(home.join(".config")).unwrap();
    std::os::unix::fs::symlink(&home, home.join(".config")).unwrap();
    assert!(put_list(&home, &kinds).is_err());
    assert!(!home.join("trindle-mimeapps.list").exists());
    let _ = std::fs::remove_dir_all(home);
}
