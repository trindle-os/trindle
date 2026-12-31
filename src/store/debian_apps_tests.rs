//! Tests.

use super::*;
use std::io::Write;

const LIST: &str = "deb.debian.org_debian_dists_trixie_main_dep11_Components-amd64.yml.gz";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("trindle-debian-apps-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn packed(path: &Path, text: &str) {
    let mut gz = flate2::write::GzEncoder::new(std::fs::File::create(path).unwrap(), flate2::Compression::fast());
    gz.write_all(text.as_bytes()).unwrap();
    gz.finish().unwrap();
}

const HEAD: &str = "---\nFile: DEP-11\nVersion: '1.0'\nOrigin: debian-trixie-main\nMediaBaseUrl: https://appstream.debian.org/media/pool\n";

const EDITOR: &str = "---
Type: desktop-application
ID: org.gnome.TextEditor
Package: gnome-text-editor
Name:
  C: Text Editor
  de: Texteditor
Summary:
  C: 'Edit text files, it''s simple'
Description:
  C: >-
    <p>- not a category</p>
Categories:
- GNOME
- Utility
Keywords:
  C:
  - notepad
  de:
  - schreiben
Icon:
  cached:
  - name: gnome-text-editor_org.gnome.TextEditor.png
    width: 48
    height: 48
  - name: gnome-text-editor_org.gnome.TextEditor.png
    width: 64
    height: 64
  stock: org.gnome.TextEditor
Launchable:
  desktop-id:
  - org.gnome.TextEditor.desktop
";

#[test]
fn an_app_is_read_with_its_picture_and_words() {
    let dir = scratch("one");
    let icons = dir.join("icons");
    let at = icons.join("debian-trixie-main/64x64");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("gnome-text-editor_org.gnome.TextEditor.png"), b"png").unwrap();
    packed(&dir.join(LIST), &format!("{HEAD}{EDITOR}"));
    let apps = read_from(&dir, std::slice::from_ref(&icons));
    assert_eq!(apps.len(), 1);
    let a = &apps[0];
    assert_eq!((a.package.as_str(), a.name.as_str(), a.summary.as_str()), ("gnome-text-editor", "Text Editor", "Edit text files, it's simple"));
    assert_eq!(a.categories, ["GNOME", "Utility"]);
    assert_eq!(a.desktop, "org.gnome.TextEditor");
    assert_eq!(a.icon, at.join("gnome-text-editor_org.gnome.TextEditor.png").to_string_lossy());
    assert!(a.matches(&["notepad".into()]) && a.matches(&["text".into(), "editor".into()]));
    assert!(!a.matches(&["schreiben".into()]), "only the English keywords");
    assert_eq!(read_from(&dir, &[]).remove(0).icon, "org.gnome.TextEditor");
}

#[test]
fn only_desktop_apps_apt_could_be_handed_are_kept() {
    let dir = scratch("kept");
    let doc = |kind: &str, package: &str, name: &str| format!("---\nType: {kind}\nPackage: {package}\nName:\n  C: {name}\n");
    let text = [HEAD.to_string(), doc("desktop-application", "good-one", "Good"), doc("addon", "an-addon", "Addon"),
                doc("console-application", "a-tool", "Tool"), doc("desktop-application", "-rf", "Options"),
                doc("desktop-application", "remove-me-", "Trailing"), doc("desktop-application", "Upper", "Upper"),
                doc("desktop-application", "no-name", ""), doc("desktop-application", "good-one", "Again")].concat();
    packed(&dir.join(LIST), &text);
    let apps = read_from(&dir, &[]);
    assert_eq!(apps.iter().map(|a| (a.package.as_str(), a.name.as_str())).collect::<Vec<_>>(), [("good-one", "Good")]);
    assert!(listed(&dir, "good-one"));
    assert!(!listed(&dir, "a-tool") && !listed(&dir, "-rf") && !listed(&dir, "remove-me-") && !listed(&dir, "missing"));
}

#[test]
fn a_hostile_list_is_held_to_its_limits() {
    let dir = scratch("hostile");
    let icons = dir.join("icons");
    std::fs::create_dir_all(icons.join("x/64x64")).unwrap();
    let long = "n".repeat(MOST_LINE * 2);
    let text = format!("---\nOrigin: debian-../x\n---\nType: desktop-application\nPackage: climber\nName:\n  C: {}\nSummary:\n  C: {long}\n\
                        Icon:\n  cached:\n  - name: ../../../etc/passwd\n    width: 64\n  stock: ../evil\nLaunchable:\n  desktop-id:\n  - ../../x.desktop\n",
                       "Z".repeat(MOST_NAME * 3));
    packed(&dir.join(LIST), &text);
    let a = read_from(&dir, std::slice::from_ref(&icons)).remove(0);
    assert_eq!(a.name.chars().count(), MOST_NAME);
    assert_eq!(a.summary, "", "the endless line is not read");
    assert_eq!((a.icon.as_str(), a.desktop.as_str()), ("", ""));
    let big = dir.join("other_dep11_Components-amd64.yml");
    std::fs::File::create(&big).unwrap().set_len(MOST_PACKED + 1).unwrap();
    assert_eq!(read_from(&dir, &[]).len(), 1);
    let elsewhere = scratch("hostile-elsewhere");
    packed(&elsewhere.join("real.yml.gz"), &format!("{HEAD}{EDITOR}"));
    std::os::unix::fs::symlink(elsewhere.join("real.yml.gz"), dir.join("linked_dep11_Components-amd64.yml.gz")).unwrap();
    assert!(read_from(&dir, &[]).iter().all(|a| a.package != "gnome-text-editor"));
}

#[test]
fn no_more_apps_than_the_most_are_kept() {
    let dir = scratch("many");
    let mut text = String::from(HEAD);
    for n in 0..MOST_APPS + 10 {
        text.push_str(&format!("---\nType: desktop-application\nPackage: app{n}\nName:\n  C: App {n}\n"));
    }
    packed(&dir.join(LIST), &text);
    assert_eq!(read_from(&dir, &[]).len(), MOST_APPS);
}

#[test]
fn no_lists_or_a_broken_one_is_no_apps() {
    let dir = scratch("none");
    assert!(read_from(&dir, &[]).is_empty());
    assert!(read_from(&dir.join("missing"), &[]).is_empty());
    std::fs::write(dir.join(LIST), b"not gzip at all").unwrap();
    assert!(read_from(&dir, &[]).is_empty());
}

#[test]
fn the_stamp_moves_only_when_a_list_changes() {
    let dir = scratch("stamp");
    packed(&dir.join(LIST), HEAD);
    let first = stamp(&dir);
    assert_eq!(first, stamp(&dir));
    packed(&dir.join(LIST), &format!("{HEAD}{EDITOR}"));
    assert_ne!(first, stamp(&dir));
    std::fs::write(dir.join("deb.debian.org_debian_dists_trixie_main_binary-amd64_Packages"), b"x").unwrap();
    let now = stamp(&dir);
    assert_eq!(now.len(), 1, "only the DEP-11 lists count");
}

#[test]
fn only_packages_fully_installed_count() {
    let got = installed_in("ii \tgimp\nrc \tvlc\niU \tkrita\nii \t-rf\nii \tinkscape\n");
    assert_eq!(got, ["gimp", "inkscape"].into_iter().map(String::from).collect());
}

#[test]
fn a_list_from_another_source_is_not_debians() {
    let dir = scratch("other-source");
    packed(&dir.join(LIST), &format!("{}{EDITOR}", HEAD.replace("debian-trixie-main", "custom-main")));
    assert!(read_from(&dir, &[]).is_empty());
    assert!(!listed(&dir, "gnome-text-editor"));
}

#[test]
fn a_library_is_never_found_by_a_search_or_listed() {
    let dir = scratch("library");
    let doc = |kind: &str, package: &str, name: &str| {
        let kind = if kind.is_empty() { String::new() } else { format!("Type: {kind}\n") };
        format!("---\n{kind}Package: {package}\nName:\n  C: {name}\nSummary:\n  C: Shared files of {name}\n")
    };
    let text = [HEAD.to_string(), doc("desktop-application", "gtk-notepad", "Notepad"), doc("generic", "libgtk-3-0", "GTK graphical toolkit"),
                doc("", "libssl3", "OpenSSL library"), doc("font", "fonts-dejavu-core", "DejaVu fonts"), doc("codec", "libavcodec61", "Codecs"),
                doc("runtime", "libc6", "C library"), doc("addon", "libgtk-3-common", "GTK add-on")].concat();
    packed(&dir.join(LIST), &text);
    let apps = read_from(&dir, &[]);
    let found = |word: &str| apps.iter().filter(|a| a.matches(&[word.to_string()])).map(|a| a.package.as_str()).collect::<Vec<_>>();
    assert_eq!(apps.len(), 1);
    for word in ["libgtk-3-0", "libgtk", "libssl3", "gtk", "toolkit", "openssl", "libc6", "libavcodec61", "fonts-dejavu-core", "dejavu"] {
        assert!(found(word).iter().all(|p| *p == "gtk-notepad"), "{word} found a library: {:?}", found(word));
    }
    assert_eq!(found("notepad"), ["gtk-notepad"]);
    for library in ["libgtk-3-0", "libssl3", "libc6", "libavcodec61", "fonts-dejavu-core", "libgtk-3-common"] {
        assert!(!listed(&dir, library), "{library} is offered");
    }
    assert!(listed(&dir, "gtk-notepad"));
}

#[test]
fn the_lists_on_this_computer_give_apps_when_they_are_there() {
    let dir = Path::new(LISTS);
    if files_in(dir).is_empty() {
        return;
    }
    let apps = read_from(dir, &[]);
    assert!(apps.len() > 100, "{} apps", apps.len());
    assert!(!apps.iter().any(|a| ["libgtk-3-0", "libssl3", "libc6"].contains(&a.package.as_str())), "a library is never listed");
}
