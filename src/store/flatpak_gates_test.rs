//! With Flatpak not installed, every caller of it that Apps and the programs beside it have gives its empty answer and starts nothing.

use crate::common::flatpak_on::with;
use crate::common::run::refused;

fn stopped<T>(f: impl FnOnce() -> T) -> (T, u32) {
    let before = refused();
    let out = with(false, f);
    (out, refused() - before)
}

#[test]
fn permissions_and_removal_read_nothing_and_change_nothing() {
    let (apps, n) = stopped(crate::common::access::flatpak_apps);
    assert!(apps.is_empty() && n == 1);
    let (allowed, n) = stopped(|| crate::common::access::flatpak_allowed("org.example.App"));
    assert!(allowed.is_empty() && n == 1);
    let (set, n) = stopped(|| crate::common::access::flatpak_set("org.example.App", "network", true));
    assert_eq!((set, n), (Err(crate::toolkit::t!("common-flatpak-not-installed").to_string()), 1));
    let (running, n) = stopped(|| crate::common::removal::flatpak_running("org.example.App"));
    assert!(!running && n == 1);
}

#[test]
fn steam_and_the_backup_and_a_restore_start_no_flatpak() {
    let (open, n) = stopped(super::steam::running);
    assert!(!open && n == 1);
    let (listed, n) = stopped(super::backup::flatpak_apps);
    assert!(listed.is_empty() && n >= 1);
    let (said, n) = stopped(|| super::flat::run(&["flatpak", "list"]));
    assert!(said.is_err() && n == 1);
    assert!(!with(false, || super::flat::installed("org.example.App")));
}

#[test]
fn the_ring_and_the_updates_page_ask_flatpak_nothing() {
    let ring = crate::ring::plain(&crate::ring::updates::flatpak_args(true));
    let page = crate::store::progress::english(&super::update_page::read::remote_ls_argv("--user", false));
    for argv in [ring, page] {
        assert!(with(false, || crate::common::run::flatpak_off(&argv)), "{argv:?}");
    }
    let heard = std::rc::Rc::new(std::cell::RefCell::new(None));
    let h = heard.clone();
    with(false, || super::update_page::read::asked_in_both(false, move |ok, out| *h.borrow_mut() = Some((ok, out))));
    assert_eq!(*heard.borrow(), Some((true, String::new())), "nothing waiting, and no failure to say");
}
