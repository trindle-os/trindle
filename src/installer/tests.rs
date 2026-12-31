//! Tests for the installer's window.

use super::pages::{keep_words, matching, ready_sentence};
use super::*;
use crate::common::shipped_languages::in_language;
use crate::toolkit::theme::Theme;
use crate::toolkit::ui::Ui;
use crate::toolkit::widget::Tone;

#[test]
fn warns_before_a_disk_is_replaced() {
    let erase = Some(Where::Erase { disk: "/dev/sda".into() });
    assert_eq!(ready_sentence(&erase, None), ("Everything on /dev/sda will be replaced.".to_string(), Tone::Warn));
    assert_eq!(ready_sentence(&Some(Where::Beside { part: "/dev/sda3".into(), leave: 1 }), None).1, Tone::Warn);
    assert_eq!(ready_sentence(&None, None).1, Tone::Problem);
}

#[test]
fn the_last_page_names_the_disk_by_model_size_and_what_is_on_it() {
    let part = plan::Part { dev: "/dev/sda1".into(), size: 100 * plan::GIB, fstype: "ntfs".into(), ..plan::Part::default() };
    let disk = Disk { dev: "/dev/sda".into(), model: "Example disk".into(), size: 500 * plan::GIB, parts: vec![part], ..Disk::default() };
    let (words, tone) = ready_sentence(&Some(Where::Erase { disk: "/dev/sda".into() }), Some(&disk));
    assert_eq!(tone, Tone::Warn);
    assert!(words.contains("Example disk") && words.contains("/dev/sda") && words.contains("Windows"), "{words}");
}

#[test]
fn reminds_about_the_disk_password_only_when_there_is_one() {
    assert_eq!(keep_words(Lock::None), None);
    assert!(keep_words(Lock::Password).is_some_and(|w| w.contains("write the disk password down")));
    assert!(keep_words(Lock::Chip).is_some_and(|w| w.contains("chip")));
}

fn fake_machine() -> Machine {
    let part = plan::Part { dev: "/dev/sda2".into(), size: 400 * plan::GIB, used: 60 * plan::GIB,
                            fstype: "ntfs".into(), ..plan::Part::default() };
    let disk = Disk { dev: "/dev/sda".into(), model: "Example disk".into(), size: 500 * plan::GIB,
                      parts: vec![part], ..Disk::default() };
    Machine {
        locales: vec![("en_GB.UTF-8".into(), "English UK".into()),
                      ("fr_FR.UTF-8".into(), "French (France)".into())],
        tongues: vec![("en".into(), "English".into()), ("fr".into(), "Français".into())],
        keyboards: vec![("gb\t".into(), "English (UK)".into())],
        zones: vec![("Europe/London".into(), "Europe/London".into())],
        disks: vec![disk],
        chip: true,
        secure_boot: false,
        memory: 16,
        short_of_memory: false,
        uefi: true,
        small_firmware: false,
    }
}

fn installer(events: &Loop) -> Installer {
    let mut app = Installer::new("Trindle".into(), Theme::chosen().accent, fake_machine(), events.clone(),
                   events.post(|_: Msg| {}), events.post(|()| {}));
    app.read_disks = Vec::new;
    app.read_machine = fake_machine;
    app
}

#[test]
fn install_over_a_whole_disk_is_the_red_button() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.page = READY;
    app.plan.target = Some(Where::Erase { disk: "/dev/sda".into() });
    for armed in [false, true] {
        app.armed = armed;
        assert_eq!(app.foot().for_good(), [if armed { "Confirm install" } else { "Install" }], "armed {armed}");
    }
    app.plan.target = None;
    app.armed = false;
    assert!(app.foot().for_good().is_empty(), "Install is red with no disk to be replaced");
    app.plan.target = Some(Where::Erase { disk: "/dev/sda".into() });
    for page in (0..PAGE_COUNT).filter(|p| *p != READY) {
        app.page = page;
        assert!(app.foot().for_good().is_empty(), "the button on page {page} is red");
    }
}

#[test]
fn every_page_fits_the_window() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.plan.target = Some(Where::Erase { disk: "/dev/sda".into() });
    app.plan.lock = Lock::ChipPin;
    app.disk_one = Zeroizing::new("one".into());
    app.disk_two = Zeroizing::new("two".into());
    app.pin_one = Zeroizing::new("2468".into());
    app.pin_two = Zeroizing::new("1357".into());
    app.one = Zeroizing::new("correct horse".into());
    app.two = Zeroizing::new("correct horse battery".into());
    app.user = "Bad Name".into();
    for (page, name) in pages().iter().enumerate() {
        app.page = page;
        app.armed = page == READY;
        let ui = Ui::new(app.view(), Theme::chosen());
        let h = ui.natural_height(SIZE.0 as f32);
        assert!(h <= SIZE.1 as f32, "{name} is {h} tall");

    }
}

#[test]
fn every_page_has_a_name_and_one_sentence() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.plan.target = Some(Where::Erase { disk: "/dev/sda".into() });
    app.plan.lock = Lock::Password;
    for (page, name) in pages().iter().enumerate() {
        app.page = page;
        let said = app.body().said();
        assert!(said.len() > 1, "{name} says something");
        let sentence = &said[1];
        assert!(!sentence.trim_end_matches('.').contains(". "), "{name}: one sentence, not two: {sentence}");
    }
}

#[test]
fn install_progress_is_the_standard_ring_in_the_foot() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.page = RUNNING;
    app.share = 0.4;
    app.doing = "Copying the system".into();
    let said = app.foot().said();
    assert!(said.contains(&"40%".to_string()) && said.contains(&"Copying the system".to_string()), "{said:?}");
    app.fail("The installation stopped.");
    let said = app.foot().said();
    assert!(!said.iter().any(|s| s.ends_with('%')), "{said:?}");
    assert!(said.contains(&"The installation stopped.".to_string()));
}

#[test]
fn the_installer_draws_only_pairs_the_table_holds() {
    use crate::toolkit::theme::drawn;
    let events = Loop::new();
    drawn::none(drawn::in_every_look("the installer", 40, || {
        for right in [true, false] {
            let mut app = installer(&events);
            app.plan.target = Some(Where::Erase { disk: "/dev/sda".into() });
            app.plan.lock = if right { Lock::Password } else { Lock::ChipPin };
            app.pin_one = Zeroizing::new(if right { "2468" } else { "24a" }.into());
            app.plan.locale = "en_GB.UTF-8".into();
            app.disk_one = Zeroizing::new("river stone".into());
            app.disk_two = Zeroizing::new(if right { "river stone" } else { "river" }.into());
            app.full = "John Smith".into();
            app.user = if right { "john" } else { "Bad Name" }.into();
            app.host = "laptop".into();
            app.one = Zeroizing::new("correct horse".into());
            app.two = Zeroizing::new(if right { "correct horse" } else { "correct horse battery" }.into());
            app.share = 0.4;
            app.doing = "Copying the system".into();
            for (page, name) in pages().iter().enumerate() {
                app.page = page;
                app.roll_at.set(page as f32);
                app.armed = page == READY && !right;
                for slide in [0, 3] {
                    app.slide = slide;
                    drawn::window(&format!("{name}, {}, slide {slide}", if right { "typed right" } else { "typed wrong" }), app.view(), Theme::for_page("installer"), SIZE, false);
                    if page != RUNNING {
                        break;
                    }
                }
            }
            app.page = RUNNING;
            app.fail("The installation stopped.");
            drawn::window("failed", app.view(), Theme::for_page("installer"), SIZE, false);
        }
    }));
}

#[test]
#[ignore]
fn pictures_of_every_page() {
    let Some(dir) = std::env::var_os("INSTALLER_SHOTS").map(std::path::PathBuf::from) else { return };
    let _ = std::fs::create_dir_all(&dir);
    let bar = std::env::var_os("INSTALLER_BAR").is_some();
    crate::common::ring_or_bar::with_bar(bar, || every_page_into(&dir));
}

fn every_page_into(dir: &std::path::Path) {
    let events = Loop::new();
    let mut app = installer(&events);
    app.plan.target = Some(Where::Erase { disk: "/dev/sda".into() });
    app.plan.lock = Lock::Password;
    app.plan.locale = "en_GB.UTF-8".into();
    app.disk_one = Zeroizing::new("river stone".into());
    app.disk_two = Zeroizing::new("river stone".into());
    app.full = "John Smith".into();
    app.user = "john".into();
    app.host = "laptop".into();
    app.one = Zeroizing::new("correct horse".into());
    app.two = Zeroizing::new("correct horse".into());
    app.you_typed();
    if std::env::var_os("INSTALLER_ANSWERED").is_some() {
        app.update(Msg::Bar(false));
        app.update(Msg::Flatpak(true));
    }
    app.share = 0.4;
    app.doing = "Copying the system".into();
    for (page, name) in pages().iter().enumerate() {
        app.page = page;
        app.roll_at.set(page as f32);
        for slide in 0..super::tour::count() {
            app.slide = slide;
            let mut ui = Ui::new(app.view(), Theme::chosen());
            let (w, h) = (SIZE.0, SIZE.1);
            let mut px = tiny_skia::Pixmap::new(w, h).expect("pixmap");
            ui.paint(&mut px.as_mut(), 1.0);
            let rgba: Vec<u8> = px.pixels().iter().flat_map(|p| {
                let c = p.demultiply();
                [c.red(), c.green(), c.blue(), c.alpha()]
            }).collect();
            let file = dir.join(format!("installer-{page}-{}-{slide}.png", name.to_lowercase()));
            image::save_buffer_with_format(file, &rgba, w, h, image::ExtendedColorType::Rgba8, image::ImageFormat::Png)
                .expect("saved");
            if page != RUNNING {
                break;
            }
        }
    }
}

#[test]
fn a_list_search_finds_words_inside_names() {
    let items = vec![("en_GB".to_string(), "English UK".to_string()),
                     ("fr_FR".to_string(), "French (France)".to_string())];
    assert_eq!(matching(&items, "kingdom").len(), 1);
    assert_eq!(matching(&items, "uk").len(), 1);
    assert_eq!(matching(&items, "states").len(), 0);
    assert_eq!(matching(&items, "").len(), 2);
}

#[test]
fn the_chip_and_pin_asks_for_a_pin_of_digits_typed_twice() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.update(Msg::Lock(Lock::ChipPin));
    app.page = DISK_PASSWORD;
    app.update(Msg::DiskOne("river stone".to_string().into()));
    app.update(Msg::DiskTwo("river stone".to_string().into()));
    assert_eq!(app.missing(), Some(t!("installer-missing-pin")));
    app.update(Msg::PinOne("24a8".to_string().into()));
    assert!(app.view().said().iter().any(|w| w == t!("installer-pin-digits")));
    app.update(Msg::PinOne("2468".to_string().into()));
    assert!(app.view().said().iter().any(|w| w == t!("installer-pin-digits")), "a new PIN is 6 digits or more");
    app.update(Msg::PinOne("246810".to_string().into()));
    app.update(Msg::PinTwo("246811".to_string().into()));
    assert!(app.view().said().iter().any(|w| w == t!("installer-pin-mismatch")));
    assert!(app.plan.disk_pin.is_empty());
    app.update(Msg::PinTwo("246810".to_string().into()));
    assert_eq!(app.plan.disk_pin, "246810");
    assert_eq!(app.missing(), None);
    app.update(Msg::Lock(Lock::Password));
    assert!(app.plan.disk_pin.is_empty(), "no PIN goes with the password alone");
    assert!(!app.view().said().iter().any(|w| w == t!("installer-pin")), "no PIN box without the chip and PIN");
}

#[test]
fn the_chip_and_pin_refuses_a_disk_password_shaped_like_a_pin() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.update(Msg::Lock(Lock::ChipPin));
    app.page = DISK_PASSWORD;
    app.update(Msg::DiskOne("73914862".to_string().into()));
    app.update(Msg::DiskTwo("73914862".to_string().into()));
    assert!(app.plan.disk_password.is_empty());
    assert!(app.view().said().iter().any(|w| w == t!("installer-disk-password-like-pin")));
    app.update(Msg::Lock(Lock::Password));
    assert_eq!(app.plan.disk_password, "73914862");
    assert!(!app.view().said().iter().any(|w| w == t!("installer-disk-password-like-pin")));
}

#[test]
fn the_plan_for_the_helper_is_wiped_from_the_start() {
    let mut plan = Plan::default();
    plan.disk_password = "river stone".into();
    plan.disk_pin = "2468".into();
    let json: Zeroizing<String> = actions::plan_json(&plan);
    assert!(json.contains("\"disk_pin\":\"2468\"") && json.contains("river stone"));
    let back: Plan = serde_json::from_str(&json).unwrap();
    assert_eq!((back.disk_password.as_str(), back.disk_pin.as_str()), ("river stone", "2468"));
}

#[test]
fn the_ready_page_says_ring_or_bar_and_flatpak() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.update(Msg::Erase("/dev/sda".into()));
    app.page = READY;
    for (bar, flatpak) in [(false, false), (true, true)] {
        app.update(Msg::Bar(bar));
        app.update(Msg::Flatpak(flatpak));
        let said = app.view().said();
        let way = if bar { t!("settings-ring-where-bar") } else { t!("settings-ring-where-ring") };
        let added = if flatpak { t!("installer-ready-flatpak") } else { t!("installer-ready-no-flatpak") };
        assert!(said.iter().any(|w| w == way) && said.iter().any(|w| w == added), "{said:?}");
    }
}

#[test]
fn the_disk_password_counts_only_when_typed_twice_the_same() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.update(Msg::Lock(Lock::Password));
    app.page = DISK_PASSWORD;
    app.update(Msg::DiskOne("river stone".to_string().into()));
    assert!(app.missing().is_some());
    app.update(Msg::DiskTwo("river stone".to_string().into()));
    assert_eq!(app.plan.disk_password, "river stone");
    assert!(app.missing().is_none());
}

#[test]
fn the_sign_in_name_follows_the_name_until_edited() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.update(Msg::Full("John Smith".into()));
    assert_eq!(app.plan.username, "john");
    app.update(Msg::User("js".into()));
    app.update(Msg::Full("Jane Smith".into()));
    assert_eq!(app.plan.username, "js");
}

#[test]
fn with_32_bit_firmware_only_the_whole_disk_is_offered_and_the_page_says_why() {
    let events = Loop::new();
    let page = |small: bool| {
        let mut app = Installer::new("Trindle".into(), Theme::chosen().accent, Machine { small_firmware: small, ..fake_machine() },
                                     events.clone(), events.post(|_: Msg| {}), events.post(|()| {}));
        app.page = 1;
        format!("{:?}", app.body().said())
    };
    let (usual, small) = (page(false), page(true));
    assert!(usual.contains("Share disk with") && !usual.contains("32-bit"), "{usual}");
    assert!(small.contains("Erase the whole disk") && !small.contains("Share disk with"), "{small}");
    assert!(small.contains("The firmware is 32-bit, so Trindle needs the whole disk."), "{small}");
}

#[test]
fn install_asks_twice_and_sharing_a_disk_picks_its_option() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.update(Msg::Leave("/dev/sda2".into(), 100.0 * plan::GIB as f32));
    assert_eq!(app.plan.target, Some(Where::Beside { part: "/dev/sda2".into(), leave: 100 * plan::GIB }));
    app.page = READY;
    app.update(Msg::Install);
    assert!(app.armed && app.page == READY);
    app.update(Msg::Disarm(app.arms));
    assert!(!app.armed);
    app.page = 2;
    app.update(Msg::Next);
    assert_eq!(app.page, 4);
    app.update(Msg::Back);
    assert_eq!(app.page, 2);
}

#[test]
fn the_wipe_comes_first_and_past_it_there_is_stop_and_no_back() {
    let events = Loop::new();
    let mut app = installer(&events);
    const { assert!(READY < ABOUT_YOU && DISK_PASSWORD < READY) };
    let (helper, _lines) = std::sync::mpsc::channel();
    app.helper = Some(helper);
    app.share = 0.4;
    app.doing = "Copying the system".into();
    app.page = ABOUT_YOU;
    let said = app.foot().said();
    for word in ["Installing", "40%", "Copying the system", "button: Stop"] {
        assert!(said.contains(&word.to_string()), "{word}: {said:?}");
    }
    assert!(!said.contains(&"button: Back".to_string()), "{said:?}");
    app.page = READY;
    app.helper = None;
    assert!(app.foot().said().contains(&"button: Back".to_string()));
}

#[test]
fn stop_asks_once_then_forgets_what_was_typed() {
    let events = Loop::new();
    let mut app = installer(&events);
    let (helper, lines) = std::sync::mpsc::channel::<zeroize::Zeroizing<String>>();
    app.helper = Some(helper);
    app.page = ABOUT_YOU;
    app.update(Msg::One("river stone".to_string().into()));
    app.update(Msg::DiskOne("river stone".to_string().into()));
    app.update(Msg::Stop);
    assert!(app.armed && app.helper.is_some());
    app.update(Msg::Stop);
    assert!(app.helper.is_none() && app.stopping && !app.armed);
    assert!(lines.recv().is_err(), "the helper's input is still open");
    app.update(Msg::Stopped(true));
    assert_eq!(app.page, 1);
    assert!(app.plan.password.is_empty() && app.plan.disk_password.is_empty() && app.one.is_empty() && app.disk_one.is_empty());
    assert!(app.plan.target.is_none() && !app.stuck);
    app.page = ABOUT_YOU;
    app.update(Msg::Stopped(false));
    assert!(app.stuck && app.failed);
    let said = app.foot().said();
    assert!(said.iter().any(|s| s.contains("Restart")), "{said:?}");
    assert!(!said.contains(&"button: Back".to_string()), "{said:?}");
}

#[test]
fn a_failed_copy_stays_on_the_page_and_goes_back_to_the_wipe() {
    let events = Loop::new();
    let mut app = installer(&events);
    let (helper, _lines) = std::sync::mpsc::channel();
    app.helper = Some(helper);
    app.page = ABOUT_YOU;
    app.update(Msg::Finished(Err("no room left".into())));
    assert_eq!(app.page, ABOUT_YOU);
    assert!(app.foot().said().contains(&"no room left".to_string()));
    app.update(Msg::Back);
    assert_eq!(app.page, READY);
}

#[test]
fn the_ready_page_has_a_line_and_no_box_and_install_is_never_held_back() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.update(Msg::Erase("/dev/sda".into()));
    app.page = READY;
    let install = |app: &Installer| app.foot().buttons().into_iter().find(|(tip, _)| tip == "Install").map(|(_, on)| on);
    assert_eq!(install(&app), Some(true));
    let said = app.body().said();
    assert!(said.contains(&"Free, open source software under the GNU GPL version 3, with no warranty.".to_string()), "{said:?}");
    assert!(!said.iter().any(|s| s.starts_with("tick:") || s.contains("EULA")), "{said:?}");
    assert!(!app.foot().said().iter().any(|s| s.contains("Agreement")));
    app.update(Msg::Install);
    assert!(app.armed);
}

#[test]
fn what_is_kept_never_leaves_trindle_less_than_its_room() {
    let part = plan::Part { dev: "/dev/sda2".into(), size: 100 * plan::GIB, used: 70 * plan::GIB, fstype: "ext4".into(), ..plan::Part::default() };
    assert!(part.shrinkable());
    assert_eq!(part.most_kept(), 100 * plan::GIB - plan::LEAST);
    assert!(super::pages::half_way(&part) <= part.most_kept(), "even the first offer leaves the room");
}

#[test]
fn enter_twice_on_install_confirms_without_a_shift_tab() {
    use crate::toolkit::input::{Input, Keysym, Mods};
    let events = Loop::new();
    let mut app = installer(&events);
    app.page = READY;
    let mut ui = Ui::new(app.view(), Theme::chosen());
    ui.lay_at(SIZE.0, SIZE.1);
    ui.keyboard_to("installer:install");
    for armed in [false, true] {
        assert_eq!(app.armed, armed);
        let reply = ui.input(&Input::Key { sym: Keysym::Return, text: None, mods: Mods::default(), repeat: false }, crate::common::test_clock::origin());
        assert!(matches!(reply.messages.as_slice(), [Msg::Install]), "Enter presses Install (armed {armed})");
        if armed {
            break;
        }
        app.update(Msg::Install);
        ui.set_view(app.view());
        ui.lay_at(SIZE.0, SIZE.1);
        assert!(app.armed);
        assert_eq!(ui.keyboard_on().as_deref(), Some("installer:install"), "the keyboard stays on the pill once armed");
    }
    app.update(Msg::Disarm(app.arms));
    ui.set_view(app.view());
    ui.lay_at(SIZE.0, SIZE.1);
    assert_eq!(ui.keyboard_on().as_deref(), Some("installer:install"), "and when it disarms again");
}

#[test]
fn every_page_fits_the_window_and_reads_from_the_right_in_arabic_and_urdu() {
    for tag in ["ar", "ur"] {
        in_language(tag, || {
            let events = Loop::new();
            let mut app = installer(&events);
            app.plan.lock = Lock::Password;
            app.problems = vec![t!("installer-snapshots-failed", why = "snapper").to_string()];
            let mut tall = Vec::new();
            for (page, name) in pages().iter().enumerate() {
                app.page = page;
                for beside in [false, true] {
                    app.plan.target = Some(if beside { Where::Beside { part: "/dev/sda2".into(), leave: 100 * plan::GIB } }
                                           else { Where::Erase { disk: "/dev/sda".into() } });
                    let mut ui = Ui::new(app.view(), Theme::chosen());
                    ui.lay_at(SIZE.0, SIZE.1);
                    let boxes = ui.boxes();
                    let room = boxes.iter().find(|b| ui.places().iter().any(|p| p.0 == b.0 && b.0.ends_with(&format!("page-{page}"))));
                    match room {
                        Some((_, r, _)) if r.y + r.h <= SIZE.1 as f32 - 40.0 => {}
                        other => tall.push(format!("{tag} {name} beside {beside}: page area {other:?}")),
                    }
                }
                let said = app.body().said();
                assert!(said.iter().any(|w| crate::toolkit::edit::right_to_left(w)), "{tag} {name} says nothing in {tag}: {said:?}");
            }
            assert!(tall.is_empty(), "{tall:?}");
        });
    }
}

fn boxes_filled(app: &mut Installer) {
    app.page = ABOUT_YOU;
    app.update(Msg::Full("John Smith".into()));
    app.update(Msg::User("john".into()));
    app.update(Msg::Host("laptop".into()));
    app.update(Msg::One("river stone".to_string().into()));
    app.update(Msg::Two("river stone".to_string().into()));
}

fn answers(app: &Installer) -> Vec<bool> {
    let mut ui = Ui::new(app.view(), Theme::chosen());
    ui.lay_at(SIZE.0, SIZE.1);
    let told = ui.access("Installer");
    ["Ring or bar: Ring", "Ring or bar: Bar", "Install Flatpak: Yes", "Install Flatpak: No"].iter().map(|name| {
        let part = told.nodes.iter().find(|(_, n)| n.label() == Some(name)).unwrap_or_else(|| panic!("no {name}"));
        part.1.toggled() == Some(accesskit::Toggled::True)
    }).collect()
}

#[test]
fn ring_or_bar_has_to_be_answered_before_next_and_flatpak_starts_on_yes() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.page = 1;
    assert!(!names_shown(&app).iter().any(|n| n == t!("installer-flatpak")), "it is not asked on the disk page");
    boxes_filled(&mut app);
    assert_eq!(answers(&app), [false, false, true, false], "Flatpak starts on Yes, Ring or Bar unanswered");
    assert!(app.plan.flatpak, "the plan starts with Flatpak as the page shows it");
    let left = t!("installer-missing-ring-or-bar");
    assert_eq!(app.missing(), Some(left));
    let (helper, lines) = std::sync::mpsc::channel();
    app.helper = Some(helper);
    let mut ui = Ui::new(app.view(), Theme::chosen());
    ui.lay_at(SIZE.0, SIZE.1);
    assert!(ui.access("Installer").nodes.iter().any(|(_, n)| n.live() == Some(accesskit::Live::Polite) && [n.label(), n.value()].contains(&Some(left))),
            "the reason is told");
    app.update(Msg::Next);
    assert!(app.page == ABOUT_YOU && lines.try_recv().is_err(), "nothing is sent without Ring or Bar");
    app.update(Msg::Bar(false));
    assert_eq!(app.missing(), None);
    assert_eq!(answers(&app), [true, false, true, false]);
}

#[test]
fn choosing_no_for_flatpak_warns_that_no_browser_will_be_installed() {
    let events = Loop::new();
    let mut app = installer(&events);
    boxes_filled(&mut app);
    let warned = |app: &Installer| {
        let mut ui = Ui::new(app.view(), Theme::chosen());
        ui.lay_at(SIZE.0, SIZE.1);
        ui.access("Installer").nodes.iter().any(|(_, n)| n.live() == Some(accesskit::Live::Polite)
            && [n.label(), n.value()].contains(&Some(t!("installer-flatpak-no-browser"))))
    };
    app.update(Msg::Flatpak(false));
    assert!(!warned(&app) && app.missing().is_some(), "Ring or Bar is asked for first");
    app.update(Msg::Bar(false));
    assert!(warned(&app) && app.missing().is_none() && !app.plan.flatpak, "No warns and does not stop Next");
    let (helper, _lines) = std::sync::mpsc::channel();
    app.helper = Some(helper);
    assert!(warned(&app), "it is told while the install runs");
    app.update(Msg::Flatpak(true));
    assert!(!warned(&app) && app.plan.flatpak);
}

#[test]
fn each_answer_reaches_the_plan_and_is_kept() {
    let events = Loop::new();
    for (bar, on) in [(true, true), (false, false), (true, false), (false, true)] {
        let mut app = installer(&events);
        let (ways, both) = ([t!("settings-ring-where-ring"), t!("settings-ring-where-bar")], [t!("installer-ready-flatpak"), t!("installer-ready-no-flatpak")]);
        app.update(Msg::Erase("/dev/sda".into()));
        app.page = READY;
        assert!(!app.view().said().iter().any(|w| ways.contains(&w.as_str())), "Ring or Bar is said before it is asked");
        boxes_filled(&mut app);
        app.update(Msg::Bar(bar));
        app.update(Msg::Flatpak(on));
        let (helper, lines) = std::sync::mpsc::channel();
        app.helper = Some(helper);
        app.update(Msg::Next);
        let sent: Plan = serde_json::from_str(&lines.try_recv().expect("the answers are sent")).unwrap();
        assert_eq!((sent.bar, sent.flatpak), (bar, on));
        assert_eq!(sent.style_setting().as_deref(), bar.then_some("ring_style=bar"));
        app.update(Msg::Finished(Err("no room left".into())));
        app.update(Msg::Back);
        assert_eq!(app.page, READY);
        let said = app.view().said();
        assert!(said.iter().any(|w| w == ways[usize::from(bar)]) && said.iter().any(|w| w == both[usize::from(!on)]), "the Ready page says which: {said:?}");
        app.update(Msg::Stopped(true));
        boxes_filled(&mut app);
        assert_eq!(answers(&app), [!bar, bar, on, !on], "kept");
        assert!(app.missing().is_none() && (app.plan.bar, app.plan.flatpak) == (bar, on));
    }
    let old: Plan = serde_json::from_str(&serde_json::to_string(&Plan::default()).unwrap().replace(",\"flatpak\":false", "").replace(",\"bar\":false", "")).unwrap();
    assert!(!old.flatpak && !old.bar);
}

#[test]
fn no_box_repeats_its_label_in_grey() {
    use crate::toolkit::widget::What;
    fn tips(n: &Node<Msg>, out: &mut Vec<String>) {
        if let What::Entry { tip, .. } = &n.what {
            out.push(tip.clone());
        }
        n.items().iter().for_each(|i| tips(i, out));
    }
    let events = Loop::new();
    let mut app = installer(&events);
    app.plan.lock = Lock::ChipPin;
    let mut found = Vec::new();
    for page in [DISK_PASSWORD, ABOUT_YOU] {
        app.page = page;
        tips(&app.view(), &mut found);
    }
    assert_eq!(found, ["", "", "", "", "John Smith", "john", "laptop", "", ""]);
    for name in [t!("installer-your-name"), t!("installer-user-name"), t!("installer-host-name"), t!("installer-password"), t!("installer-same-again")] {
        assert!(names_shown(&app).iter().any(|n| n == name), "{name} is still told");
    }
}

#[test]
fn the_questions_fit_in_every_language() {
    let mut over = Vec::new();
    for tag in crate::common::shipped_languages::tags() {
        in_language(&tag, || {
            let events = Loop::new();
            let mut app = installer(&events);
            app.tall = SIZE.1 as f32;
            app.page = ABOUT_YOU;
            app.user = "Bad Name".into();
            app.one = Zeroizing::new("correct horse".into());
            app.two = Zeroizing::new("correct horse battery".into());
            let mut ui = Ui::new(app.view(), Theme::chosen());
            let tall = ui.natural_height(SIZE.0 as f32);
            ui.lay_at(SIZE.0, SIZE.1);
            let answers: Vec<_> = ui.boxes().iter().filter(|(id, ..)| ["ring", "bar", "flatpak-yes", "flatpak-no"].contains(&id.as_str())).map(|(_, r, _)| *r).collect();
            let inside = answers.len() == 4 && answers.iter().enumerate().all(|(i, r)| r.x + r.w <= if i < 2 { SIZE.0 as f32 / 2.0 - 24.0 } else { SIZE.0 as f32 - 40.0 } && r.y + r.h <= SIZE.1 as f32);
            if tall > SIZE.1 as f32 || !inside {
                over.push(format!("{tag}: {tall} tall, answers {answers:?}"));
            }
        });
    }
    assert!(over.is_empty(), "{over:#?}");
}

#[test]
fn a_computer_with_too_little_memory_cannot_go_past_the_first_page_and_says_why() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.plan.locale = "en_GB.UTF-8".into();
    app.plan.trindle_language = "en".into();
    app.plan.layout = "gb".into();
    app.plan.timezone = "Europe/London".into();
    assert_eq!(app.missing(), None);
    app.machine.short_of_memory = true;
    assert_eq!(app.missing(), Some("Trindle needs at least 1 GB of memory, and the computer has less."));
}

#[test]
fn a_disk_is_not_encrypted_on_a_computer_that_started_the_old_bios_way() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.page = 2;
    app.machine.uefi = false;
    assert_eq!(app.missing(), None, "no encryption is fine");
    app.plan.lock = Lock::Password;
    assert!(app.missing().is_some_and(|w| w.contains("UEFI")));
    app.machine.uefi = true;
    assert_eq!(app.missing(), None);
}

#[test]
fn what_the_install_went_on_without_is_said_on_the_last_page() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.page = DONE;
    assert!(!app.body().said().iter().any(|w| w.contains("snapshots")));
    app.update(Msg::Line("! Trindle is installed, but snapshots could not be set up: snapper failed".into()));
    app.update(Msg::Line("70 Settings".into()));
    assert!(app.body().said().iter().any(|w| w == "Trindle is installed, but snapshots could not be set up: snapper failed"), "{:?}", app.body().said());
    app.stopped(true);
    assert!(app.problems.is_empty());
}

#[test]
fn sharing_a_disk_says_to_back_up_first_before_it_is_confirmed() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.page = READY;
    app.plan.target = Some(Where::Beside { part: "/dev/sda2".into(), leave: 100 * plan::GIB });
    let (words, tone) = ready_sentence(&app.plan.target, None);
    assert!(words.contains("back it up first") && tone == Tone::Warn, "{words}");
    assert!(app.body().said().iter().any(|w| w == &words), "{:?}", app.body().said());
}

#[test]
fn a_changed_disk_reads_the_disks_again_and_only_then() {
    use std::os::unix::process::ExitStatusExt;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static READS: AtomicUsize = AtomicUsize::new(0);
    let exit = |code: i32| Ok(std::process::ExitStatus::from_raw(code << 8));
    for code in [steps::CHANGED, steps::REFUSED, steps::DISK_REFUSED] {
        assert!(matches!(actions::ended(exit(code), "said".into()), Msg::Refused(c, w) if c == code && w == "said"));
    }
    assert!(matches!(actions::ended(exit(1), "no room left".into()), Msg::Finished(Err(w)) if w == "no room left"));
    assert!(matches!(actions::ended(exit(steps::STOPPED), String::new()), Msg::Stopped(true)));

    let events = Loop::new();
    let mut app = installer(&events);
    let got: Rc<RefCell<Vec<Msg>>> = Rc::default();
    let (kept, ev) = (got.clone(), events.clone());
    app.asks = events.post(move |m: Msg| {
        kept.borrow_mut().push(m);
        ev.quit();
    });
    app.read_disks = || {
        READS.fetch_add(1, Ordering::SeqCst);
        let part = plan::Part { dev: "/dev/sdb2".into(), size: 400 * plan::GIB, used: 60 * plan::GIB, fstype: "ntfs".into(), ..plan::Part::default() };
        vec![Disk { dev: "/dev/sdb".into(), model: "Example disk two".into(), size: 500 * plan::GIB, parts: vec![part], ..Disk::default() }]
    };
    app.update(Msg::Erase("/dev/sda".into()));
    app.page = ABOUT_YOU;
    app.update(Msg::Finished(Err("no room left".into())));
    assert!(!app.rereading && READS.load(Ordering::SeqCst) == 0, "no other failure reads the disks again");
    let words = t!("installer-disk-changed", dev = "/dev/sda");
    app.update(Msg::Refused(steps::DISK_REFUSED, "in use".into()));
    assert!(!app.rereading && READS.load(Ordering::SeqCst) == 0, "a disk in use reads the disks again");
    app.update(Msg::Erase("/dev/sda".into()));
    app.update(Msg::Refused(steps::CHANGED, words.clone()));
    assert!(app.page == 1 && app.rereading && app.plan.target.is_none() && app.plan.disk_id.is_empty());
    assert!(app.body().said().contains(&words), "{:?}", app.body().said());
    assert_eq!(app.missing(), Some(t!("installer-disks-rereading")));
    app.update(Msg::Refused(steps::CHANGED, words));
    let ev = events.clone();
    events.after(Duration::from_secs(30), move || ev.quit());
    events.run();
    let read = got.borrow_mut().pop().expect("the disks were read again");
    app.update(read);
    assert_eq!(READS.load(Ordering::SeqCst), 1, "read once, however often it was refused meanwhile");
    assert!(!app.rereading && app.machine.disks.len() == 1 && app.machine.disks[0].dev == "/dev/sdb");
    assert!(app.leave.contains_key("/dev/sdb2") && !app.leave.contains_key("/dev/sda2"));
    assert_eq!(app.missing(), Some(t!("installer-missing-disk")));
    app.update(Msg::Erase("/dev/sdb".into()));
    assert!(app.plan.target.is_some() && app.missing().is_none());
}

fn names_shown(app: &Installer) -> Vec<String> {
    let mut ui = Ui::new(app.view(), Theme::chosen());
    ui.lay_at(SIZE.0, SIZE.1);
    ui.access("Installer").nodes.iter().filter_map(|(_, n)| n.label().map(str::to_string)).collect()
}

#[test]
fn picking_a_language_shows_the_installer_in_it_at_once() {
    use crate::common::live_language::switched;
    let events = Loop::new();
    let mut app = installer(&events);
    app.machine.tongues = plan::trindle_languages();
    app.machine.locales.extend([("ar_EG.UTF-8".into(), "Arabic (Egypt)".into()), ("tlh.UTF-8".into(), "Klingon".into())]);
    let at = |app: &Installer, code: &str| matching(&app.machine.locales, "").iter().position(|(k, _)| k == code).unwrap();
    assert_eq!(app.window_title(), None, "nothing to tell before a language is picked");
    for (code, tag, next) in [("fr_FR.UTF-8", "fr", "Suivant"), ("ar_EG.UTF-8", "ar", "التالي")] {
        app.update(Msg::Pick(0, at(&app, code)));
        assert_eq!(app.plan.locale, code);
        let tags = switched().unwrap_or_else(|| panic!("{code}: the words were not switched"));
        assert_eq!(tags, [tag], "{code}");
        in_language(tag, || {
            assert_eq!(app.window_title(), Some(t!("installer-window-title", name = "Trindle")), "{code}");
            assert_eq!(app.window_title(), None, "the title is told once");
            assert!(names_shown(&app).iter().any(|n| n == next), "{code}: {:?}", names_shown(&app));
        });
        if tag == "ar" {
            assert!(crate::toolkit::edit::right_to_left(next), "Arabic is laid right to left");
        }
    }
    app.update(Msg::Pick(0, at(&app, "en_GB.UTF-8")));
    assert_eq!(switched(), None, "built-in English is in use in tests, so nothing changes");
    app.update(Msg::Pick(0, at(&app, "tlh.UTF-8")));
    assert_eq!(switched(), None, "no words for it: English stays");
}

#[test]
fn trindle_s_language_is_its_own_choice_from_the_languages_it_has() {
    use crate::common::live_language::switched;
    use super::{LANGUAGE, TONGUE};
    let events = Loop::new();
    let mut app = installer(&events);
    app.machine.tongues = plan::trindle_languages();
    let codes: Vec<&str> = app.machine.tongues.iter().map(|(c, _)| c.as_str()).collect();
    for has in ["en", "en-US", "fr", "de", "ar", "zh-Hans"] {
        assert!(codes.contains(&has), "{has}: {codes:?}");
    }
    assert!(!codes.contains(&"af"), "no words for Afrikaans, so it is not offered");
    app.machine.locales.push(("af_ZA.UTF-8".into(), "Afrikaans (South Africa)".into()));
    let at = |items: &[(String, String)], code: &str| matching(items, "").iter().position(|(k, _)| k == code).unwrap();
    assert_eq!(app.missing(), Some(t!("installer-missing-language")));
    app.update(Msg::Pick(LANGUAGE, at(&app.machine.locales, "af_ZA.UTF-8")));
    assert_eq!((app.plan.locale.as_str(), app.plan.trindle_language.as_str()), ("af_ZA.UTF-8", "en"));
    assert_eq!(app.plan.language_setting(), None, "English is what Afrikaans gives anyway");
    app.update(Msg::Pick(TONGUE, at(&app.machine.tongues, "fr")));
    assert_eq!(app.plan.locale, "af_ZA.UTF-8", "the computer's language stays");
    assert_eq!(switched().as_deref(), Some(&["fr".to_string()][..]), "the installer is shown in French");
    assert_eq!(app.plan.language_setting().as_deref(), Some("language=fr"));
    assert_eq!(app.plan.words_in(), "fr", "the helper speaks French too");
    app.update(Msg::Pick(LANGUAGE, at(&app.machine.locales, "fr_FR.UTF-8")));
    assert_eq!(app.plan.trindle_language, "fr");
    assert_eq!(app.plan.language_setting(), None, "French follows from French, so Trindle keeps following the system");
    app.plan.trindle_language.clear();
    assert_eq!(app.missing(), Some(t!("installer-missing-trindle-language")));
}

#[test]
fn a_short_window_keeps_room_for_the_lists() {
    let events = Loop::new();
    let mut app = installer(&events);
    let lists = |app: &Installer| Ui::new(app.view(), Theme::chosen()).natural_height(SIZE.0 as f32);
    let tall = lists(&app);
    assert!(app.resized(SIZE.0 as f32, 600.0), "going short lays the page out again");
    assert!(lists(&app) > tall, "the lists keep their room, so the page grows and scrolls");
    assert!(!app.resized(SIZE.0 as f32, 620.0), "still short: nothing to lay out again");
    assert!(app.resized(SIZE.0 as f32, 1000.0));
}

#[test]
fn the_armed_pill_reads_sure_in_the_laid_out_window() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.update(Msg::Erase("/dev/sda".into()));
    app.page = READY;
    let mut ui = Ui::new(app.view(), Theme::chosen());
    ui.lay_at(SIZE.0, SIZE.1);
    app.update(Msg::Install);
    ui.set_view(app.view());
    ui.lay_at(SIZE.0, SIZE.1);
    let words: Vec<String> = ui.worded_buttons().into_iter().map(|b| b.0).collect();
    assert!(words.contains(&"Confirm install".to_string()) && !words.contains(&"Install".to_string()), "{words:?}");
}

#[test]
fn a_disk_with_no_model_name_is_named_once() {
    let disk = Disk { dev: "/dev/vda".into(), size: 40 * plan::GIB, ..Disk::default() };
    assert_eq!(disk.named().matches("/dev/vda").count(), 1, "{}", disk.named());
    let (words, _) = ready_sentence(&Some(Where::Erase { disk: "/dev/vda".into() }), Some(&disk));
    assert_eq!(words.matches("/dev/vda").count(), 1, "{words}");
}

#[test]
fn the_ready_page_lists_the_swap_file_only_when_it_is_on() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.update(Msg::Erase("/dev/sda".into()));
    app.page = READY;
    for on in [false, true] {
        app.update(Msg::Swap(on));
        assert_eq!(app.view().said().iter().any(|w| w.contains("swap file")), on, "swap {on}");
    }
}

#[test]
fn the_ready_page_promises_no_swap_file_a_small_disk_cannot_hold() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.machine.memory = 4;
    app.machine.disks.iter_mut().find(|d| d.dev == "/dev/sda").unwrap().size = 32_000_000_000;
    app.update(Msg::Erase("/dev/sda".into()));
    assert!(app.plan.swap && app.swap_now().0.is_empty(), "on by default, and no size fits");
    app.page = 1;
    assert!(app.view().said().iter().any(|w| w == t!("installer-swap-too-small")));
    app.page = READY;
    assert!(!app.view().said().iter().any(|w| w.contains("swap file")));
}

#[test]
fn the_swap_files_size_is_chosen_and_a_small_one_says_it_cannot_hibernate() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.machine.memory = 16;
    app.update(Msg::Erase("/dev/sda".into()));
    assert_eq!(app.swap_now(), (vec![16, 8, 4], 16), "on 500 GB every size fits; the memory's first");
    app.update(Msg::SwapSize(4));
    assert_eq!(app.swap_now().1, 4);
    app.page = 1;
    assert!(app.view().said().iter().any(|w| w == t!("installer-swap-no-hibernate")));
    app.page = READY;
    assert!(app.view().said().iter().any(|w| w.contains(&t!("installer-ready-swap", gb = 4))));
}

#[test]
fn without_a_tpm_chip_the_chip_choice_is_off_with_its_reason() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.machine.chip = false;
    app.page = 2;
    app.update(Msg::Lock(Lock::None));
    let view = app.privacy();
    assert!(view.said().iter().any(|w| w.starts_with("Needs a TPM chip")), "{:?}", view.said());
    let on = view.buttons().into_iter().find(|(tip, _)| tip.contains("unlock with TPM chip")).map(|(_, on)| on);
    assert_eq!(on, Some(false), "the chip choice must be off");
    assert!(!view.said().iter().any(|w| w.starts_with("This computer has") && w.contains("password")), "{:?}", view.said());
    app.update(Msg::Lock(Lock::Password));
    assert!(app.privacy().said().iter().any(|w| w.contains("the password is asked for at every start")), "{:?}", app.privacy().said());
}

#[test]
fn the_chip_ways_are_off_where_the_firmware_can_never_let_the_chip_unlock() {
    let events = Loop::new();
    for (uefi, small, reason) in [(false, false, t!("installer-privacy-chip-bios")), (true, true, t!("installer-privacy-chip-32"))] {
        let mut app = installer(&events);
        (app.machine.chip, app.machine.uefi, app.machine.small_firmware) = (true, uefi, small);
        app.page = 2;
        app.update(Msg::Lock(Lock::Password));
        let view = app.privacy();
        assert!(view.said().iter().any(|w| w == reason), "{:?}", view.said());
        for (tip, on) in view.buttons().into_iter().filter(|(tip, _)| tip.contains("unlock with TPM chip")) {
            assert!(!on, "{tip} must be off");
        }
        for way in [Lock::Chip, Lock::ChipPin] {
            app.update(Msg::Lock(way));
            assert_eq!(app.plan.lock, Lock::Password, "{way:?}");
        }
        assert!(!view.said().iter().any(|w| w == t!("installer-privacy-chip")), "{:?}", view.said());
    }
}

#[test]
fn a_refused_install_goes_back_to_the_disk_with_the_whole_reason() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.update(Msg::Erase("/dev/sda".into()));
    app.page = READY;
    let (helper, _lines) = std::sync::mpsc::channel();
    app.helper = Some(helper);
    let foot = app.foot();
    assert!(!foot.said().contains(&"button: Back".to_string()), "{:?}", foot.said());
    assert_eq!(foot.buttons().into_iter().find(|(tip, _)| tip == "Install").map(|(_, on)| on), Some(false));
    app.update(Msg::Install);
    assert!(!app.armed, "a second install started while the first was checking");
    let words = t!("installer-disk-in-use", dev = "/dev/sda");
    app.update(Msg::Refused(steps::DISK_REFUSED, format!("{words}\n")));
    assert_eq!(app.page, 1);
    assert!(app.helper.is_none() && !app.failed && app.plan.target.is_none());
    assert!(app.body().said().contains(&words) && !app.foot().said().contains(&words), "{:?}", app.body().said());
    assert!(app.missing().is_some(), "Next is on with nothing to install to");
    app.update(Msg::Erase("/dev/sda".into()));
    assert!(!app.body().said().contains(&words), "the reason stays after a new pick");
}

#[test]
fn a_refusal_not_over_the_disk_stays_on_the_ready_page() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.update(Msg::Erase("/dev/sda".into()));
    app.page = READY;
    let (helper, _lines) = std::sync::mpsc::channel();
    app.helper = Some(helper);
    let words = t!("installer-already-running");
    app.update(Msg::Refused(steps::REFUSED, words.into()));
    assert!(app.page == READY && app.plan.target.is_some());
    assert!(app.body().said().contains(&words.to_string()), "{:?}", app.body().said());
    let (helper, _lines) = std::sync::mpsc::channel();
    app.helper = Some(helper);
    app.update(Msg::Line("1 Partitioning the disk".into()));
    assert_eq!(app.page, ABOUT_YOU);
}

#[test]
fn a_chip_not_set_up_is_said_on_the_last_page() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.plan.lock = Lock::Chip;
    app.page = DONE;
    app.update(Msg::Line(format!("! {}", t!("installer-chip-not-set-up"))));
    let said = app.body().said();
    assert!(said.contains(&t!("installer-chip-not-set-up").to_string()), "{said:?}");
    assert!(said.contains(&t!("installer-keep-password").to_string()) && !said.contains(&t!("installer-keep-chip").to_string()), "{said:?}");
}

#[test]
#[ignore]
fn shoot_the_swap_size_choice() {
    let Some(out) = std::env::var_os("TRINDLE_SHOTS") else { return };
    let events = Loop::new();
    let mut app = installer(&events);
    app.machine.memory = 16;
    app.update(Msg::Erase("/dev/sda".into()));
    app.update(Msg::SwapSize(4));
    app.page = 1;
    let mut ui = crate::toolkit::ui::Ui::new(app.view(), Theme::for_page("installer"));
    let (w, h) = SIZE;
    ui.lay_at(w, h);
    let mut pix = tiny_skia::Pixmap::new(w, h).unwrap();
    ui.paint(&mut pix.as_mut(), 1.0);
    pix.save_png(std::path::Path::new(&out).join("installer-swap-size.png")).unwrap();
}

#[test]
#[ignore]
fn shoot_the_ready_page() {
    let Some(out) = std::env::var_os("TRINDLE_SHOTS") else { return };
    let events = Loop::new();
    let mut app = installer(&events);
    app.update(Msg::Erase("/dev/sda".into()));
    (app.plan.locale, app.plan.trindle_language, app.plan.layout, app.plan.timezone) =
        ("en_GB.UTF-8".into(), "en".into(), "gb".into(), "Europe/London".into());
    app.page = READY;
    app.roll_at.set(READY as f32);
    let mut ui = crate::toolkit::ui::Ui::new(app.view(), Theme::for_page("installer"));
    let (w, h) = SIZE;
    ui.lay_at(w, h);
    let mut pix = tiny_skia::Pixmap::new(w, h).unwrap();
    ui.paint(&mut pix.as_mut(), 1.0);
    pix.save_png(std::path::Path::new(&out).join("installer-ready.png")).unwrap();
}

#[test]
fn with_no_usable_disk_the_page_names_the_bios_storage_mode() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.machine.disks.clear();
    app.page = 1;
    assert!(app.view().said().iter().any(|w| w.contains("AHCI")));
}

#[test]
fn the_wifi_drivers_copy_goes_only_to_a_computer_with_a_chip_it_drives() {
    use crate::common::no_driver::wl;
    let sys = std::env::temp_dir().join(format!("trindle-installer-wl-{}", std::process::id()));
    let chip = |name: &str, device: &str| {
        let d = sys.join("bus/pci/devices").join(name);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("vendor"), "0x14e4\n").unwrap();
        std::fs::write(d.join("device"), device).unwrap();
    };
    chip("0000:00:1f.0", "0x1234\n");
    assert_eq!(wl::chip_in(&sys), None);
    let left = steps::left_behind(wl::chip_in(&sys).is_some());
    assert!(left.iter().any(|e| e == wl::OFFLINE) && left.iter().any(|e| e == "/home/*"), "{left:?}");
    chip("0000:03:00.0", "0x43a0\n");
    assert_eq!(wl::chip_in(&sys), Some((0x14e4, 0x43a0)));
    let left = steps::left_behind(wl::chip_in(&sys).is_some());
    assert!(!left.iter().any(|e| e.starts_with("/opt")) && left.iter().any(|e| e == "/home/*"), "{left:?}");
    std::fs::remove_dir_all(&sys).unwrap();
}

#[test]
fn nothing_writes_a_terms_record() {
    fn sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() { sources(&p, out) } else if p.extension().is_some_and(|x| x == "rs") { out.push(p) }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut all = Vec::new();
    sources(&root, &mut all);
    let old = ["terms", "accepted"].join("-");
    let found: Vec<_> = all.iter().filter(|p| !p.ends_with("installer/tests.rs") && std::fs::read_to_string(p).unwrap_or_default().contains(&old)).collect();
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn the_first_page_has_the_beta_note_and_its_button_opens_the_report_window() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static OPENED: AtomicUsize = AtomicUsize::new(0);
    fn fake_launch(argv: &[&str]) -> bool {
        assert_eq!(argv, ["trindle-report"]);
        OPENED.fetch_add(1, Ordering::SeqCst);
        true
    }
    let events = Loop::new();
    let mut app = installer(&events);
    app.launch = fake_launch;
    app.page = 0;
    let said = app.body().said();
    for words in ["Trindle beta", "Feedback is welcome.", "button: Report a problem or give feedback"] {
        assert!(said.iter().any(|w| w == words), "{words:?} is not on the first page: {said:?}");
    }
    app.update(Msg::Feedback);
    assert_eq!(OPENED.load(Ordering::SeqCst), 1);
    for page in 1..PAGE_COUNT {
        app.page = page;
        assert!(!app.body().said().iter().any(|w| w == "button: Report a problem or give feedback"), "page {page} has the beta note");
    }
}

#[test]
fn the_beta_note_fits_the_window_in_every_language() {
    for tag in ["en", "ar", "bn", "de", "es", "fr", "hi", "id", "ja", "ko", "pt-BR", "ru", "sw", "tr", "ur", "vi", "zh-Hans"] {
        in_language(tag, || {
            let events = Loop::new();
            let mut app = installer(&events);
            app.page = 0;
            let ui = Ui::new(app.view(), Theme::chosen());
            let h = ui.natural_height(SIZE.0 as f32);
            assert!(h <= SIZE.1 as f32, "{tag}: the first page is {h} tall");
        });
    }
}

#[test]
fn the_beta_note_is_in_every_language() {
    let lang = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("share/lang");
    let english = std::fs::read_to_string(lang.join("en/installer.ftl")).unwrap();
    let mut seen = 0;
    for dir in std::fs::read_dir(&lang).unwrap().flatten().filter(|d| !d.file_name().to_string_lossy().starts_with("en-")) {
        let words = std::fs::read_to_string(dir.path().join("installer.ftl")).unwrap();
        seen += 1;
        for key in ["installer-beta-title", "installer-beta-line", "installer-beta-send"] {
            let line = |text: &str| text.lines().find_map(|l| l.strip_prefix(key).and_then(|r| r.strip_prefix(" = ")).map(str::to_string));
            let mine = line(&words).unwrap_or_else(|| panic!("{key} is missing from {:?}", dir.file_name()));
            assert!(!mine.trim().is_empty());
            if dir.file_name() != "en" && key != "installer-beta-title" {
                assert_ne!(Some(mine), line(&english), "{key} is English in {:?}", dir.file_name());
            }
        }
    }
    assert_eq!(seen, 17);
}

#[test]
fn enter_in_a_text_box_never_moves_the_page() {
    use crate::toolkit::input::{Input, Keysym, Mods};
    let events = Loop::new();
    let mut app = installer(&events);
    app.plan.target = Some(Where::Erase { disk: "/dev/sda".into() });
    app.plan.lock = Lock::ChipPin;
    let boxes = ["try", "find-0", "find-1", "find-2", "find-3", "disk-one", "disk-two", "pin-one", "pin-two", "full", "user", "host", "one", "two"];
    let mut ui = Ui::new(app.view(), Theme::chosen());
    let mut seen = 0;
    for round in 0..2 {
        for page in 0..PAGE_COUNT {
            app.page = page;
            ui.set_view(app.view());
            let here = ui.places_at_scale(SIZE, 1.0);
            for key in boxes {
                if !here.iter().any(|(id, _)| id.ends_with(key)) {
                    continue;
                }
                seen += 1;
                ui.keyboard_to(key);
                for sym in [Keysym::Return, Keysym::KP_Enter] {
                    let reply = ui.input(&Input::Key { sym, text: None, mods: Mods::default(), repeat: false }, crate::common::test_clock::origin());
                    assert!(!reply.messages.iter().any(|m| matches!(m, Msg::Next | Msg::Back | Msg::Install | Msg::Restart | Msg::Stop)),
                            "Enter in {key} on page {page} (round {round}) moves on");
                }
            }
        }
    }
    assert!(seen > 20, "the boxes were found: {seen}");
}

#[test]
fn the_main_button_stands_the_pages_padding_above_the_windows_foot() {
    let events = Loop::new();
    let mut app = installer(&events);
    app.plan.target = Some(Where::Erase { disk: "/dev/sda".into() });
    app.plan.lock = Lock::Password;
    app.full = "John Smith".into();
    app.user = "john".into();
    app.host = "laptop".into();
    app.one = Zeroizing::new("correct horse".into());
    app.two = Zeroizing::new("correct horse".into());
    app.you_typed();
    let gap = crate::toolkit::theme::sheet().page_padding;
    let mut found = 0;
    for page in 0..PAGE_COUNT {
        app.page = page;
        for tall in [SIZE.1, SMALLEST] {
            for scale in [1.0f32, 1.5, 1.75, 2.0] {
                let room = ((SIZE.0 as f32 * scale).round() as u32, (tall as f32 * scale).round() as u32);
                let mut ui = Ui::new(app.view(), Theme::chosen());
                let places = ui.places_at_scale(room, scale);
                assert!(!places.iter().any(|(id, _)| id.ends_with(crate::toolkit::corner::KEY) || id.ends_with(crate::toolkit::corner::ROOM_KEY)), "page {page} keeps room for a version");
                for key in ["installer:next", "installer:install", "installer:restart"] {
                    let Some(button) = places.iter().find(|(id, _)| id.ends_with(key)).map(|p| p.1) else { continue };
                    found += 1;
                    let between = (room.1 as f32 - (button.y + button.h)) / scale;
                    assert!((between - gap).abs() <= 1.5, "page {page}, {key}, window {tall} tall at {scale}: {between} points above the foot, not {gap}");
                }
            }
        }
    }
    assert!(found >= 6 * 2 * 4, "the buttons were found: {found}");
}
