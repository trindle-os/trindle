use super::*;
use crate::common::flatpak_on::with;

fn store() -> Store {
    let events = crate::toolkit::event::Loop::new();
    let asks = events.post(|_: crate::store::Do| {});
    Store::new(&events, asks, None)
}

fn says(n: &Node<Msg>, words: &str) -> bool {
    n.said().iter().any(|w| w.contains(words))
}

fn tips(n: &Node<Msg>) -> Vec<String> {
    n.presses().into_iter().map(|(tip, _, _)| tip).collect()
}

#[test]
fn the_row_shows_whether_flatpak_is_installed_and_asks_before_removing() {
    let mut s = store();
    s.flatpak = false;
    assert!(says(&flatpak_row(&s), t!("store-flatpak-name")));
    assert!(!says(&flatpak_row(&s), t!("store-flatpak-warning")));
    s.flatpak = true;
    assert!(tips(&flatpak_row(&s)).iter().all(|t| t != t!("store-flatpak-remove")), "the switch first, no way to remove yet");
    s.sources.asking = true;
    let row = flatpak_row(&s);
    assert!(says(&row, t!("store-flatpak-warning")), "what would go is said");
    assert!(tips(&row).iter().any(|t| t == t!("store-flatpak-remove")), "{:?}", tips(&row));
    s.flatpak = false;
    assert!(!says(&flatpak_row(&s), t!("store-flatpak-warning")), "nothing to remove when it is off");
}

#[test]
fn with_no_internet_the_switch_says_so_in_red_and_asks_for_no_password() {
    let mut s = store();
    turn_on_if(&mut s, false);
    assert_eq!(s.words.said.get(KEY).map(|(w, t)| (w.as_str(), *t)), Some((t!("store-flatpak-offline"), Tone::Problem)));
    assert!(s.dials.is_empty() && s.working == 0, "nothing started");
}

#[test]
fn the_switch_is_found_on_the_sources_page_and_reads_the_computer_when_the_page_opens() {
    let mut s = store();
    s.sources = crate::store::pages::made_up::sources();
    with(false, || {
        s.select_nav("sources");
        assert!(!s.flatpak && !s.sources.asking);
        assert!(says(&crate::store::pages::sources_page::sources(&s), t!("store-flatpak-name")));
    });
    s.sources.asking = true;
    with(true, || {
        s.select_nav("sources");
        assert!(s.flatpak && !s.sources.asking, "opening the page puts the question away");
    });
}

#[test]
fn flatpak_going_off_lets_go_of_what_was_read_of_it() {
    let mut s = store();
    s.installed.insert("org.example.App".into(), ("user".into(), "1".into()));
    s.updatable.push("org.example.App".into());
    with(false, || s.flatpak_changed());
    assert!(!s.flatpak);
    assert!(s.apps.is_empty() && s.failed.is_none(), "no catalogue and no error line");
}

#[test]
fn with_a_flatpak_app_open_off_says_so_in_red_offers_no_removal_and_starts_nothing() {
    let mut s = store();
    s.flatpak = true;
    let open = ["org.signal.Signal".to_string()];
    ask_with(&mut s, &open);
    assert!(!s.sources.asking);
    assert_eq!(s.words.said.get(KEY).map(|(w, t)| (w.as_str(), *t)), Some((t!("store-flatpak-apps-open"), Tone::Problem)));
    assert!(tips(&flatpak_row(&s)).iter().all(|t| t != t!("store-flatpak-remove")), "no trash button");
    ask_with(&mut s, &[]);
    assert!(s.sources.asking && !s.words.said.contains_key(KEY), "nothing open: the question and the button");
    assert!(tips(&flatpak_row(&s)).iter().any(|t| t == t!("store-flatpak-remove")));
    turn_off_with(&mut s, &open);
    assert!(!s.sources.asking && s.dials.is_empty() && s.working == 0, "an app opened meanwhile: no password asked, nothing started");
    assert!(says(&flatpak_row(&s), t!("store-flatpak-apps-open")) || s.words.said.contains_key(KEY));
}
