//! The speakers and microphones PipeWire knows about, and which of them is in use, read from pw-dump and changed with wpctl.

use serde_json::Value;

use super::run::capture;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    Bluetooth,
    Hdmi,
    Usb,
    Headphones,
    Speakers,
    #[default]
    Other,
}

impl Kind {
    pub fn icon(self) -> &'static str {
        match self {
            Kind::Bluetooth => "bluetooth-active-symbolic",
            Kind::Hdmi => "video-display-symbolic",
            Kind::Headphones => "audio-headphones-symbolic",
            Kind::Usb | Kind::Speakers | Kind::Other => "audio-speakers-symbolic",
        }
    }
}

fn kind_of(props: &Value, name: &str) -> Kind {
    let has = |k: &str, v: &str| props[k].as_str().is_some_and(|s| s.eq_ignore_ascii_case(v));
    let in_name = |w: &str| name.to_lowercase().contains(w) || props["device.profile.name"].as_str().is_some_and(|p| p.to_lowercase().contains(w));
    if has("device.api", "bluez5") || has("device.bus", "bluetooth") || name.starts_with("bluez_") {
        Kind::Bluetooth
    } else if in_name("hdmi") || in_name("displayport") {
        Kind::Hdmi
    } else if has("device.form-factor", "headphone") || has("device.form-factor", "headset") || has("device.form-factor", "hands-free") {
        Kind::Headphones
    } else if has("device.bus", "usb") {
        Kind::Usb
    } else if has("device.form-factor", "speaker") || has("device.form-factor", "internal") || has("device.bus", "pci") {
        Kind::Speakers
    } else {
        Kind::Other
    }
}

pub struct Node {
    pub id: i64,
    pub kind: Kind,
    pub name: String,
    pub label: String,
    pub device: Option<i64>,
    pub card: Option<i64>,
    pub profile: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub device: i64,
    pub profile: i64,
    pub kind: Kind,
    pub label: String,
    pub card: Option<i64>,
    pub gives: Option<String>,
}

#[derive(Default)]
pub struct Devices {
    pub outputs: Vec<Node>,
    pub inputs: Vec<Node>,
    pub output: Option<String>,
    pub input: Option<String>,
    pub bluetooth_silent: Vec<String>,
    pub offers: Vec<Offer>,
}

impl Devices {
    pub fn current_output(&self) -> Option<&Node> {
        current(&self.outputs, self.output.as_ref())
    }

    pub fn speakers(&self) -> Option<&Node> {
        let by = |k: Kind| self.outputs.iter().find(|n| n.kind == k);
        by(Kind::Speakers).or_else(|| by(Kind::Headphones)).or_else(|| by(Kind::Usb))
            .or_else(|| self.outputs.iter().find(|n| n.kind != Kind::Bluetooth && n.kind != Kind::Hdmi))
            .or_else(|| by(Kind::Hdmi))
    }

    pub fn current_input(&self) -> Option<&Node> {
        current(&self.inputs, self.input.as_ref())
    }

    pub fn switch_to(&self, hdmi: bool) -> Option<Choice> {
        let sink = if hdmi {
            self.outputs.iter().find(|n| n.kind == Kind::Hdmi)
        } else {
            self.speakers().filter(|n| n.kind != Kind::Hdmi)
        };
        sink.map(|n| Choice::Sink(n.id))
            .or_else(|| self.offers.iter().find(|o| (o.kind == Kind::Hdmi) == hdmi && o.kind != Kind::Bluetooth).map(|o| Choice::Card(o.clone())))
    }

    pub fn has_hdmi(&self) -> bool {
        self.outputs.iter().any(|n| n.kind == Kind::Hdmi) || self.offers.iter().any(|o| o.kind == Kind::Hdmi)
    }

    pub fn made(&self, offer: &Offer) -> Option<&Node> {
        self.outputs.iter().find(|n| n.device == Some(offer.device) && n.kind == offer.kind
            && offer.gives.as_ref().is_none_or(|g| n.profile.as_ref() == Some(g)))
    }

    pub fn name_screens(&mut self, screen: impl Fn(i64) -> Option<String>) {
        let mut named: Vec<(i64, Option<String>)> = Vec::new();
        let mut name = |card: Option<i64>| -> Option<String> {
            let card = card?;
            if let Some((_, n)) = named.iter().find(|(c, _)| *c == card) {
                return n.clone();
            }
            let n = screen(card);
            named.push((card, n.clone()));
            n
        };
        for n in self.outputs.iter_mut().filter(|n| n.kind == Kind::Hdmi) {
            if let Some(found) = name(n.card) {
                n.label = found;
            }
        }
        for o in self.offers.iter_mut().filter(|o| o.kind == Kind::Hdmi) {
            if let Some(found) = name(o.card) {
                o.label = found;
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Choice {
    Sink(i64),
    Card(Offer),
}

fn current<'a>(nodes: &'a [Node], name: Option<&String>) -> Option<&'a Node> {
    nodes.iter().find(|n| Some(&n.name) == name).or(nodes.first())
}

pub fn parse_nodes(dump: &[Value]) -> Devices {
    let mut found = Devices::default();
    let mut bluetooth: Vec<(i64, String)> = Vec::new();
    let mut sink_devices: Vec<i64> = Vec::new();
    let mut cards: Vec<&Value> = Vec::new();
    for obj in dump {
        let kind = obj["type"].as_str().unwrap_or("");
        if kind == "PipeWire:Interface:Metadata" {
            if obj["props"]["metadata.name"].as_str() != Some("default") {
                continue;
            }
            for entry in obj["metadata"].as_array().into_iter().flatten() {
                let name = entry["value"]["name"].as_str().map(str::to_string);
                match entry["key"].as_str() {
                    Some("default.audio.sink") if entry["value"].is_object() => found.output = name,
                    Some("default.audio.source") if entry["value"].is_object() => found.input = name,
                    _ => {}
                }
            }
            continue;
        }
        if kind == "PipeWire:Interface:Device" {
            let p = &obj["info"]["props"];
            if p["device.api"].as_str() == Some("bluez5") {
                let name = ["device.description", "device.alias", "device.nick", "device.name"].iter()
                    .find_map(|k| p[*k].as_str().filter(|s| !s.is_empty())).unwrap_or_default();
                bluetooth.push((obj["id"].as_i64().unwrap_or(0), name.to_string()));
            } else if p["media.class"].as_str() == Some("Audio/Device") {
                cards.push(obj);
            }
            continue;
        }
        if kind != "PipeWire:Interface:Node" {
            continue;
        }
        let props = &obj["info"]["props"];
        let text = |k: &str| props[k].as_str().filter(|s| !s.is_empty()).map(str::to_string);
        let name = text("node.name").unwrap_or_default();
        let node = Node {
            id: obj["id"].as_i64().unwrap_or(0),
            kind: kind_of(props, &name),
            label: text("node.description").or_else(|| text("node.nick")).unwrap_or(name.clone()),
            name,
            device: props["device.id"].as_i64(),
            card: props["alsa.card"].as_i64().or_else(|| props["api.alsa.card"].as_i64()),
            profile: text("device.profile.name"),
        };
        match props["media.class"].as_str() {
            Some("Audio/Sink") => {
                sink_devices.extend(props["device.id"].as_i64());
                found.outputs.push(node)
            }
            Some("Audio/Source") => found.inputs.push(node),
            _ => {}
        }
    }
    found.bluetooth_silent = bluetooth.into_iter().filter(|(id, _)| !sink_devices.contains(id)).map(|b| b.1).collect();
    for card in cards.into_iter().take(MOST_CARDS) {
        offers_of(card, &mut found);
    }
    found
}

const MOST_CARDS: usize = 32;
const MOST_ON_A_CARD: usize = 64;

fn offers_of(card: &Value, found: &mut Devices) {
    let Some(id) = card["id"].as_i64() else { return };
    let info = &card["info"];
    let params = &info["params"];
    let entries = |k: &str| params[k].as_array().map(|a| a.iter().take(MOST_ON_A_CARD).collect::<Vec<_>>()).unwrap_or_default();
    let free = |v: &Value| v["available"].as_str() != Some("no");
    let now: Vec<i64> = entries("Profile").iter().filter_map(|p| p["index"].as_i64()).collect();
    let profiles = entries("EnumProfile");
    let number = info["props"]["api.alsa.card"].as_i64().or_else(|| info["props"]["alsa.card"].as_i64());
    let device = info["props"]["device.description"].as_str().filter(|s| !s.is_empty()).unwrap_or_default();
    for route in entries("EnumRoute") {
        if route["direction"].as_str() != Some("Output") || !free(route) {
            continue;
        }
        let name = route["name"].as_str().unwrap_or_default();
        let kind = kind_of(&Value::Null, name);
        let wanted: Vec<i64> = route["profiles"].as_array().into_iter().flatten().filter_map(Value::as_i64).collect();
        if wanted.iter().any(|w| now.contains(w)) {
            continue;
        }
        let best = profiles.iter()
            .filter(|p| p["index"].as_i64().is_some_and(|i| wanted.contains(&i)) && free(p))
            .max_by_key(|p| p["priority"].as_i64().unwrap_or(0));
        let Some(profile) = best.and_then(|p| p["index"].as_i64()) else { continue };
        if found.offers.iter().any(|o| o.device == id && o.profile == profile) {
            continue;
        }
        let gives = best.and_then(|p| p["name"].as_str()).and_then(|n| n.split('+').find_map(|part| part.strip_prefix("output:"))).map(str::to_string);
        let what = route["description"].as_str().filter(|s| !s.is_empty()).unwrap_or(name);
        let label = if device.is_empty() { what.to_string() } else { format!("{device} {what}") };
        found.offers.push(Offer { device: id, profile, kind, label, card: number, gives });
    }
}

pub fn screen_name(card: i64) -> Option<String> {
    use std::io::Read;
    if !(0..1000).contains(&card) {
        return None;
    }
    let folder = std::path::Path::new("/proc/asound").join(format!("card{card}"));
    let mut names = Vec::new();
    for entry in std::fs::read_dir(folder).ok()?.flatten().take(MOST_ON_A_CARD) {
        if !entry.file_name().to_string_lossy().starts_with("eld#") {
            continue;
        }
        let mut text = String::new();
        let Ok(file) = std::fs::File::open(entry.path()) else { continue };
        if file.take(MOST_IN_NOTES).read_to_string(&mut text).is_err() {
            continue;
        }
        if let Some(name) = plugged_name(&text) {
            names.push(name);
        }
    }
    (names.len() == 1).then(|| names.remove(0))
}

const MOST_IN_NOTES: u64 = 8192;
const MOST_IN_SCREEN_NAME: usize = 40;

fn plugged_name(notes: &str) -> Option<String> {
    let field = |k: &str| notes.lines().find_map(|l| l.strip_prefix(k).filter(|r| r.starts_with(['\t', ' '])).map(str::trim));
    if field("monitor_present") != Some("1") || field("eld_valid") != Some("1") {
        return None;
    }
    let name: String = field("monitor_name")?.chars().filter(|c| !c.is_control()).take(MOST_IN_SCREEN_NAME).collect();
    let name = name.trim().to_string();
    (!name.is_empty()).then_some(name)
}

pub fn parse_dump(text: &str) -> Option<Vec<Value>> {
    serde_json::from_str::<Value>(text).ok().and_then(|v| v.as_array().cloned())
}

pub fn list(done: impl FnOnce(Result<Devices, String>) + 'static) {
    capture(&["pw-dump"], None, move |ok, out, err| {
        match parse_dump(&out).filter(|_| ok) {
            Some(dump) => {
                let mut found = parse_nodes(&dump);
                found.name_screens(screen_name);
                done(Ok(found))
            }
            None => done(Err(if err.trim().is_empty() { crate::toolkit::t!("common-audio-no-answer").to_string() } else { err.trim().to_string() })),
        }
    });
}

pub fn set_default(id: i64, done: impl FnOnce(Option<String>) + 'static) {
    capture(&["wpctl", "set-default", &id.to_string()], None, move |ok, _, err| {
        let err = err.trim();
        done((!ok).then(|| if err.is_empty() { "Refused".to_string() } else { err.to_string() }));
    });
}

pub fn set_profile(device: i64, profile: i64, done: impl FnOnce(Option<String>) + 'static) {
    capture(&["wpctl", "set-profile", &device.to_string(), &profile.to_string()], None, move |ok, _, err| {
        let err = err.trim();
        done((!ok).then(|| if err.is_empty() { "Refused".to_string() } else { err.to_string() }));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const DUMP: &str = r#"[
      { "id": 30, "type": "PipeWire:Interface:Metadata",
        "props": { "metadata.name": "default" },
        "metadata": [
          { "subject": 0, "key": "default.audio.sink", "type": "Spa:String:JSON", "value": { "name": "alsa_output.usb-headset" } },
          { "subject": 0, "key": "default.audio.source", "type": "Spa:String:JSON", "value": { "name": "alsa_input.pci-analog" } },
          { "subject": 0, "key": "default.configured.audio.sink", "value": { "name": "ignored" } }
        ] },
      { "id": 31, "type": "PipeWire:Interface:Metadata",
        "props": { "metadata.name": "settings" },
        "metadata": [ { "key": "default.audio.sink", "value": { "name": "not-this-one" } } ] },
      { "id": 41, "type": "PipeWire:Interface:Node",
        "info": { "props": { "media.class": "Audio/Sink", "node.name": "alsa_output.pci-analog",
                             "node.description": "Built-in Audio Analog Stereo" } } },
      { "id": 42, "type": "PipeWire:Interface:Node",
        "info": { "props": { "media.class": "Audio/Sink", "node.name": "alsa_output.usb-headset",
                             "node.description": "", "node.nick": "USB Headset" } } },
      { "id": 43, "type": "PipeWire:Interface:Node",
        "info": { "props": { "media.class": "Audio/Source", "node.name": "alsa_input.pci-analog",
                             "node.description": "Built-in Audio Analog Stereo" } } },
      { "id": 44, "type": "PipeWire:Interface:Node",
        "info": { "props": { "media.class": "Audio/Source", "node.name": "bare.name" } } },
      { "id": 45, "type": "PipeWire:Interface:Node",
        "info": { "props": { "media.class": "Stream/Output/Audio", "node.name": "firefox" } } },
      { "id": 46, "type": "PipeWire:Interface:Client", "info": { "props": {} } }
    ]"#;

    #[test]
    fn sorts_speakers_from_microphones() {
        let d = parse_nodes(&parse_dump(DUMP).unwrap());
        let ids = |n: &[Node]| n.iter().map(|n| n.id).collect::<Vec<_>>();
        assert_eq!(ids(&d.outputs), vec![41, 42]);
        assert_eq!(ids(&d.inputs), vec![43, 44]);
    }

    #[test]
    fn names_each_as_people_would() {
        let d = parse_nodes(&parse_dump(DUMP).unwrap());
        assert_eq!(d.outputs[0].label, "Built-in Audio Analog Stereo");
        assert_eq!(d.outputs[1].label, "USB Headset");
        assert_eq!(d.inputs[1].label, "bare.name");
    }

    #[test]
    fn knows_which_is_in_use() {
        let d = parse_nodes(&parse_dump(DUMP).unwrap());
        assert_eq!(d.output.as_deref(), Some("alsa_output.usb-headset"));
        assert_eq!(d.input.as_deref(), Some("alsa_input.pci-analog"));
        assert_eq!(d.current_output().map(|n| n.id), Some(42));
        assert_eq!(d.current_input().map(|n| n.id), Some(43));
    }

    #[test]
    fn first_is_in_use_when_none_is_named() {
        let d = parse_nodes(&parse_dump(r#"[
          { "id": 7, "type": "PipeWire:Interface:Node",
            "info": { "props": { "media.class": "Audio/Sink", "node.name": "a" } } },
          { "id": 8, "type": "PipeWire:Interface:Node",
            "info": { "props": { "media.class": "Audio/Sink", "node.name": "b" } } }
        ]"#).unwrap());
        assert_eq!(d.output, None);
        assert_eq!(d.current_output().map(|n| n.id), Some(7));
        assert!(d.current_input().is_none());
    }

    const WITH_BT: &str = r#"[
      { "id": 30, "type": "PipeWire:Interface:Metadata", "props": { "metadata.name": "default" },
        "metadata": [ { "key": "default.audio.sink", "value": { "name": "bluez_output.AA.1" } } ] },
      { "id": 50, "type": "PipeWire:Interface:Device",
        "info": { "props": { "device.api": "bluez5", "device.description": "Sony headphones" } } },
      { "id": 51, "type": "PipeWire:Interface:Device",
        "info": { "props": { "device.api": "bluez5", "device.description": "Car kit" } } },
      { "id": 52, "type": "PipeWire:Interface:Device", "info": { "props": { "device.api": "alsa" } } },
      { "id": 41, "type": "PipeWire:Interface:Node",
        "info": { "props": { "media.class": "Audio/Sink", "node.name": "alsa_output.pci.hdmi-stereo",
                             "node.description": "HDMI", "device.profile.name": "hdmi-stereo", "device.bus": "pci" } } },
      { "id": 42, "type": "PipeWire:Interface:Node",
        "info": { "props": { "media.class": "Audio/Sink", "node.name": "alsa_output.pci.analog-stereo",
                             "node.description": "Built-in", "device.bus": "pci", "device.form-factor": "internal" } } },
      { "id": 43, "type": "PipeWire:Interface:Node",
        "info": { "props": { "media.class": "Audio/Sink", "node.name": "bluez_output.AA.1", "device.id": 50,
                             "node.description": "Sony headphones", "device.api": "bluez5" } } }
    ]"#;

    #[test]
    fn a_bluetooth_output_is_told_and_the_speakers_are_offered() {
        let d = parse_nodes(&parse_dump(WITH_BT).unwrap());
        let kinds = d.outputs.iter().map(|n| n.kind).collect::<Vec<_>>();
        assert_eq!(kinds, vec![Kind::Hdmi, Kind::Speakers, Kind::Bluetooth]);
        assert_eq!(d.current_output().map(|n| n.kind), Some(Kind::Bluetooth));
        assert_eq!(d.speakers().map(|n| n.id), Some(42), "the built-in speakers, not the screen");
    }

    #[test]
    fn a_connected_device_without_a_sink_is_found() {
        let d = parse_nodes(&parse_dump(WITH_BT).unwrap());
        assert_eq!(d.bluetooth_silent, vec!["Car kit".to_string()]);
    }

    #[test]
    fn no_bluetooth_means_nothing_to_say_about_it() {
        let d = parse_nodes(&parse_dump(DUMP).unwrap());
        assert!(d.bluetooth_silent.is_empty());
        assert!(d.outputs.iter().all(|n| n.kind != Kind::Bluetooth));
    }

    const TV_OFF: &str = r#"[
      { "id": 48, "type": "PipeWire:Interface:Device",
        "info": { "props": { "media.class": "Audio/Device", "device.description": "Radeon HD Audio", "api.alsa.card": 0 },
                  "params": {
                    "EnumProfile": [
                      { "index": 0, "name": "off", "available": "yes", "priority": 0 },
                      { "index": 1, "name": "output:hdmi-stereo", "available": "yes", "priority": 5900 },
                      { "index": 2, "name": "output:hdmi-stereo-extra1", "available": "no", "priority": 5700 },
                      { "index": 4, "name": "output:hdmi-surround", "available": "yes", "priority": 800 } ],
                    "Profile": [ { "index": 0, "name": "off" } ],
                    "EnumRoute": [
                      { "index": 0, "name": "hdmi-output-0", "description": "HDMI / DisplayPort", "direction": "Output", "available": "yes", "profiles": [1, 4] },
                      { "index": 1, "name": "hdmi-output-1", "description": "HDMI / DisplayPort 2", "direction": "Output", "available": "no", "profiles": [2] } ] } } },
      { "id": 49, "type": "PipeWire:Interface:Device",
        "info": { "props": { "media.class": "Audio/Device", "device.description": "Ryzen HD Audio", "api.alsa.card": 1 },
                  "params": {
                    "EnumProfile": [
                      { "index": 1, "name": "output:analog-stereo+input:analog-stereo", "available": "yes", "priority": 6565 },
                      { "index": 2, "name": "output:analog-stereo", "available": "yes", "priority": 6500 } ],
                    "Profile": [ { "index": 1 } ],
                    "EnumRoute": [
                      { "index": 2, "name": "analog-output-speaker", "description": "Speakers", "direction": "Output", "available": "unknown", "profiles": [2, 1] },
                      { "index": 3, "name": "analog-output-headphones", "description": "Headphones", "direction": "Output", "available": "no", "profiles": [2, 1] } ] } } },
      { "id": 56, "type": "PipeWire:Interface:Node",
        "info": { "props": { "media.class": "Audio/Sink", "node.name": "alsa_output.pci.analog-stereo", "device.id": 49, "alsa.card": 1,
                             "node.description": "Ryzen HD Audio Analog Stereo", "device.bus": "pci", "device.form-factor": "internal" } } }
    ]"#;

    #[test]
    fn a_tv_on_a_card_left_off_is_offered_with_its_best_use() {
        let d = parse_nodes(&parse_dump(TV_OFF).unwrap());
        assert_eq!(d.offers, vec![Offer { device: 48, profile: 1, kind: Kind::Hdmi, label: "Radeon HD Audio HDMI / DisplayPort".into(), card: Some(0), gives: Some("hdmi-stereo".into()) }],
                   "only the plugged-in socket, set to its best use; the speakers, given now, are not offered again");
        assert!(d.has_hdmi());
        assert_eq!(d.switch_to(true), Some(Choice::Card(d.offers[0].clone())));
        assert_eq!(d.switch_to(false), Some(Choice::Sink(56)), "back to the speakers there now");
    }

    #[test]
    fn hdmi_there_now_is_chosen_before_a_card_is_changed() {
        let mut dump = parse_dump(TV_OFF).unwrap();
        dump.push(serde_json::json!({ "id": 60, "type": "PipeWire:Interface:Node",
            "info": { "props": { "media.class": "Audio/Sink", "node.name": "alsa_output.pci.hdmi-stereo", "device.id": 70 } } }));
        let d = parse_nodes(&dump);
        assert_eq!(d.switch_to(true), Some(Choice::Sink(60)));
    }

    #[test]
    fn a_second_screen_on_the_same_card_is_offered_and_known_by_its_own_output() {
        let card = |now: i64, sink: &str| format!(r#"[
          {{ "id": 48, "type": "PipeWire:Interface:Device",
            "info": {{ "props": {{ "media.class": "Audio/Device", "device.description": "Radeon HD Audio" }},
                      "params": {{
                        "EnumProfile": [ {{ "index": 1, "name": "output:hdmi-stereo", "available": "yes", "priority": 5900 }},
                                         {{ "index": 2, "name": "output:hdmi-stereo-extra1", "available": "yes", "priority": 5700 }} ],
                        "Profile": [ {{ "index": {now} }} ],
                        "EnumRoute": [
                          {{ "name": "hdmi-output-0", "description": "HDMI / DisplayPort", "direction": "Output", "available": "yes", "profiles": [1] }},
                          {{ "name": "hdmi-output-1", "description": "HDMI / DisplayPort 2", "direction": "Output", "available": "yes", "profiles": [2] }} ] }} }} }},
          {{ "id": 9, "type": "PipeWire:Interface:Node",
            "info": {{ "props": {{ "media.class": "Audio/Sink", "node.name": "alsa_output.pci.{sink}", "device.id": 48, "device.profile.name": "{sink}" }} }} }}
        ]"#);
        let d = parse_nodes(&parse_dump(&card(1, "hdmi-stereo")).unwrap());
        assert_eq!(d.offers.iter().map(|o| (o.profile, o.gives.as_deref())).collect::<Vec<_>>(), vec![(2, Some("hdmi-stereo-extra1"))]);
        let tv = d.offers[0].clone();
        assert!(d.made(&tv).is_none(), "the monitor's output, still there, is not the TV's");
        let after = parse_nodes(&parse_dump(&card(2, "hdmi-stereo-extra1")).unwrap());
        assert_eq!(after.made(&tv).map(|n| n.id), Some(9));
    }

    #[test]
    fn a_card_sharing_hdmi_and_speakers_offers_the_speakers_back() {
        let d = parse_nodes(&parse_dump(r#"[
          { "id": 5, "type": "PipeWire:Interface:Device",
            "info": { "props": { "media.class": "Audio/Device", "device.description": "Built-in Audio" },
                      "params": {
                        "EnumProfile": [
                          { "index": 1, "name": "output:analog-stereo+input:analog-stereo", "available": "yes", "priority": 6565 },
                          { "index": 2, "name": "output:hdmi-stereo+input:analog-stereo", "available": "yes", "priority": 5965 } ],
                        "Profile": [ { "index": 2 } ],
                        "EnumRoute": [
                          { "name": "analog-output-speaker", "description": "Speakers", "direction": "Output", "available": "unknown", "profiles": [1] },
                          { "name": "hdmi-output-0", "description": "HDMI / DisplayPort", "direction": "Output", "available": "yes", "profiles": [2] } ] } } },
          { "id": 9, "type": "PipeWire:Interface:Node",
            "info": { "props": { "media.class": "Audio/Sink", "node.name": "alsa_output.pci.hdmi-stereo", "device.id": 5 } } }
        ]"#).unwrap());
        assert_eq!(d.outputs[0].kind, Kind::Hdmi);
        assert_eq!(d.offers.len(), 1);
        assert_eq!((d.offers[0].profile, d.offers[0].kind), (1, Kind::Other));
        assert_eq!(d.switch_to(false), Some(Choice::Card(d.offers[0].clone())), "back to the speakers through the card");
        assert_eq!(d.switch_to(true), Some(Choice::Sink(9)));
    }

    #[test]
    fn nothing_unplugged_or_unknown_is_offered_and_no_hdmi_means_no_switch() {
        let d = parse_nodes(&parse_dump(&TV_OFF.replace(r#""direction": "Output", "available": "yes""#, r#""direction": "Output", "available": "no""#)).unwrap());
        assert!(d.offers.is_empty());
        assert!(!d.has_hdmi() && d.switch_to(true).is_none());
        let d = parse_nodes(&parse_dump(r#"[ { "id": 1, "type": "PipeWire:Interface:Device", "info": { "props": { "media.class": "Audio/Device" },
            "params": { "EnumRoute": [ 7, { "direction": "Output", "profiles": "x" } ], "EnumProfile": {}, "Profile": null } } } ]"#).unwrap());
        assert!(d.offers.is_empty());
    }

    #[test]
    fn a_screen_is_named_only_when_its_card_has_one_screen_that_says_it() {
        let notes = "monitor_present\t\t1\neld_valid\t\t1\nmonitor_name\t\tFire TV\n";
        assert_eq!(plugged_name(notes).as_deref(), Some("Fire TV"));
        assert_eq!(plugged_name(&notes.replace("present\t\t1", "present\t\t0")), None);
        assert_eq!(plugged_name(&notes.replace("valid\t\t1", "valid\t\t0")), None);
        assert_eq!(plugged_name("monitor_present\t1\neld_valid\t1\nmonitor_name\t\t\n"), None);
        assert_eq!(plugged_name("monitor_present_x\t1\neld_valid\t1\nmonitor_name\tX\n"), None, "a longer field is not this one");
        let long = format!("monitor_present\t1\neld_valid\t1\nmonitor_name\t{}\u{7}\n", "x".repeat(500));
        assert_eq!(plugged_name(&long).map(|n| n.chars().count()), Some(MOST_IN_SCREEN_NAME));
        assert_eq!(screen_name(-1), None);
        assert_eq!(screen_name(i64::MAX), None);
        let mut d = parse_nodes(&parse_dump(TV_OFF).unwrap());
        d.name_screens(|card| (card == 0).then(|| "Fire TV".to_string()));
        assert_eq!(d.offers[0].label, "Fire TV");
        assert_eq!(d.outputs[0].label, "Ryzen HD Audio Analog Stereo", "only HDMI takes a screen's name");
    }

    #[test]
    fn nonsense_is_not_a_list() {
        assert!(parse_dump("").is_none());
        assert!(parse_dump("{}").is_none());
        assert!(parse_nodes(&parse_dump("[]").unwrap()).outputs.is_empty());
    }

    #[test]
    fn moving_sound_to_the_speakers_never_disconnects_or_switches_off_bluetooth() {
        let before_tests = |text: &'static str| text.split("#[cfg(test)]").next().unwrap_or_default();
        let moving = [before_tests(include_str!("audio.rs")), before_tests(include_str!("../settings/panels/audio.rs"))];
        for code in moving {
            for tool in ["bluetoothctl", "rfkill", "disconnect", "Disconnect", "power off", "block bluetooth"] {
                assert!(!code.contains(tool), "sound moves with {tool}");
            }
        }
        assert!(moving[0].contains("&[\"wpctl\", \"set-default\", &id.to_string()]"), "the move is wpctl set-default");
        assert!(moving[0].contains("&[\"wpctl\", \"set-profile\", &device.to_string(), &profile.to_string()]"), "a card's use is set by wpctl set-profile");
    }
}
