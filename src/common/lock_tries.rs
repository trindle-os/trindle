//! The lock's wrong tries and when it locked.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use crate::pin;

const FREE: u32 = 3;
const FIRST_WAIT: Duration = Duration::from_secs(5);
const LONGEST_WAIT: Duration = Duration::from_secs(60);
pub const NAME: &str = "TRINDLE_LOCK_COUNT";
const LONGEST_LINE: usize = 64;
const ANSWER_WAIT: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tries {
    locked_at: u64,
    pins: u32,
    wrongs: u32,
    last_wrong: u64,
}

pub fn boot_now() -> Option<u64> {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: fills the local timespec; CLOCK_BOOTTIME exists on every Linux Trindle runs on.
    if unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) } != 0 {
        return None;
    }
    let secs = u64::try_from(t.tv_sec).ok()?;
    Some(secs.saturating_mul(1000).saturating_add(u64::try_from(t.tv_nsec).ok()? / 1_000_000))
}

fn wait_after(wrongs: u32) -> Duration {
    if wrongs <= FREE {
        return Duration::ZERO;
    }
    FIRST_WAIT.checked_mul(1u32.checked_shl(wrongs - FREE - 1).unwrap_or(u32::MAX)).map_or(LONGEST_WAIT, |w| w.min(LONGEST_WAIT))
}

impl Tries {
    pub fn fresh(now: u64) -> Self {
        Tries { locked_at: now, pins: 0, wrongs: 0, last_wrong: 0 }
    }

    pub fn spent(now: u64) -> Self {
        Tries { locked_at: 0, pins: pin::TRIES, wrongs: u32::MAX, last_wrong: now }
    }

    fn parse(text: &str) -> Option<Self> {
        let n: Vec<u64> = text.split_whitespace().map(str::parse).collect::<Result<_, _>>().ok()?;
        let [locked_at, pins, wrongs, last_wrong] = n[..] else { return None };
        Some(Tries { locked_at, pins: u32::try_from(pins).ok()?, wrongs: u32::try_from(wrongs).ok()?, last_wrong })
    }

    fn line(&self) -> String {
        format!("{} {} {} {}\n", self.locked_at, self.pins, self.wrongs, self.last_wrong)
    }

    pub fn locked_at(&self) -> u64 {
        self.locked_at
    }

    pub fn pins(&self) -> u32 {
        self.pins
    }

    pub fn pin_allowed(&self, now: Option<u64>, minutes: u32) -> bool {
        let Some(now) = now else { return false };
        self.pins < pin::TRIES && now >= self.locked_at && now - self.locked_at < u64::from(minutes) * 60_000
    }

    pub fn wait_left(&self, now: Option<u64>) -> Option<Duration> {
        let wait = wait_after(self.wrongs);
        let now = now?;
        if wait.is_zero() {
            return None;
        }
        let since = now.checked_sub(self.last_wrong).map_or(Duration::ZERO, Duration::from_millis);
        Some(wait.saturating_sub(since)).filter(|w| !w.is_zero())
    }

    pub fn wrong(&mut self, now: Option<u64>, pin: bool) -> u32 {
        self.wrongs = self.wrongs.saturating_add(1);
        self.last_wrong = now.unwrap_or(0);
        if pin {
            self.pins = self.pins.saturating_add(1);
        }
        self.pins_left()
    }

    pub fn pins_left(&self) -> u32 {
        pin::TRIES.saturating_sub(self.pins)
    }
}

#[derive(Debug)]
pub struct Keeper {
    tries: Tries,
    kept: bool,
    by_pin: bool,
}

impl Default for Keeper {
    fn default() -> Self {
        Keeper { tries: Tries::fresh(0), kept: false, by_pin: false }
    }
}

impl Keeper {
    pub fn begin(&mut self, now: u64) {
        self.tries = if self.kept { Tries { locked_at: now, ..self.tries.clone() } } else { Tries::fresh(now) };
        self.kept = false;
        self.by_pin = false;
    }

    pub fn tries(&self) -> &Tries {
        &self.tries
    }

    pub fn wrong(&mut self, now: Option<u64>, pin: bool) -> u32 {
        self.tries.wrong(now, pin)
    }

    pub fn by_pin(&mut self) {
        self.by_pin = true;
    }

    pub fn new_lock_screen(&mut self) {
        self.by_pin = false;
    }

    pub fn ended(&mut self) {
        self.kept = self.by_pin;
        self.by_pin = false;
        if !self.kept {
            self.tries = Tries::fresh(0);
        }
    }

    pub fn hear(&mut self, inbox: &mut Vec<u8>, now: Option<u64>) -> Option<Vec<u8>> {
        let mut out = Vec::new();
        while let Some(end) = inbox.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = inbox.drain(..=end).collect();
            match &line[..end] {
                b"count" => {}
                b"wrong pin" => { self.wrong(now, true); }
                b"wrong password" => { self.wrong(now, false); }
                b"by-pin" => self.by_pin(),
                _ => return None,
            }
            out.extend_from_slice(self.tries.line().as_bytes());
        }
        (inbox.len() <= LONGEST_LINE).then_some(out)
    }
}

#[derive(Debug, Default)]
pub struct Asker {
    to: Option<UnixStream>,
}

impl Asker {
    pub fn handed() -> Self {
        let fd = std::env::var(NAME).ok().and_then(|n| n.parse::<i32>().ok()).filter(|fd| *fd > 2);
        let to = fd.filter(|fd| {
            // SAFETY: fstat only writes into the stat it is handed, and fcntl only
            // sets a flag; a number that is no open file fails them both.
            unsafe {
                let mut st: libc::stat = std::mem::zeroed();
                libc::fstat(*fd, &mut st) == 0 && (st.st_mode & libc::S_IFMT) == libc::S_IFSOCK
                    && libc::fcntl(*fd, libc::F_SETFD, libc::FD_CLOEXEC) == 0
            }
        }).map(|fd| {
            use std::os::fd::FromRawFd;
            // SAFETY: the number is an open socket handed to this program alone, and nothing else here holds it.
            unsafe { UnixStream::from_raw_fd(fd) }
        });
        Asker::on(to)
    }

    pub fn on(to: Option<UnixStream>) -> Self {
        let to = to.filter(|s| s.set_read_timeout(Some(ANSWER_WAIT)).is_ok() && s.set_write_timeout(Some(ANSWER_WAIT)).is_ok());
        Asker { to }
    }

    fn ask(&mut self, words: &str, now: u64) -> Tries {
        let answer = self.to.as_mut().and_then(|s| {
            s.write_all(format!("{words}\n").as_bytes()).ok()?;
            let mut line = Vec::new();
            let mut byte = [0u8; 1];
            while line.len() <= LONGEST_LINE {
                s.read_exact(&mut byte).ok()?;
                if byte[0] == b'\n' {
                    return Tries::parse(std::str::from_utf8(&line).ok()?);
                }
                line.push(byte[0]);
            }
            None
        });
        if answer.is_none() {
            self.to = None;
        }
        answer.unwrap_or(Tries::spent(now))
    }

    pub fn count(&mut self, now: u64) -> Tries {
        self.ask("count", now)
    }

    pub fn wrong(&mut self, pin: bool, now: u64) -> Tries {
        self.ask(if pin { "wrong pin" } else { "wrong password" }, now)
    }

    pub fn by_pin(&mut self, now: u64) {
        self.ask("by-pin", now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: u64 = 60_000;

    fn asker_and_keeper(now: u64) -> (Asker, std::thread::JoinHandle<Keeper>) {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let keeper = std::thread::spawn(move || {
            let mut keeper = Keeper::default();
            keeper.begin(now);
            let mut theirs = theirs;
            let (mut inbox, mut buf) = (Vec::new(), [0u8; 16]);
            loop {
                let n = theirs.read(&mut buf).unwrap_or(0);
                if n == 0 {
                    return keeper;
                }
                inbox.extend_from_slice(&buf[..n]);
                match keeper.hear(&mut inbox, Some(now)) {
                    Some(out) => theirs.write_all(&out).unwrap(),
                    None => return keeper,
                }
            }
        });
        (Asker::on(Some(ours)), keeper)
    }

    #[test]
    fn a_lock_screen_started_again_carries_on_with_the_same_count() {
        let mut keeper = Keeper::default();
        keeper.begin(1000);
        for _ in 0..4 {
            keeper.wrong(Some(2000), true);
        }
        let (mut inbox, mut again) = (b"count\n".to_vec(), keeper.tries().clone());
        let said = keeper.hear(&mut inbox, Some(9 * MIN)).unwrap();
        assert_eq!(Tries::parse(std::str::from_utf8(&said).unwrap()).unwrap(), again, "the second lock screen has the first one's count");
        assert_eq!(again.wrong(Some(3000), true), 0);
        assert!(!again.pin_allowed(Some(4000), 15), "five wrong PINs in all: the password only");
        keeper.ended();
        keeper.begin(5 * MIN);
        assert_eq!(keeper.tries(), &Tries::fresh(5 * MIN), "unlocked, the next lock starts afresh");
    }

    #[test]
    fn a_pin_unlock_keeps_the_count_for_the_next_lock() {
        let mut keeper = Keeper::default();
        keeper.begin(1000);
        keeper.wrong(Some(2000), true);
        keeper.wrong(Some(3000), true);
        keeper.by_pin();
        keeper.ended();
        keeper.begin(60 * MIN);
        let next = keeper.tries().clone();
        assert_eq!((next.locked_at, next.pins, next.wrongs), (60 * MIN, 2, 2));
        assert!(next.pin_allowed(Some(61 * MIN), 15), "the next lock's PIN minutes start when it locks");
        keeper.by_pin();
        keeper.new_lock_screen();
        keeper.ended();
        keeper.begin(70 * MIN);
        assert_eq!(keeper.tries(), &Tries::fresh(70 * MIN), "a lock screen started after the PIN was said unlocks afresh");
    }

    #[test]
    fn nothing_said_to_the_keeper_lowers_the_count() {
        let mut keeper = Keeper::default();
        keeper.begin(1000);
        for _ in 0..5 {
            keeper.wrong(Some(2000), true);
        }
        let before = keeper.tries().clone();
        for said in ["count\n", "by-pin\n", "0 0 0 0\n", "clear\n", "wrong\n", "\n"] {
            let mut inbox = said.as_bytes().to_vec();
            let _ = keeper.hear(&mut inbox, Some(3000));
            let now = keeper.tries();
            assert!(now.pins >= before.pins && now.wrongs >= before.wrongs && now.locked_at == before.locked_at, "{said:?}");
        }
        assert!(!keeper.tries().pin_allowed(Some(3000), 15));
    }

    #[test]
    fn what_is_not_ours_closes_the_socket() {
        let mut keeper = Keeper::default();
        for said in ["0 0 0 0\n", "count please\n", "wrong pin \n"] {
            assert_eq!(keeper.hear(&mut said.as_bytes().to_vec(), Some(1)), None, "{said:?}");
        }
        assert_eq!(keeper.hear(&mut vec![b'c'; LONGEST_LINE + 1], Some(1)), None, "a line too long");
        let mut two = b"count\nwrong pin\ncou".to_vec();
        let out = keeper.hear(&mut two, Some(1)).unwrap();
        assert_eq!(out.iter().filter(|b| **b == b'\n').count(), 2, "every whole line is answered");
        assert_eq!(two, b"cou", "a part line waits for the rest");
    }

    #[test]
    fn the_lock_screen_counts_through_the_compositor() {
        let (mut asker, keeper) = asker_and_keeper(1000);
        assert_eq!(asker.count(5000), Tries::fresh(1000));
        assert_eq!(asker.wrong(true, 5000).pins_left(), pin::TRIES - 1);
        assert_eq!(asker.wrong(false, 5000).wrongs, 2);
        asker.by_pin(5000);
        drop(asker);
        let mut keeper = keeper.join().unwrap();
        assert_eq!((keeper.tries().pins, keeper.tries().wrongs), (1, 2));
        keeper.ended();
        keeper.begin(9000);
        assert_eq!(keeper.tries().wrongs, 2, "said by the PIN, so kept");
    }

    #[test]
    fn with_no_compositor_to_ask_every_try_is_used() {
        let mut nowhere = Asker::on(None);
        let t = nowhere.count(1000);
        assert!(!t.pin_allowed(Some(1000), 120));
        assert_eq!(t.wait_left(Some(1000)), Some(LONGEST_WAIT));
        let (ours, theirs) = UnixStream::pair().unwrap();
        drop(theirs);
        assert_eq!(Asker::on(Some(ours)).wrong(true, 1000), Tries::spent(1000), "a compositor gone counts as every try used");
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        theirs.write_all(b"1 2 3\n").unwrap();
        assert_eq!(Asker::on(Some(ours)).count(1000), Tries::spent(1000), "an answer that is not ours");
    }

    #[test]
    fn the_pin_runs_out_on_the_boot_clock() {
        let t = Tries::fresh(10 * MIN);
        assert!(t.pin_allowed(Some(10 * MIN), 15));
        assert!(t.pin_allowed(Some(25 * MIN - 1), 15));
        assert!(!t.pin_allowed(Some(25 * MIN), 15));
        assert!(!t.pin_allowed(Some(MIN), 15), "a clock behind the lock is no time");
        assert!(!t.pin_allowed(None, 15), "no clock, no PIN");
    }

    #[test]
    fn wrong_tries_cost_a_growing_wait() {
        let mut t = Tries::fresh(0);
        for _ in 0..FREE {
            t.wrong(Some(1000), false);
            assert_eq!(t.wait_left(Some(1000)), None);
        }
        let mut last = Duration::ZERO;
        for _ in 0..8 {
            t.wrong(Some(1000), false);
            let w = t.wait_left(Some(1000)).unwrap();
            assert!(w >= last && w <= LONGEST_WAIT);
            last = w;
        }
        assert_eq!(last, LONGEST_WAIT);
        assert_eq!(t.wait_left(Some(1000 + 59_000)), Some(Duration::from_secs(1)));
        assert_eq!(t.wait_left(Some(1000 + 60_000)), None);
        assert_eq!(t.wait_left(Some(0)), Some(LONGEST_WAIT), "a last try still to come is the whole wait");
        assert_eq!(t.wait_left(None), None, "without a clock the password is never shut out for good");
        t.wrongs = u32::MAX;
        assert_eq!(wait_after(t.wrongs), LONGEST_WAIT);
    }
}
