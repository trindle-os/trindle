//! GTK's settings files, which only programs outside Trindle's own read.

use std::path::Path;

use super::app_theme;
use super::files::{config_home, read_small, write_text};
use super::keyfile::KeyFile;
use super::own_look::Own;

const GROUP: &str = "Settings";
const INI: &str = "settings.ini";
const GTK_4: &str = "gtk-4.0";
pub(crate) const GTK_3: &str = "gtk-3.0";
const DARK: &str = "gtk-application-prefer-dark-theme";
const THEME_NAME: &str = "gtk-theme-name";
const ICONS: &str = "gtk-icon-theme-name";
const POINTER: &str = "gtk-cursor-theme-name";
const POINTER_SIZE: &str = "gtk-cursor-theme-size";
const FONT: &str = "gtk-font-name";
const KEYS: [&str; 5] = [DARK, ICONS, POINTER, POINTER_SIZE, FONT];

const FOLDERS: [&str; 2] = [GTK_4, GTK_3];

fn keys_of(folder: &str) -> impl Iterator<Item = &'static str> {
    KEYS.into_iter().chain((folder == GTK_3).then_some(THEME_NAME))
}

pub fn write(told: &Own, light: bool) {
    if super::flatpak_on::installed() {
        write_in(&config_home(), told, light);
    }
}

fn write_in(config: &Path, told: &Own, light: bool) {
    for folder in FOLDERS {
        // A login has nobody to tell: what cannot be written is tried again at the next change.
        let _ = write_file(&config.join(folder).join(INI), folder, told, light);
    }
}

pub(crate) fn write_file(file: &Path, folder: &str, told: &Own, light: bool) -> std::io::Result<()> {
    let mut keys = KeyFile::load_kept(file)?;
    let values = [(DARK, (!light).to_string()), (ICONS, told.icons.clone()), (POINTER, told.pointer.clone()),
                  (POINTER_SIZE, told.pointer_size.to_string()), (FONT, told.font.clone()), (THEME_NAME, "Adwaita".to_string())];
    for (key, value) in values.iter().filter(|(k, _)| keys_of(folder).any(|own| own == *k)) {
        keys.set(GROUP, key, value);
    }
    let text = keys.text();
    if read_small(file).is_ok_and(|now| now == text) {
        return Ok(());
    }
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    write_text(file, &text)
}

pub fn dark_for_box(files: &Path, to: &Path, light: bool) -> std::io::Result<bool> {
    let own = |root: &Path| ["etc", "usr/share"].iter().any(|at| std::fs::symlink_metadata(root.join(at).join(GTK_3).join(INI)).is_ok());
    if light || own(files) || own(Path::new("/")) {
        return Ok(false);
    }
    std::fs::create_dir_all(to.join(GTK_3))?;
    write_text(&to.join(GTK_3).join(INI), &format!("[{GROUP}]\n{DARK}=true\n")).map(|()| true)
}

pub fn remove_ours() {
    if !super::flatpak_on::installed() {
        remove_ours_in(&config_home());
    }
}

fn remove_ours_in(config: &Path) {
    for folder in FOLDERS {
        let dir = config.join(folder);
        if !std::fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
            continue;
        }
        change(&dir.join(INI), |text| without_lines(text, |l| l.split_once('=').is_some_and(|(k, _)| keys_of(folder).any(|own| own == k.trim()))));
        change(&dir.join("gtk.css"), |text| without_lines(text, |l| l.trim() == app_theme::IMPORT));
        change(&dir.join(app_theme::FILE), |text| if app_theme::is_ours(text) { String::new() } else { text.to_string() });
        let _ = std::fs::remove_dir(&dir);
    }
}

fn change(file: &Path, to: impl FnOnce(&str) -> String) {
    if !std::fs::symlink_metadata(file).is_ok_and(|m| m.is_file()) {
        return;
    }
    let Ok(text) = read_small(file) else { return };
    let new = to(&text);
    if new == text {
        return;
    }
    let _ = if nothing_left(&new) { std::fs::remove_file(file) } else { write_text(file, &new) };
}

fn without_lines(text: &str, gone: impl Fn(&str) -> bool) -> String {
    if !text.lines().any(&gone) {
        return text.to_string();
    }
    text.lines().filter(|l| !gone(l)).flat_map(|l| [l, "\n"]).collect()
}

fn nothing_left(text: &str) -> bool {
    text.lines().all(|l| l.trim().is_empty() || l.trim().starts_with('[') && l.trim().ends_with(']'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::flatpak_on::with;
    use std::path::PathBuf;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("trindle-gtk-look-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn told() -> Own {
        Own { font: "Inter 12".into(), icons: "Trindle".into(), pointer: "Big".into(), pointer_size: 32 }
    }

    fn put(config: &Path, name: &str, text: &str) -> PathBuf {
        let file = config.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, text).unwrap();
        file
    }

    fn all_files(config: &Path) -> Vec<PathBuf> {
        let mut found = crate::common::scratch_home::files_under(config);
        found.sort();
        found
    }

    #[test]
    fn a_box_is_told_of_a_dark_desktop_and_a_program_s_own_settings_stand() {
        let at = scratch("box");
        let (files, to) = (at.join("files"), at.join("to"));
        assert!(!dark_for_box(&files, &to, true).unwrap() && !to.exists(), "a light desktop");
        assert!(dark_for_box(&files, &to, false).unwrap());
        assert_eq!(std::fs::read_to_string(to.join("gtk-3.0/settings.ini")).unwrap(), "[Settings]\ngtk-application-prefer-dark-theme=true\n");
        assert_eq!(all_files(&to).len(), 1, "nothing for GTK 4");
        std::fs::remove_dir_all(&to).unwrap();
        for own in ["etc/gtk-3.0/settings.ini", "usr/share/gtk-3.0/settings.ini"] {
            let own = put(&files, own, "[Settings]\n");
            assert!(!dark_for_box(&files, &to, false).unwrap() && !to.exists(), "{}", own.display());
            std::fs::remove_file(own).unwrap();
        }
        let _ = std::fs::remove_dir_all(&at);
    }

    #[test]
    fn the_files_are_written_with_the_look_and_other_programs_lines_stay() {
        let config = scratch("write");
        put(&config, "gtk-3.0/settings.ini", "[Settings]\ngtk-enable-animations=false\ngtk-font-name=Old 9\n");
        write_in(&config, &told(), true);
        let three = std::fs::read_to_string(config.join("gtk-3.0/settings.ini")).unwrap();
        for line in ["gtk-enable-animations=false", "gtk-font-name=Inter 12", "gtk-icon-theme-name=Trindle", "gtk-cursor-theme-name=Big",
                     "gtk-cursor-theme-size=32", "gtk-application-prefer-dark-theme=false", "gtk-theme-name=Adwaita"] {
            assert!(three.lines().any(|l| l == line), "{line} in {three}");
        }
        let four = std::fs::read_to_string(config.join("gtk-4.0/settings.ini")).unwrap();
        assert!(four.contains("gtk-font-name=Inter 12\n") && !four.contains(THEME_NAME), "{four}");
        write_in(&config, &told(), false);
        assert!(std::fs::read_to_string(config.join("gtk-4.0/settings.ini")).unwrap().contains("prefer-dark-theme=true\n"));
        let _ = std::fs::remove_dir_all(&config);
    }

    #[test]
    fn a_file_that_cannot_be_read_is_left_alone() {
        let config = scratch("unreadable");
        let file = put(&config, "gtk-4.0/settings.ini", "");
        std::fs::write(&file, [0xff, 0xfe, 0x00]).unwrap();
        write_in(&config, &told(), true);
        assert_eq!(std::fs::read(&file).unwrap(), [0xff, 0xfe, 0x00]);
        let _ = std::fs::remove_dir_all(&config);
    }

    #[test]
    fn only_trindles_own_lines_and_files_are_taken_away() {
        let config = scratch("remove");
        let mine = "[Settings]\ngtk-application-prefer-dark-theme=true\ngtk-theme-name=Adwaita\ngtk-icon-theme-name=Trindle\ngtk-cursor-theme-name=Big\n\
                    gtk-cursor-theme-size=32\ngtk-font-name=Inter 12\n";
        let four = mine.replace("gtk-theme-name=Adwaita\n", "");
        put(&config, "gtk-4.0/settings.ini", &format!("{four}gtk-enable-animations=false\n"));
        put(&config, "gtk-3.0/settings.ini", mine);
        put(&config, "gtk-3.0/bookmarks", "file:///home/john/Work Work\n");
        let css = "/* Trindle's colours, written by Trindle whenever the look changes in\n   Settings. Anything of your own belongs in gtk.css, which is left alone. */\n@define-color a b;\n";
        put(&config, "gtk-4.0/trindle.css", css);
        put(&config, "gtk-3.0/trindle.css", "/* the person's own */\n");
        put(&config, "gtk-4.0/gtk.css", &format!("{}\nwindow {{ color: red; }}\n", app_theme::IMPORT));
        put(&config, "gtk-3.0/gtk.css", &format!("{}\n", app_theme::IMPORT));
        remove_ours_in(&config);
        let read = |f: &str| std::fs::read_to_string(config.join(f)).unwrap();
        assert_eq!(read("gtk-4.0/settings.ini"), "[Settings]\ngtk-enable-animations=false\n", "another program's line, and only that, stays");
        assert_eq!(read("gtk-4.0/gtk.css"), "window { color: red; }\n");
        assert_eq!(read("gtk-3.0/trindle.css"), "/* the person's own */\n", "a file Trindle did not write was removed");
        assert_eq!(read("gtk-3.0/bookmarks"), "file:///home/john/Work Work\n");
        let left: Vec<String> = all_files(&config).iter().map(|f| f.strip_prefix(&config).unwrap().display().to_string()).collect();
        assert_eq!(left, ["gtk-3.0/bookmarks", "gtk-3.0/trindle.css", "gtk-4.0/gtk.css", "gtk-4.0/settings.ini"]);
        remove_ours_in(&config);
        assert_eq!(all_files(&config).len(), 4);
        let _ = std::fs::remove_dir_all(&config);
    }

    #[test]
    fn a_link_is_never_followed_out_of_the_config_folder() {
        let (config, outside) = (scratch("links"), scratch("links-outside"));
        let kept = put(&outside, "settings.ini", "[Settings]\ngtk-font-name=Inter 12\n");
        let linked = put(&outside, "trindle.css", "/* Trindle's colours, written by Trindle whenever the look changes in\n   Settings. Anything of your own belongs in gtk.css, which is left alone. */\n");
        std::fs::create_dir_all(config.join(GTK_4)).unwrap();
        std::os::unix::fs::symlink(&kept, config.join("gtk-4.0/settings.ini")).unwrap();
        std::os::unix::fs::symlink(&linked, config.join("gtk-4.0/trindle.css")).unwrap();
        std::os::unix::fs::symlink(&outside, config.join(GTK_3)).unwrap();
        remove_ours_in(&config);
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), "[Settings]\ngtk-font-name=Inter 12\n");
        assert!(linked.exists() && config.join("gtk-4.0/settings.ini").is_symlink());
        let _ = std::fs::remove_dir_all(&config);
        let _ = std::fs::remove_dir_all(&outside);
    }

    #[test]
    fn without_flatpak_nothing_is_written_and_what_was_written_goes_with_it() {
        if let Some(home) = crate::common::scratch_home::inside() {
            let config = home.join("config");
            with(true, || {
                write(&told(), false);
                crate::common::app_theme::write();
            });
            let before = all_files(&config);
            assert!(before.iter().any(|f| f.ends_with("gtk-4.0/settings.ini")) && before.iter().any(|f| f.ends_with("gtk-3.0/trindle.css")), "{before:?}");
            with(false, || {
                write(&told(), true);
                crate::common::app_theme::write();
            });
            assert_eq!(all_files(&config), before, "something was written or taken away with Flatpak off");
            with(true, remove_ours);
            assert_eq!(all_files(&config), before, "files were taken away with Flatpak on");
            with(false, remove_ours);
            assert!(all_files(&config).is_empty(), "{:?}", all_files(&config));
            return;
        }
        crate::common::scratch_home::rerun(module_path!(), "without_flatpak_nothing_is_written_and_what_was_written_goes_with_it");
    }
}
