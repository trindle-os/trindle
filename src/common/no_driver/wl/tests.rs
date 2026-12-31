//! The image hook that fetches the driver, run with stand-in apt, dpkg-query and dpkg-deb.

use std::path::{Path, PathBuf};

const HOOK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/iso/config/hooks/normal/0120-offline-wifi.hook.chroot");

fn place(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("trindle-wl-hook-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("bin")).unwrap();
    d
}

fn tool(dir: &Path, name: &str, body: &str) {
    let p = dir.join("bin").join(name);
    crate::common::test_tmp::write_program(&p, format!("#!/bin/sh\n{body}\n"));
}

fn image(name: &str, kernels: &[&str], drives: &str) -> PathBuf {
    let d = place(name);
    let root = d.join("root");
    for k in kernels {
        std::fs::create_dir_all(root.join("lib/modules").join(k)).unwrap();
    }
    std::fs::create_dir_all(root.join("usr/share/trindle")).unwrap();
    std::fs::write(root.join("usr/share/trindle/broadcom-wl-ids.txt"), include_str!("../../../../system/apt/broadcom-wl-ids.txt")).unwrap();
    std::fs::write(d.join("drives"), drives).unwrap();
    tool(&d, "apt-get", &format!("echo \"$@\" > '{0}/apt-args'\nfor a; do case $a in Dir::Cache::archives=*) to=${{a#*=}} ;; esac; done\n\
        for f in broadcom-sta-dkms_6.30.223.271-26_amd64.deb dkms_3.2.2-1~deb13u1_all.deb linux-headers-amd64_6.12.117-1_amd64.deb; do echo deb > \"$to$f\"; done",
        d.display()));
    tool(&d, "dpkg-query", "printf 6.12.117-1");
    tool(&d, "dpkg-deb", &format!("mkdir -p \"$3/usr/share/metainfo\"; cp '{}/drives' \"$3/usr/share/metainfo/x.metainfo.xml\"", d.display()));
    d
}

fn metainfo(ids: &[&str]) -> String {
    ids.iter().map(|i| ["<modalias>pci:v0000", &i[..4].to_uppercase(), "d0000", &i[5..].to_uppercase(), "sv*</modalias>\n"].concat()).collect()
}

fn run(d: &Path) -> std::process::Output {
    crate::common::test_script::file(d, Path::new(HOOK)).stubs(&d.join("bin")).env("TRINDLE_HOOK_ROOT", d.join("root")).env("LC_ALL", "C").output()
}

fn ours() -> Vec<&'static str> {
    include_str!("../../../../system/apt/broadcom-wl-ids.txt").lines().filter(|l| !l.starts_with('#')).collect()
}

#[test]
fn the_image_keeps_the_drivers_packages_for_its_own_kernel_listed_and_not_installed() {
    let d = image("good", &["6.12.117+deb13-amd64"], &metainfo(&ours()));
    let out = run(&d);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let dir = d.join("root/opt/trindle/offline");
    let listed = std::fs::read_to_string(dir.join(super::LISTED)).unwrap();
    assert_eq!(listed.lines().count(), 3, "{listed}");
    assert!(listed.lines().all(|l| dir.join(l).is_file()) && listed.contains("broadcom-sta-dkms_"));
    assert!(super::offline_for(&dir, "6.12.117+deb13-amd64"));
    assert!(!dir.join("partial").exists());
    let args = std::fs::read_to_string(d.join("apt-args")).unwrap();
    assert!(args.contains("--download-only") && args.contains("install") && args.contains("broadcom-sta-dkms"), "{args}");
    assert!(args.contains("linux-headers-6.12.117+deb13-amd64=6.12.117-1") && args.contains("linux-headers-amd64=6.12.117-1"), "{args}");
    assert!(!args.contains("allow-unauthenticated") && !args.contains("AllowInsecure"), "apt checks what it fetches: {args}");
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn the_image_build_stops_when_the_package_drives_other_chips_or_the_image_has_two_kernels() {
    let mut fewer = ours();
    fewer.pop();
    fewer.push("14e4:43ba");
    let d = image("other-chips", &["6.12.117+deb13-amd64"], &metainfo(&fewer));
    let out = run(&d);
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success() && said.contains("14e4:43ba"), "{said}");
    std::fs::remove_dir_all(&d).unwrap();
    let d = image("two-kernels", &["6.12.117+deb13-amd64", "6.12.116+deb13-amd64"], &metainfo(&ours()));
    let out = run(&d);
    assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("one kernel"));
    assert!(!d.join("apt-args").exists(), "nothing fetched");
    std::fs::remove_dir_all(&d).unwrap();
}
