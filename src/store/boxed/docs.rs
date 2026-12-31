//! The name a box is known by to the desktop portal, and its own view of the document portal.

use std::path::{Path, PathBuf};

pub const PREFIX: &str = "org.trindle.box.";
const LONGEST: usize = 160;
const MARK: usize = 32;
const OLD_MARK: usize = 16;
const PART: &str = "portal-part";
pub const DOCUMENTS: &str = "org.freedesktop.portal.Documents";
pub const DOCUMENTS_PATH: &str = "/org/freedesktop/portal/documents";
const ALL: [&str; 4] = ["read", "write", "grant-permissions", "delete"];
pub const WAIT: std::time::Duration = std::time::Duration::from_secs(5);

fn made(app_id: &str, hashed: &str, digits: usize) -> String {
    use sha2::Digest;
    let mut tail: String = app_id.chars().take(LONGEST)
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    if tail.is_empty() || tail.starts_with(|c: char| c.is_ascii_digit()) {
        tail.insert(0, '_');
    }
    let mark: String = sha2::Sha256::digest(hashed.as_bytes()).iter().flat_map(|b| [b >> 4, b & 15])
        .filter_map(|n| char::from_digit(n.into(), 16)).take(digits).collect();
    format!("{PREFIX}{tail}_{mark}")
}

fn id_of(at: &Path) -> std::borrow::Cow<'_, str> {
    at.file_name().unwrap_or_default().to_string_lossy()
}

fn name_from(app_id: &str, part: &str) -> String {
    made(app_id, &format!("{app_id}\0{part}"), MARK)
}

pub fn own_name(at: &Path) -> std::io::Result<String> {
    super::own_word::kept(at, PART).map(|part| name_from(&id_of(at), &part))
}

pub fn kept_name(at: &Path) -> Option<String> {
    super::own_word::read(&at.join(PART)).map(|part| name_from(&id_of(at), &part))
}

pub fn is_named(at: &Path, name: &str) -> bool {
    kept_name(at).is_some_and(|own| own == name) || made(&id_of(at), &id_of(at), OLD_MARK) == name
}

pub(super) fn drop_name(at: &Path) -> std::io::Result<()> {
    super::gone(std::fs::remove_file(at.join(PART)))
}

pub(super) fn session() -> zbus::Result<zbus::blocking::Connection> {
    zbus::blocking::connection::Builder::session()?.method_timeout(WAIT).build()
}

pub(crate) fn forget_on(bus: &zbus::blocking::Connection, app: &str) -> zbus::Result<usize> {
    let listed: std::collections::HashMap<String, Vec<u8>> =
        bus.call_method(Some(DOCUMENTS), DOCUMENTS_PATH, Some(DOCUMENTS), "List", &(app,))?.body().deserialize()?;
    for doc in listed.keys() {
        bus.call_method(Some(DOCUMENTS), DOCUMENTS_PATH, Some(DOCUMENTS), "RevokePermissions", &(doc.as_str(), app, ALL.to_vec()))?;
    }
    Ok(listed.len())
}

pub fn is_ours(id: &str) -> bool {
    id.starts_with(PREFIX.trim_end_matches('.'))
}

pub fn is_box(id: &str) -> bool {
    id.strip_prefix(PREFIX).is_some_and(|t| !t.is_empty() && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
}

pub fn is_made(name: &str) -> bool {
    let Some((head, mark)) = name.len().checked_sub(MARK).and_then(|at| name.split_at_checked(at)) else { return false };
    let Some(tail) = head.strip_prefix(PREFIX).and_then(|t| t.strip_suffix('_')) else { return false };
    let makes = |id: &str| made(id, "", 0) == head;
    mark.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) && (makes(tail) || tail.strip_prefix('_').is_some_and(makes))
}

pub fn scope(name: &str, n: u32) -> String {
    format!("app-trindle-{name}-{n}.scope")
}

pub fn doc_root(runtime: &Path) -> PathBuf {
    runtime.join("doc")
}

pub fn own_view(runtime: &Path, name: &str) -> PathBuf {
    doc_root(runtime).join("by-app").join(name)
}

const READY: std::time::Duration = std::time::Duration::from_secs(2);

pub fn ready_view(app_id: &str, runtime: &Path, name: &str) -> Option<PathBuf> {
    let view = own_view(runtime, name);
    let ((tell, told), at) = (std::sync::mpsc::channel(), view.clone());
    // On a thread of its own: a look at a folder whose portal hangs has no limit.
    let _ = std::thread::Builder::new().name("box-documents".into()).spawn(move || {
        let asked = session().and_then(|bus| bus.call_method(Some(DOCUMENTS), DOCUMENTS_PATH, Some(DOCUMENTS), "GetMountPoint", &()));
        let _ = tell.send(std::fs::metadata(&at).map(drop).map_err(|e| asked.err().map_or_else(|| e.to_string(), |a| a.to_string())));
    });
    let why = match told.recv_timeout(READY) {
        Ok(Ok(())) => return Some(view),
        Ok(Err(why)) => why,
        Err(late) => late.to_string(),
    };
    eprintln!("trindle-boxed: {app_id}: the document portal: {why}; files picked outside its folders cannot be opened until it is started again");
    None
}

#[cfg(test)]
#[path = "ready_view_tests.rs"]
mod ready_view_tests;

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::common::scratch_home::{inside, rerun};

    const WORD: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn every_app_id_becomes_one_the_portals_and_systemd_take() {
        for (id, want) in [("appimage-castmorphic-quiet", "org.trindle.box.appimage_castmorphic_quiet_"), ("Org.Example.App", "org.trindle.box.org_example_app_"),
                           ("", "org.trindle.box.__"), ("7zip", "org.trindle.box._7zip_"), ("a/../b\n", "org.trindle.box.a____b__")] {
            let got = name_from(id, WORD);
            let mark = got.strip_prefix(want).unwrap_or_else(|| panic!("{id:?} gave {got}"));
            assert!(mark.len() == MARK && mark.chars().all(|c| c.is_ascii_hexdigit()), "{got}");
            assert!(is_box(&got) && is_ours(&got));
        }
        assert!(scope(&name_from(&"x".repeat(1000), WORD), u32::MAX).len() <= 255);
    }

    #[test]
    fn two_apps_never_share_a_name() {
        let ids = ["a-b", "a.b", "a_b", "A-b", "appimage-org-example-app", "appimage.org.example.app"];
        let names: std::collections::HashSet<String> = ids.iter().map(|id| name_from(id, WORD)).collect();
        assert_eq!(names.len(), ids.len());
        let long = "x".repeat(LONGEST);
        assert_ne!(name_from(&format!("{long}a"), WORD), name_from(&format!("{long}b"), WORD));
        assert_eq!(name_from("a-b", WORD), name_from("a-b", WORD));
    }

    pub fn a_mute_bus(folder: &Path) -> std::os::unix::net::UnixListener {
        let at = folder.join("mute");
        std::env::set_var("DBUS_SESSION_BUS_ADDRESS", format!("unix:path={}", at.display()));
        std::os::unix::net::UnixListener::bind(at).unwrap()
    }

    #[derive(Clone, Default)]
    pub struct Documents {
        pub held: std::sync::Arc<std::sync::Mutex<std::collections::BTreeSet<(String, String)>>>,
        pub silent: std::sync::Arc<std::sync::atomic::AtomicBool>,
        pub views: Vec<PathBuf>,
        pub hangs: Option<crate::common::test_clock::Gate>,
    }

    async fn look_into(header: &zbus::message::Header<'_>, bus: &zbus::Connection) -> zbus::fdo::Result<()> {
        let sender = header.sender().unwrap().to_owned();
        let pid = zbus::fdo::DBusProxy::new(bus).await?.get_connection_unix_process_id(sender.into()).await?;
        std::fs::read_link(format!("/proc/{pid}/root")).map(drop).map_err(|e| zbus::fdo::Error::AccessDenied(format!("Unable to open its root: {e}")))
    }

    #[zbus::interface(name = "org.freedesktop.portal.Documents")]
    impl Documents {
        async fn list(&self, app: &str, #[zbus(header)] header: zbus::message::Header<'_>, #[zbus(connection)] bus: &zbus::Connection)
                      -> zbus::fdo::Result<std::collections::HashMap<String, Vec<u8>>> {
            look_into(&header, bus).await?;
            if let Some(gate) = &self.hangs {
                gate.wait();
            }
            if self.silent.load(std::sync::atomic::Ordering::SeqCst) {
                return Err(zbus::fdo::Error::NoReply("silent".into()));
            }
            Ok(self.held(app).into_iter().map(|d| (d, b"/home/john/a.wav".to_vec())).collect())
        }
        async fn revoke_permissions(&self, doc: &str, app: &str, permissions: Vec<String>, #[zbus(header)] header: zbus::message::Header<'_>,
                                    #[zbus(connection)] bus: &zbus::Connection) -> zbus::fdo::Result<()> {
            look_into(&header, bus).await?;
            assert_eq!(permissions, ALL);
            self.held.lock().unwrap().remove(&(app.to_string(), doc.to_string()));
            Ok(())
        }
        fn get_mount_point(&self) -> Vec<u8> {
            if let Some(gate) = &self.hangs {
                gate.wait();
            }
            for view in &self.views {
                std::fs::create_dir_all(view).unwrap();
                std::fs::write(view.join("song.wav"), "words\n").unwrap();
            }
            b"/nowhere\0".to_vec()
        }
    }

    impl Documents {
        pub fn hand(&self, app: &str, doc: &str) {
            self.held.lock().unwrap().insert((app.to_string(), doc.to_string()));
        }
        pub fn silence(&self, silent: bool) {
            self.silent.store(silent, std::sync::atomic::Ordering::SeqCst);
        }
        pub fn held(&self, app: &str) -> Vec<String> {
            self.held.lock().unwrap().iter().filter(|(a, _)| a == app).map(|(_, d)| d.clone()).collect()
        }
        pub fn serve(&self, address: &str) -> zbus::blocking::Connection {
            let server = zbus::blocking::connection::Builder::address(address).unwrap().serve_at(DOCUMENTS_PATH, self.clone()).unwrap().build().unwrap();
            server.request_name(DOCUMENTS).unwrap();
            server
        }
    }

    #[test]
    fn a_removed_apps_files_are_taken_back_and_no_others() {
        let (daemon, documents) = (crate::toolkit::bus::testing::own_daemon(), Documents::default());
        let _server = documents.serve(&daemon.1);
        let bus = zbus::blocking::connection::Builder::address(daemon.1.as_str()).unwrap().method_timeout(WAIT).build().unwrap();
        for (app, doc) in [("gone", "d1"), ("gone", "d2"), ("kept", "d1")] {
            documents.hand(app, doc);
        }
        assert_eq!(forget_on(&bus, "none").unwrap(), 0);
        assert_eq!(forget_on(&bus, "gone").unwrap(), 2);
        assert!(documents.held("gone").is_empty());
        assert_eq!(documents.held("kept"), ["d1"]);
    }

    fn shut(folder: &Path, shut: bool) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(if shut { 0o500 } else { 0o700 })).unwrap();
    }

    #[test]
    fn an_app_that_takes_a_removed_ones_place_has_none_of_its_files() {
        use crate::store::{boxed, loose};
        let Some(home) = inside() else { return rerun(module_path!(), "an_app_that_takes_a_removed_ones_place_has_none_of_its_files") };
        let (daemon, documents) = (crate::toolkit::bus::testing::own_daemon(), Documents::default());
        std::env::set_var("DBUS_SESSION_BUS_ADDRESS", &daemon.1);
        let _server = documents.serve(&daemon.1);
        let deb = |version: &str| {
            boxed::e2e_tests::make_deb_of(version, &home, "probe", "", &[("usr/share/doc/probe/readme", "", 0o644)]);
            boxed::install::install_with(&home.join("probe.deb"), Some(&home), |_| {}).unwrap();
        };
        let image = |_: &str| loose::prepare(&loose::folder("appimage", "probe"), &["network"]).unwrap();
        let no_image = || loose::forget_appimage(&loose::root(), "probe").map(|_| ());
        let kinds: [(PathBuf, &dyn Fn(&str), &dyn Fn() -> std::io::Result<()>); 2] = [(boxed::folder("probe"), &deb, &|| boxed::install::remove("probe")),
                                                                                    (loose::folder("appimage", "probe"), &image, &no_image)];
        for (at, put_in, take_off) in kinds {
            put_in("1");
            assert_eq!(kept_name(&at), None, "made at the first start");
            let first = own_name(&at).unwrap();
            documents.hand(&first, "own");
            for version in ["1", "2"] {
                put_in(version);
                assert_eq!(own_name(&at).unwrap(), first, "a repair and an update keep it");
            }
            assert_eq!(documents.held(&first), ["own"]);
            take_off().unwrap();
            assert!(documents.held(&first).is_empty(), "taken back as it is removed");
            put_in("1");
            let second = own_name(&at).unwrap();
            assert_ne!(second, first);
            documents.hand(&second, "late");
            documents.silence(true);
            take_off().unwrap();
            put_in("1");
            let third = own_name(&at).unwrap();
            assert!(documents.held(&third).is_empty() && documents.held(&second) == ["late"], "still held for the old name, which is nobody's");
            documents.silence(false);
            let stuck = at.join("home/stuck");
            std::fs::create_dir_all(stuck.join("in")).unwrap();
            boxed::allow_of(&at, "computer", true).unwrap();
            shut(&stuck, true);
            assert!(take_off().is_err() && stuck.exists());
            assert!(documents.held(&second).is_empty(), "asked for again at the next removal");
            assert_eq!(kept_name(&at), None, "gone first");
            put_in("1");
            let fourth = own_name(&at).unwrap();
            assert!(![first, second, third].contains(&fourth));
            assert!(!boxed::allowed_of(&at).iter().any(|a| a == "computer"));
            shut(&stuck, false);
        }
        let left = own_name(&boxed::folder("probe")).unwrap();
        std::fs::remove_file(boxed::folder("probe").join("version")).unwrap();
        deb("1");
        assert_ne!(own_name(&boxed::folder("probe")).unwrap(), left);
    }

    #[test]
    fn a_box_from_before_gets_a_name_and_its_old_ones_files_are_left() {
        let Some(home) = inside() else { return rerun(module_path!(), "a_box_from_before_gets_a_name_and_its_old_ones_files_are_left") };
        let (daemon, documents) = (crate::toolkit::bus::testing::own_daemon(), Documents::default());
        std::env::set_var("DBUS_SESSION_BUS_ADDRESS", &daemon.1);
        let _server = documents.serve(&daemon.1);
        let at = home.join("probe");
        std::fs::create_dir_all(at.join("home")).unwrap();
        std::fs::write(at.join("allowed"), "network\n").unwrap();
        let old = "org.trindle.box.probe_ba9c736f19e7f60b";
        documents.hand(old, "before");
        let own = own_name(&at).unwrap();
        assert!(own != old && documents.held(&own).is_empty());
        assert_eq!(documents.held(old), ["before"]);
        assert_eq!(std::fs::read_to_string(at.join("allowed")).unwrap(), "network\n");
        assert_eq!(std::fs::read_dir(&at).unwrap().count(), 3, "its home, what it is allowed and the random part");
        assert!(is_named(&at, old) && is_named(&at, &own), "one running since before is still known");
        assert!(!is_named(&home.join("other"), old) && !is_named(&home.join("other"), &own));
    }

    #[test]
    fn a_random_part_that_cannot_be_believed_is_made_anew() {
        use std::os::unix::fs::{symlink, PermissionsExt};
        let home = crate::common::files::private_temp("trindle-portal-part").unwrap();
        let (at, part, planted) = (home.join("probe"), home.join("probe").join(PART), home.join("planted"));
        std::fs::create_dir_all(&at).unwrap();
        let mode = |path: &Path, m: u32| std::fs::set_permissions(path, std::fs::Permissions::from_mode(m)).unwrap();
        std::fs::write(&planted, WORD).unwrap();
        mode(&planted, 0o600);
        let mut had = std::collections::HashSet::from([name_from("probe", WORD), name_from("probe", ""), made("probe", "probe", OLD_MARK)]);
        symlink(&planted, &part).unwrap();
        assert_eq!(kept_name(&at), None);
        assert!(had.insert(own_name(&at).unwrap()));
        assert_eq!(std::fs::read_to_string(&planted).unwrap(), WORD, "what a link points at is not written");
        let odd = [String::new(), WORD[1..].into(), format!("{WORD}0"), format!("{WORD}\n"), WORD.to_uppercase(), "g".repeat(32), "\u{e9}".repeat(16), "0".repeat(1 << 20)];
        for text in odd {
            std::fs::write(&part, &text).unwrap();
            assert_eq!(kept_name(&at), None, "{:.40}", text);
            assert!(had.insert(own_name(&at).unwrap()));
        }
        std::fs::write(&part, WORD).unwrap();
        for open in [0o644, 0o620, 0o000] {
            mode(&part, open);
            assert!(had.insert(own_name(&at).unwrap()), "{open:o}");
        }
        assert_eq!(std::fs::symlink_metadata(&part).unwrap().permissions().mode() & 0o7777, 0o600);
        std::fs::write(&part, "odd").unwrap();
        shut(&at, true);
        assert!(own_name(&at).is_err() && kept_name(&at).is_none());
        shut(&at, false);
        assert!(own_name(&home.join("none")).is_err());
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn two_first_starts_at_once_have_one_name() {
        let home = crate::common::files::private_temp("trindle-portal-once").unwrap();
        for (n, before) in [None, Some("odd"), None, Some("")].into_iter().cycle().take(40).enumerate() {
            let at = home.join(format!("probe-{n}"));
            std::fs::create_dir_all(&at).unwrap();
            if let Some(text) = before {
                std::fs::write(at.join(PART), text).unwrap();
            }
            let together = std::sync::Barrier::new(8);
            let names: std::collections::HashSet<String> = std::thread::scope(|s| {
                let starts: Vec<_> = (0..8).map(|_| s.spawn(|| {
                    together.wait();
                    own_name(&at).unwrap()
                })).collect();
                starts.into_iter().map(|t| t.join().unwrap()).collect()
            });
            assert_eq!(names.len(), 1, "{names:?}");
            assert_eq!(kept_name(&at), names.into_iter().next());
        }
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn only_a_name_a_box_is_given_counts_as_made() {
        let digits = format!("7{}", "x".repeat(LONGEST));
        for id in ["", "7zip", "a-b", "Org.Example.App", "_x", "a/../b\n", &"x".repeat(1000), &digits] {
            assert!(is_made(&name_from(id, WORD)), "{id}");
        }
        let good = name_from("probe", WORD);
        let odd = [String::new(), "\u{e9}".repeat(40), PREFIX.into(), good[PREFIX.len()..].into(), good[..good.len() - 1].into(), format!("{good}0"), good.to_uppercase(),
                   good.replace("probe", "pro-be"), good.replace("probe", "pro.be"), good.replace("probe", "Probe"), good.replace("probe_", "7_"), format!("{good}\n"),
                   made("probe", "probe", OLD_MARK), "org.example.App".into(), format!("{PREFIX}{}_{WORD}", "x".repeat(LONGEST + 1)), format!("{PREFIX}_{WORD}x")];
        for name in odd {
            assert!(!is_made(&name), "{name}");
        }
    }

    #[test]
    fn only_a_box_name_counts_as_a_box() {
        for id in ["", "org.trindle.box.", "org.trindle.box", "org.example.App", "org.trindle.box.a-b", "org.trindle.box.a.b"] {
            assert!(!is_box(id), "{id}");
        }
    }

    #[test]
    fn the_portal_reads_the_scope_back_to_the_box_name() {
        let name = name_from("appimage-castmorphic-quiet", WORD);
        let s = scope(&name, 279310);
        assert!(s.starts_with("app-trindle-org.trindle.box.appimage_castmorphic_quiet_") && s.ends_with("-279310.scope"), "{s}");
        let rest = s.strip_prefix("app-").and_then(|r| r.strip_suffix(".scope")).unwrap();
        let (launcher, rest) = rest.split_once('-').unwrap();
        assert!(launcher.chars().all(|c| c.is_ascii_alphanumeric()));
        let (id, n) = rest.rsplit_once('-').unwrap();
        assert!(n.chars().all(|c| c.is_ascii_alphanumeric()));
        assert_eq!(id, name);
        assert!(!id.contains('-'), "a '-' in the id would end it early");
        assert_eq!(crate::common::caller::box_of_scope(&format!("0::/app.slice/{s}\n")), Some(name));
    }
}
