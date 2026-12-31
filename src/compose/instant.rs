//! The compositor's reading of the clock for what it times itself.

use std::time::Instant;

#[cfg(test)]
thread_local! {
    static PASSED: std::cell::Cell<std::time::Duration> = const { std::cell::Cell::new(std::time::Duration::ZERO) };
}

pub fn now() -> Instant {
    let read = Instant::now();
    #[cfg(test)]
    let read = read + PASSED.with(|p| p.get());
    read
}

#[cfg(test)]
pub fn pass(by: std::time::Duration) {
    PASSED.with(|p| p.set(p.get() + by));
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    #[test]
    fn time_let_pass_is_seen_on_this_thread_only() {
        let before = super::now();
        super::pass(Duration::from_secs(600));
        assert!(super::now().saturating_duration_since(before) >= Duration::from_secs(600));
        let other = std::thread::spawn(move || super::now().saturating_duration_since(before)).join().unwrap();
        assert!(other < Duration::from_secs(600), "another thread was moved on");
    }
}
