//! Tests for the VPN card.

use super::*;

const UUID: &str = "11111111-2222-3333-4444-555555555555";

#[test]
fn only_conf_and_ovpn_files_are_taken() {
    assert_eq!(kind_of(OsStr::new("home.conf")), Some(Kind::WireGuard));
    assert_eq!(kind_of(OsStr::new("Work.OVPN")), Some(Kind::OpenVpn));
    assert_eq!(kind_of(OsStr::new("notes.txt")), None);
    assert_eq!(kind_of(OsStr::new("conf")), None);
}

#[test]
fn each_vpn_is_named_by_its_plugin_not_called_openvpn() {
    use crate::settings::ui::Do;
    let events = crate::toolkit::event::Loop::new();
    let asks = events.post(|_: Do| {});
    let _kit = Kit::new(events.clone(), asks, None, None);
    let other = "44444444-2222-3333-4444-555555555555";
    let all = format!("Work:{UUID}:vpn\nOffice:{other}:vpn\nOdd:55555555-2222-3333-4444-555555555555:vpn\n");
    assert_eq!(plugin_uuids(&all).len(), 3);
    let services = format!("{UUID}:org.freedesktop.NetworkManager.l2tp\n{other}:org.freedesktop.NetworkManager.openconnect\n");
    let got = parse_entries(&all, "", &services);
    let named: Vec<&str> = got.iter().map(|e| e.kind.words()).collect();
    assert_eq!(named, ["L2TP", "OpenConnect", "VPN"]);
    assert_eq!(Kind::of_service("org.freedesktop.NetworkManager.openvpn"), Kind::OpenVpn);
    for (s, k) in [("pptp", Kind::Pptp), ("strongswan", Kind::StrongSwan), ("sstp", Kind::Sstp), ("vpnc", Kind::Other), ("", Kind::Other)] {
        assert_eq!(Kind::of_service(&format!("org.freedesktop.NetworkManager.{s}")), k, "{s}");
    }
}

#[test]
fn the_list_holds_the_vpns_and_which_are_on() {
    assert_eq!(terse_fields(r"a\:b:c\\d:e"), ["a:b", r"c\d", "e"]);
    let all = format!("Home:{UUID}:wireguard\nWork\\: one:22222222-2222-3333-4444-555555555555:vpn\nWired:33333333-2222-3333-4444-555555555555:802-3-ethernet\nBad:not-a-uuid:vpn\n");
    let services = "22222222-2222-3333-4444-555555555555:org.freedesktop.NetworkManager.openvpn\n";
    let got = parse_entries(&all, &format!("{UUID}\n33333333-2222-3333-4444-555555555555\n"), services);
    assert_eq!(got.len(), 2);
    assert_eq!((got[0].name.as_str(), got[0].kind, got[0].active), ("Home", Kind::WireGuard, true));
    assert_eq!((got[1].name.as_str(), got[1].kind, got[1].active), ("Work: one", Kind::OpenVpn, false));
}

#[test]
fn switching_and_removing_go_by_uuid_in_an_argv() {
    assert_eq!(switch_argv(UUID, true), ["nmcli", "-w", "30", "connection", "up", "uuid", UUID]);
    assert_eq!(switch_argv(UUID, false)[4], "down");
    assert_eq!(delete_argv(UUID), ["nmcli", "connection", "delete", "uuid", UUID]);
    assert_eq!(switch_words("Error: Secrets were required, but not provided", true), t!("settings-network-vpn-needs-signin"));
    assert_eq!(switch_words("timeout", true), t!("settings-network-vpn-connect-failed"));
}

#[test]
fn the_card_lists_each_vpn_with_its_state_and_a_way_to_import() {
    use crate::settings::ui::Do;
    let events = crate::toolkit::event::Loop::new();
    let asks = events.post(|_: Do| {});
    let kit = Kit::new(events.clone(), asks, None, None);
    let none = Vpn::made_up(Vec::new()).card(&kit).said();
    assert!(none.contains(&"VPN".to_string()) && none.contains(&"Import file".to_string()) && none.contains(&"No VPNs yet".to_string()));
    let one = Vpn::made_up(parse_entries(&format!("Home:{UUID}:wireguard\n"), &format!("{UUID}\n"), "")).card(&kit).said();
    assert!(one.contains(&"Home".to_string()));
    assert!(one.contains(&"WireGuard, Connected".to_string()), "{one:?}");
    assert!(!one.contains(&"No VPNs yet".to_string()));
}
