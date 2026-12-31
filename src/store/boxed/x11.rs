//! A box's own Xwayland, held for as long as the box runs.

use std::path::Path;

use crate::toolkit::t;
use std::process::{Command, Stdio};
use crate::common::x11_rooms::{self, Answer};
use super::run::code_of;

pub(super) fn x11_socket(n: u32) -> String {
    format!("/tmp/.X11-unix/X{n}")
}

pub(super) struct XHold {
    stream: std::os::unix::net::UnixStream,
    told: std::sync::Arc<std::sync::Mutex<Option<x11_rooms::Told>>>,
    reader: Option<std::thread::JoinHandle<()>>,
}

impl XHold {
    pub(super) fn new(stream: std::os::unix::net::UnixStream) -> XHold {
        use std::io::BufRead;
        let told = std::sync::Arc::new(std::sync::Mutex::new(None));
        let reader = stream.try_clone().ok().map(|s| {
            let told = told.clone();
            std::thread::spawn(move || {
                for line in std::io::BufReader::new(s).lines() {
                    let Ok(line) = line else { break };
                    let Some(now) = x11_rooms::Told::parse(&line) else { continue };
                    let mut was = told.lock().unwrap_or_else(|e| e.into_inner());
                    if *was != Some(x11_rooms::Told::Failed) {
                        *was = Some(now);
                    }
                }
            })
        });
        XHold { stream, told, reader }
    }

    pub(super) fn told(&self, code: i32) -> Option<x11_rooms::Told> {
        let end = std::time::Instant::now() + X_WORD_WAIT;
        loop {
            let now = *self.told.lock().unwrap_or_else(|e| e.into_inner());
            if now.is_some() || code == 0 || std::time::Instant::now() >= end {
                return now;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
}

impl Drop for XHold {
    fn drop(&mut self) {
        let _ = self.stream.shutdown(std::net::Shutdown::Both);
        if let Some(r) = self.reader.take() {
            let _ = r.join();
        }
    }
}

pub(super) const X_WORD_WAIT: std::time::Duration = std::time::Duration::from_secs(1);

#[derive(Debug, PartialEq, Eq)]
pub(super) enum XNext {
    Done,
    Again,
    Say,
}

pub(super) fn x_next(told: Option<x11_rooms::Told>, tries: u32) -> XNext {
    match told {
        None => XNext::Done,
        Some(x11_rooms::Told::Lost) if tries < 2 => XNext::Again,
        Some(_) => XNext::Say,
    }
}

pub(super) fn tell_would_not_start(app: &str) {
    tell(x11_rooms::would_not_start(), &t!("store-boxed-x-could-not-open", app = app));
}

pub(super) fn own_x11(name: &str) -> (Option<u32>, Option<XHold>) {
    match x11_rooms::ask(name) {
        Ok((held, Answer::Display(n))) => (Some(n), Some(XHold::new(held))),
        Ok((_, Answer::Off)) => {
            tell(t!("store-boxed-x-off"), t!("store-boxed-x-off-where"));
            (None, None)
        }
        Ok((_, answer)) => {
            eprintln!("trindle-boxed: {name}: no Xwayland of its own ({answer:?})");
            tell(t!("store-boxed-x-many"), t!("store-boxed-x-many-close"));
            (None, None)
        }
        Err(e) => unasked(name, &e.to_string()),
    }
}

pub(super) fn unasked(name: &str, why: &str) -> (Option<u32>, Option<XHold>) {
    eprintln!("trindle-boxed: {name}: {why}; it is started with no display of its own");
    tell(t!("store-boxed-x-unasked"), t!("store-boxed-x-unasked-why"));
    (None, None)
}

pub(crate) fn tell(summary: &str, body: &str) {
    let _ = Command::new(crate::common::system_programs::BUSCTL).args(["--user", "--", "call", "org.freedesktop.Notifications", "/org/freedesktop/Notifications",
        "org.freedesktop.Notifications", "Notify", "susssasa{sv}i", "Apps", "0", "dialog-warning-symbolic", summary, body, "0", "0", "-1"])
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

pub(crate) fn tell_once_a_login(key: &str, summary: &str, body: &str) {
    if std::env::var_os("XDG_RUNTIME_DIR").is_some_and(|d| first_notice(&Path::new(&d).join("trindle-told"), key)) {
        tell(summary, body);
    }
}

fn first_notice(at: &Path, key: &str) -> bool {
    let name: String = key.chars().filter(|c| *c != '/').take(200).collect();
    std::fs::create_dir_all(at).is_ok()
        && std::fs::OpenOptions::new().write(true).create_new(true).open(at.join(format!("{name}.told"))).is_ok()
}

pub(super) fn run_own_x11(app: &str, command: &[String]) -> i32 {
    let opened = || flathub_opened(app, command);
    super::opening::Opening::flathub(app).run(app, opened, |_| opened())
}

fn flathub_opened(app: &str, command: &[String]) -> i32 {
    let made = || {
        let mut c = Command::new(&command[0]);
        c.args(&command[1..]);
        c
    };
    let permissions = crate::common::run::text(&[crate::common::system_programs::FLATPAK, "info", "--show-permissions", app]);
    if !crate::common::access::flatpak_uses_x11(&permissions) {
        return code_of(made().spawn());
    }
    let mut tries = 0;
    loop {
        tries += 1;
        let mut c = made();
        let (display, held) = own_x11(app);
        match display {
            Some(n) => c.env("DISPLAY", format!(":{n}")),
            None => c.env_remove("DISPLAY"),
        };
        let code = code_of(c.spawn());
        let Some(held) = held else { return code };
        let next = x_next(held.told(code), tries);
        drop(held);
        match next {
            XNext::Done => return code,
            XNext::Again => eprintln!("trindle-boxed: {app}: its Xwayland ended under it; starting it again"),
            XNext::Say => {
                tell_would_not_start(app);
                return code;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::first_notice;

    #[test]
    fn an_app_started_over_and_over_is_told_of_once() {
        let d = crate::common::files::private_temp("trindle-notice-test").unwrap();
        let at = d.join("not-opened");
        assert!(first_notice(&at, "org.example.One") && first_notice(&at, "../two"));
        assert!(!first_notice(&at, "org.example.One") && !first_notice(&at, "../two"));
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1, "nothing beside its folder");
        std::fs::remove_dir_all(d).unwrap();
    }
}
