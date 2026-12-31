//! The screen a program opens its window on, asked for in one place.

use std::rc::Rc;

use wayland_client::Connection;

use crate::toolkit::event::Loop;
use crate::toolkit::text::Fonts;
use crate::toolkit::window::Display;

pub fn connect(events: &Loop, gone: impl Fn() + 'static) -> Option<Rc<Display>> {
    drop(Fonts::new());
    Display::connect(events, gone)
}

pub fn connect_on(conn: Connection, events: &Loop, gone: impl Fn() + 'static) -> Option<Rc<Display>> {
    drop(Fonts::new());
    Display::connect_on(conn, events, gone)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::common::shipped_languages::{in_language, tags};
    use crate::toolkit::theme::Theme;
    use crate::toolkit::ui::{App, Ui};

    const MEASURES: &str = "TRINDLE_TEST_MEASURES";

    pub(crate) fn measured_as_drawn<A: App + 'static>(module: &str, name: &str, wide: u32, app: impl Fn(&Loop) -> A) where A::Msg: Clone + 'static {
        if let Ok(measures) = std::env::var(MEASURES) {
            let events = Loop::new();
            let measure = |tag: &str| println!("tall: {tag} {}", Ui::new(app(&events).view(), Theme::chosen()).natural_height(wide as f32));
            if measures == "read" {
                drop(Fonts::new());
                tags().iter().for_each(|tag| in_language(tag, || measure(tag)));
            } else {
                in_language(&measures, || {
                    assert!(connect(&events, || {}).is_none());
                    measure(&measures);
                });
            }
            return;
        }
        let nowhere = crate::common::files::private_temp("first-window").unwrap();
        let path = format!("{}::{name}", module.split_once("::").unwrap().1);
        let measured = |measures: &str| -> Vec<String> {
            let out = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", &path, "--nocapture", "--test-threads=1"])
                .env(MEASURES, measures).env("XDG_RUNTIME_DIR", &nowhere).env("WAYLAND_DISPLAY", "none").env_remove("WAYLAND_SOCKET").output().unwrap();
            let said = String::from_utf8_lossy(&out.stdout).into_owned();
            assert!(out.status.success(), "{said}{}", String::from_utf8_lossy(&out.stderr));
            said.lines().filter_map(|l| l.split_once("tall: ")).map(|(_, l)| l.to_string()).collect()
        };
        let read = measured("read");
        let first: Vec<String> = tags().iter().flat_map(|tag| measured(tag)).collect();
        std::fs::remove_dir_all(&nowhere).unwrap();
        assert!(first.len() == tags().len() && first == read, "measured first thing: {first:?}\nwith the fonts read: {read:?}");
    }

    #[test]
    fn a_card_is_measured_with_the_fonts_it_is_drawn_with() {
        use crate::toolkit::widget::{column, headline, Node};
        struct Title;
        impl App for Title {
            type Msg = ();
            fn update(&mut self, _: ()) {}
            fn view(&self) -> Node<()> {
                crate::common::over_screen::framed(column(vec![headline(crate::toolkit::t!("store-sandbox-off-can", app = "Editor").to_string())]))
            }
        }
        measured_as_drawn(module_path!(), "a_card_is_measured_with_the_fonts_it_is_drawn_with", 480, |_| Title);
    }

    const ALONE: &[(&str, &str)] = &[
        ("activity/mod.rs", "its window's size is set"),
        ("disks/mod.rs", "its window's size is set"),
        ("greeter/mod.rs", "it fills the screen"),
        ("installer/mod.rs", "its window's size is set"),
        ("ring/mod.rs", "it lives as long as the desktop, and sizes a window from its words only later"),
        ("screenshot/colours.rs", "its window's size is set"),
        ("screenshot/eye_dropper.rs", "it fills the screen"),
        ("screenshot/mod.rs", "it fills the screen"),
        ("session/screensaver.rs", "it fills the screen"),
        ("settings/window.rs", "its window's size is set"),
        ("store/launch.rs", "its window's size is set"),
        ("text/mod.rs", "its window's size is set"),
    ];

    #[test]
    fn no_window_is_opened_on_a_screen_asked_for_elsewhere() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        crate::common::words_tests::rust_files(&src, &mut files);
        let mut asks: Vec<String> = files.iter().filter(|f| std::fs::read_to_string(f).unwrap().contains("Display::connect"))
            .map(|f| f.strip_prefix(&src).unwrap().to_string_lossy().into_owned()).filter(|f| f != "common/screen.rs").collect();
        asks.sort();
        assert_eq!(asks, ALONE.iter().map(|(f, _)| *f).collect::<Vec<_>>(), "use common::screen::connect");
        let fits: Vec<_> = ALONE.iter().filter(|(f, _)| std::fs::read_to_string(src.join(f)).unwrap().contains(".fit()")).collect();
        assert!(fits.is_empty(), "{fits:?} sizes a window from its words");
    }
}
