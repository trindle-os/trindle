//! In the tests.

use std::cell::RefCell;

use super::{Steers, ASKS_FIRST};

#[derive(Clone, Default)]
pub(crate) struct Stood {
    version: u32,
    pub clicker: bool,
    pub waits: Option<u32>,
    steering_waits: Option<(u32, String, (bool, bool))>,
    pub held: (bool, bool),
    pub steers: bool,
    press_gone: bool,
    pub firewall_refused: bool,
    pub firewalls: usize,
    wait_lapses: bool,
    root_late: bool,
    pub sent: Vec<&'static str>,
    pub passwords: usize,
    pub on_while_asked: bool,
}

thread_local! {
    static STOOD: RefCell<Option<Stood>> = const { RefCell::new(None) };
}

pub(crate) fn standing(version: u32, during: impl FnOnce()) -> Stood {
    STOOD.with(|s| *s.borrow_mut() = Some(Stood { version, ..Stood::default() }));
    during();
    STOOD.with(|s| s.borrow_mut().take()).unwrap_or_default()
}

fn with<R>(f: impl FnOnce(&mut Stood) -> R) -> Option<R> {
    STOOD.with(|s| s.borrow_mut().as_mut().map(f))
}

pub(crate) fn press_counts(counts: bool) {
    with(|s| s.press_gone = !counts);
}

pub(crate) fn firewall(answered: bool) {
    with(|s| s.firewall_refused = !answered);
}

pub(crate) fn wait_lapses(lapses: bool) {
    with(|s| s.wait_lapses = lapses);
}

pub(crate) fn root_late(late: bool) {
    with(|s| s.root_late = late);
}

pub(crate) fn seen() -> Stood {
    with(|s| s.clone()).unwrap_or_default()
}

pub(super) fn version() -> Option<u32> {
    with(|s| s.version)
}

pub(super) fn clicker_on() -> Option<bool> {
    with(|s| s.clicker)
}

pub(super) fn ask_clicker(serial: u32, on: bool) -> Option<Steers> {
    let kept = crate::common::own_helpers::record().clicker;
    with(|s| {
        s.sent.push(if on { "on" } else { "off" });
        if !on {
            (s.clicker, s.waits) = (false, None);
        } else if s.version < ASKS_FIRST || (kept && s.waits == Some(serial)) {
            (s.clicker, s.waits) = (true, None);
        } else if !s.clicker {
            s.waits = Some(serial);
        }
        match (s.clicker, s.waits) {
            (true, _) => Steers::Yes,
            (false, Some(_)) => Steers::Waiting,
            (false, None) => Steers::No,
        }
    })
}

pub(super) fn drop_clicker_wait() -> bool {
    with(|s| {
        s.sent.push("drop");
        s.waits = None;
    })
    .is_some()
}

pub(crate) fn holds(held: (bool, bool)) {
    with(|s| (s.held, s.steers) = (held, held.0 || held.1));
}

pub(super) fn ask_steering(serial: u32, id: &str, whats: &[&str], on: bool) -> Option<(Steers, Steers)> {
    let record = crate::common::own_helpers::record().steers(id);
    let ask = (whats.contains(&super::CONTROL), whats.contains(&super::CAPTURE));
    let boxed = crate::common::password_ask::asked_any();
    with(|s| {
        let gives = on && ((ask.0 && !s.held.0) || (ask.1 && !s.held.1));
        let kept = (!ask.0 || record.0) && (!ask.1 || record.1);
        let wait = (serial, id.to_string(), ask);
        if gives && !(kept && s.steering_waits.as_ref() == Some(&wait)) {
            if !s.press_gone && !boxed {
                s.steering_waits = Some(wait);
            }
        } else {
            if ask.0 {
                s.held.0 = on;
            }
            if ask.1 {
                s.held.1 = on;
            }
            s.steering_waits = None;
        }
        s.steers = s.held.0 || s.held.1;
        let waits = s.steering_waits.as_ref().map_or((false, false), |w| w.2);
        let said = |held: bool, waits: bool| if held { Steers::Yes } else if waits { Steers::Waiting } else { Steers::No };
        (said(s.held.0, waits.0), said(s.held.1, waits.1))
    })
}

pub(crate) fn root_held<F: FnOnce() -> std::io::Result<()>>(args: &[&str], taken: F) -> Result<std::io::Result<()>, F> {
    let before = crate::common::own_helpers::record();
    match root(args) {
        None => return Err(taken),
        Some(Err(why)) => return Ok(Err(std::io::Error::other(why))),
        Some(Ok(())) => {}
    }
    let ended = taken().and_then(|()| match with(|s| s.root_late) {
        Some(true) => Err(std::io::ErrorKind::PermissionDenied.into()),
        _ => Ok(()),
    });
    Ok(ended.inspect_err(|_| {
        let ["hands-keep", what, id] = args else { return };
        let had = before.steers(id);
        for (one, had) in [(super::CONTROL, had.0), (super::CAPTURE, had.1)] {
            if !had && (*what == one || *what == trindle_shared::hands_record::CONTROL_AND_CAPTURE) {
                let _ = crate::common::own_helpers_set::kept(one, Some(id), false);
            }
        }
    }))
}

pub(crate) fn root(args: &[&str]) -> Option<Result<(), String>> {
    with(|s| {
        s.on_while_asked |= s.clicker || s.steers;
        s.press_gone = true;
        if s.wait_lapses {
            s.steering_waits = None;
        }
    })?;
    if let ["firewall-plugin", _] = args {
        let refused = with(|s| {
            s.firewalls += 1;
            s.firewall_refused
        })?;
        let no = || crate::common::refused::not_done(crate::common::refused::Refused::Cancelled);
        return Some(if refused { Err(no()) } else { Ok(()) });
    }
    let (on, what, id) = match args {
        ["hands-keep", what, id @ ..] => (true, *what, id.first().copied()),
        ["hands-drop", what, id @ ..] => (false, *what, id.first().copied()),
        _ => panic!("not root's to keep: {args:?}"),
    };
    if on {
        with(|s| s.passwords += 1);
    }
    if on && !crate::common::password_ask::answer_now() {
        return Some(Err(crate::common::refused::not_done(crate::common::refused::Refused::Cancelled)));
    }
    Some(crate::common::own_helpers_set::kept(what, id, on).map_err(|e| e.to_string()))
}
