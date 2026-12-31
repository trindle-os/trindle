//! The one place a test reads the clock.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

pub fn origin() -> Instant {
    static AT: OnceLock<Instant> = OnceLock::new();
    *AT.get_or_init(Instant::now)
}

pub fn before(by: Duration) -> Instant {
    origin().checked_sub(by).unwrap_or_else(|| panic!("the clock cannot go back {by:?} from the start of the test"))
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
}
