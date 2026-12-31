//! Tests.

use super::*;
use crate::common::no_driver::{Device, Inventory, Kind, State};

fn device(kind: Kind, id: &str, state: State, problem: Option<&str>) -> Device {
    Device { kind, id: id.into(), name: None, driver: None, state, problem: problem.map(Into::into) }
}

fn some_devices() -> Inventory {
    Inventory {
        devices: vec![
            device(Kind::Graphics, "8086:9a49", State::Working, None),
            device(Kind::Sound, "8086:51c8", State::NoFirmware, Some("Missing sound firmware: intel/sof/x.ri.")),
            device(Kind::Network, "14c3:7902", State::NoDriver, Some("No driver.")),
        ],
        loose: Vec::new(),
        wl_ready: false,
    }
}

fn cards_of(inv: Inventory) -> Vec<Option<String>> {
    cards_on(panels::hardware::Hardware::with(inv))
}

fn cards_on(page: panels::hardware::Hardware) -> Vec<Option<String>> {
    let s = showing(Box::new(page), 900.0);
    let mut ui = Ui::new(s.view(), Theme::new(false, "#fbc711"));
    ui.lay_at(900, 900);
    ui.puzzle_cards_named().into_iter().map(|c| c.0).collect()
}

#[test]
fn the_page_has_a_card_for_each_kind_present_and_one_for_the_problems() {
    let cards = cards_of(some_devices());
    let has = |name: &str| cards.contains(&Some(crate::settings::ui::card_key(name)));
    assert!(has(t!("settings-hardware-kind-graphics")) && has(t!("settings-hardware-kind-sound")) && has(t!("settings-hardware-kind-network")), "{cards:?}");
    assert!(!has(t!("settings-hardware-kind-storage")) && !has(t!("settings-hardware-kind-camera")), "{cards:?}");
    assert!(cards.contains(&None), "no card for the problems: {cards:?}");
}

#[test]
fn a_computer_with_nothing_wrong_has_no_problems_card() {
    let inv = Inventory { devices: vec![device(Kind::Graphics, "8086:9a49", State::Working, None)], loose: Vec::new(), wl_ready: false };
    assert!(!cards_of(inv).contains(&None));
}

#[test]
fn hardware_is_listed_under_devices() {
    let group = page_groups().into_iter().find(|g| g.1.contains(&"hardware")).map(|g| g.0);
    assert_eq!(group, Some(t!("settings-window-group-devices")));
}

fn hardware() -> panels::hardware::Hardware {
    panels::hardware::Hardware::with(some_devices())
}

fn said(page: panels::hardware::Hardware) -> String {
    showing(Box::new(page), 900.0).view().said().join("\n")
}

pub(crate) fn said_from_notes(notes: [&std::path::Path; 4], owner: u32) -> String {
    said(hardware().chip_read(notes, owner))
}

#[test]
fn the_chip_card_shows_while_the_older_way_waits_to_move_after_a_refusal_or_a_change_and_for_the_phone_code() {
    use trindle_shared::chip_pin::after::Kind;
    let chip = Some(crate::settings::ui::card_key(t!("settings-hardware-chip")));
    let on = |page: panels::hardware::Hardware| cards_on(page).contains(&chip);
    assert!(!on(hardware()), "no note, no card");
    assert!(on(hardware().chip_state(Kind::Old, false)) && on(hardware().chip_state(Kind::OldPin, false)));
    assert!(on(hardware().chip_state(Kind::Old, true)), "the word that it moved");
    assert!(!on(hardware().chip_state(Kind::New, false)), "nothing to say on the chip's way");
    assert!(on(hardware().chip_state(Kind::New, false).chip_refused()));
    assert!(on(hardware().chip_state(Kind::New, false).chip_changed()));
    assert!(on(hardware().chip_state(Kind::NewPin, false)), "the phone code row");
    let code = t!("settings-hardware-chip-code");
    assert!(said(hardware().chip_state(Kind::NewPin, false)).contains(code) && !said(hardware().chip_state(Kind::OldPin, false)).contains(code), "only the chip's way with a PIN has a phone code");
}

#[test]
fn the_move_card_has_the_agreed_boxes_for_a_disk_with_and_without_a_pin() {
    use trindle_shared::chip_pin::after::Kind;
    let plain = said(hardware().chip_state(Kind::Old, false));
    for word in [t!("settings-hardware-chip-move-line"), t!("settings-hardware-chip-password"), t!("settings-hardware-chip-move"), t!("settings-hardware-chip-forgotten"),
                 t!("settings-hardware-chip-new-password"), t!("settings-hardware-chip-repeat"), t!("settings-hardware-chip-set-password")] {
        assert!(plain.contains(word), "{word}: {plain}");
    }
    assert!(!plain.contains(t!("settings-hardware-chip-pin")) && !plain.contains(t!("settings-hardware-chip-old-pin")), "{plain}");
    let with_pin = said(hardware().chip_state(Kind::OldPin, false));
    for word in [t!("settings-hardware-chip-move-line"), t!("settings-hardware-chip-password"), t!("settings-hardware-chip-move"), t!("settings-hardware-chip-old-pin")] {
        assert!(with_pin.contains(word), "{word}: {with_pin}");
    }
    assert!(!with_pin.contains(t!("settings-hardware-chip-pin-again")), "no new PIN on the card: {with_pin}");
    let again = said(hardware().chip_state(Kind::LostPin, false));
    assert!(again.contains(t!("settings-hardware-chip-pin")) && again.contains(t!("settings-hardware-chip-pin-again")), "a disk taking the chip again gets its new PIN here: {again}");
    let moved = said(hardware().chip_state(Kind::Old, true));
    assert!(moved.contains(t!("settings-hardware-chip-moved")) && !moved.contains(t!("settings-hardware-chip-password")), "{moved}");
}

#[test]
fn a_dead_older_key_is_said_and_the_chip_offered_again() {
    use trindle_shared::chip_pin::{after::Kind, rule::Unfit};
    let plain = said(hardware().chip_state(Kind::Old, false).chip_dead());
    for word in [t!("settings-hardware-chip-dead"), t!("settings-hardware-chip-password"), t!("settings-hardware-chip-again")] {
        assert!(plain.contains(word), "{word}: {plain}");
    }
    for word in [t!("settings-hardware-chip-move-line"), t!("settings-hardware-chip-move"), t!("settings-hardware-chip-pin"), t!("settings-hardware-chip-forgotten")] {
        assert!(!plain.contains(word), "{word}: {plain}");
    }
    let with_pin = said(hardware().chip_state(Kind::OldPin, false).chip_dead());
    for word in [t!("settings-hardware-chip-dead"), t!("settings-hardware-chip-pin"), t!("settings-hardware-chip-pin-again"), t!("settings-hardware-chip-again")] {
        assert!(with_pin.contains(word), "{word}: {with_pin}");
    }
    assert!(!with_pin.contains(t!("settings-hardware-chip-forgotten")), "{with_pin}");
    let unfit = said(hardware().chip_state(Kind::Old, false).chip_dead().chip_unfit(Unfit::Bios));
    assert!(!unfit.contains(t!("settings-hardware-chip-forgotten")), "{unfit}");
}

#[test]
fn a_secure_boot_change_is_said_and_keys_are_approved_on_a_second_press() {
    use trindle_shared::chip_pin::after::Kind;
    for kind in [Kind::New, Kind::NewPin] {
        let off = said(hardware().chip_state(kind, false).chip_secure_boot(true).chip_refused());
        assert!(off.contains(t!("settings-hardware-chip-secure-boot-off")), "{off}");
        for not in [t!("settings-hardware-chip-repair"), t!("settings-hardware-chip-again"), t!("settings-hardware-chip-refused")] {
            assert!(!off.contains(not), "{not}: {off}");
        }
        let keys = said(hardware().chip_state(kind, false).chip_secure_boot(false).chip_refused());
        assert!(keys.contains(t!("settings-hardware-chip-secure-boot")) && keys.contains(t!("settings-hardware-chip-again")), "{keys}");
        assert!(!keys.contains(t!("settings-hardware-chip-repair")) && !keys.contains(t!("settings-hardware-chip-refused")), "{keys}");
        let both = said(hardware().chip_state(kind, false).chip_secure_boot(false).chip_firmware());
        assert!(both.contains(t!("settings-hardware-chip-both")) && !both.contains(t!("settings-hardware-chip-firmware")), "{both}");
    }
    let mut armed = hardware().chip_state(Kind::New, false).chip_secure_boot(false).chip_refused().chip_asking().chip_typed("right", "", "");
    assert_eq!(armed.again_answer().map(|a| a.map(|p| p.to_string())), Ok(None), "the first press only arms it");
    assert!(said(armed).contains(t!("settings-hardware-chip-secure-boot-confirm")));
    let dead = said(hardware().chip_state(Kind::Old, false).chip_dead().chip_secure_boot(false));
    assert!(dead.contains(t!("settings-hardware-chip-secure-boot")) && !dead.contains(t!("settings-hardware-chip-repair")), "{dead}");
}

#[test]
fn the_card_says_before_the_restart_that_the_next_start_asks_for_the_password() {
    use trindle_shared::chip_pin::after::Kind;
    for kind in [Kind::Old, Kind::OldPin] {
        let card = said(hardware().chip_state(kind, false).chip_password_next());
        assert!(card.contains(t!("settings-hardware-chip-password-next")) && !card.contains(t!("settings-hardware-chip-move-line")), "{card}");
        assert!(card.contains(t!("settings-hardware-chip-forgotten")) && card.contains(t!("settings-hardware-chip-move")), "{card}");
        assert!(!card.contains(t!("settings-hardware-chip-move-after")), "{card}");
        let waiting = said(hardware().chip_state(kind, false));
        assert!(waiting.contains(t!("settings-hardware-chip-move-line")) && waiting.contains(t!("settings-hardware-chip-move-after")), "what the move changes is said beside Move: {waiting}");
    }
    for kind in [Kind::Lost, Kind::LostPin] {
        assert!(!said(hardware().chip_state(kind, false)).contains(t!("settings-hardware-chip-move-after")), "nothing moves where the chip is used again");
    }
    for kind in [Kind::New, Kind::NewPin] {
        let card = said(hardware().chip_state(kind, false).chip_password_next());
        assert!(card.contains(t!("settings-hardware-chip-password-next")) && !card.contains(t!("settings-hardware-chip-move")), "a moved disk after a new kernel or boot menu: {card}");
    }
    assert!(!said(hardware().chip_state(Kind::New, false)).contains(t!("settings-hardware-chip-password-next")), "nothing where the chip opens the next start");
}

#[test]
fn a_disk_with_no_chip_key_left_offers_the_chip_again() {
    use trindle_shared::chip_pin::after::Kind;
    let plain = said(hardware().chip_state(Kind::Lost, false));
    for word in [t!("settings-hardware-chip-lost"), t!("settings-hardware-chip-password"), t!("settings-hardware-chip-again")] {
        assert!(plain.contains(word), "{word}: {plain}");
    }
    for word in [t!("settings-hardware-chip-pin"), t!("settings-hardware-chip-forgotten"), t!("settings-hardware-chip-move"), t!("settings-hardware-chip-code")] {
        assert!(!plain.contains(word), "{word}: {plain}");
    }
    let with_pin = said(hardware().chip_state(Kind::LostPin, false));
    for word in [t!("settings-hardware-chip-lost"), t!("settings-hardware-chip-pin"), t!("settings-hardware-chip-pin-again"), t!("settings-hardware-chip-again")] {
        assert!(with_pin.contains(word), "{word}: {with_pin}");
    }
    assert!(!with_pin.contains(t!("settings-hardware-chip-forgotten")) && !with_pin.contains(t!("settings-hardware-chip-code")), "{with_pin}");
    let done = said(hardware().chip_state(Kind::LostPin, true));
    assert!(done.contains(t!("settings-hardware-chip-done")) && !done.contains(t!("settings-hardware-chip-moved")) && !done.contains(t!("settings-hardware-chip-password")), "{done}");
}

#[test]
fn changed_start_up_files_are_offered_a_repair() {
    use trindle_shared::chip_pin::after::Kind;
    let repair = t!("settings-hardware-chip-repair");
    for page in [hardware().chip_state(Kind::Lost, false).chip_changed(), hardware().chip_state(Kind::Old, false).chip_changed()] {
        let text = said(page);
        assert!(text.contains(repair) && text.contains(t!("settings-hardware-chip-changed")), "{text}");
    }
    let both = said(hardware().chip_state(Kind::New, false).chip_changed().chip_refused());
    assert!(both.contains(t!("settings-hardware-chip-changed")) && both.contains(repair) && !both.contains(t!("settings-hardware-chip-refused")), "changed files are why it refused: {both}");
    let unusual = said(hardware().chip_state(Kind::New, false).chip_unusual().chip_refused());
    assert!(unusual.contains(t!("settings-hardware-chip-unusual")) && unusual.contains(repair) && !unusual.contains(t!("settings-hardware-chip-refused")), "{unusual}");
    let refused = said(hardware().chip_state(Kind::New, false).chip_changed());
    assert!(refused.contains(repair) && refused.contains(t!("settings-hardware-chip-again")), "{refused}");
    for page in [hardware().chip_state(Kind::Lost, false), hardware().chip_state(Kind::New, false).chip_refused()] {
        let text = said(page);
        assert!(!text.contains(repair), "{text}");
    }
}

#[test]
fn an_unusual_start_is_offered_a_repair_without_saying_the_files_changed() {
    use trindle_shared::chip_pin::after::Kind;
    let repair = t!("settings-hardware-chip-repair");
    for page in [hardware().chip_state(Kind::Old, false).chip_unusual(), hardware().chip_state(Kind::Lost, false).chip_unusual(),
                 hardware().chip_state(Kind::New, false).chip_unusual(), hardware().chip_state(Kind::NewPin, false).chip_unusual()] {
        let text = said(page);
        assert!(text.contains(repair) && text.contains(t!("settings-hardware-chip-unusual")), "{text}");
        assert!(!text.contains(t!("settings-hardware-chip-changed")), "{text}");
    }
}

#[test]
fn the_move_is_sent_only_with_the_password_and_for_a_pin_disk_taking_the_chip_again_a_new_pin_typed_twice() {
    use trindle_shared::chip_pin::after::Kind;
    let sent = |kind, password: &str, one: &str, two: &str| hardware().chip_state(kind, false).chip_typed(password, one, two).move_answer().map(|s| s.to_string());
    assert_eq!(sent(Kind::Old, "river stone", "", ""), Ok("river stone".to_string()));
    assert_eq!(sent(Kind::Old, "", "", ""), Err(t!("settings-hardware-chip-type")));
    assert_eq!(sent(Kind::OldPin, "river stone", "", ""), Ok("river stone".to_string()));
    assert_eq!(sent(Kind::OldPin, "", "", ""), Err(t!("settings-hardware-chip-type")));
    assert_eq!(sent(Kind::LostPin, "river stone", "246810", ""), Err(t!("settings-hardware-chip-pin-mismatch")));
    assert_eq!(sent(Kind::LostPin, "river stone", "24a8", "24a8"), Err(t!("admin-chip-pin")));
    assert_eq!(sent(Kind::LostPin, "river stone", "2468", "2468"), Err(t!("admin-chip-pin")), "a new PIN is 6 digits or more");
    assert_eq!(sent(Kind::LostPin, "", "246810", "246810"), Err(t!("settings-hardware-chip-type")));
    assert_eq!(sent(Kind::LostPin, "river stone", "246810", "246811"), Err(t!("settings-hardware-chip-pin-mismatch")));
    assert_eq!(sent(Kind::LostPin, "river stone", "246810", "246810"), Ok("river stone\n246810".to_string()));
    assert_eq!(sent(Kind::Lost, "river stone", "", ""), Ok("river stone".to_string()));
}

#[test]
fn a_new_password_is_sent_only_typed_twice_and_for_a_pin_disk_with_its_pin() {
    use trindle_shared::chip_pin::after::Kind;
    let sent = |kind, pin: &str, one: &str, two: &str| hardware().chip_state(kind, false).chip_forgotten(pin, one, two).forgotten_answer().map(|s| s.to_string());
    assert_eq!(sent(Kind::Old, "", "fresh start", "fresh start"), Ok("fresh start".to_string()));
    assert_eq!(sent(Kind::Old, "", "", ""), Err(t!("settings-hardware-chip-type-new")));
    assert_eq!(sent(Kind::Old, "", "fresh start", "fresh stat"), Err(t!("settings-hardware-chip-password-mismatch")));
    assert_eq!(sent(Kind::OldPin, "2468", "fresh start", "fresh start"), Ok("2468\nfresh start".to_string()), "an older PIN of 4 or 5 digits still opens");
    assert_eq!(sent(Kind::OldPin, "24a8", "fresh start", "fresh start"), Err(t!("admin-chip-wrong-pin")));
    assert_eq!(sent(Kind::OldPin, "", "fresh start", "fresh start"), Err(t!("admin-chip-wrong-pin")));
}

#[test]
fn a_disk_on_the_chips_way_offers_the_chip_again_with_the_reason_and_no_pin() {
    use trindle_shared::chip_pin::after::Kind;
    let refused = said(hardware().chip_state(Kind::New, false).chip_refused());
    assert!(refused.contains(t!("settings-hardware-chip-refused")) && refused.contains(t!("settings-hardware-chip-again")), "{refused}");
    let changed = said(hardware().chip_state(Kind::NewPin, false).chip_changed());
    assert!(changed.contains(t!("settings-hardware-chip-changed")) && changed.contains(t!("settings-hardware-chip-again")), "{changed}");
    let firmware = said(hardware().chip_state(Kind::New, false).chip_firmware());
    assert!(firmware.contains(t!("settings-hardware-chip-firmware")) && firmware.contains(t!("settings-hardware-chip-again")), "{firmware}");
    assert!(!firmware.contains(t!("settings-hardware-chip-repair")), "a repair of the start-up files cannot help: {firmware}");
    let open = said(hardware().chip_state(Kind::NewPin, false).chip_changed().chip_asking());
    assert!(open.contains(t!("settings-hardware-chip-password")) && !open.contains(t!("settings-hardware-chip-pin")), "no new PIN for the chip's way: {open}");
    for card in [refused, changed, firmware, open, said(hardware().chip_state(Kind::New, true)), said(hardware().chip_state(Kind::NewPin, false))] {
        assert!(!card.contains(t!("settings-hardware-chip-forgotten")) && !card.contains(t!("settings-hardware-chip-new-password")), "{card}");
    }
    let help = crate::common::help_pages::section("settings#security-chip").unwrap();
    assert!(help.contains("Settings cannot replace the disk password") && help.contains(t!("settings-hardware-chip-forgotten")), "Help does not say it");
}

#[test]
fn a_firmware_change_says_what_to_check_and_is_approved_only_at_a_second_press() {
    use trindle_shared::chip_pin::after::Kind;
    let page = || hardware().chip_state(Kind::New, false).chip_refused().chip_firmware();
    let card = said(page());
    assert!(card.contains(t!("settings-hardware-chip-firmware")) && !card.contains(t!("settings-hardware-chip-refused")), "{card}");
    let mut typed = page().chip_asking().chip_typed("right", "", "");
    assert_eq!(typed.again_answer().map(|a| a.map(|p| p.to_string())), Ok(None), "the first press only arms it");
    let armed = said(typed);
    assert!(armed.contains(t!("settings-hardware-chip-firmware-confirm")) && !armed.contains(t!("settings-hardware-chip-again")), "{armed}");
    let mut twice = page().chip_asking().chip_typed("right", "", "");
    let _ = twice.again_answer();
    assert_eq!(twice.again_answer().map(|a| a.map(|p| p.to_string())), Ok(Some("right".to_string())), "the second press sends it");
    let mut files = hardware().chip_state(Kind::New, false).chip_refused().chip_asking().chip_typed("right", "", "");
    assert_eq!(files.again_answer().map(|a| a.map(|p| p.to_string())), Ok(Some("right".to_string())), "a refusal with the firmware unchanged asks once");
    let mut empty = page().chip_asking();
    assert_eq!(empty.again_answer().map(|a| a.map(|p| p.to_string())), Err(t!("settings-hardware-chip-type")), "nothing typed arms nothing");
    assert!(!said(empty).contains(t!("settings-hardware-chip-firmware-confirm")));
}

#[test]
fn the_chip_is_never_offered_where_the_firmware_can_never_let_it_unlock() {
    use trindle_shared::chip_pin::after::Kind;
    use trindle_shared::chip_pin::rule::Unfit;
    for (unfit, reason) in [(Unfit::Bios, t!("settings-hardware-chip-bios")), (Unfit::Small, t!("settings-hardware-chip-32"))] {
        let old = said(hardware().chip_state(Kind::OldPin, false).chip_unfit(unfit));
        assert!(old.contains(reason) && old.contains(t!("settings-hardware-chip-forgotten")), "{old}");
        assert!(!old.contains(t!("settings-hardware-chip-move")) && !old.contains(t!("settings-hardware-chip-move-line")), "{old}");
        for page in [hardware().chip_state(Kind::Lost, false).chip_unfit(unfit), hardware().chip_state(Kind::New, false).chip_refused().chip_unfit(unfit),
                     hardware().chip_state(Kind::NewPin, false).chip_changed().chip_unfit(unfit)] {
            let text = said(page);
            assert!(text.contains(reason), "{text}");
            for word in [t!("settings-hardware-chip-again"), t!("settings-hardware-chip-password"), t!("settings-hardware-chip-move")] {
                assert!(!text.contains(word), "{word}: {text}");
            }
        }
    }
}

#[test]
fn an_older_key_not_removed_is_said_on_the_card() {
    use trindle_shared::chip_pin::after::Kind;
    for kind in [Kind::New, Kind::NewPin] {
        let shown = said(hardware().chip_state(kind, false).chip_older_left());
        assert!(shown.contains(t!("settings-hardware-chip-older-left")), "{shown}");
        assert!(!said(hardware().chip_state(kind, false)).contains(t!("settings-hardware-chip-older-left")));
    }
}

#[test]
fn a_changed_header_is_said_where_the_move_is_asked() {
    use trindle_shared::chip_pin::after::Kind;
    let header = said(hardware().chip_state(Kind::OldPin, false).chip_header());
    assert!(header.contains(t!("settings-hardware-chip-header")) && header.contains(t!("settings-hardware-chip-move")), "{header}");
    assert!(!header.contains(t!("settings-hardware-chip-move-line")), "the older way no longer unlocks: {header}");
}

#[test]
fn the_phone_code_shows_on_request_for_a_pin_disk_and_is_wiped_with_the_page() {
    use trindle_shared::chip_pin::after::Kind;
    let none = said(hardware().chip_state(Kind::NewPin, false));
    assert!(none.contains(t!("settings-hardware-chip-code")) && none.contains(t!("settings-hardware-chip-code-show")), "{none}");
    assert!(!said(hardware().chip_state(Kind::New, false).chip_changed()).contains(t!("settings-hardware-chip-code")), "only with a PIN");
    let secret = b"12345678901234567890";
    let shown = said(hardware().chip_state(Kind::NewPin, false).chip_code(secret));
    assert!(shown.contains("GEZD GNBV GY3T QOJQ GEZD GNBV GY3T QOJQ"), "{shown}");
    assert!(!shown.contains(t!("settings-hardware-chip-code-show")), "showing it again is by hiding it first: {shown}");
    let mut s = showing(Box::new(hardware().chip_state(Kind::NewPin, false).chip_code(secret).chip_typed("river stone", "246810", "246810")), 900.0);
    s.pages[0].hidden(&mut s.kit);
    let page = s.pages[0].as_any_mut().downcast_mut::<panels::hardware::Hardware>().unwrap();
    assert!(!page.chip_holds_secrets(), "the code and everything typed are wiped when the page is left");
}

#[test]
fn the_start_up_screen_names_the_button_settings_has() {
    let fix = trindle_toolkit::t!("unlock-chip-refused-fix");
    assert!(fix.contains(t!("settings-hardware-title")) && fix.contains(t!("settings-hardware-chip-again")), "{fix}");
}

#[test]
fn the_wifi_driver_card_offers_the_install_and_with_secure_boot_the_key_steps_first() {
    let inv = |ready| Inventory { devices: vec![device(Kind::Network, "14e4:43a0", State::NoDriver, Some("Broadcom needs its driver."))], loose: Vec::new(), wl_ready: ready };
    let card = Some(crate::settings::ui::card_key(t!("settings-hardware-wl")));
    assert!(!cards_of(inv(false)).contains(&card));
    assert!(cards_of(inv(true)).contains(&card));
    let said = |page: panels::hardware::Hardware| showing(Box::new(page), 900.0).view().said().join("\n");
    let plain = said(panels::hardware::Hardware::with(inv(true)));
    assert!(plain.contains(t!("settings-hardware-wl-install")) && !plain.contains("Enroll MOK"), "{plain}");
    let secure = said(panels::hardware::Hardware::with(inv(true)).with_secure_boot(false));
    assert!(secure.contains(t!("settings-hardware-wl-install")) && secure.contains("Enroll MOK") && secure.contains("1. "), "{secure}");
    let stick = said(panels::hardware::Hardware::with(inv(true)).with_secure_boot(true));
    assert!(stick.contains(t!("admin-wl-stick-secure-boot")) && !stick.contains(t!("settings-hardware-wl-install")), "{stick}");
}

#[test]
#[ignore = "writes pictures to TRINDLE_SHOTS and asserts nothing; run it by hand with --ignored"]
fn shoot_chip_card() {
    use trindle_shared::chip_pin::after::Kind;
    let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/style-check".into()));
    std::fs::create_dir_all(&out).unwrap();
    let states: Vec<(&str, panels::hardware::Hardware)> = vec![
        ("move", hardware().chip_state(Kind::Old, false)),
        ("move-pin", hardware().chip_state(Kind::OldPin, false).chip_typed("river stone", "246810", "246811")),
        ("moved", hardware().chip_state(Kind::Old, true)),
        ("again", hardware().chip_state(Kind::New, false).chip_changed()),
        ("code", hardware().chip_state(Kind::NewPin, false)),
        ("code-shown", hardware().chip_state(Kind::NewPin, false).chip_code(b"12345678901234567890")),
    ];
    for (name, page) in states {
        let s = showing(Box::new(page), 900.0);
        let mut ui = Ui::new(s.view(), Theme::new(true, "#fbc711"));
        let mut pix = tiny_skia::Pixmap::new(1100, 900).unwrap();
        ui.paint(&mut pix.as_mut(), 1.0);
        pix.save_png(out.join(format!("chip-card-{name}.png"))).unwrap();
    }
}
