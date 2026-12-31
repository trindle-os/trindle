//! A settings file that is there and cannot be read is never written over.

use std::path::{Path, PathBuf};

const NOT_TEXT: &[u8] = b"first\n\xff\xfe second\nthird\n";

type Change = (&'static str, &'static str, fn(&Path) -> bool);

const CHANGES: &[Change] = &[
    ("the ring's favourites, kept whole by the ring", "favourites",
     |f| super::favourites::save(f, &["org.example.One.desktop".to_string()]).is_err()),
    ("Text's own spelling words", "text-words",
     |f| crate::text::kept_files::add_word(f, "colour").is_err()),
    ("Text's open tabs, and through them the words not yet saved", "session",
     |f| crate::text::kept_files::write_no_tabs(f.parent().unwrap()).is_err()),
    ("the apps that open each kind of file", "mimeapps.list",
     |f| super::apps::choose_opener_in(f, "org.example.One.desktop", &["text/plain"]).is_err()),
    ("GTK's settings, which other programs write too", "settings.ini",
     |f| super::gtk_look::write_file(f, super::gtk_look::GTK_3, &super::own_look::from(&Default::default(), &Default::default(), String::new), true).is_err()),
    ("the person's own gtk.css", "gtk.css",
     |f| super::app_theme::import_into(f).is_err()),
    ("GTK's bookmarks, which other file managers write too", "bookmarks",
     |f| crate::session::folders::side_bar_in(f, "").is_err()),
    ("the keys chosen for plugins' shortcuts", "plugin-keys.ini",
     |f| crate::plugins::shortcuts::keep_choice(f, "org.example.One", "open", "Super+O").is_err()),
    ("what a plugin has already asked the person", "asked",
     |f| crate::plugins::mark_asked_in(f, &["network".to_string()]).is_err()),
    ("the keys and buttons the person changed", "remap.conf",
     |f| super::remap::save_in(f, &super::remap::Table::default()).is_err()),
    ("where each plugin's floating button was left", "float-places",
     |f| crate::ring::float::places::keep_in(f, "org.example.One", (0.5, 0.5)).is_err()),
    ("the changes made to game controllers", "controllers.conf",
     |f| super::pads::save_in(f, &super::pads::Profiles::default()).is_err()),
];

fn scratch(n: usize) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("trindle-never-written-over-{}-{n}", std::process::id()));
    // This test's own folder, by its name, left by a run that was stopped.
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_settings_file_that_cannot_be_read_is_never_written_over() {
    let mut wrong = Vec::new();
    for (n, (what, name, change)) in CHANGES.iter().enumerate() {
        let dir = scratch(n);
        let file = dir.join(name);
        std::fs::write(&file, NOT_TEXT).unwrap();
        let was = std::fs::read(&file).unwrap();
        if !change(&file) {
            wrong.push(format!("{what}: the change went ahead over a file that could not be read"));
        }
        if std::fs::read(&file).ok() != Some(was) {
            wrong.push(format!("{what}: a file that could not be read was written over"));
        }
        // With no file there yet, the same change is simply made.
        let _ = std::fs::remove_file(&file);
        if change(&file) {
            wrong.push(format!("{what}: a first change was refused"));
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
