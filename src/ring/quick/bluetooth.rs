//! The Bluetooth panel.

use std::collections::HashSet;
use std::time::Duration;

use crate::common::run::capture;
use crate::ring::{ctx::Msg, plain};
use crate::toolkit::t;
use crate::toolkit::widget::{button, card, label, Node, row, space, switch};

use super::{banded, Body, Dev, line_of, m, Quick, ROW_GAP, Well};

const BLUEZ: &str = "org.bluez";

const DEVICE: &str = "org.bluez.Device1";
const ADAPTER: &str = "org.bluez.Adapter1";

const BT_EVERY: Duration = Duration::from_secs(3);

const CONNECT_WAIT: Duration = Duration::from_secs(30);

const BT_VERB_TIMEOUT: &str = "25";

pub(super) fn parse_bt(out: &str) -> (bool, Vec<Dev>, Vec<(String, String)>) {
    let on = out.lines().next() == Some("on");
    let (mut all, mut paired, mut connected) = (Vec::new(), HashSet::new(), HashSet::new());
    let mut section = "";
    for l in out.lines() {
        if let Some(s) = l.strip_prefix('#') {
            section = match s { "all" => "all", "paired" => "paired", "connected" => "connected", _ => "" };
            continue;
        }
        let mut parts = l.splitn(3, ' ');
        let (Some("Device"), Some(mac)) = (parts.next(), parts.next()) else { continue };
        let name = parts.next().unwrap_or("").trim().to_string();
        match section {
            "all" => all.push((mac.to_string(), name)),
            "paired" => { paired.insert(mac.to_string()); }
            "connected" => { connected.insert(mac.to_string()); }
            _ => {}
        }
    }
    let mut devices: Vec<Dev> = all.iter()
        .filter(|(mac, name)| !name.is_empty() && name.replace('-', ":") != *mac)
        .map(|(mac, name)| Dev { mac: mac.clone(), name: name.clone(), paired: paired.contains(mac), connected: connected.contains(mac) })
        .collect();
    devices.sort_by_cached_key(|d| (!d.connected, !d.paired, crate::ring::view::arrange::sort_key(&d.name)));
    (on, devices, all)
}

fn adapter_path() -> String {
    let adapter = std::fs::read_dir("/sys/class/bluetooth").ok()
        .and_then(|d| d.flatten().map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.starts_with("hci") && !n.contains(':')).min())
        .unwrap_or_else(|| "hci0".into());
    format!("/org/bluez/{adapter}")
}

fn device_path(mac: &str) -> String {
    format!("{}/dev_{}", adapter_path(), mac.replace(':', "_"))
}

impl Quick {
    pub(super) fn bluetooth(&mut self) {
        self.body = Body::Bt(None, vec![]);
        self.bt_draw();
        self.repeat(BT_EVERY, |q| q.bt_draw());
    }

    pub(super) fn bt_view(&self, on: Option<bool>, devices: &[Dev]) -> Vec<Node<Msg>> {
        let top = card(row(vec![
            label(t!("ring-quick-bt-switch")),
            space(),
            switch(on == Some(true), t!("ring-quick-bt-switch"), |on| m(move |q| q.bt_power(on))).hushed(),
        ]).gap(ROW_GAP)).snug().flat();
        let rows = || -> Vec<Node<Msg>> { match on {
            None => vec![],
            Some(false) => vec![label(t!("ring-quick-bt-off"))],
            Some(true) if devices.is_empty() => vec![label(t!("ring-quick-bt-searching"))],
            Some(true) => devices.iter().map(|d| {
                let mut line = vec![line_of(d.name.clone(), false, 400)];
                let (icon_name, tip, verb) = if d.connected {
                    ("network-offline-symbolic", t!("ring-quick-bt-disconnect"), "disconnect")
                } else if d.paired {
                    ("network-transmit-receive-symbolic", t!("ring-quick-bt-connect"), "connect")
                } else {
                    (crate::common::icons::ADD_ICON, t!("ring-quick-bt-pair"), "pair")
                };
                let mac = d.mac.clone();
                line.push(button(icon_name, tip).on(d.connected).off(self.busy.contains(&d.mac))
                    .on_press(m(move |q| q.bt_do(&mac, verb))).well());
                row(line).gap(ROW_GAP)
            }).collect(),
        } };
        vec![top, self.scrolling(&|| banded(rows()))]
    }

    fn bt_draw(&mut self) {
        let b = self.back();
        capture(&plain(&["sh", "-c", "bluetoothctl show | grep -q 'Powered: yes' && echo on; echo '#all'; bluetoothctl devices; \
                               echo '#paired'; bluetoothctl devices Paired; echo '#connected'; bluetoothctl devices Connected"]),
                None, move |_, out, _| b.then(move |q| q.bt_drawn(&out)));
    }

    fn bt_drawn(&mut self, out: &str) {
        let (on, mut devices, names) = parse_bt(out);
        self.order.keep(&mut devices, |d| d.mac.clone());
        self.bt_names.extend(names);
        if on {
            self.start_scan();
        }
        self.body = Body::Bt(Some(on), devices);
    }

    fn bt_power(&mut self, on: bool) {
        if let Body::Bt(state, _) = &mut self.body {
            *state = Some(on);
        }
        let b = self.back();
        capture(&crate::common::run::bluetooth_power(on).each_ref().map(String::as_str), None, move |_, _, _| b.then(|q| q.bt_draw()));
    }

    fn start_scan(&mut self) {
        if !self.scan {
            self.scan = self.discovery("StartDiscovery");
        }
    }

    pub(super) fn stop_scan(&mut self) {
        if self.scan {
            self.scan = !self.discovery("StopDiscovery");
        }
    }

    fn discovery(&self, method: &'static str) -> bool {
        let Some(bus) = self.ctx().system.clone() else { return false };
        bus.call(BLUEZ, &adapter_path(), ADAPTER).method(method, &(), false, None, &self.ctx().lp, |_| {});
        true
    }

    fn bt_name(&self, mac: &str) -> String {
        self.bt_names.get(mac).filter(|n| !n.is_empty()).cloned().unwrap_or_else(|| t!("ring-quick-bt-device").into())
    }

    fn bt_do(&mut self, mac: &str, verb: &'static str) {
        let name = self.bt_name(mac);
        self.busy.insert(mac.to_string());
        if verb == "pair" {
            self.say(&t!("ring-quick-bt-pairing", name = name));
            self.pair(mac.to_string());
            return;
        }
        self.say(&if verb == "connect" { t!("ring-quick-bt-connecting", name = name) } else { t!("ring-quick-bt-disconnecting", name = name) });
        let (b, mine) = (self.back(), mac.to_string());
        capture(&plain(&["bluetoothctl", "--timeout", BT_VERB_TIMEOUT, verb, mac]), None, move |ok, out, _| b.then(move |q| {
            let mac = mine;
            q.busy.remove(&mac);
            let failed = !ok || out.contains("Failed") || out.contains("not available");
            q.say(if failed { t!("ring-quick-bt-failed") } else { "" });
        }));
    }

    fn pair(&mut self, mac: String) {
        let b = self.back();
        let at = mac.clone();
        let info = plain(&["bluetoothctl", "info", &at]);
        capture(&info, None, move |_, out, _| {
            let thing = pair_thing_of(&mac, &out);
            crate::common::password_ask::ask_then(crate::common::password_ask::Guard::Pair, &thing, move |asked| b.then(move |q| match asked {
                Ok(_) => q.connect_paired(mac),
                Err(why) => {
                    q.busy.remove(&mac);
                    q.say(&if why.contains("org.bluez.Error.") { paired_words(&why).to_string() } else { why });
                }
            }));
        });
    }

    fn connect_paired(&mut self, mac: String) {
        self.busy.remove(&mac);
        let Some(bus) = self.ctx().system.clone() else { return };
        let b = self.back();
        bus.call(BLUEZ, &device_path(&mac), DEVICE).method("Connect", &(), false, Some(CONNECT_WAIT), &self.ctx().lp, move |r| {
            let ok = r.is_ok();
            b.then(move |q| q.say(if ok { "" } else { t!("ring-quick-bt-paired-not-connected") }));
        });
    }
}

fn pair_thing_of(mac: &str, info: &str) -> String {
    let field = |key: &str| info.lines().find_map(|l| l.trim().strip_prefix(key)).map(str::trim).unwrap_or("");
    let class = u32::from_str_radix(field("Class:").trim_start_matches("0x"), 16).unwrap_or(0);
    crate::common::password_ask::pair_thing(mac, crate::common::password_ask::kind_of(field("Icon:"), class), field("Name:"))
}

fn paired_words(e: &str) -> &'static str {
    if e.contains("AuthenticationFailed") || e.contains("Rejected") || e.contains("Canceled") { t!("ring-quick-bt-codes") } else { t!("ring-quick-bt-not-paired") }
}
