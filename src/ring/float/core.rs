//! The floating buttons' rules with no screen or socket in them.

use std::collections::{BTreeMap, VecDeque};
use std::time::{Duration, Instant};

use crate::common::float::{self, Ask, Flood, Said, Turn};

pub type Conn = u64;

#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    Send(Conn, String),
    Close(Conn),
    Show(String),
    Hide(String),
    Redraw(String, Said),
    RedrawIn(String, Duration),
    Ask(String),
    Copy(Conn, String),
    Selection(Conn, String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    Sent,
    Failed,
    Missing,
}

pub trait Outside {
    fn send(&mut self, conn: Conn, text: &str) -> bool;
    fn close(&mut self, conn: Conn);
    fn show(&mut self, id: &str);
    fn hide(&mut self, id: &str);
    fn redraw(&mut self, id: &str, said: &Said);
    fn redraw_in(&mut self, id: &str, wait: Duration);
    fn ask(&mut self, words: &str) -> Asked;
    fn copy(&mut self, words: &str) -> bool;
    fn selection(&mut self, conn: Conn, id: &str) -> Result<(), &'static str>;
}

struct Link {
    plugin: String,
}

struct Plug {
    said: Said,
    turn: Turn,
    drawn: Option<Instant>,
    waiting: bool,
}

#[derive(Default)]
pub struct Floats {
    links: BTreeMap<Conn, Link>,
    plugs: BTreeMap<String, Plug>,
    floods: BTreeMap<String, Flood>,
    went: BTreeMap<String, Instant>,
    awaiting: VecDeque<Option<Conn>>,
    next: Conn,
}

impl Floats {
    pub fn said(&self, id: &str) -> Said {
        self.plugs.get(id).map(|p| p.said.clone()).unwrap_or_default()
    }

    pub fn closable(&self, id: &str) -> bool {
        !matches!(self.said(id).state, float::State::Listening | float::State::Working)
    }

    pub fn closed_button(&mut self, id: &str) {
        if let Some(p) = self.plugs.get_mut(id) {
            p.turn = Turn::default();
        }
    }

    pub fn connected(&self) -> Vec<String> {
        self.plugs.keys().cloned().collect()
    }

    pub fn accept(&mut self, id: &str, now: Instant) -> Option<(Conn, Vec<Effect>)> {
        let mine = self.links.values().filter(|l| l.plugin == id).count();
        let new = !self.plugs.contains_key(id);
        let soon = new && self.went.get(id).is_some_and(|w| now.saturating_duration_since(*w) < float::SHOW_GAP);
        let flooded = self.floods.entry(id.to_string()).or_default().over(now);
        if flooded || soon || mine >= float::CONNECTIONS || (new && self.plugs.len() >= float::BUTTONS) {
            return None;
        }
        self.next += 1;
        let conn = self.next;
        self.links.insert(conn, Link { plugin: id.to_string() });
        let mut fx = Vec::new();
        if new {
            self.plugs.insert(id.to_string(), Plug { said: Said::default(), turn: Turn::default(), drawn: None, waiting: false });
            fx.push(Effect::Show(id.to_string()));
            fx.extend(self.redraw(id, now));
        }
        Some((conn, fx))
    }

    pub fn packet(&mut self, conn: Conn, body: &[u8], now: Instant, may_type: impl FnOnce(&str) -> bool) -> Vec<Effect> {
        let Some(link) = self.links.get(&conn) else { return Vec::new() };
        let id = link.plugin.clone();
        if self.floods.entry(id.clone()).or_default().over(now) {
            return self.closed(conn, now);
        }
        match float::parse(body) {
            None => self.bad(conn, now),
            Some(Ask::State(said)) => {
                if let Some(p) = self.plugs.get_mut(&id) {
                    p.said = said;
                }
                self.redraw(&id, now)
            }
            Some(Ask::Type(words)) => {
                let Some(plug) = self.plugs.get_mut(&id) else { return Vec::new() };
                let admitted = plug.turn.open(now)
                    .and_then(|()| if may_type(&id) { Ok(()) } else { Err(float::NOT_ALLOWED) })
                    .and_then(|()| plug.turn.admit(now, words.len()));
                if let Err(why) = admitted {
                    return vec![Effect::Send(conn, float::err(why))];
                }
                self.awaiting.push_back(Some(conn));
                vec![Effect::Ask(words)]
            }
            Some(Ask::Selection) => {
                let Some(plug) = self.plugs.get_mut(&id) else { return Vec::new() };
                match plug.turn.read(now) {
                    Ok(()) => vec![Effect::Selection(conn, id)],
                    Err(why) => vec![Effect::Send(conn, float::err(why))],
                }
            }
            Some(Ask::Part(words)) => self.piece(conn, &id, now, may_type, words, false),
            Some(Ask::Clip(words)) => self.piece(conn, &id, now, may_type, words, true),
        }
    }

    fn piece(&mut self, conn: Conn, id: &str, now: Instant, may_type: impl FnOnce(&str) -> bool, words: String, last: bool) -> Vec<Effect> {
        let Some(plug) = self.plugs.get_mut(id) else { return Vec::new() };
        let taken = plug.turn.open_copy(now)
            .and_then(|()| if may_type(id) { Ok(()) } else { Err(float::NOT_ALLOWED) })
            .and_then(|()| plug.turn.piece(now, &words, last));
        match taken {
            Err(why) => vec![Effect::Send(conn, float::err(why))],
            Ok(None) => vec![Effect::Send(conn, float::OK.to_string())],
            Ok(Some(whole)) => vec![Effect::Copy(conn, whole)],
        }
    }

    pub fn bad(&mut self, conn: Conn, now: Instant) -> Vec<Effect> {
        let mut fx = vec![Effect::Send(conn, float::err(float::BAD_REQUEST))];
        fx.extend(self.closed(conn, now));
        fx
    }

    pub fn closed(&mut self, conn: Conn, now: Instant) -> Vec<Effect> {
        let Some(link) = self.links.remove(&conn) else { return Vec::new() };
        self.awaiting.iter_mut().filter(|a| **a == Some(conn)).for_each(|a| *a = None);
        let mut fx = vec![Effect::Close(conn)];
        if !self.links.values().any(|l| l.plugin == link.plugin) {
            self.plugs.remove(&link.plugin);
            self.went.insert(link.plugin.clone(), now);
            fx.push(Effect::Hide(link.plugin));
        }
        fx
    }

    pub fn remove_plugin(&mut self, id: &str, now: Instant) -> Vec<Effect> {
        let all: Vec<Conn> = self.links.iter().filter(|(_, l)| l.plugin == id).map(|(c, _)| *c).collect();
        let mut fx: Vec<Effect> = all.into_iter().flat_map(|c| self.closed(c, now)).collect();
        self.floods.remove(id);
        self.went.remove(id);
        if self.plugs.remove(id).is_some() {
            fx.push(Effect::Hide(id.to_string()));
        }
        fx
    }

    pub fn press(&mut self, id: &str, own: bool, now: Instant) -> Vec<Effect> {
        if !own {
            return Vec::new();
        }
        let Some(plug) = self.plugs.get_mut(id) else { return Vec::new() };
        plug.turn.press(now);
        self.links.iter().filter(|(_, l)| l.plugin == id).map(|(c, _)| Effect::Send(*c, float::PRESS.to_string())).collect()
    }

    pub fn shortcut(&mut self, id: &str, now: Instant) {
        if let Some(plug) = self.plugs.get_mut(id) {
            plug.turn.press(now);
        }
    }

    pub fn selected(&mut self, conn: Conn, text: Option<&str>) -> Vec<Effect> {
        if !self.links.contains_key(&conn) {
            return Vec::new();
        }
        match text {
            Some(t) => float::selection_packets(t).into_iter().map(|p| Effect::Send(conn, p)).collect(),
            None => vec![Effect::Send(conn, float::err(float::NOT_NOW))],
        }
    }

    fn needs_login(&mut self) -> Vec<Effect> {
        let Some(Some(conn)) = self.awaiting.pop_back() else { return Vec::new() };
        vec![Effect::Send(conn, float::err(float::NEEDS_LOGIN))]
    }

    pub fn answer(&mut self, typed: bool) -> Vec<Effect> {
        let Some(Some(conn)) = self.awaiting.pop_front() else { return Vec::new() };
        Self::reply(conn, typed)
    }

    pub fn refuse_all(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.awaiting).into_iter().flatten().flat_map(|c| Self::reply(c, false)).collect()
    }

    fn reply(conn: Conn, typed: bool) -> Vec<Effect> {
        vec![Effect::Send(conn, if typed { float::OK.to_string() } else { float::err(float::NOT_NOW) })]
    }

    fn redraw(&mut self, id: &str, now: Instant) -> Vec<Effect> {
        let Some(p) = self.plugs.get_mut(id) else { return Vec::new() };
        let since = p.drawn.map(|d| now.saturating_duration_since(d));
        match since {
            Some(s) if s < float::REDRAW => {
                if std::mem::replace(&mut p.waiting, true) {
                    Vec::new()
                } else {
                    vec![Effect::RedrawIn(id.to_string(), float::REDRAW - s)]
                }
            }
            _ => {
                (p.drawn, p.waiting) = (Some(now), false);
                vec![Effect::Redraw(id.to_string(), p.said.clone())]
            }
        }
    }

    pub fn tick(&mut self, id: &str, now: Instant) -> Vec<Effect> {
        match self.plugs.get_mut(id) {
            Some(p) if p.waiting => {
                p.waiting = false;
                p.drawn = Some(now);
                vec![Effect::Redraw(id.to_string(), p.said.clone())]
            }
            _ => Vec::new(),
        }
    }

    pub fn apply(&mut self, effects: Vec<Effect>, now: Instant, out: &mut dyn Outside) {
        let mut todo: VecDeque<Effect> = effects.into();
        while let Some(e) = todo.pop_front() {
            match e {
                Effect::Send(c, text) => {
                    if !out.send(c, &text) {
                        todo.extend(self.closed(c, now));
                    }
                }
                Effect::Close(c) => out.close(c),
                Effect::Show(id) => out.show(&id),
                Effect::Hide(id) => out.hide(&id),
                Effect::Redraw(id, said) => out.redraw(&id, &said),
                Effect::RedrawIn(id, wait) => out.redraw_in(&id, wait),
                Effect::Ask(words) => match out.ask(&words) {
                    Asked::Sent => {}
                    Asked::Failed => todo.extend(self.refuse_all()),
                    Asked::Missing => todo.extend(self.needs_login()),
                },
                Effect::Selection(c, id) => {
                    if let Err(why) = out.selection(c, &id) {
                        todo.push_front(Effect::Send(c, float::err(why)));
                    }
                }
                Effect::Copy(c, words) => {
                    let reply = if out.copy(&words) { float::OK.to_string() } else { float::err(float::NOT_NOW) };
                    todo.push_front(Effect::Send(c, reply));
                }
            }
        }
    }
}
