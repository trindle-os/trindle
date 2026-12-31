//! A finger on the reader unlocks beside the password, never in its place.

use std::cell::RefCell;
use std::ffi::{c_int, c_void};
use std::time::{Duration, Instant};

use crate::toolkit::t;

pub(super) const READY: u8 = 1;
pub(super) const MISSED: u8 = 2;
pub(super) const NOT_READ: u8 = 3;
pub(super) const MATCHED: u8 = 4;
pub(super) const ENDED: u8 = 5;

pub(super) const MOST_MISSES: u32 = 9;
pub(super) const ROUND_LIMIT: Duration = Duration::from_secs(40);
const MOST_ABANDONED: u32 = 3;
pub(super) const QUICK: Duration = Duration::from_secs(5);
pub(super) const MOST_QUICK: u32 = 3;

thread_local! {
    pub(super) static FINGERED: RefCell<Option<(c_int, c_int)>> = const { RefCell::new(None) };
}

#[derive(Default, Debug, PartialEq)]
pub(super) struct Finger {
    pub(super) since: Option<Instant>,
    pub(super) ready: bool,
    pub(super) shown: bool,
    ever: bool,
    pub(super) misses: u32,
    misses_before: u32,
    quick: u32,
    pub(super) none: bool,
    abandoned: u32,
}

#[derive(Debug, PartialEq)]
pub(super) enum Heard {
    Unlock,
    Say(String),
    Redraw,
    Again,
}

impl Finger {
    pub(super) fn may_start(&self, now: Instant) -> bool {
        let over = self.since.is_none_or(|at| now.saturating_duration_since(at) >= ROUND_LIMIT);
        over && !self.none && self.misses < MOST_MISSES && self.abandoned < MOST_ABANDONED
    }

    pub(super) fn offered(&self, now: Instant) -> bool {
        self.shown && self.since.is_some_and(|at| now.saturating_duration_since(at) < ROUND_LIMIT)
    }

    fn began(&mut self, now: Instant) {
        self.abandoned += u32::from(self.since.is_some());
        self.ready = false;
        self.misses_before = self.misses;
        self.since = Some(now);
    }

    pub(super) fn heard(&mut self, byte: u8, now: Instant) -> Heard {
        match byte {
            MATCHED => Heard::Unlock,
            READY => {
                self.ready = true;
                self.ever = true;
                self.shown = true;
                Heard::Redraw
            }
            MISSED => {
                self.misses += 1;
                Heard::Say(t!("session-lock-finger-no-match").into())
            }
            NOT_READ => Heard::Say(t!("session-lock-finger-not-read").into()),
            ENDED if self.abandoned > 0 => {
                self.abandoned -= 1;
                Heard::Redraw
            }
            _ => {
                self.none |= !self.ever;
                let quick = self.since.is_some_and(|at| now.saturating_duration_since(at) < QUICK) && self.misses == self.misses_before;
                self.quick = if quick { self.quick + 1 } else { 0 };
                self.since = None;
                self.ready = false;
                if self.misses >= MOST_MISSES {
                    self.shown = false;
                    Heard::Say(t!("session-lock-finger-too-many").into())
                } else if !self.none && self.quick < MOST_QUICK {
                    Heard::Again
                } else {
                    self.shown = false;
                    Heard::Redraw
                }
            }
        }
    }
}

pub(super) fn start(finger: &mut Finger, user: &str) {
    let Some(fd) = FINGERED.with(|f| f.borrow().map(|(_, w)| w)) else { return };
    let now = Instant::now();
    if !finger.may_start(now) || !std::path::Path::new(STACK_FILE).exists() {
        return;
    }
    let user = user.to_string();
    let started = std::thread::Builder::new().spawn(move || {
        let byte = [if super::pam::finger_ok(&user, fd) { MATCHED } else { ENDED }];
        // SAFETY: one byte from a local array to the writing end of the
        // finger pipe, which the lock screen keeps open while it runs.
        unsafe { libc::write(fd, byte.as_ptr() as *const c_void, 1) };
    });
    if started.is_ok() {
        finger.began(now);
    }
}

pub(super) const STACK_FILE: &str = "/etc/pam.d/trindle-lock-finger";

pub(super) fn read(fd: c_int) -> Option<u8> {
    let mut byte = [0u8];
    // SAFETY: one byte into a local array, from the reading end of the
    // finger pipe, open for the life of the lock screen.
    let got = unsafe { libc::read(fd, byte.as_mut_ptr() as *mut c_void, 1) };
    (got == 1).then_some(byte[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn running() -> Finger {
        Finger { since: Some(crate::common::test_clock::origin()), ..Finger::default() }
    }

    #[test]
    fn only_a_match_unlocks() {
        for byte in [0, READY, MISSED, NOT_READ, ENDED, 6, 255] {
            assert_ne!(running().heard(byte, crate::common::test_clock::origin()), Heard::Unlock, "{byte}");
        }
        assert_eq!(running().heard(MATCHED, crate::common::test_clock::origin()), Heard::Unlock);
    }

    #[test]
    fn a_round_that_never_waited_is_not_tried_again() {
        let mut f = running();
        assert_eq!(f.heard(ENDED, crate::common::test_clock::origin()), Heard::Redraw);
        assert!(f.none && !f.may_start(crate::common::test_clock::origin()));
    }

    #[test]
    fn a_round_that_runs_out_starts_again_at_once_and_the_line_stays() {
        let mut f = running();
        let t0 = f.since.unwrap();
        f.heard(READY, t0);
        assert!(f.offered(t0) && !f.may_start(t0), "one round at a time");
        let out = t0 + Duration::from_secs(30);
        for round in 1..=20u32 {
            let at = out + Duration::from_secs(30) * (round - 1);
            assert_eq!(f.heard(ENDED, at), Heard::Again, "round {round} ran out and the reader stopped listening");
            assert!(!f.ready && f.shown && f.may_start(at));
            f.began(at);
            assert!(f.offered(at + Duration::from_secs(1)), "the line went between rounds");
            f.heard(READY, at + Duration::from_secs(1));
        }
    }

    #[test]
    fn rounds_ended_by_refusals_start_again_until_the_most() {
        let mut f = running();
        let mut at = f.since.unwrap();
        f.heard(READY, at);
        for round in 0..MOST_MISSES / 3 {
            for _ in 0..3 {
                f.heard(MISSED, at);
            }
            at += Duration::from_secs(1);
            let heard = f.heard(ENDED, at);
            if round + 1 < MOST_MISSES / 3 {
                assert_eq!(heard, Heard::Again, "round {round}");
                f.began(at);
                f.heard(READY, at);
            } else {
                assert_eq!(heard, Heard::Say(t!("session-lock-finger-too-many").into()));
                assert!(!f.shown && !f.may_start(at));
            }
        }
    }

    #[test]
    fn rounds_that_end_by_themselves_stop_after_a_few_in_a_row() {
        let mut f = running();
        let mut at = f.since.unwrap();
        f.heard(READY, at);
        for n in 1..=MOST_QUICK {
            at += Duration::from_secs(1);
            let heard = f.heard(ENDED, at);
            if n < MOST_QUICK {
                assert_eq!(heard, Heard::Again, "{n}");
                f.began(at);
            } else {
                assert_eq!(heard, Heard::Redraw);
                assert!(!f.shown && !f.offered(at));
                assert!(f.may_start(at), "a key or click still starts one");
            }
        }
    }

    #[test]
    fn a_round_that_runs_its_time_clears_the_row() {
        let mut f = running();
        let mut at = f.since.unwrap();
        f.heard(READY, at);
        for _ in 1..MOST_QUICK {
            at += Duration::from_secs(1);
            assert_eq!(f.heard(ENDED, at), Heard::Again);
            f.began(at);
        }
        at += Duration::from_secs(30);
        assert_eq!(f.heard(ENDED, at), Heard::Again);
        f.began(at);
        at += Duration::from_secs(1);
        assert_eq!(f.heard(ENDED, at), Heard::Again, "a full round should clear the count");
    }

    #[test]
    fn refused_fingers_say_why_and_too_many_leave_the_password() {
        let mut f = running();
        f.heard(READY, crate::common::test_clock::origin());
        assert_eq!(f.heard(NOT_READ, crate::common::test_clock::origin()), Heard::Say(t!("session-lock-finger-not-read").into()));
        for _ in 0..MOST_MISSES {
            assert_eq!(f.heard(MISSED, crate::common::test_clock::origin()), Heard::Say(t!("session-lock-finger-no-match").into()));
        }
        assert_eq!(f.heard(ENDED, crate::common::test_clock::origin()), Heard::Say(t!("session-lock-finger-too-many").into()));
        assert!(!f.may_start(crate::common::test_clock::origin()), "only the password from here");
    }

    #[test]
    fn a_round_that_hangs_is_given_up_on_and_its_late_ending_is_ignored() {
        let mut f = running();
        f.heard(READY, crate::common::test_clock::origin());
        let start = f.since.unwrap();
        assert!(!f.may_start(start + ROUND_LIMIT - Duration::from_secs(1)));
        assert!(f.may_start(start + ROUND_LIMIT), "a hung round shut the finger out for the rest of the lock");
        f.abandoned += 1;
        f.since = Some(start + ROUND_LIMIT);
        f.ready = false;
        assert_eq!(f.heard(ENDED, crate::common::test_clock::origin()), Heard::Redraw);
        assert_eq!(f.since, Some(start + ROUND_LIMIT), "the hung round's ending ended the new one");
        assert!(!f.none, "the hung round's ending was counted as a round that never waited");
        f.heard(ENDED, crate::common::test_clock::origin());
        assert_eq!(f.since, None, "the new round's own ending is heard");
    }

    #[test]
    fn rounds_left_hanging_are_not_piled_up() {
        let mut f = running();
        f.abandoned = MOST_ABANDONED;
        assert!(!f.may_start(f.since.unwrap() + ROUND_LIMIT));
    }

    #[test]
    fn the_reader_is_offered_only_while_its_round_can_answer() {
        let mut f = running();
        f.heard(READY, crate::common::test_clock::origin());
        let start = f.since.unwrap();
        assert!(f.offered(start + ROUND_LIMIT - Duration::from_secs(1)));
        assert!(!f.offered(start + ROUND_LIMIT));
    }

    #[test]
    fn the_finger_line_comes_after_every_other_message() {
        use super::super::picture::shown_message;
        assert_eq!(shown_message("", None, false, true), t!("session-lock-finger-ready"));
        assert_eq!(shown_message("Incorrect password.", None, false, true), "Incorrect password.");
        assert_eq!(shown_message("", None, true, true), "", "a check says its own words");
        assert_eq!(shown_message("", None, false, false), "");
    }
}
