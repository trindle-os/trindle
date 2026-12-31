// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! Keys and buttons as the person changed them (common/remap.rs), put in
//! the compositor's two doors, so each press is changed before anything
//! sees it: the shortcuts, the ring, the lock screen, every program. And
//! the keyboards and mice a program made in the kernel (uinput), which
//! type and play but are not the person's own unless the person allowed
//! them by maker and model, never by name.
//!
//! A changed press goes on as a made-up key or click would (virtual_input.rs),
//! with the same standing it came with: a real device's change is still the
//! person's own press. Before it is passed on, a Trindle window is told
//! which key was really pressed (`trindle_own_press_v1`'s `was`), so
//! Settings can choose a key by its being pressed.

use std::fmt::Write as _;
use std::collections::HashMap;
use std::path::PathBuf;

use smithay::backend::input::{ButtonState, Device, Event, InputBackend, InputEvent, KeyState, KeyboardKeyEvent, PointerButtonEvent};

use crate::remap::{Changer, Out, Table};
use crate::state::{Compose, Backend};
use crate::virtual_input::{Button, Key};

const MADE_BY_A_PROGRAM: &str = "/sys/devices/virtual/";

const UINPUT: &str = "/sys/devices/virtual/input/";

const UHID: &str = "/sys/devices/virtual/misc/uhid/";

const BUS_BLUETOOTH: &str = "0005";

const DEVICES: &str = "/sys/devices/";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Real,
    PointerOnly,
    Made,
}

pub fn standing(syspath: Option<&std::path::Path>) -> Standing {
    let open = uhid_open();
    standing_in(syspath, std::path::Path::new("/"), &|at| if open { None } else { paired(at) })
}

fn uhid_open() -> bool {
    static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let open = writable(std::path::Path::new(UHID_DEVICE));
    if open && !SAID.swap(true, std::sync::atomic::Ordering::Relaxed) {
        eprintln!("trindle-compose: {UHID_DEVICE} is writable by this session, so no Bluetooth device counts as the person's own");
    }
    open
}

fn bluetooth_device(syspath: &std::path::Path, open: bool) -> bool {
    by_bluetooth(syspath) && !(open && syspath.starts_with(UHID))
}

fn bluetooth_at_the_screen(syspath: &std::path::Path) -> bool {
    bluetooth_device(syspath, uhid_open()) && bonded(std::path::Path::new("/"), syspath, 0)
}

fn bonded(root: &std::path::Path, syspath: &std::path::Path, owner: u32) -> bool {
    use trindle_shared::hands_record::{bonded_in, checked, BONDED, CHECKED};
    let list = root.join(BONDED.trim_start_matches('/'));
    syspath.starts_with(UHID) && checked(&root.join(CHECKED.trim_start_matches('/')), owner)
        && address_of(root, syspath).is_some_and(|at| bonded_in(&list, owner).contains(&at))
}

const UHID_DEVICE: &str = "/dev/uhid";

fn writable(path: &std::path::Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(name) = std::ffi::CString::new(path.as_os_str().as_bytes()) else { return true };
    // SAFETY: name is a valid C string for the call.
    unsafe { libc::access(name.as_ptr(), libc::W_OK) == 0 }
}

fn standing_in(syspath: Option<&std::path::Path>, root: &std::path::Path, paired: &dyn Fn(&str) -> Option<bool>) -> Standing {
    let Some(p) = syspath else { return Standing::Real };
    if by_bluetooth(p) {
        return match address_of(root, p).filter(|_| p.starts_with(UHID)).and_then(|at| paired(&at)) {
            Some(true) => Standing::Real,
            Some(false) => Standing::PointerOnly,
            None => Standing::Made,
        };
    }
    if p.starts_with(MADE_BY_A_PROGRAM) { Standing::Made } else { Standing::Real }
}

fn paired(at: &str) -> Option<bool> {
    counted(crate::session::launch().greeter, at, &crate::own_helpers::paired)
}

fn counted(greeter: bool, at: &str, record: &dyn Fn(&str) -> Option<bool>) -> Option<bool> {
    if greeter { None } else { record(at) }
}

fn made_id(root: &std::path::Path, syspath: &std::path::Path) -> Option<String> {
    use std::io::Read;
    if !syspath.starts_with(UINPUT) || syspath.components().any(|c| c == std::path::Component::ParentDir) {
        return None;
    }
    let input = input_folder(syspath)?;
    let read = |name: &str| -> Option<String> {
        let mut text = String::new();
        std::fs::File::open(root.join(input.strip_prefix("/").ok()?).join("id").join(name)).ok()?.take(16).read_to_string(&mut text).ok()?;
        Some(text.trim().to_string())
    };
    trindle_shared::hands_record::made_id(&format!("{}:{}", read("vendor")?, read("product")?))
}

fn input_folder(syspath: &std::path::Path) -> Option<&std::path::Path> {
    syspath.ancestors().find(|a| a.file_name().and_then(|n| n.to_str())
        .and_then(|n| n.strip_prefix("input")).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())))
}

fn by_bluetooth(syspath: &std::path::Path) -> bool {
    if syspath.components().any(|c| c == std::path::Component::ParentDir) {
        return false;
    }
    if syspath.starts_with(MADE_BY_A_PROGRAM) {
        return syspath.strip_prefix(UHID).ok().and_then(|rest| rest.components().next()).and_then(|c| c.as_os_str().to_str()).is_some_and(on_bluetooth);
    }
    syspath.starts_with(DEVICES) && syspath.components().any(|c| c.as_os_str().to_str().is_some_and(on_bluetooth))
}

fn on_bluetooth(hid: &str) -> bool {
    let hex = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_hexdigit());
    let mut parts = hid.split(':');
    let (Some(bus), Some(maker), Some(rest), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    bus == BUS_BLUETOOTH && hex(maker) && rest.split_once('.').is_some_and(|(model, n)| hex(model) && hex(n))
}

fn address_of(root: &std::path::Path, syspath: &std::path::Path) -> Option<String> {
    use std::io::Read;
    let input = input_folder(syspath)?;
    let file = root.join(input.strip_prefix("/").ok()?).join("uniq");
    let mut text = String::new();
    std::fs::File::open(file).ok()?.take(64).read_to_string(&mut text).ok()?;
    trindle_shared::hands_record::address(text.trim())
}

const MOST_NAMES: usize = 64;

fn remember(names: &mut Vec<Seen>, seen: &Seen) -> bool {
    if names.contains(seen) {
        return false;
    }
    if names.len() >= MOST_NAMES {
        names.remove(names.iter().position(|s| s.made).unwrap_or(0));
    }
    names.push(seen.clone());
    true
}

#[derive(Clone, Debug, PartialEq)]
struct Seen {
    name: String,
    made: bool,
    id: Option<String>,
}

#[derive(Debug, Default)]
pub struct KeysChanged {
    changer: Changer,
    devices: HashMap<String, Seen>,
    names: Vec<Seen>,
    allowed: Vec<String>,
    paths: HashMap<String, PathBuf>,
    bluetooth: std::collections::HashSet<String>,
    pointer_only: std::collections::HashSet<String>,
    pub unmarked_bluetooth: bool,
    pub was: Option<u32>,
    pub from_a_program: bool,
}

fn table() -> Table {
    if crate::session::launch().greeter {
        crate::remap::for_login()
    } else {
        crate::remap::load().unwrap_or_default()
    }
}

pub fn sources() -> Vec<PathBuf> {
    let mut out = vec![crate::remap::file()];
    if let Some((file, _)) = crate::own_helpers::kept() {
        out.push(file);
    }
    out.push(PathBuf::from(trindle_shared::hands_record::CHECKED));
    out.push(PathBuf::from(trindle_shared::hands_record::BONDED));
    out
}

impl KeysChanged {
    pub fn load() -> KeysChanged {
        KeysChanged { changer: Changer::new(table()), allowed: crate::own_helpers::allowed_devices(), ..KeysChanged::default() }
    }

    pub fn arrived(&mut self, id: String, name: String, made: bool, made_id: Option<String>) {
        let seen = Seen { name: crate::remap::clean_name(&name), made, id: made_id };
        if remember(&mut self.names, &seen) {
            self.write_list();
        }
        self.devices.insert(id, seen);
    }

    pub fn left(&mut self, id: &str) {
        self.devices.remove(id);
        self.paths.remove(id);
        self.bluetooth.remove(id);
        self.pointer_only.remove(id);
    }

    fn judged_again(&mut self) {
        for (id, path) in &self.paths {
            if bluetooth_at_the_screen(path) { self.bluetooth.insert(id.clone()) } else { self.bluetooth.remove(id) };
            let stands = standing(Some(path));
            if let Some(seen) = self.devices.get_mut(id) {
                seen.made = stands == Standing::Made;
            }
            if stands == Standing::PointerOnly { self.pointer_only.insert(id.clone()) } else { self.pointer_only.remove(id) };
        }
    }

    fn write_list(&self) {
        let text: String = self.names.iter().fold(String::new(), |mut out, s| {
            let _ = writeln!(out, "{}\t{}\t{}", u8::from(s.made), s.id.as_deref().unwrap_or_default(), s.name);
            out
        });
        if let Err(e) = crate::files::write_whole(&crate::remap::devices_file(), text.as_bytes()) {
            tracing::warn!("the list of keyboards and mice for Settings was not written: {e}");
        }
    }

    pub(crate) fn not_allowed(&self, id: &str, key: bool) -> bool {
        (key && self.pointer_only.contains(id)) || self.devices.get(id).is_some_and(|s| s.made && !s.id.as_ref().is_some_and(|m| self.allowed.contains(m)))
    }

    pub fn plugged_in(&self, id: &str) -> bool {
        self.devices.get(id).is_some_and(|s| !s.made)
    }

    pub(crate) fn unmarked_bluetooth(&self, id: &str, key: bool) -> bool {
        self.bluetooth.contains(id) && ((key && self.pointer_only.contains(id)) || self.devices.get(id).is_some_and(|s| s.made))
    }

    fn name(&self, id: &str, fallback: String) -> String {
        self.devices.get(id).map(|s| s.name.clone()).unwrap_or_else(|| crate::remap::clean_name(&fallback))
    }
}

enum Came {
    Key { code: u32, down: bool, time: u32 },
    Button { code: u32, down: bool, time: u32 },
}

fn came<B: InputBackend>(event: &InputEvent<B>) -> Option<(Came, B::Device)> {
    Some(match event {
        InputEvent::Keyboard { event } => {
            let code = event.key_code().raw().checked_sub(8)?;
            (Came::Key { code, down: event.state() == KeyState::Pressed, time: event.time_msec() }, event.device())
        }
        InputEvent::PointerButton { event } => {
            let down = event.state() == ButtonState::Pressed;
            (Came::Button { code: event.button_code(), down, time: event.time_msec() }, event.device())
        }
        _ => return None,
    })
}

pub type Console = Option<i32>;

impl<BackendData: Backend> Compose<BackendData> {
    pub fn keys_reread(&mut self) {
        self.keys_changed.allowed = crate::own_helpers::allowed_devices();
        self.keys_changed.judged_again();
        let table = table();
        if self.keys_changed.changer.table() != &table {
            let outs = self.keys_changed.changer.set_table(table);
            self.play(outs);
        }
    }

    pub fn keys_device<B: InputBackend>(&mut self, event: &InputEvent<B>) {
        match event {
            InputEvent::DeviceAdded { device } => {
                let path = device.syspath();
                let stands = standing(path.as_deref());
                let made = stands == Standing::Made;
                if made {
                    tracing::info!(target: crate::capture::LOG, name = %device.name(), "a keyboard or mouse made by a program arrived");
                }
                let made_id = path.as_deref().and_then(|p| made_id(std::path::Path::new("/"), p));
                if let Some(path) = path {
                    if bluetooth_at_the_screen(&path) {
                        self.keys_changed.bluetooth.insert(device.id());
                    }
                    if stands == Standing::PointerOnly {
                        self.keys_changed.pointer_only.insert(device.id());
                    }
                    self.keys_changed.paths.insert(device.id(), path);
                }
                self.keys_changed.arrived(device.id(), device.name(), made, made_id);
            }
            InputEvent::DeviceRemoved { device } => self.keys_changed.left(&device.id()),
            _ => {}
        }
    }

    pub fn from_a_program_not_allowed<B: InputBackend>(&self, event: &InputEvent<B>) -> bool {
        let key = matches!(event, InputEvent::Keyboard { .. });
        crate::input_handler::sender(event).is_some_and(|d| self.keys_changed.not_allowed(&d.id(), key))
    }

    pub fn from_unmarked_bluetooth<B: InputBackend>(&self, event: &InputEvent<B>) -> bool {
        let key = matches!(event, InputEvent::Keyboard { .. });
        crate::input_handler::sender(event).is_some_and(|d| self.keys_changed.unmarked_bluetooth(&d.id(), key))
    }

    pub(crate) fn screen_first(&self) -> bool {
        self.is_locked() || crate::session::launch().greeter
    }

    pub fn by_a_program(&mut self, handle: impl FnOnce(&mut Self)) {
        self.by_a_program_from(false, handle);
    }

    pub fn by_a_program_from(&mut self, bluetooth: bool, handle: impl FnOnce(&mut Self)) {
        let before = std::mem::replace(&mut self.ring.by_hand, false);
        let was = std::mem::replace(&mut self.keys_changed.from_a_program, true);
        let was_bluetooth = std::mem::replace(&mut self.keys_changed.unmarked_bluetooth, bluetooth);
        handle(self);
        self.ring.by_hand = before;
        self.keys_changed.from_a_program = was;
        self.keys_changed.unmarked_bluetooth = was_bluetooth;
    }

    pub fn kept_from_a_program<B: InputBackend>(&self, event: &InputEvent<B>) -> bool {
        use smithay::backend::input::{TabletToolTipEvent, TabletToolTipState, TabletToolButtonEvent};
        if !self.keys_changed.from_a_program {
            return matches!(event, InputEvent::Keyboard { event } if event.state() == KeyState::Pressed) && self.key_kept_from_question();
        }
        let did = match event {
            InputEvent::Keyboard { event } if event.state() == KeyState::Pressed => {
                crate::virtual_input::Did::Key(Key { time: 0, code: 0, pressed: true })
            }
            InputEvent::PointerButton { event } if event.state() == ButtonState::Pressed => {
                crate::virtual_input::Did::Button(Button { time: 0, button: 0, pressed: true })
            }
            InputEvent::TouchDown { .. } => crate::virtual_input::Did::Button(Button { time: 0, button: 0, pressed: true }),
            InputEvent::TabletToolTip { event } if event.tip_state() == TabletToolTipState::Down => {
                crate::virtual_input::Did::Button(Button { time: 0, button: 0, pressed: true })
            }
            InputEvent::TabletToolButton { event } if event.button_state() == ButtonState::Pressed => {
                crate::virtual_input::Did::Button(Button { time: 0, button: 0, pressed: true })
            }
            _ => return false,
        };
        self.not_for_a_made_up_press(&did)
    }

    pub fn keys_before_scroll(&mut self) {
        let outs = self.keys_changed.changer.other();
        if !outs.is_empty() {
            self.play(outs);
        }
    }

    pub fn through_table<B: InputBackend>(&mut self, event: &InputEvent<B>) -> Option<Console> {
        let (came, device) = came(event)?;
        if self.keys_changed.changer.idle() {
            return None;
        }
        self.keys_changed.changer.guarded = self.screen_first();
        let name = self.keys_changed.name(&device.id(), device.name());
        let (code, down, time) = match came {
            Came::Key { code, down, time } | Came::Button { code, down, time } => (code, down, time),
        };
        let outs = self.keys_changed.changer.press(&name, code, down, time);
        if outs == [Out::Itself] {
            return None;
        }
        let itself = match came {
            Came::Key { .. } => Pass::Key { code, down, time },
            Came::Button { .. } => Pass::Button { code, down, time },
        };
        Some(self.play_with(outs, Some(itself), time, code))
    }

    fn play(&mut self, outs: Vec<Out>) -> Console {
        let time = self.clock.now().as_millis();
        self.play_with(outs, None, time, 0)
    }

    fn play_with(&mut self, outs: Vec<Out>, itself: Option<Pass>, time: u32, real: u32) -> Console {
        let mut console = None;
        for out in outs {
            let pass = match out {
                Out::Itself => match itself {
                    Some(p) => p,
                    None => continue,
                },
                Out::Down(code) | Out::Up(code) => {
                    let down = matches!(out, Out::Down(_));
                    if crate::remap::is_button(code) { Pass::Button { code, down, time } } else { Pass::Key { code, down, time } }
                }
            };
            self.keys_changed.was = (out != Out::Itself && real != 0).then_some(real);
            match pass {
                Pass::Key { code, down, time } => {
                    if let Some(vt) = self.changed_key(Key { time, code, pressed: down }) {
                        console = Some(vt);
                    }
                }
                Pass::Button { code, down, time } => self.changed_button(Button { time, button: code, pressed: down }),
            }
            self.keys_changed.was = None;
        }
        console
    }
}

#[derive(Clone, Copy)]
enum Pass {
    Key { code: u32, down: bool, time: u32 },
    Button { code: u32, down: bool, time: u32 },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rig::{alone, kept_ring::beat, Rig, KEY_A, KEY_F5};
    use crate::state::ClientState;

    #[test]
    fn names_of_devices_a_program_made_cannot_grow_the_list_for_ever() {
        let mut names = Vec::new();
        remember(&mut names, &Seen { name: "Real Keyboard".into(), made: false, id: None });
        for n in 0..(MOST_NAMES * 3) {
            remember(&mut names, &Seen { name: format!("made up {n}"), made: true, id: None });
        }
        assert_eq!(names.len(), MOST_NAMES);
        assert!(names.iter().any(|s| s.name == "Real Keyboard"), "a plugged-in keyboard was pushed out by made-up ones");
    }

    const CAPS: u32 = 58;
    const ESC: u32 = 1;
    const CTRL: u32 = 29;
    const C: u32 = 46;
    const B: u32 = 48;
    const LEFT: u32 = 0x110;
    const RIGHT: u32 = 0x111;

    #[test]
    fn a_bluetooth_device_counts_only_through_bluez_and_a_bond_roots_record_holds() {
        use std::path::Path;
        let root = crate::files::private_temp("bluetooth-hands").unwrap();
        let uhid = "/sys/devices/virtual/misc/uhid/0005:046D:B023.0007/input/input42/event20";
        let classic = "/sys/devices/pci0000:00/0000:00:14.0/usb1/1-10/1-10:1.0/bluetooth/hci0/hci0:256/0005:05AC:024F.000A/input/input7/mouse2";
        let uinput = "/sys/devices/virtual/input/input44/event22";
        for (path, at) in [(uhid, "aa:bb:cc:dd:ee:ff"), (classic, "aa:bb:cc:dd:ee:ff"), (uinput, "aa:bb:cc:dd:ee:ff")] {
            let input = root.join(Path::new(path).parent().unwrap().strip_prefix("/").unwrap());
            std::fs::create_dir_all(&input).unwrap();
            std::fs::write(input.join("uniq"), format!("{at}\n")).unwrap();
        }
        let none = |_: &str| None;
        let keys = |at: &str| (at == "AA:BB:CC:DD:EE:FF").then_some(true);
        let pointer = |at: &str| (at == "AA:BB:CC:DD:EE:FF").then_some(false);
        assert_eq!(standing_in(Some(Path::new(uhid)), &root, &none), Standing::Made, "a Bluetooth device root's record does not hold counted");
        assert_eq!(standing_in(Some(Path::new(uhid)), &root, &keys), Standing::Real);
        assert_eq!(standing_in(Some(Path::new(uhid)), &root, &pointer), Standing::PointerOnly, "a mouse paired with nothing typed counted whole");
        assert_eq!(standing_in(Some(Path::new(classic)), &root, &keys), Standing::Made, "a device the kernel made under the adapter counted");
        assert_eq!(standing_in(Some(Path::new(uinput)), &root, &keys), Standing::Made, "a /dev/uinput device with a marked address counted");
        assert_eq!(standing_in(Some(Path::new("/sys/devices/virtual/misc/uhid/0005:046D:B023.0008/input/input43/event21")), &root, &|_| Some(true)), Standing::Made);
        assert_eq!(standing_in(Some(Path::new("/sys/devices/pci0000:00/0000:00:14.0/usb1/1-2/input/input5/event5")), &root, &none), Standing::Real);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn only_a_bluetooth_device_root_bonded_types_at_the_screen() {
        use std::os::unix::fs::PermissionsExt;
        use std::path::Path;
        let root = crate::files::private_temp("bluetooth-bonded").unwrap();
        // SAFETY: asks the kernel for this process's own user id. It reads nothing and cannot fail.
        let me = unsafe { libc::geteuid() };
        let paired = "/sys/devices/virtual/misc/uhid/0005:046D:B023.0007/input/input42/event20";
        let stranger = "/sys/devices/virtual/misc/uhid/0005:046D:B023.0008/input/input43/event21";
        for (path, at) in [(paired, "aa:bb:cc:dd:ee:ff"), (stranger, "11:22:33:44:55:66")] {
            let input = root.join(Path::new(path).parent().unwrap().strip_prefix("/").unwrap());
            std::fs::create_dir_all(&input).unwrap();
            std::fs::write(input.join("uniq"), format!("{at}\n")).unwrap();
        }
        assert!(!bonded(&root, Path::new(paired), me), "a device counted with no list of root's");
        let list = root.join(trindle_shared::hands_record::BONDED.trim_start_matches('/'));
        std::fs::create_dir_all(list.parent().unwrap()).unwrap();
        std::fs::write(&list, "AA:BB:CC:DD:EE:FF\n").unwrap();
        std::fs::set_permissions(&list, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(!bonded(&root, Path::new(paired), me), "a device typed at the screen with no finished check of root's");
        let stamp = root.join(trindle_shared::hands_record::CHECKED.trim_start_matches('/'));
        std::fs::create_dir_all(stamp.parent().unwrap()).unwrap();
        std::fs::write(&stamp, "").unwrap();
        std::fs::set_permissions(&stamp, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(bonded(&root, Path::new(paired), me));
        let kernel = "/sys/devices/pci0000:00/0000:00:14.0/usb1/1-10/1-10:1.0/bluetooth/hci0/hci0:256/0005:046D:B342.0002/input/input21/event8";
        let input = root.join(Path::new(kernel).parent().unwrap().strip_prefix("/").unwrap());
        std::fs::create_dir_all(&input).unwrap();
        std::fs::write(input.join("uniq"), "aa:bb:cc:dd:ee:ff\n").unwrap();
        assert!(!bonded(&root, Path::new(kernel), me), "a device the kernel's own HID made typed at the screen");
        assert!(!bonded(&root, Path::new(stranger), me), "a Bluetooth device root's pairing did not bond typed at the screen");
        assert!(!bonded(&root, Path::new(paired), me + 1), "a list root does not keep was read");
        let source = include_str!("keys_changed.rs");
        let fn_body = |name: &str| &source[source.find(name).unwrap()..][..600];
        assert!(fn_body("InputEvent::DeviceAdded { device } =>").contains("if bluetooth_at_the_screen(&path) {"), "a device is taken for Bluetooth without root's list");
        assert!(fn_body("fn judged_again(&mut self)").contains("if bluetooth_at_the_screen(path) {"), "a bond that went still types at the screen");
        assert!(sources().contains(&std::path::PathBuf::from(trindle_shared::hands_record::BONDED)), "root's list is not watched");
        assert!(sources().contains(&Path::new(trindle_shared::hands_record::CHECKED).to_path_buf()), "root's finished check is not watched");
        let _ = std::fs::remove_dir_all(root);
    }
    #[test]
    fn at_the_login_screen_no_bluetooth_device_counts() {
        let keys = |_: &str| Some(true);
        assert_eq!(counted(true, "AA:BB:CC:DD:EE:FF", &keys), None, "a Bluetooth device counted at the login screen");
        assert_eq!(counted(false, "AA:BB:CC:DD:EE:FF", &keys), Some(true));
        let source = include_str!("input_handler/devices.rs");
        assert!(source.contains("!(bluetooth && self.screen_first())"), "an unmarked Bluetooth keyboard cannot type at the login screen");
    }

    #[test]
    fn a_device_the_session_may_write_is_seen_as_writable() {
        use std::os::unix::fs::PermissionsExt;
        let dir = crate::files::private_temp("uhid").unwrap();
        let file = dir.join("uhid");
        std::fs::write(&file, "").unwrap();
        assert!(writable(&file), "a device the session may write was taken as root's alone");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o400)).unwrap();
        // SAFETY: asks the kernel for this process's own user id.
        if unsafe { libc::geteuid() } != 0 {
            assert!(!writable(&file));
        }
        assert!(!writable(&dir.join("missing")));
        let source = include_str!("keys_changed.rs");
        assert!(source.contains("standing_in(syspath, std::path::Path::new(\"/\"), &|at| if open { None } else { paired(at) })"), "no Bluetooth mark is refused while the device is open");
        let made = std::path::Path::new("/sys/devices/virtual/misc/uhid/0005:046D:B342.0001/input/input20/event7");
        assert!(bluetooth_device(made, false));
        assert!(!bluetooth_device(made, true), "a node any program could make passed as an unmarked Bluetooth device");
        let kernel = std::path::Path::new("/sys/devices/pci0000:00/0000:00:14.0/usb1/1-10/1-10:1.0/bluetooth/hci0/hci0:256/0005:046D:B342.0002/input/input21/event8");
        assert!(bluetooth_device(kernel, true), "a device the kernel makes was taken for a program's");
        let code = &source[..source.find("#[cfg(test)]\nmod tests").unwrap()];
        let body = |name: &str| code[code.find(name).unwrap()..].split("\n}\n").next().unwrap().to_string();
        assert!(body("fn standing(").contains("let open = uhid_open();") && body("fn bluetooth_at_the_screen(").contains("bluetooth_device(syspath, uhid_open())"), "a device is not asked about at each device");
        let asked = body("fn uhid_open()");
        assert!(asked.contains("writable(std::path::Path::new(UHID_DEVICE))") && !asked.contains("Once") && !asked.contains("static OPEN"), "whether the device is open was kept from an earlier answer");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_made_device_is_allowed_by_maker_and_model_never_by_name() {
        use std::path::Path;
        let root = crate::files::private_temp("made-ids").unwrap();
        let uinput = "/sys/devices/virtual/input/input23/event20";
        let uhid = "/sys/devices/virtual/misc/uhid/0005:0FAC:0ADE.0007/input/input42/event21";
        for path in [uinput, uhid] {
            let id = root.join(Path::new(path).parent().unwrap().strip_prefix("/").unwrap()).join("id");
            std::fs::create_dir_all(&id).unwrap();
            std::fs::write(id.join("vendor"), "0fac\n").unwrap();
            std::fs::write(id.join("product"), "0ade\n").unwrap();
        }
        assert_eq!(made_id(&root, Path::new(uinput)).as_deref(), Some("0FAC:0ADE"));
        assert_eq!(made_id(&root, Path::new(uhid)), None, "a Bluetooth device could be allowed as a made one");
        let mut keys = KeysChanged::default();
        keys.arrived("made".into(), "keyd virtual keyboard".into(), true, made_id(&root, Path::new(uinput)));
        keys.arrived("bluetooth".into(), "keyd virtual keyboard".into(), true, None);
        keys.arrived("real".into(), "AT Translated Set 2 keyboard".into(), false, None);
        assert!(keys.not_allowed("made", true) && !keys.not_allowed("real", true) && !keys.not_allowed("unknown", true));
        keys.allowed = vec!["keyd virtual keyboard".into()];
        assert!(keys.not_allowed("made", true), "a device was allowed by its name");
        keys.allowed = vec!["0FAC:0ADE".into()];
        assert!(!keys.not_allowed("made", true), "a device allowed by maker and model was still not the person's");
        assert!(keys.not_allowed("bluetooth", true), "a Bluetooth keyboard named like keyd was allowed");
        keys.bluetooth.insert("mouse".into());
        keys.pointer_only.insert("mouse".into());
        keys.arrived("mouse".into(), "Mouse".into(), false, None);
        assert!(!keys.not_allowed("mouse", false) && keys.not_allowed("mouse", true));
        assert!(!keys.unmarked_bluetooth("mouse", false) && keys.unmarked_bluetooth("mouse", true), "its keys could not answer the password box");
        keys.left("made");
        assert!(keys.names.iter().any(|s| s.made && s.name == "keyd virtual keyboard"));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_device_is_made_by_a_program_only_under_the_kernels_own_folder_for_them() {
        use std::path::Path;
        let made = |at: Option<&Path>| standing(at) == Standing::Made;
        assert!(made(Some(Path::new("/sys/devices/virtual/input/input23/event20"))));
        assert!(!made(Some(Path::new("/sys/devices/pci0000:00/0000:00:14.0/usb1/1-2/input/input5/event5"))));
        assert!(!made(Some(Path::new("/sys/devices/virtualx/input/input1"))));
        assert!(!made(None));
        assert!(made(Some(Path::new("/sys/devices/virtual/misc/uhid/0005:046D:B023.0007/input/input42/event20"))));
        assert!(made(Some(Path::new("/sys/devices/virtual/misc/uhid/0003:046D:C52B.0003/input/input9/event9"))));
        assert!(made(Some(Path::new("/sys/devices/virtual/misc/uhid/0005:046D/input/input9/event9"))));
        assert!(made(Some(Path::new("/sys/devices/virtual/misc/uhid/0005:046D:B023/input/input9/event9"))));
        assert!(made(Some(Path::new("/sys/devices/virtual/misc/uhid/0005:046D:B023.0007:1/input/event9"))));
        assert!(made(Some(Path::new("/sys/devices/virtual/misc/uhid/0005:XY:B023.0007/input/event9"))));
        assert!(made(Some(Path::new("/sys/devices/virtual/misc/uhid/../../input/0005:046D:B023.0007/event9"))));
        assert!(made(Some(Path::new("/sys/devices/virtual/input/0005:046D:B023.0007/event9"))));
    }

    #[test]
    fn a_changed_key_reaches_the_window_as_its_new_key_still_the_persons_own_with_the_real_key_said() {
        alone("keys_changed::tests::a_changed_key_reaches_the_window_as_its_new_key_still_the_persons_own_with_the_real_key_said", |dir| {
            let mut rig = Rig::new(dir);
            let app = rig.join(ClientState::default());
            rig.window_called(app, "org.example.Notes");
            rig.onto_the_window_in_front();
            rig.named_first(app);
            rig.change_keys("Caps Lock = Escape\nA = Ctrl+C\nF5 = Left Button\nRight Button = B\nInsert = Nothing\n");
            rig.key_by_hand(CAPS);
            assert_eq!(rig.pressed(app).last(), Some(&ESC), "Caps Lock did not become Escape");
            assert_eq!(rig.sent(app).pressed_was.last(), Some(&Some(CAPS)), "the real key was not said");
            assert_eq!(rig.named_first(app), [true, true], "a changed key of a real keyboard was not the person's own");
            let before = rig.pressed(app).len();
            rig.key_by_hand(KEY_A);
            assert_eq!(&rig.pressed(app)[before..], [CTRL, C]);
            assert_eq!(&rig.sent(app).pressed_was[before..], [Some(KEY_A), Some(KEY_A)]);
            assert!(rig.state.seat.get_keyboard().unwrap().pressed_keys().is_empty(), "a key was left held");
            let clicks = rig.sent(app).clicked.len();
            rig.key_by_hand(KEY_F5);
            assert_eq!(&rig.sent(app).clicked[clicks..], [LEFT]);
            assert_eq!(rig.sent(app).clicked_was.last(), Some(&Some(KEY_F5)));
            rig.button_by_hand(RIGHT);
            assert_eq!(rig.pressed(app).last(), Some(&B), "the right button did not become B");
            assert_eq!(rig.sent(app).pressed_was.last(), Some(&Some(RIGHT)));
            let before = rig.pressed(app).len();
            rig.key_by_hand(110);
            assert_eq!(rig.pressed(app).len(), before, "a key changed to nothing was passed on");
            rig.key_by_hand(B);
            assert_eq!(rig.pressed(app).last(), Some(&B));
            assert_eq!(rig.sent(app).pressed_was.last(), Some(&None));
            rig.change_keys("F5 = H, I\nCaps Lock = Escape tapped, Ctrl held\n");
            let before = rig.pressed(app).len();
            rig.key_by_hand(KEY_F5);
            assert_eq!(&rig.pressed(app)[before..], [35, 23]);
            rig.key_by_hand(CAPS);
            assert_eq!(rig.pressed(app).last(), Some(&ESC), "Caps Lock tapped was not Escape");
            let before = rig.pressed(app).len();
            rig.key_by_hand_only(CAPS, true);
            rig.key_by_hand(KEY_A);
            rig.key_by_hand_only(CAPS, false);
            assert_eq!(&rig.pressed(app)[before..], [CTRL, KEY_A], "Caps Lock held with A was not Ctrl and A");
            let before = rig.pressed(app).len();
            rig.key_held_by_hand(CAPS, 900);
            assert_eq!(rig.pressed(app).len(), before, "Caps Lock held alone a long while did something");
            rig.change_keys("A = Ctrl+C\n");
            rig.key_by_hand_only(KEY_A, true);
            assert_eq!(rig.state.seat.get_keyboard().unwrap().pressed_keys().len(), 2);
            rig.change_keys("");
            assert!(rig.state.seat.get_keyboard().unwrap().pressed_keys().is_empty(), "Ctrl and C were left held when the table changed");
            rig.key_by_hand_only(KEY_A, false);
            rig.key_by_hand(KEY_A);
            assert_eq!(rig.pressed(app).last(), Some(&KEY_A), "with no changes A was not A");
        });
    }

    #[test]
    fn under_the_screen_lock_the_keys_that_send_a_password_are_left_as_they_are() {
        use crate::virtual_input::{Key, Virtual};
        alone("keys_changed::tests::under_the_screen_lock_the_keys_that_send_a_password_are_left_as_they_are", |dir| {
            let mut rig = Rig::new(dir);
            rig.change_keys("Enter = A\nBackspace = Nothing\nB = Nothing\nCaps Lock = Escape\n");
            let press = |rig: &mut Rig, code: u32, pressed: bool| {
                let event = InputEvent::<Virtual>::Keyboard { event: Key { time: 1, code, pressed } };
                rig.state.through_table(&event).is_some()
            };
            assert!(press(&mut rig, 28, true) && press(&mut rig, 28, false));
            assert!(press(&mut rig, B, true) && press(&mut rig, B, false));
            rig.state.lock_for_rig();
            for code in [28, 14, B] {
                assert!(!press(&mut rig, code, true), "key {code} was changed under the lock");
                assert!(!press(&mut rig, code, false));
            }
            assert!(press(&mut rig, CAPS, true) && press(&mut rig, CAPS, false));
        });
    }

    #[test]
    fn an_unmarked_bluetooth_keyboard_answers_the_password_box_and_nothing_else() {
        alone("keys_changed::tests::an_unmarked_bluetooth_keyboard_answers_the_password_box_and_nothing_else", |dir| {
            use crate::person_only as only;
            let mut rig = Rig::new(dir);
            let app = rig.join(ClientState::default());
            rig.window_called(app, "org.example.Notes");
            rig.onto_the_window_in_front();
            rig.named_first(app);
            rig.key_by_unmarked_bluetooth(KEY_A);
            assert_eq!(rig.pressed(app).last(), Some(&KEY_A), "the keyboard could not type");
            assert_eq!(rig.named_first(app), [false; 2], "its key was named as the person's own");
            let mut ring = rig.kept_ring();
            beat(&mut ring.pulse);
            let question = rig.panel(ring.who, crate::trusted::QUESTION);
            let before = rig.pressed(ring.who).len();
            rig.key_by_unmarked_bluetooth(KEY_A);
            assert_eq!(rig.pressed(ring.who).len(), before + 1, "it could not type the password");
            let clicks = rig.sent(ring.who).clicked.len();
            let (x, y) = rig.middle;
            rig.click_by_unmarked_bluetooth(x, y);
            assert_eq!(rig.sent(ring.who).clicked.len(), clicks + 1, "its mouse could not press the box's button");
            rig.put_away(&question);
            for name in only::ASKED_BY_TRINDLE.into_iter().filter(|n| *n != crate::trusted::QUESTION) {
                beat(&mut ring.pulse);
                let other = rig.panel(ring.who, name);
                let before = rig.pressed(ring.who).len();
                rig.key_by_unmarked_bluetooth(KEY_A);
                assert_eq!(rig.pressed(ring.who).len(), before, "{name}: it typed into another question");
                rig.put_away(&other);
            }
            beat(&mut ring.pulse);
            let question = rig.panel(ring.who, crate::trusted::QUESTION);
            let permissions = rig.join(ClientState::default());
            let asking = rig.panel(permissions, only::PERMISSIONS);
            let before = (rig.pressed(ring.who).len(), rig.pressed(permissions).len());
            rig.key_by_unmarked_bluetooth(KEY_A);
            assert_eq!((rig.pressed(ring.who).len(), rig.pressed(permissions).len()), before, "it typed while another question was out");
            rig.put_away(&asking);
            rig.put_away(&question);
            beat(&mut ring.pulse);
            let question = rig.panel(ring.who, crate::trusted::QUESTION);
            let before = rig.pressed(ring.who).len();
            rig.key_by_a_program(KEY_A);
            assert_eq!(rig.pressed(ring.who).len(), before, "a program's keyboard typed into the password box");
            rig.put_away(&question);
        });
    }

    #[test]
    fn a_keyboard_a_program_made_types_and_clicks_but_never_into_a_question() {
        alone("keys_changed::tests::a_keyboard_a_program_made_types_and_clicks_but_never_into_a_question", |dir| {
            use crate::person_only as only;
            let mut rig = Rig::new(dir);
            let app = rig.join(ClientState::default());
            rig.window_called(app, "org.example.Notes");
            rig.onto_the_window_in_front();
            rig.named_first(app);
            rig.key_by_a_program(KEY_A);
            assert_eq!(rig.pressed(app).last(), Some(&KEY_A), "a program's keyboard could not type");
            let clicks = rig.sent(app).clicked.len();
            rig.click_by_a_program();
            assert_eq!(rig.sent(app).clicked.len(), clicks + 1, "a program's mouse could not click");
            assert_eq!(rig.named_first(app), [false; 4], "a program's key or click was named as the person's own");
            rig.change_keys("A = B\n");
            rig.key_by_a_program(KEY_A);
            assert_eq!(rig.pressed(app).last(), Some(&B));
            assert_eq!(rig.named_first(app), [false; 2]);
            rig.change_keys("");
            let mut ring = rig.kept_ring();
            for name in only::ASKED_BY_TRINDLE {
                beat(&mut ring.pulse);
                let question = rig.panel(ring.who, name);
                let before = rig.pressed(ring.who).len();
                rig.key_by_a_program(KEY_A);
                assert_eq!(rig.pressed(ring.who).len(), before, "{name}: a program's keyboard typed into it");
                rig.key_by_hand(KEY_A);
                assert_eq!(rig.pressed(ring.who).len(), before + 1, "{name}: the person's own key did not reach it");
                rig.put_away(&question);
            }
            for name in only::WINDOWS {
                let asker = rig.join(ClientState::default());
                rig.window_called(asker, name);
                rig.onto_the_window_in_front();
                let (keys, clicks) = (rig.pressed(asker).len(), rig.sent(asker).clicked.len());
                rig.key_by_a_program(KEY_A);
                rig.click_by_a_program();
                assert_eq!(rig.pressed(asker).len(), keys, "{name}: a program's keyboard typed into it");
                assert_eq!(rig.sent(asker).clicked.len(), clicks, "{name}: a program's mouse clicked in it");
                rig.key_by_hand(KEY_A);
                assert_eq!(rig.pressed(asker).len(), keys + 1, "{name}: the person's own key did not reach it");
            }
        });
    }
}
