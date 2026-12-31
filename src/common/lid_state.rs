//! What the kernel says of the laptop's lid, shared by the compositor and the ring.

pub const LID_STATES: &str = "/proc/acpi/button/lid";

pub fn closed_in(dir: &str) -> Option<bool> {
    let lids = std::fs::read_dir(dir).ok()?;
    let states: Vec<String> = lids.flatten().take(4)
        .filter_map(|l| std::fs::read_to_string(l.path().join("state")).ok()).map(|s| s.chars().take(64).collect()).collect();
    (!states.is_empty()).then(|| states.iter().any(|s| s.contains("closed")))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_lid_is_read_open_or_closed_and_none_when_the_kernel_has_none() {
        let dir = std::env::temp_dir().join(format!("trindle-lid-state-{}", std::process::id()));
        let lid = dir.join("LID0");
        std::fs::create_dir_all(&lid).unwrap();
        std::fs::write(lid.join("state"), "state:      open\n").unwrap();
        assert_eq!(super::closed_in(dir.to_str().unwrap()), Some(false));
        std::fs::write(lid.join("state"), "state:      closed\n").unwrap();
        assert_eq!(super::closed_in(dir.to_str().unwrap()), Some(true));
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(super::closed_in("/nonexistent/trindle-lid"), None);
    }
}
