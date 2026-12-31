//! The catalogue's index.

use std::io::Read;
use std::path::PathBuf;

use super::catalogue::{parse, read_index_or_parse, App};
use super::catalogue_index::{path_in, read, Capped, MOST_APPS, MOST_FILE, MOST_INDEX};

fn folder_for(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("trindle-catalogue-index-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("place")).unwrap();
    dir
}

fn catalogue_text() -> String {
    let one = "<component type=\"desktop-application\">\r\n\t<id>org.example.One</id>\r\n<name>Caf\u{e9} One</name>\
               <summary>Does &amp; things</summary><description><p>First <em>part</em>.</p><ul><li>A</li></ul></description>\
               <developer><name>John Smith</name></developer><project_license>GPL-3.0</project_license>\
               <categories><category>Utility</category><category>Office</category></categories>\
               <keywords><keyword>stuff</keyword></keywords><url type=\"homepage\">https://example.org</url>\
               <icon type=\"cached\" width=\"128\" height=\"128\">org.example.One.png</icon>\
               <screenshots><screenshot><caption>Main</caption><image type=\"thumbnail\" width=\"752\">https://example.org/a.png</image></screenshot></screenshots>\
               <releases><release version=\"2\" timestamp=\"200\"/></releases></component>";
    let two = "<component  type=\"desktop-application\"  ><id>org.example.Two</id><name>Two</name><summary>Second</summary></component>";
    let runtime = "<component type=\"runtime\"><id>org.example.Runtime</id><name>Not an app</name></component>";
    let three = "<component type=\"console-application\">\n  <id>org.example.Three</id>\n  <name>Three \u{1f600}</name>\n</component>";
    format!("<?xml version=\"1.0\"?>\n<components version=\"0.8\">\n  {one}{two}\n{runtime}\n\t{three}</components>\n")
}

fn put(name: &str, text: &str) -> (PathBuf, PathBuf) {
    let dir = folder_for(name);
    let place = dir.join("place");
    std::fs::write(place.join("appstream.xml"), text).unwrap();
    (place, dir)
}

fn shown(a: &App) -> String {
    format!("{} {} {} {:?} {:?} {}", a.id, a.name, a.summary, a.categories, a.icon, a.keywords)
}

#[test]
fn what_is_left_in_the_file_is_read_back_exactly() {
    let (place, dir) = put("rest", &catalogue_text());
    let whole = parse(&place, false).unwrap();
    let light = parse(&place, true).unwrap();
    assert_eq!((whole.len(), light.len()), (3, 3));
    for (id, w) in &whole {
        let l = &light[id];
        assert!(l.rest.is_some() && l.description.is_empty() && l.screenshots.is_empty() && l.developer.is_empty(), "{id} is kept light");
        assert_eq!(shown(l), shown(w), "{id}: what the lists show");
        assert_eq!(format!("{:?}", l.complete()), format!("{w:?}"), "{id}: the page's app is the whole one");
    }
    assert_eq!(light["org.example.One"].complete().description, "First part.\n\n  \u{2022} A");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_second_open_reads_the_index_and_it_holds_the_same_apps() {
    let (place, dir) = put("second", &catalogue_text());
    let first = read_index_or_parse(&place, &dir).unwrap();
    assert!(path_in(&dir).is_file(), "the first open wrote the index");
    let later = read(&place, &dir).expect("the index fits the file");
    assert_eq!(first.len(), later.len());
    for (id, a) in &first {
        assert_eq!(shown(&later[id]), shown(a), "{id}");
        assert_eq!(later[id].complete().description, a.complete().description, "{id}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

fn long_ago(file: &std::path::Path) {
    let when = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000 + std::fs::metadata(file).unwrap().len() % 1000);
    std::fs::File::options().write(true).open(file).unwrap().set_modified(when).unwrap();
}

#[test]
fn an_index_of_an_older_file_is_rebuilt_not_used() {
    let (place, dir) = put("stale", &catalogue_text());
    read_index_or_parse(&place, &dir).unwrap();
    let changed = catalogue_text().replace("Three", "Trois");
    std::fs::write(place.join("appstream.xml"), &changed).unwrap();
    long_ago(&place.join("appstream.xml"));
    assert!(read(&place, &dir).is_none(), "the stale index is not read");
    let now = read_index_or_parse(&place, &dir).unwrap();
    assert!(now["org.example.Trois"].name.starts_with("Trois"));
    assert!(read(&place, &dir).is_some(), "and a fresh one stands in its place");
    let more = changed.replace("</components>", "<component type=\"desktop-application\"><id>a.b.C</id></component></components>");
    std::fs::write(place.join("appstream.xml"), more).unwrap();
    assert!(read(&place, &dir).is_none());
    assert_eq!(read_index_or_parse(&place, &dir).unwrap().len(), 4);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_damaged_index_is_rebuilt_not_trusted() {
    let (place, dir) = put("damaged", &catalogue_text());
    std::fs::create_dir_all(place.join("icons/128x128")).unwrap();
    std::fs::write(place.join("icons/128x128/org.example.One.png"), b"x").unwrap();
    read_index_or_parse(&place, &dir).unwrap();
    let good = std::fs::read_to_string(path_in(&dir)).unwrap();
    let lines: Vec<&str> = good.lines().collect();
    let size = std::fs::metadata(place.join("appstream.xml")).unwrap().len();
    let first_app = lines[1].rsplitn(3, '\t').last().unwrap().to_string();
    let broken: Vec<(&str, Vec<u8>)> = vec![
        ("empty", Vec::new()),
        ("garbage", b"\xff\xfe not an index \x00".to_vec()),
        ("cut short", good.as_bytes()[..good.len() / 2].to_vec()),
        ("no apps listed", format!("{}\n", lines[0]).into_bytes()),
        ("count too high", good.replacen(&format!("\t{}\n", lines.len() - 1), "\t99\n", 1).into_bytes()),
        ("another version", good.replacen("index 1", "index 2", 1).into_bytes()),
        ("another place", good.replacen("/place", "/elsewhere", 1).into_bytes()),
        ("a field short", good.replacen("\t", " ", 2).into_bytes()),
        ("an icon that leaves its folder", good.replace("\t128x128\t", "\t128x128\t../../x").into_bytes()),
        ("an icon of an odd size", good.replace("\t128x128\t", "\t1x1\t").into_bytes()),
        ("a part beyond the file", format!("{}\n{first_app}\t{size}\t10\n", lines[0]).into_bytes()),
        ("a part of no length", format!("{}\n{first_app}\t0\t0\n", lines[0]).into_bytes()),
        ("an app with no id", good.replacen('\n', "\n\t", 1).into_bytes()),
    ];
    for (what, bytes) in broken {
        std::fs::write(path_in(&dir), &bytes).unwrap();
        assert!(read(&place, &dir).is_none(), "{what} is not read");
        let apps = read_index_or_parse(&place, &dir).unwrap_or_else(|e| panic!("{what}: {e}"));
        assert_eq!(apps.len(), 3, "{what}: the file is read again");
        assert_eq!(read(&place, &dir).map(|a| a.len()), Some(3), "{what}: and the index is made good");
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_index_or_a_catalogue_over_its_size_is_refused() {
    let (place, dir) = put("big", &catalogue_text());
    read_index_or_parse(&place, &dir).unwrap();
    let mut text = std::fs::read(path_in(&dir)).unwrap();
    text.resize(MOST_INDEX as usize + 1, b'\n');
    std::fs::write(path_in(&dir), &text).unwrap();
    assert!(read(&place, &dir).is_none());
    assert_eq!(read_index_or_parse(&place, &dir).unwrap().len(), 3);
    let (huge, huge_dir) = put("huge", "");
    std::fs::File::options().write(true).open(huge.join("appstream.xml")).unwrap().set_len(MOST_FILE + 1).unwrap();
    assert!(parse(&huge, true).is_err());
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_dir_all(huge_dir);
}

#[test]
fn the_capped_reader_stops_at_its_cap_and_only_past_it() {
    let mut out = Vec::new();
    assert_eq!(Capped { inner: &b"0123456789"[..], left: 10 }.read_to_end(&mut out).unwrap(), 10);
    assert!(Capped { inner: &b"0123456789x"[..], left: 10 }.read_to_end(&mut Vec::new()).is_err());
    assert!(Capped { inner: &b""[..], left: 0 }.read_to_end(&mut Vec::new()).is_ok());
}

#[test]
fn a_catalogue_of_too_many_apps_is_refused() {
    let mut text = String::from("<components>");
    for n in 0..=MOST_APPS {
        text.push_str(&format!("<component type=\"desktop-application\"><id>a.b.C{n}</id></component>"));
    }
    text.push_str("</components>");
    let (place, dir) = put("many", &text);
    assert!(parse(&place, true).is_err());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_page_made_from_a_changed_file_or_a_wrong_place_gets_the_lists_part() {
    let (place, dir) = put("moved", &catalogue_text());
    let light = parse(&place, true).unwrap();
    let app = light["org.example.One"].clone();
    let mut wrong = app.clone();
    wrong.rest.as_mut().unwrap().at += 3;
    assert!(wrong.rest.as_ref().unwrap().read("org.example.One").is_none(), "a place that is not the start of a component");
    let mut other = app.clone();
    other.rest = light["org.example.Two"].rest.clone();
    assert!(other.rest.as_ref().unwrap().read("org.example.One").is_none(), "a part of another app");
    assert_eq!(wrong.complete().name, app.name);
    assert!(wrong.complete().rest.is_none() && wrong.complete().description.is_empty());
    std::fs::write(place.join("appstream.xml"), catalogue_text().replace("First", "Other")).unwrap();
    long_ago(&place.join("appstream.xml"));
    assert!(app.complete().description.is_empty(), "the file changed after the list was read");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
#[ignore = "reads this computer's Flathub catalogue, to print timings"]
fn time_the_catalogue_open() {
    use std::time::Duration;
    let kb = || std::fs::read_to_string("/proc/self/status").unwrap().lines().find(|l| l.starts_with("VmRSS:"))
        .and_then(|l| l.split_whitespace().nth(1)?.parse::<i64>().ok()).unwrap_or(0);
    let ms = |t: Duration| t.as_secs_f64() * 1000.0;
    let real = PathBuf::from(std::env::var("HOME").unwrap()).join(".local/share/flatpak/appstream/flathub/x86_64/active");
    assert!(real.join("appstream.xml.gz").is_file(), "no catalogue here");
    let dir = folder_for("timing");
    let gz_only = dir.join("gz-only");
    std::fs::create_dir_all(&gz_only).unwrap();
    std::fs::copy(real.join("appstream.xml.gz"), gz_only.join("appstream.xml.gz")).unwrap();
    let before = kb();
    let (old, t) = crate::common::test_clock::timed(|| parse(&gz_only, false).unwrap());
    println!("before (gz inflated, every field kept): {:8.1} ms, {} apps, {} MB more in use", ms(t), old.len(), (kb() - before) / 1024);
    drop(old);
    let into = dir.join("index");
    let before = kb();
    let (first, t) = crate::common::test_clock::timed(|| read_index_or_parse(&real, &into).unwrap());
    println!("first open, no index (plain file, lists' part kept, index written): {:8.1} ms, {} MB more in use", ms(t), (kb() - before) / 1024);
    let index_size = std::fs::metadata(path_in(&into)).unwrap().len();
    drop(first);
    let before = kb();
    let (later, t) = crate::common::test_clock::timed(|| read_index_or_parse(&real, &into).unwrap());
    println!("later open (index of {} KB): {:8.1} ms, {} apps, {} MB more in use", index_size / 1024, ms(t), later.len(), (kb() - before) / 1024);
    let (page, t) = crate::common::test_clock::timed(|| later.get("org.mozilla.firefox").or_else(|| later.values().next()).unwrap().complete());
    println!("one app's page ({}): {:8.3} ms, {} words of description", page.id, ms(t), page.description.split_whitespace().count());
    let _ = std::fs::remove_dir_all(dir);
}
