//! The one notice that a disk from an earlier version waits for its password before it moves to the chip's new way.

use std::path::Path;
use std::time::Duration;

use trindle_shared::chip_pin::after::{password_next, State, PASSWORD_NEXT, STATE};
use trindle_shared::luks_chip::{refused_disk, REFUSED};

use crate::ring::notify;
use crate::toolkit::event::{Flow, Loop};
use crate::toolkit::t;

pub const PANEL: &str = "hardware";
const TOLD: &str = "chip-waits-told";
const LOOK: Duration = Duration::from_secs(5);

fn waiting(state: Option<State>, refused: Option<String>, password_next: bool) -> Option<String> {
    let state = state.filter(|s| s.waits() && !password_next)?;
    (refused.as_deref() != Some(state.uuid.as_str())).then_some(state.uuid)
}

fn waiting_now() -> Option<String> {
    waiting(State::read(Path::new(STATE), 0), refused_disk(Path::new(REFUSED), 0), password_next(Path::new(PASSWORD_NEXT), 0))
}

fn due(waiting: Option<String>, administrator: bool, told: &str) -> Option<String> {
    waiting.filter(|uuid| administrator && told.trim() != uuid)
}

#[derive(Debug, PartialEq)]
enum Look {
    Holds,
    Told,
    Back,
}

fn look(waiting: Option<String>, uuid: &str, listed: bool) -> Look {
    match (listed, waiting.as_deref() == Some(uuid)) {
        (false, _) => Look::Told,
        (true, true) => Look::Holds,
        (true, false) => Look::Back,
    }
}

pub fn tell(lp: &Loop) {
    let told = crate::common::files::trindle_config().join(TOLD);
    let before = std::fs::read_to_string(&told).unwrap_or_default();
    let Some(uuid) = due(waiting_now(), crate::common::sharing::administrator(), &before) else { return };
    let id = notify::say_settings(t!("settings-hardware-chip"), t!("settings-hardware-chip-move-line"), PANEL);
    lp.every(LOOK, move || {
        match look(waiting_now(), &uuid, notify::list().iter().any(|n| n.id == id)) {
            Look::Holds => return Flow::Continue,
            Look::Told => {
                let _ = crate::common::files::write_text(&told, &uuid);
            }
            Look::Back => notify::take_back(id),
        }
        Flow::Stop
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use trindle_shared::chip_pin::after::Kind;

    const UUID: &str = "0b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b";

    fn state(kind: Kind, moved: bool, dead: bool) -> State {
        State { uuid: UUID.into(), kind, code: false, moved, dead }
    }

    #[test]
    fn a_disk_waits_by_roots_notes_only_where_the_cards_plain_line_holds() {
        let other = Some("1b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b".to_string());
        for kind in [Kind::Old, Kind::OldPin] {
            assert_eq!(waiting(Some(state(kind, false, false)), None, false), Some(UUID.to_string()), "{kind:?}");
            assert_eq!(waiting(Some(state(kind, false, false)), other.clone(), false), Some(UUID.to_string()), "another disk was refused");
            assert_eq!(waiting(Some(state(kind, false, false)), Some(UUID.to_string()), false), None, "the box asked at this start");
            assert_eq!(waiting(Some(state(kind, false, false)), None, true), None, "the next start asks for the password");
            assert_eq!(waiting(Some(state(kind, true, false)), None, false), None, "kept for its move");
            assert_eq!(waiting(Some(state(kind, false, true)), None, false), None, "the older key no longer opens it: the card says so");
        }
        for kind in [Kind::New, Kind::NewPin, Kind::Lost, Kind::LostPin] {
            assert_eq!(waiting(Some(state(kind, false, false)), None, false), None, "{kind:?}");
        }
        assert_eq!(waiting(None, None, false), None, "no encrypted disk the chip opens");
    }

    #[test]
    fn the_notice_is_due_once_for_an_administrator_on_a_waiting_disk() {
        let waits = || Some(UUID.to_string());
        assert_eq!(due(waits(), true, ""), waits());
        assert_eq!(due(waits(), true, "1b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b\n"), waits(), "told of another disk");
        assert_eq!(due(waits(), true, &format!("{UUID}\n")), None, "told of this disk before");
        assert_eq!(due(waits(), false, ""), None, "not an administrator");
        assert_eq!(due(None, true, ""), None, "no disk waits");
    }

    #[test]
    fn only_the_persons_own_close_or_press_counts_as_told() {
        let waits = || Some(UUID.to_string());
        assert_eq!(look(waits(), UUID, true), Look::Holds);
        assert_eq!(look(waits(), UUID, false), Look::Told, "closed, deleted or pressed, on the ring or the bar's card");
        assert_eq!(look(None, UUID, false), Look::Told, "pressed, and the disk kept for its move since");
        assert_eq!(look(None, UUID, true), Look::Back);
        assert_eq!(look(Some("1b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b".to_string()), UUID, true), Look::Back, "another disk");
    }

    #[test]
    fn the_notice_comes_back_at_each_log_in_until_the_person_closes_it() {
        let waits = || Some(UUID.to_string());
        let mut told = String::new();
        assert_eq!(due(waits(), true, &told), waits(), "said");
        assert_eq!(due(waits(), true, &told), waits(), "the ring started again before it was closed: said again");
        assert_eq!(look(None, UUID, true), Look::Back, "an update's note: taken back, nothing written");
        assert_eq!(due(None, true, &told), None, "not said while the next start asks for the password");
        assert_eq!(due(waits(), true, &told), waits(), "said again once the disk waits again");
        if look(waits(), UUID, false) == Look::Told {
            told = format!("{UUID}\n");
        }
        assert_eq!(due(waits(), true, &told), None, "closed: never again for this disk");
    }

    #[test]
    fn only_close_and_clear_all_take_the_notice_out_of_the_list() {
        let read = |file: &str| std::fs::read_to_string(crate::common::source::path_of(file)).unwrap();
        let actions = read("ring/notes/actions.rs");
        assert!(actions.contains("Act::Close => {\n                notify::closed_by_person(id);"), "Close");
        assert!(actions.contains("for id in &gone {\n                    notify::closed_by_person(*id);"), "Clear all, for each one it closed");
        let calls = |file: &str| read(file).matches("closed_by_person(").count();
        assert_eq!(calls("ring/notes/actions.rs"), 2);
        for file in ["ring/notes/mod.rs", "ring/notes/moving.rs", "ring/notes/card.rs", "ring/notes/keeps.rs", "ring/notes/keyboard.rs", "ring/stack.rs"] {
            assert_eq!(calls(file), 0, "{file}: a circle that leaves by itself closes nothing");
        }
    }

    #[test]
    fn help_says_the_notice_as_it_is() {
        let help = crate::common::help_pages::section("settings#security-chip").expect("Help's Security chip section");
        assert!(help.contains(&format!("\"{}\"", t!("settings-hardware-chip-move-line"))), "Help does not quote the card's line");
        assert!(help.contains("An administrator is told the same by a notification at log in, until it is closed; pressing it opens Settings, Hardware."), "Help does not say the notice");
    }

    #[test]
    fn the_notice_is_the_cards_own_words_and_leads_to_its_page() {
        let source = include_str!("chip_waits.rs");
        let tell = source.split_once("pub fn tell(").unwrap().1.split_once("\n}\n").unwrap().0;
        assert!(tell.contains(r#"notify::say_settings(t!("settings-hardware-chip"), t!("settings-hardware-chip-move-line"), PANEL)"#), "{tell}");
        let pages = include_str!("../settings/panels/mod.rs");
        assert!(pages.contains(&format!(r#"("{PANEL}", page::<hardware::Hardware>)"#)), "Settings has the page, and the card is on it");
        assert!(include_str!("../settings/panels/hardware/chip.rs").contains(r#"t!("settings-hardware-chip-move-line")"#), "the card's own line");
    }
}
