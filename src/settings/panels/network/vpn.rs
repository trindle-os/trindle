//! Network.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::Network;
use crate::common::run::{captured, on_thread};
use crate::settings::ui::{confirm, group, line, no_chooser, on, Kit, Msg};
use crate::common::file_ask::{self as chooser, Ask};
use crate::common::file_ask::Asking;
use crate::toolkit::t;
use crate::toolkit::widget::{banded_list, button, switch, Node};

const MAX_FILE: u64 = 64 * 1024;
const IMPORT: &str = "network:vpn-import";
const WIRE: &str = "wireguard";

mod import;
use import::{forget, Said};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Kind {
    WireGuard,
    OpenVpn,
    L2tp,
    OpenConnect,
    Pptp,
    StrongSwan,
    Sstp,
    Other,
}

impl Kind {
    pub(super) fn of_service(service: &str) -> Kind {
        match service.trim().rsplit('.').next().unwrap_or("") {
            "openvpn" => Kind::OpenVpn,
            "l2tp" => Kind::L2tp,
            "openconnect" => Kind::OpenConnect,
            "pptp" => Kind::Pptp,
            "strongswan" => Kind::StrongSwan,
            "sstp" => Kind::Sstp,
            _ => Kind::Other,
        }
    }

    fn words(self) -> &'static str {
        match self {
            Kind::WireGuard => t!("settings-network-vpn-wireguard"),
            Kind::OpenVpn => t!("settings-network-vpn-openvpn"),
            Kind::L2tp => t!("settings-network-vpn-l2tp"),
            Kind::OpenConnect => t!("settings-network-vpn-openconnect"),
            Kind::Pptp => t!("settings-network-vpn-pptp"),
            Kind::StrongSwan => t!("settings-network-vpn-strongswan"),
            Kind::Sstp => t!("settings-network-vpn-sstp"),
            Kind::Other => t!("settings-network-vpn"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub(super) enum Refused {
    Name,
    NotPlain,
    TooBig,
    Unreadable,
    NotText,
    Failed,
    NoOpenVpn,
    Outside,
    Unsupported,
}

impl Refused {
    fn words(&self) -> &'static str {
        match self {
            Refused::Name => t!("settings-network-vpn-bad-name"),
            Refused::NotPlain => t!("settings-network-vpn-not-plain"),
            Refused::TooBig => t!("settings-network-vpn-too-big"),
            Refused::Unreadable => t!("settings-network-vpn-unreadable"),
            Refused::NotText => t!("settings-network-vpn-not-text"),
            Refused::Failed => t!("settings-network-vpn-import-failed"),
            Refused::NoOpenVpn => t!("settings-network-vpn-no-openvpn"),
            Refused::Outside => t!("settings-network-vpn-outside"),
            Refused::Unsupported => t!("settings-network-vpn-unsupported"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Entry {
    name: String,
    uuid: String,
    kind: Kind,
    active: bool,
}

#[derive(Default)]
pub(super) struct Vpn {
    entries: Vec<Entry>,
    asking: Option<Asking>,
    wait: u64,
}

pub(super) fn kind_of(name: &OsStr) -> Option<Kind> {
    let ext = Path::new(name).extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "conf" => Some(Kind::WireGuard),
        "ovpn" => Some(Kind::OpenVpn),
        _ => None,
    }
}

pub(super) fn terse_fields(line: &str) -> Vec<String> {
    let (mut fields, mut field, mut chars) = (Vec::new(), String::new(), line.chars());
    while let Some(c) = chars.next() {
        match c {
            '\\' => field.extend(chars.next()),
            ':' => fields.push(std::mem::take(&mut field)),
            c => field.push(c),
        }
    }
    fields.push(field);
    fields
}

pub(super) fn valid_uuid(s: &str) -> bool {
    s.len() == 36 && s.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

pub(super) fn plugin_uuids(all: &str) -> Vec<String> {
    all.lines().filter_map(|l| match terse_fields(l).as_slice() {
        [_, uuid, kind] if kind == "vpn" && valid_uuid(uuid) => Some(uuid.clone()),
        _ => None,
    }).collect()
}

pub(super) fn parse_entries(all: &str, active: &str, services: &str) -> Vec<Entry> {
    let on: Vec<String> = active.lines().map(|l| terse_fields(l).remove(0)).collect();
    all.lines().filter_map(|l| {
        let f = terse_fields(l);
        let [name, uuid, kind] = f.as_slice() else { return None };
        let kind = match kind.as_str() {
            WIRE => Kind::WireGuard,
            "vpn" => services.lines().find_map(|l| l.strip_prefix(uuid.as_str())?.strip_prefix(':')).map_or(Kind::Other, Kind::of_service),
            _ => return None,
        };
        valid_uuid(uuid).then(|| Entry { name: name.clone(), uuid: uuid.clone(), kind, active: on.contains(uuid) })
    }).collect()
}

pub(super) fn switch_argv(uuid: &str, up: bool) -> Vec<String> {
    let verb = if up { "up" } else { "down" };
    ["nmcli", "-w", "30", "connection", verb, "uuid", uuid].iter().map(|s| s.to_string()).collect()
}

pub(super) fn delete_argv(uuid: &str) -> Vec<String> {
    ["nmcli", "connection", "delete", "uuid", uuid].iter().map(|s| s.to_string()).collect()
}

pub(super) fn switch_words(err: &str, up: bool) -> &'static str {
    match (up, err.to_lowercase().contains("secrets")) {
        (true, true) => t!("settings-network-vpn-needs-signin"),
        (true, false) => t!("settings-network-vpn-connect-failed"),
        (false, _) => t!("settings-network-disconnect-failed"),
    }
}

fn nmcli(argv: &[String]) -> Said {
    captured(argv, None)
}

fn key(e: &Entry) -> String {
    format!("network:vpn:{}", e.uuid)
}

impl Vpn {
    pub(super) fn list(&mut self, kit: &mut Kit) {
        let back = kit.then::<Network, (String, String, String)>(|me, _, (all, active, services)| me.vpn.entries = parse_entries(&all, &active, &services));
        on_thread(|| {
            let ask = |args: &[&str]| {
                let argv: Vec<String> = ["nmcli", "-t"].iter().chain(args).map(|s| s.to_string()).collect();
                let (ok, out, _) = captured(&argv, None);
                if ok { out } else { String::new() }
            };
            let all = ask(&["-f", "NAME,UUID,TYPE", "connection", "show"]);
            let services: Vec<String> = plugin_uuids(&all).iter()
                .map(|u| format!("{u}:{}\n", ask(&["-g", "vpn.service-type", "connection", "show", "uuid", u]).trim()))
                .collect();
            let services = services.concat();
            (all, ask(&["-f", "UUID", "connection", "show", "--active"]), services)
        }, back);
    }

    pub(super) fn soon(&mut self, kit: &mut Kit) {
        self.wait += 1;
        let n = self.wait;
        kit.after::<Network>(std::time::Duration::from_millis(900), move |me, k| {
            if me.vpn.wait == n {
                me.vpn.list(k);
            }
        });
    }

    pub(super) fn hide(&mut self) {
        self.asking = None;
    }

    fn pick(&mut self, kit: &mut Kit) {
        if kit.session_for(IMPORT).is_none() {
            return;
        }
        let filter = vec!["*.conf", "*.ovpn", "*.CONF", "*.OVPN"].into_iter().map(String::from).collect();
        let ask = Ask { title: t!("settings-network-vpn-chooser-title").into(), folder: None, name: None,
                        filters: vec![(t!("settings-network-vpn-filter").into(), filter)] };
        let back = kit.then::<Network, Option<PathBuf>>(|me, k, path| {
            me.vpn.asking = None;
            match path {
                Some(path) => me.vpn.import(k, path),
                None => k.unanswered(IMPORT),
            }
        });
        self.asking = chooser::open(&kit.events, ask, back);
        kit.started(IMPORT, self.asking.is_some(), no_chooser());
    }

    fn import(&mut self, kit: &mut Kit, path: PathBuf) {
        kit.say(IMPORT, t!("settings-network-vpn-importing"), true, true);
        let back = kit.then::<Network, Result<(), Refused>>(|me, k, done| {
            match done {
                Ok(()) => k.hush(IMPORT),
                Err(e) => k.say(IMPORT, e.words(), false, false),
            }
            me.vpn.list(k);
        });
        import::import(path, nmcli, back);
    }

    fn flip(&mut self, kit: &mut Kit, e: &Entry, up: bool) {
        let k = key(e);
        if up {
            kit.say(&k, t!("settings-network-connecting"), true, true);
        }
        let back = kit.then::<Network, Said>(move |me, kit, (ok, _, err)| {
            if ok { kit.hush(&k) } else { kit.say(&k, switch_words(&err, up), false, false) }
            me.vpn.list(kit);
        });
        let argv = switch_argv(&e.uuid, up);
        on_thread(move || nmcli(&argv), back);
    }

    fn remove(&mut self, kit: &mut Kit, e: &Entry) {
        let k = key(e);
        let back = kit.then::<Network, (bool, String)>(move |me, kit, (ok, data)| {
            if ok {
                kit.hush(&k);
                forget(data, || ());
            } else {
                kit.say(&k, t!("settings-network-vpn-remove-failed"), false, false);
            }
            me.vpn.list(kit);
        });
        let (argv, uuid) = (delete_argv(&e.uuid), e.uuid.clone());
        on_thread(move || {
            let (_, data, _) = nmcli(&["nmcli", "-g", "vpn.data", "connection", "show", "uuid", &uuid].map(String::from));
            (nmcli(&argv).0, data)
        }, back);
    }

    fn row(&self, kit: &Kit, e: &Entry) -> Node<Msg> {
        let kind = e.kind.words();
        let state = if e.active { t!("settings-network-state-connected") } else { t!("settings-network-state-disconnected") };
        let (on_it, gone, k) = (e.clone(), e.clone(), key(e));
        line(&e.name).icon("network-vpn-symbolic").sub(crate::common::words_list::names(&[kind, state])).key(k.clone())
            .control(switch(e.active, &e.name, move |v| {
                let e = on_it.clone();
                on::<Network>(move |me, k| me.vpn.flip(k, &e, v))
            }))
            .control(confirm::<Network>(&k, crate::common::icons::REMOVE_ICON, t!("settings-network-vpn-remove"), move |me, k| me.vpn.remove(k, &gone)))
            .node(kit)
    }

    pub(super) fn card(&self, kit: &Kit) -> Node<Msg> {
        let import = line(t!("settings-network-vpn-import")).icon("network-vpn-symbolic").key(IMPORT)
            .control(button(crate::common::icons::ADD_ICON, t!("settings-network-vpn-import")).on_press(on::<Network>(|me, k| me.vpn.pick(k))))
            .node(kit);
        let listed: Vec<Node<Msg>> = self.entries.iter().map(|e| self.row(kit, e)).collect();
        let mut rows = vec![import];
        if listed.is_empty() {
            rows.push(line(t!("settings-network-vpn-none")).node(kit));
        } else {
            rows.extend(banded_list(listed));
        }
        group(t!("settings-network-vpn")).icon("network-vpn-symbolic").rows(rows).node(kit)
    }

    #[cfg(test)]
    pub(super) fn made_up(entries: Vec<Entry>) -> Vpn {
        Vpn { entries, ..Vpn::default() }
    }
}

#[cfg(test)]
mod tests;
