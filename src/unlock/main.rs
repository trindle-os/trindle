//! trindle-unlock.

#[macro_use]
#[path = "../said.rs"]
#[allow(dead_code)]
mod said;
mod chip;
mod fb;
mod fifo;
mod keys;
mod logo;
mod moving;
mod paint;
mod pointer;
mod spin;
mod system;
#[path = "../common/typed.rs"]
mod typed;
#[cfg(test)]
#[path = "../common/test_clock.rs"]
mod test_clock;
use trindle_shared::boot;
use std::io::Write;
use std::os::fd::AsFd;

use trindle_toolkit::common::eye;
use trindle_toolkit::t;

struct Words;

impl trindle_toolkit::host::Host for Words {
    fn words(&self) -> &'static [(&'static str, &'static str)] {
        &[("unlock.ftl", include_str!("../../share/lang/en/unlock.ftl"))]
    }
}

extern "C" fn give_words() {
    trindle_toolkit::host::set(&Words);
}

#[used]
#[link_section = ".init_array"]
static TOOLKIT_HOST: extern "C" fn() = give_words;

fn main() -> std::process::ExitCode {
    let first = std::env::args().nth(1).unwrap_or_default();
    match first.as_str() {
        "--spin" => return spin::run(spin::Kind::Starting),
        "--spin-closing" => return spin::run(spin::Kind::Closing),
        "--spin-between" => return spin::run(spin::Kind::Between),
        "--spin-stop" => return spin::stop(),
        "--pin-enrol" => return chip::enrol_first(std::env::args().nth(2).as_deref()),
        "--chip-setup" => return system::setup_first(std::env::args().nth(2).as_deref()),
        "--chip-started" => return system::started(),
        "--chip-clock" => return system::keep_clock(),
        "--chip-before-update" => return system::before_update(Some(system::HOOK_WAIT)),
        "--chip-after-update" => return system::after_update(Some(system::HOOK_WAIT)),
        "--chip-before-menu" => return system::before_update(None),
        "--chip-after-menu" => return system::after_update(None),
        "--chip-after-apt" => return system::after_apt(),
        _ => {}
    }
    moving::lock_memory();
    moving::note_stops();
    moving::none_left();
    let prompt = if first.is_empty() { t!("unlock-title-default").to_string() } else { first };
    // cryptroot names the disk it asks for.
    let disk = std::env::var("CRYPTTAB_SOURCE").ok();
    let way = chip::way(disk.as_deref());
    if let Some(key) = way.as_ref().and_then(chip::Way::quiet) {
        return hand_over(&key);
    }
    let code = way.as_ref().filter(|w| w.pin()).and_then(chip::Way::code);
    let over = disk.as_deref().and_then(|d| trindle_shared::luks_chip::read_header(std::fs::File::open(d).ok()?))
        .is_some_and(|h| chip::older_over(&h.uuid));
    let older = !over && way.as_ref().is_none_or(chip::Way::older_left);
    let refused = way.as_ref().filter(|w| !(w.older_left() || (w.pin() && w.approved()))).map(chip::Way::refused);
    let pin = chip::pin_sealed(way, disk.as_deref());
    let prompt = if pin.is_some() { t!("unlock-title-pin").to_string() } else { tidy(&prompt) };
    let mut pipe = if over { None } else { fifo::PassFifo::open() };
    let mut not_kept = None;
    if let Some(key) = pipe.as_mut().filter(|_| pin.is_none() && older).and_then(|p| p.wait_for_chip(&moving::STOPPED)) {
        match moving::moved(disk.as_deref(), key, None) {
            Some(key) => return hand_over(&key),
            None => {
                pipe = None;
                not_kept = Some(chip::changed(false));
            }
        }
    }
    if moving::stopped() {
        return hand_over(&[]);
    }
    let note = not_kept.or(refused).or_else(|| if pin.is_none() && older { chip::note(disk.as_deref()) } else { None });
    let why = note.as_deref().or(code.as_ref().map(|_| t!("unlock-code-check")));
    let alone = older && pin.is_none();
    let chip = pin.map(|sealed| chip::Pin::start(sealed, disk.clone()));
    let mut paused = Some(spin::pause());
    let asked = std::time::Instant::now();
    let plain = chip.is_some();
    let tried = chip::tried();
    let shown = code.as_ref().map(|c| c.at(now()));
    let answer = ask_on_screen(&prompt, why, chip, code.as_ref(), &mut pipe, alone.then_some(disk.as_deref()), &mut paused)
        .or_else(|| {
            let _paused = paused.take().unwrap_or_else(spin::pause);
            let question = why.map_or(prompt.clone(), |w| format!("{w}\n{prompt}"));
            let question = shown.map_or(question.clone(), |c| format!("{c}\n{question}"));
            keys::ask_plainly(&if plain { chip::plain_question(&question, tried) } else { question }, &mut pipe, &moving::STOPPED)
                .map(|typed| if plain { chip::pin_or_password(disk.as_deref(), typed, tried) } else { typed })
        });
    count_wait(asked);
    hand_over(&answer.unwrap_or_default())
}

fn count_wait(asked: std::time::Instant) {
    let waited = boot::seconds().map(|_| {
        let before: f64 = std::fs::read_to_string(boot::WAITED).ok()
            .and_then(|s| s.trim().parse().ok()).unwrap_or(0.0);
        before + asked.elapsed().as_secs_f64()
    });
    if let Some(w) = waited {
        let _ = std::fs::write(boot::WAITED, format!("{w:.2}\n"));
    }
}

fn hand_over(key: &[u8]) -> std::process::ExitCode {
    let none_left = moving::none_left();
    if !none_left {
        eprintln!("trindle-unlock: a look at the disk could not be closed, so no key is handed on");
    }
    if !none_left || key.is_empty() || moving::stopped() {
        return std::process::ExitCode::FAILURE;
    }
    give(key)
}

fn give(key: &[u8]) -> std::process::ExitCode {
    let out = std::io::stdout().as_fd().try_clone_to_owned().map(std::fs::File::from);
    match out.and_then(|mut out| out.write_all(key)) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(_) => std::process::ExitCode::FAILURE,
    }
}

fn tidy(prompt: &str) -> String {
    let p = prompt.trim().trim_end_matches(':').trim();
    let l = p.to_lowercase();
    if p.is_empty() || l.contains("passphrase for") || l.contains("unlock disk") || l == "enter passphrase" {
        t!("unlock-title-encryption").to_string()
    } else {
        p.to_string()
    }
}

fn leave(off: bool) -> ! {
    // SAFETY: neither call touches memory of ours. sync flushes what is
    // written; reboot does not return unless the kernel refuses.
    unsafe {
        libc::sync();
        libc::reboot(if off { libc::RB_POWER_OFF } else { libc::RB_AUTOBOOT });
    }
    std::process::exit(1);
}

fn left_showing(show: bool, used: std::time::Instant, now: std::time::Instant) -> bool {
    show && eye::rested(used, now)
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn ask_on_screen(prompt: &str, why: Option<&str>, chip: Option<chip::Pin>, code: Option<&chip::Shown>, pipe: &mut Option<fifo::PassFifo>,
                 older: Option<Option<&str>>, paused: &mut Option<spin::Paused>) -> Option<keys::Secret> {
    let mut asking = Asking::open(prompt, why, chip, code, pipe)?;
    asking.older = older.map(|d| d.map(String::from));
    asking.paused = Some(paused);
    match until_end(&mut asking, &moving::STOPPED) {
        End::Answer(key) => Some(key),
        End::Leave(off) => asking.leave_from(off),
        End::Fault => None,
    }
}

enum End {
    Answer(keys::Secret),
    Leave(bool),
    Fault,
}

trait Rounds {
    fn round(&mut self) -> Option<Next>;
    fn moving(&mut self) -> &mut Option<Moving>;
    fn waits(&mut self);
}

type Moving = std::thread::JoinHandle<Option<keys::Secret>>;

impl Rounds for Asking<'_> {
    fn round(&mut self) -> Option<Next> {
        Asking::round(self)
    }

    fn moving(&mut self) -> &mut Option<Moving> {
        &mut self.moving
    }

    fn waits(&mut self) {
        if let Some(paused) = self.paused.as_mut() {
            **paused = None;
        }
    }
}

fn until_end(asked: &mut impl Rounds, stopped: &std::sync::atomic::AtomicBool) -> End {
    let end = loop {
        if stopped.load(std::sync::atomic::Ordering::SeqCst) {
            break End::Fault;
        }
        match asked.round() {
            None => break End::Fault,
            Some(Next::Ask) => {}
            Some(Next::Answer(key)) => break End::Answer(key),
            Some(Next::Leave(off)) => break End::Leave(off),
        }
    };
    let moving = asked.moving().take();
    if moving.as_ref().is_some_and(|m| !m.is_finished()) {
        asked.waits();
    }
    let moved = moving.and_then(|m| m.join().ok().flatten());
    match (end, moved) {
        (End::Answer(_), Some(key)) => End::Answer(key),
        (end, _) => end,
    }
}

enum Next {
    Ask,
    Answer(keys::Secret),
    Leave(bool),
}

struct Asking<'a> {
    screen: fb::Screen,
    tty: keys::Tty,
    mouse: pointer::Pointer,
    pipe: &'a mut Option<fifo::PassFifo>,
    prompt: String,
    why: Option<String>,
    chip: Option<chip::Pin>,
    code: Option<&'a chip::Shown>,
    shown: Option<String>,
    typed: keys::Typed,
    show: bool,
    used: std::time::Instant,
    red: Option<&'static str>,
    eye: paint::Spot,
    drawn: Option<(f32, f32)>,
    looked: std::time::Instant,
    older: Option<Option<String>>,
    new_pin: Option<(keys::Secret, moving::Ready, chip::NewPin)>,
    moving: Option<std::thread::JoinHandle<Option<keys::Secret>>>,
    paused: Option<&'a mut Option<spin::Paused>>,
}

impl<'a> Asking<'a> {
    fn open(prompt: &str, why: Option<&str>, chip: Option<chip::Pin>, code: Option<&'a chip::Shown>, pipe: &'a mut Option<fifo::PassFifo>) -> Option<Asking<'a>> {
        let mut screen = fb::Screen::open()?;
        let tty = keys::Tty::raw()?;
        let mouse = pointer::Pointer::open(screen.width, screen.height);
        let typed = keys::Typed::default();
        let used = std::time::Instant::now();
        let before = screen.on_screen();
        let shown = code.map(|c| c.at(now()));
        let eye = paint::draw_fading(&mut screen, &before, prompt, &typed, false, paint::Lines { why, code: shown.as_deref(), red: None, secret: false }, None);
        Some(Asking { screen, tty, mouse, pipe, prompt: prompt.into(), why: why.map(Into::into), chip, code, shown, typed, show: false, used, red: None,
                      eye, drawn: None, looked: std::time::Instant::now(), older: None, new_pin: None, moving: None, paused: None })
    }

    fn wait(&mut self) -> (Vec<libc::pollfd>, Option<usize>, usize) {
        let mut waiting = vec![libc::pollfd { fd: self.tty.fd(), events: libc::POLLIN, revents: 0 }];
        let piped = self.pipe.as_ref().map(|p| {
            waiting.push(libc::pollfd { fd: p.fd(), events: libc::POLLIN, revents: 0 });
            waiting.len() - 1
        });
        let mice = waiting.len();
        waiting.extend(self.mouse.fds().into_iter().map(|fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 }));
        // SAFETY: `waiting` is a live array of exactly that many pollfd, and
        // every descriptor in it is held open by `tty`, `pipe` or `mouse`.
        let ready = unsafe { libc::poll(waiting.as_mut_ptr(), waiting.len() as libc::nfds_t, 1000) };
        if ready < 0 && std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
            waiting.truncate(1);
            waiting[0].revents = libc::POLLIN;
        }
        if self.looked.elapsed() >= std::time::Duration::from_secs(1) {
            self.mouse.rescan();
            self.looked = std::time::Instant::now();
        }
        (waiting, piped, mice)
    }

    fn chip_key(&mut self, waiting: &[libc::pollfd], piped: Option<usize>) -> Option<keys::Secret> {
        if piped.and_then(|i| waiting.get(i)).is_some_and(|w| w.revents != 0) {
            if let Some(key) = self.pipe.as_mut().and_then(fifo::PassFifo::take) {
                if let Some(disk) = self.older.clone().filter(|_| self.new_pin.is_none()) {
                    *self.pipe = None;
                    self.moving = Some(std::thread::spawn(move || moving::moved(disk.as_deref(), key, None)));
                    return None;
                }
                paint::goodbye(&mut self.screen);
                return Some(key);
            }
        }
        None
    }

    fn moved_key(&mut self) -> Option<keys::Secret> {
        if !self.moving.as_ref().is_some_and(std::thread::JoinHandle::is_finished) {
            return None;
        }
        match self.moving.take()?.join().ok().flatten() {
            Some(key) => {
                paint::goodbye(&mut self.screen);
                Some(key)
            }
            None => {
                self.why = Some(chip::changed(false));
                None
            }
        }
    }

    fn mouse_news(&mut self, waiting: &[libc::pollfd], mice: usize) -> (bool, bool) {
        let (mut changed, mut moved) = (false, false);
        for w in waiting.iter().skip(mice).filter(|w| w.revents != 0) {
            for happened in self.mouse.read(w.fd) {
                match happened {
                    pointer::Happened::Moved => moved = true,
                    pointer::Happened::Clicked(x, y) => {
                        if self.eye.holds(x, y) && self.new_pin.is_none() {
                            self.show = !self.show;
                            self.used = std::time::Instant::now();
                            changed = true;
                        }
                    }
                }
            }
        }
        (changed, moved)
    }

    fn press(&mut self) -> Option<Next> {
        match self.tty.next()? {
            keys::Key::Char(c) => {
                self.typed.push(c);
            }
            keys::Key::Backspace => self.typed.pop(),
            keys::Key::Clear if self.typed.is_empty() && self.new_pin.is_some() => {
                let (key, _, _) = self.new_pin.take()?;
                paint::goodbye(&mut self.screen);
                return Some(Next::Answer(key));
            }
            keys::Key::Clear => self.typed.zeroize(),
            keys::Key::Show if self.new_pin.is_some() => {}
            keys::Key::Show => self.show = !self.show,
            key @ (keys::Key::Restart | keys::Key::Off) => {
                paint::goodbye(&mut self.screen);
                return Some(Next::Leave(matches!(key, keys::Key::Off)));
            }
            keys::Key::Enter => {
                if self.typed.is_empty() {
                    self.red = Some(t!("unlock-type-first"));
                } else if let Some(key) = self.entered() {
                    paint::goodbye(&mut self.screen);
                    return Some(Next::Answer(key));
                }
            }
        }
        if !self.typed.is_empty() {
            self.red = None;
        }
        Some(Next::Ask)
    }

    fn entered(&mut self) -> Option<keys::Secret> {
        let typed = self.typed.take();
        if let Some((_, _, asked)) = self.new_pin.as_mut() {
            let answer = asked.enter(&typed);
            self.prompt = asked.title().into();
            let (key, ready, _) = match answer {
                chip::Asked::Again => return None,
                _ => self.new_pin.take()?,
            };
            return Some(match answer {
                chip::Asked::Pin(pin) => {
                    ready.finish(&key, Some(&pin));
                    key
                }
                _ => key,
            });
        }
        let Some(pin) = self.chip.as_mut() else { return Some(keys::into_key(typed)) };
        match pin.try_pin(&typed) {
            chip::Tried::Key(key) => Some(key),
            chip::Tried::Older(key) => self.older_opened(key, &typed),
            chip::Tried::Password => Some(keys::into_key(typed)),
            chip::Tried::Again => {
                self.red = Some(t!("unlock-pin-wrong"));
                None
            }
            chip::Tried::Instead(why) => {
                self.chip = None;
                self.prompt = t!("unlock-title-encryption").into();
                self.why = Some(why);
                None
            }
        }
    }

    fn older_opened(&mut self, key: keys::Secret, typed: &str) -> Option<keys::Secret> {
        let disk = self.chip.as_ref().and_then(|c| c.disk.clone());
        if moving::waiting(disk.as_deref()) {
            return Some(key);
        }
        let ready = if trindle_shared::chip_pin::way::new_pin_shaped(typed) {
            return moving::moved(disk.as_deref(), key, Some(typed)).or_else(|| self.not_kept());
        } else {
            moving::prepare(disk.as_deref(), &key)
        };
        let Some(ready) = ready else { return self.not_kept() };
        let asked = chip::NewPin::default();
        self.chip = None;
        self.show = false;
        self.prompt = asked.title().into();
        self.why = Some(t!("unlock-new-pin-why").into());
        self.new_pin = Some((key, ready, asked));
        None
    }

    fn not_kept(&mut self) -> Option<keys::Secret> {
        self.chip = None;
        self.prompt = t!("unlock-title-encryption").into();
        self.why = Some(chip::changed(false));
        None
    }

    fn round(&mut self) -> Option<Next> {
        let (waiting, piped, mice) = self.wait();
        let why = self.why.clone();
        if let Some(key) = self.chip_key(&waiting, piped).or_else(|| self.moved_key()) {
            return Some(Next::Answer(key));
        }
        let (mut changed, moved) = self.mouse_news(&waiting, mice);
        changed |= self.why != why;
        let was_red = self.red;
        if waiting[0].revents != 0 {
            changed = true;
            self.used = std::time::Instant::now();
            match self.press()? {
                Next::Ask => {}
                done => return Some(done),
            }
        }
        let shown = self.code.map(|c| c.at(now()));
        if shown != self.shown {
            self.shown = shown;
            changed = true;
        }
        if left_showing(self.show, self.used, std::time::Instant::now()) {
            self.show = false;
            changed = true;
        }
        let at = self.mouse.seen.then_some(self.mouse.at);
        if changed {
            let lines = paint::Lines { why: self.why.as_deref(), red: self.red, code: self.shown.as_deref(), secret: self.new_pin.is_some() };
            self.eye = if self.red != was_red {
                let before = self.screen.drawing();
                paint::draw_fading(&mut self.screen, &before, &self.prompt, &self.typed, self.show, lines, at)
            } else {
                paint::draw(&mut self.screen, &self.prompt, &self.typed, self.show, lines, at)
            };
            self.drawn = at;
        } else if let (true, Some(to)) = (moved, at) {
            paint::move_pointer(&mut self.screen, self.drawn, to);
            self.drawn = at;
        }
        Some(Next::Ask)
    }

    fn leave_from(self, off: bool) -> ! {
        let Asking { screen, tty, typed, new_pin, .. } = self;
        drop(new_pin);
        drop(typed);
        drop(tty);
        drop(screen);
        leave(off)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Told {
        ends: Option<Option<Next>>,
        rounds: u32,
        moving: Option<Moving>,
        closed: std::sync::Arc<std::sync::atomic::AtomicBool>,
        waited: Vec<bool>,
        waiting: std::sync::Arc<std::sync::atomic::AtomicBool>,
    }

    impl Told {
        fn new(ends: Option<Next>, moved: bool) -> Told {
            let closed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let seen = closed.clone();
            let waiting = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let waited_for = waiting.clone();
            let moving = std::thread::spawn(move || {
                crate::test_clock::until(crate::test_clock::TURNS, || waited_for.load(std::sync::atomic::Ordering::SeqCst));
                seen.store(true, std::sync::atomic::Ordering::SeqCst);
                moved.then(|| keys::Secret::new(b"moved".to_vec()))
            });
            Told { ends: Some(ends), rounds: 0, moving: Some(moving), closed, waited: Vec::new(), waiting }
        }
    }

    impl Rounds for Told {
        fn round(&mut self) -> Option<Next> {
            self.rounds += 1;
            if self.rounds < 2 { Some(Next::Ask) } else { self.ends.take().expect("asked once more after the end") }
        }

        fn moving(&mut self) -> &mut Option<Moving> {
            &mut self.moving
        }

        fn waits(&mut self) {
            self.waited.push(self.closed.load(std::sync::atomic::Ordering::SeqCst));
            self.waiting.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    }

    #[test]
    fn every_way_out_of_the_box_waits_for_a_move_beside_it() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let typed = || Some(Next::Answer(keys::Secret::new(b"typed".to_vec())));
        let quiet = AtomicBool::new(false);
        for (ends, moved, want) in [(typed(), true, "moved"), (typed(), false, "typed"), (Some(Next::Leave(true)), true, "leave"), (None, true, "fault")] {
            let mut told = Told::new(ends, moved);
            let end = until_end(&mut told, &quiet);
            assert!(told.closed.load(Ordering::SeqCst) && told.moving.is_none(), "{want}: the move was waited for");
            assert_eq!(told.waited, [false], "{want}: the mark was set turning once, before the move ended");
            let got = match &end {
                End::Answer(key) => std::str::from_utf8(key).unwrap(),
                End::Leave(true) => "leave",
                End::Leave(false) => "restart",
                End::Fault => "fault",
            };
            assert_eq!(got, want);
        }
        let mut told = Told::new(typed(), true);
        assert!(matches!(until_end(&mut told, &AtomicBool::new(true)), End::Fault), "a signal ends the box as a fault");
        assert!(told.closed.load(Ordering::SeqCst) && told.rounds == 0 && told.waited == [false], "and the move is waited for all the same");
    }
    use std::time::Duration;

    fn made_up_box(pipe: &mut Option<fifo::PassFifo>) -> (Asking<'_>, std::fs::File) {
        let (tty, typing) = keys::Tty::pair();
        let screen = fb::Screen::in_memory(640, 480);
        let mouse = pointer::Pointer::open(640, 480);
        let now = crate::test_clock::origin() + Duration::from_secs(24 * 3600);
        let asking = Asking { screen, tty, mouse, pipe, prompt: "PIN".into(), why: None, chip: None, code: None, shown: None, typed: keys::Typed::default(),
                              show: false, used: now, red: None, eye: paint::Spot::NONE, drawn: None, looked: now, older: None, new_pin: None, moving: None,
                              paused: None };
        (asking, typing)
    }

    fn type_in(asking: &mut Asking, typing: &mut std::fs::File, keys: &str) -> Option<Next> {
        typing.write_all(keys.as_bytes()).unwrap();
        let mut last = None;
        for _ in keys.chars() {
            last = asking.press();
            if !matches!(last, Some(Next::Ask)) {
                break;
            }
        }
        last
    }

    fn answered(next: Option<Next>) -> Option<Vec<u8>> {
        match next {
            Some(Next::Answer(key)) => Some(key.to_vec()),
            _ => None,
        }
    }

    #[test]
    fn the_new_pin_is_asked_twice_and_skipping_it_still_starts() {
        let mut pipe = None;
        for (typed, why) in [("246810\r246810\r", "typed twice the same"), ("\u{15}", "skipped on the empty box"),
                             ("246810\r135790\r", "not the same twice"), ("12\r", "too short")] {
            let (mut asking, mut typing) = made_up_box(&mut pipe);
            asking.new_pin = Some((keys::Secret::new(b"older key".to_vec()), moving::Ready::made_up(), chip::NewPin::default()));
            asking.why = Some(t!("unlock-new-pin-why").into());
            assert_eq!(answered(type_in(&mut asking, &mut typing, typed)).as_deref(), Some(&b"older key"[..]), "{why}");
            assert!(asking.new_pin.is_none(), "{why}");
        }
        let (mut asking, mut typing) = made_up_box(&mut pipe);
        asking.new_pin = Some((keys::Secret::new(b"older key".to_vec()), moving::Ready::made_up(), chip::NewPin::default()));
        assert!(matches!(type_in(&mut asking, &mut typing, "246810\r"), Some(Next::Ask)));
        assert_eq!(asking.prompt, t!("unlock-new-pin-again"), "asked a second time");
    }

    #[test]
    fn a_waiting_pin_disk_is_opened_and_asked_for_no_new_pin() {
        let dir = trindle_shared::files::private_temp("waiting-pin").unwrap();
        let disk = dir.join("disk");
        moving::tests::header_file(&disk, &[moving::tests::CLEVIS]);
        let mut pipe = None;
        for typed in ["2468", "246810"] {
            let (mut asking, _typing) = made_up_box(&mut pipe);
            let token = trindle_shared::chip_pin::Token { slot: 1, public: vec![1], private: vec![2], primary: vec![] };
            asking.chip = Some(chip::Pin { sealed: chip::Sealed::Old(token, String::new()), disk: disk.to_str().map(String::from), wrong: 0 });
            let key = asking.older_opened(keys::Secret::new(b"older key".to_vec()), typed);
            assert_eq!(key.map(|k| k.to_vec()), Some(b"older key".to_vec()), "{typed}");
            assert!(asking.new_pin.is_none() && asking.why.is_none() && asking.prompt == "PIN", "{typed}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_older_key_of_a_start_not_kept_for_the_move_is_let_go() {
        let mut pipe = None;
        for typed in ["2468", "246810"] {
            let (mut asking, _typing) = made_up_box(&mut pipe);
            assert!(asking.older_opened(keys::Secret::new(b"older key".to_vec()), typed).is_none(), "{typed}");
            assert_eq!(asking.prompt, t!("unlock-title-encryption"));
            assert_eq!(asking.why, Some(chip::changed(false)));
            assert!(asking.chip.is_none() && asking.new_pin.is_none());
        }
    }

    #[test]
    fn a_disk_password_left_showing_hides_after_half_a_minute_without_a_key() {
        let t = crate::test_clock::origin();
        assert!(!left_showing(true, t, t + Duration::from_secs(29)));
        assert!(left_showing(true, t, t + eye::REST));
        assert!(!left_showing(true, t + Duration::from_secs(20), t + eye::REST));
        assert!(!left_showing(false, t, t + Duration::from_secs(600)));
    }

    #[test]
    fn the_prompt_is_kept_short_and_plain() {
        assert_eq!(tidy("Please unlock disk sda3_crypt:"), "Enter disk password");
        assert_eq!(tidy("  Enter passphrase: "), "Enter disk password");
        assert_eq!(tidy("Disk password"), "Disk password");
    }

    #[test]
    fn the_box_follows_the_language_and_falls_back_word_by_word() {
        use trindle_toolkit::lang::{english, with_catalogue, Bundle, Catalogue};
        let french = Bundle::from_text("fr", "unlock-title-encryption = Saisir le mot de passe de chiffrement\nunlock-hide = Cacher\n");
        with_catalogue(Catalogue::new(french, english()), || {
            assert_eq!(tidy("Please unlock disk sda3_crypt:"), "Saisir le mot de passe de chiffrement");
            assert_eq!((t!("unlock-hide"), t!("unlock-show")), ("Cacher", "Show"), "a word French lacks is English");
        });
    }
}
