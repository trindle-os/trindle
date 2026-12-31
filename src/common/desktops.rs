//! How many desktops there are.

pub const SETTING: &str = "desktops";

pub const MOST: usize = 9;

pub const ICON: &str = "view-paged-symbolic";

pub fn count(value: &str) -> usize {
    match value.trim().parse::<usize>() {
        Ok(n) if (1..=MOST).contains(&n) => n,
        _ => 1,
    }
}

pub fn step(showing: usize, count: usize, forward: bool) -> usize {
    let last = count.max(1) - 1;
    if forward { (showing + 1).min(last) } else { showing.saturating_sub(1).min(last) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bad_value_is_one_and_nine_is_the_most() {
        for bad in ["", "0", "10", "-1", "on", "2.5", "99999999999999999999999", "NaN", " "] {
            assert_eq!(count(bad), 1, "{bad:?}");
        }
        assert_eq!(count("4"), 4);
        assert_eq!(count(" 9\n"), 9);
        assert_eq!(count("1"), 1);
    }

    #[test]
    fn stepping_stops_at_both_ends() {
        assert_eq!(step(0, 4, false), 0);
        assert_eq!(step(0, 4, true), 1);
        assert_eq!(step(3, 4, true), 3);
        assert_eq!(step(3, 4, false), 2);
        assert_eq!(step(0, 1, true), 0);
        assert_eq!(step(0, 0, true), 0);
        assert_eq!(step(7, 4, false), 3);
    }
}
