//! Files a boxed app picked with the chooser, handed to it through the document portal (store::boxed::docs).

use std::collections::HashMap;
use std::os::fd::{AsFd, OwnedFd};
use std::path::Path;

use zbus::zvariant::{Fd, OwnedValue};

use super::file_chooser::Mode;
use crate::store::boxed::docs::{self, DOCUMENTS, DOCUMENTS_PATH, WAIT};

const MOST: usize = 200;
const BATCH: std::time::Duration = std::time::Duration::from_secs(10);
const REUSE_EXISTING: u32 = 1;
const PERSISTENT: u32 = 2;
const DIRECTORY: u32 = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct Hand {
    pub app: String,
    pub save: bool,
    pub folder: bool,
    pub write: bool,
}

impl Hand {
    pub fn of(app: &str, mode: &Mode, read_only: bool) -> Option<Hand> {
        let (save, folder, write) = match mode {
            Mode::Save => (true, false, true),
            Mode::SaveMany(_) => (false, true, true),
            Mode::Open { folder, .. } => (false, *folder, !read_only),
        };
        docs::is_box(app).then(|| Hand { app: app.to_string(), save, folder, write })
    }

    fn permissions(&self) -> Vec<&'static str> {
        if self.write { vec!["read", "write"] } else { vec!["read"] }
    }

    fn flags(&self) -> u32 {
        REUSE_EXISTING | PERSISTENT | if self.folder && !self.save { DIRECTORY } else { 0 }
    }
}

pub fn hand_in(uris: Vec<String>, hand: &Hand) -> Vec<String> {
    let runtime = crate::store::pulse_guard::runtime_dir();
    let Some(bus) = portal(&docs::doc_root(&runtime)) else { return uris };
    let started = std::time::Instant::now();
    hand_each(uris, &hand.app, || started.elapsed() > BATCH, |uri| one(&bus, uri, hand, &runtime))
}

fn hand_each(uris: Vec<String>, app: &str, late: impl Fn() -> bool, mut give: impl FnMut(&str) -> Result<String, String>) -> Vec<String> {
    let mut late_said = false;
    uris.into_iter().enumerate().map(|(n, uri)| {
        let done = if n >= MOST {
            Err("too many picked at once".to_string())
        } else if late() {
            Err("the portal took too long".to_string())
        } else {
            give(&uri)
        };
        done.unwrap_or_else(|why| {
            if !std::mem::replace(&mut late_said, true) {
                eprintln!("trindle-portal: {app}: a picked file was not handed in: {why}");
            }
            uri
        })
    }).collect()
}

fn portal(root: &Path) -> Option<zbus::blocking::Connection> {
    let bus = zbus::blocking::connection::Builder::session().and_then(|b| b.method_timeout(WAIT).build()).ok()?;
    let at: Vec<u8> = bus.call_method(Some(DOCUMENTS), DOCUMENTS_PATH, Some(DOCUMENTS), "GetMountPoint", &())
        .ok()?.body().deserialize().ok()?;
    let at = at.strip_suffix(&[0]).unwrap_or(&at);
    (Path::new(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(at)) == root).then_some(bus)
}

fn one(bus: &zbus::blocking::Connection, uri: &str, hand: &Hand, runtime: &Path) -> Result<String, String> {
    let path = crate::common::copied::uri_path(uri)?;
    let (opened, name) = if hand.save {
        let name = path.file_name().ok_or("no name")?.to_owned();
        (open_path(path.parent().ok_or("no folder")?, true)?, name)
    } else {
        (open_path(&path, false)?, path.file_name().ok_or("no name")?.to_owned())
    };
    let id: String = if hand.save {
        let mut named = name.as_encoded_bytes().to_vec();
        named.push(0);
        let reply = bus.call_method(Some(DOCUMENTS), DOCUMENTS_PATH, Some(DOCUMENTS), "AddNamedFull",
                                    &(Fd::from(opened.as_fd()), named, hand.flags(), hand.app.as_str(), hand.permissions()))
            .map_err(|e| e.to_string())?;
        reply.body().deserialize::<(String, HashMap<String, OwnedValue>)>().map_err(|e| e.to_string())?.0
    } else {
        let reply = bus.call_method(Some(DOCUMENTS), DOCUMENTS_PATH, Some(DOCUMENTS), "AddFull",
                                    &(vec![Fd::from(opened.as_fd())], hand.flags(), hand.app.as_str(), hand.permissions()))
            .map_err(|e| e.to_string())?;
        reply.body().deserialize::<(Vec<String>, HashMap<String, OwnedValue>)>().map_err(|e| e.to_string())?.0.into_iter().next().unwrap_or_default()
    };
    handed(runtime, &id, &name).ok_or_else(|| format!("the portal answered {id:?}"))
}

fn handed(runtime: &Path, id: &str, name: &std::ffi::OsStr) -> Option<String> {
    let plain = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric());
    plain.then(|| crate::session::folders::file_uri(&docs::doc_root(runtime).join(id).join(name)))
}

fn open_path(path: &Path, folder: bool) -> Result<OwnedFd, String> {
    use std::os::unix::fs::OpenOptionsExt;
    let flags = libc::O_PATH | libc::O_CLOEXEC | if folder { libc::O_DIRECTORY } else { 0 };
    std::fs::OpenOptions::new().read(true).custom_flags(flags).open(path).map(OwnedFd::from).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPEN: Mode = Mode::Open { many: false, folder: false };

    #[test]
    fn only_a_box_is_handed_anything() {
        assert_eq!(Hand::of("org.example.App", &OPEN, false), None);
        assert_eq!(Hand::of("", &OPEN, false), None);
        let open = Hand::of("org.trindle.box.quiet", &OPEN, false).unwrap();
        assert_eq!((open.save, open.folder, open.write), (false, false, true));
        assert_eq!(open.permissions(), ["read", "write"]);
        assert_eq!(open.flags(), REUSE_EXISTING | PERSISTENT);
    }

    #[test]
    fn read_only_is_kept_and_a_save_always_writes() {
        let read = Hand::of("org.trindle.box.quiet", &OPEN, true).unwrap();
        assert_eq!(read.permissions(), ["read"]);
        let save = Hand::of("org.trindle.box.quiet", &Mode::Save, true).unwrap();
        assert!(save.save && save.write);
        assert_eq!(save.flags() & DIRECTORY, 0, "a save hands its folder by name, not as a folder document");
        let many = Hand::of("org.trindle.box.quiet", &Mode::SaveMany(vec!["a".into()]), true).unwrap();
        assert!(many.folder && many.write && !many.save);
        assert_eq!(many.flags() & DIRECTORY, DIRECTORY);
        let folder = Hand::of("org.trindle.box.quiet", &Mode::Open { many: false, folder: true }, false).unwrap();
        assert_eq!(folder.flags() & DIRECTORY, DIRECTORY);
    }

    #[test]
    fn the_address_is_inside_the_apps_view_and_only_for_a_plain_id() {
        let rt = Path::new("/run/user/1000");
        assert_eq!(handed(rt, "a1b2c3", std::ffi::OsStr::new("my song.wav")).as_deref(), Some("file:///run/user/1000/doc/a1b2c3/my%20song.wav"));
        for bad in ["", "../x", "a/b", "a b"] {
            assert_eq!(handed(rt, bad, std::ffi::OsStr::new("x")), None, "{bad:?}");
        }
    }

    #[test]
    fn a_batch_stops_at_its_time_limit() {
        let uris: Vec<String> = (0..50).map(|n| format!("file:///a/{n}")).collect();
        let calls = std::cell::Cell::new(0);
        let out = hand_each(uris.clone(), "org.trindle.box.quiet", || calls.get() >= 3,
            |_| { calls.set(calls.get() + 1); Ok("handed".into()) });
        assert_eq!(calls.get(), 3);
        assert_eq!(&out[..3], ["handed", "handed", "handed"]);
        assert_eq!(&out[3..], &uris[3..], "the rest stay as picked");
    }

    #[test]
    fn a_pick_is_opened_by_name_only() {
        let dir = std::env::temp_dir().join(format!("trindle-hand-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.wav");
        std::fs::write(&file, b"x").unwrap();
        assert!(open_path(&file, false).is_ok());
        assert!(open_path(&dir, true).is_ok());
        assert!(open_path(&file, true).is_err(), "a file is not a folder");
        assert!(open_path(&dir.join("gone"), false).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    #[ignore = "mounts a document portal of its own through FUSE: run by hand"]
    fn a_file_picked_by_a_removed_app_is_not_in_the_view_of_the_next_of_its_name() {
        use crate::common::test_clock::until;
        use docs::{forget_on, own_name, own_view};
        let top = crate::common::files::private_temp("trindle-real-portal").unwrap();
        let (home, runtime, at) = (top.join("home"), top.join("run"), top.join("debs/probe"));
        for dir in [&home, &runtime, &at] {
            std::fs::create_dir_all(dir).unwrap();
        }
        let daemon = crate::toolkit::bus::testing::own_daemon();
        let bus = zbus::blocking::connection::Builder::address(daemon.1.as_str()).unwrap().method_timeout(WAIT).build().unwrap();
        let owned = |name: &str| zbus::blocking::fdo::DBusProxy::new(&bus).unwrap().name_has_owner(name.try_into().unwrap()).unwrap();
        let mut parts = Vec::new();
        for (program, name) in [("/usr/libexec/xdg-permission-store", "org.freedesktop.impl.portal.PermissionStore"), ("/usr/libexec/xdg-document-portal", DOCUMENTS)] {
            parts.push(std::process::Command::new(program).env_clear().env("HOME", &home).env("XDG_DATA_HOME", home.join("data")).env("XDG_RUNTIME_DIR", &runtime)
                .env("DBUS_SESSION_BUS_ADDRESS", &daemon.1).spawn().unwrap());
            assert!(until(15_000, || owned(name)), "{program}");
        }
        let picked = home.join("song.wav");
        std::fs::write(&picked, "words").unwrap();
        let pick = |app: &str| {
            let hand = Hand::of(app, &OPEN, false).unwrap();
            let uri = one(&bus, &crate::session::folders::file_uri(&picked), &hand, &runtime).unwrap();
            crate::common::copied::uri_path(&uri).unwrap().strip_prefix(docs::doc_root(&runtime)).unwrap().to_path_buf()
        };
        let sees = |app: &str, file: &Path| std::fs::read_to_string(own_view(&runtime, app).join(file)).ok();
        let first = own_name(&at).unwrap();
        let file = pick(&first);
        assert_eq!(sees(&first, &file).as_deref(), Some("words"));
        std::fs::remove_dir_all(&at).unwrap();
        std::fs::create_dir_all(&at).unwrap();
        let second = own_name(&at).unwrap();
        assert_eq!(sees(&second, &file), None);
        assert_eq!(std::fs::read_dir(own_view(&runtime, &second)).unwrap().count(), 0);
        let own = pick(&second);
        assert_eq!(sees(&second, &own).as_deref(), Some("words"), "its own pick opens");
        assert_eq!(forget_on(&bus, &first).unwrap(), 1);
        assert_eq!((sees(&first, &file), sees(&second, &own).as_deref()), (None, Some("words")));
        for mut part in parts.into_iter().rev() {
            // SAFETY: a process this test started and has not waited for.
            unsafe { libc::kill(part.id() as i32, libc::SIGTERM) };
            part.wait().unwrap();
        }
        std::fs::remove_dir_all(&top).unwrap();
    }
}
