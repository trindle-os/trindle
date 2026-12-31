//! Appearance.

pub(crate) mod colours;
mod fonts_icons;
mod looks;
mod pointers;
mod reading;

use crate::common::files::{read_env, setting};
use crate::common::sheet::asked_light;
use crate::common::{own_look, screen_reader, style, themes, tip};
use crate::icons;
use crate::settings::session_env;
use crate::settings::ui::{on, page, Clashes, FootLook, Kit, Msg, Page, Trial};
use crate::common::file_ask::Asking;
use crate::toolkit::widget::Node;
use crate::toolkit::t;
use colours::highlights;
use fonts_icons::{sample, SAMPLES};
use pointers::{cursor_themes, pointer_art, PointerArt};

fn icon_sets() -> [(&'static str, &'static str); 2] {
    [(icons::CIRCLES, t!("settings-appearance-icons-circles")), (icons::SQUARES, t!("settings-appearance-icons-squares"))]
}

const THEME: &str = "appearance:theme";

fn saved_accent() -> String {
    let saved = setting("accent");
    if saved.is_empty() { style::DEFAULT_ACCENT.to_string() } else { saved.to_lowercase() }
}

#[derive(Default)]
pub struct Appearance {
    themes: Vec<themes::Theme>,
    theme: String,
    kept: String,
    listing: bool,
    #[cfg(test)]
    reader: Option<fn() -> themes::Seen>,
    said: Vec<&'static str>,
    unusable: Option<(String, &'static str)>,
    trial: Trial,
    trials: u32,
    asking_theme: Option<Asking>,
    light: bool,
    accent: String,
    hex: String,
    reading: bool,
    labels_stay: bool,
    installed: bool,
    set: &'static str,
    samples: Vec<Vec<String>>,
    tile_samples: std::cell::RefCell<std::collections::HashMap<(String, bool, String), (String, crate::toolkit::theme::Sample)>>,
    font: String,
    families: Vec<String>,
    cursors: Vec<String>,
    cursor: String,
    pointer_art: PointerArt,
    cursor_size: String,
    asking: Option<Asking>,
    taken_fonts: Clashes,
}

impl Page for Appearance {
    fn id(&self) -> &'static str {
        "appearance"
    }
    fn foot(&self, _kit: &Kit) -> Option<Node<Msg>> {
        self.trial.foot(FootLook { ask: t!("settings-appearance-foot-keep"), more: t!("settings-appearance-foot-escape"), safe: true, escape: true },
                        self.trials, Appearance::go_back, Appearance::keep)
    }
    fn title(&self) -> &'static str {
        t!("settings-appearance-title")
    }
    fn icon(&self) -> &'static str {
        "applications-graphics-symbolic"
    }
    fn keywords(&self) -> &'static str {
        t!("settings-appearance-keywords")
    }

    fn shown(&mut self, kit: &mut Kit) {
        self.read_themes(kit);
        match crate::common::sheet::trial_left() {
            Some(left) if self.trial.left().is_none() => {
                Trial::start(kit, self, left.as_secs() as i32, |me: &mut Appearance| &mut me.trial, Appearance::go_back);
            }
            None => self.trial.stop(),
            _ => {}
        }
        self.light = asked_light();
        self.accent = saved_accent();
        self.hex = if highlights().iter().any(|(h, _)| *h == self.accent) { String::new() } else { self.accent.clone() };
        self.installed = screen_reader::installed();
        self.labels_stay = setting(tip::KEY) == "on";
        self.reading = screen_reader::on() && self.installed;
        self.set = icons::chosen_set();
        self.samples = icon_sets().iter().map(|(set, _)| SAMPLES.iter().map(|s| sample(set, s)).collect()).collect();
        let own = own_look::read();
        self.font = own.font;
        self.cursors = cursor_themes();
        let env = read_env(&session_env::path());
        self.cursor = own.pointer;
        self.pointer_art = pointer_art(env.get("XCURSOR_THEME").map_or("default", String::as_str));
        self.cursor_size = own.pointer_size.to_string();
        self.load_families(kit);
    }

    fn view(&self, kit: &Kit) -> Node<Msg> {
        let all = page(kit, self.title(), self.help(), vec![
            self.top(),
            self.theme_card(kit),
            self.highlight_card(kit),
            self.pointer_card(kit),
            self.icons_card(kit),
            self.text_card(kit),
            self.reading_card(kit),
        ]);
        if self.trial.left().is_some() { all.on_escape(on::<Appearance>(Appearance::go_back)) } else { all }
    }
}

#[cfg(test)]
impl Appearance {
    pub(crate) fn on_trial() -> Appearance {
        Appearance { trial: Trial::at(14), trials: 1, ..Appearance::made_up() }
    }

    pub(crate) fn made_up() -> Appearance {
        let made = |id: &str, css: &str| themes::Theme { id: id.into(), name: String::new(), about: String::new(), author: "John Smith".into(),
                                                       version: "1.0".into(), mine: true, css: css.into(),
                                                       only: crate::common::sheet::one_look(css), refused: None };
        let mut all = themes::all();
        all.truncate(1);
        all.push(themes::Theme { name: "Harbour".into(), about: "Cool greys with rounder corners.".into(),
                                 ..made("harbour", ":root { --trindle-page: #0e1620; --trindle-card: #182432; --trindle-box: #223244; --trindle-card-corner: 16; }") });
        all.push(themes::Theme { name: "Chalk".into(), about: "A pale page for bright rooms.".into(),
                                 ..made("chalk", ":root { --trindle-theme-look: light; --trindle-page: #ecebe6; --trindle-card: #fbfaf6; --trindle-box: #f0efe9; }") });
        let trial = if std::env::var_os("TRINDLE_SHOT_TRIAL").is_some() { Trial::at(14) } else { Trial::default() };
        Appearance { themes: all, trial, accent: style::DEFAULT_ACCENT.to_string(), installed: true, set: icon_sets()[0].0,
                     font: "Trindle Sans 11".into(),
                     families: ["DejaVu Sans", "Liberation Serif", "Noto Sans", "Noto Serif", "Trindle Sans"].map(String::from).to_vec(),
                     cursors: vec![crate::common::pointer::THEME.into(), crate::common::pointer::THEME_BIG.into()], cursor: crate::common::pointer::THEME.into(),
                     cursor_size: "24".into(), ..Appearance::default() }
    }
}

#[cfg(test)]
mod tests;
