//! Who is calling on the bus.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;

use crate::toolkit::bus::{Asked, Bus, Listen, Offer};
use crate::toolkit::event::Loop;

pub const PORTAL: &str = "org.freedesktop.portal.Desktop";
const BUS: &str = "org.freedesktop.DBus";
pub const DENIED: &str = "org.freedesktop.DBus.Error.AccessDenied";
const BUSY: &str = "org.freedesktop.DBus.Error.LimitsExceeded";
const WAIT: Duration = Duration::from_secs(5);
const MOST_WAITING: usize = 64;

fn refuse(asked: Asked) {
    asked.fail(DENIED, "Only the program this is for may call it");
}

pub fn only_from(sender: String, mut offer: Offer) -> Offer {
    let mut call = offer.call;
    offer.call = Box::new(move |asked| if !sender.is_empty() && asked.sender() == sender { call(asked) } else { refuse(asked) });
    offer
}

struct Followed {
    bus: Bus,
    lp: Loop,
    name: &'static str,
    now: Rc<RefCell<Option<String>>>,
    _heard: Option<Listen>,
}

#[derive(Clone)]
pub struct Owner(Rc<Followed>);

impl Owner {
    pub fn of(bus: &Bus, lp: &Loop, name: &'static str) -> Owner {
        let now: Rc<RefCell<Option<String>>> = Rc::default();
        let (up, down) = (now.clone(), now.clone());
        let heard = bus.watch(name, lp, move |o| *up.borrow_mut() = Some(o.to_string()), move || *down.borrow_mut() = None);
        Owner(Rc::new(Followed { bus: bus.clone(), lp: lp.clone(), name, now, _heard: heard.ok() }))
    }

    pub fn only(&self, mut offer: Offer) -> Offer {
        let (me, call) = (self.0.clone(), Rc::new(RefCell::new(offer.call)));
        let waiting: Rc<RefCell<VecDeque<Asked>>> = Rc::default();
        offer.call = Box::new(move |asked| {
            let sender = asked.sender();
            if me.now.borrow().as_ref() == Some(&sender) && !waiting.borrow().iter().any(|w| w.sender() == sender) {
                return run(&call, asked);
            }
            if waiting.borrow().len() >= MOST_WAITING {
                return asked.fail(BUSY, "Too many calls are waiting");
            }
            waiting.borrow_mut().push_back(asked);
            let (call, waiting) = (call.clone(), waiting.clone());
            me.bus.call(BUS, "/org/freedesktop/DBus", BUS).method("GetNameOwner", &(me.name,), false, Some(WAIT), &me.lp, move |r| {
                let owner = r.ok().and_then(|m| m.body().deserialize::<String>().ok());
                let Some(asked) = waiting.borrow_mut().pop_front() else { return };
                if owner.is_some_and(|o| o == asked.sender()) { run(&call, asked) } else { refuse(asked) }
            });
        });
        offer
    }
}

pub fn only_unboxed(bus: &Bus, lp: &Loop, mut offer: Offer) -> Offer {
    let (bus, lp, call) = (bus.clone(), lp.clone(), Rc::new(RefCell::new(offer.call)));
    let waiting = Rc::new(std::cell::Cell::new(0usize));
    offer.call = Box::new(move |asked| {
        if waiting.get() >= MOST_WAITING {
            return asked.fail(BUSY, "Too many calls are waiting");
        }
        waiting.set(waiting.get() + 1);
        let (call, waiting) = (call.clone(), waiting.clone());
        process_of(&bus, &lp, &asked.sender(), Some(WAIT), move |held| {
            waiting.set(waiting.get() - 1);
            if held.is_some_and(|h| matches!(h.who(), Who::Program(_))) { run(&call, asked) } else { refuse(asked) }
        });
    });
    offer
}

const GO_BETWEENS: [&str; 4] = ["xdg-dbus-proxy", "bwrap", "flatpak-portal", "snap-confine"];

#[derive(Debug, PartialEq)]
pub enum Who {
    Program(String),
    Boxed(Option<String>),
}

const CREDENTIALS: &str = "GetConnectionCredentials";

pub struct Held(std::os::fd::OwnedFd);

pub fn process_of(bus: &Bus, lp: &Loop, name: &str, wait: Option<Duration>, done: impl FnOnce(Option<Held>) + 'static) {
    bus.call(BUS, "/org/freedesktop/DBus", BUS).method(CREDENTIALS, &(name,), false, wait, lp, move |r| done(r.ok().and_then(|m| held_of(&m))));
}

pub fn process_of_now(bus: &zbus::blocking::Connection, name: &str) -> Option<Held> {
    held_of(&bus.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), CREDENTIALS, &(name,)).ok()?)
}

fn held_of(reply: &zbus::Message) -> Option<Held> {
    use zbus::zvariant::{Fd, OwnedValue};
    let mut said = reply.body().deserialize::<std::collections::HashMap<String, OwnedValue>>().ok()?;
    let fd = Fd::try_from(said.remove("ProcessFD")?).ok()?;
    std::os::fd::OwnedFd::try_from(fd).ok().map(Held)
}

impl Held {
    #[cfg(test)]
    pub fn of(fd: std::os::fd::OwnedFd) -> Held {
        Held(fd)
    }

    fn running(&self) -> bool {
        crate::common::run::send(&self.0, 0)
    }

    pub fn read<T>(&self, read: impl FnOnce(u32) -> Option<T>) -> Option<T> {
        use std::os::fd::AsRawFd;
        let info = std::fs::read_to_string(format!("/proc/self/fdinfo/{}", self.0.as_raw_fd())).ok()?;
        let pid = info.lines().find_map(|l| l.strip_prefix("Pid:")).and_then(|n| n.trim().parse::<i32>().ok()).filter(|n| *n > 0)?;
        let found = read(pid as u32);
        if self.running() { found } else { None }
    }

    pub fn pid(&self) -> Option<u32> {
        self.read(Some)
    }

    pub fn name(&self) -> Option<String> {
        self.read(|pid| std::fs::read_to_string(format!("/proc/{pid}/comm")).ok()).map(|c| c.trim().to_string()).filter(|c| !c.is_empty())
    }

    pub fn who(&self) -> Who {
        self.read(|pid| Some(who(pid))).unwrap_or(Who::Boxed(None))
    }

    pub fn end(&self) -> bool {
        self.pid().is_some_and(|pid| pid != std::process::id() && crate::common::run::may_signal(pid as i32))
            && crate::common::run::send(&self.0, libc::SIGTERM)
    }
}

fn who(pid: u32) -> Who {
    let cgroup = std::fs::read_to_string(format!("/proc/{pid}/cgroup")).unwrap_or_default();
    if let Some(name) = box_of_scope(&cgroup) {
        return Who::Boxed(Some(name));
    }
    match std::fs::read_to_string(format!("/proc/{pid}/comm")) {
        Ok(comm) if !comm.trim().is_empty() && !GO_BETWEENS.contains(&comm.trim()) => Who::Program(comm.trim().to_string()),
        _ => Who::Boxed(None),
    }
}

pub fn box_of_scope(cgroup: &str) -> Option<String> {
    if let Some(id) = crate::activity::procs::flatpak_id(cgroup) {
        return Some(id);
    }
    let last = cgroup.lines().last()?.rsplit('/').next()?.strip_suffix(".scope")?;
    if let Some(rest) = last.strip_prefix("app-trindle-") {
        let (id, n) = rest.rsplit_once('-')?;
        return (n.bytes().all(|b| b.is_ascii_digit()) && crate::store::boxed::docs::is_box(id)).then(|| id.to_string());
    }
    let mut parts = last.strip_prefix("snap.")?.split('.');
    let (snap, app) = (parts.next()?, parts.next()?.split('-').next()?);
    let fair = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    (fair(snap) && fair(app)).then(|| format!("{snap}_{app}"))
}

fn run(call: &RefCell<Box<dyn FnMut(Asked)>>, asked: Asked) {
    match call.try_borrow_mut() {
        Ok(mut call) => call(asked),
        Err(_) => asked.fail(BUSY, "Still answering the call before"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolkit::bus::testing::{own_daemon, until};
    use crate::toolkit::bus::Props;

    const NAME: &str = "org.example.Service";
    const IFACE: &str = "org.example.Private";
    type Said = Rc<RefCell<Vec<Result<u32, String>>>>;

    fn counted(n: Rc<RefCell<u32>>) -> Offer {
        Offer {
            name: IFACE.into(), xml: r#"<interface name="org.example.Private"><method name="Ask"><arg type="u" direction="out"/></method></interface>"#.into(),
            call: Box::new(move |a| { *n.borrow_mut() += 1; a.reply(&*n.borrow()); }), props: Box::new(Props::new), set: None,
        }
    }

    fn ask(lp: &Loop, from: &Bus, to: &Bus, said: &Said) {
        let s = said.clone();
        from.call(&to.unique_name(), "/p", IFACE).method("Ask", &(), false, None, lp,
            move |r| s.borrow_mut().push(r.map(|m| m.body().deserialize().unwrap()).map_err(|e| e.name)));
    }

    fn own(lp: &Loop, bus: &Bus) {
        let got = Rc::new(std::cell::Cell::new(false));
        let g = got.clone();
        bus.own(NAME, false, lp, move |ok| g.set(ok));
        assert!(until(lp, move || got.get()));
    }

    fn release(lp: &Loop, bus: &Bus) {
        let done = Rc::new(std::cell::Cell::new(false));
        let d = done.clone();
        bus.call("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus").method("ReleaseName", &(NAME,), false, None, lp,
            move |r| d.set(r.is_ok()));
        assert!(until(lp, move || done.get()), "the bus took the name back");
    }

    #[test]
    fn only_the_owner_of_the_name_is_answered_and_in_order_whoever_owns_it_now() {
        let d = own_daemon();
        let lp = Loop::new();
        let [me, first, second] = [0; 3].map(|_| Bus::at(&lp, &d.1).unwrap());
        let count = Rc::new(RefCell::new(0));
        let _served = me.serve("/p", Owner::of(&me, &lp, NAME).only(counted(count.clone()))).unwrap();
        let heard = |from: &Bus, times: usize| {
            let said = Said::default();
            (0..times).for_each(|_| ask(&lp, from, &me, &said));
            let s = said.clone();
            assert!(until(&lp, move || s.borrow().len() == times));
            let out = said.borrow().clone();
            out
        };
        assert_eq!(heard(&first, 1), [Err(DENIED.to_string())], "nobody owns it yet");
        own(&lp, &first);
        assert_eq!(heard(&first, 5), [Ok(1), Ok(2), Ok(3), Ok(4), Ok(5)]);
        assert_eq!(heard(&second, 2), [Err(DENIED.to_string()), Err(DENIED.to_string())]);
        release(&lp, &first);
        own(&lp, &second);
        assert_eq!(heard(&second, 1), [Ok(6)]);
        assert_eq!(heard(&first, 1), [Err(DENIED.to_string())], "it gave the name up");
        assert_eq!(*count.borrow(), 6);
    }

    #[test]
    fn a_box_is_known_by_its_scope_and_a_go_between_by_nothing() {
        let named = |s: &str| box_of_scope(&format!("0::/user.slice/user-1000.slice/user@1000.service/app.slice/{s}\n"));
        assert_eq!(named("app-flatpak-org.gimp.GIMP-41.scope").as_deref(), Some("org.gimp.GIMP"));
        assert_eq!(named("app-trindle-org.trindle.box.gimp_0a1b2c-77.scope").as_deref(), Some("org.trindle.box.gimp_0a1b2c"));
        assert_eq!(named("snap.firefox.firefox-0c1d.scope").as_deref(), Some("firefox_firefox"));
        for not in ["app-trindle-firefox-3.scope", "app-gnome-firefox-3.scope", "session-2.scope", "app-trindle-org.trindle.box.x-y.scope"] {
            assert_eq!(named(not), None, "{not}");
        }
        assert_eq!(who(u32::MAX), Who::Boxed(None), "a process that cannot be read is no one's");
        let mut ended = std::process::Command::new("true").spawn().unwrap();
        let held = Held::of(crate::common::run::hold(ended.id() as i32).unwrap());
        ended.wait().unwrap();
        assert_eq!((held.who(), held.pid(), held.name(), held.end()), (Who::Boxed(None), None, None, false),
                   "a process that has ended is no one's, whoever has its number now");
        let me = Held::of(crate::common::run::hold(std::process::id() as i32).unwrap());
        assert!(matches!(me.who(), Who::Program(_)) && me.pid() == Some(std::process::id()) && me.name().is_some());
        assert!(!me.end(), "never this program");
        assert!(matches!(who(std::process::id()), Who::Program(_)));
        let dir = crate::common::files::private_temp("go-between").unwrap();
        let proxy = dir.join(GO_BETWEENS[0]);
        std::fs::copy("/bin/cat", &proxy).unwrap();
        crate::common::test_tmp::ready(&proxy);
        let mut child = std::process::Command::new(&proxy).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).spawn().unwrap();
        let comm = || std::fs::read_to_string(format!("/proc/{}/comm", child.id())).unwrap().trim().to_string();
        crate::common::test_clock::until(5000, || comm() == GO_BETWEENS[0]);
        assert_eq!(comm(), GO_BETWEENS[0]);
        assert_eq!(who(child.id()), Who::Boxed(None));
        drop(child.stdin.take());
        child.wait().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn asked_elsewhere(src: &std::path::Path) -> Vec<String> {
        let (number, credentials) = (concat!("GetConnection", "UnixProcessID"), concat!("GetConnection", "Credentials"));
        let mut files = Vec::new();
        crate::common::words_tests::rust_files(src, &mut files);
        files.iter().flat_map(|f| {
            let text = std::fs::read_to_string(f).unwrap_or_default();
            let here = f.ends_with("common/caller.rs");
            let asked = (text.matches(number).count() + text.matches(credentials).count()).saturating_sub(usize::from(here));
            (asked > 0).then(|| format!("{}: {asked}", f.display()))
        }).collect()
    }

    #[test]
    fn only_process_of_asks_the_bus_who_is_behind_a_connection() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let found = asked_elsewhere(&src);
        assert!(found.is_empty(), "ask through common::caller::process_of, which holds the process itself:\n{}", found.join("\n"));
    }

    #[test]
    fn the_process_behind_a_connection_is_the_one_the_bus_holds() {
        let d = own_daemon();
        let lp = Loop::new();
        let [me, other] = [0; 2].map(|_| Bus::at(&lp, &d.1).unwrap());
        for (name, want) in [(other.unique_name(), Some(std::process::id())), (":1.999".to_string(), None)] {
            let got: Rc<RefCell<Option<Option<u32>>>> = Rc::default();
            let g = got.clone();
            process_of(&me, &lp, &name, Some(WAIT), move |h| *g.borrow_mut() = Some(h.and_then(|h| h.pid())));
            let s = got.clone();
            assert!(until(&lp, move || s.borrow().is_some()));
            assert_eq!(got.borrow().unwrap(), want, "{name}");
        }
        let now = zbus::blocking::connection::Builder::address(d.1.as_str()).unwrap().build().unwrap();
        assert_eq!(process_of_now(&now, &other.unique_name()).and_then(|h| h.pid()), Some(std::process::id()));
    }

    fn asked_by_another_program(address: &str, to: &str) -> bool {
        std::process::Command::new("dbus-send").args([&format!("--bus={address}"), "--print-reply", &format!("--dest={to}"), "/p", &format!("{IFACE}.Ask")])
            .output().is_ok_and(|o| o.status.success())
    }

    fn meanwhile(lp: &Loop, ask: impl FnOnce() -> bool + Send + 'static) -> bool {
        let said = std::sync::Arc::new(std::sync::OnceLock::new());
        let s = said.clone();
        std::thread::spawn(move || s.set(ask()));
        let s = said.clone();
        assert!(until(lp, move || s.get().is_some()), "the other program never finished");
        said.get().copied().unwrap_or_default()
    }

    #[test]
    fn any_program_outside_every_box_is_answered_and_no_closer_look_is_taken() {
        crate::common::needs::programs(&["dbus-send"]);
        let d = own_daemon();
        let lp = Loop::new();
        let [me, mine] = [0; 2].map(|_| Bus::at(&lp, &d.1).unwrap());
        let count = Rc::new(RefCell::new(0));
        let _served = me.serve("/p", only_unboxed(&me, &lp, counted(count.clone()))).unwrap();
        let said = Said::default();
        ask(&lp, &mine, &me, &said);
        let s = said.clone();
        assert!(until(&lp, move || !s.borrow().is_empty()));
        assert_eq!(said.borrow()[0], Ok(1));
        let (address, to) = (d.1.clone(), me.unique_name());
        assert!(meanwhile(&lp, move || asked_by_another_program(&address, &to)), "another program outside every box was refused");
        assert_eq!(*count.borrow(), 2);
    }

    const SECOND: &str = "TRINDLE_TEST_SECOND_START";
    const SECOND_TEST: &str = "common::caller::tests::a_second_start_hands_no_words_over_the_bus";

    const HANDING_ON: &[(&str, &str, &str, &str, &str, &str)] = &[
        ("trindle-settings", "--page about", "org.trindle.Settings", "/org/trindle/Settings", "org.trindle.Settings", "Open"),
        ("trindle-apps", "--page updates", "org.trindle.Store", "/org/trindle/Store", "org.trindle.Store", "Open"),
        ("trindle-ring", "--restyle", crate::ring::BUS_NAME, crate::ring::BUS_PATH, crate::ring::BUS_NAME, "Run"),
        ("trindle-screenshot", "", "org.trindle.Screenshot", "/org/trindle/Screenshot", "org.trindle.Screenshot", "Show"),
        ("trindle-activity", "", "org.trindle.Activity", "/org/trindle/Activity", "org.trindle.Activity", "Show"),
        ("trindle-drives", "", "org.trindle.Drives", "/org/trindle/Drives", "org.trindle.Drives", "Show"),
        ("trindle-text", "", "org.trindle.Text", "/org/trindle/Text", "org.trindle.Text", "Open"),
        ("trindle-report", "", "org.trindle.report", "/org/trindle/report", "org.trindle.report", "Show"),
        ("trindle-eye-dropper", "", "org.trindle.EyeDropperList", "/org/trindle/EyeDropperList", "org.trindle.EyeDropperList", "Show"),
    ];
    const MARKED: [&str; 3] = ["trindle-settings", "trindle-apps", "trindle-ring"];

    fn started_apart(program: &std::path::Path, part: &str, words: &str, address: &str, home: &std::path::Path) -> std::process::Child {
        started_by(program, part, words, address, home, false)
    }

    fn started_by(program: &std::path::Path, part: &str, words: &str, address: &str, home: &std::path::Path, desktops: bool) -> std::process::Child {
        let mut cmd = std::process::Command::new(program);
        if desktops {
            cmd.env(crate::common::handed::STARTED, "1");
        } else {
            cmd.env_remove(crate::common::handed::STARTED);
        }
        cmd
            .args(["--exact", SECOND_TEST, "--nocapture", "--test-threads=1"])
            .env(SECOND, format!("{part} {words}"))
            .env("DBUS_SESSION_BUS_ADDRESS", address)
            .env("HOME", home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env("XDG_STATE_HOME", home.join(".local/state"))
            .env("XDG_DATA_HOME", home.join(".local/share"))
            .env("XDG_RUNTIME_DIR", home)
            .env_remove("WAYLAND_DISPLAY").env_remove("WAYLAND_SOCKET").env_remove("DISPLAY")
            .env_remove(crate::common::ring_pulse::KEEPER)
            .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null())
            .spawn().unwrap()
    }

    fn ended(lp: &Loop, child: std::process::Child) -> String {
        let said = std::sync::Arc::new(std::sync::OnceLock::new());
        let s = said.clone();
        std::thread::spawn(move || s.set(child.wait_with_output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()));
        for _ in 0..12 {
            let s = said.clone();
            if until(lp, move || s.get().is_some()) {
                break;
            }
        }
        said.get().cloned().expect("the second start never ended")
    }

    #[test]
    fn a_second_start_hands_no_words_over_the_bus() {
        if let Ok(asked) = std::env::var(SECOND) {
            let words: Vec<String> = asked.split_whitespace().map(String::from).collect();
            let _ = crate::run_as(&words[0], words.clone());
            // SAFETY: prctl with PR_GET_DUMPABLE only reads a flag.
            println!("dumpable {}", unsafe { libc::prctl(libc::PR_GET_DUMPABLE, 0, 0, 0, 0) });
            return;
        }
        let d = own_daemon();
        let home = std::env::temp_dir().join(format!("second-start-{}", std::process::id()));
        std::fs::create_dir_all(&home).unwrap();
        let ours = std::env::current_exe().unwrap();
        for &(part, words, name, path, iface, method) in HANDING_ON {
            let lp = Loop::new();
            let running = Bus::at(&lp, &d.1).unwrap();
            let got = Rc::new(std::cell::Cell::new(false));
            let g = got.clone();
            running.own(name, false, &lp, move |ok| g.set(ok));
            assert!(until(&lp, move || got.get()));
            let heard: Rc<RefCell<Vec<Vec<String>>>> = Rc::default();
            let h = heard.clone();
            let offer = Offer {
                name: iface.into(),
                xml: format!(r#"<interface name="{iface}"><method name="{method}"><arg type="as" direction="in"/></method></interface>"#),
                call: Box::new(move |a: Asked| {
                    if a.member() == method {
                        h.borrow_mut().push(a.message().body().deserialize::<(Vec<String>,)>().map(|w| w.0).unwrap_or_default());
                    }
                    a.reply(&());
                }),
                props: Box::new(Props::new), set: None,
            };
            let _served = running.serve(path, offer).unwrap();
            let _raised = crate::toolkit::once::serve(&running, path, |_| {}).unwrap();
            let said = ended(&lp, started_apart(&ours, part, words, &d.1, &home));
            assert!(heard.borrow().is_empty(), "{part}: a second start handed its words on over the bus: {:?}\n{said}", heard.borrow());
            assert!(said.contains("dumpable 1"), "{part}: a start that only handed its words on was marked\n{said}");
        }
        let lp = Loop::new();
        for (part, words, ..) in HANDING_ON.iter().filter(|p| MARKED.contains(&p.0)) {
            let said = ended(&lp, started_apart(&ours, part, words, &d.1, &home));
            assert!(said.contains("dumpable 0"), "{part}: the start that is the one running was not marked\n{said}");
        }
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_part_not_started_by_the_desktop_asks_the_ring_to_start_it_anew() {
        let d = own_daemon();
        let home = std::env::temp_dir().join(format!("anew-{}", std::process::id()));
        std::fs::create_dir_all(&home).unwrap();
        let ours = std::env::current_exe().unwrap();
        let lp = Loop::new();
        let ring = Bus::at(&lp, &d.1).unwrap();
        let got = Rc::new(std::cell::Cell::new(false));
        let g = got.clone();
        ring.own(crate::ring::BUS_NAME, false, &lp, move |ok| g.set(ok));
        assert!(until(&lp, move || got.get()));
        let heard: Rc<RefCell<Vec<(Vec<String>, String)>>> = Rc::default();
        let h = heard.clone();
        let offer = Offer {
            name: crate::ring::BUS_NAME.into(),
            xml: crate::ring::XML.into(),
            call: Box::new(move |a: Asked| {
                let asked = a.message().body().deserialize::<(Vec<String>, String)>().ok();
                match asked.filter(|(argv, _)| a.member() == "Start" && crate::common::handed::startable(argv)) {
                    Some(asked) => {
                        h.borrow_mut().push(asked);
                        a.reply(&());
                    }
                    None => a.fail(DENIED, "no"),
                }
            }),
            props: Box::new(Props::new), set: None,
        };
        let _served = ring.serve(crate::ring::BUS_PATH, only_unboxed(&ring, &lp, offer)).unwrap();
        let parts = [("trindle-settings", "--panel keyboard"), ("trindle-apps", "--page updates"), ("trindle-plugin", "ask org.example.typer again"),
                     ("trindle-plugin", "restart org.example.flow"), ("trindle-ring", "--restyle"), ("trindle-screenshot", ""),
                     ("trindle-activity", ""), ("trindle-drives", ""), ("trindle-text", ""), ("trindle-report", ""), ("trindle-eye-dropper", "--take"),
                     ("trindle-plugin", "run org.example.app ring")];
        for (part, words) in parts {
            let want: Vec<String> = std::iter::once(part).chain(words.split_whitespace()).map(String::from).collect();
            let said = ended(&lp, started_by(&ours, part, words, &d.1, &home, false));
            assert_eq!(heard.borrow_mut().drain(..).collect::<Vec<_>>(), [(want, String::new())], "{part} was not started anew by the desktop\n{said}");
            ended(&lp, started_by(&ours, part, words, &d.1, &home, true));
            assert!(heard.borrow().is_empty(), "{part}: one the desktop started asked to be started again");
        }
        let _ = std::fs::remove_dir_all(&home);
    }

    const OPEN_TO_ALL: [(&str, &str); 2] = [
        ("ring/notify.rs", "notifications, which every program may send; a boxed sender is known by its box"),
        ("ring/sni/mod.rs", "the tray's watcher, where every program registers its icon"),
    ];

    fn served_to_all(src: &std::path::Path) -> Vec<String> {
        let mut files = Vec::new();
        crate::common::words_tests::rust_files(src, &mut files);
        let checked = ["only_unboxed(", "only_from(", ".only("];
        let tests = |f: &std::path::Path| f.to_string_lossy().contains("/tests/") || f.to_string_lossy().ends_with("tests.rs");
        let mut found: Vec<String> = files.iter().filter(|f| !f.ends_with("common/caller.rs") && !tests(f)).filter_map(|f| {
            let text = std::fs::read_to_string(f).ok()?;
            let code = crate::common::no_writing_in_place::code(&text);
            let open = code.iter().enumerate().any(|(i, l)| {
                let serves = l.contains(".serve(") && (l.contains("Offer {") || l.contains("offer") || l.contains("_offer()"));
                serves && !code[i.saturating_sub(2)..=i].iter().any(|near| checked.iter().any(|c| near.contains(c)))
            });
            open.then(|| f.strip_prefix(src).unwrap_or(f).display().to_string())
        }).collect();
        found.sort();
        found
    }

    #[test]
    fn every_service_on_the_bus_answers_only_those_it_is_for() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut open: Vec<&str> = OPEN_TO_ALL.iter().map(|(f, _)| *f).collect();
        open.sort();
        assert_eq!(served_to_all(&src), open, "a service on the bus answers any program: wrap it in only_unboxed, only_from or Owner::only");
    }

    #[test]
    fn what_one_connection_asked_for_is_answered_for_it_alone() {
        let d = own_daemon();
        let lp = Loop::new();
        let [me, mine, other] = [0; 3].map(|_| Bus::at(&lp, &d.1).unwrap());
        let _served = me.serve("/p", only_from(mine.unique_name(), counted(Rc::default()))).unwrap();
        for (from, want) in [(&other, Err(DENIED.to_string())), (&mine, Ok(1))] {
            let said = Said::default();
            ask(&lp, from, &me, &said);
            let s = said.clone();
            assert!(until(&lp, move || !s.borrow().is_empty()));
            assert_eq!(said.borrow()[0], want);
        }
    }
}
