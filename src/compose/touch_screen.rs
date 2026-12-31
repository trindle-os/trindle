//! Which screen a touch screen or drawing tablet belongs to, and how a tablet's area is laid over it.

use smithay::{backend::input::Device as _, reexports::input::Device};

const SIZE_SLACK: f64 = 0.05;
const MOST_DEVICES: usize = 64;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Area {
    pub wl_output: Option<String>,
    pub size_mm: Option<(f64, f64)>,
    pub key: String,
}

pub struct Choice<'a> {
    pub name: &'a str,
    pub size_mm: (i32, i32),
}

#[derive(Debug, PartialEq)]
pub struct Found {
    pub index: usize,
    pub its_own: bool,
}

pub fn screen_for(screens: &[Choice<'_>], area: &Area, chosen: Option<&str>) -> Option<Found> {
    if let Some(index) = chosen.and_then(|c| screens.iter().position(|s| s.name == c)) {
        return Some(Found { index, its_own: false });
    }
    let named = area.wl_output.as_deref().and_then(|w| screens.iter().position(|s| s.name == w));
    if let Some(index) = named {
        return Some(Found { index, its_own: true });
    }
    let same_size = area.size_mm.and_then(|size| {
        let mut fits = screens.iter().enumerate().filter(|(_, s)| fits(size, s.size_mm)).map(|(i, _)| i);
        let first = fits.next()?;
        fits.next().is_none().then_some(first)
    });
    if let Some(index) = same_size {
        return Some(Found { index, its_own: true });
    }
    let index = screens.iter().position(|s| trindle_shared::screen_scale::built_in_connector(s.name)).or(if screens.is_empty() { None } else { Some(0) })?;
    Some(Found { index, its_own: false })
}

fn fits((dw, dh): (f64, f64), (sw, sh): (i32, i32)) -> bool {
    let (sw, sh) = (f64::from(sw), f64::from(sh));
    let near = |a: f64, b: f64| a.is_finite() && a > 0.0 && b > 0.0 && (a - b).abs() <= SIZE_SLACK * a.max(b);
    near(dw, sw) && near(dh, sh)
}

pub fn keep_shape(at: (f64, f64), tablet: (f64, f64), screen: (f64, f64)) -> (f64, f64) {
    let (tw, th) = tablet;
    let (sw, sh) = screen;
    if ![tw, th, sw, sh].iter().all(|v| v.is_finite() && *v > 0.0) {
        return at;
    }
    let (kx, ky) = if tw * sh > th * sw { (sw * th / (sh * tw), 1.0) } else { (1.0, sh * tw / (sw * th)) };
    let spread = |v: f64, k: f64| ((v - 0.5) / k + 0.5).clamp(0.0, 1.0);
    (spread(at.0, kx), spread(at.1, ky))
}

pub fn area_of_device(device: &Device) -> Area {
    thread_local! {
        static SEEN: std::cell::RefCell<std::collections::HashMap<String, Area>> = std::cell::RefCell::default();
    }
    let id = smithay::backend::input::Device::id(device);
    if let Some(known) = SEEN.with(|s| s.borrow().get(&id).cloned()) {
        return known;
    }
    let found = area_of(device);
    SEEN.with(|s| {
        let mut s = s.borrow_mut();
        if s.len() >= MOST_DEVICES {
            s.clear();
        }
        s.insert(id, found.clone());
    });
    found
}

pub fn area_of(device: &Device) -> Area {
    let wl_output = device.syspath().and_then(|path| {
        let found = smithay::reexports::udev::Device::from_syspath(&path).ok()?;
        found.property_value("WL_OUTPUT").and_then(|v| v.to_str()).map(str::to_owned)
    });
    let key = crate::touch_screens::key_of(device.name(), device.id_vendor(), device.id_product());
    Area { wl_output, size_mm: device.size(), key }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screens<'a>(list: &[(&'a str, (i32, i32))]) -> Vec<Choice<'a>> {
        list.iter().map(|&(name, size_mm)| Choice { name, size_mm }).collect()
    }

    fn sized(w: f64, h: f64) -> Area {
        Area { wl_output: None, size_mm: Some((w, h)), key: String::new() }
    }

    const PANEL: (&str, (i32, i32)) = ("eDP-1", (286, 179));
    const MONITOR: (&str, (i32, i32)) = ("DP-2", (527, 296));

    #[test]
    fn the_screen_the_system_names_is_the_devices_own() {
        let list = screens(&[PANEL, MONITOR, ("HDMI-A-1", (600, 340))]);
        let area = Area { wl_output: Some("HDMI-A-1".into()), size_mm: Some((286.0, 179.0)), key: String::new() };
        assert_eq!(screen_for(&list, &area, None), Some(Found { index: 2, its_own: true }));
    }

    #[test]
    fn a_touch_monitor_on_an_outer_port_is_not_given_the_laptop_panel() {
        let list = screens(&[PANEL, MONITOR]);
        assert_eq!(screen_for(&list, &sized(526.0, 297.5), None), Some(Found { index: 1, its_own: true }));
        assert_eq!(screen_for(&list, &sized(285.0, 180.0), None), Some(Found { index: 0, its_own: true }));
    }

    #[test]
    fn two_screens_of_one_size_are_not_told_apart_by_size() {
        let list = screens(&[PANEL, ("DP-2", (527, 296)), ("DP-3", (527, 296))]);
        assert_eq!(screen_for(&list, &sized(527.0, 296.0), None), Some(Found { index: 0, its_own: false }));
    }

    #[test]
    fn a_device_that_fits_no_screen_goes_to_the_panel_else_the_first_and_is_not_its_own() {
        let list = screens(&[MONITOR, PANEL]);
        assert_eq!(screen_for(&list, &sized(216.0, 135.0), None), Some(Found { index: 1, its_own: false }));
        assert_eq!(screen_for(&list, &Area::default(), None), Some(Found { index: 1, its_own: false }));
        assert_eq!(screen_for(&screens(&[MONITOR]), &Area::default(), None), Some(Found { index: 0, its_own: false }));
        assert_eq!(screen_for(&[], &sized(216.0, 135.0), None), None);
    }

    #[test]
    fn the_screen_a_person_chose_wins_while_it_is_plugged_in_and_a_gone_one_is_automatic() {
        let list = screens(&[PANEL, MONITOR]);
        let area = sized(526.0, 297.5);
        assert_eq!(screen_for(&list, &area, Some("eDP-1")), Some(Found { index: 0, its_own: false }));
        assert_eq!(screen_for(&list, &area, Some("DP-2")), Some(Found { index: 1, its_own: false }));
        assert_eq!(screen_for(&list, &area, Some("HDMI-A-9")), screen_for(&list, &area, None), "a screen that is gone is Automatic");
        let named = Area { wl_output: Some("DP-2".into()), ..Area::default() };
        assert_eq!(screen_for(&list, &named, Some("eDP-1")).map(|f| f.index), Some(0), "the choice beats the system's answer");
    }

    #[test]
    fn screens_that_give_no_size_and_sizes_that_are_not_numbers_match_nothing() {
        let list = screens(&[("DP-2", (0, 0)), ("DP-3", (160, 90))]);
        assert_eq!(screen_for(&list, &sized(0.0, 0.0), None).map(|f| f.its_own), Some(false));
        assert_eq!(screen_for(&list, &sized(f64::NAN, f64::INFINITY), None).map(|f| f.its_own), Some(false));
        assert_eq!(screen_for(&list, &sized(-160.0, -90.0), None).map(|f| f.its_own), Some(false));
    }

    fn pixels_moved(tablet: (f64, f64), screen: (f64, f64), mm: (f64, f64)) -> (f64, f64) {
        let from = keep_shape((0.5, 0.5), tablet, screen);
        let to = keep_shape((0.5 + mm.0 / tablet.0, 0.5 + mm.1 / tablet.1), tablet, screen);
        ((to.0 - from.0) * screen.0, (to.1 - from.1) * screen.1)
    }

    #[test]
    fn a_circle_drawn_on_a_tablet_is_a_circle_on_the_screen() {
        for tablet in [(200.0, 150.0), (216.0, 135.0), (160.0, 100.0), (100.0, 200.0)] {
            let (x, y) = pixels_moved(tablet, (1920.0, 1080.0), (10.0, 10.0));
            assert!((x - y).abs() < 1e-6, "{tablet:?} drew {x} by {y}");
        }
    }

    #[test]
    fn a_tablet_the_shape_of_the_screen_is_not_changed_and_every_corner_is_reached() {
        let tablet = (320.0, 180.0);
        let screen = (1920.0, 1080.0);
        assert_eq!(keep_shape((0.3, 0.8), tablet, screen), (0.3, 0.8));
        for corner in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            assert_eq!(keep_shape(corner, (200.0, 150.0), screen), corner);
            assert_eq!(keep_shape(corner, (300.0, 100.0), screen), corner);
        }
        assert_eq!(keep_shape((0.5, 0.5), (200.0, 150.0), screen), (0.5, 0.5));
    }

    #[test]
    fn the_part_of_a_tablet_outside_the_kept_shape_stays_on_the_edge() {
        let (x, y) = keep_shape((0.5, 0.02), (200.0, 150.0), (1920.0, 1080.0));
        assert_eq!((x, y), (0.5, 0.0));
    }

    #[test]
    fn sizes_that_are_not_plain_numbers_leave_the_point_alone() {
        for bad in [(0.0, 150.0), (200.0, -1.0), (f64::NAN, 150.0), (f64::INFINITY, 1.0)] {
            assert_eq!(keep_shape((0.2, 0.7), bad, (1920.0, 1080.0)), (0.2, 0.7));
            assert_eq!(keep_shape((0.2, 0.7), (200.0, 150.0), bad), (0.2, 0.7));
        }
    }
}
