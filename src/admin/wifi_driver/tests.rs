use super::super::stand_in::StandIn;
use super::*;

const STA: &str = "broadcom-sta-dkms_6.30.223.271-26_amd64.deb";
const DKMS: &str = "dkms_3.2.2-1~deb13u1_all.deb";
const HEADERS: &str = "linux-headers-amd64_6.12.117-1_amd64.deb";

fn folder(stand: &StandIn, files: &[&str]) {
    let dir = format!("{}/", wl::OFFLINE);
    stand.write(&format!("{dir}{}", wl::KERNEL), format!("{}\n", wl::running_kernel()).as_bytes());
    stand.write(&format!("{dir}{}", wl::LISTED), files.join("\n").as_bytes());
    for f in files {
        stand.write(&format!("{dir}{f}"), b"!<arch>\n");
    }
    tighten(stand);
}

fn tighten(stand: &StandIn) {
    use std::os::unix::fs::PermissionsExt;
    let dir = stand.path(wl::OFFLINE);
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    for e in std::fs::read_dir(&dir).unwrap().flatten() {
        if !e.file_type().unwrap().is_symlink() {
            std::fs::set_permissions(e.path(), std::fs::Permissions::from_mode(0o644)).unwrap();
        }
    }
}

fn rehearsal(stand: &StandIn, said: &str) {
    stand.prints("apt-get -s", said);
}

fn built(stand: &StandIn) {
    stand.prints("dkms status", &format!("broadcom-sta/6.30.223.271, {}, x86_64: installed\n", wl::running_kernel()));
}

#[test]
fn the_driver_goes_in_from_the_folder_alone_and_starts() {
    let stand = StandIn::all_well("wl-in");
    folder(&stand, &[STA, DKMS, HEADERS]);
    stand.prints("dpkg-query -W dkms", "ii \t3.2.2-1~deb13u1");
    rehearsal(&stand, "Inst broadcom-sta-dkms (6.30.223.271-26 local-deb [amd64])\nInst linux-headers-amd64 (6.12.117-1 local-deb [amd64])\n");
    built(&stand);
    install_with(false, false, &mut "".as_bytes()).unwrap();
    let ran = stand.ran();
    let apt = ran.iter().find(|r| r.starts_with("apt-get") && !r.contains(" -s ")).expect("apt ran");
    assert!(apt.contains("--no-remove") && apt.contains("Dir::Etc::SourceList=/dev/null") && apt.contains("Dir::Etc::SourceParts=/dev/null"), "{apt}");
    assert!(apt.contains(STA) && apt.contains(HEADERS) && !apt.contains(DKMS), "a package already here is left: {apt}");
    assert!(ran.iter().any(|r| r == "modprobe wl"), "{ran:?}");
}

#[test]
fn with_secure_boot_on_the_driver_waits_for_its_key_and_on_the_stick_is_refused() {
    let stand = StandIn::all_well("wl-secure");
    folder(&stand, &[STA]);
    rehearsal(&stand, "Inst broadcom-sta-dkms (6.30.223.271-26 local-deb [amd64])\n");
    built(&stand);
    stand.write(key_enrolment::DKMS_KEY, b"key");
    std::fs::set_permissions(stand.path(key_enrolment::DKMS_KEY), std::os::unix::fs::PermissionsExt::from_mode(0o644)).unwrap();
    install_with(true, false, &mut "abc123\n".as_bytes()).unwrap();
    assert!(!stand.ran().iter().any(|r| r.starts_with("modprobe")), "{:?}", stand.ran());
    assert!(stand.ran().iter().any(|r| r.ends_with(&format!("--import {}", stand.path(key_enrolment::DKMS_KEY).display()))), "the key is queued in the same step: {:?}", stand.ran());
    let err = install_with(true, true, &mut "abc123\n".as_bytes()).unwrap_err();
    assert_eq!(err, t!("admin-wl-stick-secure-boot"));
}

#[test]
fn a_folder_for_another_kernel_or_with_a_bad_list_is_refused_before_apt_runs() {
    let stand = StandIn::all_well("wl-refused");
    folder(&stand, &[STA]);
    stand.write(&format!("{}/{}", wl::OFFLINE, wl::KERNEL), b"6.1.0-old-amd64\n");
    assert_eq!(install_with(false, false, &mut "".as_bytes()).unwrap_err(), t!("admin-wl-other-kernel"));
    for list in ["../../etc/shadow", "/etc/passwd", "dkms 3.2_1_all.deb", "dkms_all.deb"] {
        folder(&stand, &[STA]);
        stand.write(&format!("{}/{}", wl::OFFLINE, wl::LISTED), format!("{STA}\n{list}\n").as_bytes());
        assert_eq!(install_with(false, false, &mut "".as_bytes()).unwrap_err(), t!("admin-wl-list-bad"), "{list}");
    }
    folder(&stand, &[DKMS]);
    assert_eq!(install_with(false, false, &mut "".as_bytes()).unwrap_err(), t!("admin-wl-list-bad"), "no driver in the list");
    folder(&stand, &[STA]);
    stand.write(&format!("{}/{}", wl::OFFLINE, wl::LISTED), format!("{STA}\n{HEADERS}\n").as_bytes());
    assert_eq!(install_with(false, false, &mut "".as_bytes()).unwrap_err(), t!("admin-wl-missing"), "a listed file that is not there");
    assert!(!stand.ran().iter().any(|r| r.starts_with("apt-get")), "{:?}", stand.ran());
}

#[test]
fn a_file_others_can_change_or_a_link_is_not_trusted() {
    use std::os::unix::fs::PermissionsExt;
    let stand = StandIn::all_well("wl-trust");
    folder(&stand, &[STA, DKMS]);
    let file = stand.path(&format!("{}/{DKMS}", wl::OFFLINE));
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o666)).unwrap();
    assert!(install_with(false, false, &mut "".as_bytes()).unwrap_err().contains(DKMS));
    std::fs::remove_file(&file).unwrap();
    std::os::unix::fs::symlink("/etc/hostname", &file).unwrap();
    assert!(install_with(false, false, &mut "".as_bytes()).unwrap_err().contains(DKMS));
    assert!(!stand.ran().iter().any(|r| r.starts_with("apt-get")));
}

#[test]
fn an_install_that_would_remove_or_bring_in_anything_else_is_refused() {
    let stand = StandIn::all_well("wl-rehearsal");
    folder(&stand, &[STA]);
    rehearsal(&stand, "Remv network-manager [1.52]\nInst broadcom-sta-dkms (6.30.223.271-26 local-deb [amd64])\n");
    assert!(install_with(false, false, &mut "".as_bytes()).unwrap_err().contains("network-manager"));
    drop(stand);
    let stand = StandIn::all_well("wl-rehearsal-more");
    folder(&stand, &[STA]);
    rehearsal(&stand, "Inst broadcom-sta-dkms (6.30.223.271-26 local-deb [amd64])\nInst cowsay (3.03 Debian:13 [all])\n");
    assert!(install_with(false, false, &mut "".as_bytes()).unwrap_err().contains("cowsay"));
    assert!(!stand.ran().iter().any(|r| r.starts_with("apt-get") && !r.contains(" -s ")));
}

#[test]
fn a_driver_that_will_not_build_is_taken_off_again_so_updates_go_on() {
    let stand = StandIn::failing("wl-unbuilt", "apt-get -q -y", "dkms build failed");
    folder(&stand, &[STA]);
    rehearsal(&stand, "Inst broadcom-sta-dkms (6.30.223.271-26 local-deb [amd64])\n");
    assert!(install_with(false, false, &mut "".as_bytes()).unwrap_err().contains("dkms build failed"));
    assert!(stand.ran().iter().any(|r| r == "dpkg --purge broadcom-sta-dkms"));
    drop(stand);
    let stand = StandIn::all_well("wl-unbuilt-quiet");
    folder(&stand, &[STA]);
    rehearsal(&stand, "Inst broadcom-sta-dkms (6.30.223.271-26 local-deb [amd64])\n");
    stand.prints("dkms status", "broadcom-sta/6.30.223.271: added\n");
    assert_eq!(install_with(false, false, &mut "".as_bytes()).unwrap_err(), t!("admin-wl-not-built"));
    assert!(stand.ran().iter().any(|r| r == "dpkg --purge broadcom-sta-dkms"));
}

#[test]
fn a_password_the_blue_screen_cannot_take_is_refused_before_anything_goes_in() {
    let stand = StandIn::all_well("wl-bad-key");
    folder(&stand, &[STA]);
    for bad in ["", "pass word", "pässword", "p@ss"] {
        assert_eq!(install_with(true, false, &mut format!("{bad}\n").as_bytes()).unwrap_err(), t!("admin-wl-key-password"), "{bad}");
    }
    assert!(stand.ran().is_empty(), "{:?}", stand.ran());
}

#[test]
fn the_key_is_queued_once_with_a_password_the_blue_screen_can_take() {
    let stand = StandIn::all_well("wl-key");
    assert_eq!(queue_key("abc123").unwrap_err(), t!("admin-wl-key-missing"));
    stand.write(key_enrolment::DKMS_KEY, b"key");
    std::fs::set_permissions(stand.path(key_enrolment::DKMS_KEY), std::os::unix::fs::PermissionsExt::from_mode(0o644)).unwrap();
    queue_key("abc123").unwrap();
    assert!(stand.ran().iter().any(|r| r.ends_with(&format!("--import {}", stand.path(key_enrolment::DKMS_KEY).display()))), "{:?}", stand.ran());
    drop(stand);
    let stand = StandIn::all_well("wl-key-known");
    stand.write(key_enrolment::DKMS_KEY, b"key");
    std::fs::set_permissions(stand.path(key_enrolment::DKMS_KEY), std::os::unix::fs::PermissionsExt::from_mode(0o644)).unwrap();
    stand.prints(key_enrolment::test_command("").join(" ").trim_end(), "the key is already enrolled\n");
    queue_key("abc123").unwrap();
    assert!(stand.ran().is_empty(), "{:?}", stand.ran());
}

#[test]
fn a_failed_run_takes_off_only_what_it_put_in() {
    let stand = StandIn::failing("wl-before", "apt-get -q -y", "unpack failed");
    folder(&stand, &[STA, HEADERS]);
    stand.prints("dpkg-query -W broadcom-sta-dkms", "ii \t6.30.223.271-26");
    rehearsal(&stand, "Inst linux-headers-amd64 (6.12.117-1 local-deb [amd64])\n");
    assert!(install_with(false, false, &mut "".as_bytes()).unwrap_err().contains("unpack failed"));
    let purged: Vec<String> = stand.ran().into_iter().filter(|r| r.starts_with("dpkg --purge")).collect();
    assert_eq!(purged, ["dpkg --purge linux-headers-amd64"], "the driver that was already there stays");
    drop(stand);
    let stand = StandIn::all_well("wl-before-unbuilt");
    folder(&stand, &[STA]);
    stand.prints("dpkg-query -W broadcom-sta-dkms", "ii \t6.30.223.271-26");
    stand.prints("dkms status", "broadcom-sta/6.30.223.271: added\n");
    assert_eq!(install_with(false, false, &mut "".as_bytes()).unwrap_err(), t!("admin-wl-not-built"));
    assert!(!stand.ran().iter().any(|r| r.starts_with("dpkg --purge")), "{:?}", stand.ran());
}
