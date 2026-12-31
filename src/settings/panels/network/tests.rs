//! Tests for the Network page.

use super::join::{Heard, reason_to_say, KeyMgmt, key_mgmt, new_settings, security_mismatch, ACTIVE_JOINED, ACTIVE_LEAVING, ACTIVE_LEFT, AUTH_LOOKS, Join, Joining, REASON_NO_PASSWORD, STATE_NEED_AUTH, join_failed_words, join_step, refusal_for_log};
use super::refresh::chip_without_driver;
use super::*;

#[test]
fn a_network_keeps_its_place_when_it_is_joined() {
    use crate::settings::ui::Do;
    let events = crate::toolkit::event::Loop::new();
    let asks = events.post(|_: Do| {});
    let kit = Kit::new(events.clone(), asks, None, None);
    let all = ["Home", "Home guests", "Cafe on the corner", "Number 14", "Printer setup", "A new one"];
    let lines = |n: &Network| -> Vec<String> {
        n.networks(&kit).said().into_iter().filter(|w| all.contains(&w.as_str())).collect()
    };
    let mut n = Network::made_up();
    let opened = ["Home", "Number 14", "Home guests", "Cafe on the corner", "Printer setup"];
    assert_eq!(lines(&n), opened);
    n.shown.active_ap = "/ap/3".into();
    n.shown.saved.insert("Cafe on the corner".into(), "/saved/3".into());
    n.shown.aps.get_mut("Cafe on the corner").unwrap().strength = 99;
    n.shown.aps.insert("A new one".into(), Ap { path: "/ap/9".into(), strength: 100, secure: true, enterprise: false, mgmt: KeyMgmt::Psk });
    n.arrange();
    assert_eq!(lines(&n), ["Home", "Number 14", "Home guests", "Cafe on the corner", "Printer setup", "A new one"],
               "no line moved, and the new one is last");
    n.shown.aps.remove("Home guests");
    n.arrange();
    assert_eq!(lines(&n), ["Home", "Number 14", "Cafe on the corner", "Printer setup", "A new one"]);
    n.order.forget();
    n.arrange();
    assert_eq!(lines(&n), ["Cafe on the corner", "Home", "Number 14", "A new one", "Printer setup"]);
}

#[test]
fn the_networks_card_stays_greyed_with_wifi_off() {
    use crate::settings::ui::Do;
    let events = crate::toolkit::event::Loop::new();
    let asks = events.post(|_: Do| {});
    let kit = Kit::new(events.clone(), asks, None, None);
    let off = Network::flipped().remove(1);
    let said = off.view(&kit).said();
    assert!(said.contains(&"Networks in range".to_string()));
    assert!(said.contains(&"Switch on Wi-Fi to see the networks in range.".to_string()));
    let mut none = Network::flipped().remove(1);
    none.shown.wifi = false;
    assert!(!none.view(&kit).said().contains(&"Networks in range".to_string()));
}

#[test]
fn the_connection_in_one_sentence() {
    let home = ("Home".to_string(), 80);
    assert_eq!(headline_words(true, Some(&home), false), ("Connected to Home. The signal is strong.".to_string(), Tone::Plain));
    let far = ("Home".to_string(), 20);
    assert_eq!(headline_words(true, Some(&far), false).1, Tone::Warn);
    assert_eq!(headline_words(true, None, true).0, "Connected by cable.");
    assert_eq!(headline_words(false, None, false).1, Tone::Calm);
    assert_eq!(headline_words(true, None, false).1, Tone::Warn);
}

#[test]
fn a_wifi_chip_with_no_driver_is_seen() {
    let at = std::env::temp_dir().join(format!("trindle-pci-{}", std::process::id()));
    let chip = at.join("0000:03:00.0");
    std::fs::create_dir_all(&chip).unwrap();
    std::fs::write(chip.join("class"), "0x028000\n").unwrap();
    assert!(chip_without_driver(&at));
    std::fs::create_dir(chip.join("driver")).unwrap();
    assert!(!chip_without_driver(&at));
    let _ = std::fs::remove_dir_all(&at);
    assert!(!chip_without_driver(&at));
}

#[test]
fn a_join_is_joined_only_once_the_network_says_so() {
    assert_eq!(join_step(Some(1), 50, 0, 0), Join::Waiting);
    assert_eq!(join_step(Some(ACTIVE_JOINED), STATE_ACTIVATED, 0, 0), Join::Joined);
    assert_eq!(join_step(Some(ACTIVE_LEFT), 120, 7, 0), Join::Failed(7));
    assert_eq!(join_step(Some(ACTIVE_LEAVING), 110, 53, 0), Join::Failed(53));
    assert_eq!(join_step(None, STATE_DISCONNECTED, 11, 0), Join::Failed(11));
    assert_eq!(join_step(Some(1), STATE_NEED_AUTH, 0, 1), Join::Waiting);
    assert_eq!(join_step(Some(1), STATE_NEED_AUTH, 0, AUTH_LOOKS), Join::Failed(REASON_NO_PASSWORD));
}

#[test]
fn why_a_join_failed_is_said_in_words_that_say_what_to_do() {
    assert_eq!(join_failed_words(7, Password::Typed), "Incorrect password.");
    assert_eq!(join_failed_words(8, Password::Typed), "Incorrect password.");
    assert_eq!(join_failed_words(8, Password::Kept),
               "The saved password wasn't accepted. Remove the network, then join again.");
    assert_eq!(join_failed_words(53, Password::None), "Trindle couldn't find the network. Check its name and that it is in range.");
    assert_eq!(join_failed_words(17, Password::Typed), "Joined the network but got no address. Try again, or restart the router.");
    let honest = "Couldn't join the network. Move closer to the router, then try again.";
    assert_eq!(join_failed_words(8, Password::None), honest);
    assert_eq!(join_failed_words(0, Password::Typed), honest);
    assert_eq!(join_failed_words(999, Password::Kept), honest);
    let bad = Failed::new("org.freedesktop.NetworkManager.Settings.Connection.InvalidProperty", "802-11-wireless-security.psk: property is invalid");
    assert_eq!(refused_words(&bad), "The password can't be used for Wi-Fi. Check it, then try again.");
    assert_eq!(refused_words(&Failed::new("org.freedesktop.NetworkManager.UnknownDevice", "Device not found")), "Couldn't join the network. Try again.");
}

#[test]
fn a_wrong_password_is_said_under_its_network_and_the_box_stays_to_try_again() {
    use crate::settings::ui::stand::Stand;
    let mut s = Stand::new(Box::new(Network::made_up()));
    let key = ap_key("Number 14");
    let joining = |how: Password| Joining { key: ap_key("Number 14"), device: "/device/1".into(), active: "/active/1".into(),
                                           added: Some("/settings/9".into()), password: how, looks: 4, auth: AUTH_LOOKS, retry: None, heard: Heard::default() };
    s.page::<Network, _>(|n, k| {
        n.asking = Some(Asking::Password("Number 14".into()));
        n.pass_typed = Zeroizing::new("wrong-pass".into());
        k.say(&ap_key("Number 14"), "Joining...", true, true);
        n.join_ended(k, joining(Password::Typed), Join::Failed(REASON_NO_PASSWORD));
    });
    assert_eq!(s.red(&key).as_deref(), Some("Incorrect password."));
    assert!(!s.glows(&key));
    assert!(s.page::<Network, _>(|n, _| n.asking == Some(Asking::Password("Number 14".into()))), "the box is still there");
    s.page::<Network, _>(|n, k| n.join_ended(k, joining(Password::Typed), Join::Joined));
    assert_eq!(s.red(&key), None);
    assert!(s.glows(&key));
    assert!(s.page::<Network, _>(|n, _| n.asking.is_none() && n.pass_typed.is_empty()));
}

#[test]
fn the_wifi_switch_never_does_nothing_and_never_stays_wrongly_switched() {
    use crate::settings::ui::stand::Stand;
    let mut s = Stand::new(Box::new(Network::made_up()));
    s.page::<Network, _>(|n, k| n.switch_wifi(k, false));
    assert_eq!(s.red(WIFI).as_deref(), Some(crate::settings::ui::no_system_bus()));
    assert!(s.page::<Network, _>(|n, _| n.enabled));
    s.page::<Network, _>(|_, k| disconnect(k, "/device/1", "network:wired:/device/1"));
    assert_eq!(s.red("network:wired:/device/1").as_deref(), Some(crate::settings::ui::no_system_bus()));
}

#[test]
fn the_headline_follows_the_language_and_falls_back_word_by_word() {
    use crate::toolkit::lang::{english, with_catalogue, Bundle, Catalogue};
    let french = "settings-network-top-cable = Connecté par câble.\n";
    with_catalogue(Catalogue::new(Bundle::from_text("fr", french), english()), || {
        assert_eq!(headline_words(true, None, true).0, "Connecté par câble.");
        assert_eq!(headline_words(false, None, false).0, "Wi-Fi is off.");
    });
}

#[test]
fn a_password_typed_and_not_sent_is_cleared_when_the_page_is_left() {
    use crate::settings::ui::stand::Stand;
    let mut s = Stand::new(Box::new(Network::made_up()));
    s.page::<Network, _>(|n, k| {
        n.asking = Some(Asking::Password("Number 14".into()));
        n.pass_typed = Zeroizing::new("half-typed".into());
        n.hidden(k);
        assert!(n.pass_typed.is_empty() && n.asking.is_none());
    });
}

#[test]
fn a_second_wifi_adapter_does_not_run_into_the_firsts_counts() {
    use crate::settings::ui::stand::Stand;
    let mut s = Stand::new(Box::new(Network::made_up()));
    let wifi = || -> crate::toolkit::bus::Props {
        std::iter::once(("DeviceType".to_string(), zbus::zvariant::Value::from(2u32 ).try_into().unwrap())).collect()
    };
    s.page::<Network, _>(|n, k| {
        n.wifi_device = None;
        n.next = Found { waiting: 2, ..Found::default() };
        n.got_device(k, "/device/1", wifi());
        assert_eq!((n.wifi_device.as_deref(), n.next.waiting), (Some("/device/1"), 2), "the first adapter is being read");
        n.got_device(k, "/device/2", wifi());
        assert_eq!((n.wifi_device.as_deref(), n.next.waiting), (Some("/device/1"), 1), "the second adapter took the page's device or was read as well");
    });
}

#[test]
fn a_network_that_needs_a_username_says_so_and_asks_for_no_password() {
    use crate::settings::ui::stand::Stand;
    let mut s = Stand::new(Box::new(Network::made_up()));
    let ap = Ap { path: "/ap/20".into(), strength: 70, secure: true, enterprise: true, mgmt: KeyMgmt::Psk };
    s.page::<Network, _>(|n, k| {
        n.connect(k, "University", &ap);
        assert!(n.asking.is_none(), "a password box was opened for a network that cannot use one");
    });
    assert_eq!(s.red(&ap_key("University")).as_deref(), Some("The network needs a username as well as a password. Trindle can't join those yet."));
}

#[test]
fn no_line_under_a_network_control_explains_it() {
    use crate::settings::ui::Do;
    let events = crate::toolkit::event::Loop::new();
    let asks = events.post(|_: Do| {});
    let kit = Kit::new(events, asks, None, None);
    let mut said = Network::made_up().view(&kit).said().join("|");
    said.push_str(&Network::flipped().remove(1).view(&kit).said().join("|"));
    for old in ["Type the exact name, with capitals.", "Trindle checks again each time you open this page."] {
        assert!(!said.contains(old), "{old} is still on the page");
    }
}

#[test]
fn the_key_management_follows_the_access_point() {
    const PSK: u32 = 0x100;
    const SAE: u32 = 0x400;
    assert_eq!(key_mgmt(0, SAE), KeyMgmt::Sae, "WPA3 only");
    assert_eq!(key_mgmt(0, PSK), KeyMgmt::Psk, "WPA2 only");
    assert_eq!(key_mgmt(0, PSK | SAE), KeyMgmt::Psk, "transition mode");
    assert_eq!(key_mgmt(PSK, 0), KeyMgmt::Psk, "the older WPA");
    assert_eq!(key_mgmt(PSK, SAE), KeyMgmt::Sae, "the newer offer is the one used");
    assert_eq!(key_mgmt(0, 0x800), KeyMgmt::Unsupported, "OWE");
    assert_eq!(key_mgmt(0, 0x2000), KeyMgmt::Unsupported, "Suite B");
    assert_eq!(key_mgmt(0, 0), KeyMgmt::Psk, "no flags: the usual");
}

#[test]
fn the_join_password_is_lent_to_the_settings_not_copied() {
    let password = Zeroizing::new("correct-horse".to_string());
    let settings = new_settings("Home", false, KeyMgmt::Psk, Some(&password));
    let Some(zbus::zvariant::Value::Str(psk)) = settings["802-11-wireless-security"].get("psk") else { panic!("no psk") };
    assert_eq!(psk.as_str().as_ptr(), password.as_ptr());
}

#[test]
fn the_join_password_stays_wiped_text_to_the_call() {
    let _: fn(&mut Network, &mut Kit, &str, Option<Zeroizing<String>>, KeyMgmt) = Network::add_hidden_as;
    let _: fn(&mut Network, &mut Kit, &str, &Ap, Option<Zeroizing<String>>) = Network::add;
    let retry: Option<(String, Zeroizing<String>)> = Some(("Home".into(), Zeroizing::new("correct-horse".into())));
    let _ = Joining { key: ap_key("Home"), device: "/device/1".into(), active: "/active/1".into(), added: None,
                      password: Password::Typed, looks: 0, auth: 0, retry, heard: Heard::default() };
}

#[test]
fn new_settings_carry_the_key_management() {
    let said = |mgmt, hidden| {
        let s = new_settings("Home", hidden, mgmt, Some("correct-horse"));
        let sec = &s["802-11-wireless-security"];
        (String::try_from(sec["key-mgmt"].try_clone().unwrap()).unwrap(), s["802-11-wireless"].contains_key("hidden"))
    };
    assert_eq!(said(KeyMgmt::Sae, false), ("sae".to_string(), false));
    assert_eq!(said(KeyMgmt::Psk, true), ("wpa-psk".to_string(), true));
    assert!(!new_settings("Open", false, KeyMgmt::Psk, None).contains_key("802-11-wireless-security"));
}

#[test]
fn a_refusal_about_other_security_settings_is_not_a_wrong_password() {
    let other = Failed::new("org.freedesktop.NetworkManager.Settings.InvalidConnection", "802-11-wireless-security.key-mgmt: property is invalid");
    assert_eq!(refused_words(&other), "Couldn't join the network. Try again.");
    let mismatch = Failed::new("org.freedesktop.NetworkManager.UnknownConnection", "802-11-wireless-security: connection does not match the access point");
    assert_eq!(refused_words(&mismatch), "Couldn't join the network. Try again.");
}

#[test]
fn only_a_bad_secret_reason_says_the_password_was_not_accepted() {
    let own = "Couldn't join the network. Try again.";
    let far = "Couldn't join the network. Move closer to the router, then try again.";
    for (reason, honest) in [(9, own), (10, own), (11, far)] {
        assert_eq!(join_failed_words(reason, Password::Typed), honest, "reason {reason}");
        assert_eq!(join_failed_words(reason, Password::Kept), honest, "reason {reason}");
    }
    assert_eq!(join_failed_words(7, Password::Typed), "Incorrect password.");
    assert_eq!(join_failed_words(8, Password::Kept), "The saved password wasn't accepted. Remove the network, then join again.");
}

#[test]
fn a_hidden_network_is_tried_as_wpa3_when_the_settings_did_not_match() {
    assert!(security_mismatch(9) && security_mismatch(10) && security_mismatch(11) && security_mismatch(53));
    assert!(!security_mismatch(7) && !security_mismatch(8) && !security_mismatch(0));
}

#[test]
fn a_network_with_unsupported_security_says_so() {
    use crate::settings::ui::stand::Stand;
    let mut s = Stand::new(Box::new(Network::made_up()));
    let ap = Ap { path: "/ap/21".into(), strength: 70, secure: true, enterprise: false, mgmt: KeyMgmt::Unsupported };
    s.page::<Network, _>(|n, k| {
        n.connect(k, "Airport", &ap);
        assert!(n.asking.is_none(), "a password box was opened for a network that cannot use one");
    });
    assert_eq!(s.red(&ap_key("Airport")).as_deref(), Some("The network's security isn't supported yet."));
}

#[test]
fn a_refused_join_is_logged_without_the_password() {
    let e = Failed { name: "org.freedesktop.NetworkManager.Settings.Connection.InvalidProperty".into(),
                     text: "802-11-wireless-security.psk: 'hunter22hunter22' is invalid".into() };
    let line = refusal_for_log(&e);
    assert!(line == e.name && !line.contains("hunter22"), "{line}");
}

#[test]
fn the_reason_heard_as_the_device_failed_is_used_when_the_join_ends_with_none() {
    for (at_end, heard, told) in [(0, 7, 7), (0, 53, 53), (0, 0, 0), (11, 7, 11), (7, 0, 7)] {
        assert_eq!(reason_to_say(at_end, heard), told, "ended with {at_end}, heard {heard}");
    }
}

#[test]
fn a_failed_join_is_told_by_the_reason_the_device_gave_and_the_listening_ends_with_it() {
    use crate::settings::ui::stand::Stand;
    use crate::toolkit::bus::{testing::own_daemon, Bus};
    use crate::toolkit::event::Loop;
    let daemon = own_daemon();
    assert!(daemon.1.starts_with("unix:"), "{}", daemon.1);
    let lp = Loop::new();
    let (bus, nm) = (Bus::at(&lp, &daemon.1).unwrap(), Bus::at(&lp, &daemon.1).unwrap());
    let named = std::rc::Rc::new(std::cell::Cell::new(false));
    let got = named.clone();
    nm.own_firmly(NM, &lp, move |yes| got.set(yes));
    let turn = |done: &dyn Fn() -> bool| {
        crate::common::test_clock::until(crate::common::test_clock::TURNS, || {
            let quit = lp.clone();
            lp.after(std::time::Duration::ZERO, move || quit.quit());
            lp.run();
            done()
        })
    };
    assert!(turn(&|| named.get()), "the stand-in never had NetworkManager's name");
    let mut s = Stand::new(Box::new(Network::made_up()));
    let not_found = "Trindle couldn't find the network. Check its name and that it is in range.";
    let kept = "The saved password wasn't accepted. Remove the network, then join again.";
    let honest = "Couldn't join the network. Move closer to the router, then try again.";
    for (why, how, told) in [(Some(7u32), Password::Typed, "Incorrect password."), (Some(7), Password::Kept, kept),
                             (Some(53), Password::Typed, not_found), (None, Password::Typed, honest)] {
        let heard = Heard::on(&bus, "/device/1");
        let listening = std::rc::Rc::downgrade(&heard.failed);
        let states = why.map(|why| (120u32, 50u32, why)).into_iter().chain([(30, 120, 0)]);
        for body in states {
            nm.emit("/device/1", DEVICE, "StateChanged", &body).unwrap();
        }
        nm.emit("/device/2", DEVICE, "StateChanged", &(120u32, 50u32, 53u32)).unwrap();
        let want = why.unwrap_or(0);
        turn(&|| want != 0 && heard.failed.get() == want);
        assert_eq!(heard.failed.get(), want, "the reason heard");
        let j = Joining { key: ap_key("Number 14"), device: "/device/1".into(), active: "/active/1".into(), added: None,
                          password: how, looks: 1, auth: 0, retry: None, heard };
        s.page::<Network, _>(|n, k| n.join_ended(k, j, Join::Failed(0)));
        assert_eq!(s.red(&ap_key("Number 14")).as_deref(), Some(told), "reason {why:?}, {how:?}");
        assert!(listening.upgrade().is_none(), "still listening after the join ended");
    }
}

#[test]
fn the_red_words_go_when_the_password_box_is_closed_or_opened_again() {
    use crate::settings::ui::stand::Stand;
    let mut s = Stand::new(Box::new(Network::made_up()));
    let ap = Ap { path: "/ap/4".into(), strength: 40, secure: true, enterprise: false, mgmt: KeyMgmt::Psk };
    let key = ap_key("Cafe");
    s.page::<Network, _>(|n, k| {
        n.asking = Some(Asking::Password("Cafe".into()));
        k.say(&ap_key("Cafe"), "Incorrect password.", false, false);
        n.close_entry(k);
    });
    assert_eq!(s.red(&key), None, "closed");
    s.page::<Network, _>(|n, k| {
        k.say(&ap_key("Cafe"), "Incorrect password.", false, false);
        n.connect(k, "Cafe", &ap);
    });
    assert_eq!(s.red(&key), None, "opened again");
    s.page::<Network, _>(|n, k| {
        k.say(&ap_key("Cafe"), "Incorrect password.", false, false);
        n.connect(k, "A new one", &ap);
        assert!(n.asking == Some(Asking::Password("A new one".into())), "the other box did not open");
    });
    assert_eq!(s.red(&key), None, "another network's box opened");
}
