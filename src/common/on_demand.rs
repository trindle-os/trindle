//! Keys that are bound before the plugin they start is installed.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::FileTypeExt;
use std::os::unix::net::UnixStream;
use std::time::Duration;

use crate::toolkit::lang::Catalogue;
use crate::toolkit::t;

pub struct Key {
    pub plugin: &'static str,
    pub name: fn(Option<&Catalogue>) -> &'static str,
}

pub const READER: Key = Key {
    plugin: super::own_hands::SCREEN_READER,
    name: |english| english.map_or_else(|| crate::toolkit::lang::t("common-on-demand-reader"), |c| c.plain("common-on-demand-reader")),
};

const VOICE_EXE: &str = "/usr/bin/trindle-voice";
const VOICE_SOCKET: &str = "say.sock";
const SPEAK_WAIT: Duration = Duration::from_secs(10);

pub trait Parts {
    fn open_apps(&mut self, plugin: &str);
    fn voice_there(&self) -> bool;
    fn speak(&mut self, words: &str, lang: &str) -> bool;
}

const ENGLISH: &str = "en-GB";

pub fn missing(key: &Key, parts: &mut dyn Parts) {
    parts.open_apps(key.plugin);
    if parts.voice_there() && !parts.speak(&t!("common-on-demand-missing", name = (key.name)(None)), &spoken_tag(&crate::toolkit::lang::chosen_tag())) {
        let english = Catalogue::new(crate::toolkit::lang::english(), crate::toolkit::lang::english());
        let words = english.with("common-on-demand-missing", &[("name", (key.name)(Some(&english)).into())]);
        parts.speak(&words, ENGLISH);
    }
}

fn spoken_tag(tag: &str) -> String {
    let tag = tag.replace('_', "-");
    if tag.is_empty() || tag.len() > 16 || !tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return ENGLISH.into();
    }
    tag
}

pub struct Here;

impl Parts for Here {
    fn open_apps(&mut self, plugin: &str) {
        super::run::spawn(&["trindle-apps", "--plugin", plugin]);
    }

    fn voice_there(&self) -> bool {
        std::path::Path::new(VOICE_EXE).is_file() && socket().is_some_and(|s| s.symlink_metadata().is_ok_and(|m| m.file_type().is_socket()))
    }

    fn speak(&mut self, words: &str, lang: &str) -> bool {
        let Some(path) = socket() else { return true };
        let Ok(mut sock) = UnixStream::connect(path) else { return true };
        let flat = words.split_whitespace().collect::<Vec<_>>().join(" ");
        let _ = sock.set_write_timeout(Some(SPEAK_WAIT));
        let _ = sock.set_read_timeout(Some(SPEAK_WAIT));
        if sock.write_all(format!("SAY id=on-demand priority=focus lang={lang}\ntext={flat}\n\n").as_bytes()).is_err() {
            return true;
        }
        for line in BufReader::new(sock).lines().map_while(Result::ok) {
            if line.starts_with("ERROR") {
                return !line.contains("reason=language-not-ready");
            }
            if ["DONE", "CANCELLED"].iter().any(|w| line.starts_with(w)) {
                break;
            }
        }
        true
    }
}

fn socket() -> Option<std::path::PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").map(|d| std::path::PathBuf::from(d).join(crate::store::accessibility::VOICE_FOLDER).join(VOICE_SOCKET))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    const KEYS: &[(&str, &str, &Key)] = &[("reader", "trindle-settings --screen-reader", &READER)];

    pub struct Fake {
        pub voice: bool,
        pub done: Vec<String>,
        pub ready: &'static [&'static str],
    }

    impl Parts for Fake {
        fn open_apps(&mut self, plugin: &str) {
            self.done.push(format!("apps {plugin}"));
        }
        fn voice_there(&self) -> bool {
            self.voice
        }
        fn speak(&mut self, words: &str, lang: &str) -> bool {
            if !self.ready.contains(&lang) {
                return false;
            }
            self.done.push(format!("say {lang} {words}"));
            true
        }
    }

    #[test]
    fn a_missing_plugin_opens_apps_on_it_and_voice_says_so_once() {
        let mut with = Fake { voice: true, done: Vec::new(), ready: &["en", ENGLISH] };
        missing(&READER, &mut with);
        assert_eq!(with.done, ["apps org.trindle.ScreenReader", format!("say {} Screen reader not installed. Opening Apps.", spoken_tag(&crate::toolkit::lang::chosen_tag())).as_str()]);
        let mut without = Fake { voice: false, done: Vec::new(), ready: &[ENGLISH] };
        missing(&READER, &mut without);
        assert_eq!(without.done, ["apps org.trindle.ScreenReader"], "nothing is said when Voice is not there");
    }

    #[test]
    fn a_language_voice_lacks_is_said_in_english() {
        use crate::toolkit::lang::{english, with_catalogue, Bundle, Catalogue};
        let french = Bundle::from_text("fr", "common-on-demand-missing = { $name } n'est pas installé. Ouverture d'Apps.\ncommon-on-demand-reader = Lecteur d'écran\n");
        with_catalogue(Catalogue::new(french, english()), || {
            let mut parts = Fake { voice: true, done: Vec::new(), ready: &[ENGLISH] };
            missing(&READER, &mut parts);
            assert_eq!(parts.done, ["apps org.trindle.ScreenReader", "say en-GB Screen reader not installed. Opening Apps."]);
            let mut french_ready = Fake { voice: true, done: Vec::new(), ready: &["fr"] };
            missing(&READER, &mut french_ready);
            assert_eq!(french_ready.done[1], "say fr Lecteur d'écran n'est pas installé. Ouverture d'Apps.");
        });
    }

    #[test]
    fn only_a_plain_tag_reaches_voice() {
        assert_eq!(spoken_tag("de_DE"), "de-DE");
        for bad in ["", "en\ntext=x", "fr GB", "a".repeat(17).as_str()] {
            assert_eq!(spoken_tag(bad), ENGLISH, "{bad:?}");
        }
    }

    #[test]
    fn every_on_demand_key_is_bound_and_has_a_route_to_install() {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("config/desktop/shortcuts.xml");
        let xml = std::fs::read_to_string(file).unwrap();
        for (list, command, k) in KEYS {
            assert!(xml.contains(&format!("list=\"{list}\"><action name=\"Execute\" command=\"{command}\"")), "{list} is not bound as said");
            assert!(crate::plugins::good_id(k.plugin), "{}", k.plugin);
            assert!(!(k.name)(None).is_empty());
            assert!(!t!("common-on-demand-missing", name = (k.name)(None)).contains('{'), "{list}");
        }
        for line in xml.lines().filter(|l| l.contains("<keybind")) {
            let command = line.split("command=\"").nth(1).and_then(|c| c.split('"').next()).unwrap_or_default();
            if command.contains("trindle-plugin") || command.contains("/plugins/") || command.contains("--screen-reader") {
                assert!(KEYS.iter().any(|k| k.1 == command), "{command} may start a missing plugin and is not on the table");
            }
        }
        assert!(!crate::plugins::shortcuts::rc_text(&[]).contains("<keybind"), "a plugin key is bound with no plugin");
    }
}
