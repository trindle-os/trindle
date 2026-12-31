//! Whether the boot menu shows as the computer starts.

use std::io::Read;
use std::path::Path;

pub const CHOICE: &str = "/etc/trindle/boot-menu";
pub const AUTOMATIC: &str = "/var/lib/trindle/boot-menu-automatic";
pub const SHOWN: &str = "shown";
pub const HIDDEN: &str = "hidden";
const MOST: u64 = 7;
pub const GRUB_DIR: &str = "/boot/grub";
pub const UPDATE_GRUB: &str = "/usr/sbin/update-grub";
pub const LOCK: &str = "/run/trindle-grub.lock";

pub fn word(shown: bool) -> &'static str {
    if shown { SHOWN } else { HIDDEN }
}

pub fn parse(content: &str) -> Option<bool> {
    match content.trim_end_matches('\n') {
        SHOWN => Some(true),
        HIDDEN => Some(false),
        _ => None,
    }
}

fn read_in(path: &Path) -> Option<bool> {
    let mut text = String::new();
    let file = std::fs::File::open(path).ok()?;
    file.take(MOST + 1).read_to_string(&mut text).ok()?;
    if text.len() as u64 > MOST {
        return None;
    }
    parse(&text)
}

pub fn grub_here() -> bool {
    Path::new(GRUB_DIR).is_dir() && Path::new(UPDATE_GRUB).exists()
}

pub fn shown() -> bool {
    shown_in(Path::new(CHOICE), Path::new(AUTOMATIC))
}

pub fn shown_in(choice: &Path, automatic: &Path) -> bool {
    read_in(choice).or_else(|| read_in(automatic)).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(dir: &Path, name: &str, bytes: &[u8]) -> std::path::PathBuf {
        std::fs::create_dir_all(dir).unwrap();
        let p = dir.join(name);
        std::fs::write(&p, bytes).unwrap();
        p
    }

    #[test]
    fn only_the_two_exact_words_are_a_choice() {
        assert_eq!(parse("shown"), Some(true));
        assert_eq!(parse("hidden\n"), Some(false));
        for odd in ["", "\n", "Shown", "show", " shown", "shown ", "shown\r\n", "shown\nhidden", "shown;reboot", "hidden\0", "$(id)", "yes", "1"] {
            assert_eq!(parse(odd), None, "{odd:?}");
        }
    }

    #[test]
    fn the_switch_shows_the_choice_then_the_automatic_rule_then_hidden() {
        let dir = std::env::temp_dir().join(format!("trindle-boot-menu-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (choice, auto) = (dir.join("c/choice"), dir.join("a/auto"));
        assert!(!shown_in(&choice, &auto), "nothing at all is hidden");
        file(&dir.join("a"), "auto", b"shown\n");
        assert!(shown_in(&choice, &auto), "with no choice the automatic rule shows");
        file(&dir.join("c"), "choice", b"hidden\n");
        assert!(!shown_in(&choice, &auto), "a choice wins over the automatic rule");
        file(&dir.join("c"), "choice", b"shown\n");
        file(&dir.join("a"), "auto", b"hidden\n");
        assert!(shown_in(&choice, &auto), "and wins the other way too");
        for odd in [&b"nonsense"[..], b"", b"shown and then a great deal more", &[b's'; 4096][..]] {
            file(&dir.join("c"), "choice", odd);
            file(&dir.join("a"), "auto", b"shown\n");
            assert!(shown_in(&choice, &auto), "{odd:?} is no choice, so the automatic rule decides");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_words_are_the_ones_the_switch_writes() {
        assert_eq!((word(true), word(false)), ("shown", "hidden"));
        assert_eq!(parse(word(true)), Some(true));
        assert_eq!(parse(word(false)), Some(false));
    }
}
