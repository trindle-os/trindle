//! How loud the sound is and how bright the screen is, read the one way everywhere.

use std::path::Path;
use std::process::{Command, Stdio};

pub const SPEAKERS: &str = "@DEFAULT_AUDIO_SINK@";
pub const MICROPHONE: &str = "@DEFAULT_AUDIO_SOURCE@";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    pub share: f32,
    pub muted: bool,
}

pub fn parse_volume(text: &str) -> Option<Sound> {
    let rest = text.trim().strip_prefix("Volume:")?;
    let share: f32 = rest.split_whitespace().next()?.parse().ok().filter(|n: &f32| n.is_finite())?;
    Some(Sound { share, muted: rest.contains("[MUTED]") })
}

pub fn volume(target: &str) -> Option<Sound> {
    let out = Command::new("wpctl").args(["get-volume", target]).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    if !out.status.success() {
        return None;
    }
    parse_volume(&String::from_utf8_lossy(&out.stdout))
}

pub fn bar_share(share: f32) -> f32 {
    if share.is_finite() { share.clamp(0.0, 1.0) } else { 0.0 }
}

pub fn backlight() -> Option<(String, u32, u32)> {
    backlight_in(Path::new("/sys/class/backlight"))
}

fn backlight_in(folder: &Path) -> Option<(String, u32, u32)> {
    let rank = |name: &str| match std::fs::read_to_string(folder.join(name).join("type")).unwrap_or_default().trim() {
        "firmware" => 0,
        "platform" => 1,
        "raw" => 2,
        _ => 3,
    };
    let mut names: Vec<String> = std::fs::read_dir(folder).ok()?.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
    names.sort_by_key(|n| (rank(n), n.clone()));
    let name = names.into_iter().next()?;
    let read = |f: &str| std::fs::read_to_string(folder.join(&name).join(f)).ok()?.trim().parse::<u32>().ok();
    Some((name.clone(), read("brightness")?, read("max_brightness")?))
}

pub fn keyboard_light() -> Option<(String, u32, u32)> {
    keyboard_light_in(Path::new("/sys/class/leds"))
}

fn keyboard_light_in(folder: &Path) -> Option<(String, u32, u32)> {
    let mut names: Vec<String> = std::fs::read_dir(folder).ok()?.flatten().map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with("kbd_backlight")).collect();
    names.sort();
    names.into_iter().find_map(|name| {
        let read = |f: &str| std::fs::read_to_string(folder.join(&name).join(f)).ok()?.trim().parse::<u32>().ok();
        let (now, max) = (read("brightness")?, read("max_brightness")?);
        (max > 0).then_some((name, now, max))
    })
}

pub fn brightness() -> Option<f32> {
    let (_, now, max) = backlight()?;
    (max > 0).then(|| now as f32 / max as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_volume_is_read_from_what_wpctl_says() {
        assert_eq!(parse_volume("Volume: 0.70\n"), Some(Sound { share: 0.70, muted: false }));
        assert_eq!(parse_volume("Volume: 0.35 [MUTED]\n"), Some(Sound { share: 0.35, muted: true }));
        assert_eq!(parse_volume("Volume: 1.20"), Some(Sound { share: 1.2, muted: false }));
        assert_eq!(parse_volume("Could not find node"), None);
        assert_eq!(parse_volume("Volume: loud"), None);
        assert_eq!(parse_volume(""), None);
    }

    #[test]
    fn with_two_backlights_the_firmware_one_is_used_whatever_order_they_are_listed_in() {
        let dir = std::env::temp_dir().join(format!("trindle-backlights-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (name, kind, now) in [("amdgpu_bl1", "raw", "5"), ("acpi_video0", "firmware", "7"), ("intel_backlight", "raw", "9")] {
            let at = dir.join(name);
            std::fs::create_dir_all(&at).unwrap();
            for (file, text) in [("type", kind), ("brightness", now), ("max_brightness", "10")] {
                std::fs::write(at.join(file), text).unwrap();
            }
        }
        assert_eq!(backlight_in(&dir), Some(("acpi_video0".to_string(), 7, 10)));
        std::fs::remove_dir_all(dir.join("acpi_video0")).unwrap();
        assert_eq!(backlight_in(&dir).map(|b| b.0), Some("amdgpu_bl1".to_string()), "else by name, the same each time");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(backlight_in(&dir), None);
    }

    #[test]
    fn the_keyboard_light_is_the_led_the_kernel_names_for_it() {
        let dir = std::env::temp_dir().join(format!("trindle-leds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (name, now, max) in [("input3::capslock", "0", "1"), ("tpacpi::kbd_backlight", "1", "2"), ("a::kbd_backlight", "x", "3"), ("zero::kbd_backlight", "0", "0")] {
            let at = dir.join(name);
            std::fs::create_dir_all(&at).unwrap();
            std::fs::write(at.join("brightness"), now).unwrap();
            std::fs::write(at.join("max_brightness"), max).unwrap();
        }
        assert_eq!(keyboard_light_in(&dir), Some(("tpacpi::kbd_backlight".to_string(), 1, 2)), "not a lock light, not one that cannot be read or has no steps");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(keyboard_light_in(&dir), None, "no such folder");
    }

    #[test]
    fn a_bar_never_fills_past_its_ends() {
        assert_eq!(bar_share(-0.2), 0.0);
        assert_eq!(bar_share(0.0), 0.0);
        assert_eq!(bar_share(0.4), 0.4);
        assert_eq!(bar_share(1.0), 1.0);
        assert_eq!(bar_share(1.5), 1.0);
        assert_eq!(bar_share(f32::NAN), 0.0);
        assert_eq!(bar_share(f32::INFINITY), 0.0);
    }
}
