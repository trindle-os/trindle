//! Live pictures of windows, one job for the ring's middle and the bar's pictures alike.

use std::rc::{Rc, Weak};
use std::time::Duration;

use tiny_skia::Pixmap;

use crate::ring::open_windows;
use crate::ring::windows::Handle;
use crate::screenshot::cast_capture::{Capture, Source};

use super::Face;

pub(super) const EVERY: Duration = Duration::from_secs(1);

pub(super) const KEPT: Duration = Duration::from_millis(150);

struct Asked {
    of: Weak<Capture>,
    id: u64,
}

impl Drop for Asked {
    fn drop(&mut self) {
        if let Some(capture) = self.of.upgrade() {
            capture.close(self.id);
        }
    }
}

pub(super) struct Live<K = Handle> {
    turn: u64,
    watched: Vec<K>,
    px: u32,
    shots: Vec<(K, Rc<Pixmap>)>,
    asked: Vec<(K, Asked)>,
}

impl<K> Default for Live<K> {
    fn default() -> Self {
        Live { turn: 0, watched: Vec::new(), px: 0, shots: Vec::new(), asked: Vec::new() }
    }
}

impl<K: Clone + PartialEq> Live<K> {
    pub fn watch(&mut self, keys: Vec<K>, px: u32) -> u64 {
        self.stop();
        (self.watched, self.px) = (keys, px);
        self.turn
    }

    pub fn stop(&mut self) {
        self.turn = self.turn.wrapping_add(1);
        self.watched.clear();
        self.shots.clear();
        self.asked.clear();
    }

    pub fn turn(&self) -> u64 {
        self.turn
    }

    pub fn asks(&self, turn: u64) -> &[K] {
        if turn == self.turn { &self.watched } else { &[] }
    }

    fn due(&self, turn: u64) -> Vec<K> {
        self.asks(turn).iter().filter(|k| !self.asked.iter().any(|(a, _)| a == *k)).cloned().collect()
    }

    fn answered(&mut self, turn: u64, key: K, picture: Option<Pixmap>) {
        if turn != self.turn {
            return;
        }
        self.asked.retain(|(k, _)| *k != key);
        if let Some(p) = picture {
            self.keep(turn, key, Rc::new(p));
        }
    }

    pub fn first(&self) -> Option<&K> {
        self.watched.first()
    }

    pub fn px(&self) -> u32 {
        self.px
    }

    pub fn keep(&mut self, turn: u64, key: K, picture: Rc<Pixmap>) {
        if turn != self.turn || !self.watched.contains(&key) {
            return;
        }
        match self.shots.iter_mut().find(|(k, _)| *k == key) {
            Some(shot) => shot.1 = picture,
            None => self.shots.push((key, picture)),
        }
    }

    pub fn shot(&self, key: &K) -> Option<Rc<Pixmap>> {
        self.shots.iter().find(|(k, _)| k == key).map(|(_, p)| p.clone())
    }

    #[cfg(test)]
    pub fn bytes(&self) -> usize {
        self.shots.iter().map(|(_, p)| p.data().len()).sum()
    }
}

impl Face {
    pub(super) fn snap(&mut self, turn: u64) {
        let asks = self.live.asks(turn).to_vec();
        let Some(ws) = self.windows.clone().filter(|_| !asks.is_empty()) else { return };
        let wins = ws.windows();
        if !asks.iter().any(|h| wins.iter().any(|w| w.handle == *h)) {
            return self.live.stop();
        }
        if let Some(cap) = self.capture() {
            let list = cap.windows();
            for h in self.live.due(turn) {
                let Some(id) = wins.iter().position(|w| w.handle == h).and_then(|at| open_windows::capture_of(&list, &wins, at)) else { continue };
                let (ctx, key) = (self.ctx.clone(), h.clone());
                let asked = cap.snapshot(&Source::Window(id), self.live.px(), move |picture| {
                    ctx.face(move |f| f.live.answered(turn, key, picture));
                });
                if let Some(id) = asked {
                    self.live.asked.push((h, Asked { of: Rc::downgrade(&cap), id }));
                }
            }
        }
        let ctx = self.ctx.clone();
        self.ctx.lp.after(EVERY, move || ctx.face(move |f| f.snap(turn)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screenshot::cast_capture::small_picture;

    fn copy_of_a_window(px: u32) -> Rc<Pixmap> {
        let (w, h) = (1920, 1080);
        Rc::new(small_picture(&vec![90; (w * h * 4) as usize], w, h, px).expect("a picture"))
    }

    #[test]
    fn nothing_is_asked_while_nothing_shows_the_pictures_and_a_timer_of_a_job_over_asks_nothing() {
        let mut live: Live<u32> = Live::default();
        assert!(live.asks(live.turn()).is_empty(), "no menu open: nothing asked");
        let turn = live.watch(vec![1, 2], 400);
        assert_eq!(live.asks(turn), [1, 2], "the menu open: a picture of each window");
        live.stop();
        assert!(live.asks(turn).is_empty(), "the menu gone: its timer asks nothing more");
        assert!(live.asks(live.turn()).is_empty(), "and nothing is asked until a menu opens again");
        let again = live.watch(vec![3], 400);
        assert!(live.asks(turn).is_empty() && live.asks(again) == [3], "an old timer stays quiet while a new menu is open");
    }

    #[test]
    fn the_pictures_take_at_most_one_small_picture_per_window_however_often_they_are_made_afresh() {
        let px = (crate::common::style::bar_picture() * 2.0).ceil() as u32;
        let mut live: Live<u32> = Live::default();
        let turn = live.watch(vec![1, 2], px);
        for _ in 0..5 {
            live.keep(turn, 1, copy_of_a_window(px));
            live.keep(turn, 2, copy_of_a_window(px));
        }
        live.keep(turn.wrapping_sub(1), 3, copy_of_a_window(px));
        live.keep(turn, 3, copy_of_a_window(px));
        let most = 2 * (px * px * 4) as usize;
        eprintln!("two windows' pictures, {px} across at most: {} bytes (bound {most})", live.bytes());
        assert!(live.bytes() > 0 && live.bytes() <= most, "{} bytes past {most}", live.bytes());
        assert_eq!(live.bytes(), 2 * copy_of_a_window(px).data().len(), "one picture each, the newest");
        live.stop();
        assert_eq!(live.bytes(), 0, "freed when the menu closes");
    }
}
