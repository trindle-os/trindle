//! A window of the ring's own (the pill at the foot of the screen, the label beside a small window, a floating button and its menu) fades in as it is shown and out before it is hidden or closed, over the style sheet's one motion time.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::toolkit::event::Loop;
use crate::toolkit::motion::{self, Tween};
use crate::toolkit::ui::{App, Shown};

pub type Held<A> = Rc<RefCell<Option<Shown<A>>>>;

#[derive(Default)]
pub struct Fader {
    seen: Rc<Cell<f32>>,
    tween: RefCell<Option<Tween>>,
}

impl Fader {
    pub fn seen(&self) -> f32 {
        self.seen.get()
    }

    pub fn fade<A: App<Msg: Clone> + 'static>(&self, lp: &Loop, win: &Held<A>, inwards: bool) {
        self.fade_then(lp, win, inwards, || {});
    }

    pub fn fade_then<A: App<Msg: Clone> + 'static>(&self, lp: &Loop, win: &Held<A>, inwards: bool, then: impl FnOnce() + 'static) {
        if let Some(t) = self.tween.borrow_mut().take() {
            t.stop();
        }
        let (step, done, seen) = (Rc::downgrade(win), Rc::downgrade(win), self.seen.clone());
        let (from, to) = (seen.get(), if inwards { 1.0 } else { 0.0 });
        let t = motion::fade(lp, move |k| {
            let now = from + (to - from) * k;
            seen.set(now);
            if let Some(w) = step.upgrade() {
                if let Some(shown) = &*w.borrow() {
                    shown.set_shown(now);
                }
            }
        }, move || {
            if let Some(w) = done.upgrade().filter(|_| !inwards) {
                if let Some(shown) = &*w.borrow() {
                    shown.window.set_visible(false);
                }
            }
            then();
        });
        *self.tween.borrow_mut() = Some(t);
    }
}

pub fn fade_in<A: App<Msg: Clone> + 'static>(lp: &Loop, shown: &Shown<A>, reach: impl Fn(&dyn Fn(&Shown<A>)) + 'static) {
    shown.set_shown(0.0);
    let _ = motion::fade(lp, move |k| reach(&|s: &Shown<A>| s.set_shown(k)), || {});
}

pub fn fade_out<A: App<Msg: Clone> + 'static>(lp: &Loop, shown: Shown<A>) {
    let held: Held<A> = Rc::new(RefCell::new(Some(shown)));
    let (step, done) = (held.clone(), held);
    let _ = motion::fade(lp, move |k| {
        if let Some(s) = &*step.borrow() {
            s.set_shown(1.0 - k);
        }
    }, move || drop(done.borrow_mut().take()));
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_rings_own_windows_fade_in_and_out() {
        let code = |text: &'static str| crate::common::source::code(text).split("\n#[cfg(test)]\nmod tests {").next().unwrap_or_default().to_string();
        for (file, text, wanted) in [
            ("notice.rs", code(include_str!("notice.rs")), ["fader.fade(", "fader.fade("]),
            ("label_window.rs", code(include_str!("label_window.rs")), ["fader.fade(", "fader.fade("]),
            ("float/mod.rs", code(include_str!("float/mod.rs")), ["fading::fade_in(", "fading::fade_out("]),
        ] {
            assert!(wanted.iter().all(|w| text.contains(w)), "{file} shows or hides a window without fading it");
            assert!(!text.contains("set_visible(false)"), "{file} hides a window at once");
        }
    }
}
