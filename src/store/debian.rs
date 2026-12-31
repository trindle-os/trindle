//! Debian's desktop apps in Apps.

use std::collections::HashSet;
use std::path::Path;
use std::rc::Rc;
use std::time::SystemTime;

use crate::common::filling::Dial;
use crate::common::updating::{self, Who};
use crate::toolkit::widget::Tone;
use super::debian_apps::{self, DebianApp, Stamp};
use super::pages::job_rows::{begin, settle};
use super::{boxed, debian_box, updates, Store};
use crate::toolkit::t;

pub const POPULAR: &[&str] = &["firefox-esr", "thunderbird", "libreoffice-writer", "vlc", "gimp", "inkscape", "audacity",
                               "krita", "obs-studio", "kdenlive", "shotcut", "darktable", "blender", "keepassxc"];

#[derive(Default)]
pub(crate) struct Kept {
    pub apps: Rc<Vec<DebianApp>>,
    pub installed: Rc<HashSet<String>>,
    pub boxed: Rc<HashSet<String>>,
    lists: Option<Stamp>,
    marks: Option<Marks>,
    pub(crate) reading: bool,
    pub(crate) fetch: Fetch,
    large: HashSet<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum Fetch {
    #[default]
    Unasked,
    Fetching,
    Done,
    Failed(String),
}

const FETCH_LIMIT: std::time::Duration = std::time::Duration::from_secs(180);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Marks {
    dpkg: Option<SystemTime>,
    boxes: Option<SystemTime>,
}

struct Seen {
    apps: Option<Vec<DebianApp>>,
    installed: HashSet<String>,
    boxed: HashSet<String>,
}

type Read = Option<Seen>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Has {
    No,
    Box,
    Everyone,
}

pub(crate) fn key_of(package: &str) -> String {
    format!("debian:{package}")
}

pub(super) fn fill_empty_lists(s: &mut Store) {
    fill_lists_with(s, Path::new(debian_apps::LISTS), |done| updates::debian_watching("apt-refresh", |_| {}, done));
}

type Ended = Box<dyn FnOnce(Result<(), String>)>;

fn fill_lists_with(s: &mut Store, dir: &Path, ask: impl FnOnce(Ended)) {
    if s.deb_apps.fetch != Fetch::Unasked || !s.online || s.upd.off || !debian_apps::files_in(dir).is_empty() {
        return;
    }
    s.deb_apps.fetch = Fetch::Fetching;
    s.lists_fetched = true;
    let late = s.then(|s: &mut Store, ()| give_up(s));
    s.events.after(FETCH_LIMIT, move || late(()));
    ask(Box::new(s.then(|s: &mut Store, res: Result<(), String>| fetched(s, res))));
}

fn give_up(s: &mut Store) {
    if s.deb_apps.fetching() {
        s.deb_apps.fetch = Fetch::Failed(super::update_page::words::too_long().into());
    }
}

fn fetched(s: &mut Store, res: Result<(), String>) {
    match res {
        Ok(()) => {
            s.deb_apps.fetch = Fetch::Done;
            look_again(s);
            s.check_system();
        }
        Err(why) if s.deb_apps.fetching() => s.deb_apps.fetch = Fetch::Failed(super::update_page::words::not_fetched(&why)),
        Err(_) => {}
    }
}

pub(super) fn look_again(s: &mut Store) {
    if s.deb_apps.reading || cfg!(test) {
        return;
    }
    let stamp = debian_apps::stamp(Path::new(debian_apps::LISTS));
    let marks = Marks { dpkg: debian_apps::dpkg_changed_at(), boxes: std::fs::metadata(boxed::folders()).and_then(|m| m.modified()).ok() };
    let Some(apps_too) = s.deb_apps.wants(&stamp, marks) else { return };
    s.deb_apps.reading = true;
    let done = s.then(move |s: &mut Store, got: Read| s.deb_apps.ended(got, stamp, marks));
    crate::common::run::on_thread(move || std::panic::catch_unwind(|| Seen {
        apps: apps_too.then(debian_apps::read), installed: debian_apps::installed(), boxed: boxed::installed().into_iter().collect(),
    }).ok(), done);
}

impl Kept {
    pub(crate) fn fetching(&self) -> bool {
        self.fetch == Fetch::Fetching
    }

    fn wants(&self, lists: &Stamp, marks: Marks) -> Option<bool> {
        let apps_too = self.lists.as_ref() != Some(lists);
        (apps_too || self.marks != Some(marks) || marks.dpkg.is_none()).then_some(apps_too)
    }

    fn ended(&mut self, got: Read, lists: Stamp, marks: Marks) {
        match got {
            Some(seen) => self.took(seen, lists, marks),
            None => self.reading = false,
        }
    }

    fn took(&mut self, seen: Seen, lists: Stamp, marks: Marks) {
        self.reading = false;
        if let Some(apps) = seen.apps {
            self.apps = Rc::new(apps);
            self.lists = Some(lists);
        }
        self.installed = Rc::new(seen.installed);
        self.boxed = Rc::new(seen.boxed);
        self.marks = Some(marks);
    }

    fn box_is(&mut self, package: &str, there: bool) {
        let mut now = (*self.boxed).clone();
        if there { now.insert(package.to_string()) } else { now.remove(package) };
        self.boxed = Rc::new(now);
    }

    #[cfg(test)]
    pub fn with(apps: Vec<DebianApp>, installed: &[&str]) -> Kept {
        Kept { apps: Rc::new(apps), installed: Rc::new(installed.iter().map(|p| p.to_string()).collect()), ..Default::default() }
    }

    #[cfg(test)]
    pub fn with_boxed(mut self, boxed: &[&str]) -> Kept {
        self.boxed = Rc::new(boxed.iter().map(|p| p.to_string()).collect());
        self
    }
}

pub(crate) fn has(s: &Store, package: &str) -> Has {
    if s.deb_apps.installed.contains(package) {
        Has::Everyone
    } else if s.deb_apps.boxed.contains(package) {
        Has::Box
    } else {
        Has::No
    }
}

pub(crate) fn is_installed(s: &Store, package: &str) -> bool {
    s.deb_apps.installed.contains(package)
}

fn turn(s: &mut Store) -> Option<updating::Hold> {
    let ours = s.dials.iter().any(|(k, d)| k.starts_with(&key_of("")) && d.running());
    if super::update_page::busy(s) || ours {
        return None;
    }
    match updating::begin(Who::Apps) {
        Ok(hold) => Some(hold),
        Err(other) => {
            s.other = Some(other);
            None
        }
    }
}

pub(crate) fn install(s: &mut Store, app: &DebianApp) {
    let (package, name) = (app.package.clone(), app.name.clone());
    let Some((hold, key)) = start(s, &package, "install", |d| d.expect(BOX_SECS)) else { return };
    let (again, said) = (package.clone(), key.clone());
    let done = s.then(move |s: &mut Store, res: Result<Option<boxed::install::Installed>, debian_box::Not>| {
        s.deb_apps.box_is(&again, res.is_ok());
        if res.as_ref().is_err_and(|why| why.large) {
            s.deb_apps.large.insert(again);
        }
        end(s, hold, &said, res.is_ok());
        match res {
            Err(why) if why.large => s.say(&said, why.words, Tone::Plain),
            Err(why) => failed_on(s, &said, why.words, why.page),
            Ok(Some(put)) => after_box(s, &said, &put),
            Ok(None) => {}
        }
        look_again(s);
    });
    let told = s.deb_apps.large.remove(&package);
    crate::common::run::on_thread(move || debian_box::install(&package, &name, told), done);
}

fn after_box(s: &mut Store, key: &str, put: &boxed::install::Installed) {
    if !put.left.is_empty() {
        s.say(key, super::deb::left_words(&put.left), Tone::Problem);
    }
    if !put.missing.is_empty() {
        failed_on(s, key, t!("store-deb-missing", parts = crate::common::words_list::names(&put.missing)), super::help::DEB);
    }
    if put.missing.is_empty() && boxed::device_rules_left_out(&put.name) {
        s.say(key, t!("store-deb-devices"), Tone::Plain);
    }
    if put.ask {
        crate::common::run::spawn(&["trindle-boxed", "--ask", &put.name]);
    }
}

pub(crate) fn remove_boxed(s: &mut Store, app: &DebianApp) {
    if !super::pages::installed::may_remove_program() {
        return;
    }
    let package = app.package.clone();
    let Some((hold, key)) = start(s, &package, "uninstall", |d| d.expect(BOX_SECS)) else { return };
    let (again, said) = (package.clone(), key.clone());
    let done = s.then(move |s: &mut Store, res: Result<(), String>| {
        if res.is_ok() {
            s.deb_apps.box_is(&again, false);
        }
        end(s, hold, &said, res.is_ok());
        if let Err(why) = res {
            failed(s, &said, t!("store-plugins-not-removed", why = why));
        }
        look_again(s);
    });
    crate::common::run::on_thread(move || boxed::install::remove(&package).map_err(|e| e.to_string()), done);
}

pub(crate) fn remove(s: &mut Store, app: &DebianApp) {
    run(s, &app.package, REMOVE, |s, key, res| {
        if let Err(why) = res {
            failed(s, key, why);
        }
    });
}

pub(crate) fn extra(s: &mut Store, package: &str, putting_in: bool) {
    if !crate::admin::EXTRAS.contains(&package) {
        return;
    }
    run(s, package, if putting_in { "extra-install" } else { "extra-remove" }, |s, key, res| {
        if let Err(why) = res {
            failed(s, key, why);
        }
    });
}

const REMOVE: &str = "app-remove";

fn failed(s: &mut Store, key: &str, why: String) {
    s.top = Some((why.clone(), Tone::Problem));
    s.say(key, why, Tone::Problem);
}

fn failed_on(s: &mut Store, key: &str, why: String, page: &'static str) {
    s.top = Some((why.clone(), Tone::Problem));
    s.say_on(key, why, page);
}

fn start(s: &mut Store, package: &str, busy: &'static str, set: impl FnOnce(&mut Dial)) -> Option<(updating::Hold, String)> {
    if !crate::common::apt_choice::valid_name(package) {
        return None;
    }
    let hold = turn(s)?;
    let key = key_of(package);
    begin(s, &key, set);
    s.busy.insert(key.clone(), busy);
    s.words.said.remove(&key);
    s.working += 1;
    Some((hold, key))
}

const BOX_SECS: f64 = 30.0;

fn end(s: &mut Store, hold: updating::Hold, key: &str, ok: bool) {
    drop(hold);
    s.busy.remove(key);
    s.job_over();
    settle(s, key, ok, "");
    s.words.said.remove(key);
}

fn run(s: &mut Store, package: &str, step: &'static str, said: impl FnOnce(&mut Store, &str, Result<(), String>) + 'static) {
    let Some((hold, key)) = start(s, package, if step.ends_with("remove") { "uninstall" } else { "install" }, |_| {}) else { return };
    let k = key.clone();
    let on_line = s.heard_if(move |s, line| s.dials.get_mut(&k).is_some_and(|d| d.hear(line)));
    updates::admin_watching(&[step, package], on_line, s.then(move |s: &mut Store, res: Result<(), String>| {
        end(s, hold, &key, res.is_ok());
        said(s, &key, res);
        look_again(s);
    }));
}

pub(crate) fn open(s: &Store, desktop: &str) {
    let desktop = desktop.to_string();
    let found = s.then(|_: &mut Store, entry: Option<crate::common::apps::Entry>| {
        if let Some(e) = entry {
            crate::common::apps::launch(&e, &[]);
        }
    });
    crate::common::run::on_thread(move || crate::common::apps::entries().into_iter().find(|e| e.key() == desktop), found);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> Store {
        let events = crate::toolkit::event::Loop::new();
        Store::new(&events, events.post(|_: super::super::Do| {}), None)
    }

    fn marks(dpkg: Option<SystemTime>, boxes: Option<SystemTime>) -> Marks {
        Marks { dpkg, boxes }
    }

    fn seen(apps: Option<Vec<DebianApp>>) -> Seen {
        Seen { apps, installed: HashSet::new(), boxed: HashSet::new() }
    }

    #[test]
    fn a_read_that_ended_badly_does_not_stop_the_next() {
        let mut k = Kept { reading: true, ..Default::default() };
        let (lists, now) = (vec![], marks(None, None));
        assert!(k.reading && k.wants(&lists, now).is_some());
        k.ended(None, lists, now);
        assert!(!k.reading);
    }

    #[test]
    fn a_name_apt_would_misread_starts_nothing() {
        let mut s = store();
        for bad in ["-rf", "gimp-", "a b"] {
            install(&mut s, &DebianApp::made_up(bad, "Bad", &[]));
            remove(&mut s, &DebianApp::made_up(bad, "Bad", &[]));
            remove_boxed(&mut s, &DebianApp::made_up(bad, "Bad", &[]));
        }
        assert!(s.dials.is_empty() && s.working == 0);
    }

    #[test]
    fn only_a_named_extra_starts_anything() {
        let mut s = store();
        for other in ["trindle", "gimp", "", "trindle-mcp-"] {
            extra(&mut s, other, true);
            extra(&mut s, other, false);
        }
        assert!(s.dials.is_empty() && s.working == 0);
        s.other = Some(Who::System);
        extra(&mut s, "trindle-mcp", true);
        assert!(s.dials.is_empty() && s.working == 0, "a named extra waits for the turn like any app");
    }

    #[test]
    fn nothing_starts_while_another_update_goes_in() {
        let mut s = store();
        s.other = Some(Who::System);
        install(&mut s, &DebianApp::made_up("gimp", "GIMP", &[]));
        remove_boxed(&mut s, &DebianApp::made_up("gimp", "GIMP", &[]));
        remove(&mut s, &DebianApp::made_up("gimp", "GIMP", &[]));
        assert!(s.dials.is_empty() && s.working == 0);
    }

    #[test]
    fn an_app_pressed_twice_while_it_installs_starts_one_job() {
        let mut s = store();
        s.dials.insert(key_of("gimp"), Dial::default());
        s.busy.insert(key_of("gimp"), "install");
        for app in ["gimp", "krita"] {
            install(&mut s, &DebianApp::made_up(app, "App", &[]));
            remove_boxed(&mut s, &DebianApp::made_up(app, "App", &[]));
        }
        assert_eq!((s.dials.len(), s.working), (1, 0));
    }

    #[test]
    fn where_an_app_is_tells_the_two_kinds_apart() {
        let mut s = store();
        s.deb_apps = Kept::with(Vec::new(), &["gimp", "both"]).with_boxed(&["krita", "both"]);
        assert_eq!(has(&s, "gimp"), Has::Everyone);
        assert_eq!(has(&s, "krita"), Has::Box);
        assert_eq!(has(&s, "both"), Has::Everyone);
        assert_eq!(has(&s, "inkscape"), Has::No);
        assert!(is_installed(&s, "gimp") && !is_installed(&s, "krita"), "an extra goes on the whole computer, so only that counts for it");
    }

    #[test]
    fn a_box_is_noted_the_moment_it_comes_or_goes() {
        let mut k = Kept::default();
        k.box_is("gimp", true);
        assert!(k.boxed.contains("gimp"));
        k.box_is("gimp", false);
        k.box_is("never-there", false);
        assert!(k.boxed.is_empty());
    }

    #[test]
    fn an_app_put_on_the_whole_computer_is_still_removed_by_the_system_route() {
        assert_eq!(REMOVE, "app-remove");
        let code = crate::common::source::code(include_str!("debian.rs"));
        let remove = code.split_once("pub(crate) fn remove(").unwrap().1.split_once("\n}\n").unwrap().0;
        assert!(remove.contains("run(s, &app.package, REMOVE"));
    }

    #[test]
    fn the_list_is_read_again_only_when_the_lists_change() {
        let at = |secs| Some(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs));
        let lists: Stamp = vec![("a_dep11_Components-amd64.yml.gz".into(), 10, at(1))];
        let mut k = Kept::default();
        assert_eq!(k.wants(&lists, marks(at(5), at(7))), Some(true), "never read");
        k.took(seen(Some(vec![DebianApp::made_up("gimp", "GIMP", &[])])), lists.clone(), marks(at(5), at(7)));
        assert_eq!(k.wants(&lists, marks(at(5), at(7))), None, "nothing changed");
        assert_eq!(k.wants(&lists, marks(at(6), at(7))), Some(false), "something installed: only that is read");
        assert_eq!(k.wants(&lists, marks(at(5), at(8))), Some(false), "a box came or went: only that is read");
        let newer: Stamp = vec![("a_dep11_Components-amd64.yml.gz".into(), 11, at(2))];
        assert_eq!(k.wants(&newer, marks(at(5), at(7))), Some(true));
        k.took(seen(None), newer.clone(), marks(at(5), at(7)));
        assert_eq!(k.apps.len(), 1, "a reading of what is installed alone keeps the apps");
    }

    #[test]
    fn empty_lists_are_fetched_once_and_full_ones_never() {
        let dir = std::env::temp_dir().join(format!("trindle-lists-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let asked = std::cell::Cell::new(0);
        let mut s = store();
        (s.online, s.upd.off) = (true, false);
        for _ in 0..3 {
            fill_lists_with(&mut s, &dir, |_| asked.set(asked.get() + 1));
        }
        assert_eq!(asked.get(), 1, "one refresh for an open, however often it is looked at");
        assert!(s.deb_apps.fetching() && s.lists_fetched, "the page says it is fetching, and the updates check does not fetch twice");
        std::fs::write(dir.join("deb.debian.org_dists_trixie_main_dep11_Components-amd64.yml.gz"), b"").unwrap();
        let mut full = store();
        (full.online, full.upd.off) = (true, false);
        fill_lists_with(&mut full, &dir, |_| asked.set(asked.get() + 1));
        assert_eq!((asked.get(), full.deb_apps.fetch.clone()), (1, Fetch::Unasked), "lists with apps ask for nothing");
        let mut off = store();
        off.online = false;
        fill_lists_with(&mut off, &dir.join("missing"), |_| asked.set(asked.get() + 1));
        assert_eq!(asked.get(), 1, "no connection, no fetch");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_failed_or_slow_fetch_is_kept_for_the_red_line() {
        let mut s = store();
        s.deb_apps.fetch = Fetch::Fetching;
        give_up(&mut s);
        assert!(matches!(&s.deb_apps.fetch, Fetch::Failed(w) if !w.is_empty()));
        fetched(&mut s, Ok(()));
        assert_eq!(s.deb_apps.fetch, Fetch::Done);
        let mut s = store();
        s.deb_apps.fetch = Fetch::Fetching;
        fetched(&mut s, Err("No route".into()));
        assert!(matches!(&s.deb_apps.fetch, Fetch::Failed(w) if w.contains("No route")));
    }
}
