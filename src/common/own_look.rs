//! The look choices that are Trindle's own, each kept in Trindle's own files and read from one place.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::files::{config_home, read_env, read_small, set_setting, trindle_conf, user_environment};
use super::pointer;

pub const FONT_KEY: &str = "font";
pub const ICON_KEY: &str = "icon_source";
pub const POINTER_KEY: &str = "XCURSOR_THEME";
pub const POINTER_SIZE_KEY: &str = "XCURSOR_SIZE";

pub const FONT: &str = "Trindle Sans 11";
pub const CIRCLES: &str = "Trindle-Circle";
pub const SQUARES: &str = "Trindle-Square";
pub const POINTER_SIZE: i32 = 24;

const FONT_MOST: usize = 200;
const SIZES: std::ops::RangeInclusive<i32> = 8..=256;

#[derive(Clone, Debug, PartialEq)]
pub struct Own {
    pub font: String,
    pub icons: String,
    pub pointer: String,
    pub pointer_size: i32,
}

pub fn icon_set(saved: &str) -> &'static str {
    if saved == SQUARES { SQUARES } else { CIRCLES }
}

pub fn chosen_icons() -> &'static str {
    icon_set(&super::files::setting(ICON_KEY))
}

pub fn old_font(ini: &str) -> Option<String> {
    let line = ini.lines().find_map(|l| l.strip_prefix("gtk-font-name="))?.trim();
    let line = match line.strip_prefix("Manrope ") {
        Some(size) if size.parse::<f32>().is_ok() => format!("{} {size}", crate::toolkit::text::FAMILY),
        _ => line.to_string(),
    };
    usable_font(&line)
}

fn usable_font(font: &str) -> Option<String> {
    let font = font.trim();
    (!font.is_empty() && font.len() <= FONT_MOST && !font.contains(char::is_control)).then(|| font.to_string())
}

fn old_ini() -> PathBuf {
    config_home().join("gtk-4.0/settings.ini")
}

pub fn from(conf: &BTreeMap<String, String>, env: &BTreeMap<String, String>, old: impl FnOnce() -> String) -> Own {
    let font = conf.get(FONT_KEY).and_then(|f| usable_font(f)).or_else(|| old_font(&old())).unwrap_or_else(|| FONT.to_string());
    let pointer = env.get(POINTER_KEY).map(|p| p.trim()).filter(|p| !p.is_empty()).unwrap_or(pointer::THEME).to_string();
    let pointer_size = env.get(POINTER_SIZE_KEY).and_then(|s| s.trim().parse().ok()).filter(|s| SIZES.contains(s)).unwrap_or(POINTER_SIZE);
    Own { font, icons: icon_set(conf.get(ICON_KEY).map_or("", String::as_str)).to_string(), pointer, pointer_size }
}

pub fn read() -> Own {
    from(&read_env(&trindle_conf()), &read_env(&user_environment()), || read_small(&old_ini()).unwrap_or_default())
}

pub fn keep_old_font() {
    if read_env(&trindle_conf()).contains_key(FONT_KEY) {
        return;
    }
    if let Some(font) = old_font(&read_small(&old_ini()).unwrap_or_default()).filter(|f| f != FONT) {
        let _ = set_setting(FONT_KEY, &font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn each_choice_has_its_own_home_and_a_default() {
        let none = from(&map(&[]), &map(&[]), String::new);
        assert_eq!(none, Own { font: FONT.into(), icons: CIRCLES.into(), pointer: pointer::THEME.into(), pointer_size: POINTER_SIZE });
        let chosen = from(&map(&[("font", "Inter 12"), ("icon_source", SQUARES)]),
                          &map(&[("XCURSOR_THEME", "Big"), ("XCURSOR_SIZE", "48")]), || panic!("the old file was read"));
        assert_eq!(chosen, Own { font: "Inter 12".into(), icons: SQUARES.into(), pointer: "Big".into(), pointer_size: 48 });
    }

    #[test]
    fn a_bad_value_is_the_default_never_a_panic() {
        let conf = map(&[("font", &"x".repeat(FONT_MOST + 1)), ("icon_source", "Papirus")]);
        let env = map(&[("XCURSOR_THEME", "  "), ("XCURSOR_SIZE", "huge")]);
        assert_eq!(from(&conf, &env, String::new), from(&map(&[]), &map(&[]), String::new));
        for size in ["0", "-3", "99999999999", "NaN", ""] {
            assert_eq!(from(&map(&[]), &map(&[("XCURSOR_SIZE", size)]), String::new).pointer_size, POINTER_SIZE, "{size:?}");
        }
        assert_eq!(from(&map(&[("font", "a\u{7}b")]), &map(&[]), String::new).font, FONT);
    }

    #[test]
    fn a_font_chosen_before_is_taken_from_the_old_file_only_when_none_is_saved() {
        let ini = "[Settings]\ngtk-font-name=Noto Sans 12\n";
        assert_eq!(from(&map(&[]), &map(&[]), || ini.to_string()).font, "Noto Sans 12");
        assert_eq!(from(&map(&[("font", "Inter 9")]), &map(&[]), || ini.to_string()).font, "Inter 9");
        assert_eq!(old_font("[Settings]\ngtk-font-name=Manrope 11\n").as_deref(), Some("Trindle Sans 11"));
        assert_eq!(old_font("gtk-font-name=Manrope Bold 11").as_deref(), Some("Manrope Bold 11"));
        assert_eq!(old_font("gtk-font-name=\n"), None);
    }

    #[test]
    fn only_squares_are_squares() {
        assert_eq!((icon_set(SQUARES), icon_set(CIRCLES), icon_set(""), icon_set("Numix-Circle")), (SQUARES, CIRCLES, CIRCLES, CIRCLES));
    }
}
