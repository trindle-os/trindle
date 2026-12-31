use std::path::{Path, PathBuf};

use super::agent::{Asks, Refused, Show};
use super::shown::{compositor, Places};
use super::{as_shown, bond_of, bonds_in, input_safe, keys_in, marked, only_bluetooth_types, other_keyboard, process_start, typing, Checks};
use trindle_shared::hands_record::{path_in, read_checked, Bond, Record};

const AT: &str = "AA:BB:CC:DD:EE:01";
const ADAPTER: &str = "00:11:22:33:44:55";
const DEVICE: &str = "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_01";

fn me() -> u32 {
    // SAFETY: asks the kernel for this process's own user id.
    unsafe { libc::geteuid() }
}

struct Screen(bool, std::sync::Arc<std::sync::Mutex<Vec<String>>>);

impl Show for Screen {
    fn show(&mut self, code: &str) -> bool {
        self.1.lock().unwrap().push(code.to_string());
        self.0
    }
}

fn screen(works: bool) -> (Option<Box<dyn Show>>, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    (Some(Box::new(Screen(works, seen.clone()))), seen)
}

#[test]
fn a_keyboard_counts_only_with_the_code_shown_and_a_mouse_only_for_its_pointer() {
    assert_eq!(marked(true, "keyboard", true), Some(true));
    assert_eq!(marked(true, "keyboard", false), None, "a keyboard paired by a code a device can work out counted");
    assert_eq!(marked(false, "keyboard", true), None, "a keyboard paired by Just Works counted");
    for shown in [true, false] {
        assert_eq!(marked(shown, "mouse", true), Some(false), "a mouse counted for its keys");
        assert_eq!(marked(shown, "device", true), None, "a device that is no keyboard or mouse counted");
    }
}

#[test]
fn root_pairs_only_the_kind_and_name_the_box_showed() {
    let device = |name: &str, kind: &'static str| super::Device {
        path: zbus::zvariant::OwnedObjectPath::try_from("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_FF").unwrap(),
        adapter: zbus::zvariant::OwnedObjectPath::try_from("/org/bluez/hci0").unwrap(),
        paired: false, name: name.into(), kind, heard: true, flags: None,
    };
    let at = "AA:BB:CC:DD:EE:FF";
    assert!(as_shown(&device("Example Mouse", "mouse"), at, "mouse", "Example Mouse"));
    assert!(!as_shown(&device("Example Mouse", "mouse"), at, "mouse", "Office Mouse"), "a name a program set in the box was paired");
    assert!(!as_shown(&device("Example Mouse", "keyboard"), at, "mouse", "Example Mouse"), "a device of another kind was paired");
    assert!(as_shown(&device("", "device"), at, "device", ""));
    let settings = include_str!("../../settings/panels/bluetooth.rs");
    assert!(settings.contains("own: get_str(d, \"Name\"),") && settings.contains("kind: password_ask::kind_of(&get_str(d, \"Icon\")"),
            "Settings names a pairing by a name any program sets");
    let ring = include_str!("../../ring/quick/bluetooth.rs");
    assert!(ring.contains("field(\"Name:\")") && !ring.contains("field(\"Alias:\")"), "the ring names a pairing by a name any program sets");
}

fn entry(sysfs: &str, uniq: &str, vendor: &str, keys: &str) -> String {
    format!("I: Bus=0005 Vendor={vendor} Product=b342 Version=0001\nN: Name=\"Example\"\nS: Sysfs={sysfs}\nU: Uniq={uniq}\n{keys}\nB: LED=1f\n")
}
const KEYS: &str = "B: KEY=1000000000007 ff9f207ac14057ff febeffdfffefffff fffffffffffffffe";

#[test]
fn pairing_again_never_removes_the_only_keyboard() {
    let mine = entry("/devices/virtual/misc/uhid/0005:046D:B342.0001/input/input20", "aa:bb:cc:dd:ee:ff", "046d", KEYS);
    let made = entry("/devices/virtual/input/input30", "", "046d", KEYS);
    let power = entry("/devices/LNXSYSTM:00/LNXPWRBN:00/input/input2", "", "0000", "B: KEY=10000000000000 0");
    let plugged = entry("/devices/platform/i8042/serio0/input/input3", "", "0001", KEYS);
    let token = entry("/devices/pci0000:00/0000:00:14.0/usb1/1-2/1-2:1.0/0003:1050:0407.0001/input/input5", "", "1050", KEYS);
    let lightless = plugged.replace("B: LED=1f", "B: LED=0");
    let other = entry("/devices/virtual/misc/uhid/0005:046D:B342.0002/input/input21", "11:22:33:44:55:66", "046d", KEYS);
    let receiver = entry("/devices/pci0000:00/0000:00:14.0/usb1/1-3/1-3:1.0/0003:046D:C52B.0003/input/input6", "", "046d", KEYS);
    let its_mouse = entry("/devices/pci0000:00/0000:00:14.0/usb1/1-3/1-3:1.1/0003:046D:C52B.0004/input/input7", "", "046d", "B: REL=1943");
    let usb = entry("/devices/pci0000:00/0000:00:14.0/usb1/1-4/1-4:1.0/0003:04D9:1702.0005/input/input8", "", "04d9", KEYS);
    let touchpad = entry("/devices/platform/i8042/serio1/input/input9", "", "0002", "B: REL=3");
    let at = "AA:BB:CC:DD:EE:FF";
    let list = |all: &[&String]| all.iter().map(|e| e.as_str()).collect::<Vec<_>>().join("\n");
    let screen = vec!["11:22:33:44:55:66".to_string()];
    assert!(!other_keyboard(&list(&[&mine, &other]), at, &[]), "a Bluetooth keyboard root does not show at the login screen was taken for another keyboard");
    assert!(!other_keyboard(&list(&[&mine, &made, &power]), at, &screen), "a made keyboard or a power button was taken for another keyboard");
    assert!(!other_keyboard(&list(&[&mine, &token, &lightless]), at, &screen), "a security key or a keyboard with no Caps Lock light was taken for another keyboard");
    assert!(!other_keyboard(&list(&[&mine, &receiver, &its_mouse]), at, &screen), "a receiver or a gaming mouse was taken for another keyboard");
    assert!(only_bluetooth_types(&list(&[&mine, &receiver, &its_mouse])), "Bluetooth was switched off with a receiver the only other");
    assert!(other_keyboard(&list(&[&mine, &usb, &its_mouse, &plugged, &touchpad]), at, &screen), "a keyboard beside a mouse of another device was refused");
    assert!(other_keyboard(&list(&[&mine, &usb]), at, &screen));
    assert!(other_keyboard(&list(&[&mine, &plugged, &touchpad]), at, &screen), "a laptop's keyboard beside its own touchpad was refused");
    assert!(other_keyboard(&list(&[&mine, &plugged]), at, &screen));
    assert!(other_keyboard(&list(&[&mine, &other]), at, &screen));
    assert!(!other_keyboard("", at, &screen), "with no list, a keyboard was taken to be there");
    assert!(typing(&mine, at) && !typing(&plugged, at) && !typing(&mine.replace(KEYS, "B: KEY=0"), at));
    assert!(only_bluetooth_types(&list(&[&mine, &power, &token])), "Bluetooth was switched off with its keyboard the only one");
    assert!(!only_bluetooth_types(&list(&[&mine, &plugged])) && !only_bluetooth_types(&plugged) && !only_bluetooth_types(""));
}

#[test]
fn the_agent_answers_for_its_own_device_alone_and_shows_codes_only_on_trindles_screen() {
    let rival = "/org/bluez/hci0/dev_11_22_33_44_55_66";
    let (on, seen) = screen(true);
    let mut asks = Asks::new(DEVICE.into(), on);
    assert!(matches!(asks.pin(rival), Err(Refused::Rejected)) && matches!(asks.display(rival, "123456"), Err(Refused::Rejected)));
    assert!(matches!(asks.allow(rival), Err(Refused::Rejected)), "a rival device's pairing was let through");
    assert!(!asks.shown() && seen.lock().unwrap().is_empty());
    assert!(asks.allow(DEVICE).is_ok());
    assert!(!asks.shown(), "Just Works showed a code");
    let pin = asks.pin(DEVICE).unwrap_or_else(|_| panic!("no PIN for the device"));
    assert!(pin.len() == 6 && pin.bytes().all(|b| b.is_ascii_digit()), "{pin}");
    assert!(asks.shown() && seen.lock().unwrap().as_slice() == [pin]);
    for screen in [None, screen(false).0] {
        let mut blind = Asks::new(DEVICE.into(), screen);
        assert!(blind.pin(DEVICE).is_err() && blind.display(DEVICE, "000042").is_err());
        assert!(!blind.shown(), "a code nobody saw counted as shown");
    }
}

#[test]
fn the_keys_in_bluezs_file_give_the_bonds_kind_and_digest() {
    let link = "[General]\nName=Keyboard\n\n[LinkKey]\nKey=00112233445566778899AABBCCDDEEFF\nType=4\n";
    let keys = keys_in(link).unwrap();
    assert_eq!(keys.kind, "br-edr");
    assert!(keys.digest.len() == 64 && !keys.digest.contains("00112233"), "{}", keys.digest);
    assert_eq!(keys_in(&link.replace("Name=Keyboard", "Name=Other")).unwrap().digest, keys.digest, "the name changed the digest");
    assert_ne!(keys_in(&link.replace("FF\n", "FE\n")).unwrap().digest, keys.digest, "a new key kept the digest");
    let le = "[General]\nAddressType=static\n[LongTermKey]\nKey=FFEEDDCCBBAA99887766554433221100\nAuthenticated=3\n";
    assert_eq!(keys_in(le).unwrap().kind, "random");
    assert_eq!(keys_in(&le.replace("static", "public")).unwrap().kind, "public");
    assert_eq!(keys_in("[General]\nName=Mouse\n[IdentityResolvingKey]\nKey=00\n"), None, "a file with no bond's key gave one");
    for (text, authenticated) in [(link.to_string(), false), (link.replace("Type=4", "Type=5"), true), (link.replace("Type=4", "Type=8"), true),
                                  (link.replace("Type=4", "Type=0"), false), (le.to_string(), true), (le.replace("=3", "=1"), false),
                                  (le.replace("=3", "=2"), false), (format!("{le}[PeripheralLongTermKey]\nKey=00\nAuthenticated=1\n"), false)] {
        assert_eq!(keys_in(&text).unwrap().authenticated, authenticated, "{text}");
    }
}

fn checks(made: &Bond) -> Checks {
    Checks { classic: true, exposed: false, made: vec![(made.address.clone(), made.digest.clone())] }
}

fn bluez_keeps(kept: &Path, key: &str) -> PathBuf {
    let dir = kept.join(ADAPTER).join(AT);
    std::fs::create_dir_all(&dir).unwrap();
    let info = dir.join("info");
    let _ = std::fs::remove_file(&info);
    std::fs::write(&info, format!("[LinkKey]\nKey={key}\nType=4\n")).unwrap();
    info
}

fn root_keeps(folder: &Path, record: &Record) {
    use std::os::unix::fs::PermissionsExt;
    let path = path_in(folder, me());
    std::fs::write(&path, record.text()).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
}

#[test]
fn a_device_paired_again_on_the_same_address_no_longer_counts() {
    let dir = crate::common::files::private_temp("bt-bonds").unwrap();
    let (folder, kept) = (dir.join("hands"), dir.join("bluetooth"));
    std::fs::create_dir_all(&folder).unwrap();
    let info = bluez_keeps(&kept, "00112233445566778899AABBCCDDEEFF");
    let bond = bond_of(&kept, ADAPTER, AT, true).expect("the bond BlueZ keeps");
    let mut record = Record::new();
    assert!(record.keep_bond(bond.clone()));
    let bonds = |folder: &Path| read_checked(&path_in(folder, me()), me()).unwrap().bonds().cloned().collect::<Vec<Bond>>();
    let all = vec![AT.to_string()];
    for (why, change, bonded, stays) in [
        ("its own key", None, Some(&all), true),
        ("BlueZ asked nothing of", None, None, true),
        ("BlueZ says it is not paired", None, Some(&Vec::new()), false),
        ("paired again", Some("FFEEDDCCBBAA99887766554433221100"), Some(&all), false),
        ("gone from BlueZ", Some(""), Some(&all), false),
    ] {
        root_keeps(&folder, &record);
        match change {
            Some("") => drop(std::fs::remove_file(&info)),
            Some(key) => drop(bluez_keeps(&kept, key)),
            None => {}
        }
        bonds_in(&folder, &kept, bonded, checks(&bond)).unwrap();
        assert_eq!(bonds(&folder) == [bond.clone()], stays, "a bond {why}");
        bluez_keeps(&kept, "00112233445566778899AABBCCDDEEFF");
    }
    root_keeps(&folder, &record);
    bonds_in(&folder, &kept, Some(&all), Checks { classic: false, ..checks(&bond) }).unwrap();
    assert!(bonds(&folder).is_empty(), "an older keyboard's bond stood with BlueZ taking it unencrypted");
    root_keeps(&folder, &record);
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path_in(&folder, me()), std::fs::Permissions::from_mode(0o644)).unwrap();
    }
    bonds_in(&folder, &kept, Some(&all), checks(&bond)).unwrap();
    assert_eq!(bonds(&folder), std::slice::from_ref(&bond), "an older record was not put right, or lost its bond");
    let orphan = path_in(&folder, 3_999_999_999);
    assert!(super::super::hands::group_of(3_999_999_999).is_none());
    std::fs::write(&orphan, record.text()).unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&orphan, std::fs::Permissions::from_mode(0o640)).unwrap();
    }
    bonds_in(&folder, &kept, Some(&all), Checks { exposed: true, ..checks(&bond) }).unwrap();
    assert!(bonds(&folder).is_empty(), "a bond stood with the system bus open past the refusals");
    std::fs::remove_file(&orphan).unwrap();
    std::fs::remove_file(&info).unwrap();
    std::os::unix::fs::symlink(dir.join("elsewhere"), &info).unwrap();
    std::fs::write(dir.join("elsewhere"), "[LinkKey]\nKey=00112233445566778899AABBCCDDEEFF\n").unwrap();
    root_keeps(&folder, &record);
    bonds_in(&folder, &kept, None, checks(&bond)).unwrap();
    assert!(bonds(&folder).is_empty(), "a key read through a link counted");
    std::fs::remove_file(&info).unwrap();
    bluez_keeps(&kept, "00112233445566778899AABBCCDDEEFF");
    root_keeps(&folder, &record);
    bonds_in(&folder, &kept, Some(&all), Checks { made: Vec::new(), ..checks(&bond) }).unwrap();
    assert!(bonds(&folder).is_empty(), "a bond root's own step did not make counted");
    let mut keyed = Record::new();
    assert!(keyed.keep_bond(Bond { keys: true, ..bond.clone() }));
    root_keeps(&folder, &keyed);
    bonds_in(&folder, &kept, Some(&all), checks(&bond)).unwrap();
    assert!(bonds(&folder).is_empty(), "a keyboard's keys counted with a key BlueZ keeps unauthenticated");
    std::fs::write(&info, "[LinkKey]\nKey=00112233445566778899AABBCCDDEEFF\nType=5\n").unwrap();
    let authed = bond_of(&kept, ADAPTER, AT, true).unwrap();
    assert!(authed.keys);
    root_keeps(&folder, &keyed);
    bonds_in(&folder, &kept, Some(&all), checks(&authed)).unwrap();
    assert_eq!(bonds(&folder), [authed], "a keyboard's authenticated key no longer counted");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn no_setting_a_program_changes_makes_a_device_count() {
    let dir = crate::common::files::private_temp("bt-set").unwrap();
    let (folder, kept) = (dir.join("hands"), dir.join("bluetooth"));
    std::fs::create_dir_all(&folder).unwrap();
    let info = bluez_keeps(&kept, "00112233445566778899AABBCCDDEEFF");
    let mut text = std::fs::read_to_string(&info).unwrap();
    text.push_str("[General]\nTrusted=true\nBlocked=false\n");
    std::fs::write(&info, text).unwrap();
    let mut record = Record::new();
    assert!(!record.set(trindle_shared::hands_record::BLUETOOTH, Some(AT), true), "a Bluetooth mark was kept by address");
    root_keeps(&folder, &record);
    bonds_in(&folder, &kept, Some(&vec![AT.to_string()]), Checks { classic: true, exposed: false, made: Vec::new() }).unwrap();
    assert_eq!(read_checked(&path_in(&folder, me()), me()).unwrap().bonds().count(), 0, "a device bonded elsewhere counted");
    let (src, mut keepers, mut dirs) = (Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), Vec::new(), Vec::new());
    dirs.push(src.clone());
    while let Some(dir) = dirs.pop() {
        for path in std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()) {
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            if path.to_string_lossy().ends_with("tests.rs") || path.components().any(|c| c.as_os_str() == "tests") {
                continue;
            }
            let live = text.split("\n#[cfg(test)]\nmod tests {").next().unwrap_or("");
            for (at, _) in live.match_indices("keep_bond(").filter(|(at, _)| !live[..*at].ends_with("fn ")) {
                let owner = [live[..at].rfind(" fn "), live[..at].rfind("\nfn ")].into_iter().flatten().max().map_or("", |f| &live[f + 1..at]);
                keepers.push(format!("{}:{}", path.strip_prefix(&src).unwrap().display(), owner.split('(').next().unwrap_or("")));
            }
        }
    }
    keepers.sort();
    assert_eq!(keepers, ["admin/bluetooth.rs:fn pair", "hands_record.rs:fn read"], "a bond is kept outside root's pairing");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_beta_4_record_keeps_no_device_by_name_and_no_pairing_by_address() {
    let old = Record::read("screen-reader\ndevice keyd virtual keyboard\nbluetooth AA:BB:CC:DD:EE:01\n");
    assert!(old.reader, "read aloud was lost");
    assert!(old.devices().is_empty(), "a device kept by its name still counts");
    assert_eq!(old.bonds().count(), 0, "a pairing kept by its address still counts");
    assert_eq!(old.text(), "screen-reader\n");
}

fn places(dir: &Path, uid: u32, leader: u32, session: u32, session_exe: &str, parent_of_session: u32) -> Places {
    use std::os::unix::fs::symlink;
    let at = Places { seat: dir.join("seat0"), sessions: dir.join("sessions"), proc: dir.join("proc"), run: dir.join("run") };
    std::fs::create_dir_all(&at.sessions).unwrap();
    std::fs::write(&at.seat, format!("IS_SEAT0=1\nACTIVE=4\nACTIVE_UID={uid}\n")).unwrap();
    std::fs::write(at.sessions.join("4"), format!("UID={uid}\nACTIVE=1\nTYPE=wayland\nLEADER={leader}\n")).unwrap();
    let pid = std::process::id();
    for (p, exe, parent) in [(pid, "/usr/lib/trindle/bin/trindle-compose", session), (session, session_exe, parent_of_session)] {
        let d = at.proc.join(p.to_string());
        std::fs::create_dir_all(&d).unwrap();
        let _ = std::fs::remove_file(d.join("exe"));
        symlink(exe, d.join("exe")).unwrap();
        std::fs::write(d.join("stat"), format!("{p} (a (b) c) S {parent} 1 1 0\n")).unwrap();
    }
    at
}

#[test]
fn only_the_compositor_of_the_session_at_the_screen_is_shown_the_code() {
    let dir = crate::common::files::private_in(Path::new("/tmp"), "bt").unwrap();
    let run = dir.join("run").join(me().to_string());
    std::fs::create_dir_all(&run).unwrap();
    let _listening = std::os::unix::net::UnixListener::bind(run.join("wayland-1")).unwrap();
    std::fs::write(run.join("wayland-1.lock"), "").unwrap();
    let (leader, session) = (4_000_001, 4_000_002);
    let real = places(&dir, me(), leader, session, "/usr/lib/trindle/bin/trindle", leader);
    assert!(compositor(me(), &real).is_some(), "the session's own compositor was not found");
    assert!(compositor(me() + 1, &real).is_none(), "another person's screen was shown the code");
    for (why, exe, parent) in [("started by the person", "/usr/lib/trindle/bin/trindle", 1), ("started by another program", "/usr/bin/sh", leader)] {
        let at = places(&dir, me(), leader, session, exe, parent);
        assert!(compositor(me(), &at).is_none(), "a compositor {why} was shown the code");
    }
    std::fs::write(&real.seat, "IS_SEAT0=1\n").unwrap();
    assert!(compositor(me(), &real).is_none(), "shown with nobody at the screen");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_compositors_socket_is_reached_only_itself_and_never_waited_on() {
    use std::os::fd::AsRawFd;
    let dir = crate::common::files::private_in(Path::new("/tmp"), "bt").unwrap();
    let _real = std::os::unix::net::UnixListener::bind(dir.join("wayland-1")).unwrap();
    assert!(super::shown::reach(&dir.join("wayland-1"), me()).is_some(), "the person's own socket was not reached");
    assert!(super::shown::reach(&dir.join("wayland-1"), me() + 1).is_none(), "a socket of someone else's was reached");
    std::os::unix::fs::symlink(dir.join("wayland-1"), dir.join("wayland-2")).unwrap();
    assert!(super::shown::reach(&dir.join("wayland-2"), me()).is_none(), "a link was followed");
    std::fs::write(dir.join("wayland-3"), "").unwrap();
    assert!(super::shown::reach(&dir.join("wayland-3"), me()).is_none());
    let full = std::os::unix::net::UnixListener::bind(dir.join("wayland-4")).unwrap();
    // SAFETY: the listening socket is held open for the call.
    assert_eq!(unsafe { libc::listen(full.as_raw_fd(), 0) }, 0);
    let mut queued = Vec::new();
    while let Some(s) = super::shown::reach(&dir.join("wayland-4"), me()) {
        queued.push(s);
        assert!(queued.len() < 64, "a queue of none took every connection");
    }
    let _ = std::fs::remove_dir_all(dir);
}

struct Device1;

#[zbus::interface(name = "org.bluez.Device1")]
impl Device1 {
    fn connect(&self) {}
}

struct OwnBus(std::process::Child, String, PathBuf);

impl OwnBus {
    fn with(refusals: bool, bonded: &[&str]) -> OwnBus {
        use std::io::BufRead;
        let dir = crate::common::files::private_in(Path::new("/tmp"), "bt").unwrap();
        let ours = Path::new(env!("CARGO_MANIFEST_DIR")).join("system/dbus/trindle-bluez.conf");
        std::fs::write(dir.join("shown.conf"), super::made::refusals(bonded.iter().copied())).unwrap();
        let conf = format!("<busconfig><type>custom</type><listen>unix:path={}</listen><auth>EXTERNAL</auth>\
            <policy context=\"default\"><allow user=\"*\"/><allow own=\"*\"/><allow send_destination=\"*\"/><allow receive_sender=\"*\"/></policy>\
            {}</busconfig>", dir.join("socket").display(),
            if refusals { format!("<include ignore_missing=\"yes\">/usr/share/dbus-1/system.d/bluetooth.conf</include><include>{}</include><include>{}</include>",
                                  ours.display(), dir.join("shown.conf").display()) } else { String::new() });
        std::fs::write(dir.join("bus.conf"), conf).unwrap();
        let mut child = std::process::Command::new("/usr/bin/dbus-daemon")
            .args(["--nofork", "--print-address=1", "--config-file"]).arg(dir.join("bus.conf"))
            .stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped())
            .spawn().expect("dbus-daemon could not be started, and this test checks nothing without a bus of its own");
        let mut address = String::new();
        std::io::BufReader::new(child.stdout.take().unwrap()).read_line(&mut address).unwrap();
        if !address.starts_with("unix:path=") {
            let mut said = String::new();
            let _ = std::io::Read::read_to_string(&mut child.stderr.take().unwrap(), &mut said);
            panic!("the test's bus gave no address of its own: {address}{said}");
        }
        OwnBus(child, address.trim().to_string(), dir)
    }
}

impl Drop for OwnBus {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
        let _ = std::fs::remove_dir_all(&self.2);
    }
}

#[test]
fn the_bus_refuses_everyone_but_root_pairing_and_the_adapters_settings_and_leaves_volume_open() {
    let bonded = DEVICE.replace("_01", "_02");
    let bus = OwnBus::with(true, &["AA:BB:CC:DD:EE:02"]);
    let _bluez = zbus::blocking::connection::Builder::address(bus.1.as_str()).unwrap()
        .name("org.bluez").unwrap().serve_at(DEVICE, Device1).unwrap().build().unwrap();
    let call = |args: &[String]| {
        let out = std::process::Command::new("/usr/bin/busctl").arg(format!("--address={}", bus.1)).args(["call", "org.bluez"]).args(args)
            .env("LC_ALL", "C").output().expect("busctl");
        (out.status.success(), String::from_utf8_lossy(&out.stderr).to_string())
    };
    let refused = |said: &str| said.contains("Access denied") || said.contains("Rejected send message");
    let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<String>>();
    let set = |path: &str, iface: &str, name: &str| words(&[path, "org.freedesktop.DBus.Properties", "Set", "ssv", iface, name, "b", "true"]);
    let mut shut = vec![
        words(&[DEVICE, "org.bluez.Device1", "Pair"]),
        words(&[DEVICE, "org.bluez.Device1", "CancelPairing"]),
        words(&["/org/bluez/hci0", "org.bluez.Adapter1", "RemoveDevice", "o", DEVICE]),
        words(&["/org/bluez", "org.bluez.AgentManager1", "RegisterAgent", "os", "/rival", "KeyboardDisplay"]),
        words(&["/org/bluez", "org.bluez.AgentManager1", "RequestDefaultAgent", "o", "/rival"]),
        words(&["/org/bluez/hci0", "org.bluez.AdminPolicySet1", "SetServiceAllowList", "as", "0"]),
        words(&["/org/bluez/hci0", "org.bluez.LEAdvertisingManager1", "RegisterAdvertisement", "oa{sv}", "/rival", "0"]),
        words(&["/org/bluez/hci0", "org.bluez.Adapter1", "SetDiscoveryFilter", "a{sv}", "1", "Discoverable", "b", "true"]),
    ];
    for adapter in ["/org/bluez/hci0", "/org/bluez/hci15"] {
        for name in ["Pairable", "Discoverable", "Powered", "Alias", "PairableTimeout"] {
            shut.push(set(adapter, "org.bluez.Adapter1", name));
        }
    }
    for device in [bonded.clone(), bonded.replace("hci0", "hci15")] {
        for name in ["Blocked", "Trusted", "WakeAllowed", "Alias"] {
            shut.push(set(&device, "org.bluez.Device1", name));
        }
    }
    for args in &shut {
        let (ok, said) = call(args);
        assert!(!ok && refused(&said), "{args:?} was not refused: {said}");
    }
    let (ok, said) = call(&words(&[DEVICE, "org.bluez.Device1", "Connect"]));
    assert!(ok, "connecting was refused: {said}");
    for looking in ["StartDiscovery", "StopDiscovery"] {
        let (_, said) = call(&words(&["/org/bluez/hci0", "org.bluez.Adapter1", looking]));
        assert!(!refused(&said), "{looking} was refused: {said}");
    }
    let transport = format!("{bonded}/sep1/fd0");
    for args in [set(&transport, "org.bluez.MediaTransport1", "Volume"), set(DEVICE, "org.bluez.Device1", "Trusted"), set(DEVICE, "org.bluez.Device1", "Blocked")] {
        let (_, said) = call(&args);
        assert!(!refused(&said), "{args:?} was refused: {said}");
    }
    let ours = include_str!("../../../system/dbus/trindle-bluez.conf");
    let denies = |head: &str| ours.split("<policy ").find(|p| p.starts_with(head)).map(|p| p.lines().filter(|l| l.contains("<deny")).collect::<Vec<_>>()).unwrap_or_default();
    let everyone = denies("context=\"default\"");
    assert!(everyone.len() > 20 && denies("group=\"bluetooth\"") == everyone, "the bluetooth group is refused less than everyone");
    assert!(!ours.contains("at_console"), "the person at the screen is refused by a console policy, which root logged in at a seat is held to too");
    assert!(ours.contains(&format!("<include ignore_missing=\"yes\">{}</include>", super::made::BUS_FILE)), "the refusals root shows for each paired device are not read");
    let system = std::fs::read_to_string("/usr/share/dbus-1/system.conf").unwrap_or_default();
    assert!(system.is_empty() || system.contains("<deny send_type=\"method_call\"/>"), "the system bus lets anyone call anyone, root's agent included");
    for (file, after) in super::made::bus_files(Path::new("/usr/share/dbus-1"), Path::new("/etc/dbus-1")) {
        assert_eq!(super::made::opened_by(&file, after), None, "this computer's bus is open past the refusals");
    }
}

#[test]
fn the_pairing_code_draws_only_pairs_the_table_holds() {
    use crate::toolkit::theme::{self, drawn};
    use crate::toolkit::ui::{App, Ui};
    drawn::none(drawn::in_every_look("the pairing code", 2, || {
        let mut ui = Ui::new(super::shown::Code("123456".into()).view(), theme::held());
        let mut pix = tiny_skia::Pixmap::new(640, 400).unwrap();
        ui.paint(&mut pix.as_mut(), 1.0);
    }));
}

#[test]
fn a_bus_open_past_the_refusals_or_an_adapter_beyond_them_is_found() {
    let dir = crate::common::files::private_temp("bt-bus").unwrap();
    let (shared, local) = (dir.join("share"), dir.join("etc"));
    for folder in [shared.join("system.d"), local.join("system.d")] {
        std::fs::create_dir_all(folder).unwrap();
    }
    let policy = |head: &str, rule: &str| format!("<busconfig><policy {head}>{rule}</policy></busconfig>");
    let bluez = "<allow send_destination=\"org.bluez\"/>";
    std::fs::write(shared.join("system.conf"), policy("context=\"default\"", "<deny send_type=\"method_call\"/><allow send_type=\"signal\"/>")
        + "<includedir>system.d</includedir><include ignore_missing=\"yes\">/etc/dbus-1/system-local.conf</include>").unwrap();
    std::fs::write(shared.join("system.d/bluetooth.conf"), policy("user=\"root\"", &format!("{bluez}<allow send_interface=\"org.bluez.Agent1\"/>"))
        + &policy("context=\"default\"", bluez) + &policy("group=\"bluetooth\"", bluez)).unwrap();
    std::fs::write(local.join("system.d/trindle-bluez.conf"), policy("context=\"default\"", bluez)).unwrap();
    std::fs::write(local.join("system.d/obex.conf"), policy("context=\"default\"", "<allow send_destination=\"org.bluez.obex\"/>")
        + &policy("at_console=\"true\"", "<allow send_destination=\"org.freedesktop.NetworkManager\" send_interface=\"org.freedesktop.DBus.Properties\"/>")).unwrap();
    let open = || super::made::bus_files(&shared, &local).into_iter().find_map(|(f, after)| super::made::opened_by(&f, after));
    assert_eq!(open(), None, "BlueZ's own file, Trindle's, or another service's, was taken for an opening");
    let read = super::made::bus_files(&shared, &local);
    assert!(read.iter().all(|(f, _)| !f.ends_with("trindle-bluez.conf")) && read.iter().any(|(f, after)| f.ends_with("etc/system.d/obex.conf") && *after == super::made::Read::After));
    let cases = [
        (true, "user=\"someone\"", bluez), (true, "context=\"mandatory\"", bluez), (true, "group=\"audio\"", bluez),
        (true, "at_console=\"true\"", bluez), (true, "at_console=\"true\"", "<allow send_interface=\"org.bluez.Agent1\"/>"),
        (true, "context=\"default\"", "<allow send_interface=\"org.bluez.Agent1\"/>"),
        (false, "context=\"default\"", bluez), (false, "group=\"bluetooth\"", bluez),
        (true, "at_console = 'true'", "<allow send_destination = 'org.bluez' />"),
        (true, "context=\"mandatory\"", "<allow send_type=\"method_call\"/>"),
        (true, "at_console=\"true\"", "<allow send_destination=\"*\"/>"),
        (true, "at_console=\"true\"", "<allow send_destination_prefix=\"org\"/>"),
        (true, "at_console=\"true\"", "<allow send_destination=\"&#111;rg.bluez\"/>"),
        (true, "at_console=\"true\"", "<allow send_path=\"/org/bluez/hci0\"/>"),
        (true, "at_console=\"true\"", "<allow send_destination=\"org.bluez\" send_interface=\"*\"/>"),
        (true, "context=\"default\"", "<allow send_interface=\"*\"/>"),
    ];
    for (shared_too, head, rule) in cases {
        for file in [shared.join("system.d/zz.conf"), local.join("system.d/aa.conf"), local.join("system-local.conf")] {
            std::fs::write(&file, policy(head, rule)).unwrap();
            assert_eq!(open().is_some(), shared_too || !file.starts_with(&shared), "{} {head} {rule}", file.display());
            std::fs::remove_file(&file).unwrap();
        }
    }
    for file in [local.join("system.d/bluetooth.conf"), local.join("system-local.conf")] {
        std::fs::write(&file, policy("context=\"default\"", bluez) + &policy("group=\"bluetooth\"", bluez)).unwrap();
        assert!(open().is_some(), "{} was taken as read before Trindle's", file.display());
        std::fs::remove_file(&file).unwrap();
    }
    for broken in ["<busconfig><policy context=\"default\">", "<!DOCTYPE b [<!ENTITY z \"org.bluez\">]><busconfig><policy at_console=\"true\"><allow send_destination=\"&z;\"/></policy></busconfig>",
                   "<busconfig><includedir>/var/tmp</includedir></busconfig>", "<busconfig><policy at_console=\"true\"><allow send_destination=\"org.bluez\" send_destination=\"x\"/></policy></busconfig>"] {
        std::fs::write(local.join("system.d/zz.conf"), broken).unwrap();
        assert!(open().is_some(), "{broken} was taken as shut");
    }
    std::fs::remove_file(local.join("system.d/zz.conf")).unwrap();
    assert_eq!(open(), None);
    std::fs::write(local.join("system.conf"), "<busconfig><include>/var/tmp/open.conf</include></busconfig>").unwrap();
    assert!(open().is_some(), "a file the administrator's system.conf pulls in was not seen");
    std::fs::remove_file(local.join("system.conf")).unwrap();
    assert!(super::made::exposed(["/org/bluez/hci0", "/org/bluez/hci16"].into_iter()).is_some(), "an adapter beyond hci15 counted");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn bluetoothd_reads_trindles_own_safe_settings() {
    let main = include_str!("../../../system/bluetooth/main.conf");
    let input = include_str!("../../../system/bluetooth/input.conf");
    let lines = |text: &str| text.lines().filter(|l| !l.starts_with('#')).map(String::from).collect::<Vec<_>>();
    assert_eq!(lines(main), ["[General]", "AlwaysPairable = false", "PairableTimeout = 180", "JustWorksRepairing = never"]);
    assert_eq!(lines(input), ["[General]", "ClassicBondedOnly = true", "UserspaceHID = true"]);
    assert!(input_safe(input) && input_safe("") && input_safe("[General]\n#UserspaceHID=false\n"));
    for off in ["ClassicBondedOnly = False", "UserspaceHID=false", "UserspaceHID = 0", "[Other]\nClassicBondedOnly=0"] {
        assert!(!input_safe(&format!("[General]\n{off}\n")), "{off} was taken as safe");
    }
    let drop_in = include_str!("../../../system/systemd/bluetooth-trindle.conf");
    for file in ["main.conf", "input.conf"] {
        assert!(drop_in.contains(&format!("BindReadOnlyPaths=/usr/lib/trindle/bluetooth/{file}:/etc/bluetooth/{file}\n")), "bluetoothd does not read Trindle's {file}");
    }
    assert_eq!(super::INPUT_CONF, "/usr/lib/trindle/bluetooth/input.conf");
    let files = include_str!("../../../tools/system-files.sh");
    for (from, to) in [("bluetooth/main.conf", "/usr/lib/trindle/bluetooth/main.conf"), ("bluetooth/input.conf", "/usr/lib/trindle/bluetooth/input.conf"),
                       ("systemd/bluetooth-trindle.conf", "/usr/lib/systemd/system/bluetooth.service.d/trindle.conf")] {
        assert!(files.contains(&format!("\"$here/system/{from}\" \"$dest{to}\"")), "{from} is not installed");
    }
    let postinst = include_str!("../../../tools/deb/postinst");
    let code: String = postinst.lines().filter(|l| !l.trim_start().starts_with('#')).collect::<Vec<_>>().join("\n");
    assert!(!code.contains("/etc/bluetooth"), "the package changes BlueZ's own files");
    for run in ["trindle-admin bt-bonds", "systemctl start trindle-bt-bonds.path"] {
        assert!(postinst.contains(run), "the package does not run: {run}");
    }
    let source = include_str!("../bluetooth.rs");
    let pairable = source.find("struct Pairable").unwrap();
    assert!(source[pairable..].contains("impl Drop for Pairable"), "Pairable is not put back off");
}

thread_local! {
    static BUS: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
    static SCREEN: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

pub(super) fn bus_for_test() -> Option<String> {
    BUS.with(|b| b.borrow().clone())
}

pub(super) fn screen_for_test() -> Option<Option<Box<dyn Show>>> {
    Some(SCREEN.with(std::cell::Cell::get).then(|| screen(true).0).flatten())
}

#[derive(Clone)]
struct Known {
    at: &'static str,
    name: &'static str,
    icon: &'static str,
    paired: bool,
    heard: bool,
    flags: Option<u8>,
    key: &'static str,
}

#[derive(Clone)]
struct Bluez {
    log: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    known: std::sync::Arc<std::sync::Mutex<Vec<Known>>>,
    kept: PathBuf,
    adapters: &'static [&'static str],
    blocked: std::sync::Arc<std::sync::Mutex<Vec<&'static str>>>,
}

fn path_of(at: &str) -> String {
    format!("/org/bluez/hci0/dev_{}", at.replace(':', "_"))
}

impl Bluez {
    fn note(&self, what: String) {
        self.log.lock().unwrap().push(what);
    }

    fn info(&self, at: &str) -> PathBuf {
        self.kept.join(ADAPTER).join(at).join("info")
    }

    fn keeps(&self, at: &str, key: &str) {
        std::fs::create_dir_all(self.info(at).parent().unwrap()).unwrap();
        std::fs::write(self.info(at), key).unwrap();
    }

    fn calls(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }
}

struct Manager(Bluez);

#[zbus::interface(name = "org.freedesktop.DBus.ObjectManager")]
impl Manager {
    fn get_managed_objects(&self) -> super::Objects {
        use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};
        let v = |value: Value| OwnedValue::try_from(value).unwrap();
        let mut all = super::Objects::new();
        for adapter in self.0.adapters {
            let props = std::collections::HashMap::from([("Address".to_string(), v(Value::from(ADAPTER)))]);
            all.insert(OwnedObjectPath::try_from(*adapter).unwrap(), std::collections::HashMap::from([(super::ADAPTER.to_string(), props)]));
        }
        for d in self.0.known.lock().unwrap().iter() {
            let mut props = std::collections::HashMap::from([
                ("Address".to_string(), v(Value::from(d.at))), ("Name".to_string(), v(Value::from(d.name))),
                ("Icon".to_string(), v(Value::from(d.icon))), ("Paired".to_string(), v(Value::from(d.paired))),
                ("Adapter".to_string(), v(Value::from(ObjectPath::try_from("/org/bluez/hci0").unwrap()))),
                ("Blocked".to_string(), v(Value::from(self.0.blocked.lock().unwrap().contains(&d.at)))), ("Trusted".to_string(), v(Value::from(false))),
            ]);
            if d.heard {
                props.insert("RSSI".into(), v(Value::from(-40i16)));
            }
            if let Some(flags) = d.flags {
                props.insert("AdvertisingFlags".into(), v(Value::from(vec![flags])));
            }
            all.insert(OwnedObjectPath::try_from(path_of(d.at)).unwrap(), std::collections::HashMap::from([(super::DEVICE.to_string(), props)]));
        }
        all
    }
}

struct Agents(Bluez);

#[zbus::interface(name = "org.bluez.AgentManager1")]
impl Agents {
    fn register_agent(&self, _agent: zbus::zvariant::OwnedObjectPath, _capability: String) {
        self.0.note("RegisterAgent".into());
    }

    fn unregister_agent(&self, _agent: zbus::zvariant::OwnedObjectPath) {
        self.0.note("UnregisterAgent".into());
    }
}

struct Adapter(Bluez);

#[zbus::interface(name = "org.bluez.Adapter1")]
impl Adapter {
    fn start_discovery(&self) {
        self.0.note("StartDiscovery".into());
    }

    fn stop_discovery(&self) {
        self.0.note("StopDiscovery".into());
    }

    fn remove_device(&self, device: zbus::zvariant::OwnedObjectPath) {
        let mut known = self.0.known.lock().unwrap();
        for d in known.iter_mut().filter(|d| path_of(d.at) == device.as_str()) {
            d.paired = false;
            let _ = std::fs::remove_dir_all(self.0.info(d.at).parent().unwrap());
            self.0.note(format!("RemoveDevice {}", d.at));
        }
    }

    #[zbus(property)]
    fn address(&self) -> String {
        ADAPTER.into()
    }

    #[zbus(property)]
    fn pairable(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn set_pairable(&mut self, on: bool) {
        self.0.note(format!("Pairable {on}"));
    }
}

struct Paired(Bluez, &'static str);

#[zbus::interface(name = "org.bluez.Device1")]
impl Paired {
    fn pair(&self) {
        self.0.note("Pair".into());
        let mut known = self.0.known.lock().unwrap();
        if let Some(d) = known.iter_mut().find(|d| d.at == self.1) {
            d.paired = true;
            self.0.keeps(d.at, d.key);
        }
    }

    fn cancel_pairing(&self) {
        self.0.note("CancelPairing".into());
    }

    #[zbus(property)]
    fn trusted(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn set_trusted(&mut self, on: bool) {
        self.0.note(format!("Trusted {on}"));
    }

    #[zbus(property)]
    fn blocked(&self) -> bool {
        self.0.blocked.lock().unwrap().contains(&self.1)
    }

    #[zbus(property)]
    fn set_blocked(&mut self, on: bool) {
        self.0.note(format!("Blocked {on} {}", self.1));
        self.0.blocked.lock().unwrap().retain(|at| *at != self.1 || on);
    }
}

fn bluez(stand: &super::super::stand_in::StandIn, known: Vec<Known>, adapters: &'static [&'static str]) -> (Bluez, OwnBus, zbus::blocking::Connection) {
    let bus = OwnBus::with(false, &[]);
    let fake = Bluez { log: Default::default(), known: std::sync::Arc::new(std::sync::Mutex::new(known.clone())), kept: stand.path("/var/lib/bluetooth"), adapters, blocked: Default::default() };
    for d in known.iter().filter(|d| d.paired) {
        fake.keeps(d.at, d.key);
    }
    let mut builder = zbus::blocking::connection::Builder::address(bus.1.as_str()).unwrap().name("org.bluez").unwrap()
        .serve_at("/", Manager(fake.clone())).unwrap().serve_at("/org/bluez", Agents(fake.clone())).unwrap()
        .serve_at("/org/bluez/hci0", Adapter(fake.clone())).unwrap();
    for d in &known {
        builder = builder.serve_at(path_of(d.at), Paired(fake.clone(), d.at)).unwrap();
    }
    let served = builder.build().unwrap();
    BUS.with(|b| *b.borrow_mut() = Some(bus.1.clone()));
    stand.write(&format!("/proc/{}/comm", std::process::id()), b"bluetoothd\n");
    (fake, bus, served)
}

const LINK_KEY: &str = "[LinkKey]\nKey=00112233445566778899AABBCCDDEEFF\nType=4\n";
const OTHER_KEY: &str = "[LinkKey]\nKey=FFEEDDCCBBAA99887766554433221100\nType=4\n";

#[test]
fn pairing_again_removes_nothing_until_every_check_passed() {
    let stand = super::super::stand_in::StandIn::all_well("bt-again");
    let keyboard = Known { at: AT, name: "Example Keyboard", icon: "input-keyboard", paired: true, heard: true, flags: None, key: LINK_KEY };
    let (fake, _bus, _served) = bluez(&stand, vec![keyboard.clone()], &["/org/bluez/hci0"]);
    let mut record = Record::new();
    assert!(record.keep_bond(bond_of(&fake.kept, ADAPTER, AT, true).unwrap()));
    let folder = stand.path(trindle_shared::hands_record::FOLDER);
    std::fs::create_dir_all(&folder).unwrap();
    root_keeps(&folder, &record);
    let mine = entry("/devices/virtual/misc/uhid/0005:046D:B342.0001/input/input20", AT, "046d", KEYS);
    let plugged = entry("/devices/platform/i8042/serio0/input/input3", "", "0001", KEYS);
    let cases = [
        ("a name the box did not show", "keyboard Other Keyboard", keyboard.clone(), &mine, true, crate::toolkit::t!("admin-bt-not-as-shown").to_string()),
        ("the only keyboard", "keyboard Example Keyboard", keyboard.clone(), &mine, true, crate::toolkit::t!("admin-bt-only-keyboard").to_string()),
        ("a keyboard BlueZ calls a device", "device Example Keyboard", Known { icon: "", ..keyboard.clone() }, &mine, true, crate::toolkit::t!("admin-bt-only-keyboard").to_string()),
        ("no screen for its code", "keyboard Example Keyboard", keyboard.clone(), &format!("{mine}\n{plugged}"), false, crate::toolkit::t!("admin-bt-no-screen").to_string()),
        ("not in pairing mode", "keyboard Example Keyboard", Known { heard: false, ..keyboard.clone() }, &format!("{mine}\n{plugged}"), true, crate::toolkit::t!("admin-bt-pairing-mode").to_string()),
    ];
    for (why, thing, device, list, shows, said) in cases {
        *fake.known.lock().unwrap() = vec![device];
        stand.write("/proc/bus/input/devices", list.as_bytes());
        SCREEN.with(|s| s.set(shows));
        fake.log.lock().unwrap().clear();
        assert_eq!(super::pair(me(), &format!("{AT} {thing}")), Err(said), "{why}");
        let calls = fake.calls();
        assert!(!calls.iter().any(|c| c.starts_with("RemoveDevice") || c == "Pair" || c.starts_with("Pairable")), "{why}: {calls:?}");
        assert_eq!(read_checked(&path_in(&folder, me()), me()).unwrap().bonds().count(), 1, "{why}: the bond went from the record");
    }
    assert!(!fake.calls().is_empty() && fake.calls().iter().all(|c| c.ends_with("Discovery")), "{:?}", fake.calls());
    SCREEN.with(|s| s.set(true));
    BUS.with(|b| b.borrow_mut().take());
}

#[test]
fn root_pairs_with_its_agent_alone_and_removes_every_bond_it_did_not_make() {
    let stand = super::super::stand_in::StandIn::all_well("bt-pair");
    let mouse = Known { at: AT, name: "Example Mouse", icon: "input-mouse", paired: false, heard: true, flags: None, key: LINK_KEY };
    let rival = Known { at: "11:22:33:44:55:66", name: "Rival", icon: "input-keyboard", paired: true, heard: true, flags: None, key: OTHER_KEY };
    let (fake, _bus, _served) = bluez(&stand, vec![mouse, rival], &["/org/bluez/hci0"]);
    stand.write("/var/lib/trindle/bluetooth/bonds", b"");
    super::pair(me(), &format!("{AT} mouse Example Mouse")).unwrap();
    let calls = fake.calls();
    let place = |c: &str| calls.iter().position(|x| x == c).unwrap_or_else(|| panic!("{c} not in {calls:?}"));
    assert!(place("RegisterAgent") < place("Pairable true") && place("Pairable true") < place("Pair") && place("Pair") < place("Pairable false"), "{calls:?}");
    assert!(place("Pairable false") < place("RemoveDevice 11:22:33:44:55:66"), "{calls:?}");
    assert!(place(&format!("Blocked false {AT}")) < place("Pair"), "a device a program blocked was not unblocked before pairing: {calls:?}");
    assert!(!calls.contains(&format!("RemoveDevice {AT}")) && calls.contains(&"Trusted true".to_string()), "{calls:?}");
    let list = std::fs::read_to_string(stand.path("/var/lib/trindle/bluetooth/bonds")).unwrap();
    let digest = keys_in(LINK_KEY).unwrap().digest;
    assert_eq!(list, format!("{AT} {digest} mouse br-edr made\n"));
    let kept = read_checked(&path_in(&stand.path(trindle_shared::hands_record::FOLDER), me()), me()).unwrap();
    assert_eq!(kept.bonds().map(|b| (b.address.as_str(), b.keys)).collect::<Vec<_>>(), [(AT, false)], "a mouse counted for more than its pointer");
    BUS.with(|b| b.borrow_mut().take());
}

#[test]
fn the_check_of_the_bonds_removes_every_bond_root_did_not_make() {
    let stand = super::super::stand_in::StandIn::all_well("bt-check");
    let keyboard = Known { at: AT, name: "Example Keyboard", icon: "input-keyboard", paired: true, heard: false, flags: None, key: LINK_KEY };
    let other = Known { at: "11:22:33:44:55:66", name: "Speaker", icon: "audio-headset", paired: true, heard: false, flags: None, key: OTHER_KEY };
    let (fake, bus, served) = bluez(&stand, vec![keyboard, other], &["/org/bluez/hci0"]);
    let folder = stand.path(trindle_shared::hands_record::FOLDER);
    std::fs::create_dir_all(&folder).unwrap();
    let mut record = Record::new();
    assert!(record.keep_bond(bond_of(&fake.kept, ADAPTER, AT, true).unwrap()));
    root_keeps(&folder, &record);
    let switch = stand.path("/dev/rfkill");
    stand.write("/dev/rfkill", b"");
    let path = std::ffi::CString::new(switch.as_os_str().as_encoded_bytes()).unwrap();
    let acl = trindle_shared::hands_record::reader_only(me());
    // SAFETY: whole C strings and a buffer held for the call.
    let listed = |path: &std::ffi::CString| unsafe { libc::getxattr(path.as_ptr(), c"system.posix_acl_access".as_ptr(), std::ptr::null_mut(), 0) } > 0;
    // SAFETY: as above.
    assert_eq!(unsafe { libc::setxattr(path.as_ptr(), c"system.posix_acl_access".as_ptr(), acl.as_ptr().cast(), acl.len(), 0) }, 0);
    assert!(listed(&path));
    let stamp = stand.path(trindle_shared::hands_record::CHECKED);
    super::bonds(&[]).unwrap();
    assert!(!listed(&path), "the radios' switch kept the access list the person was given");
    assert!(!fake.calls().iter().any(|c| c.starts_with("RemoveDevice")), "a bond from before root's list was removed: {:?}", fake.calls());
    let digest = keys_in(LINK_KEY).unwrap().digest;
    let list = stand.path("/var/lib/trindle/bluetooth/bonds");
    let mut first: Vec<String> = std::fs::read_to_string(&list).unwrap().lines().map(|l| l.split_once(' ').map_or(l, |(at, rest)| if at == AT { rest } else { at }).to_string()).collect();
    let mut want = vec![format!("{digest} keyboard br-edr kept"), "11:22:33:44:55:66".to_string()];
    first.sort();
    want.sort();
    assert_eq!(first, want, "the first list is not BlueZ's bonds as kept from before");
    assert!(std::fs::read_to_string(&list).unwrap().contains(" device br-edr kept\n"), "a headset was listed as more than a device");
    assert_eq!(read_checked(&path_in(&folder, me()), me()).unwrap().bonds().count(), 0, "a bond kept from before root's list counted");
    assert!(trindle_shared::hands_record::checked(&stamp, me()), "a check that put everything right was not said");
    std::fs::write(&list, format!("{AT} {digest} keyboard br-edr made\n")).unwrap();
    root_keeps(&folder, &record);
    fake.keeps("11:22:33:44:55:66", "[LinkKey]\nKey=0123456789ABCDEF0123456789ABCDEF\nType=4\n");
    super::bonds(&[]).unwrap();
    assert_eq!(fake.calls().iter().filter(|c| c.starts_with("RemoveDevice")).collect::<Vec<_>>(), ["RemoveDevice 11:22:33:44:55:66"], "a bond root's list does not hold stayed");
    assert_eq!(read_checked(&path_in(&folder, me()), me()).unwrap().bonds().count(), 1, "root's own bond went");
    let comm = format!("/proc/{}/comm", std::process::id());
    stand.write(&comm, b"impostor\n");
    assert!(super::bonds(&[]).is_err() && !stamp.exists(), "a check that could not tell BlueZ's settings let Bluetooth count");
    assert_eq!(read_checked(&path_in(&folder, me()), me()).unwrap().bonds().count(), 1, "a mark went for settings that could not be told");
    stand.write(&comm, b"bluetoothd\n");
    let blocked_file = stand.path(trindle_shared::hands_record::BONDED);
    std::fs::remove_file(&blocked_file).unwrap();
    stand.stuck(trindle_shared::hands_record::BONDED);
    assert!(super::bonds(&[]).is_err(), "a check that could not write what root shows was said to be done");
    assert!(!stamp.exists(), "Bluetooth counted after a check that failed");
    std::fs::remove_dir_all(&blocked_file).unwrap();
    fake.blocked.lock().unwrap().push(AT);
    super::bonds(&[]).unwrap();
    assert!(fake.calls().contains(&format!("Blocked false {AT}")) && fake.blocked.lock().unwrap().is_empty(), "a paired keyboard a program blocked stayed blocked: {:?}", fake.calls());
    {
        use std::os::unix::fs::PermissionsExt;
        let shown = |file: &str| (std::fs::read_to_string(stand.path(file)).unwrap(), std::fs::metadata(stand.path(file)).unwrap().permissions().mode() & 0o777);
        let folder = [super::made::SHOWN, "/"].concat();
        assert!(trindle_shared::hands_record::BONDED.starts_with(&folder) && super::made::BUS_FILE.starts_with(&folder));
        assert_eq!(shown(trindle_shared::hands_record::BONDED), (format!("{AT}\n"), 0o644), "root's bonds are not shown to the compositor");
        let (refused, mode) = shown(super::made::BUS_FILE);
        assert!(mode == 0o644 && refused.contains(&format!("send_path=\"{}\"", path_of(AT))) && !refused.contains(&path_of("11:22:33:44:55:66")), "the bus refuses settings at the wrong devices: {refused}");
        assert!(trindle_shared::hands_record::checked(&stamp, me()), "a check that put everything right again was not said");
        std::fs::write(&list, format!("{AT} {digest} device br-edr made\n")).unwrap();
        super::bonds(&[]).unwrap();
        assert_eq!(shown(trindle_shared::hands_record::BONDED).0, "", "a device not paired as a keyboard or mouse types at the screens");
        assert!(shown(super::made::BUS_FILE).0.contains(&path_of(AT)));
        std::fs::write(&list, format!("{AT} {digest} keyboard br-edr made\n")).unwrap();
    }
    drop((served, bus));
    let (_fake, _bus, _served) = bluez(&stand, vec![Known { at: AT, name: "Example Keyboard", icon: "input-keyboard", paired: true, heard: false, flags: None, key: LINK_KEY }],
                                         &["/org/bluez/hci0", "/org/bluez/hci16"]);
    super::bonds(&[]).unwrap();
    assert_eq!(read_checked(&path_in(&folder, me()), me()).unwrap().bonds().count(), 0, "a bond counted with an adapter beyond the bus file's refusals");
    BUS.with(|b| b.borrow_mut().take());
}

#[test]
fn a_setting_bluez_has_not_read_yet_is_not_taken_as_its_own() {
    assert_eq!(process_start("812 (blue) (th d) S 1 812 812 0 -1 4194560 1 2 3 4 5 6 7 8 20 0 1 0 4242 9 9"), Some(4242));
    assert_eq!(process_start("garbage"), None);
    let stand = super::super::stand_in::StandIn::all_well("bt-conf-read");
    assert_eq!(super::classic_applied(), None, "with no bus to ask, BlueZ's settings were taken as told");
    let empty = OwnBus::with(false, &[]);
    BUS.with(|b| *b.borrow_mut() = Some(empty.1.clone()));
    stand.write(super::INPUT_CONF, b"[General]\nClassicBondedOnly = false\n");
    assert_eq!(super::classic_applied(), Some(false), "with no BlueZ on the bus, Trindle's own file was not read");
    stand.write(super::INPUT_CONF, include_bytes!("../../../system/bluetooth/input.conf"));
    assert_eq!(super::classic_applied(), Some(true));
    let (_fake, _bus, _served) = bluez(&stand, Vec::new(), &["/org/bluez/hci0"]);
    let pid = std::process::id();
    stand.write("/proc/stat", b"cpu 1 2 3\nbtime 1000\n");
    // SAFETY: asks for a constant of the system; nothing is passed.
    let ticks = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as u64;
    stand.write(&format!("/proc/{pid}/stat"), format!("{pid} (bluetoothd) S 1 812 812 0 -1 4194560 1 2 3 4 5 6 7 8 20 0 1 0 {} 9 9", 10 * ticks).as_bytes());
    assert_eq!(super::classic_applied(), Some(true), "BlueZ with no input.conf of its own was not taken at its own safe defaults");
    stand.write("/proc/700/comm", b"bluetoothd\n");
    stand.write(&format!("/proc/700/{}/{}", "root", super::BLUEZ_INPUT_CONF), b"[General]\nUserspaceHID = false\n");
    let seen = format!("/proc/{pid}/{}/{}", "root", super::BLUEZ_INPUT_CONF);
    stand.write(&seen, b"[General]\nClassicBondedOnly = true\n");
    let conf = stand.path(&seen);
    let file = std::fs::File::options().write(true).open(&conf).unwrap();
    file.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1005)).unwrap();
    assert_eq!(super::classic_applied(), Some(true), "a setting BlueZ read as it started was not taken, or another process was read as BlueZ");
    file.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1020)).unwrap();
    assert_eq!(super::classic_applied(), Some(false), "a setting written after BlueZ started was taken as BlueZ's");
    stand.write(&seen, b"[General]\nUserspaceHID = false\n");
    std::fs::File::options().write(true).open(&conf).unwrap().set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1005)).unwrap();
    assert_eq!(super::classic_applied(), Some(false), "BlueZ taking keyboards through the kernel's own HID was taken as safe");
    std::fs::remove_file(&conf).unwrap();
    let path = std::ffi::CString::new(conf.as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: a whole C string held for the call.
    assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);
    assert_eq!(super::classic_applied(), None, "a pipe was read as BlueZ's settings");
    std::fs::remove_file(&conf).unwrap();
    std::os::unix::fs::symlink(stand.path(super::INPUT_CONF), &conf).unwrap();
    assert_eq!(super::classic_applied(), None, "a link was followed to BlueZ's settings");
    std::fs::remove_file(&conf).unwrap();
    stand.write(&seen, &vec![b'#'; 64 * 1024 + 1]);
    assert_eq!(super::classic_applied(), None, "settings too long to be BlueZ's were read");
    stand.write(&seen, b"[General]\n");
    stand.write(&format!("/proc/{pid}/comm"), b"impostor\n");
    assert_eq!(super::classic_applied(), None, "the bus's owner of BlueZ's name was read though it is not bluetoothd");
}

#[test]
fn root_lists_each_bond_with_its_kind_and_maker() {
    use super::made::Listed;
    let digest = "0".repeat(64);
    let made = Listed::read(&format!("{} {digest} keyboard br-edr made", AT.to_lowercase())).unwrap();
    assert_eq!((made.address.as_str(), made.kind.as_str(), made.classic, made.made), (AT, "keyboard", true, true));
    assert_eq!(made.text(), format!("{AT} {digest} keyboard br-edr made\n"));
    let older = Listed::read(&format!("{AT} {digest}")).unwrap();
    assert!(older.kind.is_empty() && !older.made && older.text() == format!("{AT} {digest}\n"));
    for bad in [format!("{AT} {digest} phone le made"), format!("{AT} {digest} keyboard le"), format!("{AT} 00 keyboard le made"),
                format!("nowhere {digest} mouse le made"), format!("{AT} {digest} mouse le made extra"), format!("{AT}  {digest}")] {
        assert_eq!(Listed::read(&bad), None, "{bad}");
    }
    let mouse = Listed { kind: "mouse".into(), classic: false, ..made.clone() };
    let device = Listed { kind: "device".into(), ..mouse.clone() };
    assert!(made.at_the_screen(true) && !made.at_the_screen(false), "an older keyboard typed at the screens while BlueZ took it unsafely");
    assert!(mouse.at_the_screen(false) && !device.at_the_screen(true) && !older.at_the_screen(true));
}

#[test]
fn every_bluetooth_input_and_link_starts_the_check() {
    let service = include_str!("../../../system/systemd/trindle-bt-bonds.service");
    assert!(service.lines().any(|l| l.strip_prefix("TimeoutStartSec=").and_then(|t| t.parse::<u32>().ok()).is_some_and(|t| t > 0 && t <= 300)), "a check that hangs holds the lock for good");
    assert!(trindle_shared::hands_record::CHECKED.starts_with("/run/"), "the stamp of a finished check outlives a start");
    let rules = include_str!("../../../system/udev/80-trindle-bluetooth.rules");
    let run = "RUN+=\"/usr/lib/trindle/libexec/trindle-admin bt-bonds\"";
    for start in ["ACTION==\"add\", SUBSYSTEM==\"input\", KERNEL==\"event*\", DEVPATH==\"/devices/virtual/misc/uhid/*\", ",
                  "ACTION==\"add\", SUBSYSTEM==\"input\", KERNEL==\"event*\", DEVPATH==\"*/bluetooth/hci*\", ",
                  "ACTION==\"add|remove\", SUBSYSTEM==\"bluetooth\", KERNEL==\"hci*:*\", "] {
        assert!(rules.lines().any(|l| l == format!("{start}{run}")), "the check does not start for: {start}");
    }
}

#[test]
fn the_pairing_code_is_one_floating_card_in_every_language() {
    use crate::common::{cut_window::unframed, over_screen, shipped_languages::{in_language, tags}};
    let view = || crate::toolkit::ui::App::view(&super::shown::Code("123456".into()));
    let wrong: Vec<String> = tags().iter().flat_map(|tag| in_language(tag, || unframed(view, over_screen::window_width(super::shown::wide("123456"))))).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
