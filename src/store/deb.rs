//! A Debian package someone has downloaded, such as Chrome, VS Code, Zoom or a printer driver.

use crate::toolkit::t;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::{Rc, Weak};
use std::time::Duration;

use super::boxed::{install::Installed, unboxed::Source};
use super::driver;
use super::flatpak_peek::{private_deb, NoCopy};
use super::origin::{self, Origin, Verdict};
use super::app_page::{fact_line, part};
use super::listing::BLANK;
use super::pages::pictures::icon;
use super::screen::CARD_GAP;
use crate::common::filling::{Dial, Turning};
use crate::common::no_tick::{confirm_look, confirm_stays, Press, Twice, CONFIRM_PAUSE};
use crate::common::run::{on_thread, text};
use crate::settings::ui::{INSTALL_ICON, UPDATE_ICON};
use crate::toolkit::event::{Flow, Loop, Post};
use crate::toolkit::ui::{App, Shown};
use crate::toolkit::theme;
use crate::toolkit::widget::{button, card, column, drawing, headline, label, layers, main_action, note, page_title, row, scroll, space, Length, Node, Tone};
use crate::toolkit::window::{Display, Kind};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Deb {
    pub name: String,
    pub version: String,
    pub summary: String,
    pub about: String,
    pub installed_kib: Option<u64>,
    pub maker: String,
    pub arch: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    New,
    Elsewhere(String),
    Trindle,
    Service,
}

pub(crate) fn fields(control: &str) -> HashMap<String, String> {
    let mut out: HashMap<String, String> = HashMap::new();
    let mut last: Option<String> = None;
    for line in control.lines() {
        if let Some(more) = line.strip_prefix(' ').or_else(|| line.strip_prefix('\t')) {
            if let Some(v) = last.as_ref().and_then(|k| out.get_mut(k)) {
                v.push('\n');
                v.push_str(more);
            }
            continue;
        }
        if let Some((k, v)) = line.split_once(':') {
            let k = k.trim().to_string();
            out.insert(k.clone(), v.trim().to_string());
            last = Some(k);
        }
    }
    out
}

fn paragraphs(lines: &[&str]) -> String {
    let mut out = String::new();
    for line in lines {
        if line.trim() == "." {
            out.push_str("\n\n");
        } else if line.starts_with(' ') || line.starts_with('\t') {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(line.trim());
        } else {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push(' ');
            }
            out.push_str(line.trim());
        }
    }
    out.trim().to_string()
}

pub fn parse(control: &str) -> Option<Deb> {
    let f = fields(control);
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let (name, version) = (get("Package"), get("Version"));
    if name.is_empty() || version.is_empty() {
        return None;
    }
    let description = get("Description");
    let mut lines = description.lines();
    let summary = crate::common::driver::plain(lines.next().unwrap_or(""), 200);
    let rest: Vec<&str> = lines.collect();
    Some(Deb {
        name,
        version,
        summary,
        about: paragraphs(&rest),
        installed_kib: get("Installed-Size").parse().ok(),
        maker: crate::common::driver::maker(&maker_name(&get("Maintainer"))),
        arch: get("Architecture"),
    })
}

fn maker_name(maintainer: &str) -> String {
    let name = maintainer.split('<').next().unwrap_or("").trim().trim_matches('"');
    if name.is_empty() { maintainer.trim_matches(['<', '>', ' ']).to_string() } else { name.to_string() }
}

pub use crate::common::apt_choice::valid_name;

fn look(path: &Path) -> Result<(Deb, State), String> {
    let out = Command::new("dpkg-deb").arg("-f").arg(path)
        .args(["Package", "Version", "Description", "Installed-Size", "Maintainer", "Architecture"])
        .stderr(Stdio::null()).output().map_err(|e| e.to_string())?;
    let deb = out.status.success().then(|| parse(&String::from_utf8_lossy(&out.stdout))).flatten()
        .filter(|d| valid_name(&d.name))
        .ok_or(t!("store-deb-not-finished"))?;
    let state = state_of(&deb, path);
    Ok((deb, state))
}

fn is_trindle(name: &str) -> bool {
    name == "trindle" || name.starts_with("trindle-")
}

fn listed(path: &Path) -> Vec<String> {
    Command::new("dpkg-deb").arg("-c").arg(path).stderr(Stdio::null()).output()
        .map(|o| String::from_utf8_lossy(&o.stdout).lines()
            .filter_map(|l| l.split_whitespace().nth(5).map(String::from)).collect())
        .unwrap_or_default()
}

fn state_of(deb: &Deb, path: &Path) -> State {
    if is_trindle(&deb.name) {
        return State::Trindle;
    }
    let here = text(&["dpkg", "--print-architecture"]);
    let foreign = text(&["dpkg", "--print-foreign-architectures"]);
    let fits = deb.arch.is_empty() || deb.arch == "all" || deb.arch == here || foreign.lines().any(|a| a == deb.arch);
    if !fits {
        return State::Elsewhere(deb.arch.clone());
    }
    if crate::common::driver::cannot_box(&listed(path)) { State::Service } else { State::New }
}

fn sentence(deb: &Deb, state: &State) -> (String, Tone) {
    match state {
        State::New => (t!("store-deb-ready", name = &deb.name), Tone::Calm),
        State::Elsewhere(arch) => (t!("store-deb-elsewhere", arch = arch), Tone::Problem),
        State::Trindle => (t!("store-deb-trindle").into(), Tone::Problem),
        State::Service => (t!("store-driver-head", name = &deb.name), Tone::Warn),
    }
}

#[derive(Clone)]
pub struct Msg(Rc<dyn Fn(&mut Package)>);

fn go(f: impl Fn(&mut Package) + 'static) -> Msg {
    Msg(Rc::new(f))
}

fn says(words: &str, tone: Tone) -> Node<Msg> {
    if tone == Tone::Problem {
        let text = words.to_string();
        super::help::red(words, go(move |_| super::help::open_with(super::help::DEB, &text)))
    } else {
        note(words.to_string()).tone(tone)
    }
}

type Then = Box<dyn FnOnce(&mut Package)>;

#[derive(Clone, Copy, PartialEq)]
struct Marks(u64, u64, u64, i64, i64);

impl Marks {
    fn of(m: &std::fs::Metadata) -> Marks {
        use std::os::unix::fs::MetadataExt;
        Marks(m.dev(), m.ino(), m.size(), m.ctime(), m.ctime_nsec())
    }
}

fn marks_at(file: &Path) -> Option<Marks> {
    std::fs::symlink_metadata(file).ok().map(|m| Marks::of(&m))
}

pub struct Package {
    events: Loop,
    asks: Post<Then>,
    me: Rc<RefCell<Weak<Shown<Package>>>>,
    path: PathBuf,
    source: Source,
    found: Option<Result<(Deb, State), String>>,
    marks: Option<Marks>,
    origin: Option<(Origin, Verdict)>,
    boxed: Option<String>,
    headline: (String, Tone),
    said: Option<(String, Tone)>,
    dial: Option<Dial>,
    twice: Twice,
    driver: Option<driver::Ask>,
    close: Rc<dyn Fn()>,
}

impl Package {
    fn then<T: 'static>(&self, f: impl FnOnce(&mut Package, T) + 'static) -> impl FnOnce(T) + 'static {
        let asks = self.asks.clone();
        move |t| {
            asks.send(Box::new(move |p| f(p, t)));
        }
    }

    fn busy(&self) -> bool {
        self.dial.as_ref().is_some_and(Dial::running)
    }

    fn begin(&mut self, set: impl FnOnce(&mut Dial)) {
        let mut d = Dial::default();
        set(&mut d);
        self.dial = Some(d);
        let (me, turning) = (self.me.clone(), Turning::default());
        self.events.every(super::TICK, move || {
            let Some(shown) = me.borrow().upgrade() else { return Flow::Stop };
            if !shown.with(Package::busy) {
                return Flow::Stop;
            }
            if shown.with(|p| turning.turned_alone(p.turn())) {
                shown.change(|_| {});
            }
            Flow::Continue
        });
    }

    fn turn(&self) -> bool {
        self.dial.as_ref().is_some_and(Dial::turn)
    }

    fn settle(&mut self, words: &str, after: impl FnOnce(&mut Package) + 'static) {
        if let Some(d) = &mut self.dial {
            d.finish(true, words);
        }
        let back = self.then(move |p: &mut Package, ()| {
            p.dial = None;
            after(p);
        });
        self.events.after(Duration::from_secs(2), move || back(()));
    }

    fn failed(&mut self, e: String) {
        self.dial = None;
        self.twice.disarm();
        self.said = Some((e.clone(), Tone::Problem));
        self.headline = (e, Tone::Problem);
    }

    fn stand(&mut self) {
        self.twice.disarm();
        let Some(Ok((deb, state))) = &self.found else { return };
        self.headline = match self.boxed {
            Some(_) if *state == State::New => (t!("store-deb-installed", name = &deb.name), Tone::Plain),
            _ => sentence(deb, state),
        };
    }
}

impl App for Package {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        (msg.0)(self)
    }

    fn view(&self) -> Node<Msg> {
        let k = theme::sheet();
        let deb = match &self.found {
            Some(Ok((deb, state))) => Some((deb, state)),
            _ => None,
        };
        let file = self.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if let Some(ask) = &self.driver {
            let done = (go(|p| (p.close)()), go(|_| super::update_page::install::restart()));
            return above_the_version(driver::view(ask, &file, go(|p| p.driver = None), go(pressed_driver), done, &|text| go(move |_| super::help::open_with(super::help::DEB, &text))));
        }
        let name = deb.map_or(file, |(d, _)| d.name.clone());
        let line = deb.map(|(d, _)| d.summary.clone()).filter(|s| !s.trim().is_empty()).unwrap_or_else(|| BLANK.into());
        let names = column(vec![page_title(name).cut(), headline(line).cut(), says(&self.headline.0, self.headline.1)])
            .gap(4.0);
        let head = row(vec![icon("package-x-generic-symbolic".into(), theme::app_page().icon), names, self.actions(deb)]).gap(CARD_GAP);
        let failure = match &self.said {
            Some((w, t)) if *w != self.headline.0 => says(w, *t),
            _ => note(BLANK),
        };
        let mut items = vec![column(vec![head, failure]).gap(k.gap)];
        items.push(self.origin_card());
        if !deb.is_some_and(|(_, state)| *state == State::Service) {
            items.push(card(row(vec![icon("dialog-warning-symbolic".into(), 20.0), note(t!("store-deb-caution")).width(Length::Fill)]).gap(k.gap)));
        }
        if let Some((deb, state)) = deb {
            items.extend(self.details(deb, state));
        }
        above_the_version(scroll("package", column(items).gap(theme::bento().page_gap).padding(k.page_padding)))
    }
}

fn above_the_version(page: Node<Msg>) -> Node<Msg> {
    column(vec![page.height(Length::Fill), crate::toolkit::corner::room()]).gap(0.0).width(Length::Fill).height(Length::Fill)
}

pub fn origin_card<M: Clone + 'static>(found: Option<&(Origin, Verdict)>, link: M) -> Node<M> {
    let (words, warn) = match found {
        None => (t!("store-deb-checking-origin").to_string(), false),
        Some((o, v)) => origin::words(o, v),
    };
    let mut lines = vec![label(t!("store-deb-where")), note(words).tone(if warn { Tone::Warn } else { Tone::Plain })];
    if found.is_some_and(|(o, _)| !o.hosts().is_empty()) {
        lines.push(note(origin::credit()));
    }
    card(row(vec![
        icon(if warn { "dialog-warning-symbolic" } else { "web-browser-symbolic" }.into(), 24.0),
        column(lines).gap(4.0).width(Length::Fill),
        crate::toolkit::widget::link(origin::HOME).on_press(link),
    ]).gap(12.0).centred())
}

impl Package {
    fn origin_card(&self) -> Node<Msg> {
        origin_card(self.origin.as_ref(), go(|_| {
            crate::settings::ui::open_link(origin::HOME);
        }))
    }

    fn actions(&self, deb: Option<(&Deb, &State)>) -> Node<Msg> {
        let wide = super::look::action_room();
        let tall = theme::sheet().action_height;
        let can = deb.filter(|(_, state)| **state == State::New);
        let whole = deb.is_some_and(|(_, state)| *state == State::Service);
        let remove = match (can, &self.boxed) {
            (Some(_), Some(_)) if self.dial.is_some() => Some(button(crate::common::icons::UNINSTALL_ICON, t!("store-deb-remove"))),
            (Some(_), Some(_)) => Some(crate::toolkit::widget::remove(crate::common::icons::UNINSTALL_ICON, t!("store-deb-remove")).key("remove-boxed")
                                           .on_press(go(remove_boxed))),
            _ => None,
        };
        let round = Length::Fixed(theme::icon_button());
        let remove = match remove {
            Some(b) => row(vec![b]).width(round),
            None => space().width(round),
        };
        let main = match (can, &self.dial) {
            (None, _) if whole => main_action(INSTALL_ICON, t!("store-driver-install")).key("deb:whole")
                .width(Length::Fixed(wide)).on_press(go(open_driver)),
            (None, _) => space(),
            (Some(_), Some(d)) => row(vec![d.node(), note(if d.words().is_empty() { t!("store-deb-installing") } else { d.words() }.to_string()).tone(d.tone()).cut()]).gap(8.0),
            (Some((deb, _)), None) => {
                let (icon, words) = match self.boxed.as_deref() {
                    None => (INSTALL_ICON, t!("store-deb-install")),
                    Some(have) if have == deb.version => (INSTALL_ICON, t!("store-deb-reinstall")),
                    Some(_) => (UPDATE_ICON, t!("store-deb-update")),
                };
                let main = main_action(icon, words).key("deb:install").width(Length::Fixed(wide)).on_press(go(pressed_install_boxed));
                confirm_look(main, self.twice.armed())
            }
        };
        let place = drawing((wide, tall), "", |_, _| {});
        let main = layers(vec![place, main]).width(Length::Fixed(wide)).height(Length::Fixed(tall));
        row(vec![remove, main]).gap(theme::sheet().gap).width(Length::Shrink)
    }

    fn details(&self, deb: &Deb, state: &State) -> Vec<Node<Msg>> {
        let v = &deb.version;
        let mut out = Vec::new();
        if *state == State::New {
            let head = match self.boxed.as_deref() {
                None => t!("store-deb-goes-in").to_string(),
                Some(have) if have == v => t!("store-deb-same-version", version = v),
                Some(have) => t!("store-deb-other-version", version = have),
            };
            out.push(card(column(vec![label(head)]).gap(4.0)));
        }
        if self.boxed.is_some() && super::boxed::device_rules_left_out(&deb.name) {
            out.push(card(note(t!("store-deb-devices"))));
        }
        let or_dash = |s: String| if s.trim().is_empty() { "\u{2013}".to_string() } else { s };
        out.push(part("dialog-information-symbolic", t!("store-app-facts"), vec![
            fact_line(t!("store-app-fact-version"), or_dash(deb.version.clone())),
            fact_line(t!("store-deb-fact-size"), deb.installed_kib.map_or_else(|| "\u{2013}".to_string(), |kib| super::github::size_text(kib * 1024))),
            fact_line(t!("store-app-fact-made-by"), or_dash(deb.maker.clone())),
            fact_line(t!("store-deb-fact-arch"), or_dash(deb.arch.clone())),
        ]));
        let about = if deb.about.trim().is_empty() { note(t!("store-deb-no-description")) } else { label(deb.about.clone()) };
        out.push(part("text-x-generic-symbolic", t!("store-app-about"), vec![about]));
        out
    }
}
#[cfg(test)]
pub(super) fn made_up(events: &Loop, found: Option<Result<(Deb, State), String>>, origin: Option<(Origin, Verdict)>, boxed: Option<String>,
                      going: bool) -> Package {
    let mut p = Package {
        events: events.clone(), asks: events.post(|_: Then| {}), me: Rc::default(), path: PathBuf::from("/tmp/example_1.2_amd64.deb"), source: Source::File,
        found, marks: None, origin, boxed, headline: (t!("store-deb-reading").into(), Tone::Plain), said: None,
        dial: going.then(Dial::default), twice: Twice::default(), driver: None, close: Rc::new(|| {}),
    };
    p.stand();
    if let Some(Err(e)) = &p.found {
        p.headline = (e.clone(), Tone::Problem);
    }
    p
}

fn deb_of(p: &Package) -> Option<Deb> {
    match &p.found {
        Some(Ok((deb, _))) => Some(deb.clone()),
        _ => None,
    }
}

fn pressed_install_boxed(p: &mut Package) {
    if !crate::toolkit::window::persons_own(crate::common::person_only::APPS_INSTALL) {
        return;
    }
    match p.twice.press(crate::toolkit::window::press_now()) {
        Press::Yes => install_boxed(p),
        Press::Armed(number) => {
            let ripe = p.then(move |p: &mut Package, ()| p.twice.ripen(number));
            let lapsed = p.then(move |p: &mut Package, ()| {
                p.twice.lapse(number);
            });
            p.events.after(CONFIRM_PAUSE, move || ripe(()));
            p.events.after(confirm_stays(), move || lapsed(()));
        }
        Press::TooSoon => {}
    }
}

fn install_boxed(p: &mut Package) {
    let Some(shown) = deb_of(p) else { return };
    p.begin(|d| d.expect(20.0));
    p.said = Some((t!("store-deb-installing-note").into(), Tone::Plain));
    let (file, source, looked) = (p.path.clone(), p.source.clone(), p.marks);
    let install = move || install_shown(&file, &shown, looked, |copy| super::boxed::install::install(copy, &source, |_| {}));
    on_thread(install, p.then(move |p: &mut Package, res: Result<Installed, String>| match res {
        Err(e) => p.failed(e),
        Ok(done) => p.settle(t!("store-done-installed"), move |p| {
            p.said = (!done.left.is_empty()).then(|| (left_words(&done.left), Tone::Problem));
            p.boxed = super::boxed::version(&done.name);
            p.stand();
            p.headline = if done.missing.is_empty() {
                (t!("store-done-installed").into(), Tone::Plain)
            } else {
                (t!("store-deb-missing", parts = crate::common::words_list::names(&done.missing)), Tone::Problem)
            };
            if done.ask {
                crate::common::run::spawn(&["trindle-boxed", "--ask", &done.name]);
            }
        }),
    }));
}

pub(super) fn left_words(left: &[String]) -> String {
    t!("store-boxed-launchers-left", names = crate::common::words_list::names(left))
}

fn open_driver(p: &mut Package) {
    p.driver = Some(driver::Ask::Reading);
    read_driver(p, false);
}

fn read_driver(p: &mut Package, changed: bool) {
    let file = p.path.clone();
    on_thread(move || driver::read(&file), p.then(move |p: &mut Package, read: Result<driver::Seen, String>| {
        if p.driver.is_some() {
            p.driver = Some(match read {
                Ok(seen) => driver::Ask::Warning(Box::new(driver::Seen { changed, ..seen })),
                Err(why) => driver::Ask::Failed(why.into()),
            });
        }
    }));
}

fn pressed_driver(p: &mut Package) {
    if !crate::toolkit::window::persons_own(crate::common::person_only::APPS_DRIVER) {
        return;
    }
    let (seen, without) = match p.driver.take() {
        Some(driver::Ask::Warning(seen)) => (seen, false),
        Some(driver::Ask::NoSnapshot(seen)) => (seen, true),
        other => return p.driver = other,
    };
    p.driver = Some(driver::Ask::Installing(seen.clone()));
    let sent = seen.clone();
    on_thread(move || driver::install(&sent, without), p.then(move |p: &mut Package, res: Result<(), driver::Stopped>| {
        p.driver = Some(match res {
            Ok(()) => driver::Ask::Done(seen),
            Err(driver::Stopped::NoSnapshot) => driver::Ask::NoSnapshot(seen),
            Err(driver::Stopped::Failed(why)) => driver::Ask::Failed(why),
            Err(driver::Stopped::Again) => {
                p.driver = Some(driver::Ask::Reading);
                return read_driver(p, true);
            }
        });
    }));
}

const DEB_MOST: u64 = 4 << 30;

fn install_shown(file: &Path, shown: &Deb, looked: Option<Marks>, install: impl FnOnce(&Path) -> Result<Installed, String>) -> Result<Installed, String> {
    let unchanged = |now: &std::fs::Metadata| looked == Some(Marks::of(now));
    let copy = private_deb(file, DEB_MOST, unchanged).map_err(|why| match why {
        NoCopy::Changed => t!("text-changed-elsewhere").to_string(),
        NoCopy::Failed => t!("store-fp-copy-failed").to_string(),
    })?;
    let control = super::parts::control_of(&copy);
    let field = |key| super::parts::field_of(&control, key);
    let done = if field("Package") == shown.name && field("Version") == shown.version {
        install(&copy)
    } else {
        Err(t!("text-changed-elsewhere").into())
    };
    super::flatpak_peek::let_go_copy(&copy);
    done
}

fn remove_boxed(p: &mut Package) {
    if !super::pages::installed::may_remove_program() {
        return;
    }
    let Some(deb) = deb_of(p) else { return };
    let name = deb.name.clone();
    on_thread(move || super::boxed::install::remove(&name).map(|()| name), p.then(move |p: &mut Package, res: std::io::Result<String>| match res {
        Ok(name) => {
            p.said = None;
            p.boxed = super::boxed::version(&name);
            p.stand();
            p.headline = (t!("store-deb-removed").into(), Tone::Plain);
        }
        Err(e) => p.headline = (t!("store-plugins-not-removed", why = e.to_string()), Tone::Problem),
    }));
}

pub fn open(events: &Loop, display: &Rc<Display>, path: PathBuf, source: Source, closed: impl Fn() + 'static) -> Option<Rc<Shown<Package>>> {
    let closed = Rc::new(closed);
    let me: Rc<RefCell<Weak<Shown<Package>>>> = Rc::new(RefCell::new(Weak::new()));
    let m = me.clone();
    let asks = events.post(move |f: Then| {
        if let Some(shown) = m.borrow().upgrade() {
            shown.change(f);
        }
    });
    let package = Package {
        events: events.clone(),
        asks,
        me: me.clone(),
        path: path.clone(),
        source,
        found: None,
        marks: None,
        origin: None,
        boxed: None,
        headline: (t!("store-deb-reading").into(), Tone::Plain),
        said: None,
        dial: None,
        twice: Twice::default(),
        driver: None,
        close: closed.clone(),
    };
    let kind = Kind::Window { title: t!("store-deb-title").into(), app_id: "org.trindle.Store".into() };
    let shown = Rc::new(Shown::open(events, display, kind, SIZE, package)?);
    *me.borrow_mut() = Rc::downgrade(&shown);
    shown.window.on_close(move || closed());
    let back = shown.with(|p| p.then(|p: &mut Package, (marks, found): (Option<Marks>, Result<(Deb, State), String>)| {
        if let Ok((deb, _)) = &found {
            p.boxed = super::boxed::version(&deb.name);
        }
        if let Err(e) = &found {
            p.headline = (e.clone(), Tone::Problem);
        }
        (p.marks, p.found) = (marks, Some(found));
        p.stand();
    }));
    let checked = shown.with(|p| p.then(|p: &mut Package, found: (Origin, Verdict)| p.origin = Some(found)));
    let file = path.clone();
    on_thread(move || (marks_at(&path), look(&path)), back);
    on_thread(move || origin::check(&file), checked);
    Some(shown)
}

pub(super) const SIZE: (u32, u32) = (640 + 48, 620);

#[cfg(test)]
mod tests {
    use super::{is_trindle, maker_name, origin_card, parse, sentence, valid_name, Deb, State};
    use crate::store::origin::{Origin, Verdict};
    use crate::toolkit::widget::Tone;
    use crate::toolkit::t;

    #[test]
    fn every_system_package_in_the_list_says_why_it_cannot_be_a_portable_app() {
        let mut seen = 0;
        for line in include_str!("../../packages.txt").lines().filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#')) {
            let (package, why) = line.split_once('#').unwrap_or((line, ""));
            assert!(!why.trim().is_empty(), "{} has no reason", package.trim());
            seen += 1;
        }
        assert!(seen > 50, "the list was read");
    }

    #[test]
    fn a_program_from_a_deb_file_is_never_installed_as_a_system_package() {
        for source in [include_str!("deb.rs"), include_str!("boxed/install.rs")] {
            for system in ["\"dpkg\", \"-i\"", "\"dpkg\", \"--install\"", "\"apt-get\", \"install\"", "\"apt\", \"install\"", concat!("pk", "exec")] {
                assert!(!source.contains(system), "an install reaches for {system}");
            }
        }
    }

    #[test]
    fn a_boxed_program_is_called_restricted_and_never_isolated() {
        assert!(t!("store-deb-caution").contains("restricted"), "{}", t!("store-deb-caution"));
        for words in [include_str!("../../share/lang/en/store-deb.ftl"), include_str!("../../share/lang/en/store-asking.ftl"), include_str!("../../share/lang/en/store-pages.ftl"),
                      include_str!("../../share/lang/en/store-app-page.ftl"), include_str!("../../share/lang/en/store-image-page.ftl"), include_str!("../../share/lang/en/store-plugins.ftl")] {
            let lower = words.to_lowercase();
            for claim in ["isolated", "fully isolat", "completely isolat", "sandboxed", "completely safe"] {
                assert!(!lower.contains(claim), "a store line says {claim:?}");
            }
        }
    }

    #[test]
    fn a_package_that_cannot_be_boxed_is_not_said_to_be_restricted() {
        use crate::toolkit::ui::App;
        let deb = || parse("Package: code\nVersion: 1.95\nArchitecture: amd64\nDescription: An editor\n").unwrap();
        let said = |state| {
            let events = crate::toolkit::event::Loop::new();
            super::made_up(&events, Some(Ok((deb(), state))), None, None, false).view().said().join(" ")
        };
        assert!(said(State::New).contains("restricted"));
        assert!(!said(State::Service).contains("restricted"), "{}", said(State::Service));
    }

    #[test]
    fn a_long_page_ends_above_the_version() {
        use crate::toolkit::ui::{App, Ui};
        crate::common::shipped_languages::in_language("de", || {
            let deb = || parse("Package: code\nVersion: 1.95\nArchitecture: amd64\nDescription: An editor\n").unwrap();
            let events = crate::toolkit::event::Loop::new();
            for (state, warning) in [(State::New, false), (State::Service, false), (State::Service, true)] {
                let mut p = super::made_up(&events, Some(Ok((deb(), state))), None, None, false);
                p.driver = warning.then(|| crate::store::driver::Ask::Failed("\n".repeat(60).into()));
                let page = crate::toolkit::corner::with_version(p.view(), &crate::common::version::own());
                let mut ui = Ui::new(page, crate::toolkit::theme::Theme::new(false, crate::common::style::DEFAULT_ACCENT));
                let places = ui.places_at((480, 360));
                let at = |key: &str| places.iter().find(|(id, _)| id.ends_with(key)).unwrap_or_else(|| panic!("no {key}")).1;
                let (scrolls, version) = (at(if warning { "driver" } else { "package" }), at(crate::toolkit::corner::KEY));
                assert!(scrolls.y + scrolls.h <= version.y, "{warning}: the page runs under the version: {scrolls:?} {version:?}");
            }
        });
    }

    #[test]
    fn the_packages_ring_moves_with_no_new_view() {
        use crate::toolkit::ui::App;
        struct Counted { p: super::Package, built: std::cell::Cell<u32> }
        impl App for Counted {
            type Msg = <super::Package as App>::Msg;
            fn update(&mut self, _: Self::Msg) {}
            fn view(&self) -> crate::toolkit::widget::Node<Self::Msg> {
                self.built.set(self.built.get() + 1);
                self.p.view()
            }
        }
        let deb = parse("Package: code\nVersion: 1.95\nArchitecture: amd64\nDescription: An editor\n").unwrap();
        let events = crate::toolkit::event::Loop::new();
        let mut p = super::made_up(&events, Some(Ok((deb, State::New))), None, None, true);
        if let Some(d) = p.dial.as_mut() {
            d.expect(1.0);
        }
        let mut h = crate::toolkit::testing::Harness::new(Counted { p, built: std::cell::Cell::new(0) }, (1000, 600));
        let first = h.picture(1.0);
        let mut moved = false;
        let shown = crate::common::test_clock::until(crate::common::test_clock::TURNS, || {
            moved |= h.app().p.turn();
            moved && h.picture(1.0).data() != first.data()
        });
        assert!(moved, "the job's guess moved on");
        assert!(shown, "the ring shows it");
        assert_eq!(h.app().built.get(), 1, "the window was built once");
    }

    fn from_a_file(boxed: Option<&str>) -> super::Package {
        let deb = parse("Package: code\nVersion: 1.95\nArchitecture: amd64\nDescription: An editor\n").unwrap();
        super::made_up(&crate::toolkit::event::Loop::new(), Some(Ok((deb, State::New))), None, boxed.map(String::from), false)
    }

    fn press(p: &mut super::Package, number: u32) {
        crate::toolkit::window::with_press(Some(number), || super::pressed_install_boxed(p));
    }

    #[test]
    fn one_press_of_install_update_or_reinstall_installs_nothing() {
        for boxed in [None, Some("1.0"), Some("1.95")] {
            let mut p = from_a_file(boxed);
            press(&mut p, 1);
            assert!(p.dial.is_none() && p.said.is_none(), "{boxed:?}: one press installed");
            assert!(p.twice.armed(), "{boxed:?}");
        }
    }

    #[test]
    fn a_double_click_installs_nothing_and_two_separate_presses_install_once() {
        let mut p = from_a_file(None);
        press(&mut p, 1);
        press(&mut p, 2);
        assert!(p.dial.is_none(), "a second press inside the pause installed");
        p.twice.ripen(1);
        press(&mut p, 3);
        assert!(p.dial.is_some(), "a press after the pause did not install");
        assert!(!p.twice.armed(), "nothing is left armed to install again");
    }

    #[test]
    fn a_held_or_quickly_repeated_enter_installs_nothing() {
        use crate::toolkit::input::{Input, Keysym, Mods};
        type Window = crate::toolkit::testing::Harness<super::Package>;
        let on_the_button = |p| {
            let mut h = Window::new(p, (1000, 700));
            h.ui().keyboard_to("deb:install");
            h
        };
        let enter = |h: &mut Window, number, repeat| {
            crate::toolkit::window::with_press(Some(number), || h.send(&Input::Key { sym: Keysym::Return, text: None, mods: Mods::default(), repeat }));
        };
        let mut quick = on_the_button(from_a_file(None));
        enter(&mut quick, 1, false);
        assert!(quick.app().twice.armed(), "Enter reaches the button");
        enter(&mut quick, 2, false);
        assert!(quick.app().dial.is_none(), "two quick Enters installed");
        let mut armed = from_a_file(None);
        press(&mut armed, 1);
        armed.twice.ripen(1);
        let mut held = on_the_button(armed);
        for _ in 0..5 {
            enter(&mut held, 1, true);
        }
        assert!(held.app().dial.is_none(), "a held Enter installed");
        enter(&mut held, 2, false);
        assert!(held.app().dial.is_some(), "a new press of Enter is the yes");
    }

    #[test]
    fn a_button_armed_for_one_file_or_state_installs_no_other_and_goes_back() {
        let (mut a, mut b) = (from_a_file(None), from_a_file(None));
        press(&mut a, 1);
        a.twice.ripen(1);
        press(&mut b, 2);
        assert!(b.dial.is_none(), "armed for one file, installed another");
        a.stand();
        assert!(!a.twice.armed(), "drawn for another state, still armed");
        press(&mut a, 3);
        a.twice.ripen(2);
        assert!(a.twice.lapse(2), "the time runs out");
        press(&mut a, 4);
        assert!(a.dial.is_none() && a.twice.armed(), "after the time one press arms again, no more");
        a.twice.lapse(2);
        assert!(a.twice.armed(), "an older press's time takes nothing from a newer one");
    }

    #[test]
    fn the_armed_button_takes_the_confirm_look_with_the_same_words() {
        let drawn = |p| {
            let mut h = crate::toolkit::testing::Harness::new(p, (1000, 700));
            (h.picture(1.0), h.text())
        };
        let mut armed = from_a_file(Some("1.95"));
        press(&mut armed, 1);
        let ((before, words), (after, said)) = (drawn(from_a_file(Some("1.95"))), drawn(armed));
        assert_ne!(after.data(), before.data(), "the first press shows nothing");
        let reinstall = t!("store-deb-reinstall");
        let asks = crate::common::ui::click_again(reinstall);
        assert_eq!(said, words.into_iter().map(|w| if w == reinstall { asks.clone() } else { w }).collect::<Vec<_>>());
    }

    #[test]
    fn every_page_with_such_a_button_sets_both_of_its_times_going() {
        for source in [include_str!("deb.rs"), include_str!("pages/flatpak_page.rs")] {
            assert!(source.contains("events.after(CONFIRM_PAUSE") && source.contains("events.after(confirm_stays()"));
        }
        assert!(crate::common::no_tick::confirm_stays() > crate::common::no_tick::CONFIRM_PAUSE);
    }

    fn package(at: &std::path::Path, name: &str, version: &str) {
        let tree = at.with_extension("tree");
        std::fs::create_dir_all(tree.join("DEBIAN")).unwrap();
        let control = format!("Package: {name}\nVersion: {version}\nArchitecture: all\nMaintainer: John Smith <john@example.com>\nDescription: A thing\n");
        std::fs::write(tree.join("DEBIAN/control"), control).unwrap();
        let built = std::process::Command::new("dpkg-deb").arg("--build").arg(&tree).arg(at).stdout(std::process::Stdio::null()).status();
        assert!(built.unwrap().success());
    }

    fn done(name: &str) -> super::Installed {
        super::Installed { name: name.into(), missing: Vec::new(), left: Vec::new(), ask: false }
    }

    fn looked_at(what: &str) -> (std::path::PathBuf, std::path::PathBuf, Deb) {
        let top = std::env::temp_dir().join(format!("trindle-deb-{what}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&top);
        std::fs::create_dir_all(&top).unwrap();
        crate::store::flatpak_peek::test_place(top.join("copies"));
        let file = top.join("thing.deb");
        package(&file, "thing", "1.0");
        (top.clone(), file, parse("Package: thing\nVersion: 1.0\n").unwrap())
    }

    fn copies(top: &std::path::Path) -> usize {
        std::fs::read_dir(top.join("copies")).map_or(0, |d| d.count())
    }

    #[test]
    fn a_package_swapped_after_the_look_is_never_installed() {
        let (top, file, shown) = looked_at("swapped");
        for (name, version) in [("other", "1.0"), ("thing", "6.6")] {
            package(&file, name, version);
            let refused = super::install_shown(&file, &shown, super::marks_at(&file), |_| panic!("{name} {version} reached the install"));
            assert_eq!(refused.err().as_deref(), Some(t!("text-changed-elsewhere")), "{name} {version}");
            assert_eq!(copies(&top), 0, "the copy stays after a refusal");
        }
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn a_package_replaced_under_the_same_name_and_version_is_never_installed() {
        let (top, file, shown) = looked_at("replaced");
        let other = top.join("other.deb");
        package(&other, "thing", "1.0");
        std::fs::OpenOptions::new().append(true).open(&other).unwrap().set_len(std::fs::metadata(&other).unwrap().len() + 2).unwrap();
        let looked = super::marks_at(&file);
        std::fs::rename(&other, &file).unwrap();
        let refused = super::install_shown(&file, &shown, looked, |_| panic!("a file put in its place reached the install"));
        assert_eq!(refused.err().as_deref(), Some(t!("text-changed-elsewhere")));
        assert_eq!(copies(&top), 0);
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn a_package_written_over_at_the_same_size_is_never_installed() {
        let (top, file, shown) = looked_at("over");
        let mut bytes = std::fs::read(&file).unwrap();
        bytes[33] = if bytes[33] == b'1' { b'2' } else { b'1' };
        let looked = super::marks_at(&file);
        let shows = crate::common::test_clock::until(crate::common::test_clock::TURNS, || {
            std::fs::write(&file, &bytes).unwrap();
            super::marks_at(&file) != looked
        });
        assert!(shows);
        let refused = super::install_shown(&file, &shown, looked, |_| panic!("a file written over reached the install"));
        assert_eq!(refused.err().as_deref(), Some(t!("text-changed-elsewhere")));
        assert_eq!(copies(&top), 0);
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn what_is_installed_is_a_copy_of_its_own_and_it_goes_however_the_install_ends() {
        let (top, file, shown) = looked_at("copied");
        let ran = super::install_shown(&file, &shown, super::marks_at(&file), |copy| {
            assert!(copy != file && copy.starts_with(top.join("copies")), "installed from {copy:?}");
            std::fs::write(&file, "written over while it installs").unwrap();
            assert_eq!(crate::store::parts::field_of(&crate::store::parts::control_of(copy), "Package"), "thing");
            Ok(done("thing"))
        });
        assert!(ran.is_ok());
        assert_eq!(copies(&top), 0, "the copy stays after an install");
        package(&file, "thing", "1.0");
        assert_eq!(super::install_shown(&file, &shown, super::marks_at(&file), |_| Err("no".into())).err().as_deref(), Some("no"));
        assert_eq!(copies(&top), 0, "the copy stays after a failure");
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn a_file_that_changes_while_it_is_copied_or_was_never_marked_is_not_installed() {
        let (top, file, shown) = looked_at("during");
        let asked = std::cell::Cell::new(0);
        let copy = super::private_deb(&file, super::DEB_MOST, |_| {
            asked.set(asked.get() + 1);
            asked.get() == 1
        });
        assert_eq!((copy, asked.get()), (Err(super::NoCopy::Changed), 2));
        let refused = super::install_shown(&file, &shown, None, |_| panic!("a file never marked reached the install"));
        assert_eq!(refused.err().as_deref(), Some(t!("text-changed-elsewhere")));
        assert_eq!(copies(&top), 0);
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn the_marks_are_taken_before_the_file_is_read() {
        assert!(include_str!("deb.rs").contains("(marks_at(&path), look(&path))"));
    }

    #[test]
    fn a_link_or_a_file_past_the_most_is_not_copied() {
        let (top, file, shown) = looked_at("link");
        let link = top.join("link.deb");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        let refused = super::install_shown(&link, &shown, super::marks_at(&file), |_| panic!("a link was followed"));
        assert_eq!(refused.err().as_deref(), Some(t!("store-fp-copy-failed")));
        assert!(super::private_deb(&file, 10, |_| true).is_err(), "more than the most was copied");
        assert!(super::private_deb(&top, super::DEB_MOST, |_| true).is_err(), "a folder was copied");
        assert_eq!(copies(&top), 0);
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn says_how_the_package_stands() {
        let d = parse("Package: code\nVersion: 1.95\nDescription: An editor\n").unwrap();
        assert_eq!(sentence(&d, &State::New), ("code is ready to install in its own folder.".to_string(), Tone::Calm));
        assert_eq!(sentence(&d, &State::Elsewhere("arm64".into())).1, Tone::Problem);
        assert_eq!(sentence(&d, &State::Trindle).1, Tone::Problem);
        assert_eq!(sentence(&d, &State::Service).1, Tone::Warn);
        assert!(!crate::toolkit::t!("store-deb-caution").contains("whole computer"));
    }

    #[test]
    fn trindles_own_packages_are_known() {
        for name in ["trindle", "trindle-icons", "trindle-greeter"] {
            assert!(is_trindle(name), "{name}");
        }
        for name in ["trindles", "code", "xtrindle"] {
            assert!(!is_trindle(name), "{name}");
        }
    }

    #[test]
    fn the_origin_card_builds_for_every_answer() {
        let o = Origin { site: Some("dl.example.com".into()), referrer: None };
        for found in [None, Some((Origin::default(), Verdict::Unknown)), Some((o.clone(), Verdict::Clear)),
                      Some((o.clone(), Verdict::Listed("example.com".into()))), Some((o, Verdict::NotChecked))] {
            let _ = origin_card(found.as_ref(), ());
        }
    }

    #[test]
    fn reads_what_dpkg_deb_says() {
        let said = "Package: google-chrome-stable\n\
                    Version: 129.0.6668.58-1\n\
                    Architecture: amd64\n\
                    Maintainer: Chrome Linux Team <chromium-dev@chromium.org>\n\
                    Installed-Size: 355207\n\
                    Description: The web browser from Google\n \
                    Google Chrome is a browser that combines a minimal design with\n \
                    sophisticated technology.\n \
                    .\n \
                    It is fast.\n";
        let d = parse(said).unwrap();
        assert_eq!(d, Deb {
            name: "google-chrome-stable".into(),
            version: "129.0.6668.58-1".into(),
            summary: "The web browser from Google".into(),
            about: "Google Chrome is a browser that combines a minimal design with sophisticated technology.\n\nIt is fast.".into(),
            installed_kib: Some(355207),
            maker: "Chrome Linux Team".into(),
            arch: "amd64".into(),
        });
    }

    #[test]
    fn keeps_a_list_on_its_own_lines() {
        let d = parse("Package: thing\nVersion: 1:2.0~rc1\nDescription: A thing\n Does:\n  - one\n  - two\n").unwrap();
        assert_eq!(d.version, "1:2.0~rc1");
        assert_eq!(d.about, "Does:\n- one\n- two");
        assert_eq!(d.installed_kib, None);
        assert_eq!(d.maker, "");
    }

    #[test]
    fn nothing_without_a_name_and_version() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("Package: thing\n"), None);
        assert_eq!(parse("dpkg-deb: error: 'x.deb' is not a Debian format archive\n"), None);
    }

    #[test]
    fn makers_without_their_address() {
        assert_eq!(maker_name("Microsoft Corporation <vscode-linux@microsoft.com>"), "Microsoft Corporation");
        assert_eq!(maker_name("\"Zoom, Inc.\" <support@zoom.us>"), "Zoom, Inc.");
        assert_eq!(maker_name("<someone@example.org>"), "someone@example.org");
        assert_eq!(maker_name("Brother Industries"), "Brother Industries");
    }

    #[test]
    fn package_names_dpkg_would_accept() {
        assert!(valid_name("code"));
        assert!(valid_name("libstdc++6"));
        assert!(valid_name("zoom"));
        assert!(!valid_name("-W"));
        assert!(!valid_name("Code"));
        assert!(!valid_name("a"));
        assert!(!valid_name("has space"));
    }

    #[test]
    fn the_credit_owns_its_stop() {
        let code = crate::common::source::code(include_str!("deb.rs"));
        let said = ["format!(\"{}.\", ", "origin::credit())"].concat();
        assert!(!code.contains(&said), "{said} is written in the code, not in a key");
    }
}
