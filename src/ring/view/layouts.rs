//! The keyboard's layout at the end of the ring's tools' row and first on the bar's tray.

use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

use crate::ring::ctx::{msg, Msg};
use crate::toolkit::t;
use crate::toolkit::text::Style;
use crate::toolkit::widget::{button, Node};

use super::Face;

const RULES: &str = "/usr/share/X11/xkb/rules/evdev.xml";
const RULES_MOST: u64 = 4 << 20;

const ICON: &str = "input-keyboard-symbolic";

fn shorts(xml: &str) -> HashMap<String, String> {
    let mut found = HashMap::new();
    for layout in xml.split("<layout>").skip(1) {
        let layout = layout.split("</layout>").next().unwrap_or("");
        let mut items = layout.split("<configItem>").skip(1);
        let Some(own) = items.next() else { continue };
        let Some(short) = tag(own, "shortDescription") else { continue };
        for item in std::iter::once(own).chain(items) {
            if let Some(name) = tag(item, "description") {
                let own = tag(item, "shortDescription").unwrap_or(short);
                found.entry(name.replace("&amp;", "&")).or_insert_with(|| own.to_string());
            }
        }
    }
    found
}

fn tag<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let after = text.split_once(&format!("<{name}>"))?.1;
    Some(after.split_once(&format!("</{name}>"))?.0.trim()).filter(|s| !s.is_empty())
}

fn known() -> &'static HashMap<String, String> {
    static KNOWN: OnceLock<HashMap<String, String>> = OnceLock::new();
    KNOWN.get_or_init(|| {
        let mut xml = String::new();
        let _ = std::fs::File::open(RULES).map(|f| f.take(RULES_MOST).read_to_string(&mut xml));
        shorts(&xml)
    })
}

pub(super) fn letters(name: &str, known: &HashMap<String, String>) -> String {
    let short = known.get(name).map(String::as_str).unwrap_or(name);
    short.chars().filter(|c| c.is_alphabetic()).take(2).flat_map(char::to_uppercase).collect()
}

pub(super) fn typing(layouts: Option<&(Vec<String>, usize)>, known: impl FnOnce() -> &'static HashMap<String, String>) -> Option<(String, String)> {
    let (names, typing) = layouts.filter(|(names, _)| names.len() > 1)?;
    let name = names.get(*typing)?;
    Some((letters(name, known()), name.clone()))
}

impl Face {
    pub(super) fn layout_button(&self, size: f32) -> Option<Node<Msg>> {
        let ws = self.windows.clone()?;
        let (letters, name) = typing(ws.layouts().as_ref(), known)?;
        Some(button(ICON, t!("ring-layout", name = name)).size(size).on_press(msg(move |_| ws.next_layout())).face(move |canvas, r, ink, pen| {
            let l = pen.fonts.layout(&letters, &Style::new(r.h * crate::common::style::layout_letters()), None);
            pen.fonts.draw(canvas, &l, r.x + (r.w - l.width) / 2.0, r.y + (r.h - l.height) / 2.0, ink);
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = "<layoutList><layout><configItem><name>gb</name><shortDescription>en</shortDescription>\
        <description>English (UK)</description></configItem><variantList><variant><configItem><name>extd</name>\
        <description>English (UK, extended, Windows)</description></configItem></variant></variantList></layout>\
        <layout><configItem><name>ru</name><shortDescription>ru</shortDescription><description>Russian</description>\
        </configItem><variantList><variant><configItem><name>tt</name><shortDescription>tt</shortDescription>\
        <description>Tatar</description></configItem></variant></variantList></layout></layoutList>";

    #[test]
    fn a_layout_shows_the_two_letters_of_its_language() {
        let known = shorts(XML);
        assert_eq!(letters("English (UK)", &known), "EN");
        assert_eq!(letters("English (UK, extended, Windows)", &known), "EN", "a variant takes its layout's");
        assert_eq!(letters("Russian", &known), "RU");
        assert_eq!(letters("Tatar", &known), "TT", "a variant's own short name wins");
        assert_eq!(letters("Klingon (pIqaD)", &known), "KL", "a name XKB's list lacks gives its first letters");
        assert_eq!(letters("", &known), "");
    }

    #[test]
    fn the_layout_shows_only_with_more_than_one() {
        static KNOWN: OnceLock<HashMap<String, String>> = OnceLock::new();
        let known = || KNOWN.get_or_init(|| shorts(XML));
        let two = (vec!["English (UK)".to_string(), "Russian".to_string()], 1);
        assert_eq!(typing(Some(&two), known), Some(("RU".to_string(), "Russian".to_string())));
        assert_eq!(typing(Some(&(vec!["English (UK)".to_string()], 0)), known), None, "one layout: hidden");
        assert_eq!(typing(None, known), None, "not told: hidden");
        assert_eq!(typing(Some(&(two.0.clone(), 7)), known), None, "an index past the list shows nothing");
    }

    #[test]
    fn xkbs_own_list_names_english_and_russian() {
        let Ok(xml) = std::fs::read_to_string(RULES) else { return };
        let known = shorts(&xml);
        assert_eq!(letters("English (UK)", &known), "EN");
        assert_eq!(letters("English (US)", &known), "EN");
        assert_eq!(letters("Russian", &known), "RU");
    }
}
