//! The Users page's fingerprint card.

use std::rc::Rc;
use std::time::Duration;

use zbus::zvariant::OwnedObjectPath;
use zbus::Message;

use crate::settings::ui::{confirm, dropdown, group, icon_px, line, on, Kit, Msg};
use crate::toolkit::bus::{get_str, Bus, Failed, Listen, Props};
use crate::toolkit::event::Loop;
use crate::toolkit::t;
use crate::toolkit::theme::sheet;
use crate::toolkit::tiles::Sketch;
use crate::toolkit::widget::{button, column, drawing, Node};

use super::users::Users;

pub(super) const FPRINT: &str = "net.reactivated.Fprint";
const MANAGER_PATH: &str = "/net/reactivated/Fprint/Manager";
const MANAGER: &str = "net.reactivated.Fprint.Manager";
const DEVICE: &str = "net.reactivated.Fprint.Device";
const NO_PRINTS: &str = "net.reactivated.Fprint.Error.NoEnrolledPrints";
const ASKED: Option<Duration> = Some(Duration::from_secs(10));
const ASKED_BY_HAND: Option<Duration> = Some(Duration::from_secs(120));
pub(super) const QUIET: Duration = Duration::from_secs(30);

const ADD: &str = "users:finger-add";
const PRINT: &str = "trindle-fingerprint-symbolic";
use crate::common::icons::STOP_ICON as STOP;
const SAID_LINES: u8 = 3;

pub(super) const FINGERS: [&str; 10] = [
    "right-index-finger", "left-index-finger", "right-thumb", "left-thumb", "right-middle-finger",
    "left-middle-finger", "right-ring-finger", "left-ring-finger", "right-little-finger", "left-little-finger",
];

fn finger_words(finger: &str) -> &'static str {
    match finger {
        "right-index-finger" => t!("settings-users-finger-right-index"),
        "left-index-finger" => t!("settings-users-finger-left-index"),
        "right-thumb" => t!("settings-users-finger-right-thumb"),
        "left-thumb" => t!("settings-users-finger-left-thumb"),
        "right-middle-finger" => t!("settings-users-finger-right-middle"),
        "left-middle-finger" => t!("settings-users-finger-left-middle"),
        "right-ring-finger" => t!("settings-users-finger-right-ring"),
        "left-ring-finger" => t!("settings-users-finger-left-ring"),
        "right-little-finger" => t!("settings-users-finger-right-little"),
        _ => t!("settings-users-finger-left-little"),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Step {
    Started { stages: Option<u32>, swipe: bool },
    Passed,
    Again(Retry),
    Added,
    Failed(Why),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Retry {
    Scan,
    Short,
    Centre,
    Remove,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Why {
    Same,
    Full,
    Unplugged,
    Busy,
    Refused,
    TooLong,
    Other,
}

pub(super) fn status(result: &str, done: bool) -> Step {
    match result {
        "enroll-completed" => Step::Added,
        "enroll-stage-passed" => Step::Passed,
        "enroll-duplicate" => Step::Failed(Why::Same),
        "enroll-data-full" => Step::Failed(Why::Full),
        "enroll-disconnected" => Step::Failed(Why::Unplugged),
        _ if done => Step::Failed(Why::Other),
        "enroll-retry-scan" => Step::Again(Retry::Scan),
        "enroll-swipe-too-short" => Step::Again(Retry::Short),
        "enroll-finger-not-centered" => Step::Again(Retry::Centre),
        "enroll-remove-and-retry" => Step::Again(Retry::Remove),
        _ => Step::Again(Retry::Other),
    }
}

fn why(f: &Failed) -> Why {
    let name = f.name.rsplit('.').next().unwrap_or_default();
    match name {
        "AlreadyInUse" => Why::Busy,
        "PermissionDenied" => Why::Refused,
        "NoSuchDevice" => Why::Unplugged,
        "NoReply" | "Timeout" => Why::TooLong,
        _ => Why::Other,
    }
}

pub(super) fn reader(bus: &Bus, lp: &Loop, done: impl FnOnce(Option<String>) + 'static) {
    bus.call(FPRINT, MANAGER_PATH, MANAGER).method("GetDefaultDevice", &(), false, ASKED, lp, move |r| {
        done(r.ok().and_then(|m| m.body().deserialize::<OwnedObjectPath>().ok()).map(|p| p.to_string()))
    });
}

pub(super) fn kept(bus: &Bus, lp: &Loop, reader: &str, done: impl FnOnce(Result<Vec<&'static str>, Failed>) + 'static) {
    bus.call(FPRINT, reader, DEVICE).method("ListEnrolledFingers", &("",), false, ASKED, lp, move |r| {
        done(match r {
            Ok(m) => {
                let names = m.body().deserialize::<Vec<String>>().unwrap_or_default();
                Ok(FINGERS.into_iter().filter(|f| names.iter().any(|n| n == f)).collect())
            }
            Err(f) if f.name == NO_PRINTS => Ok(Vec::new()),
            Err(f) => Err(f),
        })
    });
}

pub(super) fn remove(bus: &Bus, lp: &Loop, reader: &str, finger: &'static str, done: impl FnOnce(Result<(), Why>) + 'static) {
    let (b, l, r) = (bus.clone(), lp.clone(), reader.to_string());
    bus.call(FPRINT, reader, DEVICE).method("Claim", &("",), true, ASKED_BY_HAND, lp, move |claimed| {
        if let Err(f) = claimed {
            return done(Err(why(&f)));
        }
        let (b2, l2, r2) = (b.clone(), l.clone(), r.clone());
        b.call(FPRINT, &r, DEVICE).method("DeleteEnrolledFinger", &(finger,), true, ASKED_BY_HAND, &l, move |gone| {
            b2.call(FPRINT, &r2, DEVICE).method("Release", &(), false, ASKED, &l2, |_| {});
            done(gone.map(|_| ()).map_err(|f| why(&f)));
        });
    });
}

pub(super) fn enrol(bus: &Bus, lp: &Loop, reader: &str, finger: &'static str, step: impl Fn(Step) + 'static) -> Option<Listen> {
    let step = Rc::new(step);
    let heard = step.clone();
    let listen = bus
        .listen(Some(FPRINT), DEVICE, Some("EnrollStatus"), Some(reader), move |m: &Message| {
            if let Ok((result, done)) = m.body().deserialize::<(String, bool)>() {
                heard(status(&result, done));
            }
        })
        .ok()?;
    let (b, l, r) = (bus.clone(), lp.clone(), reader.to_string());
    bus.call(FPRINT, reader, DEVICE).method("Claim", &("",), true, ASKED_BY_HAND, lp, move |claimed| {
        if let Err(f) = claimed {
            return step(Step::Failed(why(&f)));
        }
        let (b2, l2, r2) = (b.clone(), l.clone(), r.clone());
        b.call(FPRINT, &r, DEVICE).get_all(&l, move |props| {
            let first = started(&props.unwrap_or_default());
            b2.call(FPRINT, &r2, DEVICE).method("EnrollStart", &(finger,), true, ASKED_BY_HAND, &l2, move |r| {
                step(r.map_or_else(|f| Step::Failed(why(&f)), |_| first));
            });
        });
    });
    Some(listen)
}

fn started(props: &Props) -> Step {
    let stages = props.get("num-enroll-stages").and_then(|v| i32::try_from(v).ok());
    Step::Started { stages: stages.filter(|n| (1..=50).contains(n)).map(|n| n as u32), swipe: get_str(props, "scan-type") == "swipe" }
}

pub(super) fn stop(bus: &Bus, lp: &Loop, reader: &str) {
    let (b, l, r) = (bus.clone(), lp.clone(), reader.to_string());
    bus.call(FPRINT, reader, DEVICE).method("EnrollStop", &(), false, ASKED, lp, move |_| {
        b.call(FPRINT, &r, DEVICE).method("Release", &(), false, ASKED, &l, |_| {});
    });
}

#[derive(Clone, Copy, Default)]
pub(super) struct Progress {
    started: bool,
    phone: bool,
    stages: Option<u32>,
    swipe: bool,
    done: u32,
    again: Option<Retry>,
}

impl Progress {
    pub(super) fn hear(&mut self, step: Step) {
        match step {
            Step::Started { stages, swipe } => (self.started, self.stages, self.swipe) = (true, stages, swipe),
            Step::Passed => (self.done, self.again) = (self.done.saturating_add(1), None),
            Step::Again(r) => self.again = Some(r),
            Step::Added => {
                let all = self.stages.unwrap_or(self.done).max(1);
                (self.stages, self.done, self.again) = (Some(all), all, None);
            }
            Step::Failed(_) => {}
        }
    }

    pub(super) fn share(&self) -> f32 {
        match self.stages {
            Some(all) if self.started => self.done.min(all) as f32 / all as f32,
            _ => 0.0,
        }
    }

    fn spoken(&self) -> String {
        match (self.started, self.stages, self.swipe) {
            (true, Some(all), true) => t!("settings-users-fingers-swipes", done = self.done.min(all), all = all),
            (true, Some(all), false) => t!("settings-users-fingers-touches", done = self.done.min(all), all = all),
            _ => progress(self),
        }
    }
}

struct Adding {
    p: Progress,
    said: u32,
    turn: u32,
    _listen: Listen,
}

#[derive(Default)]
pub(super) struct Fingers {
    reader: Option<String>,
    kept: Vec<&'static str>,
    choice: usize,
    adding: Option<Adding>,
    finished: Option<Progress>,
    turns: u32,
}

impl Fingers {
    #[cfg(test)]
    pub(super) fn made_up(reader: &str, kept: Vec<&'static str>, adding: Option<(Progress, Listen)>) -> Fingers {
        let adding = adding.map(|(p, _listen)| Adding { p, said: 0, turn: 1, _listen });
        Fingers { reader: Some(reader.into()), kept, choice: 0, adding, finished: None, turns: 1 }
    }

    pub(super) fn look(&mut self, kit: &mut Kit) {
        let Some(bus) = kit.system.clone() else { return };
        let back = kit.then::<Users, Option<String>>(|me, k, found| {
            me.fingers.reader = found;
            me.fingers.reload(k);
        });
        reader(&bus, &kit.events, back);
    }

    fn reload(&mut self, kit: &mut Kit) {
        let (Some(bus), Some(path)) = (kit.system.clone(), self.reader.clone()) else { return };
        let back = kit.then::<Users, Result<Vec<&'static str>, Failed>>(|me, k, r| match r {
            Ok(kept) => me.fingers.kept = kept,
            Err(_) => k.say(ADD, t!("settings-users-fingers-not-read"), false, false),
        });
        kept(&bus, &kit.events, &path, back);
    }

    pub(super) fn leave(&mut self, kit: &mut Kit) {
        self.finished = None;
        if self.adding.take().is_some() {
            if let (Some(bus), Some(path)) = (kit.system.clone(), self.reader.as_deref()) {
                stop(&bus, &kit.events, path);
            }
        }
    }

    fn free(&self) -> Vec<&'static str> {
        FINGERS.into_iter().filter(|f| !self.kept.contains(f)).collect()
    }

    fn add(&mut self, kit: &mut Kit) {
        if self.adding.is_some() || !crate::toolkit::window::persons_own(crate::common::person_only::SETTINGS_FINGERS) {
            return;
        }
        let Some(finger) = self.free().get(self.choice).copied() else { return };
        let (Some(bus), Some(path)) = (kit.system_for(ADD), self.reader.clone()) else { return };
        self.turns = self.turns.wrapping_add(1);
        let turn = self.turns;
        let tell = kit.each::<Users, Step>(move |me, k, s| me.fingers.stepped(k, turn, s));
        match enrol(&bus, &kit.events, &path, finger, tell) {
            Some(listen) => {
                self.finished = None;
                self.adding = Some(Adding { p: Progress { phone: crate::common::pocketkey::on(), ..Progress::default() }, said: 0, turn, _listen: listen });
            }
            None => kit.say(ADD, t!("settings-users-fingers-failed"), false, false),
        }
    }

    fn quiet_from(&self, kit: &mut Kit, turn: u32, said: u32) {
        kit.after::<Users>(QUIET, move |me, k| {
            if me.fingers.adding.as_ref().is_some_and(|a| a.turn == turn && a.said == said) {
                me.fingers.ended(k, Some(Why::TooLong));
            }
        });
    }

    fn stepped(&mut self, kit: &mut Kit, turn: u32, step: Step) {
        let Some(a) = self.adding.as_mut().filter(|a| a.turn == turn) else { return };
        a.said += 1;
        let said = a.said;
        a.p.hear(step);
        match step {
            Step::Added => {
                self.finished = Some(a.p);
                return self.ended(kit, None);
            }
            Step::Failed(why) => return self.ended(kit, Some(why)),
            _ => {}
        }
        self.quiet_from(kit, turn, said);
    }

    fn ended(&mut self, kit: &mut Kit, why: Option<Why>) {
        if self.adding.take().is_none() {
            return;
        }
        if let (Some(bus), Some(path)) = (kit.system.clone(), self.reader.as_deref()) {
            stop(&bus, &kit.events, path);
        }
        match why {
            None => self.choice = 0,
            Some(w) => {
                if w == Why::Same {
                    self.choice = (self.choice + 1) % self.free().len().max(1);
                }
                kit.say(ADD, failed_words(w), false, false);
            }
        }
        self.reload(kit);
    }

    fn take_away(&mut self, kit: &mut Kit, finger: &'static str) {
        let (Some(bus), Some(path)) = (kit.system_for(ADD), self.reader.clone()) else { return };
        let key = format!("users:finger:{finger}");
        let back = kit.then::<Users, Result<(), Why>>(move |me, k, r| {
            if let Err(w) = r {
                k.say(&key, if w == Why::Refused { t!("settings-users-fingers-remove-refused") } else { t!("settings-users-fingers-not-removed") }, false, false);
            }
            me.fingers.reload(k);
        });
        remove(&bus, &kit.events, &path, finger, back);
    }

    pub(super) fn card(&self, kit: &Kit) -> Option<Node<Msg>> {
        self.reader.as_ref()?;
        let mut rows: Vec<Node<Msg>> = self.kept.iter().map(|&f| {
            line(finger_words(f)).key(format!("users:finger:{f}"))
                .control(confirm::<Users>(&format!("users:finger:{f}"), crate::common::icons::REMOVE_ICON, t!("settings-users-fingers-remove"),
                                          move |me, k| me.fingers.take_away(k, f)))
                .node(kit)
        }).collect();
        let free = self.free();
        if !free.is_empty() || self.adding.is_some() {
            rows.push(self.add_line(kit, free));
        }
        let card = group(t!("settings-users-fingers-title")).icon("auth-fingerprint-symbolic").rows(rows);
        let shown = self.adding.as_ref().map(|a| a.p).or(self.finished);
        Some(match shown {
            Some(p) => card.vis(column(vec![ring(&p, PRINT)]).centred()),
            None => card,
        }.node(kit))
    }

    fn add_line(&self, kit: &Kit, free: Vec<&'static str>) -> Node<Msg> {
        let l = line(t!("settings-users-fingers-add")).key(ADD);
        if let Some(a) = &self.adding {
            return l.keep_sub(progress(&a.p), SAID_LINES)
                .control(button(STOP, t!("settings-users-fingers-stop")).on_press(on::<Users>(|me, k| me.fingers.ended(k, None))))
                .node(kit);
        }
        let names = free.iter().map(|f| finger_words(f).to_string()).collect();
        let pick = dropdown("users:dd:finger", names, Some(self.choice.min(free.len() - 1)), t!("settings-users-fingers-which"),
                            |i| on::<Users>(move |me, _| me.fingers.choice = i));
        l.controls(vec![pick, button(crate::common::icons::ADD_ICON, t!("settings-users-fingers-start")).on_press(on::<Users>(|me, k| me.fingers.add(k)))])
            .node(kit)
    }
}

pub(super) fn ring(p: &Progress, icon: &str) -> Node<Msg> {
    let (share, icon) = (p.share(), icon.to_string());
    let k = sheet();
    let (across, line, inner) = (k.status_icon, k.spinner_line, k.icon_tile_icon);
    drawing((across, across), "", move |canvas, pen| {
        {
            let mut s = Sketch::fit(canvas, pen, (across, across));
            let (centre, radius) = ((across / 2.0, across / 2.0), (across - line) / 2.0);
            let (track, done) = (s.track(), s.highlight());
            s.ring(centre, radius, line, track);
            s.arc(centre, radius, line, 0.0, share, done);
        }
        let (side, whole) = icon_px(inner, pen.scale);
        let at = (((across - inner) / 2.0) * pen.scale).round() as i32;
        pen.icons.draw(canvas, &icon, at, at, side, whole, pen.theme.icon);
    })
    .progress(Some(share))
    .called(p.spoken())
    .polite()
}

pub(super) fn progress(a: &Progress) -> String {
    if !a.started {
        return if a.phone { t!("settings-users-fingers-wait-phone") } else { t!("settings-users-fingers-wait-password") }.into();
    }
    if let Some(r) = a.again {
        return match (r, a.swipe) {
            (Retry::Short, _) => t!("settings-users-fingers-retry-short"),
            (Retry::Centre, _) => t!("settings-users-fingers-retry-centre"),
            (Retry::Remove, _) => t!("settings-users-fingers-retry-remove"),
            (Retry::Scan, _) => t!("settings-users-fingers-retry-scan"),
            (Retry::Other, true) => t!("settings-users-fingers-swipe-again"),
            (Retry::Other, false) => t!("settings-users-fingers-touch-again"),
        }.into();
    }
    if a.swipe { t!("settings-users-fingers-swipe-on") } else { t!("settings-users-fingers-touch-on") }.into()
}

fn failed_words(why: Why) -> &'static str {
    match why {
        Why::Same => t!("settings-users-fingers-same"),
        Why::Full => t!("settings-users-fingers-full"),
        Why::Unplugged => t!("settings-users-fingers-unplugged"),
        Why::Busy => t!("settings-users-fingers-busy"),
        Why::Refused => t!("settings-users-fingers-refused"),
        Why::TooLong => t!("settings-users-fingers-too-long"),
        Why::Other => t!("settings-users-fingers-failed"),
    }
}

#[cfg(test)]
mod tests;
