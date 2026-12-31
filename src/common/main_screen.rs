//! The main screen, where new windows open.

pub const SETTING: &str = "main_screen";
pub const NOW: &str = "trindle-main-screen";
const LONGEST: usize = 64;
const NAME_MOST: usize = 32;
const PARTS: char = '|';

#[derive(Debug, Clone, PartialEq)]
pub enum Choice {
    Pointer,
    Screen(String),
}

pub fn identity(make: &str, model: &str, serial: &str) -> String {
    let clean = |s: &str| s.chars().map(|c| if c.is_control() || c == PARTS { ' ' } else { c }).take(LONGEST).collect::<String>().trim().to_string();
    [clean(make), clean(model), clean(serial)].join(&PARTS.to_string())
}

pub fn choice(value: &str) -> Choice {
    let v = value.trim();
    if v.matches(PARTS).count() == 2 && v.chars().count() <= 3 * LONGEST + 2 && !v.chars().any(char::is_control) {
        Choice::Screen(v.to_string())
    } else {
        Choice::Pointer
    }
}

pub fn value(choice: &Choice) -> Option<&str> {
    match choice {
        Choice::Pointer => None,
        Choice::Screen(id) => Some(id),
    }
}

pub fn pick(choice: &Choice, screens: &[String], under_pointer: Option<usize>) -> Option<usize> {
    let chosen = match choice {
        Choice::Pointer => None,
        Choice::Screen(id) => screens.iter().position(|s| s == id),
    };
    chosen.or(under_pointer).filter(|i| *i < screens.len()).or((!screens.is_empty()).then_some(0))
}

pub fn now_path() -> std::path::PathBuf {
    crate::common::files::scratch().join(NOW)
}

pub fn now() -> Option<String> {
    let mut text = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(std::fs::File::open(now_path()).ok()?, NAME_MOST as u64 + 1), &mut text).ok()?;
    let name = std::str::from_utf8(&text).ok()?.trim();
    let plain = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    (!name.is_empty() && name.len() <= NAME_MOST && plain).then(|| name.to_string())
}

pub fn tell(name: Option<&str>) {
    let file = now_path();
    if let Err(e) = crate::common::files::write_text(&file, name.unwrap_or("")) {
        eprintln!("trindle: {} not kept: {e}", file.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_screen_is_known_by_maker_model_and_serial_in_one_clean_line() {
        assert_eq!(identity("Dell Inc.", "U2419H", "ABC123"), "Dell Inc.|U2419H|ABC123");
        assert_eq!(identity(" A|B ", "M\nN", ""), "A B|M N|");
        assert!(identity(&"x".repeat(10_000), "m", "s").len() <= 3 * LONGEST + 2);
    }

    #[test]
    fn an_identity_of_wide_letters_is_still_a_choice() {
        let id = identity(&"é".repeat(100), &"é".repeat(100), &"é".repeat(100));
        assert_eq!(choice(&id), Choice::Screen(id));
    }

    #[test]
    fn a_kept_value_reads_back_as_its_choice_and_nothing_or_nonsense_is_the_pointers() {
        let id = Choice::Screen(identity("Dell", "U2419H", "1"));
        assert_eq!(choice(value(&id).unwrap()), id);
        assert_eq!(value(&Choice::Pointer), None, "the shipped choice keeps no line");
        for bad in ["", "pointer", "first", "a|b", "a|b|c|d", &format!("{}|b|c", "x".repeat(500))] {
            assert_eq!(choice(bad), Choice::Pointer, "{bad:?}");
        }
    }

    #[test]
    fn the_chosen_screen_is_main_while_plugged_in_and_else_the_one_under_the_pointer() {
        let screens = vec![identity("A", "1", ""), identity("B", "2", "s"), identity("C", "3", "")];
        assert_eq!(pick(&Choice::Screen(screens[1].clone()), &screens, None), Some(1));
        assert_eq!(pick(&Choice::Screen(screens[1].clone()), &screens, Some(2)), Some(1), "chosen beats the pointer");
        assert_eq!(pick(&Choice::Screen(screens[1].clone()), &screens[..1], None), Some(0), "unplugged: what is left");
        let gone = Choice::Screen(identity("D", "4", ""));
        assert_eq!(pick(&gone, &screens, Some(2)), Some(2), "unplugged: the one under the pointer");
        assert_eq!(pick(&Choice::Pointer, &screens, Some(1)), Some(1));
        assert_eq!(pick(&Choice::Pointer, &screens, None), Some(0), "the pointer off every screen");
        assert_eq!(pick(&Choice::Pointer, &screens, Some(9)), Some(0));
        assert_eq!(pick(&Choice::Pointer, &[], Some(0)), None);
    }
}
