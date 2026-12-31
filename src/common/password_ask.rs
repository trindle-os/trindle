//! The administrator's password, asked every time before the few switches that hand a program the person's own standing.

use crate::toolkit::t;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guard {
    ScreenReader,
    OnScreenKeyboard,
    MadeInput,
    Pair,
    Forget,
    Visible,
    Control,
    Capture,
    AiShare,
}

pub const GUARDED: [Guard; 9] = [
    Guard::ScreenReader,
    Guard::OnScreenKeyboard,
    Guard::MadeInput,
    Guard::Pair,
    Guard::Forget,
    Guard::Visible,
    Guard::Control,
    Guard::Capture,
    Guard::AiShare,
];

pub const STEP: &str = "ask";
pub const ACTION: &str = concat!("org.", "trindle", ".admin.ask");

const MOST_SHOWN: usize = 64;

const LONGEST_DEVICE_NAME: usize = 248;

impl Guard {
    pub fn word(self) -> &'static str {
        match self {
            Guard::ScreenReader => "screen-reader",
            Guard::OnScreenKeyboard => "keyboard",
            Guard::MadeInput => "made-input",
            Guard::Pair => "pair",
            Guard::Forget => "forget",
            Guard::Visible => "visible",
            Guard::Control => "control",
            Guard::Capture => "capture",
            Guard::AiShare => "ai-share",
        }
    }

    fn names_a_thing(self) -> bool {
        matches!(self, Guard::MadeInput | Guard::Pair | Guard::Forget | Guard::Control | Guard::Capture | Guard::AiShare)
    }

    pub fn title(self, thing: &str) -> Option<String> {
        if self.names_a_thing() == thing.is_empty() {
            return None;
        }
        use trindle_shared::hands_record::{address, made_id};
        if self == Guard::Pair {
            let (at, kind, name) = pair_parts(thing)?;
            let shown = named_shown(&pairing(&at, &name), address)?;
            return Some(match kind {
                "keyboard" => t!("polkit-ask-pair-keyboard", name = shown.as_str()),
                "mouse" => t!("polkit-ask-pair-mouse", name = shown.as_str()),
                _ => t!("polkit-ask-pair", name = shown.as_str()),
            });
        }
        let shown = match self {
            Guard::Forget => named_shown(thing, address)?,
            Guard::MadeInput => named_shown(thing, made_id)?,
            _ if plain(thing) => thing.to_string(),
            _ => return None,
        };
        let thing = shown.as_str();
        Some(match self {
            Guard::ScreenReader => t!("polkit-ask-screen-reader").to_string(),
            Guard::OnScreenKeyboard => t!("polkit-ask-keyboard").to_string(),
            Guard::MadeInput => t!("polkit-ask-made-input", name = thing),
            Guard::Pair | Guard::Forget => t!("polkit-ask-forget", name = thing),
            Guard::Visible => t!("polkit-ask-visible").to_string(),
            Guard::Control => t!("polkit-ask-control", name = thing),
            Guard::Capture => t!("polkit-ask-capture", name = thing),
            Guard::AiShare => t!("polkit-ask-ai-share", name = thing),
        })
    }

    pub fn of(word: &str) -> Option<Guard> {
        GUARDED.into_iter().find(|g| g.word() == word)
    }

    pub fn mark(self, thing: &str) -> Option<(&'static str, Option<String>)> {
        use trindle_shared::hands_record::{made_id, DEVICE, ON_SCREEN_KEYBOARD, SCREEN_READER};
        match self {
            Guard::ScreenReader => Some((SCREEN_READER, None)),
            Guard::OnScreenKeyboard => Some((ON_SCREEN_KEYBOARD, None)),
            Guard::MadeInput => Some((DEVICE, Some(made_id(thing.split(' ').next()?)?))),
            Guard::Pair | Guard::Forget | Guard::Visible | Guard::Control | Guard::Capture | Guard::AiShare => None,
        }
    }
}

pub fn pairing(address: &str, name: &str) -> String {
    let name: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let name = name.trim();
    if name.is_empty() || name.eq_ignore_ascii_case(address) { address.to_string() } else { format!("{address} {name}") }
}

pub fn pair_thing(address: &str, kind: &str, name: &str) -> String {
    match pairing(address, name).split_once(' ') {
        Some((at, name)) => format!("{at} {kind} {name}"),
        None => format!("{address} {kind}"),
    }
}

pub fn pair_parts(thing: &str) -> Option<(String, &'static str, String)> {
    let mut words = thing.splitn(3, ' ');
    let at = trindle_shared::hands_record::address(words.next()?)?;
    let word = words.next()?;
    let kind = KINDS.into_iter().find(|k| *k == word)?;
    let name = words.next().unwrap_or("");
    (pairing(&at, name) == if name.is_empty() { at.clone() } else { format!("{at} {name}") }).then(|| (at, kind, name.to_string()))
}

const KINDS: [&str; 3] = ["keyboard", "mouse", "device"];

pub fn kind_of(icon: &str, class: u32) -> &'static str {
    match icon {
        "input-keyboard" => "keyboard",
        "input-mouse" | "input-tablet" => "mouse",
        _ if (class >> 8) & 0x1f == 0x05 && class & 0x40 != 0 => "keyboard",
        _ if (class >> 8) & 0x1f == 0x05 && class & 0x80 != 0 => "mouse",
        _ => "device",
    }
}

fn named_shown(thing: &str, first: fn(&str) -> Option<String>) -> Option<String> {
    let (at, name) = thing.split_once(' ').unwrap_or((thing, ""));
    let at = first(at)?;
    if name.chars().count() > LONGEST_DEVICE_NAME || name.chars().any(char::is_control) || (thing.contains(' ') && name.trim().is_empty()) {
        return None;
    }
    if name.is_empty() {
        return Some(at);
    }
    let room = MOST_SHOWN - at.len() - " ()".len();
    let name = if name.chars().count() <= room { name.to_string() } else { format!("{}\u{2026}", name.chars().take(room - 1).collect::<String>()) };
    Some(format!("{at} ({name})"))
}

fn plain(thing: &str) -> bool {
    thing.chars().count() <= MOST_SHOWN && !thing.chars().any(char::is_control)
}

pub fn shown(thing: &str) -> String {
    let one_line: String = thing.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    if one_line.chars().count() <= MOST_SHOWN {
        return one_line;
    }
    let mut cut: String = one_line.chars().take(MOST_SHOWN - 1).collect();
    cut.push('\u{2026}');
    cut
}

pub fn shown_path(path: &str) -> String {
    let one_line: Vec<char> = path.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    if one_line.len() <= MOST_SHOWN {
        return one_line.into_iter().collect();
    }
    let end = (MOST_SHOWN - 1) * 2 / 3;
    let start = MOST_SHOWN - 1 - end;
    let mut cut: String = one_line[..start].iter().collect();
    cut.push('\u{2026}');
    cut.extend(&one_line[one_line.len() - end..]);
    cut
}

pub struct Given(());

pub fn helper_step(args: &[String]) -> Result<Guard, String> {
    let (word, thing) = match args {
        [word] => (word, ""),
        [word, thing] => (word, thing.as_str()),
        _ => return Err("usage: trindle-admin ask ACT [THING]".into()),
    };
    match Guard::of(word).filter(|g| g.title(thing).is_some()) {
        Some(g) => Ok(g),
        None => Err("usage: trindle-admin ask ACT [THING]".into()),
    }
}

pub fn ask(g: Guard, thing: &str) -> Result<Given, String> {
    if !GUARDED.contains(&g) {
        return Ok(Given(()));
    }
    if g.title(thing).is_none() {
        return Err(said(crate::common::refused::not_done(crate::common::refused::Refused::Unclear)));
    }
    asked(g, thing).map(|()| Given(()))
}

pub fn ask_then(g: Guard, thing: &str, done: impl FnOnce(Result<Given, String>) + 'static) {
    #[cfg(test)]
    if HELD.with(std::cell::Cell::get) {
        let thing = thing.to_string();
        WAITING.with(|w| w.borrow_mut().push(Box::new(move || done(ask(g, &thing)))));
        return;
    }
    if cfg!(test) || !GUARDED.contains(&g) {
        return done(ask(g, thing));
    }
    let thing = thing.to_string();
    crate::common::run::on_thread(move || ask(g, &thing), done);
}

#[cfg(not(test))]
fn asked(g: Guard, thing: &str) -> Result<(), String> {
    use crate::common::run;
    let mut argv = vec![crate::common::system_programs::PKEXEC.to_string(), run::admin_helper(), STEP.into(), g.word().into()];
    if !thing.is_empty() {
        argv.push(thing.into());
    }
    let (ok, _, err) = run::captured(&argv, None);
    if ok { Ok(()) } else { Err(said(run::admin_error(&err))) }
}

pub fn said(why: String) -> String {
    if crate::common::refused::closed_box(&why) { t!("polkit-ask-not-given").to_string() } else { why }
}

#[cfg(test)]
fn asked(g: Guard, thing: &str) -> Result<(), String> {
    ASKED.with(|a| a.borrow_mut().push((g, thing.to_string())));
    if !ANSWER.with(std::cell::Cell::get) {
        return Err(said(crate::common::refused::not_done(crate::common::refused::Refused::Cancelled)));
    }
    if let Some((what, id)) = g.mark(thing) {
        let _ = crate::common::own_helpers_set::kept(what, id.as_deref(), true);
    }
    Ok(())
}

#[cfg(test)]
thread_local! {
    static ASKED: std::cell::RefCell<Vec<(Guard, String)>> = const { std::cell::RefCell::new(Vec::new()) };
    static ANSWER: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    static HELD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    #[allow(clippy::type_complexity)]
    static WAITING: std::cell::RefCell<Vec<Box<dyn FnOnce()>>> = std::cell::RefCell::new(Vec::new());
}

#[cfg(test)]
pub fn held<T>(f: impl FnOnce() -> T) -> T {
    HELD.with(|h| h.set(true));
    let out = f();
    HELD.with(|h| h.set(false));
    out
}

#[cfg(test)]
pub fn answered(given: bool) -> Vec<(Guard, String)> {
    answer(given);
    asked_since();
    for done in WAITING.with(|w| std::mem::take(&mut *w.borrow_mut())) {
        done();
    }
    answer(true);
    asked_since()
}

#[cfg(test)]
fn answer(given: bool) {
    ANSWER.with(|a| a.set(given));
}

#[cfg(test)]
pub fn answer_now() -> bool {
    ANSWER.with(std::cell::Cell::get)
}

#[cfg(test)]
pub fn asked_since() -> Vec<(Guard, String)> {
    ASKED.with(|a| std::mem::take(&mut *a.borrow_mut()))
}

#[cfg(test)]
pub fn asked_any() -> bool {
    ASKED.with(|a| !a.borrow().is_empty())
}

#[cfg(test)]
pub fn given<T>(f: impl FnOnce() -> T) -> (T, Vec<(Guard, String)>) {
    answer(true);
    asked_since();
    let out = f();
    (out, asked_since())
}

#[cfg(test)]
pub fn refused<T>(f: impl FnOnce() -> T) -> (T, Vec<(Guard, String)>) {
    answer(false);
    asked_since();
    let out = f();
    answer(true);
    (out, asked_since())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::shipped_policy::{actions, rule_ids, POLICY, RULES};

    #[test]
    fn the_ask_keeps_no_answer_and_no_rule_lets_it_through() {
        let all = actions(POLICY);
        let own = all.iter().find(|a| a.id == ACTION).expect("the ask's own action");
        assert_eq!(own.step.as_deref(), Some(STEP));
        assert_eq!((own.allow_any.as_str(), own.allow_inactive.as_str(), own.allow_active.as_str()), ("no", "no", "auth_admin"));
        assert!(!rule_ids(RULES).contains(&own.id), "a rule answers the ask");
        assert!(!RULES.contains("admin.ask") && !RULES.contains("\" ask"), "a rule names the ask");
        assert!(all.iter().filter(|a| a.step.as_deref() == Some(STEP)).count() == 1);
        assert!(all.iter().all(|a| a.allow_active != "auth_admin_keep"), "an answer is kept for minutes");
    }

    #[test]
    fn taking_a_mark_away_asks_nothing_and_only_the_ask_puts_one_in() {
        let line = RULES.lines().find(|l| l.contains("trindle-admin hands-drop (")).expect("the rule for taking a mark away");
        for g in GUARDED {
            let thing = match g { Guard::MadeInput => "0fac:0ade", _ => "x" };
            if let Some((word, _)) = g.mark(thing) {
                assert!(trindle_shared::hands_record::DROPPED_FREELY.contains(&word) && line.contains(word), "{g:?}");
            }
        }
        assert!(!line.contains("clicking-helper") && !line.contains("control") && !RULES.contains("hands-keep"), "{line}");
    }

    #[test]
    fn every_act_names_itself_and_its_thing_and_the_helper_takes_no_other() {
        for g in GUARDED {
            let pair = pair_thing("AA:BB:CC:DD:EE:FF", "keyboard", "Example One");
            let forget = pairing("AA:BB:CC:DD:EE:FF", "Example One");
            let made = pairing("0FAC:0ADE", "Example One");
            let thing = match g {
                Guard::Pair => pair.as_str(),
                Guard::Forget => forget.as_str(),
                Guard::MadeInput => made.as_str(),
                _ if g.names_a_thing() => "Example One",
                _ => "",
            };
            assert_eq!(Guard::of(g.word()), Some(g));
            let title = g.title(thing).unwrap_or_else(|| panic!("{g:?}"));
            assert!(!title.starts_with("polkit-") && title.contains("Example One") == g.names_a_thing(), "{g:?}: {title}");
            let args: Vec<String> = [g.word(), thing].iter().filter(|a| !a.is_empty()).map(|a| a.to_string()).collect();
            assert!(helper_step(&args).is_ok(), "{g:?}");
            let shown = crate::common::admin_words::said(STEP, &args).unwrap_or_else(|| panic!("{g:?} has no words for its box"));
            assert_eq!(shown, title, "the box says another act than the one asked");
            let wrong = if g.names_a_thing() { vec![g.word().to_string()] } else { vec![g.word().to_string(), "Example One".into()] };
            assert!(helper_step(&wrong).is_err() && ask(g, wrong.get(1).map_or("", String::as_str)).is_err(), "{g:?} {wrong:?}");
        }
        let long = "x".repeat(MOST_SHOWN + 1);
        for bad in [vec![], vec!["pair".to_string(), "a\nb".into()], vec!["pair".into(), long.clone()], vec!["delete".into()], vec!["".into()],
                    vec!["pair".into(), "a".into(), "b".into()]] {
            assert!(helper_step(&bad).is_err(), "{bad:?}");
        }
        assert_eq!(shown(&long).chars().count(), MOST_SHOWN);
        assert!(helper_step(&["made-input".into(), format!("0fac:0ade {}", shown(&long))]).is_ok() && shown("a\tb") == "a b");
        assert!(helper_step(&["pair".into(), "Keyboard".into()]).is_err(), "a pairing named no address");
        assert!(helper_step(&["made-input".into(), "keyd virtual keyboard".into()]).is_err(), "a made device was named by its name");
        assert_eq!(Guard::MadeInput.mark("0fac:0ade keyd virtual keyboard"), Some(("device", Some("0FAC:0ADE".to_string()))));
        assert_eq!(Guard::MadeInput.mark("keyd virtual keyboard"), None);
    }

    #[test]
    fn a_pairing_names_the_kind_and_name_bluez_has() {
        assert_eq!(kind_of("input-keyboard", 0), "keyboard");
        assert_eq!(kind_of("input-mouse", 0x2540), "mouse");
        assert_eq!(kind_of("input-tablet", 0), "mouse");
        assert_eq!(kind_of("", 0x2540), "keyboard", "a keyboard's class");
        assert_eq!(kind_of("", 0x2580), "mouse", "a pointer's class");
        assert_eq!(kind_of("", 0x25c0), "keyboard", "a keyboard with a pointer");
        assert_eq!(kind_of("audio-headset", 0x240404), "device");
        assert_eq!(kind_of("", 0x0140), "device", "a computer's class with the keyboard bit");
        let keyboard = pair_thing("aa:bb:cc:dd:ee:ff", "keyboard", " Example One ");
        assert_eq!(keyboard, "aa:bb:cc:dd:ee:ff keyboard Example One");
        assert_eq!(pair_parts(&keyboard), Some(("AA:BB:CC:DD:EE:FF".to_string(), "keyboard", "Example One".to_string())));
        assert_eq!(Guard::Pair.title(&keyboard).unwrap(), t!("polkit-ask-pair-keyboard", name = "AA:BB:CC:DD:EE:FF (Example One)"));
        let mouse = pair_thing("AA:BB:CC:DD:EE:FF", "mouse", "");
        assert_eq!(Guard::Pair.title(&mouse).unwrap(), t!("polkit-ask-pair-mouse", name = "AA:BB:CC:DD:EE:FF"));
        for bad in ["AA:BB:CC:DD:EE:FF Example One", "AA:BB:CC:DD:EE:FF printer Example", "AA:BB:CC:DD:EE:FF keyboard  Example", "keyboard AA:BB:CC:DD:EE:FF"] {
            assert!(pair_parts(bad).is_none() && Guard::Pair.title(bad).is_none() && helper_step(&["pair".into(), bad.into()]).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_long_name_never_hides_the_address_and_a_path_keeps_its_end() {
        let fake = format!("Keyboard (11:22:33:44:55:66) {}", "x".repeat(200));
        let thing = pair_thing("aa:bb:cc:dd:ee:ff", "keyboard", &fake);
        let title = Guard::Pair.title(&thing).expect("a long name was refused");
        assert!(title.contains("AA:BB:CC:DD:EE:FF ("), "the address is not shown whole and first: {title}");
        assert!(title.find("AA:BB").unwrap() < title.find("11:22").unwrap_or(usize::MAX), "{title}");
        assert!(title.chars().count() <= MOST_SHOWN + "Pair keyboard ".len(), "{title}");
        assert!(helper_step(&["pair".into(), thing.clone()]).is_ok());
        assert_eq!((Guard::Pair.mark(&thing), Guard::Forget.mark(&thing)), (None, None));
        assert_eq!(Guard::Pair.title(&pair_thing("AA:BB:CC:DD:EE:FF", "device", "")).unwrap(), t!("polkit-ask-pair", name = "AA:BB:CC:DD:EE:FF"));
        assert!(Guard::Pair.title("AA:BB:CC:DD:EE:FF device two\nlines").is_none());
        let path = format!("/home/john/{}/Projects/secret", "deep/".repeat(20));
        let cut = shown_path(&path);
        assert!(cut.chars().count() <= MOST_SHOWN && cut.starts_with("/home/john/") && cut.ends_with("/Projects/secret"), "{cut}");
        assert!(Guard::AiShare.title(&cut).is_some());
        assert!(Guard::MadeInput.title(&"x".repeat(MOST_SHOWN + 1)).is_none());
    }

    #[test]
    fn a_closed_box_refuses_and_says_so() {
        let (r, asked) = refused(|| ask(Guard::Pair, "AA:BB:CC:DD:EE:FF keyboard Example").err());
        assert_eq!(asked, [(Guard::Pair, "AA:BB:CC:DD:EE:FF keyboard Example".to_string())]);
        let r = r.unwrap();
        assert_eq!(r, "Password not given");
        assert!(!crate::common::refused::closed_box(&r), "the rows that keep a closed box quiet would say nothing");
        let wrong = crate::common::refused::not_done(crate::common::refused::Refused::Wrong);
        assert_eq!(said(wrong.clone()), wrong);
        let (r, asked) = given(|| ask(Guard::Visible, "").is_ok());
        assert!(r);
        assert_eq!(asked, [(Guard::Visible, String::new())]);
    }

    const ROUTES: [(Guard, &str, &str, usize); 13] = [
        (Guard::ScreenReader, "settings/panels/appearance/reading.rs", "password_ask::Guard::ScreenReader", 1),
        (Guard::OnScreenKeyboard, "settings/panels/keyboard/devices.rs", "password_ask::Guard::OnScreenKeyboard", 1),
        (Guard::MadeInput, "settings/panels/keyboard/changed_keys.rs", "password_ask::Guard::MadeInput", 1),
        (Guard::Pair, "settings/panels/bluetooth.rs", "ask_then(Guard::Pair,", 1),
        (Guard::Pair, "ring/quick/bluetooth.rs", "password_ask::Guard::Pair", 1),
        (Guard::Forget, "settings/panels/bluetooth.rs", "ask_then(Guard::Forget,", 1),
        (Guard::Visible, "settings/panels/bluetooth.rs", "guarded::<Bluetooth>(kit, Guard::Visible,", 1),
        (Guard::Control, "plugins/permissions.rs", "Guard::Control", 1),
        (Guard::Capture, "plugins/permissions.rs", "Guard::Capture", 1),
        (Guard::AiShare, "store/fence_window.rs", "password_ask::Guard::AiShare", 1),
        (Guard::AiShare, "store/fence_window.rs", "if code >= 10 {", 1),
        (Guard::AiShare, "settings/panels/ai_programs.rs", "password_ask::Guard::AiShare", 1),
        (Guard::AiShare, "store/fence.rs", "password_ask::Guard::AiShare", 1),
    ];

    #[test]
    fn every_place_a_guarded_act_is_done_goes_by_its_ask() {
        let read = |file: &str| std::fs::read_to_string(crate::common::source::path_of(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        for (g, file, needle, n) in ROUTES {
            assert_eq!(read(file).matches(needle).count(), n, "{file} no longer has {n} of {needle} ({g:?})");
        }
        for g in GUARDED {
            assert!(ROUTES.iter().any(|(r, ..)| *r == g), "{g:?} has no place");
        }
        for (file, done, by) in [("admin/bluetooth.rs", "DEVICE, \"Pair\"", "fn pair("), ("admin/hands.rs", "bluetooth::pair(", "fn asked_by("),
                                 ("admin/hands.rs", "bluetooth::forget(", "fn asked_by("), ("admin/hands.rs", "bluetooth::visible(", "fn asked_by("),
                                 ("settings/panels/appearance/reading.rs", "screen_reader::set(", "fn reader_set("),
                                 ("settings/panels/keyboard/devices.rs", "set_keyboard_button(b, true)", "fn button_set("),
                                 ("settings/panels/keyboard/changed_keys.rs", "allow_device(id, on, own)", "fn made_set("),
                                 ("settings/panels/keyboard/devices.rs", "CLICKING_HELPER, None, true), back)", "fn clicker_on_asked("),
                                 ("settings/panels/ai_programs.rs", "fence::share(", "fn share_now("),
                                 ("store/fence.rs", "    share(root, home, path, false, true)", "fn share_asked(")] {
            let text = read(file);
            let at = text.find(done).unwrap_or_else(|| panic!("{file}: {done}"));
            let owner = [text[..at].rfind(" fn "), text[..at].rfind("\nfn ")].into_iter().flatten().max().map(|f| &text[f + 1..]).unwrap_or("");
            assert!(owner.starts_with(by), "{file}: {done} is reached outside {by}");
            assert_eq!(text.matches(done).count(), 1, "{file}: {done} twice");
        }
        let mut files = Vec::new();
        super::super::words_tests::rust_files(&crate::common::source::path_of(""), &mut files);
        for f in files {
            let name = f.to_string_lossy().to_string();
            let text = std::fs::read_to_string(&f).unwrap_or_default();
            let own = name.contains("/admin/bluetooth");
            for call in ["\"RegisterAgent\"", "\"RequestDefaultAgent\"", "\"RemoveDevice\"", "\"CancelPairing\"", ".method(\"Pair\"", ".set(\"Discoverable\"",
                         ".set(\"Powered\"", ".set(\"Trusted\"", ".set(\"Pairable\"", "bluetoothctl\", \"power", "\"bluetoothctl\", \"pair"] {
                assert!(own || !text.contains(call), "{name} asks BlueZ for {call} itself");
            }
        }
    }
}
