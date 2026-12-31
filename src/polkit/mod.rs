//! The polkit authentication agent for the session, run inside the ring.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::ffi::CStr;
use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::rc::{Rc, Weak};
use std::time::Duration;

use zbus::zvariant::{OwnedValue, Value};
use zeroize::Zeroizing;

use crate::toolkit::t;
use crate::common::drive_leave::AUTHORITY;
use crate::common::pocketkey;
use crate::common::password_ask::ACTION as ASK_ACTION;
use crate::common::refused::ADMIN_ACTION;
use crate::common::run::{self, Proc};
use crate::ring::ctx::Ctx;
use crate::toolkit::bus::{Asked, Bus, Failed, Offer, Served};
use crate::toolkit::event::{Flow, Loop, Post};
use crate::toolkit::theme;
use crate::toolkit::ui::{App, Shown};
use crate::toolkit::tiles::tile_head;
use crate::toolkit::widget::{button, card, column, drawing, label, layers, main_action, note, placed, row, secret_entry, space, spinner, Length, Node, SecretText, Tone};
use crate::toolkit::window::{Display, Edges, Keys, Kind, Layer, Panel};

const AGENT_PATH: &str = "/org/trindle/PolicyKit1/AuthenticationAgent";
const AGENT: &str = "org.freedesktop.PolicyKit1.AuthenticationAgent";
const AGENT_XML: &str = r#"<interface name="org.freedesktop.PolicyKit1.AuthenticationAgent"><method name="BeginAuthentication"><arg type="s" name="action_id" direction="in"/><arg type="s" name="message" direction="in"/><arg type="s" name="icon_name" direction="in"/><arg type="a{ss}" name="details" direction="in"/><arg type="s" name="cookie" direction="in"/><arg type="a(sa{sv})" name="identities" direction="in"/></method><method name="CancelAuthentication"><arg type="s" name="cookie" direction="in"/></method></interface>"#;
const TRIES: u32 = 3;
const REGISTER_WAIT: Duration = Duration::from_secs(10);
const HELPERS: [&str; 3] = ["/usr/lib/polkit-1/polkit-agent-helper-1", "/usr/libexec/polkit-agent-helper-1",
                            "/usr/lib/policykit-1/polkit-agent-helper-1"];
const LOGIN_WIDTH: f32 = 460.0;
const LOGIN_PADDING: f32 = 24.0;
const BACKDROP: f32 = 0.55;

const CANCELLED: &str = "Cancelled";
const CALLER: &str = "polkit.caller-pid";

fn look() -> theme::Theme {
    theme::held()
}

fn said_for(action: &str, message: &str, details: &HashMap<String, String>) -> String {
    said_with(action, message, details, std::path::Path::new(POLICIES), &std::env::var("LANG").unwrap_or_default(), &root_command_line)
}

const COMMAND_LINE_MOST: u64 = 64 * 1024;

fn root_command_line(pid: u32) -> Option<Vec<u8>> {
    use std::io::Read;
    use std::os::fd::AsRawFd;
    let dir = std::fs::File::open(format!("/proc/{pid}")).ok()?;
    let at = |name: &str| format!("/proc/self/fd/{}/{name}", dir.as_raw_fd());
    let root = || std::fs::read_to_string(at("status")).ok().is_some_and(|s| effective_uid(&s) == Some(0));
    if !root() {
        return None;
    }
    let mut line = Vec::new();
    std::fs::File::open(at("cmdline")).ok()?.take(COMMAND_LINE_MOST + 1).read_to_end(&mut line).ok()?;
    root().then_some(line)
}

fn effective_uid(status: &str) -> Option<u32> {
    status.lines().find_map(|l| l.strip_prefix("Uid:"))?.split_whitespace().nth(1)?.parse().ok()
}

const POLICIES: &str = "/usr/share/polkit-1/actions";

fn said_with(action: &str, message: &str, details: &HashMap<String, String>, policies: &std::path::Path, lang: &str,
             command_line: &dyn Fn(u32) -> Option<Vec<u8>>) -> String {
    use crate::common::admin_words;
    if action == ADMIN_ACTION || action.starts_with(&format!("{ADMIN_ACTION}.")) {
        match action.strip_prefix(ADMIN_ACTION) {
            Some(".smb-new") => return crate::toolkit::t!("polkit-step-smb-new").to_string(),
            Some(".smb-outside") => return crate::toolkit::t!("polkit-step-smb-outside").to_string(),
            _ => {}
        }
        let pid: Option<u32> = details.get(CALLER).and_then(|p| p.parse().ok());
        let line = pid.and_then(command_line).filter(|c| c.len() as u64 <= COMMAND_LINE_MOST);
        return line.and_then(|c| crate::common::run::admin_command(&c))
            .filter(|(step, _)| admin_words::step_fits(action, step))
            .and_then(|(step, given)| admin_words::said(&step, &given))
            .unwrap_or_else(|| crate::toolkit::t!("polkit-step-internal").to_string());
    }
    if let Some(drive) = crate::common::drive_leave::said(action, message, details) {
        return drive;
    }
    if admin_words::bare(message) || action == "org.freedesktop.policykit.exec" {
        if let Some(words) = admin_words::asked_by(action, details, policies, lang) {
            return words;
        }
    }
    message.to_string()
}

type Begin = (String, String, String, HashMap<String, String>, String, Vec<(String, HashMap<String, OwnedValue>)>);

fn name_of(uid: u32) -> String {
    // SAFETY: pw_name is set for every entry getpwuid returns, and the string
    // is copied before anything else touches the database.
    unsafe {
        let p = libc::getpwuid(uid);
        if p.is_null() {
            return uid.to_string();
        }
        CStr::from_ptr((*p).pw_name).to_string_lossy().to_string()
    }
}

fn group_members(gid: u32) -> Vec<String> {
    let mut out = Vec::new();
    // SAFETY: gr_mem is an array of string pointers ending in a null one, which
    // is what stops the walk. The entry is read before anything else touches
    // the group database.
    unsafe {
        let g = libc::getgrgid(gid);
        if g.is_null() {
            return out;
        }
        let mut m = (*g).gr_mem;
        while !m.is_null() && !(*m).is_null() {
            out.push(CStr::from_ptr(*m).to_string_lossy().to_string());
            m = m.add(1);
        }
    }
    out
}

fn pick_user(identities: &[(String, HashMap<String, OwnedValue>)]) -> Option<u32> {
    // SAFETY: asks the kernel for this process's own user id.
    let me = unsafe { libc::getuid() };
    let number = |d: &HashMap<String, OwnedValue>, k: &str| d.get(k).and_then(|v| u32::try_from(v).ok());
    let mut users = Vec::new();
    for (kind, details) in identities {
        match kind.as_str() {
            "unix-user" => users.extend(number(details, "uid")),
            "unix-group" => {
                if let Some(gid) = number(details, "gid") {
                    users.extend(group_members(gid).iter().filter_map(|n| crate::common::files::uid_of(n)));
                }
            }
            _ => {}
        }
    }
    if users.contains(&me) { Some(me) } else { users.first().copied() }
}

fn unescape(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'\\' || i + 1 == b.len() {
            out.push(b[i]);
            i += 1;
            continue;
        }
        i += 1;
        let c = b[i];
        i += 1;
        match c {
            b'0'..=b'7' => {
                let mut v = (c - b'0') as u32;
                let mut n = 1;
                while n < 3 && i < b.len() && (b'0'..=b'7').contains(&b[i]) {
                    v = v * 8 + (b[i] - b'0') as u32;
                    i += 1;
                    n += 1;
                }
                out.push(v as u8);
            }
            b'b' => out.push(8),
            b'f' => out.push(12),
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b't' => out.push(b'\t'),
            b'v' => out.push(11),
            other => out.push(other),
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[derive(Clone)]
enum Msg {
    Pass(SecretText),
    Allow,
    Cancel,
}

enum Out {
    Answer(Zeroizing<String>),
    Cancel,
}

struct Prompt {
    title: Option<String>,
    message: String,
    note: String,
    password: Zeroizing<String>,
    problem: Option<String>,
    waiting: bool,
    turn: u32,
    behind: usize,
    out: Post<Out>,
}

impl App for Prompt {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Pass(t) => {
                if !self.waiting {
                    self.password = Zeroizing::new(t.to_string());
                }
            }
            Msg::Allow => {
                if self.waiting {
                    return;
                }
                if self.password.is_empty() {
                    self.problem = Some(t!("common-password-first").into());
                    return;
                }
                self.waiting = true;
                let password = std::mem::replace(&mut self.password, Zeroizing::new(String::new()));
                self.out.send(Out::Answer(password));
            }
            Msg::Cancel => {
                self.out.send(Out::Cancel);
            }
        }
    }

    fn view(&self) -> Node<Msg> {
        let password = secret_entry(&self.password, "", Msg::Pass).key("pass").spoken(self.note.clone())
            .first().grab(self.turn).off(self.waiting).width(Length::Fill);
        let password = if self.waiting { password } else { password.on_submit(Msg::Allow) };
        let problem = self.problem.as_ref().map(|p| label(p.clone()).tone(Tone::Problem).width(Length::Fill));
        let waiting = (self.behind > 0).then(|| note(t!("polkit-waiting-behind", n = self.behind)).width(Length::Fill));
        let allow_button = main_action(crate::common::icons::CONFIRM_ICON, t!("polkit-allow")).off(self.waiting);
        let allow_button = if self.waiting { allow_button } else { allow_button.on_press(Msg::Allow) };
        let mut buttons = vec![space()];
        if self.waiting {
            buttons.push(spinner());
        }
        buttons.push(button(crate::common::icons::CLOSE_ICON, t!("polkit-cancel")).on_press(Msg::Cancel));
        buttons.push(allow_button);
        let mut rows = vec![
            tile_head("dialog-password-symbolic", self.title.clone().unwrap_or_else(|| t!("polkit-title").into()), vec![]),
        ];
        if !self.message.is_empty() {
            rows.push(label(self.message.clone()).dialog_message().width(Length::Fill));
        }
        rows.extend([note(self.note.clone()).width(Length::Fill), password]);
        rows.extend(problem);
        rows.extend(waiting);
        rows.push(row(buttons).gap(8.0).width(Length::Fill));
        let login = card(column(rows).gap(theme::sheet().gap).padding(LOGIN_PADDING - theme::sheet().card_padding)).width(Length::Fixed(LOGIN_WIDTH)).floats();
        let backdrop = drawing((0.0, 0.0), "", |canvas, pen| {
            canvas.fill(theme::alpha(pen.theme.shadow, BACKDROP).to_skia());
        }).width(Length::Fill).height(Length::Fill);
        layers(vec![backdrop, placed(login, |(w, h), (aw, ah)| (((aw - w) / 2.0).max(0.0), ((ah - h) / 2.0).max(0.0)))])
            .on_escape(Msg::Cancel)
    }
}

struct Request {
    agent: Weak<Agent>,
    me: Weak<Request>,
    lp: Loop,
    asked: RefCell<Option<Asked>>,
    cookie: String,
    user: String,
    message: String,
    title: Option<String>,
    said: RefCell<String>,
    tries: Cell<u32>,
    run: Cell<u64>,
    pending_problem: RefCell<Option<String>>,
    finished: Cell<bool>,
    helper: RefCell<Option<Proc>>,
    input: RefCell<Option<File>>,
    shown: RefCell<Option<Rc<dyn Asking>>>,
    out: Post<Out>,
    note: Option<String>,
    caller: Option<u32>,
    behind: Cell<usize>,
}

impl Request {
    fn new(agent: &Rc<Agent>, asked: Asked, action: &str, message: &str, cookie: String, uid: u32, caller: Option<u32>) -> Rc<Request> {
        let user = name_of(uid);
        let (title, message) = if action == ASK_ACTION { (Some(message.to_string()), "") } else { (None, message) };
        // SAFETY: asks the kernel for this process's own user id.
        let said = if title.is_some() && uid == unsafe { libc::getuid() } { t!("polkit-ask-password").to_string() } else { t!("polkit-password-for", user = &user) };
        Rc::new_cyclic(|me: &Weak<Request>| {
            let w = me.clone();
            let out = agent.lp.post(move |o: Out| {
                let Some(r) = w.upgrade() else { return };
                match o {
                    Out::Answer(password) => r.respond(&password),
                    Out::Cancel => r.cancel(),
                }
            });
            Request {
                agent: Rc::downgrade(agent),
                me: me.clone(),
                lp: agent.lp.clone(),
                asked: RefCell::new(Some(asked)),
                said: RefCell::new(said),
                cookie, user,
                message: message.to_string(),
                title,
                tries: Cell::new(0),
                run: Cell::new(0),
                pending_problem: RefCell::new(None),
                finished: Cell::new(false),
                helper: RefCell::new(None),
                input: RefCell::new(None),
                shown: RefCell::new(None),
                out,
                note: (pocketkey::on() && !message.contains(char::is_control)).then(|| format!("polkit1 {action} {message}\n")),
                caller,
                behind: Cell::new(0),
            }
        })
    }

    fn begin(self: &Rc<Self>) {
        self.start(None);
    }

    fn start(self: &Rc<Self>, problem: Option<&str>) {
        self.tries.set(self.tries.get() + 1);
        *self.pending_problem.borrow_mut() = problem.map(String::from);
        let run = self.run.get() + 1;
        self.run.set(run);
        if let Some(note) = &self.note {
            let _ = pocketkey::ask(note);
        }
        if self.launch(run).is_none() {
            self.ended(run, false);
        }
    }

    fn launch(&self, run: u64) -> Option<()> {
        let helper = self.agent.upgrade()?.helpers.iter().find(|p| p.exists())?.clone();
        let (in_read, in_write) = crate::common::run::pipe()?;
        let (out_read, out_write) = crate::common::run::pipe()?;
        // SAFETY: a new descriptor of our own, given the flag that keeps a
        // read from waiting.
        unsafe {
            let flags = libc::fcntl(out_read.as_raw_fd(), libc::F_GETFL);
            libc::fcntl(out_read.as_raw_fd(), libc::F_SETFL, flags | libc::O_NONBLOCK);
        }
        let mut cmd = Command::new(helper);
        cmd.arg(&self.user).stdin(Stdio::from(in_read)).stdout(Stdio::from(out_write)).stderr(Stdio::inherit());
        let proc = run::child(cmd, |_| {})?;
        let mut input = File::from(in_write);
        if input.write_all(format!("{}\n", self.cookie).as_bytes()).is_err() {
            proc.signal(libc::SIGTERM);
            return None;
        }
        *self.helper.borrow_mut() = Some(proc);
        *self.input.borrow_mut() = Some(input);

        self.hear_helper(File::from(out_read), run);
        Some(())
    }

    fn hear_helper(&self, mut from: File, run: u64) {
        let fd = from.as_raw_fd();
        let w = self.me.clone();
        let mut heard: Vec<u8> = Vec::new();
        self.lp.watch(fd, move |_| {
            let Some(r) = w.upgrade() else { return Flow::Stop };
            if r.run.get() != run || r.finished.get() {
                return Flow::Stop;
            }
            let mut chunk = [0u8; 1024];
            let mut over = false;
            loop {
                match from.read(&mut chunk) {
                    Ok(0) => {
                        over = true;
                        break;
                    }
                    Ok(n) => heard.extend_from_slice(&chunk[..n]),
                    Err(e) if e.kind() == ErrorKind::Interrupted => {}
                    Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                    Err(_) => {
                        over = true;
                        break;
                    }
                }
            }
            while let Some(at) = heard.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = heard.drain(..=at).collect();
                let line = String::from_utf8_lossy(&line[..line.len() - 1]).into_owned();
                if !r.heard(&line, run) {
                    return Flow::Stop;
                }
            }
            if over {
                r.ended(run, false);
                return Flow::Stop;
            }
            Flow::Continue
        });
    }

    fn heard(self: &Rc<Self>, line: &str, run: u64) -> bool {
        let after = |p: &str| line.strip_prefix(p).map(unescape);
        if let Some(text) = after("PAM_PROMPT_ECHO_OFF ").or_else(|| after("PAM_PROMPT_ECHO_ON ")) {
            self.ask(&text);
        } else if let Some(text) = after("PAM_ERROR_MSG ") {
            *self.pending_problem.borrow_mut() = Some(text);
        } else if let Some(text) = after("PAM_TEXT_INFO ") {
            if text.starts_with(pocketkey::PREFIX) {
                self.shown.borrow_mut().take();
            }
        } else {
            self.ended(run, line == "SUCCESS");
            return false;
        }
        true
    }

    fn ended(self: &Rc<Self>, run: u64, gained: bool) {
        if self.run.get() != run {
            return;
        }
        self.run.set(run + 1);
        self.input.borrow_mut().take();
        if let Some(h) = self.helper.borrow_mut().take() {
            h.signal(libc::SIGTERM);
        }
        let r = self.clone();
        self.lp.after(Duration::ZERO, move || r.completed(gained));
    }

    fn ask(self: &Rc<Self>, prompt: &str) {
        let p = prompt.trim();
        if !p.is_empty() && !p.to_lowercase().starts_with("password") {
            *self.said.borrow_mut() = p.trim_end_matches(':').to_string();
        }
        let problem = self.pending_problem.borrow().clone().filter(|p| !p.is_empty());
        let said = self.said.borrow().clone();
        let shown = self.shown.borrow().clone();
        if let Some(shown) = shown {
            shown.alter(&mut |a| {
                a.note = said.clone();
                a.problem = problem.clone();
                a.password = Zeroizing::new(String::new());
                a.waiting = false;
                a.turn += 1;
            });
            return;
        }
        let app = Prompt {
            title: self.title.clone(), message: self.message.clone(), note: said, password: Zeroizing::new(String::new()), problem,
            waiting: false, turn: 0, behind: self.behind.get(), out: self.out.clone(),
        };
        let Some(shown) = self.agent.upgrade().and_then(|a| a.screen.open(app)) else {
            eprintln!("trindle-polkit: could not open the password window");
            self.cancel_with(Some("Authentication failed"), false);
            return;
        };
        *self.shown.borrow_mut() = Some(shown);
    }

    fn show_behind(&self, n: usize) {
        self.behind.set(n);
        let shown = self.shown.borrow().clone();
        if let Some(shown) = shown {
            shown.alter(&mut |a| a.behind = n);
        }
    }

    fn requester_gone(&self) -> bool {
        self.caller.is_some_and(process_gone)
    }

    fn respond(&self, text: &str) {
        let text = text.split('\n').next().unwrap_or("");
        let mut line = Zeroizing::new(Vec::with_capacity(text.len() + 1));
        line.extend_from_slice(text.as_bytes());
        line.push(b'\n');
        if let Some(input) = self.input.borrow_mut().as_mut() {
            let _ = input.write_all(&line);
        }
    }

    fn completed(self: &Rc<Self>, gained: bool) {
        if self.finished.get() {
            return;
        }
        if gained {
            self.finish(None, false);
        } else if self.tries.get() < TRIES {
            self.start(Some(t!("polkit-not-accepted")));
        } else {
            self.finish(Some("Authentication failed"), false);
        }
    }

    fn cancel(self: &Rc<Self>) {
        self.cancel_with(Some("Cancelled"), true);
    }

    fn cancel_with(self: &Rc<Self>, error: Option<&str>, cancelled: bool) {
        self.run.set(self.run.get() + 1);
        self.input.borrow_mut().take();
        if let Some(h) = self.helper.borrow_mut().take() {
            h.signal(libc::SIGTERM);
        }
        self.finish(error, cancelled);
    }

    fn finish(self: &Rc<Self>, error: Option<&str>, cancelled: bool) {
        if self.finished.replace(true) {
            return;
        }
        self.shown.borrow_mut().take();
        if let Some(asked) = self.asked.borrow_mut().take() {
            match error {
                None => asked.reply(&()),
                Some(e) => {
                    let name = if cancelled { CANCELLED } else { "Failed" };
                    asked.fail(&format!("org.freedesktop.PolicyKit1.Error.{name}"), e);
                }
            }
        }
        if let Some(a) = self.agent.upgrade() {
            a.requests.borrow_mut().remove(&self.cookie);
            a.left(&self.cookie);
        }
    }
}

trait Screen {
    fn open(&self, app: Prompt) -> Option<Rc<dyn Asking>>;
}

trait Asking {
    fn alter(&self, call: &mut dyn FnMut(&mut Prompt));
}

impl Asking for Shown<Prompt> {
    fn alter(&self, call: &mut dyn FnMut(&mut Prompt)) {
        self.change(call);
    }
}

struct OnScreen {
    lp: Loop,
    display: Rc<Display>,
}

impl Screen for OnScreen {
    fn open(&self, app: Prompt) -> Option<Rc<dyn Asking>> {
        let out = app.out.clone();
        let kind = Kind::Panel(Panel {
            layer: Layer::Overlay, edges: Edges::ALL, keep: -1, margins: [0; 4], keys: Keys::Always,
            name: "trindle-polkit".into(), screen: None,
        });
        let shown = Shown::open(&self.lp, &self.display, kind, (0, 0), app)?;
        shown.set_look(look);
        shown.see_through();
        shown.spoken(t!("polkit-spoken"));
        shown.window.on_close(move || {
            out.send(Out::Cancel);
        });
        Some(Rc::new(shown))
    }
}

struct Agent {
    lp: Loop,
    system: Option<Bus>,
    screen: Box<dyn Screen>,
    helpers: Vec<PathBuf>,
    requests: RefCell<HashMap<String, Rc<Request>>>,
    turns: RefCell<Turns<String>>,
    sweeping: Cell<bool>,
    served: RefCell<Option<Served>>,
}

#[derive(Default)]
struct Turns<K> {
    now: Option<K>,
    waiting: VecDeque<K>,
}

impl<K: PartialEq + Clone> Turns<K> {
    fn enter(&mut self, k: K) -> bool {
        if self.now.is_none() {
            self.now = Some(k);
            true
        } else {
            self.waiting.push_back(k);
            false
        }
    }

    fn leave(&mut self, k: &K) -> Option<K> {
        if self.now.as_ref() == Some(k) {
            self.now = self.waiting.pop_front();
            return self.now.clone();
        }
        self.waiting.retain(|w| w != k);
        None
    }

    fn behind(&self) -> usize {
        self.waiting.len()
    }

    fn all(&self) -> Vec<K> {
        self.now.iter().chain(self.waiting.iter()).cloned().collect()
    }
}

fn process_gone(pid: u32) -> bool {
    match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        Err(e) => e.kind() == ErrorKind::NotFound,
        Ok(stat) => stat.rsplit(')').next().and_then(|r| r.trim().chars().next()).is_none_or(|c| matches!(c, 'Z' | 'X')),
    }
}

const SWEEP: Duration = Duration::from_secs(3);

impl Agent {
    fn new(lp: Loop, system: Option<Bus>, screen: Box<dyn Screen>, helpers: Vec<PathBuf>) -> Rc<Agent> {
        Rc::new(Agent { lp, system, screen, helpers, requests: RefCell::new(HashMap::new()), turns: RefCell::default(),
                        sweeping: Cell::new(false), served: RefCell::new(None) })
    }

    fn enter(self: &Rc<Self>, r: Rc<Request>) {
        let first = self.turns.borrow_mut().enter(r.cookie.clone());
        if first {
            r.begin();
        }
        self.tell_behind();
        self.sweep_soon();
    }

    fn left(self: &Rc<Self>, cookie: &str) {
        let next = self.turns.borrow_mut().leave(&cookie.to_string());
        if let Some(c) = next {
            let found = self.requests.borrow().get(&c).cloned();
            match found {
                Some(next) if next.requester_gone() => {
                    next.cancel();
                    return;
                }
                Some(next) => next.begin(),
                None => {
                    self.left(&c);
                    return;
                }
            }
        }
        self.tell_behind();
    }

    fn tell_behind(&self) {
        let (now, n) = {
            let t = self.turns.borrow();
            (t.now.clone(), t.behind())
        };
        if let Some(r) = now.and_then(|c| self.requests.borrow().get(&c).cloned()) {
            r.show_behind(n);
        }
    }

    fn drop_dead(self: &Rc<Self>) {
        let all = self.turns.borrow().all();
        for c in all {
            let r = self.requests.borrow().get(&c).cloned();
            if let Some(r) = r.filter(|r| r.requester_gone()) {
                r.cancel();
            }
        }
    }

    fn sweep_soon(self: &Rc<Self>) {
        if self.sweeping.replace(true) {
            return;
        }
        let a = self.clone();
        self.lp.after(SWEEP, move || {
            a.sweeping.set(false);
            a.drop_dead();
            if !a.requests.borrow().is_empty() {
                a.sweep_soon();
            }
        });
    }

    fn call(self: &Rc<Self>, asked: Asked) {
        match asked.member().as_str() {
            "BeginAuthentication" => {
                let body: Result<Begin, Failed> = asked.message().body().deserialize().map_err(Failed::from);
                let (action, message, _icon, details, cookie, identities) = match body {
                    Ok(b) => b,
                    Err(e) => {
                        asked.fail("org.freedesktop.DBus.Error.InvalidArgs", &e.to_string());
                        return;
                    }
                };
                let Some(uid) = pick_user(&identities) else {
                    asked.fail("org.freedesktop.PolicyKit1.Error.Failed", "No account this agent can ask for");
                    return;
                };
                let message = said_for(&action, &message, &details);
                let caller = details.get(CALLER).and_then(|p| p.parse().ok());
                let r = Request::new(self, asked, &action, &message, cookie.clone(), uid, caller);
                self.requests.borrow_mut().insert(cookie, r.clone());
                self.enter(r);
            }
            "CancelAuthentication" => {
                let cookie = asked.message().body().deserialize::<(String,)>().map(|c| c.0).unwrap_or_default();
                let r = self.requests.borrow().get(&cookie).cloned();
                if let Some(r) = r {
                    r.cancel();
                }
                asked.reply(&());
            }
            _ => asked.fail("org.freedesktop.DBus.Error.UnknownMethod", "No such method"),
        }
    }
}

fn offer(agent: &Rc<Agent>, bus: &Bus) -> Result<(), String> {
    let w = Rc::downgrade(agent);
    let polkit = crate::common::caller::Owner::of(bus, &agent.lp, AUTHORITY.0);
    let served = bus.serve(AGENT_PATH, polkit.only(Offer {
        name: AGENT.into(),
        xml: AGENT_XML.into(),
        call: Box::new(move |asked| match w.upgrade() {
            Some(a) => a.call(asked),
            None => asked.fail("org.freedesktop.DBus.Error.UnknownMethod", "No such method"),
        }),
        props: Box::new(HashMap::new),
        set: None,
    })).map_err(|e| e.to_string())?;
    *agent.served.borrow_mut() = Some(served);
    Ok(())
}

fn register(agent: &Rc<Agent>) -> Result<(), String> {
    let bus = agent.system.clone().ok_or("the system bus is not available")?;
    offer(agent, &bus)?;
    let (b, lp) = (bus.clone(), agent.lp.clone());
    crate::common::drive_leave::session_id(&bus, &agent.lp, move |sid| {
        let sid = match sid {
            Ok(s) => s,
            Err(e) => {
                eprintln!("trindle-polkit: not in a logind session, so there is nothing to answer for: {e}");
                return;
            }
        };
        let mut details: HashMap<String, Value> = HashMap::new();
        details.insert("session-id".to_string(), Value::from(sid));
        let lang = std::env::var("LANG").unwrap_or_else(|_| "C".into());
        let (name, path, iface) = AUTHORITY;
        b.call(name, path, iface).method("RegisterAuthenticationAgent",
            &(("unix-session".to_string(), details), lang, AGENT_PATH.to_string()), false, Some(REGISTER_WAIT), &lp, |r| {
                if let Err(e) = r {
                    eprintln!("trindle-polkit: polkit would not take this agent: {e}");
                }
            });
    });
    Ok(())
}

pub fn start(ctx: &Rc<Ctx>) {
    let screen = Box::new(OnScreen { lp: ctx.lp.clone(), display: ctx.display.clone() });
    let agent = Agent::new(ctx.lp.clone(), ctx.system.clone(), screen, HELPERS.iter().map(PathBuf::from).collect());
    if let Err(e) = register(&agent) {
        eprintln!("trindle-polkit: {e}");
    }
    std::mem::forget(agent);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::run::ADMIN_HELPER;
    use crate::toolkit::bus::testing::{own_daemon, until};
    use std::path::Path;

    fn recorded(pid: u32) -> HashMap<String, String> {
        HashMap::from([(CALLER.to_string(), pid.to_string()), ("polkit.subject-pid".to_string(), "4243".to_string())])
    }

    fn line(words: &[&str]) -> Vec<u8> {
        format!("pkexec\0{}\0", words.join("\0")).into_bytes()
    }

    fn box_says(action: &str, line: &[u8]) -> String {
        said_with(action, "Example words.", &recorded(4242), Path::new("/nonexistent"), "C", &|_| Some(line.to_vec()))
    }

    #[derive(Clone, Default)]
    struct Person(Rc<RefCell<Vec<(String, Post<Out>)>>>);

    struct Up;

    impl Asking for Up {
        fn alter(&self, _: &mut dyn FnMut(&mut Prompt)) {}
    }

    impl Screen for Person {
        fn open(&self, app: Prompt) -> Option<Rc<dyn Asking>> {
            self.0.borrow_mut().push((app.message.clone(), app.out.clone()));
            Some(Rc::new(Up))
        }
    }

    fn stand_in_helper(dir: &Path) -> PathBuf {
        let helper = dir.join("helper");
        let script = format!("#!/bin/sh\nread -r cookie || exit 1\necho 'PAM_PROMPT_ECHO_OFF Password:'\nread -r password || exit 1\n\
                              echo \"$cookie $password\" >> '{}'\n[ \"$password\" = right ] && echo SUCCESS || echo FAILURE\n",
                             dir.join("heard").display());
        crate::common::test_tmp::write_program(&helper, script);
        helper
    }

    #[test]
    fn a_password_given_for_one_request_is_never_used_for_the_next() {
        let d = own_daemon();
        let dir = crate::common::files::private_temp("polkit").unwrap();
        let lp = Loop::new();
        let (agent_bus, authority) = (Bus::at(&lp, &d.1).unwrap(), Bus::at(&lp, &d.1).unwrap());
        let owned = Rc::new(Cell::new(false));
        let o = owned.clone();
        authority.own(AUTHORITY.0, false, &lp, move |ok| o.set(ok));
        assert!(until(&lp, move || owned.get()), "the stand-in is polkit");
        let person = Person::default();
        let agent = Agent::new(lp.clone(), None, Box::new(person.clone()), vec![stand_in_helper(&dir)]);
        offer(&agent, &agent_bus).unwrap();
        type Replies = Rc<RefCell<Vec<(&'static str, Result<(), String>)>>>;
        let replies: Replies = Rc::default();
        // SAFETY: asks the kernel for this process's own user id.
        let me = unsafe { libc::getuid() };
        for (cookie, message) in [("first", "Change the time."), ("second", "Format a drive.")] {
            let identities = vec![("unix-user".to_string(), HashMap::from([("uid".to_string(), Value::from(me))]))];
            let body = ("org.example.act".to_string(), message.to_string(), String::new(), HashMap::<String, String>::new(),
                        cookie.to_string(), identities);
            let r = replies.clone();
            authority.call(&agent_bus.unique_name(), AGENT_PATH, AGENT).method("BeginAuthentication", &body, false,
                Some(Duration::from_secs(30)), &lp, move |a| r.borrow_mut().push((cookie, a.map(|_| ()).map_err(|e| e.name))));
        }
        let p = person.0.clone();
        assert!(until(&lp, move || p.borrow().len() == 1), "the first request asks");
        person.0.borrow()[0].1.send(Out::Answer(Zeroizing::new("right".into())));
        let (p, r) = (person.0.clone(), replies.clone());
        assert!(until(&lp, move || (p.borrow().len() == 2 && !r.borrow().is_empty()) || r.borrow().len() == 2));
        assert_eq!(*replies.borrow(), [("first", Ok(()))], "only the first is let in");
        let asked: Vec<String> = person.0.borrow().iter().map(|(m, _)| m.clone()).collect();
        assert_eq!(asked, ["Change the time.", "Format a drive."], "the second asks with its own words");
        person.0.borrow()[1].1.send(Out::Cancel);
        let r = replies.clone();
        assert!(until(&lp, move || r.borrow().len() == 2));
        assert_eq!(replies.borrow()[1], ("second", Err(format!("org.freedesktop.PolicyKit1.Error.{CANCELLED}"))));
        assert_eq!(std::fs::read_to_string(dir.join("heard")).unwrap(), "first right\n", "the helper heard one password, once");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_polkit_may_ask_for_a_password_or_take_the_question_back() {
        let d = own_daemon();
        let lp = Loop::new();
        let [agent_bus, authority, other] = [0; 3].map(|_| Bus::at(&lp, &d.1).unwrap());
        let owned = Rc::new(Cell::new(false));
        let o = owned.clone();
        authority.own(AUTHORITY.0, false, &lp, move |ok| o.set(ok));
        assert!(until(&lp, move || owned.get()));
        let dir = crate::common::files::private_temp("polkit-caller").unwrap();
        let person = Person::default();
        let agent = Agent::new(lp.clone(), None, Box::new(person.clone()), vec![stand_in_helper(&dir)]);
        offer(&agent, &agent_bus).unwrap();
        // SAFETY: asks the kernel for this process's own user id.
        let me = unsafe { libc::getuid() };
        let begin = |from: &Bus, cookie: &str| {
            let identities = vec![("unix-user".to_string(), HashMap::from([("uid".to_string(), Value::from(me))]))];
            let body = ("org.example.act".to_string(), "Change the time.".to_string(), String::new(), HashMap::<String, String>::new(), cookie.to_string(), identities);
            let said: Rc<RefCell<Option<String>>> = Rc::default();
            let s = said.clone();
            from.call(&agent_bus.unique_name(), AGENT_PATH, AGENT).method("BeginAuthentication", &body, false, None, &lp,
                move |r| *s.borrow_mut() = Some(r.map(|_| String::new()).unwrap_or_else(|e| e.name)));
            said
        };
        let refused = Some("org.freedesktop.DBus.Error.AccessDenied".to_string());
        let said = begin(&other, "theirs");
        let (s, p) = (said.clone(), person.0.clone());
        assert!(until(&lp, move || s.borrow().is_some() || !p.borrow().is_empty()));
        assert_eq!((said.borrow().clone(), person.0.borrow().len()), (refused.clone(), 0), "no window for another program");
        let mine = begin(&authority, "mine");
        let p = person.0.clone();
        assert!(until(&lp, move || p.borrow().len() == 1), "polkit's own question is asked");
        let said: Rc<RefCell<Option<String>>> = Rc::default();
        let s = said.clone();
        other.call(&agent_bus.unique_name(), AGENT_PATH, AGENT).method("CancelAuthentication", &("mine",), false, None, &lp,
            move |r| *s.borrow_mut() = Some(r.map(|_| String::new()).unwrap_or_else(|e| e.name)));
        let s = said.clone();
        assert!(until(&lp, move || s.borrow().is_some()));
        assert_eq!((said.borrow().clone(), mine.borrow().clone()), (refused, None), "still asking");
        authority.call(&agent_bus.unique_name(), AGENT_PATH, AGENT).method("CancelAuthentication", &("mine",), false, None, &lp, |_| {});
        let m = mine.clone();
        assert!(until(&lp, move || m.borrow().is_some()), "polkit takes its question back");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_box_names_a_step_only_for_pkexec_running_as_root() {
        use std::os::unix::process::CommandExt;
        // SAFETY: asks the kernel for this process's own user id.
        assert_ne!(unsafe { libc::geteuid() }, 0, "run as an ordinary person: everything root starts is root's");
        let mut child = Command::new("cat").arg0("pkexec").args([ADMIN_HELPER, "app-remove", "gimp", "-"])
            .stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let cmdline = format!("/proc/{}/cmdline", child.id());
        assert!(crate::common::test_clock::until(crate::common::test_clock::TURNS, || std::fs::read(&cmdline).is_ok_and(|c| c.starts_with(b"pkexec\0"))));
        assert_eq!(said_for(ADMIN_ACTION, "Example words.", &recorded(child.id())), "Change system settings");
        drop(child.stdin.take());
        let _ = child.wait();
    }

    #[test]
    fn the_first_request_asks_and_the_rest_wait_in_order() {
        let mut t = Turns::default();
        assert!(t.enter("a"));
        assert!(!t.enter("b"));
        assert!(!t.enter("c"));
        assert_eq!(t.behind(), 2);
        assert_eq!(t.all(), ["a", "b", "c"]);
    }

    #[test]
    fn when_the_asking_request_is_cancelled_the_next_asks_at_once() {
        let mut t = Turns::default();
        t.enter("stale");
        t.enter("update");
        assert_eq!(t.leave(&"stale"), Some("update"));
        assert_eq!(t.now, Some("update"));
        assert_eq!(t.behind(), 0);
        assert_eq!(t.leave(&"update"), None);
        assert_eq!(t.now, None);
        assert!(t.enter("later"));
    }

    #[test]
    fn a_waiting_request_cancelled_leaves_the_asking_one_alone() {
        let mut t = Turns::default();
        t.enter("a");
        t.enter("b");
        t.enter("c");
        assert_eq!(t.leave(&"b"), None);
        assert_eq!(t.now, Some("a"));
        assert_eq!(t.all(), ["a", "c"]);
        assert_eq!(t.leave(&"a"), Some("c"));
        assert_eq!(t.leave(&"b"), None);
        assert_eq!(t.leave(&"zzz"), None);
        assert_eq!(t.all(), ["c"]);
    }

    #[test]
    fn two_waiting_come_up_one_after_the_other_and_are_counted() {
        let mut t = Turns::default();
        for k in ["a", "b", "c"] {
            t.enter(k);
        }
        assert_eq!(t.behind(), 2);
        assert_eq!(t.leave(&"a"), Some("b"));
        assert_eq!(t.behind(), 1);
        assert_eq!(t.leave(&"b"), Some("c"));
        assert_eq!(t.behind(), 0);
        assert_eq!(t.leave(&"c"), None);
    }

    #[test]
    fn a_requester_that_has_died_is_found_and_a_live_one_is_not() {
        assert!(!process_gone(std::process::id()));
        let mut child = std::process::Command::new("true").spawn().expect("true runs");
        let pid = child.id();
        child.wait().expect("true ends");
        assert!(process_gone(pid), "a program that has ended is gone");
        let mut zombie = std::process::Command::new("true").spawn().expect("true runs");
        let zpid = zombie.id();
        crate::common::test_clock::until(crate::common::test_clock::TURNS, || process_gone(zpid));
        assert!(process_gone(zpid));
        zombie.wait().ok();
    }

    #[test]
    fn the_waiting_words_are_in_the_language_file_for_one_and_for_many() {
        use crate::toolkit::t;
        let one = t!("polkit-waiting-behind", n = 1);
        let many = t!("polkit-waiting-behind", n = 3);
        assert!(one.contains("Another request"), "{one}");
        assert!(many.contains('3') && many.contains("requests"), "{many}");
        assert!(!one.contains('\u{2014}') && !many.contains('\u{2014}'));
    }

    #[test]
    fn the_question_draws_only_pairs_the_table_holds() {
        use crate::toolkit::theme::drawn;
        use crate::toolkit::ui::{App, Ui};
        let events = crate::toolkit::event::Loop::new();
        drawn::none(drawn::in_every_look("the password question", 12, || {
            for (problem, waiting) in [(None, false), (Some("That password is not right. Try again."), false), (None, true)] {
                let prompt = super::Prompt {
                    title: None,
                    message: "Authentication is needed to change the time of this computer.".into(),
                    note: "Password for the administrator".into(),
                    password: zeroize::Zeroizing::new("hunter2".into()),
                    problem: problem.map(String::from), waiting, turn: 0, behind: 2,
                    out: events.post(|_: super::Out| {}),
                };
                let mut ui = Ui::new(prompt.view(), super::look());
                let mut pix = tiny_skia::Pixmap::new(1280, 800).unwrap();
                ui.paint(&mut pix.as_mut(), 1.0);
            }
        }));
    }

    #[test]
    #[ignore = "writes pictures when TRINDLE_SHOTS names a folder"]
    fn shoot_the_password_window() {
        use crate::toolkit::ui::{App, Ui};
        let Some(dir) = std::env::var_os("TRINDLE_SHOTS") else { return };
        let events = crate::toolkit::event::Loop::new();
        use crate::common::admin_words::tests::{computer, HERE};
        let root = computer(&[("gimp", "gimp.desktop", "[Desktop Entry]\nName=GIMP\n"), ("vlc", "vlc.desktop", "[Desktop Entry]\nName=VLC media player\n")]);
        HERE.with(|h| *h.borrow_mut() = root);
        let updates = crate::common::admin_words::said("apt-upgrade-debian", &["--for", "claude-desktop", "vlc", "curl"].map(String::from)).unwrap_or_default();
        let remove = crate::common::admin_words::said("app-remove", &["gimp".to_string()]).unwrap_or_default();
        for (name, message) in [("password-box-update", &updates), ("password-box-remove", &remove)] {
            let prompt = super::Prompt {
                title: None,
                message: message.clone(),
                note: "Password for john".into(),
                password: zeroize::Zeroizing::new("hunter2".into()),
                problem: None, waiting: false, turn: 0, behind: 0,
                out: events.post(|_: super::Out| {}),
            };
            let mut ui = Ui::new(prompt.view(), super::look());
            let mut pix = tiny_skia::Pixmap::new(1280, 800).unwrap();
            ui.paint(&mut pix.as_mut(), 1.25);
            pix.save_png(std::path::Path::new(&dir).join(format!("{name}.png"))).unwrap();
        }
    }

    #[test]
    fn the_box_fits_its_content_with_the_sheets_one_gap() {
        use crate::toolkit::ui::{App, Ui};
        let events = crate::toolkit::event::Loop::new();
        let look = super::look();
        let prompt = super::Prompt {
            title: None,
            message: "Remove GIMP".into(), note: "Password for john".into(),
            password: zeroize::Zeroizing::new("hunter2".into()),
            problem: None, waiting: false, turn: 0, behind: 0,
            out: events.post(|_: super::Out| {}),
        };
        let mut ui = Ui::new(prompt.view(), look.clone());
        let mut pix = tiny_skia::Pixmap::new(1280, 800).unwrap();
        ui.paint(&mut pix.as_mut(), 1.0);
        let is = |x: u32, y: u32, c: crate::toolkit::colour::Colour| {
            let p = pix.pixel(x, y).unwrap();
            (p.red(), p.green(), p.blue()) == ((c.r * 255.0).round() as u8, (c.g * 255.0).round() as u8, (c.b * 255.0).round() as u8)
        };
        let field_bottom = (0..800u32).filter(|y| is(600, *y, look.field)).max().expect("the password box is drawn");
        let mut y = field_bottom + 1;
        while y < 800 && !is(712, y, look.raised) {
            y += 1;
        }
        let gap = (y..800u32).take_while(|y| is(712, *y, look.raised)).count() as f32;
        let standard = crate::toolkit::theme::sheet().gap;
        assert!((gap - standard).abs() <= 2.0, "{gap} px between the password box and the buttons, the sheet's gap is {standard}");
    }

    #[test]
    fn an_empty_box_sends_nothing_and_says_so() {
        use crate::toolkit::ui::App;
        let events = crate::toolkit::event::Loop::new();
        let mut prompt = super::Prompt {
            title: None,
            message: "Remove GIMP".into(), note: "Password for john".into(), password: zeroize::Zeroizing::default(),
            problem: None, waiting: false, turn: 0, behind: 0, out: events.post(|_: super::Out| {}),
        };
        prompt.update(super::Msg::Allow);
        assert!(!prompt.waiting, "an empty password was sent");
        assert_eq!(prompt.problem.as_deref(), Some(t!("common-password-first").as_ref()));
        prompt.update(super::Msg::Pass(super::SecretText::new("hunter2")));
        prompt.update(super::Msg::Allow);
        assert!(prompt.waiting && prompt.password.is_empty(), "the password typed was not sent");
    }

    #[test]
    fn the_question_is_painted_in_trindles_own_look() {
        use crate::common::style::{Layers, CSS, DEFAULT_ACCENT};
        use crate::toolkit::theme::{contrast, painted, Ink, WORDS};
        use crate::toolkit::ui::{App, Ui};
        let look = super::look();
        let own = Layers::new(CSS, "");
        assert!(painted(&own, look.light, DEFAULT_ACCENT).iter().all(|p| !p.short()));
        assert!(painted(&own, look.light, DEFAULT_ACCENT).iter().any(|p| p.ink == Ink::Red && p.colour == look.danger_text));
        let events = crate::toolkit::event::Loop::new();
        let prompt = super::Prompt {
            title: None,
            message: "Authentication is needed to change the time of this computer.".into(),
            note: "Password for the administrator".into(),
            password: zeroize::Zeroizing::new(String::new()),
            problem: Some("That password is not right. Try again.".into()), waiting: false, turn: 0, behind: 2,
            out: events.post(|_: super::Out| {}),
        };
        let mut ui = Ui::new(prompt.view(), look.clone());
        let mut pix = tiny_skia::Pixmap::new(1280, 800).unwrap();
        ui.paint(&mut pix.as_mut(), 1.0);
        let is = |x: u32, y: u32, c: crate::toolkit::colour::Colour| {
            let p = pix.pixel(x, y).unwrap();
            (p.red(), p.green(), p.blue()) == ((c.r * 255.0).round() as u8, (c.g * 255.0).round() as u8, (c.b * 255.0).round() as u8)
        };
        let count = |c: crate::toolkit::colour::Colour| (0..1280u32).flat_map(|x| (0..800u32).map(move |y| (x, y))).filter(|(x, y)| is(*x, *y, c)).count();
        assert!(count(look.raised) > 20_000, "the card is the built-in sheet's: {}", count(look.raised));
        assert!(count(look.field) > 2_000, "the password box is the built-in sheet's: {}", count(look.field));
        assert!(contrast(look.danger_text, look.raised) >= WORDS && contrast(look.fg, look.raised) >= WORDS && contrast(look.fg, look.field) >= WORDS);
        let red = count(look.danger_text);
        assert!(red > 20, "the red line is drawn in the built-in red: {red}");
    }

    #[test]
    fn a_closed_box_is_cancelled_in_polkit_s_own_word_and_an_update_says_why() {
        use crate::common::run::{admin_error, admin_step, NO_PASSWORD};
        use std::collections::HashMap;
        assert_eq!(format!("org.freedesktop.PolicyKit1.Error.{}", super::CANCELLED), "org.freedesktop.PolicyKit1.Error.Cancelled");
        let source = crate::common::source::code(include_str!("mod.rs"));
        let one_l = ["Cancel", "ed\""].concat();
        assert!(!source.contains(&one_l), "polkit does not know the name with one l");
        assert_eq!(admin_error("Error executing command as another user: Request dismissed"), NO_PASSWORD);
        assert_ne!(admin_error("Error executing command as another user: Not authorized"), NO_PASSWORD);
        assert_eq!(admin_step(b"pkexec\0/usr/lib/trindle/libexec/trindle-admin\0apt-upgrade\0").as_deref(), Some("apt-upgrade"));
        assert_eq!(admin_step(b"/usr/bin/pkexec\0/usr/lib/trindle/libexec/trindle-admin\0firmware-update\0abc\0").as_deref(), Some("firmware-update"));
        assert_eq!(admin_step(b"pkexec\0/usr/bin/env\0apt-upgrade\0"), None);
        assert_eq!(admin_step(b"sh\0/usr/lib/trindle/libexec/trindle-admin\0apt-upgrade\0"), None);
        assert_eq!(admin_step(b"pkexec\0/usr/lib/trindle/libexec/trindle-admin\0"), None);
        for step in ["apt-upgrade", "apt-upgrade-debian", "apt-upgrade-trindle", "firmware-update", "apt-refresh"] {
            let what = crate::common::admin_words::said(step, &[]).unwrap_or_else(|| panic!("{step} says what"));
            assert!(what.contains("Update") || what.contains("Check"), "{what}");
        }
        let none = HashMap::new();
        assert_eq!(super::said_for("org.example.other", "Example words.", &none), "Example words.");
        assert_eq!(super::said_for(super::ADMIN_ACTION, "Example words.", &none), "Change system settings");
        let drive = HashMap::from([("device".to_string(), "/dev/sdb".to_string())]);
        let words = super::said_for("org.freedesktop.udisks2.modify-device", "Authentication is required to format Example Disk (/dev/sdb)", &drive);
        assert_eq!(words, "An administrator's password is needed to format Example Disk (/dev/sdb).");
        let me = HashMap::from([(super::CALLER.to_string(), std::process::id().to_string())]);
        assert_eq!(super::said_for(super::ADMIN_ACTION, "Example words.", &me), "Change system settings", "this test is not pkexec");
    }

    #[test]
    fn the_box_names_drives_when_drives_asks_and_no_wrong_program() {
        use crate::common::run::admin_step;
        let helper = "pkexec\0/usr/lib/trindle/libexec/trindle-admin\0";
        for (step, want) in [("snapshot-create-drives", crate::toolkit::t!("polkit-reason-drives-snapshot")), ("swap-off", crate::toolkit::t!("polkit-reason-drives-swap-off")), ("swap-on", crate::toolkit::t!("polkit-reason-drives-swap-on"))] {
            let step_read = admin_step(format!("{helper}{step}\0x\0").as_bytes()).expect("a step");
            let why = crate::common::admin_words::said(&step_read, &[]).unwrap_or_else(|| panic!("{step} says why"));
            assert!(why.starts_with("Drives needs an administrator's password") && !why.contains("Settings") && !why.contains('\u{2014}'), "{why}");
            assert_eq!(why, want.to_string());
        }
        assert_eq!(crate::common::admin_words::said("snapshot-create", &[]).as_deref(), Some("Take snapshot"), "Settings' own snapshot says what it is");
        let shipped = crate::common::shipped_policy::actions(crate::common::shipped_policy::POLICY);
        let generic = shipped.iter().find(|a| a.id == "org.trindle.admin").expect("the shared action");
        assert!(!generic.message.contains("Trindle Settings needs"), "the generic action is asked for by Apps, Drives and more");
        let drives = crate::common::source::code(include_str!("../disks/udisks.rs"));
        assert!(drives.contains("\"snapshot-create-drives\""), "Drives asks under its own step");
        let steps: Vec<&str> = crate::admin::HANDLERS.iter().map(|h| h.0).collect();
        assert!(steps.contains(&"snapshot-create") && steps.contains(&"snapshot-create-drives"));
    }

    #[test]
    fn a_trindle_update_install_or_remove_request_reaches_the_box_with_the_names() {
        use crate::common::admin_words::{remember_upgrades, with_names};
        let pkexec = |args: Vec<String>| {
            let line = format!("pkexec\0/usr/lib/trindle/libexec/trindle-admin\0{}\0", args.join("\0")).into_bytes();
            move |_pid: u32| Some(line.clone())
        };
        let details = recorded(4242);
        let nowhere = Path::new("/nonexistent");
        let said = |args: Vec<String>, action: &str| said_with(action, "Trindle needs an administrator's password to change this.", &details, nowhere, "C", &pkexec(args));
        remember_upgrades(&["claude-desktop".to_string(), "vlc".to_string(), "curl".to_string()]);
        let args = |a: &[&str]| with_names(a);
        assert_eq!(said(args(&["apt-upgrade-debian"]), ADMIN_ACTION), "Update 3 Debian packages: claude-desktop, vlc, curl");
        assert_eq!(said(args(&["apt-upgrade"]), ADMIN_ACTION), "Update 3 Debian packages and Trindle: claude-desktop, vlc, curl");
        assert_eq!(said(args(&["apt-upgrade-trindle"]), ADMIN_ACTION), "Update Trindle");
        assert_eq!(said(args(&["app-remove", "gimp"]), ADMIN_ACTION), "Remove gimp");
        assert_eq!(said(args(&["extra-install", "trindle-mcp"]), ADMIN_ACTION), "Install trindle-mcp");
        assert_eq!(said(args(&["source-add", "claude", "john"]), ADMIN_ACTION), "Install Claude");
        assert_eq!(said(args(&["smb-mount", "nas", "Media"]), ADMIN_ACTION), "Mount Media share");
        assert_eq!(said(args(&["delete", "john"]), "org.trindle.admin.delete-person"), "Delete person john and their files");
        assert_eq!(said(args(&["snapshot-delete", "12"]), "org.trindle.admin.snapshot-delete"), "Delete snapshot 12");
        let other = |_: u32| Some(b"sh\0/usr/lib/trindle/libexec/trindle-admin\0app-remove\0gimp\0".to_vec());
        assert_eq!(said_with(ADMIN_ACTION, "x y", &details, nowhere, "C", &other), "Change system settings");
        assert_eq!(said_with("org.trindle.admin.smb-new", "x y", &details, nowhere, "C", &other), "Open a shared folder on a computer not used before");
        assert_eq!(said_with("org.trindle.admin.smb-outside", "x y", &details, nowhere, "C", &other), "Open a shared folder outside the local network");
        let exec = HashMap::from([("program".to_string(), "/usr/bin/gparted".to_string())]);
        assert_eq!(said_with("org.freedesktop.policykit.exec", "Authentication is needed to run `/usr/bin/gparted' as the super user", &exec, nowhere, "C", &|_| None),
                   "Run gparted as administrator");
        assert_eq!(said_with("org.example.other", "/usr/bin/tool", &HashMap::new(), nowhere, "C", &|_| None), "/usr/bin/tool", "no description and no asker is known");
        let source = crate::common::source::code(include_str!("../store/updates.rs"));
        assert!(source.contains("admin_words::with_names(args)") && source.contains("remember_upgrades(&names)"));
        assert!(crate::common::source::code(include_str!("../store/firmware.rs")).contains("remember_devices("));
    }

    #[test]
    fn the_step_is_learned_from_the_command_line_and_never_from_what_a_program_says() {
        let line = |step: &str| format!("pkexec\0/usr/lib/trindle/libexec/trindle-admin\0{step}\0gimp\0").into_bytes();
        let lying = HashMap::from([(CALLER.to_string(), "4242".to_string()), ("step".to_string(), "app-remove".to_string()),
                                   ("trindle.step".to_string(), "app-remove".to_string()),
                                   ("command_line".to_string(), format!("{ADMIN_HELPER} app-remove gimp"))]);
        let nowhere = Path::new("/nonexistent");
        let claim = "Remove gimp. Trindle needs an administrator's password to change this.";
        let truth = line("apt-upgrade-trindle");
        let said = said_with(ADMIN_ACTION, claim, &lying, nowhere, "C", &|_| Some(truth.clone()));
        assert_eq!(said, "Update Trindle", "the command line decides");
        let unread = said_with(ADMIN_ACTION, claim, &lying, nowhere, "C", &|_| None);
        assert_eq!(unread, "Change system settings");
        assert!(!unread.contains("gimp"));
    }

    #[test]
    fn the_typed_password_is_wiped_wherever_it_goes() {
        let Msg::Pass(typed) = Msg::Pass(SecretText::from(String::from("example"))) else { unreachable!() };
        assert_eq!(format!("{typed:?}"), "SecretText");
    }

    #[test]
    fn a_step_is_named_from_the_two_details_polkit_gives() {
        assert_eq!(box_says(ADMIN_ACTION, &line(&[ADMIN_HELPER, "app-remove", "gimp"])), "Remove gimp");
        assert_eq!(box_says("org.trindle.admin.delete-person", &line(&[ADMIN_HELPER, "delete", "john"])), "Delete person john and their files");
        let policy = crate::common::shipped_policy::POLICY;
        assert!(policy.contains(&format!("\"org.freedesktop.policykit.exec.path\">{ADMIN_HELPER}<")), "the helper the policy names");
    }

    #[test]
    fn every_step_is_named_under_the_shared_action_as_under_its_own() {
        use crate::common::admin_words::{said, STEPS, STEP_ACTIONS};
        let (mut named, mut both) = (0, 0);
        for step in STEPS {
            for given in [&["john", "yes"][..], &["on"], &["open", "tcp:80"], &["add", "example.com"], &["shown"], &["gimp"], &[]] {
                let Some(wanted) = said(step, &given.iter().map(|w| w.to_string()).collect::<Vec<_>>()) else { continue };
                let asked = line(&[&[ADMIN_HELPER, step][..], given].concat());
                assert_eq!(box_says(ADMIN_ACTION, &asked), wanted, "{step} {given:?} under the shared action");
                named += 1;
                for (own, _) in STEP_ACTIONS.iter().filter(|(_, of)| of == step) {
                    assert_eq!(box_says(&format!("{ADMIN_ACTION}.{own}"), &asked), wanted, "{step} {given:?} under its own");
                    both += 1;
                }
            }
        }
        assert!(named >= STEPS.len() && both >= STEP_ACTIONS.len(), "{named} sentences, {both} under an action of their own");
    }

    #[test]
    fn a_step_that_does_not_fit_the_action_gets_the_general_words() {
        let delete = line(&[ADMIN_HELPER, "delete", "john"]);
        assert_eq!(box_says("org.trindle.admin.delete-person", &delete), "Delete person john and their files");
        for action in ["org.trindle.admin.add-person", "org.trindle.admin.not-shipped", "org.trindle.admin.delete"] {
            assert_eq!(box_says(action, &delete), "Change system settings", "{action}");
        }
        assert_eq!(box_says("org.trindle.admin.delete-person", &line(&[ADMIN_HELPER, "app-remove", "gimp"])), "Change system settings");
        for action in ["org.trindle.admin.smb-new", "org.trindle.admin.smb-outside"] {
            let said = said_with(action, "x y", &recorded(4242), Path::new("/nonexistent"), "C", &|_| panic!("a command line was read"));
            assert!(said.starts_with("Open a shared folder"), "{said}");
        }
    }

    #[test]
    fn a_command_line_over_the_cap_is_never_cut() {
        let most = usize::try_from(COMMAND_LINE_MOST).unwrap();
        let mut long = line(&[ADMIN_HELPER, "app-remove", "gimp"]);
        long.resize(most, b'x');
        assert_eq!(box_says(ADMIN_ACTION, &long), "Remove gimp", "as long as is read");
        long.push(b'x');
        assert_eq!(box_says(ADMIN_ACTION, &long), "Change system settings", "one more");
    }

    #[test]
    fn only_the_helpers_own_path_with_no_option_before_it_names_a_step() {
        assert_eq!(box_says(ADMIN_ACTION, &line(&[ADMIN_HELPER, "app-remove", "gimp"])), "Remove gimp");
        for words in [&["/home/john/libexec/trindle-admin", "app-remove", "gimp"][..], &["/usr/bin/passwd", "app-remove", "gimp"],
                      &["--user", "root", ADMIN_HELPER, "app-remove", "gimp"], &["--disable-internal-agent", ADMIN_HELPER, "app-remove", "gimp"]] {
            assert_eq!(box_says(ADMIN_ACTION, &line(words)), "Change system settings", "{words:?}");
        }
    }

    #[test]
    fn a_step_is_named_from_a_live_setuid_root_process() {
        use std::os::unix::process::CommandExt;
        // SAFETY: asks the kernel for this process's own user id.
        assert_ne!(unsafe { libc::geteuid() }, 0, "run as an ordinary person");
        let helper = ADMIN_HELPER;
        let (reader, writer) = crate::common::run::pipe().unwrap();
        let (reader, mut writer) = (File::from(reader), File::from(writer));
        // SAFETY: our own pipe: sized to one page, which is then filled, so the next write waits for a reader.
        let size = unsafe { libc::fcntl(writer.as_raw_fd(), libc::F_SETPIPE_SZ, 4096) };
        writer.write_all(&vec![0; usize::try_from(size).unwrap()]).unwrap();
        let mut child = Command::new("/usr/bin/passwd").arg0("pkexec").args([helper, "app-remove", "gimp"])
            .stdin(Stdio::null()).stdout(Stdio::from(writer.try_clone().unwrap())).stderr(Stdio::from(writer)).spawn().unwrap();
        let pid = child.id();
        let read = |name: &str| std::fs::read(format!("/proc/{pid}/{name}")).unwrap_or_default();
        assert!(crate::common::test_clock::until(crate::common::test_clock::TURNS, || {
            read("cmdline").starts_with(b"pkexec\0") && effective_uid(&String::from_utf8_lossy(&read("status"))) == Some(0)
        }), "passwd is set-user-ID root here");
        let exe = std::fs::read_link(format!("/proc/{pid}/exe")).map_err(|e| e.kind());
        let said = said_for(ADMIN_ACTION, "Example words.", &recorded(pid));
        drop(reader);
        let _ = child.wait();
        assert_eq!(exe, Err(ErrorKind::PermissionDenied), "the person may not ask which program it is");
        assert_eq!(said, "Remove gimp");
    }

    #[test]
    fn the_effective_user_is_the_second_number() {
        assert_eq!(effective_uid("Name:\tpkexec\nUid:\t1000\t0\t0\t0\nGid:\t1000\t1000\t1000\t1000\n"), Some(0));
        assert_eq!(effective_uid("Uid:\t0\t1000\t0\t0\n"), Some(1000));
        assert_eq!(effective_uid("Name:\tx\n"), None);
        assert_eq!(root_command_line(std::process::id()), None, "an ordinary person's program");
    }

    #[test]
    fn helper_lines_are_unescaped() {
        assert_eq!(unescape("Password: "), "Password: ");
        assert_eq!(unescape(r#"a\tb\nc\\d\"e"#), "a\tb\nc\\d\"e");
        assert_eq!(unescape(r"caf\303\251"), "café");
        assert_eq!(unescape(r#"\101\0end\"#), "A\0end\\");
    }
}
