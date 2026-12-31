//! The version as people read it, which the toolkit shows in the bottom right corner of an app's window ("0.9.5.134 Beta").

use std::sync::atomic::{AtomicBool, Ordering};

pub const APPS: &[&str] = &["trindle-settings", "trindle-apps", "trindle-store", "trindle-text", "trindle-activity", "trindle-drives", "trindle-disks"];

static IN_AN_APP: AtomicBool = AtomicBool::new(false);

pub fn started_as(program: &str) {
    IN_AN_APP.store(is_app(program), Ordering::Relaxed);
}

pub fn is_app(program: &str) -> bool {
    APPS.contains(&program)
}

const BUILD: Option<&str> = option_env!("TRINDLE_BUILD");

const BETAS: &[&str] = &["0.9.5"];

pub fn worded(release: &str, build: Option<&str>) -> String {
    let number = build.map_or(release.to_string(), |b| format!("{release}.{b}"));
    if BETAS.contains(&release) { format!("{number} Beta") } else { number }
}

pub fn own() -> String {
    worded(env!("CARGO_PKG_VERSION"), BUILD)
}

pub fn corner() -> Option<String> {
    IN_AN_APP.load(Ordering::Relaxed).then(own)
}
