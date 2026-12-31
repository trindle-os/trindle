//! trindle-ring.

pub mod bar;
pub mod battery_alert;
pub mod circles;
pub mod crashes;
pub mod ctx;
pub mod meter;
pub mod drives;
pub mod float;
pub mod icons_run;
pub mod layout;
mod menu_look;
pub(crate) mod fading;
pub mod magnify;

pub fn ring_gone() -> std::time::Duration {
    crate::toolkit::theme::sheet().motion_time + RING_LAST_FRAMES
}

const RING_LAST_FRAMES: std::time::Duration = std::time::Duration::from_millis(200);

thread_local! {
    #[cfg(test)]
    pub(crate) static PINNED: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
}

pub(crate) fn now() -> std::time::Instant {
    #[cfg(test)]
    return PINNED.with(std::cell::Cell::get).unwrap_or_else(crate::common::test_clock::origin);
    #[cfg(not(test))]
    std::time::Instant::now()
}

pub(crate) fn next_turn() -> u32 {
    thread_local!(static TURN: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
    TURN.with(|turn| {
        turn.set(turn.get() + 1);
        turn.get()
    })
}
pub mod kept;
pub mod label_window;
pub mod chosen;
pub mod chip_waits;
pub mod mic;
pub mod lid;
pub mod updates;
pub mod attention;
pub mod using;
pub mod note_goes;
pub mod notes;
pub mod stack;
pub mod ticker;
pub mod notice;
pub mod open_windows;
pub mod outside;
pub mod notify;
pub mod plugins;
pub mod quick;
pub mod restart_box;
pub mod sni;
pub mod store;
pub mod tray;
pub mod view;
pub mod windows;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use ctx::{Ctx, Do};

use crate::common::{apps, run};
use crate::common::desktop_word::Word;
use crate::toolkit::t;
use crate::toolkit::bus::{Asked, Bus, Offer, Props, Served};
use crate::toolkit::event::{Flow, Loop, Post};
use crate::toolkit::window::Display;
use kept::Claim;

pub const BUS_NAME: &str = "org.trindle.Ring";
pub const BUS_PATH: &str = "/org/trindle/Ring";
pub(crate) fn plain<'a>(argv: &[&'a str]) -> Vec<&'a str> {
    let mut with = vec!["env", "LC_ALL=C"];
    with.extend_from_slice(argv);
    with
}

pub(crate) const XML: &str = r#"<interface name="org.trindle.Ring"><method name="CloseRing"/><method name="Start"><arg type="as" direction="in"/><arg type="s" direction="in"/></method></interface>"#;

pub fn menu_button() -> f32 {
    crate::toolkit::theme::sheet().ring_button
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    Programs,
    Computer,
    Tools,
    Tray,
}

impl Job {
    pub fn share(self) -> f32 {
        let s = crate::toolkit::theme::sheet();
        let share = match self {
            Job::Programs => s.ring_job_programs,
            Job::Computer => s.ring_job_computer,
            Job::Tools => s.ring_job_tools,
            Job::Tray => s.ring_job_tray,
        };
        if bar::popups_only() { share * crate::common::style::bar_job_tint() } else { share }
    }
}

pub fn give_way(bus: &Bus, lp: &Loop) {
    ask(bus, lp, "CloseRing");
}

fn ask(bus: &Bus, lp: &Loop, what: &str) {
    let hold = lp.hold();
    bus.call(BUS_NAME, BUS_PATH, BUS_NAME).never_start().method(
        what, &(), false, Some(kept::ASK_WAIT), lp, move |_| drop(hold));
}

const OPTIONS: &[&str] = &["say WORDS", "background", "show-desktop", "listen", "all", "power", "favourites", "restyle", "corners", "notes", "float", "shortcuts", "bar"];

fn option_help(option: &str) -> &'static str {
    match option {
        "say WORDS" => t!("ring-cli-say"),
        "background" => t!("ring-cli-background"),
        "show-desktop" => t!("ring-cli-show-desktop"),
        "listen" => crate::common::t_ring_or_bar!(t!("ring-cli-listen"), t!("ring-cli-listen-bar")),
        "all" => crate::common::t_ring_or_bar!(t!("ring-cli-all"), t!("ring-cli-all-bar")),
        "power" => crate::common::t_ring_or_bar!(t!("ring-cli-power"), t!("ring-cli-power-bar")),
        "favourites" => t!("ring-cli-favourites"),
        "restyle" => t!("ring-cli-restyle"),
        "corners" => t!("ring-cli-corners"),
        "shortcuts" => t!("ring-cli-shortcuts"),
        "bar" => t!("ring-cli-bar"),
        "float" => t!("ring-cli-float"),
        _ => t!("ring-cli-notes"),
    }
}

#[derive(Default)]
struct Words {
    flags: Vec<String>,
    say: Option<String>,
}

impl Words {
    fn has(&self, flag: &str) -> bool {
        self.flags.iter().any(|f| f == flag)
    }
}

fn read(args: &[String]) -> Result<Words, String> {
    let mut asked = Words::default();
    let mut words = args.iter();
    while let Some(a) = words.next() {
        let Some(name) = a.strip_prefix("--") else { return Err(t!("ring-cli-unknown", option = a)) };
        if let Some(said) = name.strip_prefix("say=") {
            asked.say = Some(said.to_string());
        } else if name == "say" {
            asked.say = Some(words.next().ok_or_else(|| t!("ring-cli-missing-say").to_string())?.clone());
        } else if OPTIONS.contains(&name) {
            asked.flags.push(name.to_string());
        } else {
            return Err(t!("ring-cli-unknown", option = a));
        }
    }
    Ok(asked)
}

fn options_named(bar: bool) -> impl Iterator<Item = &'static &'static str> {
    OPTIONS.iter().filter(move |o| bar || **o != crate::common::ring_or_bar::BAR)
}

fn help(program: &str) {
    println!("{}\n  {}\n\n{}", t!("ring-cli-usage"), t!("ring-cli-command", program = program), t!("ring-cli-options"));
    let wide = OPTIONS.iter().map(|o| o.len()).max().unwrap_or(0) + 4;
    for o in options_named(crate::common::ring_or_bar::bar_chosen()) {
        let h = option_help(o);
        let o = format!("--{o}");
        println!("  {o:wide$}{h}");
    }
}

pub fn main(args: Vec<String>) -> i32 {
    let program = args.first().map(|a| a.rsplit('/').next().unwrap_or(a).to_string())
        .unwrap_or_else(|| "trindle-ring".into());
    let words: Vec<String> = args.iter().skip(1).cloned().collect();
    kept::take();
    if kept::kept() || crate::common::renewed::in_place() {
        mark();
    }
    if let Some(code) = check_words(&program, &words) {
        return code;
    }
    if !kept::kept() && read(&words).is_ok_and(|w| desktop_only(&w)) {
        eprintln!("{program}: {}", t!("ring-cli-key-only"));
        return 1;
    }
    if !kept::kept() && !crate::common::renewed::in_place() && crate::common::handed::reopened(crate::common::desktop_word::RING_PART, &args) {
        return 0;
    }
    crate::toolkit::ui::drawn_by(crate::toolkit::ui::DrawnBy::Processor);
    let lp = Loop::new();
    kept::hear_on(&lp);
    let Ok(bus) = Bus::session(&lp) else {
        mark();
        let inbox = Inbox::new(&lp);
        hear_the_desktop(&lp, &inbox);
        let Some(_running) = start(&lp, None, &program, words, &inbox) else { return 1 };
        lp.run();
        return 0;
    };
    run_with_bus(lp, bus, program, words)
}

fn desktop_only(asked: &Words) -> bool {
    asked.say.is_some() || asked.has("listen")
}

fn hear_the_desktop(lp: &Loop, inbox: &Inbox) {
    let tell = inbox.tell.clone();
    kept::hear_desktop(lp, move |word| match word {
        Word::Ring { words, own } => {
            if own || !read(&words).is_ok_and(|w| desktop_only(&w)) {
                kept::pulse();
                tell.send(Do::Command(words));
            }
        }
        Word::Turn(id) => float::shortcut_turn(&id),
    });
}

fn mark() {
    crate::common::renewed::closed_now("trindle-ring");
}

fn check_words(program: &str, words: &[String]) -> Option<i32> {
    if words.iter().any(|w| w == "--help" || w == "-h") {
        help(program);
        return Some(0);
    }
    if let Err(e) = read(words) {
        eprintln!("{program}: {e}");
        return Some(1);
    }
    None
}

fn run_with_bus(lp: Loop, bus: Bus, program: String, words: Vec<String>) -> i32 {
    let code = Rc::new(std::cell::Cell::new(0));
    let kept = Rc::new(RefCell::new(None));
    let (ev, b, k, c) = (lp.clone(), bus.clone(), kept.clone(), code.clone());
    let first = RefCell::new(Some(words.clone()));
    let _lost = kept::when_lost(&bus, BUS_NAME, || {
        eprintln!("trindle-ring: the ring the desktop keeps has started; this one leaves");
        std::process::exit(0);
    });
    let (is_kept, keeper) = (kept::kept(), kept::under_keeper());
    let inbox = Inbox::new(&lp);
    hear_the_desktop(&lp, &inbox);
    let _served = (is_kept || !keeper).then(|| serve_commands(&bus, &lp, inbox.tell.clone())).flatten();
    let give = |words: &[String]| crate::common::hand_on::hand_on(crate::common::desktop_word::RING_PART, words);
    kept::claim(&bus, &lp, BUS_NAME, words, is_kept, keeper, give, move |claim| match claim {
        Claim::Ring => {
            mark();
            match start(&ev, Some(b.clone()), &program, first.borrow_mut().take().unwrap_or_default(), &inbox) {
                Some(running) => *k.borrow_mut() = Some(running),
                None => {
                    c.set(1);
                    ev.quit();
                }
            }
        }
        Claim::HandedOn(true) => ev.quit(),
        Claim::HandedOn(false) => {
            eprintln!("{program}: the ring the desktop keeps did not take the words in {} seconds", crate::common::ring_pulse::UNANSWERED_MS / 1000);
            c.set(1);
            ev.quit();
        }
    });
    lp.run();
    drop(kept);
    code.get()
}

#[derive(Clone)]
struct Inbox {
    tell: Post<Do>,
    held: Rc<RefCell<Held>>,
}

#[derive(Default)]
struct Held {
    answer: Option<Rc<dyn Fn(Do)>>,
    waiting: Vec<Do>,
}

impl Inbox {
    fn new(lp: &Loop) -> Inbox {
        let held: Rc<RefCell<Held>> = Rc::default();
        let h = held.clone();
        let tell = lp.post(move |d: Do| {
            let answer = h.borrow().answer.clone();
            match answer {
                Some(a) => a(d),
                None => h.borrow_mut().waiting.push(d),
            }
        });
        Inbox { tell, held }
    }

    fn open(&self, answer: Rc<dyn Fn(Do)>) {
        let waiting = std::mem::take(&mut self.held.borrow_mut().waiting);
        for d in waiting {
            answer(d);
        }
        self.held.borrow_mut().answer = Some(answer);
    }
}

fn after_answering(lp: &Loop, slow: impl FnOnce() + 'static) {
    let l = lp.clone();
    lp.after(Duration::ZERO, move || l.after(Duration::ZERO, slow));
}

struct Running {
    _ctx: Rc<Ctx>,
    _parts: Rc<Parts>,
}

struct Parts {
    ctx: Rc<Ctx>,
    ring: Rc<view::panel::Ring>,
    windows: Option<Rc<windows::Windows>>,
    notes: Rc<notes::Notes>,
    notice: Rc<notice::Notice>,
    drives: Option<Rc<drives::Drives>>,
    icons: RefCell<icons_run::Runs>,
    strips: RefCell<Vec<Rc<view::bar::Strip>>>,
}

fn start(lp: &Loop, session: Option<Bus>, program: &str, words: Vec<String>, inbox: &Inbox) -> Option<Running> {
    let display = connect(lp, program)?;
    let system = Bus::system(lp).ok();
    let ctx = Ctx::new(lp.clone(), display, session, system, inbox.tell.clone());
    kept::pulse_while_keys_held(&ctx.lp, &ctx.display);

    start_services(&ctx);
    let notes = notes::start(&ctx);
    let notice = notice::start(&ctx);
    {
        let n = notes.clone();
        notify::on_new(move |note| n.announce(note));
        let n = notes.clone();
        notify::on_gone(move |id| n.withdraw(id));
        let n = notes.clone();
        notify::on_pinned(move |id, pinned| n.pinned_elsewhere(id, pinned));
    }
    let drives = drives::start(&ctx);
    let windows = windows::Windows::start(lp);
    let ring = view::panel::Ring::start(&ctx, windows.clone());
    {
        let (c, n, r) = (ctx.clone(), notes.clone(), ring.clone());
        after_answering(lp, move || {
            start_extras(&c);
            n.bring_back();
            crashes::watch(&c);
            plugins::start(&c);
            battery_alert::start(&c);
            restart_box::start(&c);
            outside::start(&c);
            keep_up_to_date(&c.lp, &c, &r);
        });
    }
    std::mem::forget(lp.hold());

    let parts = Rc::new(Parts { ctx: ctx.clone(), ring, windows, notes, notice, drives, icons: RefCell::default(), strips: RefCell::default() });
    parts.apply_style();
    let weak = Rc::downgrade(&parts);
    ctx.display.on_screens(move || {
        if let Some(p) = weak.upgrade() {
            p.apply_style();
        }
    });
    parts.answer(Do::Command(words));
    let p = parts.clone();
    inbox.open(Rc::new(move |d| p.answer(d)));
    Some(Running { _ctx: ctx, _parts: parts })
}

fn connect(lp: &Loop, program: &str) -> Option<Rc<Display>> {
    let no_display = || eprintln!("{program}: no Wayland display to open; run it inside a Trindle session");
    if std::env::var_os("WAYLAND_DISPLAY").is_none() && std::env::var_os("WAYLAND_SOCKET").is_none() {
        no_display();
        return None;
    }
    let gone = lp.clone();
    let Some(display) = Display::connect(lp, move || gone.quit()) else {
        no_display();
        return None;
    };
    if !display.has_layers() {
        eprintln!("{program}: this compositor does not offer the layer-shell protocol; run it inside a Trindle session");
        return None;
    }
    Some(display)
}

fn start_services(ctx: &Rc<Ctx>) {
    chosen::start();
    sni::start(ctx);
    notify::start(ctx);
}

fn start_extras(ctx: &Rc<Ctx>) {
    crate::corner::start(ctx);
    crate::polkit::start(ctx);
    crate::thunder::ask::start(&ctx.lp, &ctx.display);
    lid::start(ctx);
}

fn keep_up_to_date(lp: &Loop, ctx: &Rc<Ctx>, ring: &Rc<view::panel::Ring>) {
    {
        let c = ctx.clone();
        apps::watch(lp, move || c.tell(Do::AppsChanged));
    }
    lp.every(Duration::from_secs(crate::common::memory::TRIM_SECS.into()), || {
        crate::common::memory::give_back();
        Flow::Continue
    });
    lp.after(Duration::from_secs(8), tell_about_virtual_machine);
    {
        let c = ctx.clone();
        lp.after(Duration::from_secs(8), move || chip_waits::tell(&c.lp));
    }
    notify::clicker_again(lp.post(|(): ()| tell_about_carried_clicker()));
    lp.after(Duration::from_secs(8), tell_about_carried_clicker);
    {
        let weak = Rc::downgrade(ring);
        let how = if kept::kept() { crate::common::renewed::Renew::Leave } else { crate::common::renewed::Renew::InPlaceAs(&["--background"]) };
        crate::common::renewed::watch(lp, "trindle-ring", move || weak.upgrade().is_none_or(|r| r.resting()).then_some(how));
    }
}

fn serve_commands(bus: &Bus, lp: &Loop, tell: Post<Do>) -> Option<Served> {
    bus.serve(BUS_PATH, crate::common::caller::only_unboxed(bus, lp, Offer {
        name: BUS_NAME.into(),
        xml: XML.into(),
        call: Box::new(move |asked: Asked| {
            match asked.member().as_str() {
                "CloseRing" => {
                    tell.send(Do::CloseRing);
                }
                "Start" => {
                    let asked_for = asked.message().body().deserialize::<(Vec<String>, String)>().ok();
                    let Some((argv, token)) = asked_for.filter(|(argv, _)| crate::common::handed::startable(argv)) else {
                        return asked.fail(crate::common::caller::DENIED, "Not a part the desktop starts");
                    };
                    tell.send(Do::Start(argv, token));
                }
                other => return asked.fail("org.freedesktop.DBus.Error.UnknownMethod", &format!("No method {other}")),
            }
            asked.reply(&());
        }),
        props: Box::new(Props::new),
        set: None,
    })).ok()
}

impl Parts {
    fn make_icons(&self, id: Option<u64>) {
        let Some(id) = id else { return };
        let (back, late) = (self.ctx.clone(), self.ctx.clone());
        run::capture(&["trindle-icons", "--quiet"], None, move |_, _, _| back.tell(Do::IconsMade(id)));
        run::every(icons_run::WAIT, move || {
            late.tell(Do::IconsLate(id));
            false
        });
    }

    fn answer(&self, d: Do) {
        match d {
            Do::Command(words) => self.command(&words),
            Do::Notice(words) => self.notice.show(&words),
            Do::CloseRing => self.ring.close(),
            Do::Start(argv, token) => {
                crate::common::handed::start_as_the_desktop(&argv, &token);
            }
            Do::Redraw => {
                windows::moved();
                self.ring.redraw();
                self.redraw_strip();
            }
            Do::BarFace(f) => {
                for s in self.strips.borrow().iter() {
                    let f = f.clone();
                    s.change_if(Box::new(move |face| f(face)));
                }
            }
            Do::Status(panel) => self.ring.status(panel),
            Do::Over(over, x, w) => self.ring.over(over, x, w),
            Do::Pictures(key, x, w) => self.ring.pictures(key, x, w),
            Do::PopupGone => self.ring.popup_gone(),
            Do::BarMenu => self.ring.menu_button(),
            Do::BarWords => self.ring.show_words(),
            Do::BarKeys(take) => self.bar_keys(take),
            Do::BarKeysTo(on) => self.bar_keys_to(on),
            Do::ShowNote(id) => self.ring.show_note(id),
            Do::Face(f) => {
                self.ring.change(f);
                self.redraw_strip();
            }
            Do::FaceIf(f) => self.ring.change_if(f),
            Do::AppsChanged => {
                let run = self.icons.borrow_mut().changed();
                self.make_icons(run);
            }
            Do::AppsRead => {
                self.ring.reload_icons();
                self.ring.redraw();
                for s in self.strips.borrow().iter() {
                    s.reload_icons();
                }
            }
            Do::IconsLate(id) => {
                let (read, run) = self.icons.borrow_mut().late(id);
                if read {
                    self.ctx.reread_apps();
                }
                self.make_icons(run);
            }
            Do::IconsMade(id) => {
                let run = self.icons.borrow_mut().back(id);
                self.ctx.reread_apps();
                self.make_icons(run);
            }
            Do::OpenDrive(drive) => {
                if let Some(d) = &self.drives {
                    d.open(&drive);
                }
            }
        }
    }

    fn redraw_strip(&self) {
        for s in self.strips.borrow().iter() {
            s.redraw();
        }
    }

    fn bar_keys_to(&self, on: view::bar::Opener) {
        let strips = self.strips.borrow();
        let pressed = view::bar::pressed_screen();
        if let Some(s) = strips.iter().find(|s| s.screen().map(str::to_string) == pressed).or(strips.first()) {
            s.keyboard_on(true, Some(on));
        }
    }

    fn bar_keys(&self, take: bool) {
        let strips = self.strips.borrow();
        if take {
            if let Some(s) = strips.first() {
                view::bar::note_screen(s.screen());
                s.keyboard(true);
            }
            return;
        }
        for s in strips.iter() {
            s.keyboard(false);
        }
    }

    fn apply_style(&self) {
        let style = bar::Style::chosen();
        chosen::set_limit(style.shows_bar());
        if self.ring.use_popups(style.shows_bar()) {
            self.ring.close();
        }
        let mut strips = self.strips.borrow_mut();
        if style.opens_ring() {
            strips.clear();
            self.ring.set_bars(Vec::new());
            return;
        }
        let names = self.ctx.display.screens();
        let sized = names.len() == self.ctx.display.places().len();
        let have: Vec<Option<String>> = strips.iter().map(|s| s.screen().map(str::to_string)).collect();
        let want = bar::bars_wanted(&bar::Where::chosen(), &names, crate::common::main_screen::now().as_deref(), sized, &have);
        let (gone, new) = bar::bars_changed(&have, &want);
        for i in gone.into_iter().rev() {
            strips.remove(i);
        }
        for s in strips.iter() {
            s.restyle();
        }
        strips.extend(new.into_iter().filter_map(|screen| view::bar::Strip::start(&self.ctx, self.windows.clone(), screen)));
        strips.sort_by_key(|s| want.iter().position(|w| w.as_deref() == s.screen()));
        let bars: Vec<String> = strips.iter().filter_map(|s| s.screen().map(str::to_string)).collect();
        for s in strips.iter() {
            s.set_bars(bars.clone());
        }
        self.ring.set_bars(strips.iter().map(|s| s.screen().map(str::to_string)).collect());
    }

    fn restyle(&self) {
        self.apply_style();
        self.ring.restyle();
        self.notes.restyle();
        self.notice.restyle();
    }

    fn command(&self, words: &[String]) {
        let Ok(asked) = read(words) else { return };
        if !self.command_without_opening(&asked) {
            self.command_for_ring(&asked);
        }
    }

    fn command_without_opening(&self, asked: &Words) -> bool {
        if asked.has("favourites") {
            run::spawn(&["trindle-settings", "--panel", "ring"]);
            return true;
        }
        if asked.has("notes") {
            self.notes.take_keyboard();
            return true;
        }
        if asked.has("float") {
            float::take_keyboard();
            return true;
        }
        if asked.has("bar") {
            self.bar_keys(true);
            return true;
        }
        let r = &self.ring;
        if asked.has("shortcuts") {
            r.toggle_shortcuts();
            return true;
        }
        if asked.has("corners") {
            crate::corner::start(&self.ctx);
            return true;
        }
        if asked.has("background") {
            return true;
        }
        if asked.has("restyle") {
            self.restyle();
            return true;
        }
        false
    }

    fn command_for_ring(&self, asked: &Words) {
        let r = &self.ring;
        let open = || if !r.is_open() {
            r.open_fresh();
        };
        if asked.has("listen") {
            open();
            r.listen_now(crate::voice::MAX_SECONDS as u32);
            return;
        }
        if let Some(words) = &asked.say {
            open();
            r.heard_words(words);
            return;
        }
        if asked.has("power") {
            r.show_power_choice();
            return;
        }
        if asked.has("all") {
            open();
            r.show_all();
            return;
        }
        if asked.has("show-desktop") {
            if r.is_open() {
                r.close();
            }
            if let Some(w) = &self.windows {
                w.show_desktop();
            }
            return;
        }
        if r.is_open() {
            r.close();
        } else {
            r.open_fresh();
        }
    }
}

fn tell_about_virtual_machine() {
    let live = crate::common::boot::from_stick();
    let told = crate::common::files::trindle_config().join("virtual-machine-told");
    if live || told.exists() {
        return;
    }
    let Some(machine) = crate::common::graphics::virtual_machine() else { return };
    let (heading, body) = crate::common::graphics::vm_notice(&machine, crate::common::graphics::drawn_by_processor());
    notify::say_as("Trindle", "dialog-information-symbolic", heading, &body);
    let _ = crate::common::files::write_text(&told, "");
}

fn tell_about_carried_clicker() {
    if carried_clicker_due(crate::plugins::press_asks::carry_pending(), crate::plugins::press_asks::clicker_on) {
        notify::say_clicker();
    }
}

fn carried_clicker_due(pending: bool, on: impl FnOnce() -> Option<bool>) -> bool {
    pending && on() != Some(true)
}

#[cfg(test)]
mod carried_clicker_tests {
    #[test]
    fn the_carried_clicking_helper_is_told_while_the_carry_stands_and_is_not_kept() {
        assert!(super::carried_clicker_due(true, || Some(false)), "not told of a carry not yet kept");
        assert!(super::carried_clicker_due(true, || None), "not told when the compositor could not be asked");
        assert!(!super::carried_clicker_due(true, || Some(true)), "told of a carry already kept");
        assert!(!super::carried_clicker_due(false, || Some(false)), "told with no carry");
    }
}

#[cfg(test)]
pub mod stand;

#[cfg(test)]
pub(crate) mod shots {
    use crate::toolkit::theme::Theme;
    use crate::toolkit::ui::Ui;
    use crate::toolkit::widget::Node;

    pub fn save<M: Clone + 'static>(name: &str, node: Node<M>, size: (u32, u32)) {
        save_in(name, node, size, false);
    }

    pub fn save_in<M: Clone + 'static>(name: &str, node: Node<M>, (w, h): (u32, u32), light: bool) {
        let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/shots-b".into()));
        std::fs::create_dir_all(&out).unwrap();
        let theme = Theme::new(light, "");
        let scale = 2.0;
        let mut pix = tiny_skia::Pixmap::new((w as f32 * scale) as u32, (h as f32 * scale) as u32).unwrap();
        pix.fill(theme.bg.to_skia());
        let mut ui = Ui::new(node, theme);
        ui.paint(&mut pix.as_mut(), scale);
        pix.save_png(out.join(format!("{name}.png"))).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use super::*;
    use crate::toolkit::bus::testing::{own_daemon, until};

    #[test]
    fn a_ring_answers_the_desktops_word_on_its_first_turn_before_its_start_up_work() {
        use crate::common::desktop_word::tell;
        let lp = Loop::new();
        let pulse = RefCell::new(kept::tests::own_pulse());
        let mut word = kept::tests::own_word();
        let inbox = Inbox::new(&lp);
        hear_the_desktop(&lp, &inbox);
        assert!(tell(&mut word, &Word::Ring { words: vec!["--power".into()], own: false }));
        assert!(until(&lp, move || kept::tests::written(&mut pulse.borrow_mut()) >= 1), "words told a ring still starting were answered with no pulse");
        let heard: Rc<RefCell<Vec<Vec<String>>>> = Rc::default();
        let h = heard.clone();
        inbox.open(Rc::new(move |d| if let Do::Command(words) = d { h.borrow_mut().push(words) }));
        let h = heard.clone();
        assert!(until(&lp, move || !h.borrow().is_empty()), "words told the ring before its parts were built were lost");
        assert_eq!(*heard.borrow(), [vec!["--power".to_string()]]);
    }

    fn asked_by_another(lp: &Loop, address: &str, to: &str, method: &str, body: &[&str]) -> bool {
        let (address, to, method) = (address.to_string(), to.to_string(), method.to_string());
        let body: Vec<String> = body.iter().map(|b| b.to_string()).collect();
        let done = std::sync::Arc::new(std::sync::OnceLock::new());
        let d = done.clone();
        std::thread::spawn(move || d.set(std::process::Command::new("dbus-send")
            .args([format!("--bus={address}"), "--print-reply".into(), format!("--dest={to}"), BUS_PATH.into(), format!("{BUS_NAME}.{method}")])
            .args(body)
            .output().is_ok_and(|o| o.status.success())));
        let d = done.clone();
        assert!(until(lp, move || d.get().is_some()));
        done.get() == Some(&true)
    }

    #[test]
    fn the_bus_gives_the_ring_no_words_and_starts_parts_anew_for_any_program() {
        crate::common::needs::programs(&["dbus-send"]);
        let daemon = own_daemon();
        let lp = Loop::new();
        let ring = Bus::at(&lp, &daemon.1).unwrap();
        let _pulse = kept::tests::own_pulse();
        let inbox = Inbox::new(&lp);
        let _served = serve_commands(&ring, &lp, inbox.tell.clone()).expect("the ring's offer is served");
        let heard: Rc<RefCell<Vec<String>>> = Rc::default();
        let h = heard.clone();
        inbox.open(Rc::new(move |d| h.borrow_mut().push(match d {
            Do::Command(words) => words.join(" "),
            Do::CloseRing => "close".into(),
            Do::Start(argv, token) => format!("start {} ({token})", argv.join(" ")),
            _ => String::new(),
        })));
        let to = ring.unique_name();
        for body in ["array:string:--say,turn the wifi off", "array:string:--listen", "array:string:--power"] {
            assert!(!asked_by_another(&lp, &daemon.1, &to, "Run", &[body]), "Run {body} from another program was answered");
        }
        assert!(!asked_by_another(&lp, &daemon.1, &to, "FloatTurn", &["string:typer"]), "the bus still gives a plugin a turn");
        let own = Bus::at(&lp, &daemon.1).unwrap();
        let answered = Rc::new(Cell::new(None));
        let a = answered.clone();
        own.call(&to, BUS_PATH, BUS_NAME).method("Run", &(vec!["--power".to_string()],), false, Some(kept::ASK_WAIT), &lp, move |r| a.set(Some(r.is_ok())));
        let a = answered.clone();
        assert!(until(&lp, move || a.get().is_some()));
        assert_eq!(answered.get(), Some(false), "Trindle's own program gave the ring words over the bus");
        assert!(asked_by_another(&lp, &daemon.1, &to, "CloseRing", &[]), "a program outside every box could not put the ring away");
        let start = |argv: &str| asked_by_another(&lp, &daemon.1, &to, "Start", &[argv, "string:"]);
        assert!(!start("array:string:trindle-plugin,run,org.example.typer,shortcut"), "the ring started a plugin's run for another");
        assert!(!start("array:string:trindle-ring,--listen"), "the ring started itself to listen for another");
        assert!(start("array:string:trindle-settings,--panel,keyboard"), "Settings could not be started anew by the desktop");
        assert!(asked_by_another(&lp, &daemon.1, &to, "Start", &["array:string:trindle-ring,--restyle", "string:abc"]));
        let h = heard.clone();
        assert!(until(&lp, move || h.borrow().len() >= 3));
        assert_eq!(*heard.borrow(), ["close", "start trindle-settings --panel keyboard ()", "start trindle-ring --restyle (abc)"], "the ring acted on words it was not to take");
    }

    #[test]
    fn the_desktops_word_says_and_listens_only_for_the_persons_own_key() {
        use crate::common::desktop_word::tell;
        let lp = Loop::new();
        let mut word = kept::tests::own_word();
        let inbox = Inbox::new(&lp);
        hear_the_desktop(&lp, &inbox);
        let heard: Rc<RefCell<Vec<String>>> = Rc::default();
        let h = heard.clone();
        inbox.open(Rc::new(move |d| if let Do::Command(words) = d { h.borrow_mut().push(words.join(" ")) }));
        let ring = |w: &[&str], own: bool| Word::Ring { words: w.iter().map(|w| w.to_string()).collect(), own };
        for (w, own) in [(&["--listen"][..], false), (&["--say", "turn the wifi off"], false), (&["--power"], false), (&["--listen"], true), (&["--say", "lock"], true)] {
            assert!(tell(&mut word, &ring(w, own)));
        }
        let h = heard.clone();
        assert!(until(&lp, move || h.borrow().len() >= 3));
        assert_eq!(*heard.borrow(), ["--power", "--listen", "--say lock"], "a made-up key had the ring say or listen");
    }

    #[test]
    fn a_plugins_turn_is_heard_from_the_desktop_before_the_plugin_asks() {
        let src = crate::common::source::code(include_str!("float/mod.rs"));
        let (heard, read) = (src.find("crate::ring::kept::hear_desktop_now();"), src.find("hub.readable(conn);"));
        assert!(heard.is_some_and(|h| read.is_some_and(|r| h < r)), "a plugin's ask is read before the desktop's word");
        let shortcuts = crate::common::source::code(include_str!("../plugins/shortcuts.rs"));
        assert!(!shortcuts.contains("FloatTurn") && !crate::common::source::code(include_str!("../plugins/mod.rs")).contains("begin_turn"),
                "a plugin's run still asks the bus for a turn");
    }

    #[test]
    fn start_up_work_waits_for_words_already_asked() {
        let lp = Loop::new();
        let order: Rc<RefCell<Vec<&str>>> = Rc::default();
        let o = order.clone();
        let ring = lp.post(move |_: ()| o.borrow_mut().push("answered"));
        let bus = lp.post(move |_: ()| {
            ring.send(());
        });
        bus.send(());
        let (o, quit) = (order.clone(), lp.clone());
        after_answering(&lp, move || {
            o.borrow_mut().push("start-up work");
            quit.quit();
        });
        lp.run();
        assert_eq!(*order.borrow(), ["answered", "start-up work"]);
    }

    #[test]
    fn the_help_names_the_bars_option_only_with_the_bar() {
        let named = |bar: bool| super::options_named(bar).copied().collect::<Vec<_>>();
        assert_eq!(named(true), super::OPTIONS);
        assert_eq!(named(false).len() + 1, super::OPTIONS.len());
        assert!(!named(false).contains(&crate::common::ring_or_bar::BAR) && super::OPTIONS.contains(&crate::common::ring_or_bar::BAR));
    }

    #[test]
    fn the_ring_answers_before_its_start_up_reads_the_disk() {
        let code = include_str!("mod.rs");
        let start = &code[code.find("\nfn start(").unwrap()..];
        let start = &start[..start.find("\n}\n").unwrap()];
        let (before, after) = start.split_once("after_answering(lp, move || {").expect("nothing in start waits for the loop's first turn");
        for slow in ["start_extras(", "bring_back()", "crashes::watch(", "plugins::start(", "battery_alert::start(", "restart_box::start(", "outside::start(", "keep_up_to_date("] {
            assert!(!before.contains(slow) && after.contains(slow), "{slow} is done before the ring has answered");
        }
        let heard = &code[code.find("Word::Ring { words, own } => {").unwrap()..];
        let heard = &heard[..heard.find("tell.send(Do::Command(").unwrap()];
        assert!(heard.contains(&["kept::", "pulse();"].concat()), "words told the ring are not answered with a pulse as they are heard");
    }
}
