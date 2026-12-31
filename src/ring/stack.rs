//! Which notification circles are out, their sizes and what waits to come back.

use super::circles::{cleared, places_sharing, size_at, snoozing, Corner, Face, Held, Shape, Sizes, Snooze, TEXT};

struct Item {
    id: u32,
    pinned: bool,
    face: Face,
    hovering: bool,
    rest: Shape,
    grown: Shape,
    from: Shape,
    to: Shape,
    since: u64,
    stay: u64,
    expires: Option<u64>,
    put: Option<(f32, f32)>,
    held: Option<Option<(f32, f32)>>,
    going: Option<u64>,
    face_was: (Face, u64),
}

impl Item {
    fn expiry(&self, now: u64) -> Option<u64> {
        if self.pinned || self.hovering || self.face == Face::Snooze || self.stay == 0 { None } else { Some(now + self.stay) }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Due {
    pub closed: Vec<u32>,
    pub back: Vec<u32>,
}

fn keep_inside(p: (f32, f32), d: Shape, (w, h): (f32, f32)) -> (f32, f32) {
    (p.0.clamp(0.0, (w - d.w).max(0.0)).round(), p.1.clamp(0.0, (h - d.h).max(0.0)).round())
}

pub struct Stack {
    k: Sizes,
    slide: u64,
    items: Vec<Item>,
    asleep: Vec<(u32, u64, Shape)>,
}

impl Stack {
    pub fn new(k: Sizes, slide: u64) -> Stack {
        Stack { k, slide, items: Vec::new(), asleep: Vec::new() }
    }

    pub fn restyle(&mut self, k: Sizes, slide: u64, now: u64) {
        self.k = k;
        self.slide = slide;
        for i in 0..self.items.len() {
            if self.items[i].going.is_some() {
                continue;
            }
            self.items[i].rest = self.floor(self.items[i].rest);
            self.items[i].grown = self.items[i].grown.at_least(self.items[i].rest);
            self.retarget(i, now);
        }
    }

    pub fn has(&self, id: u32) -> bool {
        self.at(id).is_some()
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.asleep.is_empty()
    }

    pub fn many(&self) -> bool {
        self.items.iter().filter(|i| i.going.is_none()).count() >= 2
    }

    fn at(&self, id: u32) -> Option<usize> {
        self.items.iter().position(|i| i.id == id && i.going.is_none())
    }

    fn item(id: u32, rest: Shape, stay: u64, now: u64) -> Item {
        Item {
            id, pinned: false, face: Face::Note, hovering: false, rest, grown: rest, from: rest, to: rest, since: now,
            stay, expires: (stay > 0).then_some(now + stay), put: None, held: None, going: None, face_was: (Face::Note, 0),
        }
    }

    #[cfg(test)]
    pub fn add(&mut self, id: u32, seconds: i32, now: u64) {
        self.add_sized(id, seconds, Shape::square(self.k.across, TEXT), now);
    }

    pub fn add_sized(&mut self, id: u32, seconds: i32, rest: Shape, now: u64) {
        self.asleep.retain(|(s, _, _)| *s != id);
        let stay = seconds.max(0) as u64 * 1000;
        if let Some(i) = self.at(id) {
            let item = &mut self.items[i];
            item.stay = stay;
            item.expires = item.expiry(now);
            self.set_rest(id, rest, now);
            return;
        }
        let rest = self.floor(rest);
        self.items.retain(|i| i.id != id);
        self.items.push(Self::item(id, rest, stay, now));
    }

    fn floor(&self, rest: Shape) -> Shape {
        let least = self.k.least.min(self.k.across);
        Shape { w: rest.w.max(least), h: rest.h.max(least), words: rest.words }
    }

    pub fn set_rest(&mut self, id: u32, rest: Shape, now: u64) {
        let Some(i) = self.at(id) else { return };
        self.items[i].rest = self.floor(rest);
        self.items[i].grown = self.items[i].grown.at_least(self.items[i].rest);
        self.retarget(i, now);
    }

    pub fn rest(&self, id: u32) -> Shape {
        self.at(id).map_or(Shape::square(self.k.across, TEXT), |i| self.items[i].rest)
    }

    #[cfg(test)]
    pub fn close(&mut self, id: u32) {
        self.items.retain(|i| i.id != id);
        self.asleep.retain(|(s, _, _)| *s != id);
    }

    pub fn leave(&mut self, id: u32, now: u64) {
        self.asleep.retain(|(s, _, _)| *s != id);
        let Some(i) = self.at(id) else { return };
        if self.slide == 0 {
            self.items.remove(i);
            return;
        }
        let d = self.across_of(i, now);
        let item = &mut self.items[i];
        (item.from, item.to, item.since, item.going, item.expires, item.held, item.hovering) = (d, d, now, Some(now), None, None, false);
    }

    pub fn going(&self, id: u32, now: u64) -> Option<f32> {
        let item = self.items.iter().find(|i| i.id == id && i.going.is_some())?;
        Some(self.share(item.going.unwrap_or(now), now))
    }

    pub fn face_change(&self, id: u32, now: u64) -> Option<(Face, f32)> {
        let item = &self.items[self.at(id)?];
        let k = self.share(item.face_was.1, now);
        (item.face_was.0 != item.face && k < 1.0).then_some((item.face_was.0, k))
    }

    fn share(&self, since: u64, now: u64) -> f32 {
        if self.slide == 0 {
            return 1.0;
        }
        crate::toolkit::motion::ease().at(now.saturating_sub(since) as f32 / self.slide as f32)
    }

    fn set_face(&mut self, i: usize, face: Face, now: u64) {
        let item = &mut self.items[i];
        if item.face != face {
            item.face_was = (item.face, now);
            item.face = face;
        }
    }

    pub fn pinned(&self, id: u32) -> bool {
        self.at(id).is_some_and(|i| self.items[i].pinned)
    }

    pub fn face(&self, id: u32) -> Face {
        self.at(id).map_or(Face::Note, |i| self.items[i].face)
    }

    pub fn hovering(&self, id: u32) -> bool {
        self.at(id).is_some_and(|i| self.items[i].hovering)
    }

    pub fn toggle_pin(&mut self, id: u32, now: u64) -> bool {
        let Some(i) = self.at(id) else { return false };
        let item = &mut self.items[i];
        item.pinned = !item.pinned;
        if !item.pinned {
            item.put = None;
            item.held = None;
        }
        item.expires = item.expiry(now);
        item.pinned
    }

    pub fn set_pin(&mut self, id: u32, pinned: bool, now: u64) -> bool {
        match self.at(id) {
            Some(i) if self.items[i].pinned != pinned => {
                self.toggle_pin(id, now);
                true
            }
            _ => false,
        }
    }

    pub fn point(&mut self, id: u32, on: bool, grown: Shape, now: u64) {
        let Some(i) = self.at(id) else { return };
        let item = &mut self.items[i];
        item.grown = Shape { w: grown.w.max(item.rest.w), ..grown };
        if item.hovering != on {
            item.hovering = on;
            item.expires = item.expiry(now);
        }
        self.retarget(i, now);
    }

    pub fn open_snooze(&mut self, id: u32, now: u64) {
        let Some(i) = self.at(id) else { return };
        self.set_face(i, Face::Snooze, now);
        self.items[i].expires = None;
        self.retarget(i, now);
    }

    pub fn back(&mut self, id: u32, now: u64) {
        let Some(i) = self.at(id) else { return };
        self.set_face(i, Face::Note, now);
        let item = &mut self.items[i];
        item.expires = item.expiry(now);
        self.retarget(i, now);
    }

    pub fn snooze(&mut self, id: u32, after: Snooze, clock: (i32, i32, i32), now: u64) {
        let Some(i) = self.at(id) else { return };
        let rest = self.items[i].rest;
        self.leave(id, now);
        let wake = now + after.seconds(clock.0, clock.1, clock.2).max(1) as u64 * 1000;
        self.asleep.push((id, wake, rest));
    }

    pub fn clear_all(&mut self, now: u64) -> Vec<u32> {
        let held: Vec<Held> = self.items.iter().filter(|i| i.going.is_none())
            .map(|i| Held { id: i.id, pinned: i.pinned, moved: i.put.is_some() }).collect();
        let gone = cleared(&held);
        for id in &gone {
            self.leave(*id, now);
        }
        gone
    }

    fn retarget(&mut self, i: usize, now: u64) {
        let across = self.across_of(i, now);
        let item = &self.items[i];
        let to = match item.face {
            Face::Snooze => snoozing(item.rest),
            _ if item.hovering => item.grown,
            _ => item.rest,
        };
        if to == item.to {
            return;
        }
        let item = &mut self.items[i];
        item.from = across;
        item.to = to;
        item.since = now;
    }

    fn across_of(&self, i: usize, now: u64) -> Shape {
        let item = &self.items[i];
        if self.slide == 0 {
            return item.to;
        }
        size_at(item.from, item.to, now.saturating_sub(item.since) as f32 / self.slide as f32)
    }

    fn room_kept(&self, i: usize, now: u64) -> f32 {
        self.items[i].going.map_or(1.0, |since| 1.0 - self.share(since, now))
    }

    #[cfg(test)]
    pub fn across(&self, id: u32, now: u64) -> Shape {
        self.at(id).map_or(Shape::square(self.k.across, TEXT), |i| self.across_of(i, now))
    }

    pub fn moving(&self, now: u64) -> bool {
        let busy = |i: &Item| i.from != i.to || i.going.is_some() || i.face_was.0 != i.face;
        self.items.iter().any(|i| busy(i) && now < i.since.max(i.face_was.1) + self.slide)
    }

    pub fn places(&self, corner: Corner, screen: (f32, f32), now: u64) -> Vec<(u32, f32, f32, Shape)> {
        let sizes: Vec<Shape> = (0..self.items.len()).map(|i| self.across_of(i, now).whole()).collect();
        let column: Vec<(Shape, f32)> = (0..self.items.len()).filter(|i| self.items[*i].put.is_none())
            .map(|i| (sizes[i], self.room_kept(i, now))).collect();
        let mut column = places_sharing(corner, screen, &column, self.k).into_iter();
        let mut out = Vec::new();
        for (item, d) in self.items.iter().zip(&sizes) {
            match item.put {
                Some(p) => {
                    let (x, y) = keep_inside(p, *d, screen);
                    out.push((item.id, x, y, *d));
                }
                None => {
                    if let Some((x, y, d)) = column.next() {
                        out.push((item.id, x, y, d));
                    }
                }
            }
        }
        out
    }

    pub fn pinned_places(&self) -> Vec<(u32, Option<(f32, f32)>)> {
        self.items.iter().filter(|i| i.pinned && i.going.is_none()).map(|i| (i.id, i.put)).collect()
    }

    pub fn sleepers(&self) -> Vec<(u32, u64)> {
        self.asleep.iter().map(|(id, wake, _)| (*id, *wake)).collect()
    }

    pub fn restore(&mut self, id: u32, rest: Shape, put: Option<(f32, f32)>, wake: Option<u64>, now: u64) {
        match wake {
            Some(w) => {
                self.asleep.retain(|(s, _, _)| *s != id);
                self.asleep.push((id, w, self.floor(rest)));
            }
            None => {
                self.add_sized(id, 0, rest, now);
                self.set_pin(id, true, now);
                if let Some(i) = self.at(id) {
                    self.items[i].put = put;
                }
            }
        }
    }

    pub fn moved(&self, id: u32) -> bool {
        self.at(id).is_some_and(|i| self.items[i].put.is_some())
    }

    pub fn holding(&self, id: u32) -> bool {
        self.at(id).is_some_and(|i| self.items[i].held.is_some())
    }

    pub fn pick_up(&mut self, id: u32, local: (f32, f32), corner: Corner, screen: (f32, f32), now: u64) -> bool {
        let Some(i) = self.at(id).filter(|i| self.items[*i].pinned && self.items[*i].held.is_none()) else { return false };
        let Some((_, x, y, d)) = self.places(corner, screen, now).into_iter().find(|p| p.0 == id) else { return false };
        let before = self.items[i].put;
        self.items[i].held = Some(before);
        self.items[i].put = Some(keep_inside((x + local.0 - d.w / 2.0, y + local.1 - d.h / 2.0), d, screen));
        true
    }

    pub fn drag(&mut self, id: u32, window: (f32, f32), local: (f32, f32), screen: (f32, f32), now: u64) {
        let Some(i) = self.at(id).filter(|i| self.items[*i].held.is_some()) else { return };
        let d = self.across_of(i, now).whole();
        self.items[i].put = Some(keep_inside((window.0 + local.0 - d.w / 2.0, window.1 + local.1 - d.h / 2.0), d, screen));
    }

    pub fn drop_held(&mut self, id: u32) {
        if let Some(i) = self.at(id) {
            self.items[i].held = None;
        }
    }

    pub fn put_back(&mut self, id: u32) {
        if let Some(i) = self.at(id) {
            if let Some(before) = self.items[i].held.take() {
                self.items[i].put = before;
            }
        }
    }

    pub fn nudge(&mut self, id: u32, by: (f32, f32), corner: Corner, screen: (f32, f32), now: u64) -> bool {
        let Some(i) = self.at(id).filter(|i| self.items[*i].pinned) else { return false };
        let Some((_, x, y, d)) = self.places(corner, screen, now).into_iter().find(|p| p.0 == id) else { return false };
        self.items[i].put = Some(keep_inside((x + by.0, y + by.1), d, screen));
        true
    }

    pub fn next_wake(&self) -> Option<u64> {
        let gone = self.items.iter().filter_map(|i| i.going.map(|since| since + self.slide));
        self.items.iter().filter_map(|i| i.expires).chain(gone).chain(self.asleep.iter().map(|(_, t, _)| *t)).min()
    }

    pub fn tick(&mut self, now: u64) -> Due {
        let mut due = Due::default();
        let slide = self.slide;
        self.items.retain(|i| i.going.is_none_or(|since| now < since + slide));
        let out: Vec<u32> = self.items.iter().filter(|i| i.expires.is_some_and(|t| t <= now)).map(|i| i.id).collect();
        for id in out {
            self.leave(id, now);
            due.closed.push(id);
        }
        let mut still = Vec::new();
        for (id, wake, rest) in std::mem::take(&mut self.asleep) {
            if wake <= now {
                self.items.retain(|i| i.id != id);
                self.items.push(Self::item(id, rest, 0, now));
                due.back.push(id);
            } else {
                still.push((id, wake, rest));
            }
        }
        self.asleep = still;
        due
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::circles;
    use crate::toolkit::text::Fonts;

    fn kit() -> Sizes {
        Sizes { across: 160.0, least: 96.0, gap: 12.0, margin: 24.0, button: 24.0 }
    }

    const SLIDE: u64 = 200;

    fn c(d: f32) -> Shape {
        Shape::square(d, TEXT)
    }
    const SCREEN: (f32, f32) = (1280.0, 1000.0);

    fn ids(s: &Stack) -> Vec<u32> {
        s.items.iter().map(|i| i.id).collect()
    }

    fn stack() -> Stack {
        Stack::new(kit(), SLIDE)
    }

    #[test]
    fn a_notification_goes_when_its_time_is_up_and_not_before() {
        let mut s = stack();
        s.add(1, 5, 1_000);
        assert_eq!(s.next_wake(), Some(6_000));
        assert_eq!(s.tick(5_999), Due::default());
        assert!(s.has(1));
        assert_eq!(s.tick(6_000).closed, vec![1]);
        assert!(!s.has(1));
        s.tick(6_000 + SLIDE);
        s.add(2, 0, 0);
        assert_eq!(s.next_wake(), None);
        assert_eq!(s.tick(10_000_000), Due::default());
    }

    #[test]
    fn pointing_holds_a_notification_and_leaving_starts_its_whole_time_again() {
        let mut s = stack();
        s.add(1, 5, 0);
        s.point(1, true, c(160.0), 4_000);
        assert_eq!(s.tick(60_000), Due::default());
        s.point(1, false, c(160.0), 60_000);
        assert_eq!(s.next_wake(), Some(65_000));
        assert_eq!(s.tick(64_999).closed, Vec::<u32>::new());
        assert_eq!(s.tick(65_000).closed, vec![1]);
    }

    #[test]
    fn a_pin_made_in_the_list_is_set_and_not_toggled() {
        let mut s = stack();
        s.add(1, 5, 0);
        assert!(s.set_pin(1, true, 0) && s.pinned(1));
        assert!(!s.set_pin(1, true, 0) && s.pinned(1), "already pinned: nothing changes");
        assert_eq!(s.tick(1_000_000), Due::default(), "it waits to be closed");
        assert!(s.set_pin(1, false, 2_000_000) && !s.pinned(1));
        assert_eq!(s.next_wake(), Some(2_005_000), "let go, it follows how long it stays again");
        assert!(!s.set_pin(9, true, 0), "no such circle");
    }

    #[test]
    fn a_pinned_notification_waits_to_be_closed_and_ignores_clear_all() {
        let mut s = stack();
        for id in 1..=3 {
            s.add(id, 5, 0);
        }
        assert!(s.toggle_pin(2, 0));
        assert!(s.pinned(2));
        assert_eq!(s.clear_all(0), vec![1, 3]);
        s.tick(SLIDE);
        assert_eq!(ids(&s), vec![2]);
        assert_eq!(s.tick(1_000_000), Due::default());
        assert!(s.has(2));
        assert!(!s.toggle_pin(2, 2_000_000));
        assert_eq!(s.tick(2_004_999).closed, Vec::<u32>::new());
        assert_eq!(s.tick(2_005_000).closed, vec![2]);
        s.add(7, 0, 0);
        s.toggle_pin(7, 0);
        s.close(7);
        assert!(!s.has(7));
    }

    #[test]
    fn clear_all_is_for_two_or_more() {
        let mut s = stack();
        s.add(1, 0, 0);
        assert!(!s.many());
        s.add(2, 0, 0);
        assert!(s.many());
        s.close(2);
        assert!(!s.many());
    }

    #[test]
    fn snoozing_takes_it_away_and_brings_it_back_after_the_time_chosen() {
        for (choice, ms) in [(Snooze::Minutes10, 600_000u64), (Snooze::Hour1, 3_600_000), (Snooze::Hours6, 6 * 3_600_000)] {
            let mut s = stack();
            s.add(1, 5, 0);
            s.add(2, 5, 0);
            s.open_snooze(1, 100);
            assert_eq!(s.face(1), Face::Snooze);
            assert_eq!(s.tick(1_000_000_000).closed, vec![2]);
            s.tick(1_000_000_000 + SLIDE);
            s.snooze(1, choice, (12, 0, 0), 1_000);
            s.tick(1_000 + SLIDE);
            assert!(!s.has(1), "out of sight");
            assert!(!s.is_empty(), "but not forgotten");
            assert_eq!(s.next_wake(), Some(1_000 + ms));
            assert_eq!(s.tick(1_000 + ms - 1), Due::default());
            let due = s.tick(1_000 + ms);
            assert_eq!(due.back, vec![1]);
            assert!(s.has(1));
            assert_eq!(s.next_wake(), None);
            assert_eq!(s.tick(u64::MAX / 2), Due::default());
        }
    }

    #[test]
    fn a_replacement_that_stays_until_closed_loses_the_old_timer() {
        let mut s = Stack::new(kit(), SLIDE);
        s.add(1, 5, 0);
        assert_eq!(s.next_wake(), Some(5_000));
        s.add(1, 0, 1_000);
        assert_eq!(s.next_wake(), None, "the old timer closed a circle meant to stay");
        assert!(s.tick(60_000).closed.is_empty());
    }

    #[test]
    fn a_morning_snooze_comes_back_at_eight() {
        let mut s = stack();
        s.add(1, 0, 0);
        s.snooze(1, Snooze::Morning, (22, 0, 0), 0);
        s.tick(SLIDE);
        assert_eq!(s.next_wake(), Some(10 * 3_600_000));
        let mut s = stack();
        s.add(1, 0, 0);
        s.snooze(1, Snooze::Morning, (6, 30, 0), 0);
        s.tick(SLIDE);
        assert_eq!(s.next_wake(), Some(90 * 60_000));
    }

    #[test]
    fn closing_takes_a_snoozed_notification_for_good_and_clear_all_leaves_it_alone() {
        let mut s = stack();
        s.add(1, 0, 0);
        s.add(2, 0, 0);
        s.snooze(1, Snooze::Hour1, (12, 0, 0), 0);
        assert_eq!(s.clear_all(0), vec![2]);
        assert_eq!(s.tick(3_600_000).back, vec![1]);
        let mut s = stack();
        s.add(3, 0, 0);
        s.snooze(3, Snooze::Hour1, (12, 0, 0), 0);
        s.close(3);
        assert!(s.is_empty());
        assert_eq!(s.tick(u64::MAX / 2), Due::default());
    }

    #[test]
    fn the_back_button_puts_the_notification_back_with_its_time_started_again() {
        let mut s = stack();
        s.add(1, 5, 0);
        s.open_snooze(1, 0);
        assert_eq!(s.next_wake(), None);
        s.back(1, 7_000);
        assert_eq!(s.face(1), Face::Note);
        assert_eq!(s.next_wake(), Some(12_000));
    }

    #[test]
    fn pointing_grows_it_to_what_it_is_told_and_never_under_its_rest() {
        let (fonts, k) = (Fonts::new(), Sizes::sheet());
        let small = circles::rest(&fonts, k, SCREEN, 4, "Copied", "3 files.");
        if crate::toolkit::theme::sheet().text.0 == TEXT {
            assert_eq!(circles::grown(&fonts, k, small, 4, "Copied", "3 files.", SCREEN), small, "the same words: no growth on pointing");
        }
        let mut s = Stack::new(k, SLIDE);
        s.add(1, 0, 0);
        let card = Shape { w: 600.0, h: 300.0, words: TEXT };
        s.point(1, true, card, 0);
        assert_eq!(s.across(1, SLIDE), card);
        s.point(1, true, c(10.0), 0);
        assert_eq!(s.across(1, 10 * SLIDE).w, k.across, "never narrower than its rest");
        assert_eq!(s.across(1, 10 * SLIDE).h, 10.0, "and only as tall as it is told, so no empty band under the words");
    }

    #[test]
    fn a_notification_that_goes_fades_while_the_ones_beyond_slide_in() {
        for corner in [Corner::BottomRight, Corner::TopLeft] {
            let mut s = stack();
            for id in 1..=3 {
                s.add(id, 0, 0);
            }
            let calm = s.places(corner, SCREEN, 0);
            s.leave(2, 1_000);
            assert!(!s.has(2) && s.many(), "it is no longer out for anything that asks, the other two are");
            assert_eq!(s.going(2, 1_000), Some(0.0), "it is still drawn as it starts to go");
            assert_eq!(s.places(corner, SCREEN, 1_000), calm, "nothing has moved at the moment it goes");
            let half = s.places(corner, SCREEN, 1_000 + SLIDE / 2);
            let fade = s.going(2, 1_000 + SLIDE / 2).unwrap();
            assert!(fade > 0.0 && fade < 1.0, "{fade}");
            let between = |a: f32, b: f32, x: f32| a.min(b) < x && x < a.max(b);
            assert!(between(calm[2].2, calm[1].2, half[2].2), "{corner:?}: the one beyond slides in, not jumps: {half:?}");
            assert_eq!((half[1].1, half[1].2), (calm[1].1, calm[1].2), "the one going fades where it stands");
            assert!(s.moving(1_000 + SLIDE / 2));
            let end = s.places(corner, SCREEN, 1_000 + SLIDE);
            assert_eq!(end[2].2, calm[1].2, "{corner:?}: the one beyond ends where the one gone was");
            assert_eq!(s.next_wake(), Some(1_000 + SLIDE));
            s.tick(1_000 + SLIDE);
            assert_eq!(ids(&s), vec![1, 3], "and once over it is gone");
        }
    }

    #[test]
    fn with_no_slide_a_notification_goes_at_once() {
        let mut s = Stack::new(kit(), 0);
        s.add(1, 0, 0);
        s.leave(1, 0);
        assert!(ids(&s).is_empty());
    }

    #[test]
    fn the_snooze_choices_cross_over_with_the_notification() {
        let mut s = stack();
        s.add(1, 0, 0);
        assert_eq!(s.face_change(1, 0), None);
        s.open_snooze(1, 1_000);
        assert_eq!(s.face_change(1, 1_000), Some((Face::Note, 0.0)), "the notification's face is there as the choices start to come");
        let (was, k) = s.face_change(1, 1_000 + SLIDE / 2).unwrap();
        assert!(was == Face::Note && k > 0.0 && k < 1.0, "{k}");
        assert_eq!(s.face_change(1, 1_000 + SLIDE), None, "and once over only the choices are drawn");
        s.back(1, 2_000);
        assert_eq!(s.face_change(1, 2_000), Some((Face::Snooze, 0.0)), "back is the same the other way");
    }

    #[test]
    fn choosing_a_snooze_fades_the_notification_out_and_keeps_it_asleep() {
        let mut s = stack();
        s.add(1, 0, 0);
        s.open_snooze(1, 0);
        s.snooze(1, Snooze::Hour1, (12, 0, 0), 1_000);
        assert!(!s.has(1) && s.going(1, 1_000).is_some(), "it fades as it goes to sleep");
        assert_eq!(s.sleepers().len(), 1);
    }

    #[test]
    fn a_notification_grows_smoothly_and_the_ones_beyond_it_slide_without_touching() {
        for corner in [Corner::BottomRight, Corner::BottomLeft, Corner::TopLeft, Corner::TopRight] {
            let mut s = stack();
            for id in 1..=4 {
                s.add(id, 0, 0);
            }
            let calm = s.places(corner, SCREEN, 0);
            s.point(2, true, c(280.0), 1_000);
            let end = s.places(corner, SCREEN, 1_000 + SLIDE);
            let mut last = s.places(corner, SCREEN, 1_000);
            assert_eq!(last, calm, "nothing has moved at the moment it is pointed at");
            let mut grew = 0.0f32;
            for step in 1..=20u64 {
                let now = 1_000 + step * SLIDE / 20;
                let all = s.places(corner, SCREEN, now);
                for (i, (_, _, y, d)) in all.iter().enumerate() {
                    if i > 0 {
                        let (_, _, py, pd) = all[i - 1];
                        let apart = if corner.bottom() { py - (y + d.h) } else { y - (py + pd.h) };
                        assert!(apart >= kit().gap - 1.01, "{corner:?} step {step}: {apart} between {i} and the one before");
                    }
                }
                assert!(all[1].3.h >= last[1].3.h);
                grew = all[1].3.h;
                let moved_from = calm[2].2;
                let now_at = all[2].2;
                assert!(if corner.bottom() { now_at <= moved_from } else { now_at >= moved_from });
                last = all;
            }
            assert_eq!(grew, 280.0);
            assert_eq!(last, end);
            assert_eq!((end[0].1, end[0].2), (calm[0].1, calm[0].2));
            let slid = (end[2].2 - calm[2].2).abs();
            assert!((slid - 120.0).abs() < 1.01, "{corner:?}: slid {slid}");
            s.point(2, false, c(280.0), 5_000);
            assert!(!s.moving(5_000 + SLIDE));
            assert_eq!(s.places(corner, SCREEN, 5_000 + SLIDE), calm);
        }
    }

    #[test]
    fn a_size_change_part_way_carries_on_from_where_it_had_got_to() {
        let mut s = stack();
        s.add(1, 0, 0);
        s.point(1, true, c(260.0), 0);
        let half = s.across(1, SLIDE / 2).h;
        assert!(half > 160.0 && half < 260.0);
        s.point(1, false, c(260.0), SLIDE / 2);
        assert_eq!(s.across(1, SLIDE / 2).h, half);
        assert!(s.across(1, SLIDE / 2 + 20).h < half);
    }

    #[test]
    fn only_as_many_as_fit_the_screen_are_placed() {
        let mut s = stack();
        for id in 1..=30 {
            s.add(id, 0, 0);
        }
        let all = s.places(Corner::BottomRight, (1280.0, 720.0), 0);
        assert!(all.len() < 30 && !all.is_empty());
        assert_eq!(all[0].0, 1, "the first to come is in the corner");
    }

    #[test]
    fn one_replaced_by_its_program_starts_its_time_again_and_is_not_doubled() {
        let mut s = stack();
        s.add(1, 5, 0);
        s.add(1, 5, 3_000);
        assert_eq!(ids(&s), vec![1]);
        assert_eq!(s.next_wake(), Some(8_000));
        s.toggle_pin(1, 3_000);
        s.add(1, 5, 4_000);
        assert_eq!(s.next_wake(), None, "a pinned one stays pinned");
    }

    const BR: Corner = Corner::BottomRight;

    fn pinned_pair() -> Stack {
        let mut s = stack();
        s.add(1, 5, 0);
        s.add(2, 5, 0);
        s.toggle_pin(1, 0);
        s.toggle_pin(2, 0);
        s
    }

    fn at_of(s: &Stack, id: u32) -> (f32, f32) {
        s.places(BR, SCREEN, 0).into_iter().find(|p| p.0 == id).map(|p| (p.1, p.2)).unwrap()
    }

    #[test]
    fn a_pinned_notification_picked_up_jumps_to_the_pointer_follows_it_and_stays_where_dropped_moved() {
        let mut s = pinned_pair();
        let home = at_of(&s, 1);
        assert!(s.pick_up(1, (10.0, 10.0), BR, SCREEN, 0));
        assert!(s.holding(1) && s.moved(1));
        let now = at_of(&s, 1);
        assert_eq!(now, (home.0 + 10.0 - 80.0, home.1 + 10.0 - 80.0));
        s.drag(1, at_of(&s, 1), (80.0, 80.0), SCREEN, 0);
        assert_eq!(at_of(&s, 1), now);
        s.drag(1, at_of(&s, 1), (110.0, 100.0), SCREEN, 0);
        assert_eq!(at_of(&s, 1), (now.0 + 30.0, now.1 + 20.0));
        let dropped = at_of(&s, 1);
        s.drop_held(1);
        assert!(!s.holding(1) && s.moved(1));
        assert_eq!(at_of(&s, 1), dropped, "it stays where it was dropped");
        assert_eq!(s.tick(10_000_000), Due::default(), "and it is not timed out");
        assert_eq!(at_of(&s, 2), (SCREEN.0 - 24.0 - 160.0, SCREEN.1 - 24.0 - (SCREEN.1 * crate::ring::circles::EDGE_SHARE).round() - 160.0));
        assert!(s.clear_all(0).is_empty());
        s.close(1);
        assert_eq!(ids(&s), vec![2]);
    }

    #[test]
    fn escape_while_held_puts_a_notification_back_where_it_was_moved() {
        let mut s = pinned_pair();
        let home = at_of(&s, 1);
        s.pick_up(1, (80.0, 80.0), BR, SCREEN, 0);
        s.drag(1, at_of(&s, 1), (150.0, 150.0), SCREEN, 0);
        s.put_back(1);
        assert!(!s.holding(1) && !s.moved(1));
        assert_eq!(at_of(&s, 1), home);
        s.pick_up(1, (80.0, 80.0), BR, SCREEN, 0);
        s.drag(1, at_of(&s, 1), (60.0, 80.0), SCREEN, 0);
        s.drop_held(1);
        let dropped = at_of(&s, 1);
        s.pick_up(1, (80.0, 80.0), BR, SCREEN, 0);
        s.drag(1, at_of(&s, 1), (20.0, 20.0), SCREEN, 0);
        s.put_back(1);
        assert_eq!(at_of(&s, 1), dropped);
    }

    #[test]
    fn a_notification_that_is_not_pinned_never_moves() {
        let mut s = stack();
        s.add(1, 5, 0);
        let home = at_of(&s, 1);
        assert!(!s.pick_up(1, (80.0, 80.0), BR, SCREEN, 0));
        assert!(!s.nudge(1, (24.0, 0.0), BR, SCREEN, 0));
        s.drag(1, at_of(&s, 1), (150.0, 150.0), SCREEN, 0);
        assert!(!s.holding(1) && !s.moved(1));
        assert_eq!(at_of(&s, 1), home);
        s.toggle_pin(1, 0);
        s.pick_up(1, (80.0, 80.0), BR, SCREEN, 0);
        s.toggle_pin(1, 0);
        assert!(!s.holding(1) && !s.moved(1));
        assert_eq!(at_of(&s, 1), home);
    }

    #[test]
    fn a_moved_notification_is_kept_fully_inside_the_screen() {
        let mut s = pinned_pair();
        s.pick_up(1, (80.0, 80.0), BR, SCREEN, 0);
        for local in [(-5000.0, -5000.0), (5000.0, 5000.0), (-5000.0, 5000.0), (5000.0, -5000.0)] {
            s.drag(1, at_of(&s, 1), local, SCREEN, 0);
            let (x, y) = at_of(&s, 1);
            assert!(x >= 0.0 && y >= 0.0 && x + 160.0 <= SCREEN.0 && y + 160.0 <= SCREEN.1, "{x} {y}");
        }
        let small = (300.0, 200.0);
        let (x, y) = s.places(BR, small, 0).into_iter().find(|p| p.0 == 1).map(|p| (p.1, p.2)).unwrap();
        assert!(x >= 0.0 && x + 160.0 <= small.0 && y >= 0.0 && y + 160.0 <= small.1, "{x} {y}");
        assert!(s.nudge(1, (5000.0, 5000.0), BR, SCREEN, 0));
        assert_eq!(at_of(&s, 1), (SCREEN.0 - 160.0, SCREEN.1 - 160.0));
    }

    #[test]
    fn a_pinned_notification_moves_by_the_keyboard_a_step_at_a_time() {
        let mut s = pinned_pair();
        let home = at_of(&s, 1);
        assert!(s.nudge(1, (-24.0, 0.0), BR, SCREEN, 0));
        assert_eq!(at_of(&s, 1), (home.0 - 24.0, home.1));
        assert!(s.nudge(1, (0.0, -24.0), BR, SCREEN, 0));
        assert_eq!(at_of(&s, 1), (home.0 - 24.0, home.1 - 24.0));
        assert!(s.moved(1) && !s.holding(1));
    }

    #[test]
    fn a_lagging_compositor_does_not_make_a_held_notification_run_away_from_the_pointer() {
        for lag in 0..4usize {
            let mut s = pinned_pair();
            s.pick_up(1, (80.0, 80.0), BR, SCREEN, 0);
            let start = at_of(&s, 1);
            let mut pointer = (start.0 + 80.0, start.1 + 80.0);
            let mut asked = vec![start; lag + 1];
            for step in 0..40 {
                pointer = (pointer.0 + 9.0, pointer.1 + 6.0);
                let actual = asked[asked.len() - 1 - lag];
                s.drag(1, actual, (pointer.0 - actual.0, pointer.1 - actual.1), SCREEN, 0);
                asked.push(at_of(&s, 1));
                let want = (pointer.0 - 80.0, pointer.1 - 80.0);
                let got = at_of(&s, 1);
                let want = (want.0.clamp(0.0, SCREEN.0 - 160.0), want.1.clamp(0.0, SCREEN.1 - 160.0));
                assert_eq!(got, want, "lag {lag}, step {step}: the circle is not under the pointer");
            }
        }
    }
    fn notes_of_every_length() -> [(u32, Shape); 3] {
        use circles::rest;
        let (fonts, k) = (Fonts::new(), kit());
        let endless = (1..=40).map(|i| format!("Line {i} of a long message.")).collect::<Vec<_>>().join(" ");
        [
            (1, rest(&fonts, k, SCREEN, 4, "Copied", "3 files.")),
            (2, rest(&fonts, k, SCREEN, 4, "Mail from Jane", "Lunch is at one on Thursday.")),
            (3, rest(&fonts, k, SCREEN, 4, "Mail from John Smith", &endless)),
        ]
    }

    #[test]
    fn at_rest_a_short_message_is_a_small_notification_and_a_long_one_the_full_size() {
        let [(_, short), (_, medium), (_, long)] = notes_of_every_length();
        let (short, medium) = (short.h, medium.h);
        assert!(short >= kit().least && short <= medium, "a short one is small: {short}");
        assert!(short < long.h && medium < long.h, "{short} {medium} {long:?}");
        let (rw, rh) = circles::room(kit(), SCREEN);
        assert!(long.h > kit().across && long.w <= rw && long.h <= rh, "a long one is big enough for the whole of it, no more than the screen's room: {long:?}");
    }

    #[test]
    fn a_stack_of_mixed_sizes_sits_flush_each_its_own_size_and_a_small_one_grows_on_pointing() {
        let mut s = stack();
        let all = notes_of_every_length();
        for (id, rest) in all {
            s.add_sized(id, 0, rest, 0);
            assert_eq!(s.rest(id), rest);
            assert_eq!(s.across(id, 0), rest, "worked out once: it is that size from the start");
        }
        let k = kit();
        let at = |s: &Stack, now| s.places(Corner::BottomRight, SCREEN, now);
        let put = at(&s, 0);
        for ((id, rest), (pid, x, _y, d)) in all.iter().zip(&put) {
            assert_eq!((id, &rest.whole()), (pid, d));
            assert_eq!(*x, SCREEN.0 - k.margin - d.w, "flush with the side");
        }
        assert_eq!(put[0].2 + put[0].3.h, SCREEN.1 - k.margin - (SCREEN.1 * crate::ring::circles::EDGE_SHARE).round(), "the first is a fifth of the way up");
        for w in put.windows(2) {
            assert_eq!(w[1].2 + w[1].3.h + k.gap, w[0].2, "a gap apart, no more");
        }
        assert_eq!(at(&s, 10_000_000), put);
        let grown = Shape { w: all[0].1.w + 20.0, h: all[0].1.h + 20.0, words: TEXT };
        s.point(1, true, grown, 1_000);
        assert_eq!(s.across(1, 1_000 + SLIDE), grown);
        let grown_put = at(&s, 1_000 + SLIDE);
        assert_eq!(grown_put[1].2 + grown_put[1].3.h + k.gap, grown_put[0].2, "the next one slid along");
        assert!(grown_put[1].2 < put[1].2);
        s.point(2, true, c(10.0), 2_000);
        assert_eq!(s.across(2, 2_000 + SLIDE).w, all[1].1.w);
        s.point(1, false, all[0].1, 5_000);
        assert_eq!(s.across(1, 5_000 + SLIDE), all[0].1);
        assert_eq!(at(&s, 5_000 + SLIDE + 1_000)[0].3, all[0].1.whole());
    }

    #[test]
    fn a_small_pinned_notification_keeps_its_size_when_picked_up_and_after_a_snooze() {
        let mut s = stack();
        let [(_, small), ..] = notes_of_every_length();
        s.add_sized(1, 0, small, 0);
        s.toggle_pin(1, 0);
        assert!(s.pick_up(1, (small.w / 2.0, small.h / 2.0), Corner::BottomRight, SCREEN, 0));
        s.drag(1, (500.0, 500.0), (small.w / 2.0, small.h / 2.0), SCREEN, 0);
        let p = s.places(Corner::BottomRight, SCREEN, 0);
        assert_eq!((p[0].1, p[0].2, p[0].3), (500.0, 500.0, small.whole()), "it follows the pointer, still its own size");
        s.drop_held(1);
        s.toggle_pin(1, 0);
        s.snooze(1, Snooze::Hour1, (12, 0, 0), 0);
        assert_eq!(s.tick(3_600_000).back, vec![1]);
        assert_eq!(s.across(1, 3_600_000), small, "back at the size it had");
    }

    #[test]
    fn the_rest_size_is_held_to_the_least_and_a_long_message_may_pass_the_sheets_size() {
        let mut s = stack();
        s.add_sized(1, 0, c(250.0), 0);
        s.restyle(Sizes { across: 144.0, ..kit() }, SLIDE, 0);
        assert_eq!(s.rest(1), c(250.0));
        s.set_rest(1, c(10.0), 0);
        assert_eq!(s.rest(1), c(96.0), "never under the least");
    }

    #[test]
    fn a_pinned_notification_keeps_its_place_and_a_snoozed_one_its_time_across_a_restart() {
        let mut s = stack();
        s.restore(1, c(120.0), Some((300.0, 200.0)), None, 1_000);
        s.restore(2, c(120.0), None, Some(5_000), 1_000);
        assert_eq!(s.pinned_places(), vec![(1, Some((300.0, 200.0)))]);
        assert_eq!(s.sleepers(), vec![(2, 5_000)]);
        let at = s.places(Corner::BottomRight, SCREEN, 1_000);
        assert_eq!((at[0].1, at[0].2), (300.0, 200.0));
        assert!(s.tick(4_000).back.is_empty());
        assert_eq!(s.tick(5_000).back, vec![2]);
        assert!(s.has(1) && s.has(2) && s.sleepers().is_empty());
    }
}
