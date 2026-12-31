//! The one place a test reads the clock.

#![allow(dead_code)]

use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const TURNS: u32 = 20_000;

pub fn origin() -> Instant {
    static AT: OnceLock<Instant> = OnceLock::new();
    *AT.get_or_init(Instant::now)
}

pub fn before(by: Duration) -> Instant {
    origin().checked_sub(by).unwrap_or_else(|| panic!("the clock cannot go back {by:?} from the start of the test"))
}

pub fn wall() -> SystemTime {
    static AT: OnceLock<SystemTime> = OnceLock::new();
    *AT.get_or_init(SystemTime::now)
}

pub fn unix() -> i64 {
    wall().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

pub fn until(turns: u32, mut done: impl FnMut() -> bool) -> bool {
    for _ in 0..turns {
        if done() {
            return true;
        }
        std::thread::park_timeout(Duration::from_millis(1));
    }
    done()
}

pub fn heard<T>(from: &std::sync::mpsc::Receiver<T>, turns: u32) -> Result<T, std::sync::mpsc::RecvTimeoutError> {
    use std::sync::mpsc::{RecvTimeoutError, TryRecvError};
    let mut got = None;
    let mut gone = false;
    until(turns, || match from.try_recv() {
        Ok(v) => {
            got = Some(v);
            true
        }
        Err(TryRecvError::Empty) => false,
        Err(TryRecvError::Disconnected) => {
            gone = true;
            true
        }
    });
    match (got, gone) {
        (Some(v), _) => Ok(v),
        (None, true) => Err(RecvTimeoutError::Disconnected),
        (None, false) => Err(RecvTimeoutError::Timeout),
    }
}

#[derive(Clone, Default)]
pub struct Gate(std::sync::Arc<(std::sync::Mutex<(bool, usize)>, std::sync::Condvar)>);

impl Gate {
    pub fn new() -> Gate {
        Gate::default()
    }

    pub fn open(&self) {
        self.0 .0.lock().unwrap().0 = true;
        self.0 .1.notify_all();
    }

    pub fn wait(&self) {
        let mut state = self.0 .0.lock().unwrap();
        state.1 += 1;
        while !state.0 {
            state = self.0 .1.wait(state).unwrap();
        }
    }

    pub fn arrived(&self) -> usize {
        self.0 .0.lock().unwrap().1
    }
}

pub fn let_pass(turns: u32) {
    until(turns, || false);
}

pub fn ignores_term(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/status"))
        .ok()
        .and_then(|s| s.lines().find_map(|l| l.strip_prefix("SigIgn:").map(|v| u64::from_str_radix(v.trim(), 16).unwrap_or(0))))
        .is_some_and(|mask| mask & (1 << 14) != 0)
}

pub fn prompt<T: Send + 'static>(turns: u32, f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (tx, rx) = std::sync::mpsc::channel();
    let running = std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    match heard(&rx, turns) {
        Ok(v) => Some(v),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            if let Err(why) = running.join() {
                std::panic::resume_unwind(why);
            }
            None
        }
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => None,
    }
}

pub fn timed<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let began = Instant::now();
    let out = f();
    (out, began.elapsed())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_can_be_taken_further_back_than_the_computer_has_been_up() {
        let (decade, day) = (before(Duration::from_secs(10 * 365 * 24 * 3600)), before(Duration::from_secs(24 * 3600)));
        assert!(decade < day && day < origin());
        assert_eq!(origin().duration_since(day), Duration::from_secs(24 * 3600));
    }

    #[test]
    fn a_wait_is_counted_in_turns() {
        let mut asked = 0;
        assert!(until(5, || { asked += 1; asked == 3 }));
        assert_eq!(asked, 3);
        asked = 0;
        assert!(!until(5, || { asked += 1; false }));
        assert_eq!(asked, 6);
    }

    #[test]
    fn a_message_is_waited_for_in_turns() {
        let (tx, rx) = std::sync::mpsc::channel();
        assert_eq!(heard(&rx, 3), Err(std::sync::mpsc::RecvTimeoutError::Timeout));
        tx.send(7).unwrap();
        assert_eq!(heard(&rx, 3), Ok(7));
        drop(tx);
        assert_eq!(heard(&rx, 3), Err(std::sync::mpsc::RecvTimeoutError::Disconnected));
    }
}
