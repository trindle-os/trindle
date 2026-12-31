//! `camera`.

use std::path::Path;

use super::usb_devices::Roots;

pub const CAMERA: &str = "camera";
const MOST: usize = 16;

fn captures(roots: &Roots, dev: &str) -> bool {
    dev.bytes().all(|b| b.is_ascii_digit() || b == b':')
        && std::fs::read_to_string(roots.udev.join(format!("c{dev}")))
            .is_ok_and(|t| t.lines().any(|l| l.strip_prefix("E:ID_V4L_CAPABILITIES=").is_some_and(|c| c.split(':').any(|w| w == "capture"))))
}

pub fn args_for(roots: &Roots) -> Vec<String> {
    let listing = roots.sys.join("class/video4linux");
    let mut names: Vec<String> = std::fs::read_dir(&listing).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.strip_prefix("video").is_some_and(|d| !d.is_empty() && d.len() <= 3 && d.bytes().all(|b| b.is_ascii_digit()))).collect();
    names.sort();
    let mut a = Vec::new();
    let mut add = |list: &[&str]| a.extend(list.iter().map(|s| s.to_string()));
    let mut given = 0;
    for name in names {
        let Ok(folder) = std::fs::canonicalize(listing.join(&name)) else { continue };
        let Some(dev) = std::fs::read_to_string(folder.join("dev")).ok().map(|d| d.trim().to_string()).filter(|d| captures(roots, d)) else { continue };
        if given == MOST {
            break;
        }
        given += 1;
        let inside = Path::new("/sys").join(folder.strip_prefix(&roots.sys).unwrap_or(&folder)).to_string_lossy().into_owned();
        let record = roots.udev.join(format!("c{dev}"));
        add(&["--dev-bind", &roots.dev.join(&name).to_string_lossy(), &format!("/dev/{name}")]);
        add(&["--ro-bind", &folder.to_string_lossy(), &inside, "--symlink", &inside, &format!("/sys/class/video4linux/{name}")]);
        add(&["--symlink", &inside, &format!("/sys/dev/char/{dev}"), "--ro-bind", &record.to_string_lossy(), &format!("/run/udev/data/c{dev}")]);
    }
    a
}

pub fn args() -> Vec<String> {
    args_for(&Roots::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_is_given_the_cameras_and_nothing_else() {
        let at = crate::common::files::private_temp("trindle-cameras").unwrap();
        let at = std::fs::canonicalize(at).unwrap();
        let roots = Roots { sys: at.join("sys"), dev: at.join("dev"), udev: at.join("udev") };
        std::fs::create_dir_all(roots.sys.join("class/video4linux")).unwrap();
        std::fs::create_dir_all(&roots.udev).unwrap();
        for (name, dev, can) in [("video0", "81:0", ":capture:"), ("video1", "81:1", ":"), ("video2", "81:2", ":video_output:"), ("v4l-subdev0", "81:3", ":capture:"), ("video4", "../81:4", ":capture:")] {
            let folder = roots.sys.join("devices/usb1").join(name);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("dev"), format!("{dev}\n")).unwrap();
            std::os::unix::fs::symlink(&folder, roots.sys.join("class/video4linux").join(name)).unwrap();
            let _ = std::fs::write(roots.udev.join(format!("c{dev}")), format!("E:ID_V4L_PRODUCT=Cam\nE:ID_V4L_CAPABILITIES={can}\n"));
        }
        let given = args_for(&roots).join(" ");
        assert!(given.contains("/dev/video0") && given.contains("/sys/class/video4linux/video0") && given.contains("/run/udev/data/c81:0"), "{given}");
        for not in ["video1", "video2", "v4l-subdev0", "video4"] {
            assert!(!given.split(' ').any(|word| word.ends_with(&format!("/{not}"))), "{not}: {given}");
        }
        std::fs::remove_dir_all(at).unwrap();
        assert!(args_for(&roots).is_empty());
    }
}
