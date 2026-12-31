//! A tray icon's menu as a card.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use zbus::zvariant::Value;

use crate::ring::chosen;
use crate::ring::ctx::{Msg, msg};
use crate::toolkit::bus::Bus;
use crate::toolkit::event::Loop;
use crate::toolkit::t;
use crate::toolkit::widget::{self, Length, Node};

use super::{Entry, MENU, Target, WAIT};
use super::look::GLYPH;
use crate::ring::menu_look;

const LINE_GAP: f32 = 8.0;

const SUB_INDENT: f32 = 16.0;

pub(super) fn kids(node: &Value) -> Vec<Entry> {
    let Some(Value::Array(children)) = part(node, 2) else { return Vec::new() };
    children.inner().iter().filter_map(|c| {
        let child = unbox(c);
        let id = part(child, 0).and_then(number).unwrap_or(0) as i32;
        let Some(Value::Dict(d)) = part(child, 1) else { return None };
        let get = |k: &str| d.iter().find(|(n, _)| text(n).as_deref() == Some(k)).map(|(_, v)| unbox(v).clone());
        let words = |k: &str| get(k).and_then(|v| text(&v)).unwrap_or_default();
        let label = crate::common::mnemonic::plain(&words("label"));
        let on = get("toggle-state").and_then(|v| number(&v)).unwrap_or(0) == 1;
        let submenu = words("children-display") == "submenu";
        Some(Entry {
            id,
            label,
            separator: words("type") == "separator",
            visible: get("visible").and_then(|v| truth(&v)) != Some(false),
            enabled: get("enabled").and_then(|v| truth(&v)).unwrap_or(true),
            ticked: !words("toggle-type").is_empty() && on,
            submenu,
            kids: if submenu { kids(child) } else { Vec::new() },
        })
    }).collect()
}

pub(super) fn menu_card(entries: &[Entry], open: &Rc<RefCell<HashSet<i32>>>, to: &Rc<Target>, id: &str) -> Node<Msg> {
    let mut lines = entry_lines(entries, open, to, 0.0);
    let room = !entries.is_empty();
    lines.push(chosen::menu_part(id, room));
    let process = to.process.clone();
    lines.push(menu_line_in(t!("ring-close").into(), room, msg(move |f| {
        if let Some(held) = process.borrow().as_ref() {
            held.end();
        }
        f.close();
    })));
    menu_frame(lines)
}

pub(in crate::ring) enum Part<M = Msg> {
    Line { content: Node<M>, press: M, off: bool, indent: f32, turn: Option<u32> },
    Words(Node<M>),
}

impl<M> Part<M> {
    pub(in crate::ring) fn line(content: Node<M>, press: M) -> Part<M> {
        Part::Line { content, press, off: false, indent: 0.0, turn: None }
    }

    pub(in crate::ring) fn grab(self, turn: u32) -> Part<M> {
        match self {
            Part::Line { content, press, off, indent, .. } => Part::Line { content, press, off, indent, turn: Some(turn) },
            other => other,
        }
    }
}

pub(in crate::ring) fn menu_frame<M>(parts: Vec<Part<M>>) -> Node<M> {
    let mut lines: Vec<Node<M>> = Vec::new();
    let mut run = 0;
    for part in parts {
        match part {
            Part::Words(n) => {
                run = 0;
                lines.push(menu_look::words(n));
            }
            Part::Line { content, press, off, indent, turn } => {
                let mut line = menu_look::line(content, run % 2 == 1).on_press(press).off(off);
                if let Some(turn) = turn {
                    line = line.grab(turn);
                }
                lines.push(if indent > 0.0 { widget::row(vec![widget::space().width(Length::Fixed(indent)), line]).width(Length::Fill) } else { line });
                run += 1;
            }
        }
    }
    menu_look::frame(lines)
}

pub(in crate::ring) fn menu_line<M>(words: String, press: M) -> Part<M> {
    menu_line_in(words, false, press)
}

pub(in crate::ring) fn menu_line_in<M>(words: String, room: bool, press: M) -> Part<M> {
    let label = widget::label(words).width(Length::Fill);
    if !room {
        return Part::line(label, press);
    }
    Part::line(widget::row(vec![glyph(crate::common::no_tick::MARK_ICON, false), label]).gap(LINE_GAP).width(Length::Fill), press)
}

pub(in crate::ring) fn menu_words<M>(words: String) -> Part<M> {
    Part::Words(widget::note(words))
}

pub(super) fn choose(bus: &Bus, lp: &Loop, service: &str, path: &str, id: i32) {
    let (bus, lp, service, path) = (bus.clone(), lp.clone(), service.to_string(), path.to_string());
    crate::common::run::vouched(move |_| {
        let body = (id, "clicked", Value::from(0i32), 0u32);
        bus.call(&service, &path, MENU).method("Event", &body, false, Some(WAIT), &lp, |_| {});
    });
}

fn entry_lines(entries: &[Entry], open: &Rc<RefCell<HashSet<i32>>>, to: &Rc<Target>, indent: f32) -> Vec<Part> {
    let mut lines = Vec::new();
    for e in entries.iter().filter(|e| e.visible) {
        if e.separator {
            continue;
        }
        let id = e.id;
        let press = if e.submenu {
            let open = open.clone();
            msg(move |_| {
                let mut o = open.borrow_mut();
                if !o.remove(&id) {
                    o.insert(id);
                }
            })
        } else {
            let to = to.clone();
            msg(move |f| {
                choose(&to.bus, &to.ctx.lp, &to.service, &to.path, id);
                f.close();
            })
        };
        let mut parts = vec![glyph(crate::common::no_tick::MARK_ICON, e.ticked), widget::label(e.label.clone()).width(Length::Fill)];
        if e.submenu {
            parts.push(glyph("pan-down-symbolic", true));
        }
        let line = widget::row(parts).gap(LINE_GAP).width(Length::Fill);
        lines.push(Part::Line { content: line, press, off: !e.enabled, indent, turn: None });
        if e.submenu && open.borrow().contains(&id) {
            lines.extend(entry_lines(&e.kids, open, to, indent + SUB_INDENT));
        }
    }
    lines
}

fn glyph<M>(name: &'static str, shown: bool) -> Node<M> {
    widget::drawing((GLYPH, GLYPH), "", move |canvas, pen| {
        if shown {
            let size = (GLYPH * pen.scale).round() as u32;
            pen.icons.draw(canvas, name, 0, 0, size, 1, pen.theme.fg);
        }
    })
}

pub(super) fn part<'a>(v: &'a Value<'a>, i: usize) -> Option<&'a Value<'a>> {
    match unbox(v) {
        Value::Structure(s) => s.fields().get(i).map(unbox),
        _ => None,
    }
}

pub(super) fn unbox<'a>(v: &'a Value<'a>) -> &'a Value<'a> {
    match v {
        Value::Value(inner) => unbox(inner),
        _ => v,
    }
}

pub(super) fn text(v: &Value) -> Option<String> {
    match unbox(v) {
        Value::Str(s) => Some(s.to_string()),
        Value::ObjectPath(p) => Some(p.to_string()),
        Value::Signature(s) => Some(s.to_string()),
        _ => None,
    }
}

pub(super) fn truth(v: &Value) -> Option<bool> {
    match unbox(v) {
        Value::Bool(b) => Some(*b),
        _ => None,
    }
}

pub(super) fn number(v: &Value) -> Option<i64> {
    match unbox(v) {
        Value::I32(n) => Some(*n as i64),
        Value::U32(n) => Some(*n as i64),
        Value::I64(n) => Some(*n),
        Value::U8(n) => Some(*n as i64),
        Value::I16(n) => Some(*n as i64),
        Value::U16(n) => Some(*n as i64),
        _ => None,
    }
}
