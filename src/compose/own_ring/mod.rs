// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! Trindle's own panel program, the ring, which also draws the notifications.
//! The compositor starts it and hands it one end of a socket pair made for it
//! alone: that connection is the whole proof of which program it is
//! (trusted.rs). The program is the file beside the compositor's own, never
//! one found along PATH. The start-up says when it may start, through a pipe
//! (the door) handed to it alone, and only says "now".
//!
//! The ring is kept: one that ends, or lets go of its handed connection, is
//! ended and started again; one held back after falling over too often is
//! started at once when the person asks for it, and the reason is left for
//! the next ring to say (common/ring_said.rs). A ring started any other way
//! gives up the ring's name on the session bus to this one (ring/kept.rs).
//!
//! What this cannot stop: a program running as the person can end the ring,
//! or hold its name on the session bus while it is away. Such a program holds
//! no handed connection, so its panels stay ordinary: under the notifications
//! and never over a full-screen window.

mod asking;
mod ended;
mod keeping;
mod launch;
mod presses;
#[cfg(test)]
pub(crate) use presses::{SETTLE_INPUTS, SETTLE_MS};
mod pulse;
mod shot;
mod steps;

pub use launch::{door, program};
pub(crate) use launch::start_on;
#[cfg(test)]
pub(crate) use pulse::{moment as pulse_moment, pass as pulse_pass};

use std::time::{Duration, Instant};

use std::process::Child;

use smithay::reexports::calloop::{channel::Sender, RegistrationToken};
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::Resource;
use smithay::utils::{Logical, Point};

use crate::state::ClientState;
use ended::Stamp;

pub const DOOR: &str = "TRINDLE_RING_DOOR";
pub const NO_DOOR: &str = "none";
pub const PULSE: &str = "TRINDLE_RING_KEPT";
const SHOT: &str = "trindle-screenshot";
const NAME: &str = "trindle-ring";
const PROGRAM: &str = "trindle";
const TRIES: usize = 5;
const WINDOW: Duration = Duration::from_secs(600);
const RETRY: Duration = Duration::from_secs(10);
const LINGER: Duration = Duration::from_millis(500);
const ENDS_WITHIN: Duration = Duration::from_secs(5);

pub(crate) const UNANSWERED: Duration = Duration::from_millis(if cfg!(test) { 3000 } else { crate::ring_pulse::UNANSWERED_MS });
pub const LOG: &str = module_path!();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Told {
    Now,
    LetGo(u64),
    Lingers(u64),
    Ended(u64),
    Again,
    Wished,
    Unended(u64),
}

fn ring_words(command: &str) -> Option<Vec<String>> {
    let mut words = command.split_whitespace();
    if words.next()? != NAME {
        return None;
    }
    let option = |w: &&str| {
        w.strip_prefix("--").is_some_and(|o| !o.is_empty() && o.chars().all(|c| c.is_ascii_lowercase() || c == '-'))
    };
    let words: Vec<&str> = words.collect();
    words.iter().all(option).then(|| words.into_iter().map(str::to_string).collect())
}

pub fn opens_ring(command: &str) -> bool {
    ring_words(command).is_some_and(|w| opens(&w))
}

fn opens(words: &[String]) -> bool {
    words.iter().all(|w| matches!(w.as_str(), "--listen" | "--all" | "--power" | "--shortcuts"))
}

#[derive(Default)]
pub struct Kept {
    told: Option<Sender<Told>>,
    running: Option<(u64, Child)>,
    asked: bool,
    last: u64,
    starts: Vec<Instant>,
    from: Option<Stamp>,
    pub(crate) pulse: Option<std::fs::File>,
    heard: Option<u64>,
    hearing: Option<RegistrationToken>,
    client: Option<ClientId>,
    given_up: Option<u64>,
    pub(crate) wished: Option<Instant>,
    pub(crate) by_hand: bool,
    pub(crate) helped: bool,
    pub(crate) settled: presses::Settle,
    pub(crate) input_ms: u32,
    pub(crate) worded: bool,
    pub(crate) carried_click: bool,
    pub(crate) hand_at: Option<Point<f64, Logical>>,
    pub(crate) maker: Option<String>,
    pub(crate) made_at: Option<(String, Point<f64, Logical>)>,
    pub(crate) hands_seen: Option<((bool, Option<String>), bool, Instant)>,
    pub(crate) expecting: Option<(Instant, u64)>,
    hand: Option<std::fs::File>,
    pub(crate) word: Option<std::fs::File>,
    reopen: Option<Vec<String>>,
    lent: bool,
    shots: Vec<Shot>,
    last_shot: u64,
    #[cfg(test)]
    pub(crate) spared: bool,
}

struct Shot {
    number: u64,
    pidfd: Option<std::os::fd::OwnedFd>,
    pulse: Option<std::fs::File>,
    heard: Option<u64>,
    hearing: Option<RegistrationToken>,
    client: Option<ClientId>,
    given_up: bool,
}

impl Kept {
    pub fn keeps(&self) -> bool {
        self.told.is_some()
    }
}

impl std::fmt::Debug for Kept {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Kept").field("running", &self.running.as_ref().map(|r| r.0)).field("asked", &self.asked).finish()
    }
}

fn start_of(surface: &WlSurface) -> Option<u64> {
    let client = surface.client()?;
    let state = client.get_data::<ClientState>()?;
    state.left.as_ref().filter(|_| state.ours).map(|l| l.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_real_sessions_log_keeps_the_keepers_own_lines() {
        for rest in [false, true] {
            let kept = crate::kept_in_log(rest);
            assert!(kept.split(',').any(|part| part == format!("{LOG}=info")), "{kept}");
            assert!(kept.starts_with("warn,"), "{kept}");
            assert!(kept.contains(&format!("{}=info", crate::capture::LOG)), "{kept}");
            assert!(kept.contains(&format!("{}=info", crate::lock::LOG)), "{kept}");
            assert!(kept.contains(&format!("{}=info", crate::shell::FULL_SCREEN_LOG)), "{kept}");
            assert!(kept.contains(&format!("{}=info", crate::udev::SCREENS_BACK_LOG)), "{kept}");
            assert_eq!(kept.contains(&format!("{}=info", crate::rest::LOG)), rest, "{kept}");
            assert!(kept.parse::<tracing_subscriber::EnvFilter>().is_ok(), "{kept}");
        }
        assert_eq!(LOG, "trindle_compose::own_ring");
    }

    fn rs_files() -> Vec<std::path::PathBuf> {
        fn below(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let path = e.path();
                if path.is_dir() {
                    below(&path, out);
                } else if path.extension().is_some_and(|x| x == "rs") {
                    out.push(path);
                }
            }
        }
        let mut files = Vec::new();
        below(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/compose"), &mut files);
        files
    }

    fn log_names() -> Vec<(String, String)> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/compose");
        let mut found = Vec::new();
        for file in rs_files() {
            let within = file.strip_prefix(&root).unwrap().with_extension("").to_string_lossy().replace('/', "::");
            for line in std::fs::read_to_string(&file).unwrap().lines() {
                let Some((name, value)) = line.trim_start().split_once("const ").and_then(|(_, rest)| rest.split_once(": &str = ")) else { continue };
                if !name.ends_with("LOG") {
                    continue;
                }
                let value = match value.trim_end_matches(';') {
                    "module_path!()" => format!("trindle_compose::{}", within.trim_end_matches("::mod")),
                    words => words.trim_matches('"').to_string(),
                };
                found.push((name.to_string(), value));
            }
        }
        found
    }

    #[test]
    fn no_log_name_is_missing_from_what_a_session_keeps() {
        let names = log_names();
        assert!(names.iter().any(|(_, v)| v == LOG) && names.iter().any(|(_, v)| v == crate::capture::LOG) && names.len() >= 8, "{names:?}");
        for (name, value) in names.iter().filter(|(_, v)| v != crate::rest::LOG) {
            assert!(crate::kept_in_log(false).split(',').any(|part| part == format!("{value}=info")), "{name}, {value}, is dropped from the log");
        }
    }

    #[test]
    fn no_source_file_names_a_person_or_a_helper() {
        let names = [["char", "lie"].concat(), ["clau", "de"].concat()];
        let named: Vec<_> = rs_files().into_iter().filter(|f| {
            let text = std::fs::read_to_string(f).unwrap().to_lowercase();
            names.iter().any(|n| text.contains(n))
        }).collect();
        assert!(named.is_empty(), "named in {named:?}");
    }

    #[test]
    fn the_log_never_records_what_was_typed() {
        let files = rs_files();
        let typed = ["keysym", "Keysym", "modified_sym", "raw_syms", "utf8", "keycode", "key_code", "press.code", "press.sym"];
        let mut lines_written = 0;
        for file in files.iter().filter(|f| !f.components().any(|c| c.as_os_str() == "rig")) {
            let text = std::fs::read_to_string(file).unwrap();
            let live = text.split("#[cfg(test)]").next().unwrap();
            for mark in ["info!(", "warn!(", "debug!(", "trace!(", "error!("] {
                for (at, _) in live.match_indices(mark) {
                    let call = live[at..].split(");").next().unwrap_or_default();
                    lines_written += 1;
                    assert!(!typed.iter().any(|w| call.contains(w)), "{} writes what was typed: {call}", file.display());
                }
            }
        }
        assert!(lines_written > 10, "only {lines_written} log lines were looked at");
    }

    #[test]
    fn only_a_command_that_brings_the_ring_out_counts_as_asking_for_it_to_show() {
        let opens = |c: &str| opens(&ring_words(c).unwrap());
        for yes in ["trindle-ring", "trindle-ring --power", "trindle-ring --all", "trindle-ring --listen", "trindle-ring --shortcuts"] {
            assert!(opens(yes), "{yes}");
        }
        for no in ["trindle-ring --corners", "trindle-ring --show-desktop", "trindle-ring --background",
                   "trindle-ring --restyle", "trindle-ring --power --notes", "trindle-ring --notes", "trindle-ring --float"] {
            assert!(!opens(no), "{no}");
        }
    }

    #[test]
    fn only_the_rings_own_command_counts_as_asking_for_it() {
        let words = |c: &str| ring_words(c);
        assert_eq!(words("trindle-ring"), Some(vec![]));
        assert_eq!(words("trindle-ring --corners"), Some(vec!["--corners".to_string()]));
        assert_eq!(words("  trindle-ring   --power  --all "), Some(vec!["--power".to_string(), "--all".to_string()]));
        for other in ["", "foot", "trindle-ringer", "/tmp/trindle-ring", "trindle-ring; foot", "trindle-ring --say hello",
                      "trindle-ring && foot", "trindle-ring --", "trindle-ring -x", "trindle-ring $(foot)", "env trindle-ring"] {
            assert_eq!(words(other), None, "{other}");
        }
    }
}
