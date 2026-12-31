use super::tests::{a_mute_bus, Documents};
use super::*;
use crate::common::scratch_home::{inside, rerun};
use crate::common::test_clock::{prompt, timed, until, Gate, TURNS};
use crate::store::{boxed, loose};
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};

const VIEWS: &str = "TRINDLE_TEST_VIEWS";

struct Starts {
    daemon: Child,
    address: String,
    _out: BufReader<std::process::ChildStdout>,
}

impl Starts {
    fn new(dir: &Path, programs: &[(&str, String)]) -> Starts {
        let services = dir.join("services");
        let _ = std::fs::remove_dir_all(&services);
        std::fs::create_dir_all(&services).unwrap();
        for (name, exec) in programs {
            std::fs::write(services.join(format!("{name}.service")), format!("[D-BUS Service]\nName={name}\nExec={exec}\n")).unwrap();
        }
        let conf = dir.join("bus.conf");
        std::fs::write(&conf, format!("<busconfig><type>session</type><listen>unix:tmpdir=/tmp</listen><servicedir>{}</servicedir>\
            <policy context=\"default\"><allow send_destination=\"*\"/><allow receive_sender=\"*\"/><allow own=\"*\"/></policy></busconfig>", services.display())).unwrap();
        let mut daemon = Command::new("dbus-daemon");
        daemon.arg(format!("--config-file={}", conf.display())).args(["--print-address=1", "--nofork", "--nopidfile"]).stdout(Stdio::piped()).stderr(Stdio::null());
        // SAFETY: between fork and exec the hook makes one system call, by which the bus ends with a test that is killed.
        unsafe {
            std::os::unix::process::CommandExt::pre_exec(&mut daemon, || if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) });
        }
        let mut child = daemon.spawn().unwrap();
        let mut address = String::new();
        let mut out = BufReader::new(child.stdout.take().unwrap());
        out.read_line(&mut address).unwrap();
        assert!(address.starts_with("unix:path=/tmp/dbus-"), "{address}");
        let bus = Starts { daemon: child, address: address.trim().to_string(), _out: out };
        let at = bus.address.clone();
        prompt(TURNS, move || drop(zbus::blocking::connection::Builder::address(at.as_str()).unwrap().build().unwrap())).expect("the test's bus does not answer");
        std::env::set_var("DBUS_SESSION_BUS_ADDRESS", &bus.address);
        bus
    }
}

impl Drop for Starts {
    fn drop(&mut self) {
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
    }
}

fn late_portal(views: &[PathBuf]) -> (&'static str, String) {
    let views: Vec<String> = views.iter().map(|v| v.display().to_string()).collect();
    (DOCUMENTS, format!("/usr/bin/env {VIEWS}={} {} --exact store::boxed::docs::ready_view_tests::a_portal_the_bus_starts --nocapture",
                        views.join(":"), std::env::current_exe().unwrap().display()))
}

#[test]
fn a_portal_the_bus_starts() {
    let Ok(views) = std::env::var(VIEWS) else { return };
    let documents = Documents { views: views.split(':').map(PathBuf::from).collect(), ..Documents::default() };
    let server = documents.serve(&std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap());
    let bus = zbus::blocking::fdo::DBusProxy::new(&server).unwrap();
    until(TURNS, || bus.get_id().is_err());
}

fn scopes(home: &Path) {
    let run = home.join("scopes");
    crate::common::test_tmp::write_program(&run, "#!/bin/sh\nwhile test \"$1\" != --; do shift; done\nshift\nexec \"$@\"\n");
    std::env::set_var(boxed::bus::TEST_SCOPES, run);
}

type App = (String, Box<dyn Fn() -> i32 + Send>);

fn two_apps(home: &Path, script: &str) -> [App; 2] {
    scopes(home);
    let deb = boxed::folder("probe");
    std::fs::create_dir_all(deb.join("home")).unwrap();
    std::fs::write(deb.join("version"), "1.0\n").unwrap();
    let image = home.join("probe.AppImage");
    crate::common::test_tmp::write_program(&image, format!("#!/bin/sh\nif test \"$1\" = --appimage-extract; then exit 0; fi\n{script}\n"));
    let at = loose::folder("appimage", "probe");
    loose::prepare(&at, &[]).unwrap();
    let words = ["trindle-boxed", "probe", "sh", "-c", script].map(String::from).to_vec();
    [(own_name(&deb).unwrap(), Box::new(move || boxed::first_apps::main(words.clone()))), (own_name(&at).unwrap(), Box::new(move || loose::appimage(&image, &[])))]
}

fn own_runtime(name: &str) -> PathBuf {
    let own = crate::store::pulse_guard::runtime_dir().join(name);
    std::os::unix::fs::DirBuilderExt::mode(&mut std::fs::DirBuilder::new(), 0o700).create(&own).unwrap();
    std::env::set_var("XDG_RUNTIME_DIR", &own);
    own
}

fn programs() {
    crate::common::needs::programs(&["bwrap", "xdg-dbus-proxy", "dbus-daemon"]);
}

#[test]
fn a_file_picked_in_a_boxs_first_life_is_read() {
    programs();
    let Some(home) = inside() else { return rerun(module_path!(), "a_file_picked_in_a_boxs_first_life_is_read") };
    let runtime = own_runtime("f");
    let apps = two_apps(&home, "grep -qx words \"$XDG_RUNTIME_DIR/doc/song.wav\" || exit 7; test \"$(ls \"$XDG_RUNTIME_DIR/doc\")\" = song.wav || exit 8");
    for (name, run) in apps {
        let _bus = Starts::new(&home, &[late_portal(&[own_view(&runtime, &name), own_view(&runtime, "another")])]);
        assert!(!doc_root(&runtime).exists(), "no portal yet");
        assert_eq!(run(), 0, "{name}");
        std::fs::remove_dir_all(doc_root(&runtime)).unwrap();
    }
}

#[test]
fn a_box_starts_without_a_portal_that_does_not_answer() {
    programs();
    let Some(home) = inside() else { return rerun(module_path!(), "a_box_starts_without_a_portal_that_does_not_answer") };
    own_runtime("n");
    let gate = Gate::new();
    let [deb, image] = two_apps(&home, "test ! -e \"$XDG_RUNTIME_DIR/doc\"");
    let bus = Starts::new(&home, &[]);
    assert_eq!(prompt(TURNS, deb.1), Some(0), "none at all");
    let _server = Documents { hangs: Some(gate.clone()), ..Documents::default() }.serve(&bus.address);
    assert_eq!(prompt(TURNS, image.1), Some(0), "never answers");
    assert_eq!(gate.arrived(), 1, "it was asked");
    gate.open();
}

#[test]
fn a_view_that_is_not_there_is_not_given() {
    let Some(home) = inside() else { return rerun(module_path!(), "a_view_that_is_not_there_is_not_given") };
    let bus = Starts::new(&home, &[]);
    let _server = Documents::default().serve(&bus.address);
    let name = "org.trindle.box.probe";
    assert_eq!(ready_view("probe", &home, name), None);
    std::fs::create_dir_all(own_view(&home, name)).unwrap();
    assert_eq!(ready_view("probe", &home, name), Some(own_view(&home, name)));
    let _mute = a_mute_bus(&own_runtime("m"));
    assert_eq!(prompt(TURNS, move || ready_view("probe", &home, name)), Some(None), "no bus answers");
}

#[test]
#[ignore = "mounts a document portal of its own through FUSE: run by hand"]
fn the_real_portal_is_there_before_the_box() {
    programs();
    let Some(home) = inside() else { return rerun(module_path!(), "the_real_portal_is_there_before_the_box") };
    let runtime = own_runtime("r");
    let real = |name: &'static str, program: &str| (name, format!("/usr/bin/env HOME={0} XDG_DATA_HOME={0}/data XDG_RUNTIME_DIR={1} {program}", home.display(), runtime.display()));
    let bus = Starts::new(&home, &[real(DOCUMENTS, "/usr/libexec/xdg-document-portal"), real("org.freedesktop.impl.portal.PermissionStore", "/usr/libexec/xdg-permission-store")]);
    let asks = zbus::blocking::connection::Builder::address(bus.address.as_str()).unwrap().build().unwrap();
    let portal = || zbus::blocking::fdo::DBusProxy::new(&asks).unwrap().get_connection_unix_process_id(DOCUMENTS.try_into().unwrap()).unwrap();
    let mounts = || std::fs::read_to_string("/proc/self/mountinfo").unwrap().matches(&*doc_root(&runtime).to_string_lossy()).count();
    let [(name, run), _] = two_apps(&home, "d=\"$XDG_RUNTIME_DIR/doc\"; ls \"$d\" || exit 7; touch \"$HOME/open\"; while test -e \"$HOME/open\"; do sleep 0.1; done; ls \"$d\" && exit 8; exit 0");
    let (view, first) = timed(|| ready_view("probe", &runtime, &name));
    assert_eq!(view, Some(own_view(&runtime, &name)));
    let later: Vec<_> = (0..5).map(|_| timed(|| ready_view("probe", &runtime, &name)).1).collect();
    let open = boxed::folder("probe").join("home/open");
    let running = std::thread::spawn(run);
    assert!(until(TURNS, || open.exists()), "the box did not start");
    let before = portal();
    // SAFETY: a process the test's own bus started.
    unsafe { libc::kill(before as i32, libc::SIGKILL) };
    assert!(until(TURNS, || ready_view("probe", &runtime, &name).is_some() && portal() != before), "it did not come back");
    std::fs::remove_file(&open).unwrap();
    assert_eq!(running.join().unwrap(), 0, "a running box keeps the view of the one that died, which is dead");
    assert_eq!(mounts(), 1, "the portal's own mount and none of the box's");
    let now = portal() as i32;
    // SAFETY: as above.
    unsafe { libc::kill(now, libc::SIGSTOP) };
    assert_eq!(ready_view("probe", &runtime, &name), None, "one that hangs");
    // SAFETY: as above.
    unsafe {
        libc::kill(now, libc::SIGCONT);
        libc::kill(now, libc::SIGTERM);
    }
    assert!(until(TURNS, || mounts() == 0), "the portal took its mount away");
    println!("first {first:?}, later {later:?}");
}
