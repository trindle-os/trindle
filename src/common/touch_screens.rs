//! Which screen a touch or pen device is sent to.

use std::collections::BTreeMap;

use super::pointer::bit;

const PREFIX: &str = "touch_screen_";
pub const MOST_DEVICES: usize = 16;
const NAME_MOST: usize = 40;
const SCREEN_MOST: usize = 32;
pub const DEVICES_FILE: &str = "/proc/bus/input/devices";

#[derive(Debug, Clone, PartialEq)]
pub struct Device {
    pub name: String,
    pub vendor: u32,
    pub product: u32,
}

impl Device {
    pub fn key(&self) -> String {
        key_of(&self.name, self.vendor, self.product)
    }
}

pub fn key_of(name: &str, vendor: u32, product: u32) -> String {
    let slug: String = name
        .chars()
        .take(NAME_MOST)
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
        .collect();
    format!("{PREFIX}{vendor:04x}_{product:04x}_{slug}")
}

pub fn screen_name(value: &str) -> Option<&str> {
    let v = value.trim();
    let plain = v.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    (!v.is_empty() && v.len() <= SCREEN_MOST && plain).then_some(v)
}

pub fn kept(conf: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    conf.iter()
        .filter(|(k, _)| k.starts_with(PREFIX))
        .filter_map(|(k, v)| screen_name(v).map(|v| (k.clone(), v.to_string())))
        .take(MOST_DEVICES * 4)
        .collect()
}

const KEY_PEN: usize = 0x140;
const PROP_DIRECT: usize = 1;

pub fn devices_in(list: &str) -> Vec<Device> {
    let mut found: Vec<Device> = Vec::new();
    for dev in list.split("\n\n") {
        let (mut name, mut keys, mut props, mut ids) = ("", "", "", (0, 0));
        for line in dev.lines() {
            if let Some(v) = line.strip_prefix("N: Name=") {
                name = v.trim().trim_matches('"');
            } else if let Some(v) = line.strip_prefix("B: KEY=") {
                keys = v;
            } else if let Some(v) = line.strip_prefix("B: PROP=") {
                props = v;
            } else if let Some(v) = line.strip_prefix("I: ") {
                let field = |k: &str| v.split_whitespace().find_map(|w| w.strip_prefix(k)).and_then(|h| u32::from_str_radix(h, 16).ok());
                ids = (field("Vendor=").unwrap_or(0), field("Product=").unwrap_or(0));
            }
        }
        let touches = bit(props, PROP_DIRECT) || bit(keys, KEY_PEN);
        let device = Device { name: name.chars().take(NAME_MOST).collect(), vendor: ids.0, product: ids.1 };
        if touches && !name.is_empty() && found.len() < MOST_DEVICES && !found.iter().any(|d| d.key() == device.key()) {
            found.push(device);
        }
    }
    found
}

pub fn present() -> Vec<Device> {
    devices_in(&super::files::read_text(std::path::Path::new(DEVICES_FILE)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = "I: Bus=0003 Vendor=056a Product=0384 Version=0111\nN: Name=\"Wacom Cintiq 16\"\nB: PROP=2\nB: KEY=1c03 0 0 0 0 0\n\n\
        I: Bus=0003 Vendor=222a Product=0001 Version=0111\nN: Name=\"ILITEK ILITEK-TP\"\nB: PROP=2\nB: KEY=400 0 0 0 0 0\n\n\
        I: Bus=0011 Vendor=0001 Product=0001 Version=ab41\nN: Name=\"AT keyboard\"\nB: PROP=0\nB: KEY=4 0 0 0 0 0\n\n\
        I: Bus=0011 Vendor=0002 Product=0007 Version=01b1\nN: Name=\"Synaptics TouchPad\"\nB: PROP=5\nB: KEY=e520 0 0 0 0 0\n";

    #[test]
    fn touch_screens_and_pens_are_listed_but_keyboards_and_touchpads_are_not() {
        let names: Vec<String> = devices_in(LIST).into_iter().map(|d| d.name).collect();
        assert_eq!(names, ["Wacom Cintiq 16", "ILITEK ILITEK-TP"]);
    }

    #[test]
    fn a_device_is_known_by_maker_model_and_name_not_by_event_number() {
        let d = &devices_in(LIST)[0];
        assert_eq!((d.vendor, d.product), (0x056a, 0x0384));
        assert_eq!(d.key(), "touch_screen_056a_0384_wacom_cintiq_16");
        assert_eq!(key_of("Wacom Cintiq 16", 0x056a, 0x0384), d.key());
        assert_ne!(key_of("Wacom Cintiq 16", 0x056a, 0x0385), d.key());
    }

    #[test]
    fn hostile_lists_and_names_are_held_to_a_size() {
        let long = "x".repeat(10_000);
        let one = format!("I: Bus=3 Vendor=1 Product=1\nN: Name=\"{long}\"\nB: PROP=2\nB: KEY=0\n");
        assert!(key_of(&long, 1, 1).len() < 80);
        assert_eq!(devices_in(&one)[0].name.len(), NAME_MOST);
        let many: Vec<String> = (0..500).map(|i| format!("I: Bus=3 Vendor=1 Product={i:x}\nN: Name=\"Pen {i}\"\nB: PROP=2\nB: KEY=0\n")).collect();
        assert_eq!(devices_in(&many.join("\n")).len(), MOST_DEVICES);
        assert!(devices_in("I: Vendor=zz Product=\nN: Name=\nB: PROP=2\n").is_empty(), "no name, no device");
        assert!(devices_in("").is_empty());
    }

    #[test]
    fn only_a_plain_connector_name_is_believed() {
        assert_eq!(screen_name(" HDMI-A-1 "), Some("HDMI-A-1"));
        for bad in ["", " ", "a b", "../x", "a\nb", &"A".repeat(SCREEN_MOST + 1), "é"] {
            assert_eq!(screen_name(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn only_touch_lines_with_good_screens_are_kept_and_not_too_many() {
        let mut conf: BTreeMap<String, String> = BTreeMap::new();
        conf.insert("desktops".into(), "HDMI-A-1".into());
        conf.insert("touch_screen_a".into(), "HDMI-A-1".into());
        conf.insert("touch_screen_b".into(), "bad name".into());
        for i in 0..1000 {
            conf.insert(format!("touch_screen_x{i}"), "DP-1".into());
        }
        let k = kept(&conf);
        assert_eq!(k.len(), MOST_DEVICES * 4);
        assert!(!k.contains_key("desktops") && !k.contains_key("touch_screen_b"));
    }
}
