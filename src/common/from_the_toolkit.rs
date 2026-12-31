//! Files Trindle keeps as copies of the toolkit's, so a clean clone builds and packages without the toolkit's folder beside it.

use std::path::Path;

const COPIES: [(&str, &str); 2] = [
    ("share/style.css", "share/style.css"),
    ("src/said.rs", "src/said.rs"),
];

const AHEAD: (&str, &str) = ("src/compose/protocols/own_press.xml", "protocols/own_press.xml");

#[derive(Debug, PartialEq)]
struct Message {
    kind: &'static str,
    name: String,
    since: u32,
    ends: bool,
    args: Vec<[String; 3]>,
}

fn wire(xml: &str) -> (u32, Vec<Message>) {
    let of = |tag: &str, name: &str| tag.split(&format!(" {name}=\"")).nth(1).and_then(|rest| rest.split('"').next()).unwrap_or_default().to_string();
    let (mut version, mut all) = (0, Vec::<Message>::new());
    for tag in xml.split('<').skip(1).map(|t| t.split('>').next().unwrap_or_default()) {
        let kind = match tag.split_whitespace().next() {
            Some("interface") => {
                version = of(tag, "version").parse().unwrap();
                continue;
            }
            Some("request") => "request",
            Some("event") => "event",
            Some("arg") => {
                all.last_mut().unwrap().args.push([of(tag, "name"), of(tag, "type"), of(tag, "interface")]);
                continue;
            }
            _ => continue,
        };
        let since = of(tag, "since");
        all.push(Message { kind, name: of(tag, "name"), since: if since.is_empty() { 1 } else { since.parse().unwrap() }, ends: of(tag, "type") == "destructor", args: Vec::new() });
    }
    (version, all)
}

fn ahead(ours: &str, theirs: &str) -> Result<(), String> {
    let ((our_version, ours), (their_version, theirs)) = (wire(ours), wire(theirs));
    if their_version > our_version {
        return Err(format!("the toolkit's version {their_version} is above {our_version}"));
    }
    for kind in ["request", "event"] {
        let (ours, theirs): (Vec<_>, Vec<_>) = (ours.iter().filter(|m| m.kind == kind).collect(), theirs.iter().filter(|m| m.kind == kind).collect());
        for (at, their) in theirs.iter().enumerate() {
            if ours.get(at) != Some(their) {
                return Err(format!("{kind} {at} is not the toolkit's {}", their.name));
            }
        }
        if let Some(added) = ours.iter().skip(theirs.len()).find(|m| m.since <= their_version) {
            return Err(format!("the added {kind} {} is since {}, not above the toolkit's version {their_version}", added.name, added.since));
        }
    }
    Ok(())
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn every_copy_is_the_toolkits_word_for_word() {
    let (here, toolkit) = (crate::common::source::root(), crate::common::source::toolkit_root());
    for (copy, original) in COPIES {
        assert!(read(&here.join(copy)) == read(&toolkit.join(original)),
                "{copy} differs from the toolkit's {original}: copy it again (cp {} {copy})", toolkit.join(original).display());
    }
}

#[test]
fn the_protocol_ahead_of_the_toolkits_keeps_every_number_on_the_wire() {
    let (here, toolkit) = (crate::common::source::root(), crate::common::source::toolkit_root());
    let (ours, theirs) = (read(&here.join(AHEAD.0)), read(&toolkit.join(AHEAD.1)));
    assert!(!wire(&theirs).1.is_empty(), "{} names no request or event", AHEAD.1);
    ahead(&ours, &theirs).unwrap_or_else(|why| panic!("{} no longer fits the toolkit's {}: {why}", AHEAD.0, AHEAD.1));
}

#[test]
fn a_protocol_is_ahead_only_by_what_is_added_after_and_later() {
    let file = |version: u32, body: &str| format!("<protocol><interface name=\"a\" version=\"{version}\">{body}</interface></protocol>");
    let one = "<request name=\"one\"><description summary=\"s\">words</description><arg name=\"n\" type=\"uint\" summary=\"s\"/></request>";
    let told = "<event name=\"told\" since=\"2\"><arg name=\"on\" type=\"object\" interface=\"wl_surface\"/></event>";
    let two = "<request name=\"two\" since=\"3\"/>";
    let theirs = file(2, &format!("{one}{told}"));
    for (ours, fits) in [
        (theirs.clone(), true),
        (file(3, &format!("{one}{told}{two}")), true),
        (file(3, &format!("{}{told}{two}", one.replace("words", "other words").replace("summary=\"s\"/>", "summary=\"t\"/>"))), true),
        (file(1, &format!("{one}{told}")), false),
        (file(3, &format!("{two}{one}{told}")), false),
        (file(3, &format!("{}{told}{two}", one.replace("uint", "int"))), false),
        (file(3, &format!("{}{told}{two}", one.replace("\"n\"", "\"m\""))), false),
        (file(3, &format!("{one}{}{two}", told.replace("wl_surface", "wl_seat"))), false),
        (file(3, &format!("{one}{}{two}", told.replace("since=\"2\"", "since=\"3\""))), false),
        (file(3, &format!("{one}{told}{}", two.replace(" since=\"3\"", ""))), false),
        (file(3, &format!("{one}{told}{}", two.replace("since=\"3\"", "since=\"2\""))), false),
        (file(3, told), false),
    ] {
        assert_eq!(ahead(&ours, &theirs).is_ok(), fits, "{ours}: {:?}", ahead(&ours, &theirs));
    }
}

#[test]
fn the_themes_are_the_toolkits_every_one() {
    let (here, toolkit) = (crate::common::source::root().join("share/themes"), crate::common::source::toolkit_root().join("share/themes"));
    let names = |dir: &Path| {
        let mut all: Vec<String> = std::fs::read_dir(dir).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).collect();
        all.sort();
        all
    };
    assert_eq!(names(&here), names(&toolkit), "share/themes holds other files than the toolkit's: copy them again (cp {}/*.css share/themes/)", toolkit.display());
    for name in names(&toolkit) {
        assert!(read(&here.join(&name)) == read(&toolkit.join(&name)), "share/themes/{name} differs from the toolkit's: copy it again");
    }
}

#[test]
fn the_lock_names_the_commit_cargo_toml_names() {
    let here = crate::common::source::root();
    let manifest = read(&here.join("Cargo.toml"));
    let rev_of = |name: &str| {
        let rev = manifest.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(" = ")?.split("rev = \"").nth(1)?.split('"').next().map(String::from)).unwrap_or_else(|| panic!("Cargo.toml names the commit of {name}"));
        assert_eq!(rev.len(), 40, "a commit in full, not a name that moves");
        rev
    };
    let lock = read(&here.join("Cargo.lock"));
    let patched = std::fs::read_to_string(here.join(".cargo/config.toml")).is_ok_and(|c| c.contains("[patch"));
    let mut seen = std::collections::BTreeSet::new();
    let mut lines = lock.lines();
    while let Some(line) = lines.next() {
        let (repo, rev) = match line {
            "name = \"trindle-toolkit\"" | "name = \"trindle-common\"" => ("trindle-toolkit", rev_of("trindle-toolkit")),
            "name = \"trindle-help\"" => ("trindle-help", rev_of("trindle-help")),
            _ => continue,
        };
        seen.insert(line);
        let source = lines.nth(1).and_then(|l| l.strip_prefix("source = ")).map(|s| s.trim_matches('"').to_string());
        match source {
            Some(s) => assert!(s == format!("git+https://github.com/trindle-os/{repo}?rev={rev}#{rev}"), "Cargo.lock names {s}, not {rev}: run tools/lock.sh"),
            None => assert!(patched, "Cargo.lock holds no source for {line}, so a clean clone's --locked build would fail: run tools/lock.sh"),
        }
    }
    assert_eq!(seen.len(), 3, "the toolkit's two packages and Help are in Cargo.lock");
}
