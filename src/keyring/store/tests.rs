//! The keyring's file.

use super::disk::{Step, STOP};
use super::*;
use std::fs;
use std::os::unix::fs::PermissionsExt;

const OLD_FILE: &[u8] = include_bytes!("../testdata/v1.keyring");

fn place(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("trindle-keyring-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir.join("keyring")
}

fn old_keyring(name: &str) -> PathBuf {
    let path = place(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, OLD_FILE).unwrap();
    fs::write(backup(&path), OLD_FILE).unwrap();
    path
}

fn tidy(path: &Path) {
    let _ = fs::remove_dir_all(path.parent().unwrap());
}

fn attrs(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

fn secret(label: &str, pairs: &[(&str, &str)], s: &str) -> Item {
    Item { label: label.into(), attributes: attrs(pairs), secret: s.as_bytes().to_vec(),
           content_type: "text/plain".into(), created: 0, modified: 0 }
}

fn mail() -> BTreeMap<String, String> {
    attrs(&[("user", "john@example.com")])
}

fn opens_with(path: &Path, password: &[u8]) -> Result<Vec<u8>, Error> {
    let mut s = Store::load(path)?;
    s.unlock(password)?;
    let (c, id) = s.search(None, &mail()).into_iter().next().ok_or(Error::NoSuch)?;
    Ok(s.item(&c, id)?.secret.clone())
}

fn version_of(path: &Path) -> Option<u8> {
    fs::read(path).ok().map(|b| b[4])
}

fn files_beside(path: &Path) -> Vec<PathBuf> {
    [path.to_path_buf(), backup(path), path.with_extension("new")].into_iter().filter(|p| p.exists()).collect()
}

fn stopped<T>(at: Step, n: i32, work: impl FnOnce() -> T) -> Option<T> {
    STOP.with(|s| s.set(Some((at, n))));
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).ok();
    STOP.with(|s| s.set(None));
    out
}

#[test]
fn a_large_keyring_still_gives_its_salt_from_the_head() {
    let path = place("salt");
    let mut s = Store::create(&path, b"correct horse").unwrap();
    for n in 0..20 {
        s.put(LOGIN, secret(&format!("Login {n}"), &[("service", "mail"), ("n", &n.to_string())], "hunter2"), true).unwrap();
    }
    s.save().unwrap();
    let bytes = fs::read(&path).unwrap();
    assert!(bytes.len() > 256);
    assert_eq!(salt_in(&bytes[..256]), Some(s.salt()));
    assert_eq!(salt_in(b"RKR1"), None);
    assert_eq!(salt_in(&OLD_FILE[..256]).map(|s| s.len()), Some(SALT_LEN));
    let mut newer = OLD_FILE[..256].to_vec();
    newer[4] = VERSION + 1;
    assert_eq!(salt_in(&newer), None);
    tidy(&path);
}

#[test]
fn a_secret_comes_back_after_a_reload() {
    let path = place("round");
    let mut s = Store::create(&path, b"correct horse").unwrap();
    let id = s.put(LOGIN, secret("Mail", &[("service", "mail"), ("user", "john")], "hunter2"), true).unwrap();
    s.save().unwrap();
    assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(version_of(&path), Some(VERSION));

    let mut again = Store::load(&path).unwrap();
    assert!(again.is_locked());
    assert_eq!(again.index.aliases.get(DEFAULT_ALIAS).map(String::as_str), Some(LOGIN));
    again.unlock(b"correct horse").unwrap();
    let item = again.item(LOGIN, id).unwrap();
    assert_eq!(item.secret, b"hunter2");
    assert_eq!(item.label, "Mail");

    let same = again.put(LOGIN, secret("Mail", &[("service", "mail"), ("user", "john")], "new"), true).unwrap();
    assert_eq!(same, id);
    assert_eq!(again.index.collections[LOGIN].items.len(), 1);
    tidy(&path);
}

#[test]
fn a_wrong_password_is_refused() {
    let path = place("wrong");
    Store::create(&path, b"right").unwrap();
    let mut s = Store::load(&path).unwrap();
    assert_eq!(s.unlock(b"wrong"), Err(Error::WrongPassword));
    assert!(s.is_locked());
    assert_eq!(s.put(LOGIN, Item::default(), false), Err(Error::Locked));
    tidy(&path);
}

#[test]
fn a_search_finds_items_while_locked_once_opened() {
    let path = place("search");
    let mut s = Store::create(&path, b"pw").unwrap();
    let a = s.put(LOGIN, secret("A", &[("app", "one"), ("user", "john")], "1"), false).unwrap();
    s.put(LOGIN, secret("B", &[("app", "two"), ("user", "john")], "2"), false).unwrap();
    s.save().unwrap();
    s.lock();
    assert_eq!(s.search(None, &attrs(&[("app", "one")])), vec![(LOGIN.to_string(), a)]);
    assert_eq!(s.search(None, &attrs(&[("user", "john")])).len(), 2);
    assert!(s.search(None, &attrs(&[("app", "three")])).is_empty());
    assert_eq!(s.item(LOGIN, a), Err(Error::Locked));

    let cold = Store::load(&path).unwrap();
    assert!(!cold.can_search());
    assert!(cold.search(None, &attrs(&[("app", "one")])).is_empty());
    let bytes = fs::read(&path).unwrap();
    assert!(!bytes.windows(4).any(|w| w == b"john"));
    let guess = hash(&cold.salt(), "user", "john");
    assert!(!bytes.windows(guess.len()).any(|w| w == guess.as_bytes()));

    let mut handed = Store::load(&path).unwrap();
    handed.take_index_key(s.index_key().unwrap());
    assert_eq!(handed.search(None, &attrs(&[("user", "john")])).len(), 2);
    tidy(&path);
}

#[test]
fn a_new_password_opens_it_and_no_copy_opens_with_the_old() {
    let path = place("rekey");
    let mut s = Store::create(&path, b"old").unwrap();
    s.put(LOGIN, secret("A", &[("k", "v")], "x"), false).unwrap();
    s.save().unwrap();
    assert!(backup(&path).exists());
    let salt = new_salt();
    s.rekey_with(salt, derive(b"new", &salt)).unwrap();
    let mut again = Store::load(&path).unwrap();
    assert_eq!(again.unlock(b"old"), Err(Error::WrongPassword));
    again.unlock(b"new").unwrap();
    assert_eq!(again.search(None, &attrs(&[("k", "v")])).len(), 1);
    for file in files_beside(&path) {
        let copy = place("rekey-copy");
        fs::create_dir_all(copy.parent().unwrap()).unwrap();
        fs::copy(&file, &copy).unwrap();
        let mut c = Store::load(&copy).unwrap();
        assert_eq!(c.unlock(b"old"), Err(Error::WrongPassword), "{} opens with the old password", file.display());
        assert!(c.unlock(b"new").is_ok());
        tidy(&copy);
    }
    fs::write(&path, b"nonsense").unwrap();
    assert!(Store::load(&path).is_ok());
    tidy(&path);
}

#[test]
fn an_old_keyring_opens_and_is_moved_to_the_new_form() {
    let path = old_keyring("old");
    let mut s = Store::load(&path).unwrap();
    assert!(s.can_search());
    assert_eq!(s.search(None, &mail()).len(), 1);
    s.unlock(b"test").unwrap();
    assert_eq!(version_of(&path), Some(VERSION));
    assert_eq!(version_of(&backup(&path)), Some(VERSION));
    assert_eq!(opens_with(&path, b"test").unwrap(), b"hunter2");
    s.lock();
    assert_eq!(s.search(None, &mail()).len(), 1, "the moved keyring is searched while locked again");
    let guess = hash(&Store::load(&path).unwrap().salt(), "user", "john@example.com");
    for file in files_beside(&path) {
        let bytes = fs::read(&file).unwrap();
        assert!(!bytes.windows(guess.len()).any(|w| w == guess.as_bytes()), "{} keeps the old index", file.display());
    }
    let path2 = old_keyring("old-wrong");
    assert_eq!(Store::load(&path2).unwrap().unlock(b"nope"), Err(Error::WrongPassword));
    assert_eq!(fs::read(&path2).unwrap(), OLD_FILE);
    tidy(&path);
    tidy(&path2);
}

#[test]
fn the_power_going_during_the_move_loses_nothing() {
    for at in [Step::Write, Step::Proved, Step::BackupGone, Step::Renamed] {
        let path = old_keyring(&format!("power-{at:?}"));
        let mut s = Store::load(&path).unwrap();
        assert!(stopped(at, 0, || s.unlock(b"test")).is_none(), "the write did not reach {at:?}");
        if at == Step::Renamed {
            assert_eq!(version_of(&path), Some(VERSION));
            assert!(!backup(&path).exists(), "an old copy outlived the move");
        } else {
            assert_eq!(fs::read(&path).unwrap(), OLD_FILE, "the old file changed before the new one was in place");
        }
        assert_eq!(opens_with(&path, b"test").unwrap(), b"hunter2", "after the power went at {at:?}");
        assert_eq!(version_of(&path), Some(VERSION), "the next unlock finishes the move");
        assert!(!path.with_extension("new").exists());
        tidy(&path);
    }
}

#[test]
fn the_power_going_during_a_change_of_password_loses_nothing() {
    for at in [Step::Write, Step::Proved, Step::BackupGone, Step::Renamed] {
        let path = place(&format!("rekey-power-{at:?}"));
        let mut s = Store::create(&path, b"old").unwrap();
        s.put(LOGIN, secret("Mail", &[("user", "john@example.com")], "hunter2"), false).unwrap();
        s.save().unwrap();
        let salt = new_salt();
        let key = derive(b"new", &salt);
        assert!(stopped(at, 0, || s.rekey_with(salt, key)).is_none());
        let with_new = opens_with(&path, b"new");
        let with_old = opens_with(&path, b"old");
        if at == Step::Renamed {
            assert_eq!(with_new.unwrap(), b"hunter2");
            for file in files_beside(&path) {
                let copy = place(&format!("rekey-power-copy-{at:?}"));
                fs::create_dir_all(copy.parent().unwrap()).unwrap();
                fs::copy(&file, &copy).unwrap();
                assert!(opens_with(&copy, b"old").is_err(), "{} opens with the old password", file.display());
                tidy(&copy);
            }
        } else {
            assert_eq!(with_old.unwrap(), b"hunter2", "the old password stopped working before the change was made, at {at:?}");
        }
        tidy(&path);
    }
}

#[test]
fn a_full_disk_or_a_read_only_home_keeps_the_old_file() {
    for (at, n, words) in [(Step::Write, libc::ENOSPC, t!("keyring-error-full")), (Step::Folder, libc::EROFS, t!("keyring-error-read-only"))] {
        let path = old_keyring(&format!("cannot-{n}"));
        let mut s = Store::load(&path).unwrap();
        assert_eq!(stopped(at, n, || s.unlock(b"test")), Some(Ok(())), "the keyring did not open");
        assert_eq!(s.search(None, &mail()).len(), 1);
        assert_eq!(fs::read(&path).unwrap(), OLD_FILE);
        assert_eq!(fs::read(backup(&path)).unwrap(), OLD_FILE);
        assert!(!path.with_extension("new").exists());

        let salt = new_salt();
        let key = derive(b"new", &salt);
        assert_eq!(stopped(at, n, || s.rekey_with(salt, key)), Some(Err(Error::Io(words.into()))));
        assert_eq!(fs::read(&path).unwrap(), OLD_FILE);
        assert_eq!(s.key().map(|k| *k), Some(*derive(b"test", &s.salt())));
        s.save().unwrap();
        assert_eq!(opens_with(&path, b"test").unwrap(), b"hunter2");
        tidy(&path);
    }
}

#[test]
fn two_unlocks_at_once_move_it_once() {
    let path = old_keyring("both");
    let both: Vec<_> = (0..2).map(|_| {
        let p = path.clone();
        std::thread::spawn(move || {
            let mut s = Store::load(&p).unwrap();
            s.unlock(b"test").map(|()| s.search(None, &mail()).len())
        })
    }).collect();
    for t in both {
        assert_eq!(t.join().unwrap(), Ok(1));
    }
    assert_eq!(version_of(&path), Some(VERSION));
    assert_eq!(opens_with(&path, b"test").unwrap(), b"hunter2");
    assert!(!path.with_extension("new").exists());
    tidy(&path);
}

#[test]
fn a_write_waits_for_another_and_gives_up_in_time() {
    use std::os::fd::AsRawFd;
    let path = place("turn");
    let mut s = Store::create(&path, b"pw").unwrap();
    let before = fs::read(&path).unwrap();
    let other = fs::File::open(path.with_extension("lock")).unwrap();
    // SAFETY: flock on a descriptor the test owns.
    assert_eq!(unsafe { libc::flock(other.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) }, 0);
    let (saved, mut s) = crate::common::test_clock::prompt(5000, move || (s.save(), s)).expect("a busy keyring was waited on for good");
    assert_eq!(saved, Err(Error::Io(t!("keyring-error-busy").into())));
    assert_eq!(fs::read(&path).unwrap(), before);
    drop(other);
    s.save().unwrap();
    tidy(&path);
}

#[test]
fn a_newer_keyring_is_left_alone() {
    let path = old_keyring("newer");
    let mut s = Store::load(&path).unwrap();
    let mut newer = OLD_FILE.to_vec();
    newer[4] = VERSION + 1;
    fs::write(&path, &newer).unwrap();
    assert_eq!(Store::load(&path).err(), Some(Error::Newer), "the older backup was used instead");
    assert_eq!(s.unlock(b"test"), Err(Error::Newer));
    assert_eq!(Error::Newer.to_string(), t!("keyring-error-newer"));

    let path2 = place("newer-open");
    let mut open = Store::create(&path2, b"pw").unwrap();
    fs::write(&path2, &newer).unwrap();
    assert_eq!(open.save(), Err(Error::Newer));
    assert_eq!(fs::read(&path2).unwrap(), newer);
    assert_eq!(fs::read(&path).unwrap(), newer);
    tidy(&path);
    tidy(&path2);
}

#[test]
fn a_damaged_head_falls_back_to_the_backup() {
    let mut no_magic = OLD_FILE.to_vec();
    no_magic[0] = b'X';
    let mut no_version = OLD_FILE.to_vec();
    no_version[4] = 0;
    let mut long_index = OLD_FILE.to_vec();
    long_index[HEAD_LEN..HEAD_LEN + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    let mut changed_index = OLD_FILE.to_vec();
    let at = changed_index.windows(5).position(|w| w == b"login").unwrap();
    changed_index[at] = b'L';
    for (n, bad) in [no_magic, no_version, long_index, OLD_FILE[..HEAD_LEN].to_vec(), Vec::new()].iter().enumerate() {
        let path = old_keyring(&format!("head-{n}"));
        fs::write(&path, bad).unwrap();
        assert_eq!(opens_with(&path, b"test").unwrap(), b"hunter2", "case {n}");
        fs::write(&path, bad).unwrap();
        fs::remove_file(backup(&path)).unwrap();
        assert_eq!(Store::load(&path).err(), Some(Error::Damaged), "case {n}");
        assert_eq!(fs::read(&path).unwrap(), *bad);
        tidy(&path);
    }
    let path = place("index");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, &changed_index).unwrap();
    assert!(Store::load(&path).unwrap().unlock(b"test").is_err());
    assert_eq!(fs::read(&path).unwrap(), changed_index);
    tidy(&path);
}

#[test]
fn a_half_written_file_is_ignored() {
    let path = place("half");
    let mut s = Store::create(&path, b"pw").unwrap();
    s.put(LOGIN, secret("Mail", &[("user", "john@example.com")], "hunter2"), false).unwrap();
    s.save().unwrap();
    fs::write(path.with_extension("new"), &fs::read(&path).unwrap()[..40]).unwrap();
    assert_eq!(opens_with(&path, b"pw").unwrap(), b"hunter2");
    s.save().unwrap();
    assert!(!path.with_extension("new").exists());
    tidy(&path);
}

#[test]
#[ignore = "makes a keyring file for the tests below; run by hand with TRINDLE_KEYRING_TEST"]
fn make_a_test_keyring() {
    let path = PathBuf::from(std::env::var("TRINDLE_KEYRING_TEST").unwrap());
    Store::create(&path, b"test").unwrap();
}

#[test]
fn a_keyring_with_no_folder_says_so_in_the_languages_words() {
    let Err(Error::Io(said)) = Store::create(Path::new("/"), b"test") else { panic!("a keyring was made with no folder") };
    assert_eq!(said, crate::toolkit::t!("keyring-error-no-folder"));
}

#[test]
fn an_old_keyring_read_from_the_backup_is_moved_to_the_new_form_at_the_key_unlock() {
    let path = old_keyring("old-backup");
    fs::write(&path, b"damaged").unwrap();
    let mut s = Store::load(&path).unwrap();
    let key = derive(b"test", &s.salt());
    s.unlock_with_key(key).unwrap();
    assert_eq!(version_of(&path), Some(VERSION), "the weak index stayed on the disk");
    assert_eq!(opens_with(&path, b"test").unwrap(), b"hunter2");
    tidy(&path);
}
