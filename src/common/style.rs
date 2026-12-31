//! The look as Trindle hands it on.

pub use crate::toolkit::common::style::*;

pub struct Palette {
    pub dim: f64,
}

pub fn palette() -> Palette {
    Palette { dim: layers().number("trindle-ring-dim", light(), 0.0, 0.8).unwrap_or(0.0) as f64 }
}

pub fn ring_page_margin() -> f32 {
    layers().number("trindle-ring-page-margin", light(), 4.0, 24.0).unwrap_or(10.0)
}

pub fn ring_words_width() -> f32 {
    layers().number("trindle-ring-words-width", light(), 240.0, 800.0).unwrap_or(480.0)
}

pub fn bar_height() -> f32 {
    layers().number("trindle-bar-height", light(), 32.0, 64.0).unwrap_or(40.0)
}

pub fn bar_gap() -> f32 {
    layers().number("trindle-bar-gap", light(), 2.0, 16.0).unwrap_or(6.0)
}

pub fn float_size() -> f32 {
    layers().number("trindle-float-size", light(), 28.0, 96.0).unwrap_or(32.0)
}

pub fn float_edge() -> f32 {
    layers().number("trindle-float-edge", light(), 0.0, 48.0).unwrap_or(12.0)
}

pub fn float_bars() -> usize {
    layers().number("trindle-float-bars", light(), 3.0, 9.0).unwrap_or(5.0).round() as usize
}

pub fn float_bar_gap() -> f32 {
    layers().number("trindle-float-bar-gap", light(), 1.0, 8.0).unwrap_or(3.0)
}

pub fn bar_letters() -> usize {
    layers().number("trindle-bar-letters", light(), 3.0, 12.0).unwrap_or(5.0).round() as usize
}

pub fn bar_tile() -> f32 {
    layers().number("trindle-bar-tile", light(), 60.0, 160.0).unwrap_or(92.0)
}

pub fn bar_tile_gap() -> f32 {
    layers().number("trindle-bar-tile-gap", light(), 0.0, 16.0).unwrap_or(2.0)
}

pub fn bar_icon() -> f32 {
    layers().number("trindle-bar-icon", light(), 24.0, 64.0).unwrap_or(40.0)
}

pub fn bar_card() -> f32 {
    layers().number("trindle-bar-card", light(), 300.0, 560.0).unwrap_or(380.0)
}

pub fn bar_picture() -> f32 {
    layers().number("trindle-bar-picture", light(), 120.0, 320.0).unwrap_or(200.0)
}

pub fn bar_shade() -> f32 {
    layers().number("trindle-bar-shade", light(), 0.0, 0.6).unwrap_or(0.25)
}

pub fn bar_tab_radius() -> f32 {
    layers().number("trindle-bar-tab-radius", light(), 8.0, 32.0).unwrap_or(18.0)
}

pub fn bar_tab_inset() -> f32 {
    layers().number("trindle-bar-tab-inset", light(), 0.0, 64.0).unwrap_or(24.0)
}

pub fn bar_space() -> f32 {
    layers().number("trindle-bar-space", light(), 2.0, 32.0).unwrap_or(10.0)
}

pub fn bar_button() -> f32 {
    layers().number("trindle-bar-button", light(), 20.0, 44.0).unwrap_or(26.0)
}

pub fn layout_letters() -> f32 {
    layers().number("trindle-layout-letters", light(), 0.4, 1.0).unwrap_or(0.7)
}

pub fn bar_button_gap() -> f32 {
    layers().number("trindle-bar-button-gap", light(), 0.0, 8.0).unwrap_or(4.0)
}

pub fn bar_hold() -> f32 {
    layers().number("trindle-bar-hold", light(), 300.0, 1500.0).unwrap_or(600.0)
}

pub fn bar_front_tint() -> f32 {
    layers().number("trindle-bar-front-tint", light(), 0.1, 1.0).unwrap_or(0.4)
}

pub fn bar_job_tint() -> f32 {
    layers().number("trindle-bar-job-tint", light(), 0.0, 1.0).unwrap_or(0.0)
}

pub fn bar_strip_pad() -> f32 {
    layers().number("trindle-bar-strip-pad", light(), 0.0, 12.0).unwrap_or(4.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarSize {
    MenuPad,
    MenuGap,
    Side,
    SideHeight,
    TypedText,
    Typed,
    NameHeight,
    TilePad,
    ClockText,
    DateText,
    ClockWidth,
    Edge,
    Badge,
    BadgeText,
    SliderIcon,
    Mark,
    Caret,
    WindowLeast,
    AppIcon,
    WindowIcon,
    Leave,
    ListRow,
    ListWidth,
    ListMark,
    ListRowsMost,
}

impl BarSize {
    #[cfg(test)]
    pub const ALL: [BarSize; 25] = [BarSize::MenuPad, BarSize::MenuGap, BarSize::Side, BarSize::SideHeight, BarSize::TypedText, BarSize::Typed,
                                    BarSize::NameHeight, BarSize::TilePad, BarSize::ClockText, BarSize::DateText, BarSize::ClockWidth, BarSize::Edge,
                                    BarSize::Badge, BarSize::BadgeText, BarSize::SliderIcon, BarSize::Mark, BarSize::Caret, BarSize::WindowLeast, BarSize::AppIcon, BarSize::WindowIcon,
                                    BarSize::Leave, BarSize::ListRow, BarSize::ListWidth, BarSize::ListMark, BarSize::ListRowsMost];

    pub fn spec(self) -> (&'static str, f32, f32, f32) {
        match self {
            BarSize::MenuPad => ("trindle-bar-menu-pad", 8.0, 48.0, 24.0),
            BarSize::MenuGap => ("trindle-bar-menu-gap", 4.0, 32.0, 12.0),
            BarSize::Side => ("trindle-bar-side", 160.0, 360.0, 232.0),
            BarSize::SideHeight => ("trindle-bar-side-height", 100.0, 320.0, 170.0),
            BarSize::TypedText => ("trindle-bar-typed-text", 20.0, 64.0, 40.0),
            BarSize::Typed => ("trindle-bar-typed", 32.0, 96.0, 56.0),
            BarSize::NameHeight => ("trindle-bar-name-height", 12.0, 28.0, 16.0),
            BarSize::TilePad => ("trindle-bar-tile-pad", 0.0, 12.0, 4.0),
            BarSize::ClockText => ("trindle-bar-clock-text", 10.0, 20.0, 14.0),
            BarSize::DateText => ("trindle-bar-date-text", 8.0, 16.0, 11.0),
            BarSize::ClockWidth => ("trindle-bar-clock-width", 56.0, 140.0, 76.0),
            BarSize::Edge => ("trindle-bar-edge", 2.0, 16.0, 8.0),
            BarSize::Badge => ("trindle-bar-badge", 10.0, 22.0, 14.0),
            BarSize::BadgeText => ("trindle-bar-badge-text", 7.0, 14.0, 9.0),
            BarSize::SliderIcon => ("trindle-bar-slider-icon", 12.0, 32.0, 18.0),
            BarSize::Mark => ("trindle-bar-mark", 1.0, 4.0, 1.5),
            BarSize::Caret => ("trindle-bar-caret", 1.0, 4.0, 2.0),
            BarSize::WindowLeast => ("trindle-bar-window-least", 32.0, 120.0, 44.0),
            BarSize::AppIcon => ("trindle-bar-app-icon", 16.0, 36.0, 22.0),
            BarSize::WindowIcon => ("trindle-bar-window-icon", 16.0, 40.0, 26.0),
            BarSize::Leave => ("trindle-bar-leave", 100.0, 1000.0, 300.0),
            BarSize::ListRow => ("trindle-bar-list-row", 24.0, 48.0, 34.0),
            BarSize::ListWidth => ("trindle-bar-list-width-most", 180.0, 420.0, 280.0),
            BarSize::ListMark => ("trindle-bar-list-mark", 10.0, 20.0, 14.0),
            BarSize::ListRowsMost => ("trindle-bar-list-rows-most", 5.0, 40.0, 20.0),
        }
    }
}

pub fn bar_size(size: BarSize) -> f32 {
    bar_size_in(&layers(), size, light())
}

pub fn bar_size_in(sheet: &Layers, size: BarSize, light: bool) -> f32 {
    let (name, least, most, default) = size.spec();
    sheet.number(name, light, least, most).unwrap_or(default)
}

fn icon_source_instead(saved: Option<&str>) -> Option<Option<&'static str>> {
    match saved? {
        v if crate::icons::is_a_set(v) => None,
        _ => Some(None),
    }
}

fn move_onto_trindle_sets() {
    let conf = super::files::trindle_conf();
    if let Some(want) = icon_source_instead(super::files::read_env(&conf).get("icon_source").map(String::as_str)) {
        let _ = super::files::update_env(&conf, &[("icon_source", want)]);
    }
}

pub fn apply_system_theme() {
    move_onto_trindle_sets();
    if super::flatpak_on::installed() {
        super::app_theme::write();
        // their size, so take away the one earlier versions gave them.
        let _ = std::process::Command::new("flatpak")
            .args(["override", "--user", "--unset-env=GTK_THEME", "--filesystem=xdg-config/gtk-3.0:ro", "--filesystem=xdg-config/gtk-4.0:ro"])
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    } else {
        super::gtk_look::remove_ours();
    }
    super::look::spread();
}

pub const ACCENTS: &[(&str, &str)] = &[
    ("#fbc711", "Yellow"),
    ("#fe9700", "Orange"),
    ("#f34236", "Red"),
    ("#e8207e", "Pink"),
    ("#9b26ae", "Purple"),
    ("#3d51b4", "Indigo"),
    ("#2295f1", "Blue"),
    ("#00bcd3", "Cyan"),
    ("#019587", "Teal"),
    ("#4bae4f", "Green"),
];

#[cfg(test)]
mod tests {
    use super::{bar_size_in, BarSize, Layers};

    #[test]
    fn the_bars_sizes_are_read_from_the_style_sheet_and_kept_within_their_limits() {
        let plain = Layers::new("", "");
        let mut names = Vec::new();
        for size in BarSize::ALL {
            let (name, least, most, default) = size.spec();
            assert!(name.starts_with("trindle-bar-") && !names.contains(&name), "{name} is named twice or not as the bar's");
            names.push(name);
            assert!(least <= default && default <= most, "{name}'s default is outside its limits");
            assert_eq!(bar_size_in(&plain, size, false), default, "{name} without the sheet");
            let mid = (least + most) / 2.0;
            for (said, want) in [(mid, mid), (most * 10.0 + 1.0, most), (-5.0 - least, least)] {
                let sheet = Layers::new(&format!(":root {{ --{name}: {said}; }}"), "");
                assert_eq!(bar_size_in(&sheet, size, false), want, "{name} said as {said}");
            }
            let wrong = Layers::new(&format!(":root {{ --{name}: wide; }}"), "");
            assert_eq!(bar_size_in(&wrong, size, false), default, "{name} said as a word");
        }
    }
    #[test]
    fn only_a_set_this_version_offers_is_kept_as_the_icon_source() {
        let instead = super::icon_source_instead;
        assert_eq!(instead(Some("Papirus")), Some(None));
        assert_eq!(instead(Some("Numix-Circle")), Some(None));
        assert_eq!(instead(Some("")), Some(None));
        assert_eq!(instead(Some("Trindle-Square")), None);
        assert_eq!(instead(Some("Trindle-Circle")), None);
        assert_eq!(instead(None), None);
    }
}
