//! Tests for the VPN card.

use std::cell::RefCell;
use std::os::unix::fs::{symlink, PermissionsExt};

use super::super::delete_argv;
use super::*;

const UUID: &str = "11111111-2222-3333-4444-555555555555";

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("trindle-vpn-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn links_folders_big_and_binary_files_are_refused() {
    let dir = folder("refused");
    let real = dir.join("a.conf");
    std::fs::write(&real, "[Interface]\nPrivateKey = secret\n").unwrap();
    assert_eq!(read_plain(&real).unwrap().0, Kind::WireGuard);
    symlink(&real, dir.join("link.conf")).unwrap();
    assert_eq!(read_plain(&dir.join("link.conf")), Err(Refused::NotPlain));
    std::fs::create_dir(dir.join("folder.conf")).unwrap();
    assert_eq!(read_plain(&dir.join("folder.conf")), Err(Refused::NotPlain));
    std::fs::write(dir.join("big.ovpn"), vec![b'a'; MAX_FILE as usize + 1]).unwrap();
    assert_eq!(read_plain(&dir.join("big.ovpn")), Err(Refused::TooBig));
    std::fs::write(dir.join("bin.ovpn"), [0u8, 1, 2]).unwrap();
    assert_eq!(read_plain(&dir.join("bin.ovpn")), Err(Refused::NotText));
    std::fs::write(dir.join("a.txt"), "x").unwrap();
    assert_eq!(read_plain(&dir.join("a.txt")), Err(Refused::Name));
    assert_eq!(read_plain(&dir.join("missing.conf")), Err(Refused::Unreadable));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn names_are_safe_and_wireguard_names_fit_an_interface() {
    assert_eq!(connection_name("my home vpn; rm -rf", Kind::WireGuard), "my_home_vpn__rm");
    assert_eq!(connection_name("../..", Kind::OpenVpn), "_");
    assert_eq!(connection_name("", Kind::OpenVpn), "vpn");
    assert_eq!(connection_name("....", Kind::OpenVpn), "vpn");
    assert!(connection_name(&"a".repeat(80), Kind::WireGuard).len() <= 15);
}

fn places(dir: &Path) -> Places {
    std::fs::create_dir_all(dir.join("run")).unwrap();
    Places { runtime: Some(dir.join("run")), keep: dir.join("keep"), user: "john".into() }
}

type Seen = RefCell<Vec<Vec<String>>>;

fn nmcli_that(seen: &Seen, modify_ok: bool) -> impl Fn(&[String]) -> Said + '_ {
    move |argv: &[String]| {
        seen.borrow_mut().push(argv.to_vec());
        match argv[2].as_str() {
            "import" => (true, format!("Connection 'x' ({UUID}) successfully added.\n"), String::new()),
            "modify" => (modify_ok, String::new(), String::new()),
            _ => (true, String::new(), String::new()),
        }
    }
}

#[test]
fn an_import_runs_nmcli_on_a_private_copy_and_leaves_none_behind() {
    let dir = folder("import");
    let file = dir.join("Home.conf");
    std::fs::write(&file, "[Interface]\nPrivateKey = secret\n").unwrap();
    let seen: RefCell<Vec<(Vec<String>, u32, Vec<u8>)>> = RefCell::new(Vec::new());
    let stand_in = |argv: &[String]| {
        if argv[2] != "import" {
            return (true, String::new(), String::new());
        }
        let staged = PathBuf::from(argv.last().unwrap());
        let mode = std::fs::metadata(&staged).unwrap().permissions().mode() & 0o777;
        seen.borrow_mut().push((argv.to_vec(), mode, std::fs::read(&staged).unwrap()));
        (true, format!("({UUID})"), String::new())
    };
    assert_eq!(import_file(&file, &places(&dir), &stand_in), Ok(()));
    let seen = seen.borrow();
    let (argv, mode, bytes) = &seen[0];
    assert_eq!(&argv[..6], ["nmcli", "connection", "import", "type", "wireguard", "file"]);
    assert_eq!(*mode, 0o600);
    assert_eq!(bytes, b"[Interface]\nPrivateKey = secret\n");
    let staged = PathBuf::from(argv.last().unwrap());
    assert_eq!(staged.file_name().unwrap(), "Home.conf");
    assert!(!staged.parent().unwrap().exists());
    assert!(!dir.join("keep").exists(), "a file with nothing beside it is not kept");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_imported_vpn_is_the_importing_persons_alone() {
    let dir = folder("alone");
    let file = dir.join("Home.conf");
    std::fs::write(&file, "[Interface]\n").unwrap();
    let seen: Seen = RefCell::default();
    assert_eq!(import_file(&file, &places(&dir), &nmcli_that(&seen, true)), Ok(()));
    assert_eq!(seen.borrow()[1], ["nmcli", "connection", "modify", "uuid", UUID, "connection.permissions", "user:john"]);
    let seen: Seen = RefCell::default();
    assert_eq!(import_file(&file, &places(&dir), &nmcli_that(&seen, false)), Err(Refused::Failed), "one that cannot be made private is not kept");
    assert_eq!(seen.borrow().last().unwrap(), &delete_argv(UUID));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn with_no_runtime_folder_nothing_is_copied_anywhere() {
    let dir = folder("no-run");
    let file = dir.join("Home.conf");
    std::fs::write(&file, "[Interface]\n").unwrap();
    let seen: Seen = RefCell::default();
    let mut at = places(&dir);
    at.runtime = None;
    assert_eq!(import_file(&file, &at, &nmcli_that(&seen, true)), Err(Refused::Unreadable));
    assert!(seen.borrow().is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_files_an_ovpn_names_are_found_and_only_beside_it() {
    let text = "client\nca ca.crt\n  cert \"my client.crt\"\nkey client.key\ntls-auth ta.key 1\n# ca nothing.crt\n;key none.key\nca [inline]\n<tls-crypt>\nkey notafile.key\n</tls-crypt>\n<ca>\n-----BEGIN-----\n</ca>\nremote vpn.example.com 1194\n";
    assert_eq!(references(text), Ok(vec!["ca.crt".into(), "my client.crt".into(), "client.key".into(), "ta.key".into()]));
    for bad in ["ca /etc/hostname", "ca ../ca.crt", "key sub/client.key", "cert ..", "tls-auth .\\ta.key 1", "tls-crypt-v2 \"a/b\""] {
        assert_eq!(references(bad), Err(Refused::Outside), "{bad}");
    }
    let many: String = (0..9).map(|i| format!("ca c{i}.crt\n")).collect::<Vec<_>>().concat();
    assert_eq!(references(&many), Err(Refused::TooBig));
}

#[test]
fn an_ovpn_with_files_beside_it_keeps_them_where_the_connection_can_find_them() {
    let dir = folder("bundle");
    std::fs::write(dir.join("Work.ovpn"), "client\nca ca.crt\nkey client.key\n").unwrap();
    std::fs::write(dir.join("ca.crt"), "CA").unwrap();
    std::fs::write(dir.join("client.key"), [0u8, 1, 2, 255]).unwrap();
    std::fs::write(dir.join("other.key"), "not named").unwrap();
    let at = places(&dir);
    let seen: Seen = RefCell::default();
    assert_eq!(import_file(&dir.join("Work.ovpn"), &at, &nmcli_that(&seen, true)), Ok(()));
    let staged = PathBuf::from(seen.borrow()[0].last().unwrap());
    assert!(staged.starts_with(&at.keep) && staged.exists(), "the folder must last: {staged:?}");
    let kept = staged.parent().unwrap();
    assert_eq!(std::fs::read(kept.join("ca.crt")).unwrap(), b"CA");
    assert_eq!(std::fs::read(kept.join("client.key")).unwrap(), [0u8, 1, 2, 255]);
    assert!(!kept.join("other.key").exists(), "only what is named is copied");
    for f in ["Work.ovpn", "ca.crt", "client.key"] {
        assert_eq!(std::fs::metadata(kept.join(f)).unwrap().permissions().mode() & 0o777, 0o600, "{f}");
    }
    assert_eq!(std::fs::metadata(kept).unwrap().permissions().mode() & 0o777, 0o700);
    assert_eq!(std::fs::metadata(&at.keep).unwrap().permissions().mode() & 0o777, 0o700);
    let seen2: Seen = RefCell::default();
    assert_eq!(import_file(&dir.join("Work.ovpn"), &at, &nmcli_that(&seen2, true)), Ok(()));
    assert_ne!(PathBuf::from(seen2.borrow()[0].last().unwrap()).parent(), Some(kept));
    let before = std::fs::read_dir(&at.keep).unwrap().count();
    let refuse = |_: &[String]| (false, String::new(), "Error".to_string());
    assert_eq!(import_file(&dir.join("Work.ovpn"), &at, &refuse), Err(Refused::Failed));
    assert_eq!(std::fs::read_dir(&at.keep).unwrap().count(), before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn files_an_ovpn_names_are_checked_like_the_ovpn_and_nothing_is_made_if_one_fails() {
    let dir = folder("hostile");
    let at = places(&dir);
    let seen: Seen = RefCell::default();
    let run = |name: &str| import_file(&dir.join(name), &at, &nmcli_that(&seen, true));
    std::fs::write(dir.join("a.ovpn"), "ca ca.crt\n").unwrap();
    assert_eq!(run("a.ovpn"), Err(Refused::Unreadable), "named but not there");
    symlink("/etc/hostname", dir.join("ca.crt")).unwrap();
    assert_eq!(run("a.ovpn"), Err(Refused::NotPlain), "a link is not followed");
    std::fs::remove_file(dir.join("ca.crt")).unwrap();
    std::fs::write(dir.join("ca.crt"), vec![b'a'; MAX_FILE as usize + 1]).unwrap();
    assert_eq!(run("a.ovpn"), Err(Refused::TooBig));
    std::fs::remove_file(dir.join("ca.crt")).unwrap();
    std::fs::create_dir(dir.join("ca.crt")).unwrap();
    assert_eq!(run("a.ovpn"), Err(Refused::NotPlain));
    std::fs::write(dir.join("b.ovpn"), "ca ../outside\n").unwrap();
    assert_eq!(run("b.ovpn"), Err(Refused::Outside));
    assert!(seen.borrow().is_empty(), "nmcli was never run");
    assert!(!at.keep.exists(), "nothing was kept");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_removed_vpn_takes_its_kept_files_and_only_those() {
    let dir = folder("forget");
    let keep = dir.join("keep");
    std::fs::create_dir_all(keep.join("import-0")).unwrap();
    std::fs::create_dir_all(keep.join("import-1")).unwrap();
    std::fs::create_dir_all(dir.join("elsewhere")).unwrap();
    let data = format!("ca = {0}/import-0/ca.crt, key = {0}/import-0/client.key, remote = x:1194, cert = {1}/elsewhere/x.crt, ta = {0}/../elsewhere/ta.key", keep.display(), dir.display());
    forget_files(&data, &keep);
    assert!(!keep.join("import-0").exists());
    assert!(keep.join("import-1").exists() && dir.join("elsewhere").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_refused_import_says_why_and_never_the_file() {
    let dir = folder("failed");
    let file = dir.join("w.ovpn");
    std::fs::write(&file, "client\nauth-user-pass\n").unwrap();
    let no_plugin = |_: &[String]| (false, String::new(), "Error: unknown connection type; plugin missing".to_string());
    assert_eq!(import_file(&file, &places(&dir), &no_plugin), Err(Refused::NoOpenVpn));
    let other = |_: &[String]| (false, String::new(), "Error: PrivateKey = secret".to_string());
    assert_eq!(import_file(&file, &places(&dir), &other), Err(Refused::Failed));
    assert!(!Refused::Failed.words().contains("secret"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_removed_vpn_forgets_only_this_persons_own_kept_folders() {
    for name in ["keep", "my keep"] {
        let dir = folder(&format!("forget-hostile-{}", name.len()));
        let keep = dir.join(name);
        for d in ["import-0", "import-1", "import-2", "import-3"] {
            std::fs::create_dir_all(keep.join(d)).unwrap();
        }
        std::fs::create_dir_all(dir.join("elsewhere")).unwrap();
        std::fs::write(dir.join("elsewhere/precious"), "x").unwrap();
        symlink(dir.join("elsewhere"), keep.join("import-9")).unwrap();
        let k = keep.display();
        forget_files(&format!("ca = {k}/import-1/../import-3/ca.crt"), &keep);
        assert!(keep.join("import-1").exists() && keep.join("import-3").exists(), "a .. is refused");
        forget_files(&format!("ca = {k}/import-9/ca.crt, key = {k}/import-9"), &keep);
        assert!(dir.join("elsewhere/precious").exists() && keep.join("import-9").symlink_metadata().is_ok(), "a link is refused");
        forget_files(&format!("ca = /home/other{k}/import-2/ca.crt"), &keep);
        assert!(keep.join("import-2").exists(), "a path that only ends like mine is refused");
        forget_files(&format!("ca = {k}/import-x/ca.crt, key = {k}/ca.crt, cert = {k}"), &keep);
        assert!(keep.join("import-0").exists());
        forget_files(&format!("ca = {k}/import-0/ca file.crt, key = {k}/import-0/my key.key"), &keep);
        assert!(!keep.join("import-0").exists(), "a path with spaces is cleaned up ({name})");
        assert!(keep.join("import-1").exists() && keep.join("import-2").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn a_folder_that_is_not_the_persons_own_is_not_forgotten() {
    let dir = folder("forget-owner");
    let keep = dir.join("keep");
    std::fs::create_dir_all(keep.join("import-0")).unwrap();
    let data = format!("ca = {}/import-0/ca.crt", keep.display());
    forget_files_as(&data, &keep, my_uid() + 1);
    assert!(keep.join("import-0").exists(), "owned by someone else");
    forget_files_as(&data, &keep, my_uid());
    assert!(!keep.join("import-0").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_ovpn_naming_other_kinds_of_file_is_refused() {
    for bad in ["secret key.txt 1", "crl-verify crl.pem", "auth-user-pass login.txt", "auth-user-pass \"my login.txt\"",
                "http-proxy proxy.example.com 8080 proxy.auth", "http-proxy proxy.example.com 8080 proxy.auth basic",
                "askpass pass.txt", "http-proxy-user-pass up.txt"] {
        assert_eq!(references(&format!("client\n{bad}\n")), Err(Refused::Unsupported), "{bad}");
    }
    for fine in ["auth-user-pass", "auth-user-pass [inline]", "http-proxy proxy.example.com 8080", "http-proxy proxy.example.com 8080 auto",
                 "http-proxy proxy.example.com 8080 auto-nct", "askpass", "crl-verify [inline]", "<secret>\nsecret x\n</secret>", "# secret key.txt"] {
        assert_eq!(references(&format!("client\n{fine}\n")), Ok(vec![]), "{fine}");
    }
}

#[test]
fn a_refused_bundle_makes_nothing() {
    let dir = folder("unsupported");
    std::fs::write(dir.join("a.ovpn"), "client\nauth-user-pass login.txt\n").unwrap();
    std::fs::write(dir.join("login.txt"), "john\nsecret\n").unwrap();
    let at = places(&dir);
    let seen: Seen = RefCell::default();
    assert_eq!(import_file(&dir.join("a.ovpn"), &at, &nmcli_that(&seen, true)), Err(Refused::Unsupported));
    assert!(seen.borrow().is_empty() && !at.keep.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_existing_kept_folder_is_checked_and_made_private() {
    let dir = folder("keep-private");
    let at = places(&dir);
    std::fs::create_dir_all(&at.keep).unwrap();
    std::fs::set_permissions(&at.keep, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(dir.join("Work.ovpn"), "client\nca ca.crt\n").unwrap();
    std::fs::write(dir.join("ca.crt"), "CA").unwrap();
    let seen: Seen = RefCell::default();
    assert_eq!(import_file(&dir.join("Work.ovpn"), &at, &nmcli_that(&seen, true)), Ok(()));
    assert_eq!(std::fs::metadata(&at.keep).unwrap().permissions().mode() & 0o777, 0o700);
    std::fs::remove_dir_all(&at.keep).unwrap();
    std::fs::create_dir_all(dir.join("else")).unwrap();
    symlink(dir.join("else"), &at.keep).unwrap();
    let seen: Seen = RefCell::default();
    assert!(import_file(&dir.join("Work.ovpn"), &at, &nmcli_that(&seen, true)).is_err(), "a link is not used");
    assert_eq!(std::fs::read_dir(dir.join("else")).unwrap().count(), 0);
    assert!(seen.borrow().is_empty());
    std::fs::remove_file(&at.keep).unwrap();
    std::fs::write(&at.keep, "x").unwrap();
    assert!(import_file(&dir.join("Work.ovpn"), &at, &nmcli_that(&seen, true)).is_err(), "a file is not used");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_kept_folder_of_someone_else_is_refused() {
    let dir = folder("keep-owner");
    assert!(private_folder_as(&dir.join("keep"), my_uid()).is_ok());
    assert!(private_folder_as(&dir.join("keep"), my_uid() + 1).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_named_file_called_like_the_ovpn_is_copied_beside_it() {
    let dir = folder("same-name");
    std::fs::write(dir.join("Work.ovpn"), "client\nca Work.ovpn\n").unwrap();
    let at = places(&dir);
    let seen: Seen = RefCell::default();
    assert_eq!(import_file(&dir.join("Work.ovpn"), &at, &nmcli_that(&seen, true)), Ok(()));
    let staged = PathBuf::from(seen.borrow()[0].last().unwrap());
    let kept = staged.parent().unwrap();
    assert_ne!(staged.file_name().unwrap(), "Work.ovpn");
    assert_eq!(std::fs::read(kept.join("Work.ovpn")).unwrap(), b"client\nca Work.ovpn\n");
    assert!(staged.exists());
    let _ = std::fs::remove_dir_all(&dir);
}
