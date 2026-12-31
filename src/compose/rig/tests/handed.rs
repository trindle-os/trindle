//! Trindle's own part is known by the connection the desktop made and handed it, never by a look at the process.

#[cfg(test)]
use crate::rig::program::named::trindle_own_press_v1::{self, TrindleOwnPressV1};
use crate::rig::*;
use std::os::unix::net::{UnixListener, UnixStream};
use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::wl_registry;
use wayland_client::{Connection, Dispatch, QueueHandle};

const SOCKET: &str = "TRINDLE_TEST_HANDED_SOCKET";
const MARK: &str = "TRINDLE_TEST_HANDED_MARK";
const CHILD: &str = "rig::tests::handed::as_the_child_switches_the_clicking_helper_off";

#[derive(Default)]
struct Told(Option<bool>);

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Told {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<TrindleOwnPressV1, ()> for Told {
    fn event(told: &mut Self, _: &TrindleOwnPressV1, event: trindle_own_press_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let trindle_own_press_v1::Event::ClickingHelper { on } = event {
            told.0 = Some(on != 0);
        }
    }
}

fn close_to_others() {
    // SAFETY: prctl with PR_SET_DUMPABLE only changes a flag of this process.
    assert_eq!(unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) }, 0);
}

#[test]
fn as_the_child_switches_the_clicking_helper_off() {
    let (Some(socket), Ok(mark)) = (std::env::var_os(SOCKET), std::env::var(MARK)) else { return };
    if mark == "before" {
        close_to_others();
    }
    let conn = Connection::from_socket(UnixStream::connect(socket).unwrap()).unwrap();
    let (globals, mut queue) = registry_queue_init::<Told>(&conn).unwrap();
    if mark == "after" {
        close_to_others();
    }
    let own: TrindleOwnPressV1 = globals.bind(&queue.handle(), 4..=4, ()).unwrap();
    let mut told = Told::default();
    queue.roundtrip(&mut told).unwrap();
    own.switch_clicking_helper(0, 0);
    told.0 = None;
    queue.roundtrip(&mut told).unwrap();
    // SAFETY: PR_GET_DUMPABLE only reads a flag of this process.
    let dumpable = unsafe { libc::prctl(libc::PR_GET_DUMPABLE, 0, 0, 0, 0) };
    println!("helper {} dumpable {dumpable}", told.0.map_or("unsaid", |on| if on { "on" } else { "off" }));
}

fn child_asks(rig: &mut Rig, dir: &std::path::Path, mark: &str, known: ClientState) -> String {
    let socket = dir.join(format!("handed-{mark}-{}", known.handed));
    let listener = UnixListener::bind(&socket).unwrap();
    crate::hands_kept::set_clicker(true);
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", CHILD, "--nocapture", "--test-threads=1"])
        .env(SOCKET, &socket).env(MARK, mark)
        .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped())
        .spawn().unwrap();
    let (stream, _) = listener.accept().unwrap();
    rig.state.display_handle.insert_client(stream, std::sync::Arc::new(known)).unwrap();
    let mut child = child;
    for _ in 0..5000 {
        rig.pump();
        if child.try_wait().unwrap().is_some() {
            break;
        }
    }
    let out = child.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout).lines().find_map(|l| l.find("helper ").map(|at| l[at..].to_string()));
    said.unwrap_or_else(|| format!("no answer: {} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

#[test]
fn trindles_own_part_is_known_by_the_connection_the_desktop_handed_it_and_not_by_its_process() {
    alone("rig::tests::handed::trindles_own_part_is_known_by_the_connection_the_desktop_handed_it_and_not_by_its_process", |dir| {
        let mut rig = Rig::new(dir);
        let handed = || ClientState { handed: true, ..ClientState::default() };
        assert_eq!(child_asks(&mut rig, dir, "after", handed()), "helper off dumpable 0", "Trindle's own part, closed after connecting, was refused");
        assert_eq!(child_asks(&mut rig, dir, "never", handed()), "helper off dumpable 1");
        assert_eq!(child_asks(&mut rig, dir, "before", ClientState::default()), "helper on dumpable 0", "a program closed before connecting was taken as Trindle's own");
        let program = dir.join("trindle");
        std::fs::remove_file(&program).unwrap();
        std::os::unix::fs::symlink(std::env::current_exe().unwrap(), &program).unwrap();
        assert_eq!(child_asks(&mut rig, dir, "never", ClientState::default()), "helper on dumpable 1", "Trindle's program file on a connection of its own was taken as Trindle's own");
    });
}

#[test]
fn the_compositor_hands_a_connection_only_to_trindles_own_part() {
    alone("rig::tests::handed::the_compositor_hands_a_connection_only_to_trindles_own_part", |dir| {
        let mut rig = Rig::new(dir);
        std::os::unix::fs::symlink(dir.join("trindle"), dir.join("bin/trindle-plugin")).unwrap();
        let named = |cmd: &std::process::Command, name: &str| cmd.get_envs().any(|(n, v)| n == name && v.is_some());
        let (cmd, ends) = rig.state.command_for("trindle-plugin run org.example.typer shortcut", true);
        assert_eq!(cmd.get_program(), dir.join("bin/trindle-plugin").as_os_str(), "started through the shell");
        assert_eq!(ends.len(), 1);
        assert!(named(&cmd, crate::desktop_word::HANDED) && !named(&cmd, "WAYLAND_SOCKET"));
        rig.pump();
        for command in ["trindle-settings --page about", "trindle-plugin run x shortcut; touch /tmp/x", "/tmp/trindle-plugin run x", "sh -c trindle-plugin"] {
            let (cmd, ends) = rig.state.command_for(command, true);
            assert!(ends.is_empty() && cmd.get_program() == "/bin/sh" && !named(&cmd, crate::desktop_word::HANDED), "{command}: handed a connection");
        }
    });
}

#[test]
fn the_ring_is_told_its_commands_and_a_plugins_turn_only_for_the_persons_own_key() {
    alone("rig::tests::handed::the_ring_is_told_its_commands_and_a_plugins_turn_only_for_the_persons_own_key", |dir| {
        use crate::config::{Action, Keybind, Mods};
        use crate::desktop_word::Word;
        let mut rig = Rig::new(dir);
        rig.bind_the_ring();
        for (key, command) in [(smithay::input::keyboard::Keysym::F7, "trindle-ring --listen"), (smithay::input::keyboard::Keysym::F8, "trindle-plugin run org.example.typer shortcut type")] {
            rig.state.config.keybinds.push(Keybind { mods: Mods::default(), key, on_release: false, action: Action::Execute(command.into()) });
        }
        let _ring = rig.kept_ring();
        rig.told_words();
        let told = |rig: &mut Rig| {
            let before = rig.words.len();
            rig.told_words()[before..].to_vec()
        };
        rig.made_up_key(KEY_F7);
        assert_eq!(told(&mut rig), [Word::Ring { words: vec!["--listen".into()], own: false }], "a made-up key was told as the person's");
        rig.key_by_hand(KEY_F7);
        assert_eq!(told(&mut rig), [Word::Ring { words: vec!["--listen".into()], own: true }]);
        rig.made_up_key(KEY_F8);
        assert_eq!(told(&mut rig), [], "a made-up key began a plugin's typing turn");
        rig.key_by_hand(KEY_F8);
        assert_eq!(told(&mut rig), [Word::Turn("org.example.typer".into())], "the person's own key began no turn");
    });
}

const LAUNCHER_SOCKET: &str = "TRINDLE_TEST_LAUNCHER_SOCKET";
const BOX_SOCKET: &str = "TRINDLE_TEST_BOX_SOCKET";
const LAUNCHER: &str = "rig::tests::handed::as_the_child_names_a_plugins_box";
const PLUGIN: &str = "org.trindle.test-steer";
const BOX_ENGINE: &str = "TRINDLE_TEST_BOX_ENGINE";

#[test]
fn as_the_child_names_a_plugins_box() {
    let (Some(socket), Some(at)) = (std::env::var_os(LAUNCHER_SOCKET), std::env::var_os(BOX_SOCKET)) else { return };
    let conn = Connection::from_socket(UnixStream::connect(socket).unwrap()).unwrap();
    let (close, kept) = std::os::unix::net::UnixStream::pair().unwrap();
    let engine = std::env::var(BOX_ENGINE).unwrap_or_else(|_| crate::sandbox::CONTROL_CAPTURE.into());
    let named = trindle_shared::box_name::listen_on(&conn, std::path::Path::new(&at), PLUGIN, &engine, std::os::fd::AsFd::as_fd(&close));
    println!("box {}", if named.is_ok() { "made" } else { "refused" });
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
    drop(kept);
}

#[derive(Default)]
struct Offered(Vec<String>);

impl Dispatch<wl_registry::WlRegistry, ()> for Offered {
    fn event(offered: &mut Self, _: &wl_registry::WlRegistry, event: wl_registry::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wl_registry::Event::Global { interface, .. } = event {
            offered.0.push(interface);
        }
    }
}

fn box_offers(rig: &mut Rig, dir: &std::path::Path, known: ClientState) -> Vec<String> {
    box_offers_by(rig, dir, known, None)
}

fn box_offers_by(rig: &mut Rig, dir: &std::path::Path, known: ClientState, starter: Option<usize>) -> Vec<String> {
    box_named_offers(rig, dir, known, starter, crate::sandbox::CONTROL_CAPTURE)
}

fn box_named_offers(rig: &mut Rig, dir: &std::path::Path, known: ClientState, starter: Option<usize>, engine: &str) -> Vec<String> {
    box_holding_offers(rig, dir, known, starter, engine, Some((true, true)))
}

fn box_holding_offers(rig: &mut Rig, dir: &std::path::Path, known: ClientState, starter: Option<usize>, engine: &str, held: Option<(bool, bool)>) -> Vec<String> {
    use std::io::{BufRead, Write};
    static MADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let tag = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let socket = dir.join(format!("launcher-{tag}"));
    let at = dir.join(format!("box-{tag}"));
    let listener = UnixListener::bind(&socket).unwrap();
    if let Some(held) = held {
        crate::hands_kept::set_steering(PLUGIN, Some(held.0), Some(held.1));
    }
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", LAUNCHER, "--nocapture", "--test-threads=1"])
        .env(LAUNCHER_SOCKET, &socket).env(BOX_SOCKET, &at).env(BOX_ENGINE, engine)
        .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null())
        .spawn().unwrap();
    let (stream, _) = listener.accept().unwrap();
    if let Some(starter) = starter {
        rig.programs[starter].program.named.as_ref().expect("the own press global").hand_out(std::os::fd::AsFd::as_fd(&stream));
        let _ = rig.programs[starter].conn.flush();
        drop(stream);
        rig.pump();
    } else if known.handed {
        let asker = match (known.unasked, known.forward) {
            (true, _) => crate::state::Asker::Program,
            (false, true) => crate::state::Asker::ProgramAtPress,
            (false, false) => crate::state::Asker::Person,
        };
        rig.state.take_handed(stream, asker, None);
    } else {
        rig.state.display_handle.insert_client(stream, std::sync::Arc::new(known)).unwrap();
    }
    let (said, heard) = std::sync::mpsc::channel();
    let out = child.stdout.take().unwrap();
    std::thread::spawn(move || {
        for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
            let _ = said.send(line);
        }
    });
    let mut made = None;
    for _ in 0..5000 {
        rig.pump();
        if let Some(line) = heard.try_iter().find(|l| l.contains("box ")) {
            made = Some(line);
            break;
        }
    }
    assert!(made.as_deref().is_some_and(|l| l.contains("box made")), "the launcher made no box: {made:?}");
    let conn = Connection::from_socket(UnixStream::connect(&at).unwrap()).unwrap();
    let mut queue = conn.new_event_queue();
    conn.display().get_registry(&queue.handle(), ());
    let mut offered = Offered::default();
    for _ in 0..50 {
        let _ = conn.flush();
        rig.pump();
        if let Some(guard) = conn.prepare_read() {
            let _ = guard.read();
        }
        queue.dispatch_pending(&mut offered).unwrap();
    }
    let _ = child.stdin.take().unwrap().write_all(b"end\n");
    let _ = child.wait();
    offered.0
}

#[test]
fn a_plugins_box_steers_only_when_made_on_the_connection_the_desktop_handed() {
    alone("rig::tests::handed::a_plugins_box_steers_only_when_made_on_the_connection_the_desktop_handed", |dir| {
        let mut rig = Rig::new(dir);
        let steering = ["zwlr_virtual_pointer_manager_v1", "zwp_virtual_keyboard_manager_v1", "trindle_input_capture_manager_v1"];
        let handed = box_offers(&mut rig, dir, ClientState { handed: true, ..ClientState::default() });
        assert!(handed.iter().any(|g| g == "xdg_wm_base"), "the box was offered nothing: {handed:?}");
        for g in steering {
            assert!(handed.iter().any(|h| h == g), "the box Trindle's launcher made was not offered {g}: {handed:?}");
        }
        let ring = rig.join(ClientState { ours: true, ..ClientState::default() });
        let by_ring = box_offers_by(&mut rig, dir, ClientState::default(), Some(ring));
        for g in steering {
            assert!(by_ring.iter().any(|h| h == g), "the box of a plugin the ring started was not offered {g}: {by_ring:?}");
        }
        let own = box_offers(&mut rig, dir, ClientState::default());
        assert!(own.iter().any(|g| g == "xdg_wm_base"), "the box was offered nothing: {own:?}");
        for g in steering {
            assert!(!own.iter().any(|h| h == g), "a box made on the launcher's own connection was offered {g}");
        }
    });
}

#[test]
fn a_plugin_run_steers_only_when_a_press_on_trindles_own_started_it() {
    alone("rig::tests::handed::a_plugin_run_steers_only_when_a_press_on_trindles_own_started_it", |dir| {
        let mut rig = Rig::new(dir);
        let steering = ["zwlr_virtual_pointer_manager_v1", "zwp_virtual_keyboard_manager_v1", "trindle_input_capture_manager_v1"];
        for (asked, known) in [("no press", ClientState { handed: true, unasked: true, ..ClientState::default() }),
                               ("another program's press", ClientState { handed: true, forward: true, ..ClientState::default() })] {
            let offered = box_offers(&mut rig, dir, known);
            assert!(offered.iter().any(|g| g == "xdg_wm_base"), "the box was offered nothing: {offered:?}");
            for g in steering {
                assert!(!offered.iter().any(|h| h == g), "the box of a run at {asked} was offered {g}");
            }
        }
        assert!(!rig.state.capture.granted(PLUGIN), "a run nobody pressed for was given a leave to take");
        let ring = rig.join(ClientState { ours: true, ..ClientState::default() });
        let by_ring = box_offers_by(&mut rig, dir, ClientState::default(), Some(ring));
        for g in steering {
            assert!(by_ring.iter().any(|h| h == g), "the box of a plugin the ring started was not offered {g}: {by_ring:?}");
        }
        assert!(!rig.state.capture.granted(PLUGIN), "a run the person pressed nothing for was given a leave to take");
        rig.window_called(ring, "org.trindle.Ring");
        rig.onto_the_window_in_front();
        box_offers_by(&mut rig, dir, ClientState::default(), Some(ring));
        assert!(rig.state.capture.granted(PLUGIN), "a run the person's press on the ring started was given no leave to take");
        for known in [ClientState { handed: true, unasked: true, ..ClientState::default() }, ClientState { handed: true, forward: true, ..ClientState::default() }] {
            let part = rig.join(known);
            let offered = box_offers_by(&mut rig, dir, ClientState::default(), Some(part));
            for g in steering {
                assert!(!offered.iter().any(|h| h == g), "the box of a run a part started at another program's asking was offered {g}");
            }
        }
    });
}

#[test]
fn a_background_part_keeps_control_and_capture_and_takes_only_after_a_press_on_trindles_own() {
    alone("rig::tests::handed::a_background_part_keeps_control_and_capture_and_takes_only_after_a_press_on_trindles_own", |dir| {
        let mut rig = Rig::new(dir);
        let steering = ["zwlr_virtual_pointer_manager_v1", "zwp_virtual_keyboard_manager_v1", "trindle_input_capture_manager_v1"];
        for (how, known) in [("at login", ClientState { handed: true, ..ClientState::default() }),
                             ("for a restart with no press", ClientState { handed: true, unasked: true, ..ClientState::default() }),
                             ("for a restart at another program's press", ClientState { handed: true, forward: true, ..ClientState::default() })] {
            let offered = box_named_offers(&mut rig, dir, known, None, crate::sandbox::CONTROL_CAPTURE_KEPT);
            for g in steering {
                assert!(offered.iter().any(|h| h == g), "the background part's box made {how} was not offered {g}: {offered:?}");
            }
            assert!(!rig.state.capture.granted(PLUGIN), "the background part's box made {how} was given a leave to take");
        }
        let run = box_offers(&mut rig, dir, ClientState { handed: true, unasked: true, ..ClientState::default() });
        assert!(!run.iter().any(|h| steering.contains(&h.as_str())), "a run at another program's asking steers: {run:?}");
        let ring = rig.join(ClientState { ours: true, ..ClientState::default() });
        rig.window_called(ring, "org.trindle.Ring");
        rig.onto_the_window_in_front();
        box_offers_by(&mut rig, dir, ClientState::default(), Some(ring));
        assert!(rig.state.capture.granted(PLUGIN), "the person's press on the ring gave the plugin no leave to take");
    });
}

fn pressed_at(at: std::time::Instant) -> ClientState {
    ClientState { handed: true, pressed: Some(crate::state::Pressed::at(at)), ..ClientState::default() }
}

fn leave_for_box(rig: &mut Rig, on: usize, id: &str) -> bool {
    let context = smithay::wayland::security_context::SecurityContext {
        sandbox_engine: Some(crate::sandbox::CAPTURE.into()), app_id: Some(id.into()), instance_id: None, creator_client_id: rig.programs[on].id.clone(),
    };
    rig.state.grant_if_pressed(&context);
    rig.state.capture.granted(id)
}

#[test]
fn a_leave_to_take_follows_one_press_once() {
    alone("rig::tests::handed::a_leave_to_take_follows_one_press_once", |dir| {
        let mut rig = Rig::new(dir);
        let press = crate::instant::now();
        let first = rig.join(pressed_at(press));
        assert!(leave_for_box(&mut rig, first, "org.example.One"), "the box the person's press started had no leave");
        assert!(!leave_for_box(&mut rig, first, "org.example.Again"), "a box made again on the same connection was given a leave");
        let same_press = rig.join(pressed_at(press));
        assert!(!leave_for_box(&mut rig, same_press, "org.example.Two"), "a second connection for one press gave a second leave");
        let late = rig.join(pressed_at(crate::instant::now()));
        crate::instant::pass(crate::capture::GRANT_LIFE + std::time::Duration::from_secs(1));
        assert!(!leave_for_box(&mut rig, late, "org.example.Late"), "a box made after the leave's life was given one");
        let next = rig.join(pressed_at(crate::instant::now()));
        assert!(leave_for_box(&mut rig, next, "org.example.Next"), "the person's next press gave no leave");
    });
}

#[test]
fn as_the_tool_switches_the_clicking_helper_off() {
    let Some(fd) = std::env::var(crate::desktop_word::HANDED).ok().and_then(|n| n.parse::<i32>().ok()) else { return };
    // SAFETY: the number was handed to this process for it to own.
    let stream = unsafe { <UnixStream as std::os::fd::FromRawFd>::from_raw_fd(fd) };
    let conn = Connection::from_socket(stream).unwrap();
    let (globals, mut queue) = registry_queue_init::<Told>(&conn).unwrap();
    let own: TrindleOwnPressV1 = globals.bind(&queue.handle(), 4..=4, ()).unwrap();
    let mut told = Told::default();
    queue.roundtrip(&mut told).unwrap();
    own.switch_clicking_helper(0, 0);
    told.0 = None;
    queue.roundtrip(&mut told).unwrap();
    println!("helper {}", told.0.map_or("unsaid", |on| if on { "on" } else { "off" }));
}

#[test]
fn the_print_keys_tool_is_handed_a_connection_of_the_desktops_own() {
    alone("rig::tests::handed::the_print_keys_tool_is_handed_a_connection_of_the_desktops_own", |dir| {
        let said = dir.join("tool-said");
        let program = dir.join("trindle");
        std::fs::remove_file(&program).unwrap();
        crate::test_tmp::write_program(&program, format!(
            "#!/bin/sh\nif [ -n \"${{{handed}-}}\" ]; then exec '{me}' --exact rig::tests::handed::as_the_tool_switches_the_clicking_helper_off --nocapture --test-threads=1 > '{said}' 2>&1; fi\nwhile kill -0 $PPID 2>/dev/null; do sleep 0.2; done\n",
            handed = crate::desktop_word::HANDED, me = std::env::current_exe().unwrap().display(), said = said.display()));
        let mut rig = Rig::new(dir);
        rig.bind_the_ring();
        rig.kept_ring();
        crate::hands_kept::set_clicker(true);
        rig.made_up_key(KEY_F6);
        assert_eq!(rig.shots_by_command(), 1, "a made-up key had the compositor start the tool itself");
        rig.key_by_hand(KEY_F6);
        assert_eq!(rig.shots_by_command(), 1, "the person's own key ran the tool as a command");
        let mut heard = String::new();
        for _ in 0..5000 {
            rig.pump();
            heard = std::fs::read_to_string(&said).unwrap_or_default();
            if heard.contains("helper ") {
                break;
            }
        }
        assert!(heard.contains("helper off"), "the Print key's tool was not handed a connection of the desktop's own: {heard}");
        assert!(!crate::hands_kept::clicker());
    });
}

#[test]
fn a_box_given_less_than_it_was_named_for_is_said_in_the_log() {
    alone("rig::tests::handed::a_box_given_less_than_it_was_named_for_is_said_in_the_log", |dir| {
        use std::sync::{Arc, Mutex};
        struct Sink(Arc<Mutex<Vec<u8>>>);
        impl std::io::Write for Sink {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let written = Arc::new(Mutex::new(Vec::new()));
        let again = written.clone();
        let logger = tracing_subscriber::fmt().with_max_level(tracing::Level::WARN).with_writer(move || Sink(again.clone())).with_ansi(false).finish();
        let _logging = tracing::subscriber::set_default(logger);
        let mut rig = Rig::new(dir);
        let login = || ClientState { handed: true, ..ClientState::default() };
        let kept = crate::sandbox::CONTROL_CAPTURE_KEPT;
        let said = || String::from_utf8(written.lock().unwrap().clone()).unwrap();
        let all = box_holding_offers(&mut rig, dir, login(), None, kept, Some((true, true)));
        assert!(all.iter().any(|g| g == "trindle_input_capture_manager_v1"), "a login box allowed both lost capture: {all:?}");
        assert!(!said().contains(PLUGIN), "a box given all it was named for was spoken of: {}", said());
        let part = box_holding_offers(&mut rig, dir, login(), None, kept, Some((true, false)));
        assert!(part.iter().any(|g| g == "zwlr_data_control_manager_v1"), "control was lost with capture: {part:?}");
        assert!(!part.iter().any(|g| g == "trindle_input_capture_manager_v1"), "capture given with no record of it");
        assert!(said().contains(PLUGIN) && said().contains("record"), "the log does not say what was withheld: {}", said());
    });
}

#[test]
fn what_was_allowed_once_is_still_given_after_a_restart() {
    alone("rig::tests::handed::what_was_allowed_once_is_still_given_after_a_restart", |dir| {
        use trindle_shared::hands_record::{Record, CONTROL_AND_CAPTURE};
        let mut rig = Rig::new(dir);
        let (records, record) = rig.hands_record("");
        let mut allowed = Record::default();
        assert!(allowed.set(CONTROL_AND_CAPTURE, Some(PLUGIN), true));
        std::fs::write(&record, allowed.text()).unwrap();
        // SAFETY: getuid only reads this program's own user number.
        let me = unsafe { libc::getuid() };
        crate::hands_kept::start_in(&records, &dir.join("hands-unconfirmed"), me, me);
        let login = ClientState { handed: true, ..ClientState::default() };
        let offered = box_holding_offers(&mut rig, dir, login, None, crate::sandbox::CONTROL_CAPTURE_KEPT, None);
        for g in ["trindle_input_capture_manager_v1", "zwlr_virtual_pointer_manager_v1", "zwp_virtual_keyboard_manager_v1", "zwlr_data_control_manager_v1"] {
            assert!(offered.iter().any(|o| o == g), "after a restart the box was not offered {g}: {offered:?}");
        }
        assert!(!rig.state.capture.granted(PLUGIN), "a login nobody pressed for gave a leave to take");
    });
}
