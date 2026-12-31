//! Updates, from the ring and the bar.

use std::cell::Cell;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use crate::common::held::{self, Held};
use crate::common::remind;
use crate::common::run::{self, capture};
use crate::common::update_checks;
use crate::common::updating::{self, Who};
use crate::plugins::catalogue::{self, Offer};
use crate::plugins::{self, Plugin};
use crate::settings::ui::UPDATE_ICON;
use crate::toolkit::event::Flow;
use crate::toolkit::widget::{button, Node};

use super::Job;
use super::attention::{self, Need};
use super::ctx::{msg, Ctx, Msg};
use crate::toolkit::t;

const EVERY_SECS: u64 = 3 * 60 * 60;
const FIRST_SECS: u64 = 90;
const STALE_SECS: u64 = 10 * 60;
const FIRMWARE_SECS: u64 = 24 * 60 * 60;

fn due(looked: Option<Instant>, now: Instant) -> bool {
    looked.is_none() || stale(looked, now)
}

fn stale(looked: Option<Instant>, now: Instant) -> bool {
    looked.is_some_and(|t| now.saturating_duration_since(t).as_secs() > STALE_SECS)
}

fn count_lines(text: &str, keep: impl Fn(&str) -> bool) -> usize {
    text.lines().filter(|l| keep(l)).count()
}

fn upgradable(line: &str) -> bool {
    line.contains("[upgradable")
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Waiting {
    pub system: usize,
    pub apps: usize,
    pub firmware: usize,
    pub plugins: usize,
    pub look: usize,
}

impl Waiting {
    pub fn total(&self) -> usize {
        self.system + self.apps + self.firmware + self.plugins + self.look
    }

    pub fn only_a_look(&self) -> bool {
        self.look > 0 && self.total() == self.look
    }

    fn look_words(&self) -> String {
        t!("ring-updates-look", n = self.look)
    }

    pub fn spoken(&self) -> String {
        let n = self.total();
        if n == 0 {
            t!("ring-updates-none").into()
        } else if self.look == 0 || self.worth_a_look() {
            t!("ring-updates-spoken-all", n = n)
        } else {
            t!("ring-updates-spoken-look", n = n, look = self.look_words())
        }
    }

    pub fn worth_a_look(&self) -> bool {
        self.firmware > 0
    }

    pub fn words(&self) -> String {
        let n = self.total();
        if self.worth_a_look() {
            if n == self.firmware {
                t!("ring-updates-see-firmware", n = n)
            } else {
                t!("ring-updates-see-among", n = n)
            }
        } else if self.look == 0 {
            t!("ring-updates-see", n = n)
        } else if self.only_a_look() {
            t!("ring-updates-see-plugin", n = n)
        } else {
            t!("ring-updates-see-and-look", n = n, look = self.look_words())
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pending {
    pub id: String,
    pub look: bool,
}

fn pending(installed: &[Plugin], offers: &[Offer]) -> Vec<Pending> {
    catalogue::updates_for(installed, offers).into_iter()
        .map(|(mine, offer)| Pending { look: !catalogue::said_to_ask_more(&mine, &offer).is_empty(), id: mine.id })
        .collect()
}

fn plugins_pending(net: bool, asked: bool) -> Vec<Pending> {
    let installed = plugins::installed();
    if installed.is_empty() {
        return Vec::new();
    }
    let offers = if net { catalogue::offers_to_count(catalogue::index_fresh_for(asked)) } else { catalogue::offers_kept() };
    pending(&installed, &offers)
}

pub(crate) fn flatpak_args(net: bool) -> Vec<&'static str> {
    let mut args = vec!["flatpak", "remote-ls", "--updates", "--user", "--columns=ref"];
    if !net {
        args.push("--cached");
    }
    args
}

fn ask_firmware(asked: Option<Instant>, last: usize) -> bool {
    last > 0 || asked.is_none_or(|t| t.elapsed().as_secs() >= FIRMWARE_SECS)
}

fn counted(apt: &str, flatpaks: &str, firmware: &[String], plugins: &[Pending], held: &Held) -> Waiting {
    let waits = |look: bool| plugins.iter().filter(|p| p.look == look && !held.plugin(&p.id)).count();
    Waiting {
        system: count_lines(apt, upgradable),
        apps: held::flatpaks_to_update(flatpaks, held).len(),
        firmware: firmware.iter().filter(|id| !held.firmware(id)).count(),
        plugins: waits(false),
        look: waits(true),
    }
}

pub fn waiting(firmware: Option<Vec<String>>, net: bool, asked: bool, done: impl FnOnce(Waiting, Vec<String>) + 'static) {
    capture(&super::plain(&["apt", "list", "--upgradable"]), None, move |_, apt, _| {
        capture(&super::plain(&flatpak_args(net)), None, move |_, apps, _| {
            run::on_thread(move || plugins_pending(net, asked), move |plugins| {
                let answer = move |firmware: Vec<String>| {
                    let w = counted(&apt, &apps, &firmware, &plugins, &Held::read());
                    done(w, firmware);
                };
                match firmware {
                    Some(firmware) => answer(firmware),
                    None => crate::store::firmware::waiting(move |list| answer(list.into_iter().map(|f| f.id).collect())),
                }
            });
        });
    });
}

pub struct Updates {
    ctx: Rc<Ctx>,
    last: Waiting,
    looked: Cell<Option<Instant>>,
    firmware_asked: Option<Instant>,
    firmware: Vec<String>,
    held_at: Option<std::time::SystemTime>,
    other: Option<Who>,
    off: bool,
    restart_due: bool,
    _alive: Rc<()>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stand {
    UpToDate,
    Waiting,
    Elsewhere(Who),
}

fn stand(waiting: Waiting, other: Option<Who>) -> Stand {
    match other {
        Some(who) => Stand::Elsewhere(who),
        None if waiting.total() == 0 => Stand::UpToDate,
        None => Stand::Waiting,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Opens {
    AtFirmware,
    AtPlugins,
    Alone,
}

impl Opens {
    fn args(self) -> &'static [&'static str] {
        match self {
            Opens::AtFirmware => &["--updates=firmware"],
            Opens::AtPlugins => &["--updates=plugins"],
            Opens::Alone => &["--updates"],
        }
    }
}

fn opens(waiting: Waiting, other: Option<Who>) -> Opens {
    if other.is_some() {
        Opens::Alone
    } else if waiting.worth_a_look() {
        Opens::AtFirmware
    } else if waiting.only_a_look() {
        Opens::AtPlugins
    } else {
        Opens::Alone
    }
}

fn named(waiting: Waiting, other: Option<Who>) -> String {
    match stand(waiting, other) {
        Stand::UpToDate => t!("ring-updates-up-to-date").into(),
        Stand::Waiting => waiting.words(),
        Stand::Elsewhere(who) => who.short().into(),
    }
}

fn unchecked(waiting: Waiting, other: Option<Who>, off: bool) -> bool {
    off && stand(waiting, other) == Stand::UpToDate
}

fn looks(waiting: Waiting, other: Option<Who>, off: bool, restart_due: bool) -> (&'static str, String, Option<Need>) {
    let stand = stand(waiting, other);
    if restart_due && stand == Stand::UpToDate {
        return (UPDATE_ICON, t!("ring-updates-restart").into(), attention::when(true, Need::Update));
    }
    let unchecked = unchecked(waiting, other, off);
    let name = if unchecked { t!("ring-updates-off").into() } else { named(waiting, other) };
    (UPDATE_ICON, name, attention::when(stand == Stand::Waiting, Need::Update))
}

impl Updates {
    pub fn new(ctx: &Rc<Ctx>) -> Updates {
        let alive = Rc::new(());
        let (first, face) = (Rc::downgrade(ctx), Rc::downgrade(&alive));
        ctx.lp.after(Duration::from_secs(FIRST_SECS), move || if face.upgrade().is_some() {
            look_later(&first);
        });
        let (every, face) = (Rc::downgrade(ctx), Rc::downgrade(&alive));
        ctx.lp.every(Duration::from_secs(EVERY_SECS), move || {
            if face.upgrade().is_none() {
                return Flow::Stop;
            }
            look_later(&every);
            Flow::Continue
        });
        Updates { ctx: ctx.clone(), last: Waiting::default(), looked: Cell::new(None), firmware_asked: None, firmware: Vec::new(),
                  held_at: held::changed_at(), other: None, off: !update_checks::on(), restart_due: false, _alive: alive }
    }

    pub fn look_if_due(&mut self) {
        if due(self.looked.get(), Instant::now()) {
            self.look();
        }
    }

    pub fn look(&mut self) {
        self.looked.set(Some(Instant::now()));
        let keep = self.firmware.clone();
        let firmware = if ask_firmware(self.firmware_asked, keep.len()) {
            self.firmware_asked = Some(Instant::now());
            None
        } else {
            Some(keep)
        };
        let ctx = self.ctx.clone();
        self.off = !update_checks::on();
        let net = update_checks::may_ask_network(false, !self.off);
        waiting(firmware, net, false, move |w, devices| ctx.faces(move |f| (f.updates.last, f.updates.firmware) = (w, devices.clone())));
    }

    pub fn notice(&mut self) -> bool {
        let off = !update_checks::on();
        let switched = off != self.off;
        self.off = off;
        let other = updating::other();
        let held_at = held::changed_at();
        let changed = other != self.other;
        let finished = changed && other.is_none();
        let held_changed = held_at != self.held_at;
        (self.other, self.held_at) = (other, held_at);
        if finished || held_changed {
            self.look();
        }
        let due = remind::due();
        let reminded = due != self.restart_due;
        self.restart_due = due;
        changed || held_changed || switched || reminded
    }

    pub fn other(&self) -> Option<Who> {
        self.other
    }

    pub fn button(&self, size: f32) -> Node<Msg> {
        if stale(self.looked.get(), Instant::now()) {
            self.looked.set(Some(Instant::now()));
            self.ctx.face(|f| f.updates.look());
        }
        face(self.last, self.other, self.off, self.restart_due, size)
    }

    fn press(&mut self) {
        let args = opens(self.last, self.other).args();
        self.ctx.face(|f| f.open_own("store", args));
    }
}

fn face(waiting: Waiting, other: Option<Who>, off: bool, restart_due: bool, size: f32) -> Node<Msg> {
    let (icon, name, need) = looks(waiting, other, off, restart_due);
    let node = button(icon, name).size(size).tinted(Job::Programs.share()).on_press(msg(|f| f.updates.press()));
    let node = attention::filled(node, icon, need, size);
    if other.is_some() { attention::spinning(node, size) } else { node }
}

fn look_later(ctx: &Weak<Ctx>) {
    if let Some(ctx) = ctx.upgrade() {
        ctx.face(|f| f.updates.look());
    }
}

#[cfg(test)]
mod tests {
    use super::{ask_firmware, due, face, named, opens, stand, Opens, Pending, Stand, Waiting, FIRMWARE_SECS, STALE_SECS};
    use crate::ring::ctx::Msg;
    use crate::toolkit::widget::Node;
    use crate::common::updating::{self, Lock, Who};
    use std::time::Duration;

    #[test]
    fn opening_the_ring_looks_for_updates_only_when_the_last_look_is_stale() {
        let now = crate::common::test_clock::origin();
        assert!(due(None, now));
        assert!(!due(Some(now), now));
        let old = crate::common::test_clock::before(Duration::from_secs(STALE_SECS + 1));
        assert!(due(Some(old), now));
        assert!(!super::stale(None, now), "the button never starts a first look");
        let view = include_str!("view/mod.rs");
        let opened = &view[view.find("fn opened(&mut self").expect("opened")..];
        let opened = &opened[..opened.find("\n    }\n").expect("end of opened")];
        assert!(opened.contains("self.updates.look_if_due();") && !opened.contains("self.updates.look();"));
    }

    #[test]
    fn fwupd_is_asked_once_a_day_unless_it_offered_something() {
        assert!(ask_firmware(None, 0));
        let now = crate::common::test_clock::origin();
        assert!(!ask_firmware(Some(now), 0));
        assert!(ask_firmware(Some(now), 1));
        let long_ago = crate::common::test_clock::before(Duration::from_secs(FIRMWARE_SECS));
        assert!(ask_firmware(Some(long_ago), 0));
    }

    #[test]
    fn a_restart_reminder_that_is_due_names_the_button_and_marks_it_only_when_nothing_else_speaks() {
        use super::{looks, Need};
        let none = Waiting::default();
        let (icon, name, need) = looks(none, None, false, true);
        assert_eq!((icon, name.as_str(), need), (crate::settings::ui::UPDATE_ICON, "Restart to finish", Some(Need::Update)));
        let (icon, name, need) = looks(none, None, false, false);
        assert_eq!((icon, name.as_str(), need), (crate::settings::ui::UPDATE_ICON, "Up to date", None));
        assert_eq!(looks(none, None, true, true).1, "Restart to finish");
        assert_eq!(looks(none, None, true, false).1, "Update checks off");
        let waiting = Waiting { system: 2, ..Waiting::default() };
        assert_eq!(looks(waiting, None, false, true).1, "See 2 updates");
        assert_eq!(looks(waiting, None, false, true).2, Some(Need::Update));
        assert_eq!(looks(none, Some(Who::Apps), false, true).2, None);
    }

    #[test]
    fn the_button_is_always_there_and_its_name_says_how_things_stand() {
        let path = updating::tests::temp("ring-button");
        updating::pretend(Some(path.clone()), false);
        let waiting = Waiting { system: 3, apps: 2, ..Waiting::default() };
        assert_eq!(stand(waiting, updating::other()), Stand::Waiting);
        assert_eq!(named(waiting, updating::other()), "See 5 updates");
        assert_eq!(stand(Waiting::default(), None), Stand::UpToDate);
        assert_eq!(named(Waiting::default(), None), "Up to date");
        let apps = Lock::take(&path, Who::Apps).expect("free");
        assert_eq!(stand(waiting, updating::other()), Stand::Elsewhere(Who::Apps));
        assert_eq!(named(waiting, updating::other()), "Updating in Apps");
        assert_eq!(named(Waiting::default(), updating::other()), "Updating in Apps", "whether or not anything is counted");
        assert!(updating::begin(Who::Ring).is_err(), "and the ring starts nothing itself");
        drop(apps);
        assert_eq!(stand(waiting, updating::other()), Stand::Waiting);
        updating::pretend(Some(path), true);
        assert_eq!(named(waiting, updating::other()), "Debian is updating");
        updating::pretend(None, false);
    }

    #[test]
    fn the_press_only_opens_the_page_and_never_starts_an_install() {
        let w = |system, apps, firmware, plugins, look| Waiting { system, apps, firmware, plugins, look };
        let nothing = Waiting::default();
        let some = w(3, 2, 0, 0, 0);
        assert_eq!(opens(nothing, None), Opens::Alone);
        assert_eq!(opens(some, None), Opens::Alone, "updates wait: the page, where Install is pressed");
        assert_eq!(opens(w(0, 0, 0, 2, 0), None), Opens::Alone);
        assert_eq!(opens(w(0, 0, 0, 0, 2), None), Opens::AtPlugins, "only plugins that ask for more: Apps opens at them");
        assert_eq!(opens(w(1, 0, 0, 0, 2), None), Opens::Alone);
        assert_eq!(opens(w(0, 0, 1, 0, 0), None), Opens::AtFirmware);
        assert_eq!(opens(w(4, 1, 1, 0, 0), None), Opens::AtFirmware);
        for who in [Who::Apps, Who::Boxes, Who::System, Who::Unknown] {
            assert_eq!(opens(some, Some(who)), Opens::Alone);
            assert_eq!(opens(w(0, 0, 1, 0, 0), Some(who)), Opens::Alone);
        }
        let mut all = Vec::new();
        for opened in [Opens::AtFirmware, Opens::AtPlugins, Opens::Alone] {
            all.extend(opened.args().iter().map(|a| a.to_string()));
        }
        assert_eq!(all, ["--updates=firmware", "--updates=plugins", "--updates"]);
    }

    #[test]
    fn the_ring_and_the_bar_press_one_button_that_installs_nothing() {
        let source = crate::common::source::code(include_str!("updates.rs")).split_once("#[cfg(test)]").unwrap().0;
        for gone in ["updating::begin(", "\"-y\"", "\"apt-upgrade\"", "fetch_update_unseen", "Dial", "update-now", "update_asked", "own_press"] {
            assert!(!source.contains(gone), "the ring no longer installs or asks for it: {gone}");
        }
        let press = source.split_once("fn press(").unwrap().1.split_once("\n    }\n").unwrap().0;
        assert!(press.contains("opens(self.last, self.other).args()") && press.contains("open_own(\"store\", args)"));
        let bar = crate::common::source::code(include_str!("view/bar.rs"));
        assert!(bar.contains("self.updates.button(size)"), "the bar's update button is the ring's");
        assert!(!bar.contains("update-now") && !bar.contains("--updates"), "the bar opens nothing of its own");
        let page = crate::common::source::code(include_str!("../store/opts.rs"));
        assert!(!page.contains("update-now"), "Apps has no way to be told to install");
    }

    #[test]
    fn what_is_held_back_is_not_counted_and_never_installed() {
        use crate::common::held::{self, Held, Thing};
        const APT: &str = "Listing...\nbash/stable 5.2 amd64 [upgradable from: 5.1]\ntrindle/stable 2 amd64 [upgradable from: 1]\n";
        const FLATPAKS: &str = "app/org.example.Notes/x86_64/stable\napp/org.example.Paint/x86_64/stable\nruntime/org.example.Platform/x86_64/25.08\n";
        let devices = ["abc".to_string(), "def".to_string()];
        let none = Held::default();
        assert_eq!(super::counted(APT, FLATPAKS, &devices, &[], &none), Waiting { system: 2, apps: 3, firmware: 2, ..Waiting::default() });
        let kept = Held::of(&[Thing::app("org.example.Notes"), Thing::part("org.example.Platform", "25.08"), Thing::firmware("abc"),
                              Thing::plugin("org.example.Paint")]);
        let w = super::counted(APT, FLATPAKS, &devices, &[], &kept);
        assert_eq!(w, Waiting { system: 2, apps: 1, firmware: 1, ..Waiting::default() }, "a plugin of an app's name holds no app");
        assert_eq!(held::names_for_update(FLATPAKS, &kept), Some(vec!["org.example.Paint/x86_64/stable".to_string()]));
        let kept = Held::of(&[Thing::firmware("abc"), Thing::firmware("def")]);
        let w = super::counted(APT, FLATPAKS, &devices, &[], &kept);
        assert_eq!((w.firmware, w.worth_a_look(), w.words()), (0, false, "See 5 updates".to_string()));
        let kept = Held::of(&[Thing::app("org.example.Notes"), Thing::app("org.example.Paint"), Thing::part("org.example.Platform", "25.08"),
                              Thing::firmware("abc"), Thing::firmware("def")]);
        let w = super::counted("Listing...\n", FLATPAKS, &devices, &[], &kept);
        assert_eq!(w.total(), 0);
        assert_eq!(named(w, None), "Up to date");
        assert_eq!(held::names_for_update(FLATPAKS, &kept), None);
    }

    #[test]
    fn firmware_counts_with_the_rest() {
        assert_eq!(Waiting { system: 3, apps: 2, firmware: 1, plugins: 2, look: 1 }.total(), 9);
        assert_eq!(Waiting::default().total(), 0);
    }

    #[test]
    fn only_firmware_sends_the_button_to_apps() {
        let w = |system, apps, firmware| Waiting { system, apps, firmware, ..Waiting::default() };
        assert!(!w(4, 1, 0).worth_a_look());
        assert!(w(0, 0, 1).worth_a_look());
        assert!(w(4, 1, 1).worth_a_look());
        assert!(!Waiting { plugins: 2, look: 1, ..Waiting::default() }.worth_a_look(), "plugins never send it to the firmware");
    }

    #[test]
    fn the_name_says_what_pressing_will_do() {
        let w = |system, apps, firmware| Waiting { system, apps, firmware, ..Waiting::default() };
        assert_eq!(w(1, 0, 0).words(), "See 1 update");
        assert_eq!(w(3, 2, 0).words(), "See 5 updates");
        assert_eq!(w(0, 0, 1).words(), "See the firmware update");
        assert_eq!(w(0, 0, 2).words(), "See 2 firmware updates");
        assert_eq!(w(3, 0, 1).words(), "See 4 updates, including firmware");
    }

    use crate::plugins::catalogue::{Entry, Offer};
    use crate::plugins::Plugin;

    fn mine(id: &str, version: &str, asks: &[&str]) -> Plugin {
        Plugin { id: id.into(), name: id.rsplit('.').next().unwrap_or(id).into(), version: version.into(), summary: String::new(),
                 asks: asks.iter().map(|a| a.to_string()).collect(), ring: None, float: None, fields: Vec::new(), background: None, listen: Vec::new(),
                 shortcuts: Vec::new() }
    }

    fn offer(id: &str, version: &str, asks: &[&str]) -> Offer {
        Offer { entry: Entry { id: id.into(), name: id.into(), version: version.into(), summary: String::new(),
                               permissions: asks.iter().map(|a| a.to_string()).collect(), icon: None, icon_sha256: None, archive: "a.tar.zst".into(), sha256: "0".repeat(64) },
                icon: None }
    }

    #[test]
    fn a_plugins_update_is_counted_with_the_rest() {
        use crate::common::held::{Held, Thing};
        let installed = [mine("org.example.One", "1.0", &["network"]), mine("org.example.Two", "2.0", &[]), mine("org.example.Three", "3.0", &["network"]),
                         mine("org.example.Four", "4.0", &[])];
        let offers = [offer("org.example.One", "1.1", &["network"]), offer("org.example.Two", "2.0", &[]),
                      offer("org.example.Three", "3.1", &["network", "files"]), offer("org.example.Five", "5.0", &[])];
        let found = super::pending(&installed, &offers);
        assert_eq!(found, [Pending { id: "org.example.One".into(), look: false }, Pending { id: "org.example.Three".into(), look: true }],
                   "a newer version of an installed plugin, and whether it asks for more");
        let none = Held::default();
        let w = super::counted("Listing...\n", "", &[], &found[..1], &none);
        assert_eq!((w.total(), w.plugins, w.look), (1, 1, 0));
        assert_eq!(stand(w, None), Stand::Waiting);
        assert_eq!(w.words(), "See 1 update");
        const APT: &str = "Listing...\nbash/stable 5.2 amd64 [upgradable from: 5.1]\n";
        let w = super::counted(APT, "app/org.example.Notes/x86_64/stable\n", &[], &found, &none);
        assert_eq!(w, Waiting { system: 1, apps: 1, firmware: 0, plugins: 1, look: 1 });
        assert_eq!(w.total(), 4);
        let kept = Held::of(&[Thing::plugin("org.example.One"), Thing::plugin("org.example.Three")]);
        let w = super::counted(APT, "", &[], &found, &kept);
        assert_eq!((w.total(), w.plugins, w.look), (1, 0, 0));
        let w = super::counted(APT, "", &["abc".to_string()], &found, &none);
        assert_eq!(w.words(), "See 4 updates, including firmware");
    }

    #[test]
    fn a_plugin_that_asks_for_more_is_left_waiting_and_said_to_need_a_look() {
        use crate::common::held::Held;
        let look = |plugins, look| Waiting { plugins, look, ..Waiting::default() };
        assert!(look(0, 1).only_a_look() && look(0, 2).only_a_look());
        assert_eq!(look(0, 1).words(), "See the plugin update, which asks for more permissions than before");
        assert_eq!(look(0, 2).words(), "See 2 plugin updates, which ask for more permissions than before");
        assert_eq!(stand(look(0, 1), None), Stand::Waiting, "it still waits, so the button says so");
        assert!(!look(1, 1).only_a_look());
        assert_eq!(look(1, 1).words(), "See 2 updates; 1 plugin update needs attention in Apps");
        assert_eq!(Waiting { system: 2, apps: 1, firmware: 0, plugins: 0, look: 2 }.words(), "See 5 updates; 2 plugin updates need attention in Apps");
        assert!(!Waiting::default().only_a_look());
        assert_eq!(Waiting::default().spoken(), "Everything is up to date");
        assert_eq!(look(2, 0).spoken(), "2 updates are waiting.");
        assert_eq!(look(0, 1).spoken(), "1 update is waiting. 1 plugin update needs attention in Apps.");
        assert_eq!(look(1, 2).spoken(), "3 updates are waiting. 2 plugin updates need attention in Apps.");
        let installed = [mine("org.example.One", "1.0", &["network"]), mine("org.example.Three", "3.0", &["network"])];
        let offers = [offer("org.example.One", "1.1", &["network"]), offer("org.example.Three", "3.1", &["network", "microphone"])];
        let looks: Vec<(String, bool)> = super::pending(&installed, &offers).into_iter().map(|p| (p.id, p.look)).collect();
        assert_eq!(looks, [("org.example.One".to_string(), false), ("org.example.Three".to_string(), true)]);
        let _ = Held::default();
    }

    #[test]
    fn looking_for_plugins_asks_no_more_than_the_index() {
        let source = crate::common::source::code(include_str!("updates.rs")).split_once("#[cfg(test)]").unwrap().0;
        let look = source.split_once("fn plugins_pending(").unwrap().1.split_once("\n}\n").unwrap().0;
        assert!(look.find("installed.is_empty()").unwrap() < look.find("catalogue::offers_to_count(catalogue::index_fresh_for(asked))").unwrap());
        assert!(!source.contains("catalogue::gather("), "the ring never fetches the pictures");
        let waiting = source.split_once("pub fn waiting(").unwrap().1.split_once("\n}\n").unwrap().0;
        assert!(waiting.contains("plugins_pending(net, asked)"), "found at the same look as the rest, from the kept index while it is fresh");
    }

    #[test]
    fn with_looking_by_itself_off_a_look_asks_the_network_nothing() {
        use super::{flatpak_args, unchecked};
        assert!(!flatpak_args(true).contains(&"--cached"));
        assert!(flatpak_args(false).contains(&"--cached"), "Flatpak answers from what it last fetched");
        let source = crate::common::source::code(include_str!("updates.rs")).split_once("#[cfg(test)]").unwrap().0;
        let plugins = source.split_once("fn plugins_pending(").unwrap().1.split_once("\n}\n").unwrap().0;
        assert!(plugins.contains("if net { catalogue::offers_to_count(") && plugins.contains("else { catalogue::offers_kept() }"));
        let look = source.split_once("pub fn look(").unwrap().1.split_once("\n    }\n").unwrap().0;
        assert!(look.contains("may_ask_network(false, !self.off)"));
        assert_eq!(source.matches("waiting(firmware, net, false,").count(), 1, "one look, and the timers, the stale look and the held look all go through it");
        let new = source.split_once("pub fn new(").unwrap().1.split_once("\n    }\n").unwrap().0;
        assert!(new.contains("look_later"), "the timers only call look, which decides");
        let none = Waiting::default();
        assert!(unchecked(none, None, true) && !unchecked(none, None, false));
        assert!(!unchecked(Waiting { system: 1, ..none }, None, true), "what is known to wait is still said");
        assert_eq!(crate::toolkit::t!("ring-updates-off"), "Update checks off");
    }

    fn every_state() -> Vec<(Waiting, Option<Who>, bool, bool)> {
        let waits = [Waiting::default(), Waiting { system: 3, apps: 2, ..Waiting::default() }, Waiting { firmware: 1, ..Waiting::default() }];
        let others = [None, Some(Who::Apps), Some(Who::Boxes), Some(Who::System), Some(Who::Unknown)];
        let mut all = Vec::new();
        for w in waits {
            for o in others {
                for (off, due) in [(false, false), (true, false), (false, true)] {
                    all.push((w, o, off, due));
                }
            }
        }
        all
    }

    fn spinners(node: &Node<Msg>) -> usize {
        usize::from(matches!(node.what, crate::toolkit::widget::What::Spinner { .. })) + node.items().iter().map(spinners).sum::<usize>()
    }

    fn pressed(node: Node<Msg>, size: f32) -> usize {
        use crate::toolkit::input::{Button, Input};
        use crate::toolkit::theme::Theme;
        use crate::toolkit::ui::Ui;
        let mut ui = Ui::new(crate::toolkit::widget::row(vec![node]).gap(0.0), Theme::new(false, ""));
        ui.lay_at(size as u32 * 3, size as u32 * 3);
        let id = ui.pressables().first().map(|p| p.0.clone()).expect("the button can be pressed");
        let r = ui.boxes().iter().find(|b| b.0 == id).map(|b| b.1).expect("the button is laid out");
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let now = crate::common::test_clock::origin();
        let mut got = ui.input(&Input::PointerIn { x, y }, now).messages.len();
        got += ui.input(&Input::Press { button: Button::Left, x, y }, now).messages.len();
        got + ui.input(&Input::Release { button: Button::Left, x, y }, now).messages.len()
    }

    #[test]
    fn the_button_can_be_pressed_in_every_state_busy_included() {
        for (w, o, off, due) in every_state() {
            let node = face(w, o, off, due, 36.0);
            let presses = node.presses();
            assert_eq!(presses.len(), 1, "{o:?}: one press");
            assert!(!presses[0].1, "{o:?}: never switched off");
            assert!(pressed(node, 36.0) > 0, "{o:?}: a click reaches the press");
            assert_eq!(opens(w, o).args().len(), 1, "{o:?}: and the press opens the Updates page");
        }
    }

    #[test]
    fn busy_draws_the_shared_spinner_and_nothing_else_does() {
        for (w, o, off, due) in every_state() {
            assert_eq!(spinners(&face(w, o, off, due, 36.0)), usize::from(o.is_some()), "{o:?}: a spinner exactly when updates are going in");
        }
    }

    #[test]
    fn every_copy_of_the_button_is_the_one_face() {
        for (name, text) in [("ring", include_str!("view/middle.rs")), ("bar", include_str!("view/bar.rs"))] {
            let code = crate::common::source::code(text);
            assert_eq!(code.matches("self.updates.button(").count(), 1, "{name} shows the one button");
            assert!(!code.contains("updates.button(core()).tinted") && !code.contains("updates.button(size).tinted"), "{name} adds nothing to it");
        }
        for (file, text) in [("float/menu.rs", include_str!("float/menu.rs")), ("float/button.rs", include_str!("float/button.rs")), ("quick/mod.rs", include_str!("quick/mod.rs"))] {
            assert!(!text.contains("updates.button("), "{file}: only the ring and the bar make the button");
        }
    }
}
