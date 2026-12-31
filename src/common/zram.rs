//! Compressed memory swap (zram), on by default where systemd-zram-generator is installed.

use std::path::Path;

pub const GENERATOR: &str = "/usr/lib/systemd/system-generators/zram-generator";
pub const OFF_FILE: &str = "/etc/systemd/zram-generator.conf.d/90-trindle-off.conf";
pub const OFF_TEXT: &str = "[zram0]\nzram-size = 0\n";
pub const UNIT: &str = "systemd-zram-setup@zram0.service";

pub fn here() -> bool {
    Path::new(GENERATOR).exists()
}

pub fn on_in(off_file: &Path) -> bool {
    !off_file.exists()
}

pub fn on() -> bool {
    on_in(Path::new(OFF_FILE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_until_the_drop_in_that_empties_the_device_is_there() {
        let dir = std::env::temp_dir().join(format!("trindle-zram-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("off.conf");
        assert!(on_in(&file));
        std::fs::write(&file, OFF_TEXT).unwrap();
        assert!(!on_in(&file));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_drop_in_is_a_size_of_nothing_in_the_first_device_and_the_unit_is_the_first_device() {
        assert!(OFF_TEXT.contains("[zram0]") && OFF_TEXT.contains("zram-size = 0"));
        assert!(OFF_FILE.ends_with(".conf") && OFF_FILE.contains("zram-generator.conf.d/"));
        assert_eq!(UNIT, "systemd-zram-setup@zram0.service");
    }
}
