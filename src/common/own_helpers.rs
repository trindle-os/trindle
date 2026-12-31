//! The helpers a person presses through, and whether they switched each on themselves.

use std::path::{Path, PathBuf};

use trindle_shared::hands_record::{checked, path_in, read_kept, Record, CHECKED, FOLDER};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Helper {
    Reader,
    Keyboard,
}

pub const OWN_KEY: &str = "TRINDLE_OWN_KEY";

#[cfg(test)]
thread_local! {
    static AT: std::cell::RefCell<Option<(PathBuf, u32)>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub fn kept_at<R>(file: &Path, during: impl FnOnce() -> R) -> R {
    // SAFETY: asks the kernel for this process's own user id. It reads
    // nothing and cannot fail.
    kept_at_by(file, unsafe { libc::geteuid() }, during)
}

#[cfg(test)]
pub fn kept_at_by<R>(file: &Path, owner: u32, during: impl FnOnce() -> R) -> R {
    let before = AT.with(|at| at.replace(Some((file.to_path_buf(), owner))));
    let out = during();
    AT.with(|at| *at.borrow_mut() = before);
    out
}

#[cfg(test)]
pub(crate) fn kept() -> Option<(PathBuf, u32)> {
    AT.with(|at| at.borrow().clone())
}

fn stamp(record: &Path) -> PathBuf {
    if cfg!(test) {
        return record.with_file_name(Path::new(CHECKED).file_name().unwrap_or_default());
    }
    PathBuf::from(CHECKED)
}

#[cfg(not(test))]
pub(crate) fn kept() -> Option<(PathBuf, u32)> {
    // SAFETY: asks the kernel for this process's own user id. It reads
    // nothing and cannot fail.
    Some((place_for(unsafe { libc::getuid() }), 0))
}

pub(crate) fn place_for(uid: u32) -> PathBuf {
    path_in(Path::new(FOLDER), uid)
}

pub(crate) fn record() -> Record {
    kept().map(|(file, owner)| read_kept(&file, owner)).unwrap_or_default()
}

pub fn on(helper: Helper) -> bool {
    let record = record();
    match helper {
        Helper::Reader => record.reader,
        Helper::Keyboard => record.keyboard,
    }
}

pub fn allowed_devices() -> Vec<String> {
    record().devices()
}

pub fn paired(at: &str) -> Option<bool> {
    let (file, owner) = kept()?;
    if !checked(&stamp(&file), owner) {
        return None;
    }
    read_kept(&file, owner).bond(at).map(|b| b.keys)
}

#[cfg(test)]
pub const WRITTEN_IN: [(&str, &str); 3] = [
    ("common/screen_reader.rs", "own_helpers_set::switch(Helper::Reader, on, own)"),
    ("settings/panels/keyboard/changed_keys.rs", "own_helpers_set::allow_device(id, on, own)"),
    ("settings/panels/keyboard/devices.rs", "own_helpers_set::switch(Helper::Keyboard, on, own)"),
];

#[cfg(test)]
mod tests {
    use super::super::own_helpers_set::{allow_device, switch};
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("trindle-own-helpers-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_helper_is_on_only_once_the_persons_own_press_switched_it_on() {
        let dir = folder("switch");
        let file = dir.join("state/own-helpers");
        kept_at(&file, || {
            assert!(!on(Helper::Reader) && !on(Helper::Keyboard), "a helper was on with nothing written");
            switch(Helper::Reader, true, false).unwrap();
            assert!(!on(Helper::Reader), "a press that was not the person's switched the screen reader on");
            switch(Helper::Reader, true, true).unwrap();
            assert!(on(Helper::Reader) && !on(Helper::Keyboard));
            switch(Helper::Keyboard, true, true).unwrap();
            assert!(on(Helper::Reader) && on(Helper::Keyboard));
            switch(Helper::Keyboard, true, false).unwrap();
            assert!(on(Helper::Reader) && !on(Helper::Keyboard), "a helper stayed on for a press that was not the person's");
            switch(Helper::Reader, false, false).unwrap();
            assert!(!on(Helper::Reader));
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o640);
        });
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn only_an_ordinary_file_nobody_else_may_write_reached_through_no_link_counts() {
        use std::os::unix::fs::PermissionsExt;
        let dir = folder("file");
        let file = dir.join("own-helpers");
        let write = |mode: u32| {
            std::fs::write(&file, "screen-reader\non-screen-keyboard\n").unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).unwrap();
        };
        kept_at(&file, || {
            write(0o640);
            assert!(on(Helper::Reader) && on(Helper::Keyboard));
            for mode in [0o620, 0o602, 0o666, 0o644, 0o600] {
                write(mode);
                assert!(!on(Helper::Reader) && !on(Helper::Keyboard), "a file not as root keeps it ({mode:o}) counted");
            }
            write(0o640);
            let real = dir.join("real");
            std::fs::rename(&file, &real).unwrap();
            std::os::unix::fs::symlink(&real, &file).unwrap();
            assert!(!on(Helper::Reader), "a link counted");
            assert!(switch(Helper::Reader, true, true).is_err(), "the mark was written through a link");
            assert_eq!(std::fs::read_to_string(&real).unwrap(), "screen-reader\non-screen-keyboard\n");
            std::fs::remove_file(&file).unwrap();
            std::fs::create_dir(&file).unwrap();
            assert!(!on(Helper::Reader));
            std::fs::remove_dir(&file).unwrap();
            std::fs::write(&file, format!("screen-reader\n{}", "x".repeat(trindle_shared::hands_record::MOST as usize))).unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o640)).unwrap();
            assert!(!on(Helper::Reader), "a file too long to be the mark counted");
            std::fs::write(&file, "screen-reader-not\nscreen\n").unwrap();
            assert!(!on(Helper::Reader));
        });
        assert!(!on(Helper::Reader) && switch(Helper::Reader, true, true).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_mark_counts_only_in_roots_record_and_never_in_a_file_the_persons_programs_write() {
        assert_eq!(place_for(1000), Path::new("/var/lib/trindle/hands/1000"));
        let dir = folder("roots");
        let file = dir.join("1000");
        std::fs::write(&file, format!("screen-reader\non-screen-keyboard\ndevice 0FAC:0ADE\nbluetooth AA:BB:CC:DD:EE:FF public {} pointer\n", "0".repeat(64))).unwrap();
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o640)).unwrap();
        }
        // SAFETY: asks the kernel for this process's own user id.
        let me = unsafe { libc::geteuid() };
        kept_at_by(&file, me, || {
            assert!(on(Helper::Reader) && on(Helper::Keyboard) && paired("aa:bb:cc:dd:ee:ff").is_none(), "a bond counted with no finished check of root's");
            assert_eq!(allowed_devices(), ["0FAC:0ADE"]);
            std::fs::write(stamp(&file), "").unwrap();
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(stamp(&file), std::fs::Permissions::from_mode(0o644)).unwrap();
            }
            assert_eq!(paired("aa:bb:cc:dd:ee:ff"), Some(false));
        });
        kept_at_by(&file, me + 1, || {
            assert!(!on(Helper::Reader) && !on(Helper::Keyboard), "a file the person's programs can write switched a helper on");
            assert!(allowed_devices().is_empty() && paired("AA:BB:CC:DD:EE:FF").is_none(), "a file the person's programs can write let a device in");
        });
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_device_counts_as_the_persons_only_once_their_own_press_allowed_it() {
        let dir = folder("devices");
        let file = dir.join("own-helpers");
        kept_at(&file, || {
            assert!(allowed_devices().is_empty());
            assert!(allow_device("0fac:0ade", true, false).is_err(), "a press not the person's allowed a device");
            assert!(allowed_devices().is_empty());
            allow_device("0fac:0ade", true, true).unwrap();
            switch(Helper::Reader, true, true).unwrap();
            assert_eq!(allowed_devices(), ["0FAC:0ADE"]);
            assert!(on(Helper::Reader), "allowing a device lost a helper's mark");
            allow_device("1234:5678", true, true).unwrap();
            assert!(allow_device("0FAC:0ADE", false, false).is_err());
            assert_eq!(allowed_devices().len(), 2);
            allow_device("0fac:0ade", false, true).unwrap();
            assert_eq!(allowed_devices(), ["1234:5678"]);
            assert!(allow_device("keyd virtual keyboard", true, true).is_err(), "a device was allowed by its name");
            assert!(allow_device("screen-reader\nscreen-reader", true, true).is_err());
            switch(Helper::Reader, false, false).unwrap();
            assert!(!on(Helper::Reader));
        });
        let _ = std::fs::remove_dir_all(dir);
    }

    fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                sources(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }

    #[test]
    fn the_mark_is_written_only_where_the_press_was_judged() {
        let mut all: Vec<(String, PathBuf)> = Vec::new();
        for (src, prefix) in trindle_toolkit::common::source::trees() {
            let mut found = Vec::new();
            sources(&src, &mut found);
            all.extend(found.into_iter().map(|f| (format!("{prefix}{}", f.strip_prefix(&src).unwrap().display()), f)));
        }
        all.sort();
        assert!(all.len() > 100, "the source was not found");
        let (write, said, heard) = (["own_helpers_set::", "switch("].concat(), ["crate::own_helpers::", "OWN_KEY"].concat(), ["common::own_helpers::", "OWN_KEY"].concat());
        let allow = ["own_helpers_set::", "allow_device("].concat();
        let (mut writes, mut says, mut hears) = (Vec::new(), Vec::new(), Vec::new());
        for (name, file) in all {
            if name == "common/own_helpers.rs" {
                continue;
            }
            let text = std::fs::read_to_string(&file).unwrap();
            for (word, found) in [(&write, &mut writes), (&said, &mut says), (&heard, &mut hears)] {
                found.extend(std::iter::repeat_n(name.clone(), text.matches(word.as_str()).count()));
            }
            writes.extend(std::iter::repeat_n(name.clone(), text.matches(allow.as_str()).count()));
        }
        let listed: Vec<String> = WRITTEN_IN.iter().map(|w| w.0.to_string()).collect();
        assert_eq!(writes, listed, "the mark is written somewhere the list does not have, or no longer where it has");
        for (file, words) in WRITTEN_IN {
            assert!(std::fs::read_to_string(trindle_toolkit::common::source::path_of(file)).unwrap().contains(words), "{file} no longer writes the mark as {words}");
        }
        assert_eq!(says, ["compose/wm.rs", "compose/wm.rs"], "the compositor's word is said, or taken away, somewhere else");
        assert_eq!(hears, ["settings/mod.rs"], "the compositor's word is heard somewhere else");
    }
}
