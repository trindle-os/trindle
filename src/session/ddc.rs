//! Brightness of an external screen over DDC/CI, the way ddcutil does it.

use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::common::screen_scale::built_in_connector;

pub const SETTING: &str = "ddc_brightness";

const SCREEN: libc::c_ulong = 0x37;
const I2C_SLAVE: libc::c_ulong = 0x0703;
const BRIGHTNESS: u8 = 0x10;
const PAUSE: Duration = Duration::from_millis(50);
const REPLY: usize = 11;

pub fn wanted(value: &str) -> bool {
    value.trim() == "yes"
}

fn set_message(code: u8, value: u16) -> [u8; 7] {
    let mut m = [0x51, 0x84, 0x03, code, (value >> 8) as u8, value as u8, 0];
    m[6] = m[..6].iter().fold(0x6E, |sum, b| sum ^ b);
    m
}

fn get_message(code: u8) -> [u8; 5] {
    let mut m = [0x51, 0x82, 0x01, code, 0];
    m[4] = m[..4].iter().fold(0x6E, |sum, b| sum ^ b);
    m
}

fn parse_reply(code: u8, reply: &[u8]) -> Option<(u16, u16)> {
    let r = reply.get(..REPLY)?;
    let sound = r[0] == 0x6E && r[1] == 0x88 && r[2] == 0x02 && r[3] == 0 && r[4] == code && r[..REPLY - 1].iter().fold(0x50, |sum, b| sum ^ b) == r[REPLY - 1];
    let (max, now) = (u16::from_be_bytes([r[6], r[7]]), u16::from_be_bytes([r[8], r[9]]));
    (sound && max > 0).then_some((now.min(max), max))
}

#[derive(Debug, PartialEq, Eq)]
pub struct External {
    pub connector: String,
    pub bus: PathBuf,
}

pub fn externals_in(drm: &Path, dev: &Path) -> Vec<External> {
    let Ok(entries) = std::fs::read_dir(drm) else { return Vec::new() };
    let mut found: Vec<External> = entries.flatten().filter_map(|e| {
        let folder = e.file_name().to_string_lossy().to_string();
        let connector = folder.strip_prefix("card")?.split_once('-')?.1.to_string();
        if built_in_connector(&connector) || std::fs::read_to_string(e.path().join("status")).ok()?.trim() != "connected" {
            return None;
        }
        let link = std::fs::read_link(e.path().join("ddc")).ok()?;
        let bus = link.file_name()?.to_string_lossy().to_string();
        let number = bus.strip_prefix("i2c-")?;
        (!number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())).then(|| External { connector, bus: dev.join(&bus) })
    }).collect();
    found.sort_by(|a, b| a.connector.cmp(&b.connector));
    found
}

pub fn externals() -> Vec<External> {
    externals_in(Path::new("/sys/class/drm"), Path::new("/dev"))
}

pub fn read(screen: &External) -> Option<(u32, u32)> {
    let mut bus = OpenOptions::new().read(true).write(true).open(&screen.bus).ok()?;
    // SAFETY: an ioctl with a plain number on a descriptor held open for the call.
    if unsafe { libc::ioctl(bus.as_raw_fd(), I2C_SLAVE, SCREEN) } < 0 {
        return None;
    }
    bus.write_all(&get_message(BRIGHTNESS)).ok()?;
    std::thread::sleep(PAUSE);
    let mut reply = [0u8; REPLY + 1];
    let got = bus.read(&mut reply).ok()?;
    parse_reply(BRIGHTNESS, &reply[..got]).map(|(now, max)| (u32::from(now), u32::from(max)))
}

pub fn set(screen: &External, value: u32, max: u32) -> std::io::Result<()> {
    let value = u16::try_from(value.min(max)).map_err(std::io::Error::other)?;
    let mut bus = OpenOptions::new().read(true).write(true).open(&screen.bus)?;
    // SAFETY: an ioctl with a plain number on a descriptor held open for the call.
    if unsafe { libc::ioctl(bus.as_raw_fd(), I2C_SLAVE, SCREEN) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    bus.write_all(&set_message(BRIGHTNESS, value))?;
    std::thread::sleep(PAUSE);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_messages_are_the_ones_the_standard_gives() {
        assert_eq!(set_message(0x10, 50), [0x51, 0x84, 0x03, 0x10, 0x00, 0x32, 0x9A]);
        assert_eq!(set_message(0x10, 0x0164)[4..6], [0x01, 0x64]);
        assert_eq!(get_message(0x10), [0x51, 0x82, 0x01, 0x10, 0xAC]);
    }

    fn reply(code: u8, max: u16, now: u16) -> Vec<u8> {
        let mut r = vec![0x6E, 0x88, 0x02, 0x00, code, 0x00, (max >> 8) as u8, max as u8, (now >> 8) as u8, now as u8, 0];
        r[10] = r[..10].iter().fold(0x50, |sum, b| sum ^ b);
        r
    }

    #[test]
    fn a_good_reply_gives_the_level_and_a_bad_one_gives_nothing() {
        assert_eq!(parse_reply(0x10, &reply(0x10, 100, 40)), Some((40, 100)));
        assert_eq!(parse_reply(0x10, &reply(0x10, 100, 400)), Some((100, 100)), "never past its most");
        assert_eq!(parse_reply(0x10, &reply(0x12, 100, 40)), None, "another control");
        assert_eq!(parse_reply(0x10, &reply(0x10, 0, 0)), None, "a screen with no range");
        let mut broken = reply(0x10, 100, 40);
        broken[10] ^= 1;
        assert_eq!(parse_reply(0x10, &broken), None, "the check byte");
        assert_eq!(parse_reply(0x10, &broken[..5]), None, "cut short");
        assert_eq!(parse_reply(0x10, &[]), None);
    }

    #[test]
    fn only_a_connected_external_screen_with_a_proper_bus_is_found() {
        let root = std::env::temp_dir().join(format!("trindle-ddc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let drm = root.join("drm");
        let buses = root.join("buses");
        std::fs::create_dir_all(&buses).unwrap();
        for (folder, status, bus) in [
            ("card1-HDMI-A-1", "connected", "i2c-7"),
            ("card1-eDP-1", "connected", "i2c-3"),
            ("card1-DP-2", "disconnected", "i2c-8"),
            ("card1-DP-3", "connected", "i2c-../9"),
            ("card1-DP-4", "connected", "i2c-"),
            ("card1-DP-5", "connected", "eeprom-4"),
            ("card1-VGA-1", "connected", "i2c-5"),
        ] {
            let at = drm.join(folder);
            std::fs::create_dir_all(&at).unwrap();
            std::fs::write(at.join("status"), format!("{status}\n")).unwrap();
            let target = buses.join(bus.rsplit('/').next().unwrap());
            std::fs::create_dir_all(&target).unwrap();
            std::os::unix::fs::symlink(&target, at.join("ddc")).unwrap();
        }
        std::fs::create_dir_all(drm.join("card1-DP-6")).unwrap();
        std::fs::write(drm.join("card1-DP-6").join("status"), "connected\n").unwrap();
        std::fs::create_dir_all(drm.join("version")).unwrap();
        let found = externals_in(&drm, Path::new("/dev"));
        assert_eq!(found, [External { connector: "HDMI-A-1".into(), bus: "/dev/i2c-7".into() }, External { connector: "VGA-1".into(), bus: "/dev/i2c-5".into() }]);
        assert!(externals_in(&root.join("nothing"), Path::new("/dev")).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_switch_is_off_unless_it_says_yes() {
        assert!(wanted("yes") && wanted(" yes\n"));
        assert!(!wanted("") && !wanted("no") && !wanted("on"));
    }
}
