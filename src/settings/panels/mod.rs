//! Every Settings page.

pub mod ring;
pub mod display;
pub mod audio;
pub mod sounds;
pub mod network;
pub mod tailscale;
pub mod blocking;
pub mod bluetooth;
pub mod wallpaper;
pub mod about;
mod report_card;
pub mod appearance;
pub mod keyboard;
pub mod pads;
pub mod power;
mod fingers;
pub mod default_apps;
pub mod printers;
pub mod region;
pub mod startup;
pub mod thanks;
pub mod datetime;
pub mod users;
pub mod snapshots;
pub mod help;
pub mod plugin_rows;
pub mod plugins;
pub mod permissions;
mod outside_card;
pub mod ai_programs;
mod claude_backup;
pub mod games;
pub mod hardware;
#[cfg(test)]
mod refused_tests;

use super::ui::Page;

fn page<P: Page + Default + 'static>() -> Box<dyn Page> {
    Box::new(P::default())
}

const MAKERS: [(&str, fn() -> Box<dyn Page>); 26] = [
    ("ring", page::<ring::Ring>),
    ("display", page::<display::Display>),
    ("audio", page::<audio::Audio>),
    ("sounds", page::<sounds::Sounds>),
    ("network", page::<network::Network>),
    ("tailscale", page::<tailscale::Tailscale>),
    ("blocking", page::<blocking::Blocking>),
    ("bluetooth", page::<bluetooth::Bluetooth>),
    ("wallpaper", page::<wallpaper::Wallpaper>),
    ("appearance", page::<appearance::Appearance>),
    ("keyboard", page::<keyboard::Keyboard>),
    ("power", page::<power::Power>),
    ("hardware", page::<hardware::Hardware>),
    ("games", page::<games::Games>),
    ("default-apps", page::<default_apps::DefaultApps>),
    ("printers", page::<printers::Printers>),
    ("region", page::<region::Region>),
    ("datetime", page::<datetime::Datetime>),
    ("users", page::<users::Users>),
    ("snapshots", page::<snapshots::Snapshots>),
    ("permissions", page::<permissions::Permissions>),
    ("ai-programs", page::<ai_programs::AiPrograms>),
    ("startup", page::<startup::Startup>),
    ("about", page::<about::About>),
    ("thanks", page::<thanks::Thanks>),
    ("help", page::<help::Help>),
];

pub fn all() -> Vec<Box<dyn Page>> {
    made(|_| true)
}

pub fn made(wanted: impl Fn(&str) -> bool) -> Vec<Box<dyn Page>> {
    let mut all: Vec<Box<dyn Page>> = MAKERS.iter().filter(|(id, _)| wanted(id)).map(|(_, make)| make()).collect();
    if wanted("plugins") && plugins::here() {
        all.push(page::<plugins::Plugins>());
    }
    all
}
