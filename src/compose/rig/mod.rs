// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! The whole compositor in memory, for tests that must go the way a key or a click really goes.
//!
//! Building the state writes to the runtime folder and reads the person's
//! settings, and a command the compositor runs is looked for along PATH. So
//! no test builds it in the test program itself: `alone` runs the test
//! again in a program of its own whose runtime folder, home and PATH are
//! the test's, with no display and no session bus. In that PATH
//! `trindle-ring` and `trindle-screenshot` are stand-ins that only write
//! down that they were run, and the program the compositor keeps as its
//! ring, and starts as its screenshot tool, is one that does nothing and
//! leaves when the test does.

use std::io::Write;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use smithay::backend::input::InputEvent;
use smithay::input::keyboard::LedState;
use smithay::output::{Mode, Output, PhysicalProperties, Subpixel};
use smithay::reexports::calloop::EventLoop;
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface as ServerSurface;
use smithay::reexports::wayland_server::Display;
use wayland_client::protocol::wl_surface;
pub use wayland_client::QueueHandle;
use wayland_client::{Connection, EventQueue};
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_shell_v1::Layer as On;
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1::KeyboardInteractivity;

use crate::protocols::screens::{ScreenFacts, ScreenPlan};
use crate::state::{Compose, Backend, ClientState};
use crate::virtual_input::{Absolute, Maker, Virtual};

const INNER: &str = "TRINDLE_RIG";
const SCREEN: &str = "rig";
const TURN: Duration = Duration::from_millis(12);
const LONGEST_POLLS: u32 = 1800;
const POLL: Duration = Duration::from_millis(50);
pub(crate) static WORD_READ: std::sync::Mutex<Option<std::os::fd::OwnedFd>> = std::sync::Mutex::new(None);

pub const KEY_A: u32 = 30;
pub const KEY_F5: u32 = 63;
pub const KEY_F6: u32 = 64;
pub const KEY_F7: u32 = 65;
pub const KEY_F8: u32 = 66;
const BTN_LEFT: u32 = 0x110;

pub fn alone(name: &str, test: impl FnOnce(&Path)) {
    if let Some(dir) = std::env::var_os(INNER) {
        test(Path::new(&dir));
        return;
    }
    let short = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    let dir = std::env::temp_dir().join(format!("rig-{}-{:x}", std::process::id(), short as u32));
    let _ = std::fs::remove_dir_all(&dir);
    let (run, home, bin) = (dir.join("run"), dir.join("home"), dir.join("bin"));
    for d in [&run, &home, &bin] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::set_permissions(&run, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
    crate::test_tmp::write_program(bin.join("trindle-ring"), format!("#!/bin/sh\necho \"ring $*\" >> {}\n", dir.join("ran").display()));
    crate::test_tmp::write_program(bin.join("trindle-screenshot"), format!("#!/bin/sh\necho \"shot $*\" >> {}\n", dir.join("ran").display()));
    crate::test_tmp::write_program(bin.join("wpctl"), format!("#!/bin/sh\necho \"sound $*\" >> {}\n", dir.join("ran").display()));
    crate::test_tmp::write_program(bin.join("trindle-brightness"), format!("#!/bin/sh\necho \"light $*\" >> {}\n", dir.join("ran").display()));
    crate::test_tmp::write_program(bin.join("trindle-settings"), format!("#!/bin/sh\necho \"settings $* own=${{TRINDLE_OWN_KEY-unsaid}}\" >> {0}\necho \"pass ${{XDG_ACTIVATION_TOKEN-unsaid}}\" >> {0}\n", dir.join("ran").display()));
    crate::test_tmp::write_program(dir.join("trindle"), "#!/bin/sh\nwhile kill -0 $PPID 2>/dev/null; do sleep 0.2; done\n");
    let room = dir.join("later");
    std::fs::create_dir_all(&room).unwrap();
    if let Some(real) = ["/usr/bin/Xwayland", "/usr/local/bin/Xwayland"].into_iter().find(|p| Path::new(p).exists()) {
        std::os::unix::fs::symlink(real, room.join("Xwayland")).unwrap();
    }
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture", "--test-threads=1"])
        .env(INNER, &dir)
        .env("TRINDLE_XWAYLAND_LATER", &room)
        .env("XDG_RUNTIME_DIR", &run)
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_STATE_HOME", home.join(".local/state"))
        .env("XDG_DATA_HOME", home.join(".local/share"))
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("DBUS_SESSION_BUS_ADDRESS", format!("unix:path={}", run.join("no-bus").display()))
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .stdin(Stdio::null())
        .stdout(std::fs::File::create(dir.join("out")).unwrap())
        .stderr(std::fs::File::create(dir.join("err")).unwrap())
        .spawn()
        .unwrap();
    let mut out = out;
    let mut looks = 0;
    let status = loop {
        match out.try_wait().unwrap() {
            Some(status) => break Some(status),
            None if looks >= LONGEST_POLLS => {
                let _ = out.kill();
                let _ = out.wait();
                break None;
            }
            None => {
                looks += 1;
                crate::test_clock::let_pass(POLL.as_millis() as u32);
            }
        }
    };
    let read = |file: &str| std::fs::read_to_string(dir.join(file)).unwrap_or_default();
    let said = format!("{}\n{}", read("out"), read("err"));
    let _ = std::fs::remove_dir_all(&dir);
    let Some(status) = status else { panic!("{name} had not ended in its own program after {} seconds:\n{said}", (POLL * LONGEST_POLLS).as_secs()) };
    assert!(status.success(), "{name} failed in its own program:\n{said}");
    assert!(said.contains("test result: ok. 1 passed"), "{name} was not run in its own program:\n{said}");
}

pub struct RigData {
    pub lit: bool,
}

impl Backend for RigData {
    const HAS_RELATIVE_MOTION: bool = true;
    fn seat_name(&self) -> String {
        "rig".into()
    }
    fn reset_buffers(&mut self, _output: &Output) {}
    fn early_import(&mut self, _surface: &ServerSurface) {}
    fn update_led_state(&mut self, _led_state: LedState) {}
    fn output_heads(_state: &Compose<Self>) -> Vec<ScreenFacts> {
        Vec::new()
    }
    fn apply_output_config(_state: &mut Compose<Self>, _targets: &[ScreenPlan], _test_only: bool) -> Result<(), String> {
        Err("the rig has no screens to arrange".into())
    }
    fn output_power(&self, _output: &Output) -> Option<bool> {
        Some(self.lit)
    }
    fn set_output_power(state: &mut Compose<Self>, _output: &Output, on: bool) -> bool {
        state.backend_data.lit = on;
        true
    }
}

mod clipboard;
mod drawn;
const XWAYLAND_TURN: &str = "/tmp/trindle-rig-xwayland.lock";

pub fn xwayland_turn() {
    static HELD: std::sync::OnceLock<std::fs::File> = std::sync::OnceLock::new();
    HELD.get_or_init(|| {
        let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(XWAYLAND_TURN).expect("the Xwayland turn file");
        // SAFETY: flock on a file this program holds open; blocks until the turn comes.
        assert_eq!(unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) }, 0, "the Xwayland turn was never given");
        file
    });
}

mod hands;
pub mod kept_ring;
mod locks;
mod observing;
pub mod origin;
mod panels;
mod program;
mod tests;

pub use program::Program;
pub use origin::{before, origin};

struct Joined {
    id: ClientId,
    client: smithay::reexports::wayland_server::Client,
    conn: Connection,
    queue: EventQueue<Program>,
    program: Program,
}

pub struct Rig {
    events: EventLoop<'static, Compose<RigData>>,
    pub state: Compose<RigData>,
    pub output: Output,
    programs: Vec<Joined>,
    dir: PathBuf,
    time: u32,
    pub middle: (f64, f64),
    told: Option<(std::fs::File, crate::desktop_word::Heard)>,
    pub(crate) words: Vec<crate::desktop_word::Word>,
}

impl Rig {
    pub fn new(dir: &Path) -> Rig {
        assert!(std::env::var_os(INNER).is_some(), "the rig is only built in a program of its own (alone)");
        let _ = crate::session::LAUNCH.set(crate::session::Launch { ring: Some(dir.join("trindle")), ..Default::default() });
        let events = EventLoop::try_new().unwrap();
        let display = Display::new().unwrap();
        let mut state = Compose::init(display, events.handle(), RigData { lit: true }, false);
        let output = Output::new(
            SCREEN.into(),
            PhysicalProperties { size: (300, 200).into(), subpixel: Subpixel::Unknown, make: "test".into(), model: "test".into() },
        );
        let mode = Mode { size: (1280, 800).into(), refresh: 60_000 };
        output.change_current_state(Some(mode), None, None, Some((0, 0).into()));
        output.set_preferred(mode);
        output.create_global::<Compose<RigData>>(&state.display_handle);
        state.space.map_output(&output, (0, 0));
        Rig { events, state, output, programs: Vec::new(), dir: dir.to_path_buf(), time: 1000, middle: (0.5, 0.5), told: None, words: Vec::new() }
    }

    pub fn join(&mut self, known: ClientState) -> usize {
        let (server_end, client_end) = UnixStream::pair().unwrap();
        let client = self.state.display_handle.insert_client(server_end, Arc::new(known)).unwrap();
        self.join_on(client, client_end)
    }

    pub fn join_by_key(&mut self, pressed: bool) -> usize {
        let (server_end, client_end) = UnixStream::pair().unwrap();
        let client = self.state.hand_for_key(server_end, pressed).expect("the connection taken");
        self.join_on(client, client_end)
    }

    pub fn join_vouched(&mut self, starter: usize, token: &str) -> usize {
        let (server_end, client_end) = UnixStream::pair().unwrap();
        let named = self.programs[starter].program.named.as_ref().expect("the own press global");
        named.hand_out_vouched(std::os::fd::AsFd::as_fd(&server_end), token.into());
        let _ = self.programs[starter].conn.flush();
        drop(server_end);
        self.pump();
        let client = self.state.own_press_state.handed_out.take().expect("the connection was taken");
        self.join_on(client, client_end)
    }

    fn join_on(&mut self, client: smithay::reexports::wayland_server::Client, client_end: UnixStream) -> usize {
        let id = client.id();
        let conn = Connection::from_socket(client_end).unwrap();
        let queue = conn.new_event_queue();
        conn.display().get_registry(&queue.handle(), ());
        self.programs.push(Joined { id, client, conn, queue, program: Program::default() });
        self.pump();
        self.programs.len() - 1
    }

    pub fn cut_off(&self, who: usize) -> bool {
        self.programs[who].conn.protocol_error().is_some()
    }

    pub fn hang_up(&mut self, who: usize) {
        let fd = self.programs[who].conn.backend().poll_fd().as_raw_fd();
        // SAFETY: shuts the rig's own open socket; the fd stays open until the connection drops.
        unsafe { libc::shutdown(fd, libc::SHUT_RDWR) };
        self.pump();
    }

    pub fn program(&self, who: usize) -> (&Program, QueueHandle<Program>) {
        let p = &self.programs[who];
        (&p.program, p.queue.handle())
    }

    pub fn pump(&mut self) {
        for _ in 0..6 {
            for p in &mut self.programs {
                // A program the compositor has shut out can send nothing.
                let _ = p.conn.flush();
            }
            self.events.dispatch(Some(Duration::from_millis(2)), &mut self.state).unwrap();
            self.state.space.refresh();
            crate::shell::tell_x11_places(&self.state.space);
            self.state.popups.cleanup();
            let _ = self.state.display_handle.flush_clients();
            for p in &mut self.programs {
                if let Some(guard) = p.conn.prepare_read() {
                    // Nothing waiting is not an error here.
                    let _ = guard.read();
                }
                let _ = p.queue.dispatch_pending(&mut p.program);
            }
        }
    }

    pub fn until(&mut self, most: Duration, mut done: impl FnMut(&mut Rig) -> bool) -> bool {
        let turns = most.as_millis() / TURN.as_millis() + 1;
        for _ in 0..turns {
            self.pump();
            if done(self) {
                return true;
            }
        }
        false
    }
}
