//! Made-up /sys trees and made-up logs.

use super::*;
use std::path::PathBuf;

pub(super) fn tree(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("trindle-no-driver-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("bus/pci/devices")).unwrap();
    std::fs::create_dir_all(d.join("bus/usb/devices")).unwrap();
    d
}

pub(super) fn pci(sys: &Path, addr: &str, class: &str, vendor: &str, device: &str, driver: bool) {
    let d = sys.join("bus/pci/devices").join(addr);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("class"), format!("{class}\n")).unwrap();
    std::fs::write(d.join("vendor"), format!("{vendor}\n")).unwrap();
    std::fs::write(d.join("device"), format!("{device}\n")).unwrap();
    if driver {
        std::fs::create_dir_all(sys.join("drivers/x")).unwrap();
        std::os::unix::fs::symlink(sys.join("drivers/x"), d.join("driver")).unwrap();
    }
}

pub(super) fn usb_face(sys: &Path, dev: &str, face: &str, id: (&str, &str), class: (&str, &str, &str), driver: bool) {
    let root = sys.join("bus/usb/devices");
    let d = root.join(dev);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("idVendor"), format!("{}\n", id.0)).unwrap();
    std::fs::write(d.join("idProduct"), format!("{}\n", id.1)).unwrap();
    let f = root.join(face);
    std::fs::create_dir_all(&f).unwrap();
    std::fs::write(f.join("bInterfaceClass"), format!("{}\n", class.0)).unwrap();
    std::fs::write(f.join("bInterfaceSubClass"), format!("{}\n", class.1)).unwrap();
    std::fs::write(f.join("bInterfaceProtocol"), format!("{}\n", class.2)).unwrap();
    if driver {
        std::fs::create_dir_all(sys.join("drivers/u")).unwrap();
        std::os::unix::fs::symlink(sys.join("drivers/u"), f.join("driver")).unwrap();
    }
}

#[test]
fn a_known_chip_with_no_driver_is_found_and_named() {
    let sys = tree("known");
    pci(&sys, "0000:03:00.0", "0x028000", "0x14c3", "0x7902", false);
    let found = scan_in(&sys, None);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].class, Class::Wifi);
    let said = words(&found[0]);
    assert!(said.contains("MediaTek MT7902") && said.contains("7.1") && said.contains("USB Wi-Fi adapter"), "{said}");
    std::fs::remove_dir_all(&sys).unwrap();
}

#[test]
fn a_chip_with_a_driver_bound_says_nothing() {
    let sys = tree("bound");
    pci(&sys, "0000:03:00.0", "0x028000", "0x14c3", "0x7902", true);
    pci(&sys, "0000:00:02.0", "0x030000", "0x8086", "0x9a49", true);
    pci(&sys, "0000:00:1f.3", "0x040300", "0x8086", "0x51c8", true);
    usb_face(&sys, "1-3", "1-3:1.0", ("8087", "0033"), ("e0", "01", "01"), true);
    assert!(scan_in(&sys, Some("")).is_empty());
    std::fs::remove_dir_all(&sys).unwrap();
}

#[test]
fn an_unknown_chip_with_no_driver_still_gets_a_plain_line() {
    let sys = tree("unknown");
    pci(&sys, "0000:00:02.0", "0x030000", "0x1234", "0xabcd", false);
    pci(&sys, "0000:00:1f.3", "0x040300", "0x1111", "0x2222", false);
    pci(&sys, "0000:00:14.0", "0x0c0330", "0x8086", "0x0001", false);
    usb_face(&sys, "1-4", "1-4:1.0", ("0a12", "0001"), ("e0", "01", "01"), false);
    let found = scan_in(&sys, None);
    assert_eq!(found.len(), 3, "{found:?}");
    let all: Vec<String> = found.iter().map(words).collect();
    assert!(all.iter().any(|w| w.contains("1234:abcd")), "{all:?}");
    assert!(all.iter().any(|w| w.contains("1111:2222")), "{all:?}");
    assert!(all.iter().any(|w| w.contains("0a12:0001")), "{all:?}");
    assert!(all.iter().all(|w| !w.contains('\u{2014}')));
    std::fs::remove_dir_all(&sys).unwrap();
}

#[test]
fn a_known_usb_chip_with_no_driver_is_found_by_its_numbers_and_a_bound_one_is_not() {
    let sys = tree("usb");
    usb_face(&sys, "1-1", "1-1:1.0", ("0d8c", "0014"), ("01", "01", "00"), false);
    usb_face(&sys, "1-2", "1-2:1.0", ("0d8c", "0015"), ("01", "01", "00"), true);
    let found = scan_in(&sys, None);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].class, Class::Sound);
    assert_eq!(found[0].id, "0d8c:0014");
    std::fs::remove_dir_all(&sys).unwrap();
}

#[test]
fn a_missing_firmware_file_in_the_log_is_found_for_a_known_chip() {
    let sys = tree("firmware");
    let log = "Bluetooth: hci1: Direct firmware load for mediatek/BT_RAM_CODE_MT7902_1_1_hdr.bin failed with error -2\n\
               Bluetooth: hci1: Failed to load firmware file\n";
    let found = scan_in(&sys, Some(log));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].class, Class::Bluetooth);
    let said = words(&found[0]);
    assert!(said.contains("MediaTek MT7902") && said.contains("firmware-mediatek") && said.contains("20260916"), "{said}");
    assert!(!said.contains("USB Wi-Fi adapter"));
    std::fs::remove_dir_all(&sys).unwrap();
}

#[test]
fn a_failed_try_beside_a_working_driver_is_not_a_fault() {
    let sys = tree("tries");
    pci(&sys, "0000:03:00.0", "0x028000", "0x8086", "0x2725", true);
    let log = "iwlwifi 0000:03:00.0: Direct firmware load for iwlwifi-ty-a0-gf-a0-89.ucode failed with error -2\n";
    assert!(scan_in(&sys, Some(log)).is_empty());
    std::fs::remove_dir_all(&sys).unwrap();
}

#[test]
fn an_unknown_firmware_file_is_said_beside_a_chip_with_no_driver() {
    let sys = tree("generic-fw");
    pci(&sys, "0000:03:00.0", "0x028000", "0x8086", "0x2725", false);
    let log = "iwlwifi 0000:03:00.0: Direct firmware load for iwlwifi-ty-a0-gf-a0-89.ucode failed with error -2\n";
    let found = scan_in(&sys, Some(log));
    assert_eq!(found.len(), 1);
    let said = words(&found[0]);
    assert!(said.contains("iwlwifi-ty-a0-gf-a0-89.ucode") && said.contains("USB Wi-Fi adapter"), "{said}");
    std::fs::remove_dir_all(&sys).unwrap();
}

#[test]
fn an_unreadable_log_says_nothing_about_firmware() {
    let sys = tree("no-log");
    assert!(scan_in(&sys, None).is_empty());
    std::fs::remove_dir_all(&sys).unwrap();
}

#[test]
fn lines_are_kept_per_class_and_the_words_are_in_the_word_file() {
    let sys = tree("classes");
    pci(&sys, "0000:03:00.0", "0x028000", "0x14c3", "0x7902", false);
    pci(&sys, "0000:00:02.0", "0x030000", "0x1234", "0xabcd", false);
    let found = scan_in(&sys, None);
    assert_eq!(lines_for(&found, Class::Wifi).len(), 1);
    assert_eq!(lines_for(&found, Class::Graphics).len(), 1);
    assert!(lines_for(&found, Class::Sound).is_empty() && lines_for(&found, Class::Bluetooth).is_empty());
    assert_eq!(HELP, "hardware-no-driver");
    let ftl = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/share/lang/en/common.ftl")).unwrap();
    for key in ["known-driver", "known-firmware", "generic", "generic-firmware", "stick", "more", "class-wifi"] {
        assert!(ftl.contains(&format!("common-no-driver-{key} =")), "{key}");
    }
    std::fs::remove_dir_all(&sys).unwrap();
}

#[test]
fn every_chip_broadcoms_driver_lists_is_told_by_that_list_and_others_are_not() {
    let sys = tree("broadcom");
    for (n, id) in ["4311", "4331", "4360", "43a0", "43b1", "4727"].iter().enumerate() {
        pci(&sys, &format!("0000:0{n}:00.0"), "0x028000", "0x14e4", &format!("0x{id}"), false);
    }
    let found = scan_in(&sys, None);
    let offered: Vec<&str> = found.iter().filter(|f| f.known == Some(&WL)).map(|f| f.id.as_str()).collect();
    assert_eq!(offered, ["14e4:4311", "14e4:4331", "14e4:43a0", "14e4:43b1", "14e4:4727"], "4360 is not a PCI id the list has");
    assert!(!wl::drives((0x14e4, 0x43ba)) && !wl::drives((0x14e4, 0x4318)) && !wl::drives((0x8086, 0x43a0)));
    let said = words(&found[1]);
    assert!(said.contains("Broadcom Wi-Fi (14e4:4331)") && said.contains("broadcom-sta-dkms") && said.contains("cable"), "{said}");
    std::fs::remove_dir_all(&sys).unwrap();
}

#[test]
fn the_list_matches_what_broadcoms_package_drives() {
    let ids: Vec<&str> = include_str!("../../../system/apt/broadcom-wl-ids.txt").lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(ids.len(), 19);
    assert!(ids.iter().all(|l| l.len() == 9 && l.starts_with("14e4:") && l[5..].bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())));
    let hook = include_str!("../../../tools/iso/config/hooks/normal/0120-offline-wifi.hook.chroot");
    assert!(hook.contains("/usr/share/trindle/broadcom-wl-ids.txt") && hook.contains("metainfo"), "the image build checks the list");
    assert!(include_str!("../../../tools/system-files.sh").contains("system/apt/broadcom-wl-ids.txt"));
}

#[test]
fn the_driver_is_offered_by_what_this_computer_has_of_it() {
    let sys = tree("wl-here");
    pci(&sys, "0000:03:00.0", "0x028000", "0x14e4", "0x43a0", false);
    let ready = scan_here(&sys, None, wl::Here { offline: true, failed: false });
    assert_eq!(ready[0].known, Some(&WL_READY));
    let said = words_named(&ready[0], Some("BCM4360 802.11ac"));
    assert!(said.contains("BCM4360 802.11ac") && said.contains("ready to install") && !said.contains("cable") && !said.contains("stick"), "{said}");
    let failed = scan_here(&sys, None, wl::Here { offline: true, failed: true });
    assert_eq!(failed[0].known, Some(&WL_FAILED));
    let chip = format!("{} ({})", WL_FAILED.chip, failed[0].id);
    assert!(words(&failed[0]).starts_with(t!("common-no-driver-wl-failed", chip = chip.as_str()).as_str()));
    std::fs::remove_dir_all(&sys).unwrap();
}

#[test]
fn what_this_computer_has_of_the_driver_is_read_from_its_files() {
    let dir = tree("wl-files");
    assert!(!wl::offline_for(&dir, "6.12.117+deb13-amd64"));
    std::fs::write(dir.join(wl::KERNEL), "6.12.117+deb13-amd64\n").unwrap();
    assert!(!wl::offline_for(&dir, "6.12.117+deb13-amd64"), "no list");
    std::fs::write(dir.join(wl::LISTED), "broadcom-sta-dkms_6.30.223.271-26_amd64.deb\n").unwrap();
    assert!(wl::offline_for(&dir, "6.12.117+deb13-amd64"));
    assert!(!wl::offline_for(&dir, "6.12.120+deb13-amd64") && !wl::offline_for(&dir, ""), "another kernel");
    let failed = dir.join("dkms-failed");
    assert!(!wl::failed_in(&failed));
    std::fs::write(&failed, "v4l2loopback\n").unwrap();
    assert!(!wl::failed_in(&failed));
    std::fs::write(&failed, "v4l2loopback\nbroadcom-sta\n").unwrap();
    assert!(wl::failed_in(&failed));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_wl_chip_on_b43s_bus_with_no_b43_firmware_is_offered_wl_instead() {
    let sys = tree("b43-wl");
    pci(&sys, "0000:03:00.0", "0x028000", "0x14e4", "0x4331", true);
    let log = "b43-phy0 ERROR: Firmware file \"b43/ucode29_mimo.fw\" not found\nb43 bcma0:1: Direct firmware load for b43/ucode29_mimo.fw failed with error -2\n";
    let found = scan_in(&sys, Some(log));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((found[0].known, found[0].id.as_str()), (Some(&WL), "14e4:4331"));
    assert!(!words(&found[0]).contains("firmware-b43-installer"));
    std::fs::remove_dir_all(&sys).unwrap();
}

#[test]
fn a_broadcom_b43_chip_whose_firmware_is_missing_is_named_once_with_its_firmware_package() {
    let sys = tree("b43");
    pci(&sys, "0000:03:00.0", "0x028000", "0x14e4", "0x4318", true);
    let log = "b43 ssb0:0: Direct firmware load for b43/ucode15.fw failed with error -2\nb43 ssb0:0: Direct firmware load for b43/ucode5.fw failed with error -2\n";
    let found = scan_in(&sys, Some(log));
    assert_eq!(found.len(), 1, "{found:?}");
    let said = words(&found[0]);
    assert!(said.contains("b43") && said.contains("firmware-b43-installer") && said.contains("cable") && said.contains("USB Wi-Fi adapter"), "{said}");
    let legacy = scan_in(&sys, Some("b43legacy ssb0:0: Direct firmware load for b43legacy/ucode4.fw failed with error -2\n"));
    assert!(words(&legacy[0]).contains("firmware-b43legacy-installer"));
    assert!(scan_in(&sys, Some("iwlwifi 0000:03:00.0: Direct firmware load for b43x/ucode5.fw failed with error -2\n")).is_empty());
    std::fs::remove_dir_all(&sys).unwrap();
}

#[test]
fn an_intel_wifi_family_with_no_firmware_for_this_kernel_says_it_needs_a_newer_kernel() {
    let sys = tree("newer");
    pci(&sys, "0000:03:00.0", "0x028000", "0x8086", "0xe340", false);
    let log = "iwlwifi 0000:03:00.0: Direct firmware load for iwlwifi-sc-a0-fm-c0-93.ucode failed with error -2\n";
    let said = words(&scan_in(&sys, Some(log))[0]);
    assert!(said.contains("newer kernel"), "{said}");
    std::fs::remove_dir_all(&sys).unwrap();
}

#[test]
fn the_stick_sentence_joins_a_wifi_line_by_the_word_files() {
    let joined = with_stick("Line.".to_string(), Class::Wifi);
    assert_eq!(joined, t!("common-sentences-next", before = "Line.", next = t!("common-no-driver-stick")));
    assert_eq!(with_stick("Line.".to_string(), Class::Graphics), "Line.");
}
