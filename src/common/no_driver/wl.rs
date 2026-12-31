//! Broadcom's own Wi-Fi driver, wl, from broadcom-sta-dkms, for the chips no shipped driver can run.

use std::io::Read;
use std::path::Path;

const IDS: &str = include_str!("../../../system/apt/broadcom-wl-ids.txt");
pub const OFFLINE: &str = "/opt/trindle/offline";
pub const LISTED: &str = "packages";
pub const KERNEL: &str = "kernel";
pub const PACKAGE: &str = "broadcom-sta-dkms";
pub const MODULE: &str = "broadcom-sta";
pub const DKMS_FAILED: &str = "/var/lib/trindle/dkms-failed";

pub fn drives(id: (u16, u16)) -> bool {
    let id = super::id_text(id);
    IDS.lines().map(str::trim).any(|l| l == id)
}

pub fn chip_in(sys: &Path) -> Option<(u16, u16)> {
    let pci = sys.join("bus/pci/devices");
    super::names_in(&pci).into_iter().find_map(|n| super::id_pair(&pci.join(n), "vendor", "device").filter(|id| drives(*id)))
}

fn small(path: &Path) -> String {
    let mut s = String::new();
    let _ = std::fs::File::open(path).and_then(|f| f.take(4096).read_to_string(&mut s));
    s
}

pub fn running_kernel() -> String {
    small(Path::new("/proc/sys/kernel/osrelease")).trim().to_string()
}

pub fn offline_for(dir: &Path, kernel: &str) -> bool {
    !kernel.is_empty() && small(&dir.join(KERNEL)).trim() == kernel && dir.join(LISTED).is_file()
}

pub fn failed_in(path: &Path) -> bool {
    small(path).lines().any(|l| l.trim() == MODULE)
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Here {
    pub offline: bool,
    pub failed: bool,
}

impl Here {
    pub fn now() -> Here {
        Here { offline: offline_for(Path::new(OFFLINE), &running_kernel()), failed: failed_in(Path::new(DKMS_FAILED)) }
    }
}

#[cfg(test)]
mod tests;
