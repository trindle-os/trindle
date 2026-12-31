//! Settings from a terminal or a text console, with no window.

use crate::toolkit::t;

pub(super) fn screen_reader(own_key: bool) -> i32 {
    screen_reader_with(crate::common::screen_reader::toggle(own_key), &mut crate::common::on_demand::Here)
}

pub(super) fn screen_reader_with(toggled: std::io::Result<bool>, parts: &mut dyn crate::common::on_demand::Parts) -> i32 {
    match toggled {
        Ok(true) => 0,
        Ok(false) => {
            crate::common::on_demand::missing(&crate::common::on_demand::READER, parts);
            0
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

pub(super) fn way_back(args: &[String]) -> Option<i32> {
    let how = args.get(2).map(String::as_str);
    match args.get(1).map(String::as_str) {
        Some("--themes") => Some(list_themes()),
        Some("--theme") => Some(choose_theme(how)),
        Some("--keys") => Some(put_keys_back(how)),
        _ => None,
    }
}

fn list_themes() -> i32 {
    let chosen = crate::common::themes::chosen();
    for t in crate::common::themes::all() {
        let id = if t.id.is_empty() { "default" } else { &t.id };
        match t.refused {
            Some(why) => println!("{}", t!("settings-window-theme-refused", id = id, name = &t.name, why = why)),
            None => println!("{}{id}  {}", if t.id == chosen { "* " } else { "  " }, t.name),
        }
    }
    0
}

fn choose_theme(named: Option<&str>) -> i32 {
    let id = match named {
        Some("default" | "trindle" | "Trindle") => "",
        Some(id) => id,
        None => {
            eprintln!("{}", t!("settings-window-theme-name"));
            return 2;
        }
    };
    match crate::common::themes::choose(id) {
        Ok(()) => {
            println!("{}", t!("settings-window-theme-now", theme = if id.is_empty() { t!("settings-window-theme-own") } else { id }));
            0
        }
        Err(e) => {
            eprintln!("{}", t!("settings-window-themes-list", error = e.to_string()));
            1
        }
    }
}

fn put_keys_back(how: Option<&str>) -> i32 {
    if how != Some("default") {
        eprintln!("{}", t!("settings-window-keys-how"));
        return 2;
    }
    match crate::common::remap::reset() {
        Ok(()) => {
            println!("{}", t!("settings-window-keys-back"));
            0
        }
        Err(e) => {
            eprintln!("{}", t!("settings-window-keys-failed", error = e.to_string()));
            1
        }
    }
}

#[cfg(test)]
mod key_tests {
    use crate::common::on_demand::tests::Fake;

    #[test]
    fn the_reader_key_with_no_reader_opens_apps_and_no_settings() {
        let mut parts = Fake { voice: true, done: Vec::new(), ready: &["en", "en-GB"] };
        assert_eq!(super::screen_reader_with(Ok(false), &mut parts), 0);
        assert_eq!(parts.done[0], "apps org.trindle.ScreenReader");
        assert!(parts.done[1].ends_with(" Screen reader not installed. Opening Apps."), "{:?}", parts.done);
        let mut running = Fake { voice: true, done: Vec::new(), ready: &["en", "en-GB"] };
        assert_eq!(super::screen_reader_with(Ok(true), &mut running), 0);
        assert!(running.done.is_empty(), "a reader that is there is turned on or off, with nothing said of installing");
        let mut failed = Fake { voice: true, done: Vec::new(), ready: &["en", "en-GB"] };
        assert_eq!(super::screen_reader_with(Err(std::io::Error::other("no file")), &mut failed), 1);
        assert!(failed.done.is_empty());
        let main = crate::common::source::code(include_str!("mod.rs"));
        let key = main.split_once("Some(\"--screen-reader\")").unwrap().1.split_once("\n    }\n").unwrap().0;
        assert!(key.contains("return command_line::screen_reader(own_key);"), "the key goes on to open a Settings window");
    }
}
