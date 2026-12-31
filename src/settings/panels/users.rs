//! Users.

use std::collections::HashMap;
use std::ffi::CStr;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::time::Duration;

use image::imageops::FilterType;
use image::DynamicImage;
use tiny_skia::{FillRule, FilterQuality, Paint, Pattern, Pixmap, SpreadMode, Transform};
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};
use zeroize::{Zeroize, Zeroizing};

use crate::common::faces::path_for;
use crate::common::files::home;
use crate::common::run;
use crate::common::sharing::ADMIN_GROUP;
use crate::keyring::migrate as keyring;
use crate::settings::ui::{admin_step, admin_step_secret, confirm, group, headline, icon, line, on, page, why, Kit, Msg, Page, no_chooser};
use crate::common::file_ask::Asking;
use crate::common::file_ask::{self as chooser, Ask};
use crate::toolkit::picture;
use crate::toolkit::t;
use crate::toolkit::widget::{button, column, drawing, grid, row, switch, entry, secret_entry, word_button, Length, Node, Tone};

const FACE_SIZE: u32 = 256;
const FACE: f32 = 56.0;

fn waiting() -> &'static str {
    t!("settings-users-waiting")
}
const ADD_KEY: &str = "users:add";
const KEYRING_KEY: &str = "users:keyring";

struct Person {
    name: String,
    full: String,
    uid: u32,
    admin: bool,
}

fn text(p: *const libc::c_char) -> String {
    if p.is_null() {
        String::new()
    } else {
        // SAFETY: a non-null field of a passwd or group entry is a NUL-terminated string.
        unsafe { CStr::from_ptr(p) }.to_string_lossy().to_string()
    }
}

fn login_defs() -> (u32, u32) {
    let (mut lo, mut hi) = (1000, 60000);
    for line in std::fs::read_to_string("/etc/login.defs").unwrap_or_default().lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() == 2 {
            match parts[0] {
                "UID_MIN" => lo = parts[1].parse().unwrap_or(lo),
                "UID_MAX" => hi = parts[1].parse().unwrap_or(hi),
                _ => {}
            }
        }
    }
    (lo, hi)
}

fn admins() -> Vec<String> {
    let mut out = Vec::new();
    // SAFETY: getgrnam returns null or an entry whose gr_mem is a null-terminated
    // array; it is read at once, before anything else can reuse the buffer.
    unsafe {
        let g = libc::getgrnam(ADMIN_GROUP.as_ptr());
        if g.is_null() {
            return out;
        }
        let mut m = (*g).gr_mem;
        while !m.is_null() && !(*m).is_null() {
            out.push(text(*m));
            m = m.add(1);
        }
    }
    out
}

fn people() -> Vec<Person> {
    let (lo, hi) = login_defs();
    let admins = admins();
    let mut out = Vec::new();
    // SAFETY: the passwd walk is only ever used here, on the main thread.
    unsafe {
        libc::setpwent();
        loop {
            let p = libc::getpwent();
            if p.is_null() {
                break;
            }
            let uid = (*p).pw_uid;
            let shell = text((*p).pw_shell);
            if lo <= uid && uid <= hi && !shell.ends_with("nologin") && !shell.ends_with("false") {
                let name = text((*p).pw_name);
                let full = text((*p).pw_gecos).split(',').next().unwrap_or("").to_string();
                let admin = admins.contains(&name);
                out.push(Person { name, full, uid, admin });
            }
        }
        libc::endpwent();
    }
    out.sort_by_key(|u| u.uid);
    out
}

fn my_name() -> String {
    // SAFETY: getpwuid returns null or an entry that is read at once.
    unsafe {
        let p = libc::getpwuid(libc::getuid());
        if p.is_null() { String::new() } else { text((*p).pw_name) }
    }
}

fn sum_up(people: &[Person], me: &str) -> (String, Tone) {
    let admins = people.iter().filter(|p| p.admin).count();
    let i_am = people.iter().any(|p| p.name == me && p.admin);
    match (people.len(), admins) {
        (_, 0) => (t!("settings-users-sum-nobody-admin").into(), Tone::Warn),
        (1, _) if i_am => (t!("settings-users-sum-only-you").into(), Tone::Plain),
        (1, _) => (t!("settings-users-sum-only-one").into(), Tone::Plain),
        (n, 1) if i_am => (t!("settings-users-sum-you-admin", n = n), Tone::Plain),
        (n, 1) => (t!("settings-users-sum-one-admin", n = n), Tone::Plain),
        (n, a) => (t!("settings-users-sum-admins", n = n, a = a), Tone::Plain),
    }
}

fn fresh_png(source: &Path) -> Option<Vec<u8>> {
    let img = picture::load(source)?;
    let (w, h) = (img.width(), img.height());
    let side = w.min(h);
    if side == 0 {
        return None;
    }
    let small = img.crop_imm((w - side) / 2, (h - side) / 2, side, side)
        .resize_exact(FACE_SIZE, FACE_SIZE, FilterType::Triangle);
    let mut out = std::io::Cursor::new(Vec::new());
    small.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

fn pictures() -> PathBuf {
    pictures_named(&run::text(&["xdg-user-dir", "PICTURES"]))
}

fn pictures_named(said: &str) -> PathBuf {
    let dir = PathBuf::from(said.trim());
    if dir.is_absolute() { dir } else { home() }
}

fn face(img: Option<Rc<DynamicImage>>) -> Node<Msg> {
    let Some(img) = img else { return icon("avatar-default-symbolic", FACE) };
    drawing((FACE, FACE), "", move |canvas, pen| {
        let size = canvas.width().min(canvas.height());
        let Some(mut pic) = Pixmap::new(size, size) else { return };
        if picture::draw(&mut pic.as_mut(), &img, 0, 0, size, size).is_none() {
            return;
        }
        let whole = crate::toolkit::widget::Rect { x: 0.0, y: 0.0, w: size as f32, h: size as f32 };
        let Some(circle) = crate::toolkit::ui::rounded(whole, crate::toolkit::theme::corner_px(crate::toolkit::theme::Part::Picture, size as f32, pen.scale)) else { return };
        let paint = Paint {
            shader: Pattern::new(pic.as_ref(), SpreadMode::Pad, FilterQuality::Bilinear, 1.0, Transform::identity()),
            anti_alias: true,
            ..Paint::default()
        };
        canvas.fill_path(&circle, &paint, FillRule::Winding, Transform::identity(), None);
    })
}

fn pipe_face(name: &str, data: &[u8]) -> Result<(bool, String), String> {
    let helper = run::admin_helper();
    let mut child = Command::new(crate::common::system_programs::PKEXEC).args([helper.as_str(), "face", name])
        .stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped())
        .spawn().map_err(|e| e.to_string())?;
    if let Some(mut input) = child.stdin.take() {
        let _ = input.write_all(data);
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    Ok((out.status.success(), String::from_utf8_lossy(&out.stderr).trim().to_string()))
}

fn auto_login_step(name: &str, on: bool) -> Vec<&str> {
    if on { vec!["auto-login-on", name] } else { vec!["auto-login", name, "no"] }
}

fn admin(kit: &mut Kit, key: &str, args: &[&str], success: &'static str, secret: Option<zeroize::Zeroizing<String>>,
         then: impl FnOnce(&mut Users, &mut Kit) + 'static) {
    let then = move |me: &mut Users, kit: &mut Kit, ok: bool| if ok { then(me, kit) };
    match secret {
        Some(secret) => admin_step_secret::<Users>(kit, key, args, secret, waiting(), success, then),
        None => admin_step::<Users>(kit, key, args, waiting(), success, then),
    }
}

const SECRETS: &str = "org.freedesktop.secrets";
const SECRETS_PATH: &str = "/org/freedesktop/secrets";
const LOGIN_KEYRING: &str = "/org/freedesktop/secrets/collection/login";

fn rekey(kit: &mut Kit, key: String, old: Zeroizing<String>, new: Zeroizing<String>) {
    let Some(bus) = kit.session.clone() else {
        kit.say(&key, not_rekeyed(), false, false);
        return;
    };
    let events = kit.events.clone();
    let failed = kit.then::<Users, ()>(move |_, k, ()| k.say(&key, not_rekeyed(), false, false));
    let b = bus.clone();
    bus.call(SECRETS, SECRETS_PATH, "org.freedesktop.Secret.Service").method(
        "OpenSession", &("plain", Value::from("")), false, Some(Duration::from_secs(5)), &kit.events, move |res| {
            let opened = match res {
                Ok(m) => m.body().deserialize::<(OwnedValue, OwnedObjectPath)>().ok().map(|(_, s)| s),
                Err(e) if no_keyring(&e) => return,
                Err(_) => None,
            };
            let (Some(session), Ok(login)) = (opened, ObjectPath::try_from(LOGIN_KEYRING)) else {
                failed(());
                return;
            };
            let body = (login, secret_for(&session, &old), secret_for(&session, &new));
            b.call(SECRETS, SECRETS_PATH, "org.gnome.keyring.InternalUnsupportedGuiltRiddenInterface").method(
                "ChangeWithMasterPassword", &body, false, Some(Duration::from_secs(10)), &events, move |res| {
                    if let Err(e) = res {
                        let missing = |s: &str| s.contains("NoSuchObject") || s.contains("No such");
                        if !missing(&e.name) && !missing(&e.text) {
                            failed(());
                        }
                    }
                });
        });
}

fn secret_for<'a>(session: &OwnedObjectPath, password: &'a str) -> (OwnedObjectPath, Vec<u8>, &'a [u8], &'static str) {
    (session.clone(), Vec::new(), password.as_bytes(), "text/plain")
}

fn not_rekeyed() -> &'static str {
    t!("settings-users-not-rekeyed")
}

fn no_keyring(e: &crate::toolkit::bus::Failed) -> bool {
    ["ServiceUnknown", "NameHasNoOwner", "Spawn.ServiceNotFound"].iter().any(|n| e.name.contains(n))
}

fn person_key(name: &str) -> String {
    format!("users:{name}")
}

#[derive(Default)]
pub struct Users {
    everyone: Vec<Person>,
    faces: HashMap<String, Rc<DynamicImage>>,
    me: String,
    full: String,
    name: String,
    pw: Zeroizing<String>,
    admin: bool,
    auto: bool,
    starts_for: Option<String>,
    changing: Option<String>,
    now: Zeroizing<String>,
    one: Zeroizing<String>,
    two: Zeroizing<String>,
    switched: bool,
    asking: bool,
    login: Zeroizing<String>,
    shut: Vec<String>,
    extra: Vec<Zeroizing<String>>,
    moving: bool,
    chooser: Option<Asking>,
    turn: u32,
    pub(super) fingers: super::fingers::Fingers,
}

impl Users {
    fn read(&mut self) {
        self.me = my_name();
        self.everyone = people();
        self.faces = self.everyone.iter()
            .filter_map(|u| path_for(&u.name).and_then(|p| picture::load(&p)).map(|i| (u.name.clone(), Rc::new(i))))
            .collect();
        self.switched = keyring::switched();
        self.starts_for = crate::admin::auto_login::auto_login_user();
    }

    fn person(&self, kit: &Kit, u: &Person) -> Node<Msg> {
        let mine = u.name == self.me;
        let key = person_key(&u.name);
        let title = if u.full.is_empty() { u.name.clone() } else { u.full.clone() };
        let sub = if mine { t!("settings-users-this-is-you").to_string() } else { t!("settings-users-login-name").to_string() };
        let n = u.name.clone();
        let mut controls = vec![
            button("image-x-generic-symbolic", t!("settings-users-choose-picture")).on_press(on::<Users>(move |me, k| me.picture(k, n.clone()))),
        ];
        let n = u.name.clone();
        controls.push(button("dialog-password-symbolic", t!("settings-users-change-password")).on_press(on::<Users>(move |me, _| {
            me.changing = Some(n.clone());
            me.now.zeroize();
            me.one.zeroize();
            me.two.zeroize();
            me.turn += 1;
        })));
        if !mine {
            let (n, k) = (u.name.clone(), key.clone());
            controls.push(confirm::<Users>(&format!("users:delete:{}", u.name), crate::common::icons::DELETE_ICON,
                                           t!("settings-users-delete"), move |_, kit| {
                admin(kit, &k, &["delete", n.as_str()], t!("settings-users-deleted"), None, |me, _| me.read());
            }));
        }
        let mut who = line(u.name.clone()).sub(sub).controls(controls).key(key);
        if self.changing.as_deref() == Some(u.name.as_str()) {
            who = who.below(self.password_form(&u.name, mine));
        }
        let top = row(vec![face(self.faces.get(&u.name).cloned()), who.node(kit)]).gap(12.0);

        let akey = format!("users:admin:{}", u.name);
        let stuck = mine && u.admin;
        let tip = if stuck { t!("settings-users-cannot-take-away") } else { t!("settings-users-administrator") };
        let (n, k) = (u.name.clone(), akey.clone());
        let adm = switch(u.admin, tip, move |on_now| {
            let (n, k) = (n.clone(), k.clone());
            on::<Users>(move |_, kit| {
                if stuck {
                    kit.tell(&k, t!("settings-users-cannot-take-away"));
                    return;
                }
                let success = if on_now { t!("settings-users-admin-now") } else { t!("settings-users-admin-no-longer") };
                admin(kit, &k, &["admin", n.as_str(), if on_now { "yes" } else { "no" }], success, None, |me, _| me.read());
            })
        }).off(stuck);
        let adm_line = line(t!("settings-users-administrator"))
            .control(adm).key(akey).node(kit);
        group(title).known_as(person_key(&u.name)).icon("avatar-default-symbolic")
            .rows(vec![top, adm_line, self.auto_line(kit, &u.name)])
            .node(kit)
    }

    fn starts_now(&self, name: &str) -> bool {
        self.starts_for.as_deref() == Some(name)
    }

    fn auto_line(&self, kit: &Kit, name: &str) -> Node<Msg> {
        let key = format!("users:auto:{name}");
        let (n, k) = (name.to_string(), key.clone());
        let sw = switch(self.starts_now(name), t!("settings-users-auto-login"), move |on_now| {
            let (n, k) = (n.clone(), k.clone());
            on::<Users>(move |_, kit| {
                let success = if on_now { t!("settings-users-auto-now") } else { t!("settings-users-auto-no-longer") };
                admin(kit, &k, &auto_login_step(&n, on_now), success, None, |me, _| me.read());
            })
        });
        line(t!("settings-users-auto-login")).sub(t!("settings-users-keyring-locked")).control(sw).key(key).node(kit)
    }

    fn password_form(&self, name: &str, mine: bool) -> Node<Msg> {
        let save = || on::<Users>(|me, k| me.save_password(k));
        let mut boxes = Vec::new();
        if mine {
            boxes.push(secret_entry(&self.now, t!("settings-users-current-password"), |t| on::<Users>(move |me, _| me.now = Zeroizing::new(t.to_string())))
                .key(format!("users:now:{name}")).grab(self.turn));
        }
        let mut one = secret_entry(&self.one, t!("settings-users-new-password"), |t| on::<Users>(move |me, _| me.one = Zeroizing::new(t.to_string())))
            .key(format!("users:one:{name}"));
        if !mine {
            one = one.grab(self.turn);
        }
        boxes.push(one);
        boxes.push(secret_entry(&self.two, t!("settings-users-again"), |t| on::<Users>(move |me, _| me.two = Zeroizing::new(t.to_string())))
            .key(format!("users:two:{name}")).on_submit(save()));
        let buttons = row(vec![
            word_button(t!("settings-users-save")).spoken(t!("settings-users-save-new")).on_press(save()),
            button(crate::common::icons::CLOSE_ICON, t!("settings-users-cancel")).on_press(on::<Users>(|me, _| me.close_password())),
        ]).gap(8.0);
        column(vec![grid(160.0, boxes).gap(8.0), buttons]).gap(8.0).width(Length::Fill)
    }

    fn close_password(&mut self) {
        self.changing = None;
        self.now.zeroize();
        self.one.zeroize();
        self.two.zeroize();
    }

    fn save_password(&mut self, kit: &mut Kit) {
        let Some(name) = self.changing.clone() else { return };
        let key = person_key(&name);
        let mine = name == self.me;
        let (old, a, b) = (self.now.clone(), self.one.clone(), self.two.clone());
        if mine && old.is_empty() {
            kit.say(&key, t!("settings-users-need-current"), false, false);
            return;
        }
        if a.chars().count() < 8 {
            kit.say(&key, t!("settings-users-at-least-8"), false, false);
            return;
        }
        if a != b {
            kit.say(&key, t!("settings-users-no-match"), false, false);
            return;
        }
        self.close_password();
        let (k, new) = (key.clone(), a.clone());
        admin(kit, &key, &["password", name.as_str()], t!("settings-users-password-changed"), Some(a.clone()), move |_, kit| {
            if mine {
                rekey(kit, k, old, new);
            }
        });
    }

    fn picture(&mut self, kit: &mut Kit, name: String) {
        let key = person_key(&name);
        if kit.session_for(&key).is_none() {
            return;
        }
        let globs = ["*.png", "*.PNG", "*.jpg", "*.JPG", "*.jpeg", "*.JPEG", "*.webp", "*.WEBP"];
        let ask = Ask {
            title: t!("settings-users-choose-picture").into(),
            folder: Some(pictures()),
            name: None,
            filters: vec![(t!("settings-users-pictures-filter").into(), globs.iter().map(|g| g.to_string()).collect())],
        };
        let k = key.clone();
        let chosen = kit.then::<Users, Option<PathBuf>>(move |me, kit, picked| {
            me.chooser = None;
            let Some(path) = picked else { return kit.unanswered(&k) };
            let made = kit.then::<Users, Option<Vec<u8>>>(move |me, kit, png| match png {
                Some(data) => me.send_face(kit, name, data),
                None => kit.say(&k, t!("settings-users-png-please"), false, false),
            });
            run::on_thread(move || fresh_png(&path), made);
        });
        self.chooser = chooser::open(&kit.events, ask, chosen);
        kit.started(&key, self.chooser.is_some(), no_chooser());
    }

    fn send_face(&mut self, kit: &mut Kit, name: String, data: Vec<u8>) {
        let key = person_key(&name);
        let who = name.clone();
        kit.say(&key, waiting(), true, true);
        let sent = kit.then::<Users, (Vec<u8>, Result<(bool, String), String>)>(move |me, kit, (data, res)| match res {
            Err(e) => kit.say(&key, &why(&e, t!("settings-users-picture-not-changed")), false, false),
            Ok((true, _)) => {
                kit.lit(&key);
                if name == me.me {
                    kit.settle_quietly(&key, crate::common::files::write_whole(&home().join(".face"), &data),
                                       t!("settings-users-picture-not-shared"));
                }
                me.read();
            }
            Ok((false, err)) => kit.say(&key, &run::admin_error(&err), false, false),
        });
        run::on_thread(move || {
            let res = pipe_face(&who, &data);
            (data, res)
        }, sent);
    }

    fn add_form(&self, kit: &Kit) -> Node<Msg> {
        let full = entry(self.full.clone(), t!("settings-users-full-name"), |t| on::<Users>(move |me, _| {
            me.full = t.clone();
            if me.name.is_empty() || me.auto {
                let first = t.split(' ').next().unwrap_or("").to_lowercase();
                me.name = first.chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).take(32).collect();
                me.auto = true;
            }
        })).key("users:full");
        let name = entry(self.name.clone(), t!("settings-users-login-name-lower"), |t| on::<Users>(move |me, _| {
            me.auto = t.is_empty();
            me.name = t.clone();
        })).key("users:name");
        let pw = secret_entry(&self.pw, t!("settings-users-password"), |t| on::<Users>(move |me, _| me.pw = Zeroizing::new(t.to_string())))
            .key("users:pw");
        let adm = switch(self.admin, t!("settings-users-administrator"), |v| on::<Users>(move |me, _| me.admin = v));
        let add = button(crate::common::icons::ADD_ICON, t!("settings-users-add-this")).on_press(on::<Users>(|me, k| me.add(k)));
        let form = grid(220.0, vec![full, name, pw]).gap(8.0);
        group(t!("settings-users-add-someone")).icon(crate::common::icons::ADD_ICON)
            .rows(vec![line(t!("settings-users-new-account"))
                .control(add).below(form).key(ADD_KEY).node(kit),
                line(t!("settings-users-administrator")).control(adm).node(kit)])
            .node(kit)
    }

    fn add(&mut self, kit: &mut Kit) {
        let n = self.name.trim().to_string();
        let p = self.pw.clone();
        if !crate::admin::valid_name_ok(&n) {
            kit.say(ADD_KEY, t!("settings-users-login-rules"), false, false);
            return;
        }
        if p.chars().count() < 8 {
            kit.say(ADD_KEY, t!("settings-users-password-8"), false, false);
            return;
        }
        if people().iter().any(|u| u.name == n) {
            kit.say(ADD_KEY, &t!("settings-users-exists", name = &n), false, false);
            return;
        }
        let f = self.full.trim().to_string();
        let f = if f.is_empty() { n.clone() } else { f };
        let yes = if self.admin { "yes" } else { "no" };
        admin(kit, ADD_KEY, &["add", n.as_str(), f.as_str(), yes], "", Some(p.clone()), |me, _| {
            me.full.clear();
            me.name.clear();
            me.pw.zeroize();
            me.admin = false;
            me.auto = false;
            me.read();
        });
    }

    fn keyring_card(&self, kit: &Kit) -> Node<Msg> {
        let on_now = self.switched;
        let mut l = line(if on_now { t!("settings-users-kept-trindle") } else { t!("settings-users-kept-gnome") })
            .key(KEYRING_KEY);
        if !on_now {
            l = l.sub(t!("settings-users-could-not-move"));
        }
        if !on_now && !self.moving {
            l = l.control(button(crate::common::icons::MOVE_ICON, t!("settings-users-move-keyring")).on_press(on::<Users>(|me, _| {
                me.open_keyring(Zeroizing::default(), Vec::new());
            })));
        }
        if self.asking {
            l = l.below(self.keyring_form());
        }
        group(t!("settings-users-saved-logins")).icon("dialog-password-symbolic")
            .rows(vec![l.node(kit)])
            .grows()
            .node(kit)
    }

    fn open_keyring(&mut self, login: Zeroizing<String>, shut: Vec<String>) {
        self.asking = true;
        self.login = login;
        self.extra = vec![Zeroizing::default(); shut.len()];
        self.shut = shut;
        self.turn += 1;
    }

    fn close_keyring(&mut self) {
        self.asking = false;
        self.login.zeroize();
        self.shut.clear();
        self.extra.clear();
    }

    fn keyring_form(&self) -> Node<Msg> {
        let go = || on::<Users>(|me, k| me.go_ahead(k));
        let mut pw = secret_entry(&self.login, t!("settings-users-your-password"), |t| on::<Users>(move |me, _| me.login = Zeroizing::new(t.to_string())))
            .key("users:login").on_submit(go());
        if self.shut.is_empty() {
            pw = pw.grab(self.turn);
        }
        let top = row(vec![
            pw,
            word_button(t!("settings-users-go-ahead")).on_press(go()),
            button(crate::common::icons::CLOSE_ICON, t!("settings-users-cancel")).on_press(on::<Users>(|me, _| me.close_keyring())),
        ]).gap(8.0);
        let mut stack = vec![top];
        for (i, label) in self.shut.iter().enumerate() {
            let mut e = secret_entry(self.extra.get(i).map_or("", |x| x.as_str()), t!("settings-users-password-for", name = label),
                              move |t| on::<Users>(move |me, _| {
                                  if let Some(x) = me.extra.get_mut(i) {
                                      *x = Zeroizing::new(t.to_string());
                                  }
                              }))
                .key(format!("users:shut:{i}")).on_submit(go());
            if i == 0 {
                e = e.grab(self.turn);
            }
            stack.push(e);
        }
        column(stack).gap(8.0)
    }

    fn go_ahead(&mut self, kit: &mut Kit) {
        let password = self.login.clone();
        if password.is_empty() {
            kit.say(KEYRING_KEY, t!("settings-users-your-password-please"), false, false);
            return;
        }
        let extra: Vec<Zeroizing<String>> = self.extra.iter().filter(|t| !t.is_empty()).cloned().collect();
        self.close_keyring();
        self.moving = true;
        kit.say(KEYRING_KEY, t!("settings-users-copying"), true, true);
        let me = self.me.clone();
        let login = password.clone();
        let done = kit.then::<Users, Result<usize, keyring::Stopped>>(move |page, kit, done| {
            page.moving = false;
            page.switched = keyring::switched();
            match done {
                Ok(copied) => kit.say(KEYRING_KEY, &t!("settings-users-copied", n = copied), true, false),
                Err(keyring::Stopped::Shut(left)) => {
                    kit.say(KEYRING_KEY, &t!("settings-users-nothing-moved", n = left.len(), names = crate::common::words_list::names(&left)), false, false);
                    page.open_keyring(login, left);
                }
                Err(keyring::Stopped::Failed(e)) => kit.say(KEYRING_KEY, &e, false, false),
            }
        });
        run::on_thread(move || {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| keyring::switch(&me, &password, &extra)))
                .unwrap_or_else(|_| Err(keyring::Stopped::Failed(t!("settings-users-stopped").into())))
        }, done);
    }
}

impl Page for Users {
    fn id(&self) -> &'static str {
        "users"
    }
    fn title(&self) -> &'static str {
        t!("settings-users-title")
    }
    fn icon(&self) -> &'static str {
        "system-users-symbolic"
    }
    fn keywords(&self) -> &'static str {
        t!("settings-users-keywords")
    }
    fn view(&self, kit: &Kit) -> Node<Msg> {
        let (words, _) = sum_up(&self.everyone, &self.me);
        let mut items = vec![headline(words)];
        let mut people: Vec<&Person> = self.everyone.iter().collect();
        people.sort_by_key(|u| u.name != self.me);
        items.extend(people.into_iter().map(|u| self.person(kit, u)));
        if self.everyone.is_empty() {
            let top = row(vec![face(None), line(t!("settings-users-looking-accounts")).node(kit).width(Length::Fill)]).gap(12.0);
            items.push(group(t!("settings-users-people")).icon("avatar-default-symbolic")
                .rows(vec![top, line(t!("settings-users-administrator")).sub(t!("settings-users-looking")).node(kit)]).node(kit));
        }
        items.extend(self.fingers.card(kit));
        items.push(self.add_form(kit));
        items.push(self.keyring_card(kit));
        page(kit, self.title(), self.help(), items)
    }
    fn shown(&mut self, kit: &mut Kit) {
        self.read();
        self.fingers.look(kit);
    }
    fn hidden(&mut self, kit: &mut Kit) {
        self.fingers.leave(kit);
        self.close_password();
        self.close_keyring();
        self.pw.zeroize();
    }
}

#[cfg(test)]
impl Users {
    pub(crate) fn made_up() -> Users {
        let person = |name: &str, full: &str, uid: u32, admin: bool| Person { name: name.into(), full: full.into(), uid, admin };
        Users { everyone: vec![person("john", "John Smith", 1000, true), person("jane", "Jane Smith", 1001, false)],
                me: "john".into(), switched: true, ..Users::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::toolkit::theme::Theme;

    fn left_in(typed: &Zeroizing<String>) -> (*const u8, usize) {
        (typed.as_ptr(), typed.len())
    }

    fn all_zero((at, len): (*const u8, usize)) -> bool {
        // SAFETY: the buffer is still owned by the page's string, which only emptied it.
        unsafe { std::slice::from_raw_parts(at, len) }.iter().all(|b| *b == 0)
    }

    #[test]
    fn every_password_typed_here_is_wiped_when_it_goes() {
        let mut users = Users::made_up();
        users.now = Zeroizing::new("old-pass-john".into());
        users.one = Zeroizing::new("new-pass-john".into());
        users.two = Zeroizing::new("new-pass-john".into());
        users.login = Zeroizing::new("login-pass-john".into());
        let seen = [left_in(&users.now), left_in(&users.one), left_in(&users.two), left_in(&users.login)];
        users.close_password();
        users.close_keyring();
        assert!(seen[..3].iter().all(|s| all_zero(*s)), "the password form left its bytes in memory");
        assert!(all_zero(seen[3]), "the keyring form left its bytes in memory");
    }

    #[test]
    fn the_keyring_secret_lends_the_password_bytes() {
        let password = Zeroizing::new("login-pass-john".to_string());
        let session = OwnedObjectPath::try_from("/org/freedesktop/secrets/session/s1").unwrap();
        let (_, _, bytes, _) = secret_for(&session, &password);
        assert_eq!(bytes.as_ptr(), password.as_ptr());
    }

    #[test]
    fn the_boxes_hand_over_secret_text() {
        let src = include_str!("users.rs");
        let code = src.split("\n#[cfg(test)]").next().unwrap();
        assert!(!code.contains(".secret()"), "a plain entry made secret");
        assert_eq!(code.matches("secret_entry(").count(), 6, "the six boxes");
    }

    #[test]
    fn the_pictures_folder_is_named_and_never_looked_for() {
        assert_eq!(pictures_named("/mnt/share/Pictures\n"), PathBuf::from("/mnt/share/Pictures"));
        assert_eq!(pictures_named("/trindle-test/not-there"), PathBuf::from("/trindle-test/not-there"));
        assert_eq!((pictures_named(""), pictures_named("Pictures")), (home(), home()));
    }
    use crate::toolkit::ui::Ui;
    use crate::toolkit::widget::card;

    #[test]
    fn automatic_login_shows_on_for_that_person_alone() {
        let users = Users { starts_for: Some("jane".into()), ..Users::made_up() };
        assert!(users.starts_now("jane") && !users.starts_now("john"));
        assert!(!Users::made_up().starts_now("john"));
    }

    #[test]
    fn the_automatic_login_switch_sends_on_and_off_to_the_helper() {
        assert_eq!(auto_login_step("jane", true), ["auto-login-on", "jane"]);
        assert_eq!(auto_login_step("jane", false), ["auto-login", "jane", "no"]);
        let shipped = crate::common::shipped_policy::actions(crate::common::shipped_policy::POLICY);
        let action = shipped.iter().find(|a| a.step.as_deref() == Some("auto-login-on")).expect("its own action");
        assert_eq!((action.id.as_str(), action.allow_active.as_str()), ("org.trindle.admin.auto-login-on", "auth_admin"));
    }

    fn form() -> Ui<Msg> {
        let users = Users { now: Zeroizing::new("old-password".into()), one: Zeroizing::new("john-smith-17".into()), two: Zeroizing::new("john-smith-17".into()), ..Users::made_up() };
        let mut ui = Ui::new(column(vec![card(users.password_form("john", true))]).padding(24.0), Theme::new(false, "#fbc711"));
        ui.lay_at(760, 180);
        ui
    }

    #[test]
    fn each_password_box_has_its_own_eye() {
        let mut ui = form();
        let before = ui.boxes();
        let keys = ["users:now:john", "users:one:john", "users:two:john"];
        for key in keys {
            assert!(ui.eye_place(key).is_some(), "{key} has no eye");
        }
        ui.press_eye("users:one:john");
        assert!(ui.shows_secret("users:one:john") && !ui.shows_secret("users:now:john") && !ui.shows_secret("users:two:john"));
        assert_eq!(ui.boxes(), before);
    }

    #[test]
    #[ignore = "writes pictures when TRINDLE_SHOTS names a folder"]
    fn shoot_a_password_box() {
        let Some(dir) = std::env::var_os("TRINDLE_SHOTS") else { return };
        let mut ui = form();
        let shoot = |ui: &mut Ui<Msg>, name: &str| {
            let mut pix = tiny_skia::Pixmap::new(760, 180).unwrap();
            ui.paint(&mut pix.as_mut(), 1.0);
            pix.save_png(std::path::Path::new(&dir).join(format!("eye-settings-password-{name}.png"))).unwrap();
        };
        shoot(&mut ui, "hidden");
        ui.press_eye("users:one:john");
        shoot(&mut ui, "shown");
    }
}
